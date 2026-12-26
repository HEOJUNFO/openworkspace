import { useSyncExternalStore } from "react";
import { callCapability } from "@open-workspace/client-core/capabilities";
import { phoneCodecs, type PhoneCodec } from "@open-workspace/core/phone";
import { inCall, setInCall } from "@open-workspace/client-core/capture/call-presence";
import { audioConstraints, capture, routeSpeaker } from "./devices";
import { keptCall } from "./kept";

export interface PhoneCall {
  id: string;
  incoming: boolean;
  number: string;
  at: number;
  peer?: string;
  line?: string;
  lineName?: string;
  state: "ringing" | "connecting" | "connected";
  answered?: number;
  pcma: boolean;
  codec: PhoneCodec;
  held?: boolean;
  mine?: boolean;
  retune?: boolean;
  diagnostic?: { status?: number; detail?: string; mediaError?: boolean };
  other?: boolean;
  tones?: boolean;
  ice?: RTCIceServer[];
}
export interface PhoneRecord extends PhoneCall { ended?: number; result: string }
export interface Preview { id: string; number: string; from: string; recipient?: string; line?: string; codec: PhoneCodec; pcma: boolean; ice: RTCIceServer[] }
export interface ExtensionRequest { recipient: string; number: string; from: string }
export interface DirectoryExtension { user: string; number: string; internalOnly?: boolean; inactive?: boolean }
interface Status {
  enabled: boolean;
  ready?: boolean;
  number?: string;
  revision?: number;
  lines?: { id: string; name: string; number: string; office: boolean; region: string; prefixes: string[] }[];
  extensions?: DirectoryExtension[];
  call?: PhoneCall;
}
interface View extends Status {
  scope?: string;
  dialing?: string;
  cardError?: string;
  lastCall?: string;
  minimized?: boolean;
  busy?: boolean;
  muted?: boolean;
  problem?: string;
  updated?: number;
}
const listeners = new Set<() => void>();
const subscribe = (notify: () => void) => { listeners.add(notify); return () => { listeners.delete(notify); }; };
let state: View = { enabled: false };
const snapshot = () => state;
export const usePhone = () => useSyncExternalStore(subscribe, snapshot);
function update(change: Partial<View>) {
  state = { ...state, ...change };
  for (const notify of listeners) notify();
}

// Route transitions may remount the Calls page. Keep a short-lived prefill in memory for this session only.
let pending: { scope: string; number: string; line?: string } | undefined;
export function takeContactNumber(scope: string) {
  const item = pending;
  if (!item || item.scope !== scope) return "";
  setTimeout(() => { if (pending === item) pending = undefined; }, 1000);
  return item;
}

let device = "";
let lastContact = 0;
let media: { id: string; pc: RTCPeerConnection; audio: HTMLAudioElement; sender: RTCRtpSender } | undefined;
let epoch = 0, timer: ReturnType<typeof setTimeout> | undefined, mounted = false;
function control(action: string, id: string, sdp?: string) {
  return callCapability<{ sdp: string }>("rtc.phone.control", { action, id, device, sdp });
}
function release() {
  const current = media;
  media = undefined;
  if (!current) return;
  current.sender.track?.stop();
  current.pc.close();
  current.audio.srcObject = null;
  keptCall.clear(`phone:${current.id}`);
  setInCall(false);
}

export async function refreshPhone() {
  clearTimeout(timer);
  if (!mounted) return;
  const version = ++epoch;
  try {
    const status = await callCapability<Status>("rtc.phone.status", { device });
    if (version !== epoch) return;
    lastContact = Date.now();
    if (status.call?.retune && media?.id === status.call.id && !state.busy) {
      await retune(status.call);
      return;
    }
    // A final SIP rejection can beat the first status poll. The browser media
    // session still identifies that call even if ringing was never rendered.
    const previous = state.call?.id ?? media?.id;
    const ended = previous && previous !== status.call?.id;
    if (media && media.id !== status.call?.id && !state.busy) release();
    update({ ...status, call: status.call, extensions: status.extensions, lines: status.lines, ...(ended ? { lastCall: previous, minimized: false, updated: Date.now() } : {}) });
  } catch {
    if (version === epoch && !state.busy) {
      if (state.call && Date.now() - lastContact > 30000) {
        release();
        update({ call: undefined, minimized: false, ready: false, problem: "failure", updated: Date.now() });
      } else update({ ready: false });
    }
  } finally {
    if (mounted && version === epoch) timer = setTimeout(refreshPhone, state.call ? 900 : state.enabled ? 2500 : 60_000);
  }
}

