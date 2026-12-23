import { useCallback, useEffect, useRef, useState, useSyncExternalStore, type ReactNode } from "react";
import type { JoinAnswer } from "@open-workspace/core/call";
import type { CallLiveMessage } from "@open-workspace/core/call-agent";
import { loadMediaDevice } from "./call/device";
import { openSignaling } from "./call/signaling";
import { startCallMedia, type CallMedia, type CallMediaState } from "./call/session";

import { routeSpeaker } from "./call/devices";

/**
 * The device's media in the call it joined (call/session.ts): opened with the join's grant where the call has media,
 * and left when the page leaves the call or joins anew. Without a media service there is no session, and the page says so.
 */
export function useCallMedia(joined: JoinAnswer | undefined, rejoin: () => Promise<{ grant: string; mediaEpoch: number } | undefined>, onCallChanged: () => void,
  onLive: (messages: CallLiveMessage[]) => void, iceTransportPolicy: RTCIceTransportPolicy, onIceFallback: () => void, guest = false) {
  const [session, setSession] = useState<CallMedia>();
  const latest = useRef({ rejoin, onCallChanged, onLive, onIceFallback });
  latest.current = { rejoin, onCallChanged, onLive, onIceFallback };
  const call = joined?.call.id, endpoint = joined?.endpoint, grant = joined?.media.state === "ready" ? joined.grant : undefined, mediaEpoch = joined?.call.mediaEpoch;
  const meeting = joined?.call.mode === "meeting";
  const iceServers = useRef(joined?.iceServers);
  iceServers.current = joined?.iceServers;
  const initialPolicy = useRef(iceTransportPolicy);
  initialPolicy.current = iceTransportPolicy;
  useEffect(() => {
    if (!call || !endpoint || !grant || mediaEpoch === undefined) return;
    let active = true;
    let started: CallMedia | undefined;
    // The media engine is fetched here, when a call with media starts, and not with the page (call/device.ts).
    void loadMediaDevice({ meeting, iceServers: iceServers.current, iceTransportPolicy: initialPolicy.current }).then((device) => {
      if (!active) return;
      started = startCallMedia({ callId: call, endpointId: endpoint, mediaEpoch, grant, device, rejoin: () => latest.current.rejoin(), onCallChanged: () => latest.current.onCallChanged(),
        ...(guest ? { signaling: options => openSignaling({ ...options, guest: true }) } : {}),
        onLive: (messages) => latest.current.onLive(messages), onIceFallback: () => latest.current.onIceFallback() });
      setSession(started);
    });
    // A tab that is closed tells the call so, so that the others do not look at a picture that stopped.
    const gone = () => { void started?.leave(); };
    window.addEventListener("pagehide", gone);
    return () => { active = false; window.removeEventListener("pagehide", gone); setSession(undefined); void started?.leave(); };
    // A grant opens one session; auto relay fallback updates the device policy in place and rejoins for a fresh grant.
  }, [call, endpoint, grant, mediaEpoch, meeting, guest]);
  const subscribe = useCallback((changed: () => void) => session?.subscribe(changed) ?? (() => {}), [session]);
  const state = useSyncExternalStore<CallMediaState | undefined>(subscribe, () => session?.state(), () => undefined);
  return { session, state };
}

/** A track on the page: a video in its tile, or audio that is only heard. */
export function Track({ track, kind, mirror, attempt, sink, volume, filter, fallback, onBlocked, onOutputError }: { fallback?: ReactNode; track: MediaStreamTrack; kind: "audio" | "video"; mirror?: boolean; attempt?: number; sink?: string; volume?: number; filter?: string; onBlocked?(): void; onOutputError?(id: string | undefined): void }) {
  const element = useRef<HTMLVideoElement & HTMLAudioElement>(null);
  const [interrupted, setInterrupted] = useState<MediaStreamTrack>();
  const remoteCamera = !!fallback;
  useEffect(() => {
    const video = element.current;
    if (!video || !remoteCamera) return;
    // Keep the same subscribed track attached. A late frame can resume playback without reopening capture.
    let timer: ReturnType<typeof setTimeout> | undefined;
    const waiting = () => {
      timer ??= setTimeout(() => setInterrupted(track), 2000);
    };
    const ready = () => {
      if (track.muted) return;
      clearTimeout(timer);
      timer = undefined;
      setInterrupted(undefined);
    };
    if (track.muted) waiting();
    track.addEventListener("mute", waiting);
    track.addEventListener("unmute", ready);
    video.addEventListener("waiting", waiting);
    video.addEventListener("playing", ready);
    return () => {
      clearTimeout(timer);
      track.removeEventListener("mute", waiting);
      track.removeEventListener("unmute", ready);
      video.removeEventListener("waiting", waiting);
      video.removeEventListener("playing", ready);
    };
  }, [track, remoteCamera]);
  const blocked = useRef(onBlocked);
  blocked.current = onBlocked;
  useEffect(() => {
    const current = element.current;
    if (!current) return;
    current.srcObject = new MediaStream([track]);
    return () => { current.srcObject = null; };
  }, [track]);
  // Duck remote speaker volume while private spoken interpretation plays (AGH-196).
  useEffect(() => {
    if (kind === "audio" && element.current && volume !== undefined) {
      element.current.volume = Math.max(0, Math.min(1, volume));
    }
  }, [kind, volume]);
  // Do not autoplay on the system speakers while a chosen output is still being connected.
  useEffect(() => {
    const current = element.current;
    if (kind !== "audio" || !current) return;
    let active = true;
    current.pause();
    void routeSpeaker(current, sink).then(() => {
      if (!active) return;
      onOutputError?.(undefined);
      void current.play().catch(() => { if (active) blocked.current?.(); });
    }, () => {
      if (!active) return;
      if (sink) onOutputError?.(sink);
      else blocked.current?.();
    });
    return () => { active = false; };
  }, [kind, track, attempt, sink, onOutputError]);
  if (kind === "audio") return <audio ref={element}/>;
  const hidden = remoteCamera && interrupted === track;
  return <>
    <video ref={element} autoPlay playsInline muted hidden={hidden} className={mirror ? "mirror" : undefined} style={filter ? { filter } : undefined}/>
    {hidden && fallback}
  </>;
}
