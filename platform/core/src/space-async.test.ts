import assert from "node:assert/strict";
import { test } from "node:test";
import {
  asksToClosePoll, asksToCreatePoll,
  isPersonOffOnDay, parsePollRequest,
} from "./space-async.ts";

test("asksToCreatePoll and parsePollRequest parse English and Chinese poll requests", () => {
  assert.equal(asksToCreatePoll("@Mochi create a poll: \"Lunch?\" options: Pizza, Sushi, Tacos closes in 30 minutes"), true);
  assert.equal(asksToCreatePoll("@Mochi what is the refund policy?"), false);
  assert.equal(asksToClosePoll("@Mochi close the poll"), true);
  assert.equal(asksToClosePoll("@Mochi 关闭投票"), true);

  const parsed = parsePollRequest("@Mochi create an anonymous multiple-choice poll: \"Lunch?\" options: Pizza, Sushi, Tacos closes in 45 minutes");
  assert.deepEqual(parsed, {
    question: "Lunch?",
    options: ["Pizza", "Sushi", "Tacos"],
    multiple: true,
    anonymous: true,
    closeInMinutes: 45,
  });

  const simple = parsePollRequest("@Mochi poll: Deploy today? Yes / No closes in 2 hours");
  assert.deepEqual(simple, {
    question: "Deploy today?",
    options: ["Yes", "No"],
    multiple: false,
    anonymous: false,
    closeInMinutes: 120,
  });

  const zh = parsePollRequest("@Mochi 发起匿名投票：周五团建去哪？选项：火锅、烧烤、日料 30分钟后结束");
  assert.deepEqual(zh, {
    question: "周五团建去哪？",
    options: ["火锅", "烧烤", "日料"],
    multiple: false,
    anonymous: true,
    closeInMinutes: 30,
  });

  assert.equal(parsePollRequest("@Mochi create a poll: just one option"), undefined);
});

test("isPersonOffOnDay detects all-day leave, full-workday busy block, and non-working weekday without titles", () => {
  const dayStart = Date.parse("2026-12-07T00:00:00.000Z"); // Monday
  const dayEnd = Date.parse("2026-12-08T00:00:00.000Z");

  // Free all day -> working
  assert.equal(isPersonOffOnDay(dayStart, dayEnd, "2026-12-07", "UTC", []), false);

  // One 1-hour meeting -> working
  assert.equal(isPersonOffOnDay(dayStart, dayEnd, "2026-12-07", "UTC", [
    { start: "2026-12-07T10:00:00.000Z", end: "2026-12-07T11:00:00.000Z" },
  ]), false);

  // All-day busy event -> off / on leave
  assert.equal(isPersonOffOnDay(dayStart, dayEnd, "2026-12-07", "UTC", [
    { start: "2026-12-07T00:00:00.000Z", end: "2026-12-08T00:00:00.000Z" },
  ]), true);

  // Full working-day busy block (09:00-17:00) -> off
  assert.equal(isPersonOffOnDay(dayStart, dayEnd, "2026-12-07", "UTC", [
    { start: "2026-12-07T09:00:00.000Z", end: "2026-12-07T17:00:00.000Z" },
  ], { timeZone: "UTC", workingDays: [1, 2, 3, 4, 5], hours: [{ start: "09:00", end: "17:00" }] }), true);

  // Non-working weekday in personal schedule -> off
  assert.equal(isPersonOffOnDay(dayStart, dayEnd, "2026-12-07", "UTC", [], {
    timeZone: "UTC", workingDays: [2, 3, 4, 5], hours: [{ start: "09:00", end: "17:00" }],
  }), true);
});