/** The existing session overlay owns the media lifetime, also on a visit to another app. */
export function mountPhone(scope: string) {
  if (!globalThis.crypto?.randomUUID) return;
  device = crypto.randomUUID();
  mounted = true;
  update({ scope });
  const away = () => {
    if (media) {
      const request = { action: "end", id: media.id, device };
      void callCapability("rtc.phone.control", request).catch(() => undefined);
    }
    release();
  };
  const contact = (event: Event) => {
    const value = (event as CustomEvent<unknown>).detail;
    const { number, line } = typeof value === "string" ? { number: value, line: undefined } : (value ?? {}) as Partial<Preview>;
    if (typeof number !== "string" || !number || number.length > 48 || line && typeof line !== "string") return;
    const item = pending = { number, line, scope };
    setTimeout(() => { if (pending === item) pending = undefined; }, 10000);
    location.hash = "#/meet/calls";
  };
  window.addEventListener("ows-phone-preview", contact);
  window.addEventListener("pagehide", away);
  window.addEventListener("ows-phone-change", refreshPhone);
  void refreshPhone();
  return () => {
    mounted = false;
    epoch++;
    clearTimeout(timer);
    window.removeEventListener("ows-phone-preview", contact);
    window.removeEventListener("pagehide", away);
    window.removeEventListener("ows-phone-change", refreshPhone);
    away();
    update({ enabled: false, scope: undefined, dialing: undefined, cardError: undefined, lastCall: undefined, call: undefined, minimized: false, busy: false, problem: undefined, extensions: [], lines: [] });
  };
}

export function previewPhone(number: string, line?: string) {
  return callCapability<Preview>("rtc.phone.prepare", { number, line, device });
}

export async function hangUp() {
  if (!state.call || state.busy) return;
  const { id } = state.call;
  update({ busy: true });
  try { await control(media ? "end" : "decline", id); }
  catch { update({ problem: "failure" }); }
  finally {
    release();
    update({ call: undefined, minimized: false, busy: false, updated: Date.now() });
    await refreshPhone();
  }
}

export async function changePhone(action: "hold" | "resume" | "transfer", target?: string) {
  if (state.busy || !media || media.id !== state.call?.id) return;
  update({ busy: true, problem: undefined });
  try {
    await callCapability("rtc.phone.control", { id: media.id, action, target, device });
    if (action === "transfer") release();
  } catch { update({ problem: action === "transfer" ? "transferFailed" : "failure" }); }
  finally {
    update({ busy: false });
    await refreshPhone();
  }
}

function preferAudio(transceiver: RTCRtpTransceiver, codec: PhoneCodec) {
  const accepted = codec === "auto" ? phoneCodecs.slice(1) : [codec];
  const supported = RTCRtpSender.getCapabilities("audio")?.codecs ?? [];
  const audio = accepted.flatMap(name => supported.filter(c => c.mimeType.toLowerCase() === "audio/" + name));
  if (!audio.length) return false;
  const tones = supported.filter(c => c.mimeType.toLowerCase() === "audio/telephone-event" && c.clockRate === 8000);
  transceiver.setCodecPreferences([...audio, ...tones]);
  return true;
}

async function gather(peer: RTCPeerConnection) {
  await peer.setLocalDescription(await peer.createOffer());
  if (peer.iceGatheringState !== "complete") await new Promise<void>(resolve => {
    const stop = setTimeout(resolve, 3500);
    peer.onicecandidate = event => { if (!event.candidate) { clearTimeout(stop); resolve(); } };
  });
}

function watch(peer: RTCPeerConnection, audio: HTMLAudioElement) {
  peer.ontrack = event => {
    audio.srcObject = new MediaStream([event.track]);
    void audio.play().catch(() => update({ problem: "audio" }));
  };
  peer.onconnectionstatechange = () => { if (media?.pc === peer && peer.connectionState === "failed") void hangUp(); };
}

// The far end chose another offered format. Reuse the microphone and the SIP dialog.
async function retune(call: PhoneCall) {
  const current = media;
  const track = current?.sender.track;
  if (!current || !track || state.busy) return;
  update({ busy: true });
  const peer = new RTCPeerConnection({ iceServers: call.ice ?? [] });
  try {
    const transceiver = peer.addTransceiver(track, { direction: "sendrecv" });
    if (!preferAudio(transceiver, call.codec)) throw Error();
    await gather(peer);
    if (media !== current) return;
    const answer = await control("retune", call.id, peer.localDescription?.sdp);
    if (media !== current) return;
    watch(peer, current.audio);
    await peer.setRemoteDescription({ type: "answer", sdp: answer.sdp });
    if (media !== current) return;
    media = { ...current, pc: peer, sender: transceiver.sender };
    current.pc.close();
  } catch {
    if (media === current) {
      release();
      await control("end", call.id).catch(() => undefined);
      update({ problem: "codec" });
    }
  } finally {
    if (media?.pc !== peer) peer.close();
    update({ busy: false });
  }
}

