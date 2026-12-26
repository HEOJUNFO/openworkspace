import assert from "node:assert/strict";
import { test } from "node:test";
import { starterPackById, starterTeamScenario } from "@open-workspace/core/starter-packs";
import { weekDayOf } from "@open-workspace/intl/time";
import { starterWeek } from "./starter-week.ts";

const story = starterTeamScenario(starterPackById("simulated-company")!, "en-US");
const HOUR = 60 * 60 * 1000;
// Whole, half and quarter hours from UTC, both sides of it, with and without a change of the clock in these weeks.
const zones = ["Asia/Shanghai", "Asia/Kolkata", "Asia/Kathmandu", "Asia/Tehran", "Australia/Adelaide", "Pacific/Auckland", "Europe/Berlin", "America/New_York", "UTC"];

test("a sample's week has no two meetings at once and none at night, whenever and wherever it is installed", () => {
  for (const timeZone of zones) {
    for (const from of ["2026-03-23", "2026-10-26"]) {
      for (let now = Date.parse(from); now < Date.parse(from) + 14 * 24 * HOUR; now += 25 * 60 * 1000) {
        const at = `${new Date(now).toISOString()} in ${timeZone}`;
        const week = starterWeek(story, now, timeZone);
        const timed = [...week.meetings, ...week.events].map(({ title, time }) => ({ title, ...time })).sort((a, b) => a.start.localeCompare(b.start));
        assert.equal(timed.length, 16);
        for (const [i, { title, start, end }] of timed.entries()) {
          assert.ok(start.slice(11) >= "09:00:00" && end.slice(11) <= "19:00:00", `${title} at ${start}, installed ${at}`);
          assert.ok(!i || timed[i - 1].end <= start, `${title} at ${start} meets ${timed[i - 1]?.title}, installed ${at}`);
          assert.ok(start.slice(0, 10) === week.day(0) || weekDayOf(start.slice(0, 10)) < 6, `${title} on ${start}, installed ${at}`);
          // The short meeting of every morning, a quarter of an hour from half past nine.
          assert.ok(end.slice(11) <= "09:30:00" || start.slice(11) >= "09:45:00", `${title} at ${start}, installed ${at}`);
        }
        assert.ok(weekDayOf(week.standUpFrom) < 6);
        const local = new Date(now).toLocaleDateString("en-CA", { timeZone });
        assert.ok(week.day(0) >= local, `the week begins on ${week.day(0)}, installed ${at}`);
      }
    }
  }
});

test("nobody of the sample is at the customer's and in a meeting on the same day", () => {
  const away = story.events.filter(({ day, people }) => day === story.visit.day && people.some(person => story.visit.people.includes(person)));
  assert.deepEqual(away.map(({ title }) => title), []);
});
