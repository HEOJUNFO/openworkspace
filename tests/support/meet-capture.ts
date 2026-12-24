import type { Page } from "@playwright/test";

export type Recorded = { constraints: MediaStreamConstraints; tracks: MediaStreamTrack[] }[];

export type Signaled = { sent?: { requestId: string; method: string; payload: { source?: string; producer?: string; rtpParameters?: { codecs?: { mimeType: string }[] } } }; got?: { requestId?: string; result?: { producer?: string } } }[];

/**
 * Lets the page use the stand-in devices, and records two things a test cannot see otherwise: what the page asks the
 * browser for, with the tracks it was given, and what its own client says on the call's signaling connection. The
 * list of a call's tracks exists only there: no capability answers it.
 */
export async function watchCapture(page: Page, origin: string, signalingProtocol?: string) {
  await page.context().grantPermissions(["microphone", "camera"], { origin });
  await page.addInitScript((pinned) => {
    const devices = navigator.mediaDevices;
    // A blank page between two visits has no devices.
    if (!devices) return;
    const original = devices.getUserMedia.bind(devices);
    const recorded: { constraints: MediaStreamConstraints; tracks: MediaStreamTrack[] }[] = [];
    (window as unknown as { recorded: typeof recorded }).recorded = recorded;
    devices.getUserMedia = async (constraints?: MediaStreamConstraints) => {
      const stream = await original(constraints);
      recorded.push({ constraints: constraints ?? {}, tracks: stream.getTracks() });
      return stream;
    };
    const signaled: { sent?: unknown; got?: unknown }[] = [];
    (window as unknown as { signaled: typeof signaled }).signaled = signaled;
    const Native = window.WebSocket;
    window.WebSocket = class extends Native {
      constructor(url: string | URL, protocols?: string | string[]) {
        super(url, pinned && String(url).includes("/rtc/signaling") ? [pinned] : protocols);
        if (new URL(url, location.href).pathname !== "/workspace-api/rtc/signaling") return;
        (window as unknown as { callSocket: WebSocket }).callSocket = this;
        this.addEventListener("message", (event) => { try { signaled.push({ got: JSON.parse(String(event.data)) }); } catch { /* Not a message of the protocol. */ } });
        const send = this.send.bind(this);
        this.send = (data) => { try { signaled.push({ sent: JSON.parse(String(data)) }); } catch { /* Not a message of the protocol. */ } send(data); };
      }
    };
  }, signalingProtocol);
}
/** The producers this page's own client was answered, in order: the handles a client holds. */
export const made = (page: Page): Promise<{ source: string; id: string }[]> => page.evaluate(() => {
  const signaled = (window as unknown as { signaled: Signaled }).signaled;
  return signaled.flatMap((entry) => {
    if (entry.sent?.method !== "producer.create") return [];
    const answer = signaled.find((other) => other.got?.requestId === entry.sent!.requestId)?.got?.result?.producer;
    return answer ? [{ source: entry.sent.payload.source ?? "", id: answer }] : [];
  });
});

/** The video this page's client published, in order: the source, and the codec it was sent in. */
export const filmed = (page: Page): Promise<string[]> => page.evaluate(() => (window as unknown as { signaled: Signaled }).signaled.flatMap(({ sent }) => {
  const codec = sent?.method === "producer.create" ? sent.payload.rtpParameters?.codecs?.[0]?.mimeType : undefined;
  return codec?.startsWith("video/") ? [`${sent!.payload.source} ${codec.slice(6)}`] : [];
}));

/** A machine fast enough for a camera in HD with a thumbnail beside it (camera-layers.ts), whatever runs the test. */
export const fastMachine = (page: Page) => page.addInitScript(() => {
  Object.defineProperty(Navigator.prototype, "hardwareConcurrency", { configurable: true, get: () => 8 });
});

/** A browser that has no H.264, as one built without it: no connection it makes offers the codec, to send or to receive. */
export const withoutH264 = (page: Page) => page.addInitScript(() => {
  const add = RTCPeerConnection.prototype.addTransceiver;
  RTCPeerConnection.prototype.addTransceiver = function (of, init) {
    const transceiver = add.call(this, of, init);
    if ((typeof of === "string" ? of : of.kind) === "video") {
      transceiver.setCodecPreferences(RTCRtpReceiver.getCapabilities("video")!.codecs.filter((codec) => codec.mimeType !== "video/H264"));
    }
    return transceiver;
  };
});

/** A changing tab selected by the test; the meeting still publishes its real video track. */
export async function shareTestTab(page: Page) {
  await page.addInitScript(() => {
    if (!navigator.mediaDevices) return;
    navigator.mediaDevices.getDisplayMedia = async () => {
      const canvas = document.createElement("canvas");
      canvas.width = 640; canvas.height = 360;
      const pen = canvas.getContext("2d")!;
      let frame = 0;
      const draw = () => { pen.fillStyle = `hsl(${frame++ % 360} 80% 50%)`; pen.fillRect(0, 0, 640, 360); };
      draw();
      const timer = setInterval(draw, 100);
      const stream = canvas.captureStream(10);
      const [shared] = stream.getVideoTracks();
      const stop = shared.stop.bind(shared);
      shared.stop = () => { clearInterval(timer); stop(); document.documentElement.dataset.shared = "stopped"; };
      document.documentElement.dataset.shared = "live";
      return stream;
    };
  });
}
