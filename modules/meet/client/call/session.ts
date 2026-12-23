import type { CallLiveMessage } from "@open-workspace/core/call-agent";
import { CALL_DEFAULTS, kindOfSource, type CallAction, type IceServer, type ProducerView, type TrackSource } from "@open-workspace/core/call";
import { CALL_CODECS, supportedCodecs, type ConsumerDescription, type SignalingEvent, type SignalingSnapshot, type TransportDescription } from "@open-workspace/core/call-signaling";
import type { MediaDtlsParameters, MediaIceParameters, MediaRtpCapabilities, MediaRtpParameters } from "@open-workspace/core/media-service";
import { openSignaling, SignalingRefused, type Signaling, type SignalingOptions } from "./signaling.ts";

/*
 * A device's media in a call (RTC-030, RTC-031, RTC-034): what it publishes, what it receives, and the order both
 * are negotiated in. The WebRTC work itself, turning the router's parameters into a peer connection, is the media
 * device's (`MediaDevice`, device.ts); this decides what is asked of the server and when.
 *
 * - The order is the one media needs: the session, the device loaded with what the router speaks, the receiving
 *   transport, a consumer for each track, the transport's connection when the device first needs it, and only then
 *   the consumer's resume, once its track is there, so that no first frame is lost and no tile stays black.
 * - A track this device cannot use is not shown as if it worked: its tile says the codec is the reason.
 * - Video is sent in a codec every receiving device of the call has, as the server says it (RTC-031). When someone
 *   joins who lacks the one in use, the track is published again in one they have: the old producer is closed first,
 *   because the server keeps one of a source per device. The camera stays on meanwhile, muted if it was. A codec that
 *   came back is used for tracks published from then on; nothing running is switched for its sake.
 * - A track a host stopped is gone, and is said to be: the page stops capturing, and publishing again is the
 *   person's own act (RTC-012).
 * - When the server places the media again, everything is set up again under the new epoch, and what was being
 *   published is published again. When the connection is lost, the same endpoint asks for a new grant and resumes
 *   with what it kept.
 * - A source that is paused stays this device's and sends nothing: a muted microphone, or a camera the browser
 *   suspended. Pausing is done at once; resuming is asked of the server first, which may refuse it.
 * - When the device's own connection to the media fails, or stays disconnected, as when its network changed, ICE is
 *   restarted in place (R4): the server answers new ICE parameters and TURN credentials made now, and the same
 *   transports, producers and consumers go on. Only where that does not bring the connection back, or the device
 *   cannot restart ICE, does the endpoint join again and set everything up anew (RTC-034).
 * - Capture is never started here: a track is handed in by the page, after the person's own act (RTC-010), and it
 *   stays the page's: closing a producer or a transport stops no track.
 */

export interface DeviceProducer {
  /** What a video track is sent in, by its name in `CALL_CODECS`. */
  codec?: string;
  pause(): void;
  resume(): void;
  /** Sends another track in place of the one it has, as when a phone turns to its other camera: the producer stays (RTC-011). */
  replace(track: MediaStreamTrack): Promise<void>;
  close(): void;
}
/** A track that is received, and the way to give it up. */
export interface DeviceConsumer { track: MediaStreamTrack; held?(): boolean; close(): void }
/** Takes the server's new ICE parameters, and the servers to use from now on, without making a new transport. */
type RestartIce = (iceParameters: MediaIceParameters, iceServers?: IceServer[]) => Promise<void>;
export interface DeviceSendTransport {
  /** `codecs`: what video may be sent in now, by the names in `CALL_CODECS`; any of them without it. */
  produce(track: MediaStreamTrack, source: TrackSource, codecs?: readonly string[]): Promise<DeviceProducer>;
  restartIce?: RestartIce;
  close(): void;
}
export interface DeviceRecvTransport { consume(consumer: ConsumerDescription): Promise<DeviceConsumer>; restartIce?: RestartIce; close(): void }
/**
 * What a transport asks of the session: its connection at the server, and to be told how its own connection is:
 * `failed` and `disconnected` as a peer connection says them, `connected` when it is (again).
 */
