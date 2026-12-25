import assert from "node:assert/strict";
import { test } from "node:test";
import { epochMilliseconds } from "@open-workspace/intl/time";
import { agendaDays, agendaEvents, daysAhead, gaps, lanes, movedBy, named, nextOf, onlyThis, ribbon } from "./agenda.ts";

const zone = "Europe/Berlin";
const now = epochMilliseconds("2026-12-25T10:20:00Z");
const base = { calendar: "mine", color: "#1967d2", visibility: "default" as const, time: { kind: "instant" } as never };
const item = (event: string, start: string, end: string, more: object = {}) =>
  ({ ...base, id: event + start, event, recurrenceId: start, title: event, start: start as never, end: end as never, ...more });
const calendars = [{ id: "mine", owner: { id: "ada" }, access: "manage" as const }, { id: "team", owner: { id: "grace" }, access: "write" as const }];

test("the agenda is the person's own events and their invitations, each once", () => {
  const events = agendaEvents([
    item("review", "2026-12-25T13:00:00Z", "2026-12-25T14:00:00Z", { conferenceUrl: "https://meet.example.com/a" }),
    item("review", "2026-12-25T13:00:00Z", "2026-12-25T14:00:00Z", { calendar: "team", invited: true }),
    item("others", "2026-12-25T11:00:00Z", "2026-12-25T12:00:00Z", { calendar: "team" }),
    item("invited", "2026-12-25T09:00:00Z", "2026-12-25T09:30:00Z", { calendar: "team", invited: true, title: "", meeting: true }),
    item("declined", "2026-12-25T15:00:00Z", "2026-12-25T16:00:00Z", { response: "declined" }),
    item("hidden", "2026-12-25T15:00:00Z", "2026-12-25T16:00:00Z", { hidden: true }),
    item("unsafe", "2026-12-26T09:00:00Z", "2026-12-26T10:00:00Z", { conferenceUrl: "javascript:alert(1)" }),
    item("trip", "2026-12-24T23:00:00Z", "2026-12-26T23:00:00Z", { time: { kind: "allDay" } }),
  ], calendars, "ada", "Untitled");
  assert.deepEqual(events.map(({ title }) => title), ["trip", "Untitled", "review", "unsafe"]);
  assert.equal(events[2].join, "https://meet.example.com/a");
  assert.equal(events[3].join, undefined);
  assert.deepEqual(events.map(({ meeting }) => !!meeting), [false, true, false, false]);
  assert.equal(nextOf(events, now)?.title, "review");
  assert.equal(nextOf(events, epochMilliseconds("2026-12-25T09:10:00Z"))?.title, "Untitled");
  assert.equal(nextOf(events, epochMilliseconds("2026-12-27T09:10:00Z")), undefined);
  const days = agendaDays(events, zone, now, 3);
  assert.deepEqual(days.map(({ date, events }) => [date, events.map(({ title }) => title)]), [
    ["2026-12-25", ["trip", "Untitled", "review"]], ["2026-12-26", ["trip", "unsafe"]], ["2026-12-27", []],
  ]);
});

test("the ribbon covers the working day and stretches for what is outside it", () => {
  const events = agendaEvents([item("a", "2026-12-25T08:00:00Z", "2026-12-25T10:00:00Z"), item("b", "2026-12-25T19:30:00Z", "2026-12-25T20:30:00Z")], calendars, "ada", "");
  const [today, tomorrow] = agendaDays(events, zone, now, 2);
  const { from, to, blocks, now: mark } = ribbon(today, now);
  assert.equal((from - today.start) / 3600000, 9);
  assert.equal((to - today.start) / 3600000, 22);
  assert.deepEqual(blocks.map(({ start, length, past }) => [Math.round(start * 13 * 100) / 100, Math.round(length * 13 * 100) / 100, past]), [[0, 2, true], [11.5, 1, false]]);
  assert.ok(mark! > 0.15 && mark! < 0.2);
  assert.equal(ribbon(tomorrow, now).now, undefined);
});

test("the days ahead leave out an empty weekend, and take it back when nothing else fills the row", () => {
  const events = agendaEvents([item("trip", "2026-12-27T10:00:00Z", "2026-12-27T11:00:00Z")], calendars, "ada", "");
  const days = agendaDays(events, zone, now, 7);
  assert.deepEqual(daysAhead(days, 4).map(({ date }) => date), ["2026-12-25", "2026-12-27", "2026-12-28", "2026-12-29"]);
  assert.deepEqual(daysAhead(days, 7).map(({ date }) => date), days.map(({ date }) => date));
});

