/*
 * Records how mediasoup-client negotiates a call, for the tests of the desktop client, which negotiates in Rust.
 *
 *   node --experimental-strip-types scripts/desktop-negotiation.ts
 *
 * It writes three files to `apps/desktop/calls/tests/negotiation`:
 *
 * - `rules.json`: what the library's rules (`ortc`, `h264-profile-level-id`) make of fixed capabilities.
 * - `sending.json`, `receiving.json`: the page's own media device (modules/meet/client/call/device.ts) driven through a
 *   call in the installed Chrome. Every call on the peer connection is written down with what the browser answered,
 *   and everything asked of the server. The Rust side is given the browser's answers and must make the same calls.
 *
 * The browser makes new random names each time, so recording again changes the files and not what they check. No
 * connection is made: the addresses in the descriptions are of the documentation networks.
 */
import { writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { chromium } from "@playwright/test";
import { build } from "vite";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const here = join(root, "apps/desktop/calls/tests/negotiation");
const require = createRequire(join(root, "package.json"));
const library = dirname(require.resolve("mediasoup-client"));
const ortc = require(join(library, "ortc.js"));
const write = (name: string, value: unknown) => writeFileSync(join(here, name), JSON.stringify(value, null, 1) + "\n");
const copy = <T>(value: T): T => JSON.parse(JSON.stringify(value)) as T;

const feedback = [{ type: "nack" }, { type: "nack", parameter: "pli" }, { type: "ccm", parameter: "fir" }, { type: "goog-remb" }, { type: "transport-cc" }];
const h264 = (preferredPayloadType: number, profile: string | undefined, more: Record<string, unknown> = {}) =>
  ({ kind: "video", mimeType: "video/H264", clockRate: 90000, preferredPayloadType, parameters: { "packetization-mode": 1, "level-asymmetry-allowed": 1, ...(profile ? { "profile-level-id": profile } : {}), ...more }, rtcpFeedback: feedback });
const rtx = (preferredPayloadType: number, apt: number) => ({ kind: "video", mimeType: "video/rtx", clockRate: 90000, preferredPayloadType, parameters: { apt }, rtcpFeedback: [] });
const transportWide = "http://www.ietf.org/id/draft-holmer-rmcat-transport-wide-cc-extensions-01";
const sendTime = "http://www.webrtc.org/experiments/rtp-hdrext/abs-send-time";

/** The codecs of services/media, as a router of mediasoup describes them. */
const router = {
  codecs: [
    { kind: "audio", mimeType: "audio/opus", clockRate: 48000, channels: 2, preferredPayloadType: 100, parameters: {}, rtcpFeedback: [{ type: "nack" }, { type: "transport-cc" }] },
    { kind: "video", mimeType: "video/VP8", clockRate: 90000, preferredPayloadType: 101, parameters: {}, rtcpFeedback: feedback },
    rtx(102, 101),
    h264(103, "42e01f"),
    rtx(104, 103),
  ],
  headerExtensions: [
    { kind: "audio", uri: "urn:ietf:params:rtp-hdrext:sdes:mid", preferredId: 1, preferredEncrypt: false, direction: "sendrecv" },
    { kind: "video", uri: "urn:ietf:params:rtp-hdrext:sdes:mid", preferredId: 1, preferredEncrypt: false, direction: "sendrecv" },
    { kind: "video", uri: "urn:ietf:params:rtp-hdrext:sdes:rtp-stream-id", preferredId: 2, preferredEncrypt: false, direction: "recvonly" },
    { kind: "video", uri: "urn:ietf:params:rtp-hdrext:sdes:repaired-rtp-stream-id", preferredId: 3, preferredEncrypt: false, direction: "recvonly" },
    { kind: "audio", uri: sendTime, preferredId: 4, preferredEncrypt: false, direction: "sendrecv" },
    { kind: "video", uri: sendTime, preferredId: 4, preferredEncrypt: false, direction: "sendrecv" },
    { kind: "audio", uri: transportWide, preferredId: 5, preferredEncrypt: false, direction: "recvonly" },
    { kind: "video", uri: transportWide, preferredId: 5, preferredEncrypt: false, direction: "sendrecv" },
    { kind: "video", uri: "https://aomediacodec.github.io/av1-rtp-spec/#dependency-descriptor-rtp-header-extension", preferredId: 8, preferredEncrypt: false, direction: "sendrecv" },
    { kind: "audio", uri: "urn:ietf:params:rtp-hdrext:ssrc-audio-level", preferredId: 10, preferredEncrypt: false, direction: "sendrecv" },
    { kind: "video", uri: "urn:3gpp:video-orientation", preferredId: 11, preferredEncrypt: false, direction: "sendrecv" },
    { kind: "video", uri: "urn:ietf:params:rtp-hdrext:toffset", preferredId: 12, preferredEncrypt: false, direction: "sendrecv" },
    { kind: "audio", uri: "http://www.webrtc.org/experiments/rtp-hdrext/abs-capture-time", preferredId: 13, preferredEncrypt: false, direction: "sendrecv" },
    { kind: "video", uri: "http://www.webrtc.org/experiments/rtp-hdrext/abs-capture-time", preferredId: 13, preferredEncrypt: false, direction: "sendrecv" },
    { kind: "video", uri: "http://www.webrtc.org/experiments/rtp-hdrext/playout-delay", preferredId: 14, preferredEncrypt: false, direction: "sendrecv" },
  ],
};

/** What another device has, each made to meet one rule of the matching. */
const locals: Record<string, { codecs: unknown[]; headerExtensions: unknown[] }> = {
  "the profile's level is the device's where both allow levels to differ": {
    codecs: [h264(40, "42e033"), rtx(41, 40), h264(42, "640c1f"), { ...router.codecs[0], preferredPayloadType: 111 }],
    headerExtensions: [{ kind: "video", uri: transportWide, preferredId: 7 }, { kind: "audio", uri: sendTime, preferredId: 6 }, { kind: "video", uri: sendTime, preferredId: 9 }],
  },
  "and the lower one where one does not": { codecs: [h264(40, "42001e", { "level-asymmetry-allowed": 0 }), h264(41, "42e01e", { "level-asymmetry-allowed": 0 })], headerExtensions: [] },
  "a missing profile is the constrained baseline": { codecs: [h264(40, undefined)], headerExtensions: [] },
  "another packetization is another codec": { codecs: [h264(40, "42e01f", { "packetization-mode": 0 }), { kind: "audio", mimeType: "audio/opus", clockRate: 48000, preferredPayloadType: 9 }], headerExtensions: [] },
  "retransmission needs both sides": { codecs: [{ ...router.codecs[1], preferredPayloadType: 96, rtcpFeedback: [{ type: "nack" }, { type: "goog-remb" }] }, rtx(97, 99)], headerExtensions: [{ kind: "video", uri: sendTime, preferredId: 3 }] },
  "names are compared without their case": { codecs: [{ ...router.codecs[1], mimeType: "Video/vp8", preferredPayloadType: 96 }, { ...router.codecs[2], mimeType: "video/RTX", preferredPayloadType: 97, parameters: { apt: 96 } }], headerExtensions: [{ kind: "audio", uri: "urn:ietf:params:rtp-hdrext:sdes:mid", preferredId: 2 }] },
};

function rules() {
  return Object.entries(locals).map(([name, local]) => {
    const own = copy(local), theirs = copy(router);
    ortc.validateAndNormalizeRtpCapabilities(own);
    ortc.validateAndNormalizeRtpCapabilities(theirs);
    const extended = ortc.getExtendedRtpCapabilities(own, theirs, false);
    const kinds = Object.fromEntries((["audio", "video"] as const).map(kind => {
      const reduced = (parameters: { codecs: unknown[] }) => parameters.codecs.length ? { ...parameters, codecs: ortc.reduceCodecs(parameters.codecs, undefined) } : parameters;
      return [kind, {
        sending: copy(reduced(ortc.getSendingRtpParameters(kind, extended))), answering: copy(reduced(ortc.getSendingRemoteRtpParameters(kind, extended))),
      }];
    }));
    return { name, local, router, receives: copy(ortc.getRecvRtpCapabilities(extended)), sends: copy(ortc.getSendRtpCapabilities(extended)), ...kinds };
  });
}

/** Runs in the browser, before the page's device is loaded: writes down what is called on a peer connection. */
function listen() {
  const log: Record<string, unknown>[] = [];
  const numbers = new WeakMap<object, number>();
  const note = (row: Record<string, unknown>) => { log.push(row); return row; };
  const Native = RTCPeerConnection;
  // Candidates and ports are this computer's own and are not kept.
  const bare = (sdp?: string) => sdp?.replace(/a=(candidate:.*|end-of-candidates)\r\n/g, "").replace(/^c=.*$/gm, "c=IN IP4 0.0.0.0").replace(/^(m=\w+) [1-9]\d* /gm, "$1 9 ").replace(/^a=rtcp:.*$/gm, "a=rtcp:9 IN IP4 0.0.0.0");
  const middles = (connection: RTCPeerConnection) => connection.getTransceivers().map(row => ({ mid: row.mid, receives: row.receiver.track.id }));
  let made = 0;
  const describe = (init: RTCConfiguration | undefined) => ({ servers: init?.iceServers ?? [], policy: init?.iceTransportPolicy ?? "all" });
  class Recorded extends Native {
    constructor(init?: RTCConfiguration) {
      super(init);
      numbers.set(this, ++made);
      note({ on: made, call: "new", ...describe(init) });
    }
    addTransceiver(what: MediaStreamTrack | string, init?: RTCRtpTransceiverInit) {
      const row = note({ on: numbers.get(this), call: "add", ...(typeof what === "string" ? { kind: what } : { kind: what.kind, track: what.id }), direction: init?.direction, encodings: init?.sendEncodings, stream: init?.streams?.[0]?.id });
      const transceiver = super.addTransceiver(what, init);
      const sender = transceiver.sender, replace = sender.replaceTrack.bind(sender), stop = transceiver.stop.bind(transceiver);
      sender.replaceTrack = (track: MediaStreamTrack | null) => { note({ on: row.on, call: "replace", mid: transceiver.mid, track: track?.id ?? null }); return replace(track); };
      transceiver.stop = () => { note({ on: row.on, call: "stop", mid: transceiver.mid }); stop(); };
      return transceiver;
    }
    removeTrack(sender: RTCRtpSender) {
      note({ on: numbers.get(this), call: "remove", mid: this.getTransceivers().find(row => row.sender === sender)?.mid });
      super.removeTrack(sender);
    }
    async createOffer(options?: RTCOfferOptions) {
      const row = note({ on: numbers.get(this), call: "offer", restart: options?.iceRestart === true });
      const answer = await super.createOffer(options);
      row.sdp = bare(answer.sdp);
      return answer as RTCSessionDescription;
    }
    async createAnswer() {
      const row = note({ on: numbers.get(this), call: "answer" });
      const answer = await super.createAnswer();
      row.sdp = bare(answer.sdp);
      return answer as RTCSessionDescription;
    }
    async setLocalDescription(description?: RTCLocalSessionDescriptionInit) {
      const row = note({ on: numbers.get(this), call: "local", type: description?.type, sdp: bare(description?.sdp) });
      await super.setLocalDescription(description);
      row.after = { local: bare(this.localDescription?.sdp), transceivers: middles(this) };
    }
    async setRemoteDescription(description: RTCSessionDescriptionInit) {
      const row = note({ on: numbers.get(this), call: "remote", type: description.type, sdp: description.sdp });
      await super.setRemoteDescription(description);
      row.after = { transceivers: middles(this) };
    }
    setConfiguration(init?: RTCConfiguration) { note({ on: numbers.get(this), call: "configure", ...describe(init) }); super.setConfiguration(init); }
    close() { note({ on: numbers.get(this), call: "close" }); super.close(); }
  }
  Object.assign(window, { RTCPeerConnection: Recorded, log, note });
  // The page sends two sizes of a camera from six cores on, whatever this computer has.
  Object.defineProperty(navigator, "hardwareConcurrency", { value: 8 });
}

const ice = (name: string) => ({ usernameFragment: name, password: "passwordOfTheTransport" + name, iceLite: true });
const transport = (id: string, direction: "send" | "recv", role: string) => ({
  id, direction, iceParameters: ice(id),
  iceCandidates: [
    { foundation: "udpcandidate", priority: 1076302079, ip: "192.0.2.10", address: "192.0.2.10", protocol: "udp", port: 44444, type: "host" },
    { foundation: "tcpcandidate", priority: 1076276479, ip: "192.0.2.10", address: "192.0.2.10", protocol: "tcp", port: 44445, type: "host", tcpType: "passive" },
  ],
  dtlsParameters: { role, fingerprints: [{ algorithm: "sha-1", value: Array(20).fill("0A").join(":") }, { algorithm: "sha-256", value: Array(32).fill("0B").join(":") }] },
});
const extensions = (kind: string, ...uris: string[]) => uris.map(uri => {
  const row = router.headerExtensions.find(entry => entry.kind === kind && entry.uri === uri)!;
  return { uri, id: row.preferredId, encrypt: false, parameters: {} };
});
const consumer = (id: string, mid: string, source: string, codec: number, ssrc: number) => {
  const kind = codec === 100 ? "audio" : "video", codecs = router.codecs.filter(row => row.preferredPayloadType === codec || (row.parameters as { apt?: number }).apt === codec);
  return {
    id, producer: "producer-" + id, participant: "p-" + id, endpoint: "e-" + id, source, kind, paused: true,
    rtpParameters: {
      mid,
      codecs: codecs.map(({ preferredPayloadType, kind: _, ...row }) => ({ ...row, payloadType: preferredPayloadType, ...(codec === 100 ? { parameters: { minptime: 10, useinbandfec: 1, "sprop-stereo": 1 }, rtcpFeedback: [] } : {}) })),
      headerExtensions: kind === "audio" ? extensions("audio", "urn:ietf:params:rtp-hdrext:sdes:mid", sendTime, "urn:ietf:params:rtp-hdrext:ssrc-audio-level")
        : extensions("video", "urn:ietf:params:rtp-hdrext:sdes:mid", sendTime, transportWide, "urn:3gpp:video-orientation"),
      encodings: [{ ssrc, ...(kind === "video" ? { rtx: { ssrc: ssrc + 1 }, scalabilityMode: "L1T3" } : {}) }],
      rtcp: { cname: "name-of-" + id, reducedSize: true, mux: true },
      ...(source === "screen" ? { msid: "shared-stream shared-track" } : {}),
    },
  };
};
const relay = { urls: ["turn:turn.example:3478?transport=udp", "stun:stun.example:3478"], username: "1800000000:desk", credential: "made-for-this-recording" };

/** Runs in the browser: the page's device through a call. */
async function play(given: { direction: "send" | "recv"; router: unknown; transport: unknown; again: unknown; relay: unknown; consumers: unknown[] }) {
  const { note, loadMediaDevice } = window as never as { note(row: Record<string, unknown>): void; loadMediaDevice(options: unknown): Promise<any> };
  const picture = (width: number, height: number) => {
    const canvas = document.createElement("canvas");
    Object.assign(canvas, { width, height });
    canvas.getContext("2d")!.fillRect(0, 0, width, height);
    return canvas.captureStream(5).getVideoTracks()[0];
  };
  const sound = () => new AudioContext().createMediaStreamDestination().stream.getAudioTracks()[0];
  const device = await loadMediaDevice({ meeting: true, iceServers: [given.relay] });
  note({ step: "load", answered: await device.load(given.router) });
  const wired = {
    connect: async (dtls: unknown) => note({ server: "connect", dtls: structuredClone(dtls) }),
    produce: async (source: string, parameters: unknown) => { note({ server: "produce", source, parameters: structuredClone(parameters) }); return "made-" + source; },
    failed() {}, disconnected() {}, connected() {},
  };
  // What a step leaves to be done behind it is done before the next one is written down.
  const settled = async () => { await new Promise(done => setTimeout(done, 300)); };
  if (given.direction === "send") {
    const send = device.sendTransport(given.transport, wired);
    const publish = async (source: string, track: MediaStreamTrack) => {
      const { width, height } = track.getSettings();
      note({ step: "publish", source, track: track.id, width, height });
      const made = await send.produce(track, source);
      await settled();
      return made;
    };
    const microphone = await publish("microphone", sound());
    const camera = await publish("camera", picture(1280, 720));
    const screen = await publish("screen", picture(1920, 1080));
    await publish("screen-audio", sound());
    const other = picture(1280, 720);
    note({ step: "replace", source: "camera", track: other.id });
    await camera.replace(other);
    for (const [source, made] of [["camera", camera], ["screen", screen], ["microphone", microphone]] as const) {
      note({ step: "close", source });
      made.close();
      await settled();
    }
    // A small camera is sent in one size, and takes the place of one that was closed.
    await publish("camera", picture(640, 360));
    await publish("microphone", sound());
    note({ step: "restart" });
    await send.restartIce(given.again, [given.relay]);
    note({ step: "end" });
    send.close();
  } else {
    const receive = device.recvTransport(given.transport, wired);
    const [microphone, camera, screen, later, voice] = given.consumers as { id: string }[];
    const take = async (...rows: { id: string }[]) => {
      note({ step: "receive", consumers: rows.map(row => row.id) });
      const made = await Promise.all(rows.map(row => receive.consume(row)));
      await settled();
      return made;
    };
    const [first] = await take(microphone);
    const [second] = await take(camera, screen);
    note({ step: "close", consumers: [camera.id] });
    second.close();
    await settled();
    await take(later);
    note({ step: "close", consumers: [microphone.id] });
    first.close();
    await settled();
    await take(voice);
    note({ step: "restart" });
    await receive.restartIce(given.again);
    note({ step: "end" });
    receive.close();
  }
}

write("rules.json", rules());
const bundle = await build({
  root, configFile: false, logLevel: "warn", mode: "development",
  build: { write: false, minify: false, rollupOptions: { input: join(root, "modules/meet/client/call/device.ts"), preserveEntrySignatures: "strict", output: { format: "iife", name: "bundled", inlineDynamicImports: true } } },
}) as unknown as { output: { code: string }[] };
const code = (Array.isArray(bundle) ? bundle[0] : bundle).output[0].code as string;
const browser = await chromium.launch({ channel: "chrome", args: ["--autoplay-policy=no-user-gesture-required"] });
try {
  for (const direction of ["send", "recv"] as const) {
    const page = await browser.newPage();
    await page.route("**/*", route => route.fulfill({ contentType: "text/html", body: "<!doctype html>" }));
    await page.goto("http://localhost/");
    await page.evaluate(listen);
    await page.addScriptTag({ content: `${code}\nwindow.loadMediaDevice = bundled.loadMediaDevice;` });
    const given = {
      direction, router, transport: transport(direction + "One", direction, direction === "send" ? "auto" : "server"), again: ice(direction + "Two"), relay,
      consumers: [consumer("ada", "0", "microphone", 100, 1001), consumer("bob", "1", "camera", 103, 2001), consumer("cyd", "2", "screen", 101, 3001), consumer("dee", "3", "camera", 101, 4001), consumer("eve", "4", "microphone", 100, 5001)],
    };
    await page.evaluate(play, given);
    write(direction === "send" ? "sending.json" : "receiving.json", { given, browser: browser.version(), log: await page.evaluate("log") });
    await page.close();
  }
} finally {
  await browser.close();
}