export interface TransportHandlers { connect(dtlsParameters: MediaDtlsParameters): Promise<void>; failed(): void; disconnected?(): void; connected?(): void }
/** What the page's WebRTC engine does for a call. Its transports call the handlers when they need the server. */
export interface MediaDevice {
  /** Takes what the call's router speaks, and answers what this device can receive. */
  load(routerRtpCapabilities: MediaRtpCapabilities): Promise<MediaRtpCapabilities>;
  /** Whether this device has a format of the call to send audio or video in, or, where `among` names video codecs, one of those. Asked once it is loaded. */
  canProduce(kind: "audio" | "video", among?: readonly string[]): boolean;
  /** Updates the ICE transport policy for subsequent transports (returns true if changed, false if unsupported/unchanged). */
  setIceTransportPolicy?(policy: RTCIceTransportPolicy): boolean | void;
  sendTransport(description: TransportDescription, handlers: TransportHandlers & { produce(source: TrackSource, rtpParameters: MediaRtpParameters): Promise<string> }): DeviceSendTransport;
  recvTransport(description: TransportDescription, handlers: TransportHandlers & { galleryChanged?(): void }): DeviceRecvTransport;
}

/**
 * `connecting`: the session is being opened. `live`: media can be published and received. `reconnecting`: the
 * connection was lost, or the media is being placed again. `no_device`: this browser has no engine for a call's
 * media, or it could not be loaded, so the page follows the call and carries no media. `unsupported`: the device has
 * none of the codecs a call carries. `ended`: the session is over, with the reason.
 */
export type MediaPhase = "connecting" | "live" | "reconnecting" | "no_device" | "unsupported" | "ended";
/** Why a track is not shown: this device lacks its codec, it is one video too many, or it could not be set up. */
export type TrackProblem = "unsupported_codec" | "limit" | "failed";
export interface RemoteTrack { producer: ProducerView; track?: MediaStreamTrack; problem?: TrackProblem }
export interface CallMediaState {
  phase: MediaPhase;
  /** Why the session ended, in the server's words. */
  reason?: string;
  /** Every track of the call, one's own too, as the server lists them. */
  producers: ProducerView[];
  /** The others' tracks, each with what is received of it or why nothing is. */
  remote: RemoteTrack[];
  /** What this device publishes. */
  local: Partial<Record<TrackSource, { producer: string; paused: boolean }>>;
  /** Sources that stopped without the person's asking, with why: `stopped` by a host, `policy`, `handover`. */
  stopped: Partial<Record<TrackSource, string>>;
  actions: CallAction[];
}

export interface CallMediaOptions {
  callId: string;
  endpointId: string;
  mediaEpoch: number;
  grant: string;
  /** The page's media device (device.ts), or none where this browser has no engine for it. */
  device?: MediaDevice;
  /** Joins the call again with the same endpoint after the connection was lost, for a new grant. Nothing: the call is over for this device. */
  rejoin(): Promise<{ grant: string; mediaEpoch: number } | undefined>;
  /** The call's people, rules or state changed: the page reads the call again. */
  onCallChanged?(): void;
  /** The call's live messages, as the server sends them to this device: captions among them (MA2). */
  onLive?(messages: CallLiveMessage[]): void;
  /** Called when ICE restart could not recover a transport, letting the caller escalate to relay-only policy (TRN-002). */
  onIceFallback?(): void;
  /** Opens the signaling channel; a test gives its own. */
  signaling?(options: SignalingOptions): Signaling;
  /** Waits between attempts to reconnect; a test does not wait. */
  delay?(ms: number): Promise<void>;
  /** The time in milliseconds; a test gives its own. */
  now?(): number;
  /** How long a restarted ICE may take to connect again, and how long a disconnected one is waited for, in milliseconds. */
  iceWaits?: { restart: number; disconnected: number };
}
export interface CallMedia {
  state(): CallMediaState;
  subscribe(listener: () => void): () => void;
  /** Publishes a track the page captured. Refused where the call does not let this person publish it. */
  publish(source: TrackSource, track: MediaStreamTrack): Promise<void>;
  /** Stops publishing a source. The page stops capturing it. */
  unpublish(source: TrackSource): Promise<void>;
  /** Sends nothing of a published source for now, at once. Its track stays the page's. */
  pause(source: TrackSource): Promise<void>;
  /** Sends a paused source again, once the server agrees: it refuses what the call's rules no longer allow (RTC-012). */
  resume(source: TrackSource): Promise<void>;
  /** Sends another track from the same producer, as when a phone turns to its other camera (RTC-011). */
  replace(source: TrackSource, track: MediaStreamTrack): Promise<void>;
  /** Leaves the call's media and closes the session. Leaving the call itself is the page's `rtc.call.leave`. */
  leave(): Promise<void>;
}