test("the gaps of a day are what its events leave of the working hours, from now on", () => {
  const events = agendaEvents([
    item("a", "2026-12-25T10:00:00Z", "2026-12-25T11:00:00Z"), item("b", "2026-12-25T10:30:00Z", "2026-12-25T12:00:00Z"),
    item("c", "2026-12-25T12:20:00Z", "2026-12-25T13:00:00Z"), item("d", "2026-12-28T08:00:00Z", "2026-12-28T09:00:00Z"),
    item("trip", "2026-12-24T23:00:00Z", "2026-12-25T23:00:00Z", { time: { kind: "allDay" } }),
  ], calendars, "ada", "");
  const days = agendaDays(events, zone, now, 4);
  const hours = (index: number) => gaps(days[index], now).map(({ start, end }) => [(start - days[index].start) / 3600000, (end - days[index].start) / 3600000]);
  assert.deepEqual(hours(0), [[14, 18]]);
  assert.deepEqual(hours(3), [[10, 18]]);
  assert.deepEqual(gaps(days[0], epochMilliseconds("2026-12-25T16:45:00Z")), []);
});

test("a time written before a title says when, and everything else is the title", () => {
  assert.deepEqual(named("15:30 Contract with legal"), { minutes: 930, title: "Contract with legal" });
  assert.deepEqual(named("9\uff1a05\uff0cStandup"), { minutes: 545, title: "Standup" });
  assert.deepEqual(named(" 24:10 is no time "), { title: "24:10 is no time" });
  assert.deepEqual(named("14:00"), { title: "14:00" });
  assert.deepEqual(named("Ship 1.0"), { title: "Ship 1.0" });
});

test("events that overlap stand side by side, and only they share the width", () => {
  const at = (start: number, end: number) => ({ start, end });
  assert.deepEqual(lanes([at(1, 3), at(2, 4), at(3, 5), at(6, 7)]).map(({ lane, of }) => [lane, of]), [[0, 2], [1, 2], [0, 2], [0, 1]]);
});

test("a widget names the one occurrence it shows", () => {
  const [once, weekly] = agendaEvents([item("a", "2026-12-25T08:00:00Z", "2026-12-25T10:00:00Z"), item("b", "2026-12-26T08:00:00Z", "2026-12-26T10:00:00Z", { recurring: true })], calendars, "ada", "");
  assert.deepEqual(onlyThis(once), {});
  assert.deepEqual(onlyThis(weekly), { scope: "this", recurrenceId: "2026-12-26T08:00:00Z" });
});

test("an event keeps its time by the clock when it moves over a day the clocks change", () => {
  // Berlin goes to summer time on 2027-03-28 and back on 2027-10-31.
  const at = (start: string, end: string) => ({ start: epochMilliseconds(start as never), end: epochMilliseconds(end as never) });
  assert.deepEqual(movedBy(at("2027-03-27T09:00:00Z", "2027-03-27T10:00:00Z"), 1, 0, zone), at("2027-03-28T08:00:00Z", "2027-03-28T09:00:00Z"));
  assert.deepEqual(movedBy(at("2027-10-30T08:00:00Z", "2027-10-30T09:00:00Z"), 2, 30, zone), at("2027-11-01T09:30:00Z", "2027-11-01T10:30:00Z"));
  assert.deepEqual(movedBy(at("2026-12-25T22:45:00Z", "2026-12-25T23:15:00Z"), 0, 30, zone), at("2026-12-25T23:15:00Z", "2026-12-25T23:45:00Z"));
  // Half past two is skipped on one of these days and comes twice on the other. The half hour stays one.
  assert.deepEqual(movedBy(at("2027-03-27T01:30:00Z", "2027-03-27T02:00:00Z"), 1, 0, zone), at("2027-03-28T01:30:00Z", "2027-03-28T02:00:00Z"));
  assert.deepEqual(movedBy(at("2027-10-31T01:30:00Z", "2027-10-31T02:00:00Z"), 0, 15, zone), at("2027-10-31T01:45:00Z", "2027-10-31T02:15:00Z"));
  // One that goes on past midnight ends at the hour it did.
  assert.deepEqual(movedBy(at("2027-03-27T21:00:00Z", "2027-03-28T04:00:00Z"), 1, 0, zone), at("2027-03-28T20:00:00Z", "2027-03-29T04:00:00Z"));
  assert.deepEqual(movedBy(at("2027-10-31T08:00:00Z", "2027-10-31T09:00:00Z"), -1, 0, zone), at("2027-10-30T07:00:00Z", "2027-10-30T08:00:00Z"));
});