export function dismissCardError() {
  update({ cardError: undefined });
}

export async function connectPhone(request: Preview | PhoneCall | ExtensionRequest) {
  if (state.busy) return;
  if (media || inCall() || keptCall.get()) { update({ problem: "occupied" }); return; }
  const owner = device;
  const extension = "id" in request ? undefined : request;
  if (extension && (!mounted || !state.ready || !state.enabled || state.call)) return;
  update({ busy: true, dialing: extension?.recipient, cardError: undefined, problem: undefined, lastCall: undefined, muted: false });
  let stream: MediaStream | undefined, pc: RTCPeerConnection | undefined;
  let id: string | undefined;
  try {
    let target: Preview | PhoneCall;
    if ("id" in request) {
      target = request;
    } else {
      target = await previewPhone(request.number);
      if (!mounted || device !== owner) return;
      // An extension may have changed hands or now match an office line. Never follow that route.
      if (target.line || target.recipient !== request.recipient || target.number !== request.number || target.from !== request.from) {
        update({ problem: "extensionUnavailable" });
        return;
      }
      if (state.call || inCall() || keptCall.get()) { update({ problem: "occupied" }); return; }
    }
    const incoming = "incoming" in target;
    id = target.id;
    const result = await capture({ audio: audioConstraints(), video: false });
    stream = result.stream;
    if (!stream) { update({ problem: "mic" }); return; }
    if (!mounted || device !== owner || inCall()) return;
    const peer = pc = new RTCPeerConnection({ iceServers: target.ice ?? [] });
    const audio = document.createElement("audio");
    audio.autoplay = true;
    watch(peer, audio);
    const transceiver = peer.addTransceiver(stream.getAudioTracks()[0], { direction: "sendrecv" });
    if (!preferAudio(transceiver, target.codec)) { update({ problem: "codec" }); return; }
    await gather(peer);
    if (!mounted || device !== owner || inCall() || keptCall.get()) return;
    const response = await control(incoming ? "answer" : "start", id, peer.localDescription?.sdp);
    if (device !== owner || !mounted) {
      await callCapability("rtc.phone.control", { action: "end", id, device: owner });
      return;
    }
    media = { id, pc: peer, sender: transceiver.sender, audio };
    await peer.setRemoteDescription({ type: "answer", sdp: response.sdp });
    setInCall(true);
    keptCall.set({ key: `phone:${id}`, href: "#/meet/calls", leave: hangUp });
    if (incoming) location.hash = "#/meet/calls";
  } catch {
    if (!mounted || device !== owner) return;
    if (id && media?.id === id) {
      release();
      await control("end", id).catch(() => undefined);
    }
    update({ problem: "failure", updated: Date.now() });
  } finally {
    if (!media || media.pc !== pc) { stream?.getTracks().forEach(track => track.stop()); pc?.close(); }
    if (mounted && device === owner) {
      update({ busy: false, dialing: undefined, cardError: extension ? state.problem : undefined });
      await refreshPhone();
    }
  }
}

export function minimizePhone(minimized: boolean) {
  update({ minimized });
}

export function phoneDevices() {
  return { microphone: media?.sender.track?.getSettings().deviceId ?? "", speaker: media?.audio.sinkId ?? "" };
}

export async function selectSpeaker(id: string) {
  const audio = media?.audio;
  if (audio) await routeSpeaker(audio, id);
}

export function toggleMute() {
  const track = media?.sender.track;
  if (track) { track.enabled = !track.enabled; update({ muted: !track.enabled }); }
}

export async function selectMicrophone(id: string) {
  const sender = media?.sender;
  if (!sender) return;
  const { stream } = await capture({ audio: audioConstraints(id) });
  const track = stream?.getAudioTracks()[0];
  if (sender !== media?.sender) { track?.stop(); return; }
  if (!track) { update({ problem: "mic" }); return; }
  try {
    const old = sender.track;
    track.enabled = !state.muted;
    await sender.replaceTrack(track);
    old?.stop();
    if (state.problem === "mic") update({ problem: undefined });
  } catch { track.stop(); update({ problem: "mic" }); }
}

export function tone(key: string) {
  if (state.call?.held) return;
  const sender = media?.sender.dtmf;
  if (sender?.canInsertDTMF) sender.insertDTMF(sender.toneBuffer + key);
  else update({ problem: "codec" });
}
