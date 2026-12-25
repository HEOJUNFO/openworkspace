import assert from "node:assert/strict";
import { test } from "node:test";
import type { TaskView } from "@open-workspace/core/task";
import { exchangeTask } from "./conversions.ts";

const queued: TaskView = {
  id: "t1", workspace: "team", kind: "exchange.file.export", queue: "exchange", state: "queued", priority: "interactive",
  actor: { id: "ada", name: "Ada", kind: "person" }, attempts: 0, maxAttempts: 2, createdAt: 100,
};

test("Exchange uses the recorded task times and only reports running while a worker holds the task", () => {
  const pending = { taskID: queued.id, kind: "export", status: "pending", createdAt: 100, updatedAt: 100 };
  assert.deepEqual(exchangeTask(queued, "export"), pending);
  const running = { ...queued, startedAt: 200, attempts: 1 };
  assert.deepEqual(exchangeTask({ ...running, state: "running" }, "export"), { ...pending, status: "running", updatedAt: 200 });
  for (const state of ["waiting", "retrying"] as const) {
    assert.deepEqual(exchangeTask({ ...running, state, runAfter: 500 }, "export"), { ...pending, updatedAt: 200 });
  }
  const done = { ...running, state: "done" as const, endedAt: 300 };
  for (const [kind, result] of [["import", { outputType: 2, jsonID: "snapshot" }], ["export", { fileID: "file" }]] as const) {
    assert.deepEqual(exchangeTask({ ...done, kind: "exchange.file." + kind, output: result }, kind),
      { ...pending, kind, status: "done", updatedAt: 300, result });
  }
});

test("Exchange returns a serializable failure without leaking task guidance or the previous retry error on cancellation", () => {
  for (const [code, expected] of [
    ["forbidden", "PERMISSION_DENIED"], ["not_found", "FILE_NOT_FOUND"], ["unauthenticated", "UNAUTHENTICATED"],
    ["invalid_input", "INVALID_REQUEST"], ["unsupported", "UNSUPPORTED_FORMAT"], ["unavailable", "SERVICE_BUSY"],
    ["rate_limited", "SERVICE_BUSY"], ["internal", "INTERNAL_ERROR"], ["unknown", "CONVERSION_FAILED"],
  ]) {
    const error = { code, message: "Conversion refused", detail: "Workspace guidance" };
    assert.deepEqual(exchangeTask({ ...queued, state: "failed", endedAt: 250, error }, "export"), {
      taskID: queued.id, kind: "export", createdAt: 100, updatedAt: 250, status: "failed",
      error: { code: expected, message: error.message },
    });
  }
  const cancelled = { ...queued, state: "cancelled" as const, endedAt: 150, error: { code: "unavailable", message: "Retry" } };
  assert.deepEqual(exchangeTask(cancelled, "export"), {
    taskID: queued.id, kind: "export", createdAt: 100, updatedAt: 150, status: "failed",
    error: { code: "CONVERSION_FAILED", message: "The conversion was stopped." },
  });
  assert.equal(cancelled.state, "cancelled");
});
