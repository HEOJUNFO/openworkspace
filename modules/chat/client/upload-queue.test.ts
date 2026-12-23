import assert from "node:assert/strict";
import test from "node:test";
import { canSendAttachments, createUploadRunner, MAX_CONCURRENT_UPLOADS, readyAttachmentIds, restoreAttachments, savedAttachments, type QueuedAttachment } from "./upload-queue.ts";

test("only draft references survive a reload and expired or interrupted uploads block sending", () => {
  const staged = { id: "session", fileId: "report", expiresAt: Date.now() + 60_000, size: 32 };
  const kept = savedAttachments([
    { key: "1", name: "Orbit.xlsx", staged, id: "report", preview: "thumbnail", state: "ready" },
    { key: "2", name: "Copy.pdf", id: "existing", state: "ready" },
    { key: "3", name: "Audio.mp3", state: "uploading" },
    { key: "4", name: "Forwarded.xlsx", oneTime: true, id: "forwarded", state: "ready" },
  ]);
  assert.equal(JSON.stringify(kept).includes("thumbnail"), false);
  assert.equal(JSON.stringify(kept).includes("forwarded"), false);
  const restored = restoreAttachments(kept, "interrupted");
  assert.deepEqual(restored.map(item => item.state), ["ready", "uploading", "failed"]);
  assert.equal(canSendAttachments(restored), false);
  assert.deepEqual(readyAttachmentIds(restored), ["report"]);
  assert.equal(restoreAttachments([{ ...kept[0], staged: { ...staged, expiresAt: 0 } }], "expired")[0].state, "failed");
});

test("createUploadRunner bounds concurrency to MAX_CONCURRENT_UPLOADS and drains all tasks", async () => {
  const runner = createUploadRunner(MAX_CONCURRENT_UPLOADS);
  let current = 0;
  let peak = 0;
  const completed: string[] = [];
  const resolvers: (() => void)[] = [];

  for (let index = 0; index < 5; index += 1) {
    const key = `file-${index}`;
    runner.enqueue(key, async () => {
      current += 1;
      peak = Math.max(peak, current);
      await new Promise<void>((resolve) => { resolvers.push(resolve); });
      completed.push(key);
      current -= 1;
    });
  }

  assert.equal(runner.inFlight(), MAX_CONCURRENT_UPLOADS);
  assert.equal(runner.queued(), 3);
  assert.equal(peak, MAX_CONCURRENT_UPLOADS);

  while (resolvers.length > 0 || runner.inFlight() > 0) {
    const resolve = resolvers.shift();
    if (resolve) resolve();
    await new Promise((done) => setTimeout(done, 0));
  }

  assert.equal(peak, MAX_CONCURRENT_UPLOADS);
  assert.deepEqual(completed, ["file-0", "file-1", "file-2", "file-3", "file-4"]);
  assert.equal(runner.inFlight(), 0);
  assert.equal(runner.queued(), 0);
});

test("removal aborts the active transfer and disposal stops the rest", () => {
  const runner = createUploadRunner(2);
  const signals: AbortSignal[] = [];
  for (const key of ["a", "b"]) runner.enqueue(key, async signal => { signals.push(signal); });
  runner.cancel("a");
  assert.deepEqual(signals.map(signal => signal.aborted), [true, false]);
  runner.dispose();
  assert.ok(signals.every(signal => signal.aborted));
});

test("createUploadRunner cancels pending items and supports re-enqueuing a retried key", async () => {
  const runner = createUploadRunner(1);
  const ran: string[] = [];
  let releaseFirst!: () => void;

  runner.enqueue("a", async () => {
    ran.push("a");
    await new Promise<void>((resolve) => { releaseFirst = resolve; });
  });
  runner.enqueue("b", async () => { ran.push("b"); });
  runner.enqueue("c", async () => { ran.push("c"); });

  runner.cancel("b");
  assert.equal(runner.isCancelled("b"), true);
  assert.equal(runner.queued(), 1);

  releaseFirst();
  await new Promise((done) => setTimeout(done, 10));
  assert.deepEqual(ran, ["a", "c"]);

  // Re-enqueuing a previously cancelled/failed key clears its cancelled flag and runs it.
  runner.enqueue("b", async () => { ran.push("b-retry"); });
  await new Promise((done) => setTimeout(done, 10));
  assert.equal(runner.isCancelled("b"), false);
  assert.deepEqual(ran, ["a", "c", "b-retry"]);
});

test("canSendAttachments blocks while uploading or failed and readyAttachmentIds filters ready items", () => {
  const uploading: QueuedAttachment[] = [
    { key: "1", id: "f1", name: "a.png", state: "ready" },
    { key: "2", name: "b.png", state: "uploading" },
  ];
  const failed: QueuedAttachment[] = [
    { key: "1", id: "f1", name: "a.png", state: "ready" },
    { key: "2", name: "b.png", state: "failed", error: "Quota exceeded" },
  ];
  const ready: QueuedAttachment[] = [
    { key: "1", id: "f1", name: "a.png", state: "ready" },
    { key: "2", id: "f2", name: "b.mp4", state: "ready" },
  ];

  assert.equal(canSendAttachments(uploading), false);
  assert.equal(canSendAttachments(failed), false);
  assert.equal(canSendAttachments(ready), true);
  assert.deepEqual(readyAttachmentIds(failed), ["f1"]);
  assert.deepEqual(readyAttachmentIds(ready), ["f1", "f2"]);
});
