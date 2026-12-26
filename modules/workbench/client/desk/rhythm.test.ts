import assert from "node:assert/strict";
import { test } from "node:test";
import { epochMilliseconds } from "@open-workspace/intl/time";
import type { Fact } from "../activity.ts";
import { depth, firstShown, rhythm } from "./rhythm.ts";

const zone = "America/New_York";
/** Thursday, in the afternoon. */
const now = epochMilliseconds("2026-03-12T18:00:00Z");
const fact = (source: Fact["source"], action: Fact["action"], id: string, at: string): Fact => ({ source, action, id, at: epochMilliseconds(at) });

test("whole weeks are shown, starting on the person's first day and within what is kept", () => {
  assert.deepEqual(firstShown(zone, now, 1, 90), { today: "2026-03-12", week: "2026-03-09", weeks: 12, from: "2025-12-22" });
  assert.deepEqual(firstShown(zone, now, 7, 90).from, "2025-12-21");
  assert.deepEqual(firstShown(zone, now, 1, 30), { today: "2026-03-12", week: "2026-03-09", weeks: 4, from: "2026-02-16" });
});

test("a file or conversation counts once a day, and a day is the person's own across the change of clocks", () => {
  const { days, total, weeks, week } = rhythm([
    fact("drive", "edited", "plan", "2026-03-12T14:00:00Z"),
    fact("drive", "edited", "plan", "2026-03-12T15:00:00Z"),
    fact("drive", "edited", "plan", "2026-03-11T15:00:00Z"),
    fact("chat", "sent", "room", "2026-03-12T15:00:00Z"),
    fact("chat", "sent", "room", "2026-03-12T16:00:00Z"),
    fact("tasks", "completed", "check", "2026-03-10T15:00:00Z"),
    { ...fact("tasks", "completed", "again", "2026-03-11T15:00:00Z"), reopened: true },
    // Still Sunday there: the clocks went forward that morning.
    fact("tasks", "completed", "late", "2026-03-09T03:30:00Z"),
    fact("approvals", "submitted", "mine", "2026-03-10T15:00:00Z"),
    fact("approvals", "decided", "theirs", "2026-03-10T15:00:00Z"),
    fact("tasks", "completed", "old", "2025-12-21T15:00:00Z"),
  ], zone, now, 1, 90);
  assert.equal(days.length, 81);
  assert.equal(weeks, 12);
  const on = Object.fromEntries(days.filter(({ count }) => count).map(({ date, count }) => [date, count]));
  assert.deepEqual(on, { "2026-03-08": 1, "2026-03-10": 3, "2026-03-11": 2, "2026-03-12": 2 });
  assert.equal(total, 8);
  assert.deepEqual(week, { tasks: 1, files: 1, decisions: 1 });
});

test("a day's depth follows the busiest day, and one thing done is never the deepest", () => {
  assert.deepEqual([0, 1, 5, 6, 20].map(count => depth(count, 20)), [0, 1, 1, 2, 4]);
  assert.equal(depth(1, 1), 1);
  assert.equal(depth(4, 4), 4);
});
