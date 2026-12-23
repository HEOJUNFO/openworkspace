import assert from "node:assert/strict";
import { test } from "node:test";
import { Ajv } from "ajv";
import { CALL_CODECS, SIGNALING_VERSION, signalingEnvelopeSchema, signalingMethods, signalingPayloadSchemas, sharedCodecs, supportedCodecs } from "./call-signaling.ts";
import { MEDIA_RPC, mediaRpcErrors, mediaRpcMethods, mediaRpcSigningText, mediaRpcStatus } from "./media-service.ts";

test("every signaling method has a schema that refuses what it does not name (RTC-029)", () => {
  const ajv = new Ajv();
  const envelope = ajv.compile(signalingEnvelopeSchema);
  const message = { version: SIGNALING_VERSION, requestId: "r", operationId: "o", callId: "c", endpointId: "e", mediaEpoch: 1, method: "session.sync", payload: {} };
  assert.equal(envelope(message), true);
  for (const wrong of [{ requestId: "" }, { mediaEpoch: -1 }, { mediaEpoch: 1.5 }, { payload: "x" }, { userId: "someone-else" }, { endpointId: "a b" }, { callId: "x".repeat(65) }]) {
    assert.equal(envelope({ ...message, ...wrong }), false, JSON.stringify(wrong));
  }
  for (const field of Object.keys(message)) assert.equal(envelope({ ...message, [field]: undefined }), false, field);
  assert.deepEqual(Object.keys(signalingPayloadSchemas).sort(), [...signalingMethods].sort());
  const valid: Record<(typeof signalingMethods)[number], unknown> = {
    "session.open": { grant: "g", resume: true }, "session.sync": { since: 3 }, "session.leave": {},
    "transport.create": { direction: "recv", rtpCapabilities: { codecs: [] } }, "transport.connect": { transport: "t", dtlsParameters: {} }, "transport.restartIce": { transport: "t" },
    "producer.create": { transport: "t", source: "screen", rtpParameters: {} }, "producer.pause": { producer: "p" }, "producer.resume": { producer: "p" }, "producer.close": { producer: "p" },
    "consumer.create": { transport: "t", producer: "p" }, "consumer.resume": { consumer: "c" }, "consumer.close": { consumer: "c" },
  };
  for (const method of signalingMethods) {
    const check = ajv.compile(signalingPayloadSchemas[method]);
    assert.equal(check(valid[method]), true, method);
    // No payload names a person, an organization or an endpoint: those are the connection's, never a message's (RTC-021).
    assert.equal(check({ ...(valid[method] as object), userId: "someone-else" }), false, method);
  }
  assert.equal(ajv.validate(signalingPayloadSchemas["producer.create"], { transport: "t", source: "camera-as-screen", rtpParameters: {} }), false);
});

test("the codec matrix names what a device can take part with, whatever the case of its names (RTC-031, RTC-053)", () => {
  assert.deepEqual(CALL_CODECS, { audio: ["audio/opus"], video: ["video/VP8", "video/H264"] });
  assert.deepEqual(supportedCodecs({ codecs: [{ mimeType: "audio/OPUS" }, { mimeType: "video/h264" }, { mimeType: "video/rtx" }, { mimeType: "video/AV1" }] }), { audio: ["audio/opus"], video: ["video/H264"] });
  assert.deepEqual(supportedCodecs(undefined), { audio: [], video: [] });
  assert.deepEqual(supportedCodecs({ codecs: [{ mimeType: "audio/PCMU" }] }), { audio: [], video: [] });
});

test("a call's codecs are what every receiving device can receive, and never none (RTC-031)", () => {
  const device = (...mimes: string[]) => ({ codecs: mimes.map((mimeType) => ({ mimeType })) });
  const all = { audio: ["audio/opus"], video: ["video/VP8", "video/H264"] }, vp8 = { audio: ["audio/opus"], video: ["video/VP8"] };
  const browser = device("audio/opus", "video/H264", "video/VP8"), without = device("audio/opus", "video/vp8", "video/rtx");
  assert.deepEqual(sharedCodecs([]), all, "nobody receives yet");
  assert.deepEqual(sharedCodecs([browser, browser]), all);
  assert.deepEqual(sharedCodecs([browser, without, browser]), vp8);
  assert.deepEqual(sharedCodecs([device("audio/opus", "video/H264")]), { audio: ["audio/opus"], video: ["video/H264"] });
  // A device that can receive no video, or no audio, of a call's decides nothing about it.
  assert.deepEqual(sharedCodecs([browser, device("audio/opus"), device("video/H264", "video/VP8", "video/AV1")]), all);
  // Two devices with nothing in common: VP8, the one every supported client receives.
  assert.deepEqual(sharedCodecs([device("audio/opus", "video/VP8"), device("audio/opus", "video/H264")]), vp8);
});

test("the media service's requests and answers are signed over everything that makes them one request (RTC-023)", () => {
  const part = { direction: "request" as const, method: "room.create", timestamp: "1", nonce: "n", bodySha256: "h" };
  const text = mediaRpcSigningText(part);
  for (const change of [{ direction: "response" as const }, { method: "room.close" }, { timestamp: "2" }, { nonce: "m" }, { bodySha256: "g" }]) {
    assert.notEqual(mediaRpcSigningText({ ...part, ...change }), text, JSON.stringify(change));
  }
  // A field cannot be moved into its neighbour: each is on a line of its own.
  assert.notEqual(mediaRpcSigningText({ ...part, method: "room.create\n1", timestamp: "" }), text);
  assert.deepEqual(Object.keys(mediaRpcStatus).sort(), [...mediaRpcErrors].sort());
  assert.equal(new Set(mediaRpcMethods).size, mediaRpcMethods.length);
  assert.ok(MEDIA_RPC.secretBytes >= 32);
});
