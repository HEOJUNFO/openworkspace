import assert from "node:assert/strict";
import { test } from "node:test";
import type { MediaRtpCapabilities } from "@open-workspace/core/media-service";
import { roomMediaChanges } from "./media.ts";
import type { MediaObjectRecord } from "./repository.ts";

test("one bounded room read delivers only a session's changes to 2000 distinct endpoints", async () => {
  const first: MediaObjectRecord = {
    workspace: "work", call: "call", id: "microphone", endpoint: "host", participant: "host",
    connectionEpoch: 1, mediaEpoch: 3, kind: "producer", source: "microphone", handle: "mic",
    connected: true, state: "active", version: 2, operationId: "published", createdAt: 20,
  };
  const rows: MediaObjectRecord[] = [
    first, { ...first, id: "own-transport", kind: "transport", endpoint: "device-7", state: "closed", version: 3 },
    ...Array.from({ length: 2000 }, (_, i): MediaObjectRecord => ({ ...first, id: "consumer-" + i, kind: "consumer", producer: "microphone",
      endpoint: "device-" + i, state: "closed", version: 4 })),
    { ...first, id: "later", version: 5 }, { ...first, id: "old-epoch", mediaEpoch: 2, version: 4 },
  ];
  let reads = 0;
  const project = await roomMediaChanges({ async mediaObjectsSince(workspace, call, since) {
    reads++;
    assert.deepEqual([workspace, call, since], ["work", "call", 1]);
    return rows;
  }, receivers: async () => assert.fail("nobody's codecs changed") }, "work", "call", 1, { mediaEpoch: 3, mediaVersion: 4 });
  for (let i = 0; i < 2000; i++) {
    const known = new Set(i === 1 ? ["microphone"] : []);
    const changes = project("device-" + i, i === 2 ? 2 : 1, known);
    const expected: string[] = [];
    if (i !== 2) expected.push(i === 1 ? "producer.changed" : "producer.added");
    if (i === 7) expected.push("transport.closed");
    expected.push("consumer.closed");
    assert.deepEqual(changes.at(-1), { type: "consumer.closed", consumer: "consumer-" + i, producer: "microphone", reason: "closed" });
    assert.deepEqual(changes.map(change => change.type), expected);
    if (i === 7) assert.deepEqual(changes[1], { type: "transport.closed", transport: "own-transport", reason: "closed" });
  }
  assert.equal(reads, 1);
});

test("a call's codecs are read once a pass, only when a device that lacks one came or went, and said to whom they are news (RTC-031)", async () => {
  const able: MediaRtpCapabilities = { codecs: [{ kind: "audio", mimeType: "audio/opus" }, { kind: "video", mimeType: "video/VP8" }, { kind: "video", mimeType: "video/h264" }] };
  const limited: MediaRtpCapabilities = { codecs: able.codecs?.slice(0, 2) };
  const transport = (id: string, version: number, fields: Partial<MediaObjectRecord> = {}): MediaObjectRecord => ({
    workspace: "work", call: "call", id, endpoint: "device-" + id, participant: "person-" + id, connectionEpoch: 1, mediaEpoch: 3, kind: "transport", direction: "recv",
    handle: id, connected: true, state: "active", version, operationId: id, createdAt: 20, capabilities: able, ...fields,
  });
  let reads = 0;
  const pass = (rows: MediaObjectRecord[], receivers: MediaRtpCapabilities[]) => roomMediaChanges({
    mediaObjectsSince: async () => rows, receivers: async (...at) => { reads++; assert.deepEqual(at, ["work", "call", 3]); return receivers; },
  }, "work", "call", 1, { mediaEpoch: 3, mediaVersion: 9 });
  const all = { audio: ["audio/opus"], video: ["video/VP8", "video/H264"] }, less = { audio: ["audio/opus"], video: ["video/VP8"] };

  const arrived = await pass([transport("a", 4, { capabilities: limited })], [able, limited]);
  for (let i = 0; i < 100; i++) assert.deepEqual(arrived("someone-" + i, 1, new Set(), all), [{ type: "codecs.changed", codecs: less }]);
  assert.equal(reads, 1);
  assert.deepEqual(arrived("someone", 1, new Set(), less), [], "one that knows is not told again");
  assert.deepEqual(arrived("someone", 4, new Set(), all), [], "one that asked from later on was told then");
  assert.deepEqual(arrived("someone", 1, new Set()), [{ type: "codecs.changed", codecs: less }], "one that asks what it missed is told");

  // Its end is said after the end of what it published.
  const left = await pass([transport("camera", 5, { kind: "producer", source: "camera", direction: undefined, capabilities: undefined, state: "closed" }), transport("a", 5, { capabilities: limited, state: "closed" })], [able]);
  assert.deepEqual(left("someone", 1, new Set(["camera"]), less).map((change) => change.type), ["producer.removed", "codecs.changed"]);
  // A device that receives everything, one that only sends, and one of an epoch that is over change nothing.
  reads = 0;
  const quiet = await pass([transport("b", 5, { state: "closed" }), transport("c", 6, { direction: "send", capabilities: undefined, state: "closed" }), transport("d", 7, { mediaEpoch: 2, capabilities: limited, state: "closed" })], []);
  assert.deepEqual([quiet("someone", 1, new Set(), all), reads], [[], 0]);
});