const RETRIES = [1000, 2000, 4000];
/** How long a producer's end is waited for before its track is published again. The server says it at once; this only keeps a lost word from holding the rest up. */
const END_WAIT = 2000;
/** Within this long, a device whose connection to the media keeps failing is set up again as often as `RETRIES` is long. */
const RENEW_WINDOW = 60_000;
/**
 * A disconnected peer connection often comes back by itself within a moment; one that does not is restarted. A
 * restart that has not connected again within its wait is given up for setting everything up anew. Both are ours,
 * not a published default, and are to be measured with R9.
 */
const ICE_WAITS = { restart: 10_000, disconnected: 2_000 };

/**
 * What this device publishes of a source. `closed`: it is being published again in another codec and has no producer
 * at the moment; to the page it is still on. `tries`: how often that failed so far.
 */
interface Published { producer: string; device: DeviceProducer; track: MediaStreamTrack; paused: boolean; closed?: true; tries?: number }

export function startCallMedia(options: CallMediaOptions): CallMedia {
  const { device, endpointId } = options;
  const open = options.signaling ?? openSignaling;
  const delay = options.delay ?? ((ms: number) => new Promise<void>((resolve) => setTimeout(resolve, ms)));
  const clock = options.now ?? Date.now;
  let renewals: number[] = [];
  let restarts: number[] = [];
  const waits = options.iceWaits ?? ICE_WAITS;
  /** By transport: how its own connection is, as the device last said. */
  const ice = new Map<string, "connected" | "disconnected" | "failed">();
  /** By transport: the restart under way, given up when its wait runs out. */
  const restarting = new Map<string, ReturnType<typeof setTimeout>>();
  const waiting = new Map<string, ReturnType<typeof setTimeout>>();
  const listeners = new Set<() => void>();
  let signaling: Signaling | undefined;
  let phase: MediaPhase = "connecting";
  let reason: string | undefined;
  let producers: ProducerView[] = [];
  let actions: CallAction[] = [];
  let version = 0;
  let left = false;
  let capabilities: MediaRtpCapabilities | undefined;
  let recv: { id: string; transport: DeviceRecvTransport } | undefined;
  let send: { id: string; transport: DeviceSendTransport } | undefined;
  /** By producer: the consumer this device has of it and its track, or why it has none. */
  const received = new Map<string, { consumer?: string; device?: DeviceConsumer; track?: MediaStreamTrack; problem?: TrackProblem }>();
  // Only the subscribed videos count toward the grid. Waiting participants can greatly outnumber them.
  const playingVideos = new Map<string, TrackSource>();
  /** By source: what this device publishes. The track is kept to publish it again after the media was placed again. */
  const published = new Map<TrackSource, Published>();
  /** The video codecs every receiving device of the call has, as the server last said (RTC-031). */
  let shared: readonly string[] = CALL_CODECS.video;
  /** By producer: called once the server said it is gone, for one this device closed to publish its track again. */
  const ending = new Map<string, () => void>();
  const stopped: Partial<Record<TrackSource, string>> = {};
  let snapshotState: CallMediaState | undefined;

  const changed = () => { snapshotState = undefined; for (const listener of [...listeners]) listener(); };
  // Negotiation is one thing after another: a step that waits for the server holds the ones behind it.
  let steps: Promise<void> = Promise.resolve();
  const step = <T>(work: () => Promise<T>): Promise<T> => {
    const next = steps.then(work);
    steps = next.then(() => undefined, () => undefined);
    return next;
  };

  // Closing a transport closes what was made on it, at the device as at the server.
  function tearDown() {
    for (const timer of [...restarting.values(), ...waiting.values()]) clearTimeout(timer);
    restarting.clear(); waiting.clear(); ice.clear();
    try { recv?.transport.close(); } catch { /* It is given up either way. */ }
    try { send?.transport.close(); } catch { /* It is given up either way. */ }
    recv = undefined; send = undefined;
    received.clear();
    playingVideos.clear();
  }
  /** A track that is no longer received is given up at the device too, so that nothing of it stays open. */
  function forget(producer: string) {
    const entry = received.get(producer);
    received.delete(producer);
    playingVideos.delete(producer);
    try { entry?.device?.close(); } catch { /* Its transport is gone already. */ }
  }
  const unavailable = () => new SignalingRefused({ code: "unavailable", message: "Audio and video are not set up for this call yet.", reason: "media_unavailable" });
  function take(snapshot: SignalingSnapshot) {
    producers = snapshot.producers;
    actions = snapshot.you.actions;
    version = snapshot.mediaVersion;
    shared = snapshot.codecs.video;
    if (signaling) signaling.mediaEpoch = snapshot.mediaEpoch;
  }

  function videoPlacesUsed(source: TrackSource) {
    let used = 0;
    for (const other of playingVideos.values()) if (other === source) used++;
    return used;
  }

  /** Receives a track: the consumer first, then its track from the device, and only then its resume (RTC-030). */
  async function receive(producer: ProducerView, initial = false) {
    const onto = recv;
    if (!onto || !signaling || producer.endpoint === endpointId) return;
    const previous = received.get(producer.id);
    if (previous && previous.problem !== "limit") return;
    // Keep the producer in the roster, but wait for resume before negotiating a muted track.
    // A track already subscribed stays connected through short pauses.
    if (producer.paused) return;
    if (producer.kind === "video" && videoPlacesUsed(producer.source) >= CALL_DEFAULTS.videos) {
      if (!previous) {
        received.set(producer.id, { problem: "limit" });
        if (!initial) changed();
      }
      return;
    }
    const entry = {};
    received.set(producer.id, entry);
    const channel = signaling;
    let asked: string | undefined;
    let made: DeviceConsumer | undefined;
    try {
      const { consumer } = await channel.request("consumer.create", { transport: onto.id, producer: producer.id });
      asked = consumer.id;
      made = await onto.transport.consume(consumer);
      await channel.request("consumer.resume", { consumer: consumer.id });
      // Only what is still wanted is kept: the track may have ended, or the media been set up anew, meanwhile.
      if (received.get(producer.id) === entry) {
        received.set(producer.id, { consumer: consumer.id, device: made, track: made.track });
        if (producer.kind === "video") playingVideos.set(producer.id, producer.source);
        made = undefined;
        asked = undefined;
      }
    } catch (error) {
      // The server refuses a track this device has no codec for; the device's own engine may be the one to say so.
      const refused = error instanceof SignalingRefused ? error.reason : (error as Error)?.name === "UnsupportedError" ? "unsupported_codec" : undefined;
      // A track that ended meanwhile is simply gone; one this device cannot use says so on its tile.
      if (received.get(producer.id) !== entry) { /* Its place was taken or given up: nothing to say of it. */ }
      else if (refused === "stale_epoch" || (error instanceof SignalingRefused && error.code === "not_found")) received.delete(producer.id);
      else received.set(producer.id, { problem: refused === "unsupported_codec" ? "unsupported_codec" : refused === "limit" ? "limit" : "failed" });
    }
    // What was made and is not kept is given up on both sides, so that no consumer stays behind paused.
    try { made?.close(); } catch { /* Its transport is gone already. */ }
    if (asked && signaling === channel) await channel.request("consumer.close", { consumer: asked }).catch(() => undefined);
    changed();
  }
  /** The producer the server made for a source, as the device's transport was answered while it produced. */
  const producerOf = new Map<TrackSource, string>();
  /** Sources that are published paused: the server is told with the producer, so that not one packet is forwarded. */
  const startPaused = new Set<TrackSource>();
  async function sending() {
    if (send) return send;
    const { transport } = await signaling!.request("transport.create", { direction: "send" });
    send = { id: transport.id, transport: device!.sendTransport(transport, {
      connect: async (dtlsParameters) => { await signaling!.request("transport.connect", { transport: transport.id, dtlsParameters }); },
      produce: async (source, rtpParameters) => {
        const { producer } = await signaling!.request("producer.create", { transport: transport.id, source, rtpParameters, ...(startPaused.has(source) ? { paused: true } : {}) });
        producerOf.set(source, producer);
        return producer;
      },
      ...watching(transport.id),
    }) };
    return send;
  }
  /**
   * Publishes a track: the device connects the sending transport when it first needs it, then asks for the producer.
   * `before`: what the track was sent in until now. It stays with it where everyone still has it, so that a call whose
   * people come and go does not change it back and forth.
   */
  async function produce(source: TrackSource, track: MediaStreamTrack, paused = false, before?: string) {
    if (paused) startPaused.add(source); else startPaused.delete(source);
    const made = await (await sending()).transport.produce(track, source, before && shared.includes(before) ? [before] : shared);
    if (paused) made.pause();
    published.set(source, { producer: producerOf.get(source) ?? "", device: made, track, paused });
    delete stopped[source];
  }

  /** Whether a source is to be published again: it is sent in what someone in the call cannot receive and this device can do better, or that was begun and not finished. */
  const outdated = (source: TrackSource, local: Published) => local.closed ||
    (kindOfSource(source) === "video" && !!local.device.codec && !shared.includes(local.device.codec) && !!device?.canProduce("video", shared));
  /** Publishes again what is sent in a codec that not everyone in the call can receive any more (RTC-031). */
  async function recode() {
    for (const [source, local] of [...published]) if (published.get(source) === local && outdated(source, local)) await publishAgain(source, local);
  }
  async function publishAgain(source: TrackSource, local: Published) {
    const channel = signaling, onto = send;
    // Until the connection is back there is nobody to ask, and a track that ended is about to be replaced: both look here again.
    const ready = () => !left && phase === "live" && !!channel && signaling === channel && !!onto && send === onto;
    if (!ready() || local.track.readyState === "ended") return;
    try {
      // Nothing more is sent in the old codec. The server may also hold a producer of this source whose answer was lost.
      local.closed = true;
      try { local.device.close(); } catch { /* Closed already. */ }
      const known = producers.filter((producer) => producer.endpoint === endpointId && producer.source === source).map((producer) => producer.id);
      for (const id of new Set([local.producer, ...known])) if (id) {
        // Its end is waited for, not only the answer: a host may have stopped it just before, and that is not undone here (RTC-012).
        let timer: ReturnType<typeof setTimeout> | undefined;
        const gone = known.includes(id) ? new Promise<void>((resolve) => { ending.set(id, resolve); timer = setTimeout(resolve, END_WAIT); }) : undefined;
        try { await channel!.request("producer.close", { producer: id }); await gone; } finally { clearTimeout(timer); ending.delete(id); }
      }
      if (published.get(source) !== local || !ready()) return;
      await produce(source, local.track, local.paused, local.device.codec);
    } catch (error) {
      // Stopped, turned off or left meanwhile: there is nothing to publish. Cut off: the resumed session goes on with it.
      if (published.get(source) !== local || !ready()) return;
      if ((local.track.readyState as MediaStreamTrackState) === "ended") return;
      const refused = error instanceof SignalingRefused ? error : undefined;
      const tries = local.tries ?? 0;
      // What passes by itself, or is followed by a change that sets everything up again: the media was placed anew, a transport went.
      const passing = refused?.retryable || refused?.code === "unavailable" || refused?.code === "not_found" || refused?.reason === "stale_epoch";
      if (passing && tries < RETRIES.length) {
        local.tries = tries + 1;
        void delay(RETRIES[tries]).then(() => step(recode));
        return;
      }
      published.delete(source);
      stopped[source] = refused?.reason === "stopped" ? "policy" : "failed";
    } finally { changed(); }
  }

  /** Sets the media up from a snapshot: the device, the receiving transport, every track, and what was published. */
  async function negotiate(snapshot: SignalingSnapshot) {
    take(snapshot);
    if (!device) { phase = "no_device"; return changed(); }
    capabilities ??= await device.load(snapshot.routerRtpCapabilities);
    const usable = supportedCodecs(capabilities);
    if (!usable.audio.length && !usable.video.length) { phase = "unsupported"; return changed(); }
    const description = (await signaling!.request("transport.create", { direction: "recv", rtpCapabilities: capabilities })).transport;
    recv = { id: description.id, transport: device.recvTransport(description, {
      connect: async (dtlsParameters) => { await signaling!.request("transport.connect", { transport: description.id, dtlsParameters }); },
      ...watching(description.id), galleryChanged: changed,
    }) };
    phase = "live";
    changed();
    for (const producer of snapshot.producers) await receive(producer, true);
    // What this device was publishing is published again, paused if it was: the tracks are still the page's.
    for (const [source, local] of [...published]) {
      published.delete(source);
      await produce(source, local.track, local.paused, local.device.codec).catch(() => { stopped[source] = "failed"; });
    }
    changed();
  }

  function apply(event: SignalingEvent) {
    if (!signaling) return;
    for (const change of event.changes) {
      if (change.type === "media.epoch") {
        // Everything of the old epoch is gone at the server: set it up again from what the call is now.
        signaling.mediaEpoch = change.mediaEpoch;
        tearDown();
        if (device) phase = "reconnecting";
        void step(async () => {
          const synced = await signaling!.request("session.sync", {});
          if (synced.snapshot) await negotiate(synced.snapshot);
        }).catch(failed);
      } else if (change.type === "producer.added" || change.type === "producer.changed") {
        // Muting and resuming a camera must not reorder the entire grid.
        const position = producers.findIndex(producer => producer.id === change.producer.id);
        producers = producers.slice();
        producers[position < 0 ? producers.length : position] = change.producer;
        // Whether one's own source is paused is this device's to say: the server's word of it may be an older one.
        const own = change.producer.endpoint === endpointId ? published.get(change.producer.source) : undefined;
        if (own) own.producer = change.producer.id;
        else void step(() => receive(change.producer));
      } else if (change.type === "producer.removed") {
        const gone = producers.find((producer) => producer.id === change.producer);
        producers = producers.filter((producer) => producer.id !== change.producer);
        const freed = gone?.kind === "video" && received.get(gone.id)?.consumer;
        forget(change.producer);
        if (gone && freed) {
          // Cameras and screens have separate budgets. A limited tile may now fit.
          void step(async () => {
            for (const candidate of producers) {
              if (candidate.source !== gone.source || candidate.paused || received.get(candidate.id)?.problem !== "limit") continue;
              if (videoPlacesUsed(candidate.source) >= CALL_DEFAULTS.videos) break;
              await receive(candidate);
            }
          });
        }
        const local = gone?.endpoint === endpointId ? published.get(gone.source) : undefined;
        // Closed by this device to publish its track again: the source is still on.
        const again = change.reason === "closed" && local?.closed;
        if (gone && local && !again && (local.producer === gone.id || !local.producer)) {
          // Not by this device's asking: a host stopped it, the rules changed, the seat moved. The page stops capturing.
          try { local.device.close(); } catch { /* Closed at the server already. */ }
          published.delete(gone.source);
          if (change.reason !== "closed") stopped[gone.source] = change.reason;
        }
        ending.get(change.producer)?.();
      } else if (change.type === "consumer.closed") {
        if (received.get(change.producer)?.consumer === change.consumer) forget(change.producer);
      } else if (change.type === "transport.closed") {
        // The connection of a transport was lost at the server. Recovering it properly is R4's; here it is set up again.
        if (recv?.id === change.transport) {
          try { recv.transport.close(); } catch { /* Lost already. */ }
          recv = undefined;
          received.clear();
          playingVideos.clear();
          phase = "reconnecting";
          void step(async () => { const synced = await signaling!.request("session.sync", {}); if (synced.snapshot) await negotiate(synced.snapshot); }).catch(failed);
        } else if (send?.id === change.transport) {
          try { send.transport.close(); } catch { /* Lost already. */ }
          for (const [source] of published) stopped[source] = change.reason;
          published.clear();
          send = undefined;
        }
      } else if (change.type === "codecs.changed") {
        shared = change.codecs.video;
        // Also when nothing is published yet: a camera may be on its way out in what was right a moment ago.
        void step(recode);
      } else if (change.type === "call.changed") options.onCallChanged?.();
    }
    version = Math.max(version, event.mediaVersion);
    changed();
  }

  function failed(error: unknown) {
    if (left || phase === "ended") return;
    // A request that found the session gone ends it; anything else leaves the call followed, without media.
    if (error instanceof SignalingRefused && error.reason === "stale_session") { phase = "ended"; reason = error.message; }
    changed();
  }

  async function connect(grant: string, mediaEpoch: number, resume: boolean) {
    const channel = open({
      callId: options.callId, endpointId, mediaEpoch,
      onChanges: (event) => { if (signaling === channel) apply(event); },
      onLive: (event) => { if (signaling === channel) options.onLive?.(event.messages); },
      onClosed: (error) => { if (signaling === channel) void lost(error); },
    });
    signaling = channel;
    const kept = resume && !!recv;
    const snapshot = await channel.request("session.open", { grant, ...(kept ? { resume: true } : {}) });
    const mine = new Set(snapshot.own.transports.map((transport) => transport.id));
    if (kept && snapshot.mediaEpoch === mediaEpoch && recv && mine.has(recv.id) && (!send || mine.has(send.id))) {
      // The server kept what this device has: only what changed meanwhile is caught up with.
      take(snapshot);
      const current = new Set(snapshot.producers.map(producer => producer.id));
      for (const id of received.keys()) if (!current.has(id)) forget(id);
      phase = "live";
      changed();
      for (const producer of snapshot.producers) await receive(producer);
      // What failed while signaling was away is restarted now that the server can be asked.
      for (const [id, state] of [...ice]) if (state !== "connected") renew(id);
      await recode();
      return;
    }
    tearDown();
    await negotiate(snapshot);
  }

  /** What a transport's own connection tells the session. */
  function watching(id: string): Pick<TransportHandlers, "failed" | "disconnected" | "connected"> {
    // A transport given up already has nothing left to say.
    const current = () => recv?.id === id || send?.id === id;
    return {
      failed: () => { if (!current()) return; ice.set(id, "failed"); renew(id); },
      disconnected: () => {
        if (!current()) return;
        ice.set(id, "disconnected");
        if (waiting.has(id) || restarting.has(id)) return;
        // It may come back by itself; if it does not, it is restarted.
        const timer = setTimeout(() => { waiting.delete(id); if (ice.get(id) === "disconnected") renew(id); }, waits.disconnected);
        waiting.set(id, timer);
      },
      connected: () => {
        if (!current()) return;
        ice.set(id, "connected");
        clearTimeout(waiting.get(id)); waiting.delete(id);
        const restarted = restarting.get(id);
        if (restarted === undefined) return;
        clearTimeout(restarted);
        restarting.delete(id);
        if (!restarting.size && phase === "reconnecting" && signaling) { phase = "live"; changed(); void step(recode); }
      },
    };
  }

  /**
   * The device's own connection to the media failed or stayed disconnected, while signaling went on, as when its
   * network changed (RTC-034). First ICE is restarted on the same transport, with credentials made now; where that is
   * not possible or does not bring it back in time, everything is set up anew (`rebuild`).
   */
  function renew(transport: string) {
    if (left || phase === "ended" || restarting.has(transport)) return;
    const target = recv?.id === transport ? recv.transport : send?.id === transport ? send.transport : undefined;
    if (!target) return;
    const at = clock();
    restarts = restarts.filter((earlier) => at - earlier < RENEW_WINDOW);
    const channel = signaling;
    // Signaling is away too: the transport is restarted once the session is resumed (connect).
    if (!channel) return;
    if (!target.restartIce || restarts.length >= RETRIES.length) return rebuild(transport);
    restarts.push(at);
    phase = "reconnecting";
    changed();
    const limit = setTimeout(() => { if (restarting.get(transport) === limit) { restarting.delete(transport); rebuild(transport); } }, waits.restart);
    restarting.set(transport, limit);
    channel.request("transport.restartIce", { transport })
      .then(({ iceParameters, iceServers }) => target.restartIce!(iceParameters, iceServers))
      .catch(() => {
        // The server or the device could not restart it: set up anew, unless it was given up meanwhile.
        if (restarting.get(transport) !== limit) return;
        clearTimeout(limit);
        restarting.delete(transport);
        rebuild(transport);
      });
  }

  /**
   * Sets the media up anew: the endpoint joins again and opens without `resume`, so that the server closes what it
   * had, and everything is made again with the tracks the page still holds.
   */
  function rebuild(transport: string) {
    if (left || phase === "ended" || (recv?.id !== transport && send?.id !== transport)) return;
    const channel = signaling;
    signaling = undefined;
    tearDown();
    channel?.close();
    // Where the media cannot be reached at all, as behind a network that lets none of it through, setting it up
    // again fails the same way: after as many tries in a minute as a lost connection gets, the session says it is over.
    const at = clock();
    renewals = [...renewals.filter((earlier) => at - earlier < RENEW_WINDOW), at];
    if (renewals.length > RETRIES.length) {
      phase = "ended";
      reason = undefined;
      return changed();
    }
    if (device?.setIceTransportPolicy?.("relay")) options.onIceFallback?.();
    void lost();
  }

  async function lost(error?: { message: string }) {
    signaling = undefined;
    if (left) return;
    if (error) { phase = "ended"; reason = error.message; tearDown(); return changed(); }
    phase = "reconnecting";
    changed();
    for (const wait of RETRIES) {
      await delay(wait);
      if (left) return;
      try {
        const again = await options.rejoin();
        if (!again) break;
        await step(() => connect(again.grant, again.mediaEpoch, true));
        return;
      } catch { /* Tried again after a longer wait. */ }
    }
    if (left) return;
    phase = "ended";
    reason = undefined;
    tearDown();
    changed();
  }

  void step(() => connect(options.grant, options.mediaEpoch, false)).catch((error: unknown) => {
    if (left) return;
    phase = "ended";
    reason = error instanceof Error ? error.message : undefined;
    changed();
  });

  return {
    state() {
      snapshotState ??= {
        phase, ...(reason ? { reason } : {}), producers, actions, stopped: { ...stopped },
        remote: producers.filter((producer) => producer.endpoint !== endpointId).map((producer) => {
          const entry = received.get(producer.id);
          return { producer, ...(entry?.track && !entry.device?.held?.() ? { track: entry.track } : {}), ...(entry?.problem ? { problem: entry.problem } : {}) };
        }),
        local: Object.fromEntries([...published].map(([source, local]) => [source, { producer: local.producer, paused: local.paused }])),
      };
      return snapshotState;
    },
    subscribe(listener) { listeners.add(listener); return () => { listeners.delete(listener); }; },
    publish: (source, track) => step(async () => {
      if (!device || phase !== "live" || !signaling) throw unavailable();
      if (published.has(source)) return;
      // Nothing transcodes: a device without a format of the call for this kind says so, and asks nothing (RTC-031).
      if (!device.canProduce(kindOfSource(source))) throw new SignalingRefused({ code: "unsupported", message: "This browser has no format calls use to send this.", reason: "unsupported_codec" });
      try { await produce(source, track); } finally { changed(); }
    }),
    unpublish: (source) => step(async () => {
      const local = published.get(source);
      if (!local) return;
      published.delete(source);
      try { local.device.close(); } catch { /* Gone already. */ }
      changed();
      if (local.producer && signaling) await signaling.request("producer.close", { producer: local.producer }).catch(() => undefined);
    }),
    pause: (source) => step(async () => {
      const local = published.get(source);
      if (!local || local.paused) return;
      // Nothing more is sent from this moment, whatever becomes of the request.
      local.device.pause();
      local.paused = true;
      changed();
      if (local.producer && signaling && !local.closed) await signaling.request("producer.pause", { producer: local.producer });
    }),
    resume: (source) => step(async () => {
      const local = published.get(source);
      if (!local || !local.paused) return;
      if (phase !== "live" || !signaling) throw unavailable();
      if (local.closed) {
        // It has no producer to resume. The server is asked when the track is published again, no longer paused.
        local.track.enabled = true;
        local.paused = false;
        await publishAgain(source, local);
        return;
      }
      if (local.producer) await signaling.request("producer.resume", { producer: local.producer });
      // It may have been stopped while the server was asked: then there is nothing to send again.
      if (published.get(source) !== local) return;
      local.device.resume();
      local.paused = false;
      changed();
    }),
    replace: (source, track) => step(async () => {
      const local = published.get(source);
      if (!local) throw unavailable();
      // While a camera is changed its old track is over already, so a change of codec that came meanwhile waits for the new one.
      if (!local.closed) await local.device.replace(track);
      local.track = track;
      if (outdated(source, local)) await publishAgain(source, local);
    }),
    async leave() {
      left = true;
      const channel = signaling;
      signaling = undefined;
      tearDown();
      published.clear();
      phase = "ended";
      changed();
      if (channel) { await channel.request("session.leave", {}).catch(() => undefined); channel.close(); }
    },
  };
}
