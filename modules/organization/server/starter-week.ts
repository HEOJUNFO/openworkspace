import type { StarterTeamScenario } from "@open-workspace/core/starter-packs";
import { addDays, createTimeService, instant, weekDayOf, type PlainDate } from "@open-workspace/intl/time";

type Timed = { title: string; people: number[]; color?: string };

const clock = (hour: number) => `T${String(Math.floor(hour)).padStart(2, "0")}:${hour % 1 ? "30" : "00"}:00`;

/**
 * When a sample's meetings take place, on the clock of the person who opens it. The case's own come first: the next full
 * hour of a working day, for a sample at one in the morning looks like a mistake. The rest of the week is built around
 * them. Its first day may be a Saturday, so that whoever installs the sample then still sees a day at work. The days
 * after it are working days.
 */
export function starterWeek({ events, meetings }: Pick<StarterTeamScenario, "events" | "meetings">, now: number, timeZone: string) {
  const local = createTimeService().toLocal(instant(now + 15 * 60 * 1000), timeZone);
  const soon = Number(local.slice(11, 13)) + (local.slice(14, 16) === "00" ? 0 : 1);
  const workday = (date: PlainDate, count: number) => {
    for (let left = count; left > 0; left--) do date = addDays(date, 1); while (weekDayOf(date) > 5);
    return date;
  };
  const date = local.slice(0, 10);
  const first = soon < 18 ? date : workday(date, 1);
  const hour = soon >= 9 && soon < 18 ? soon : 10;
  const day = (count: number) => workday(first, count);
  const time = (count: number, from: number, hours: number) =>
    ({ kind: "zoned" as const, start: day(count) + clock(from), end: day(count) + clock(from + hours), timeZone });
  return {
    /** The day the week begins on, and each working day after it. */
    day,
    standUpFrom: weekDayOf(first) > 5 ? day(1) : first,
    meetings: meetings.map((meeting, index) => ({ ...meeting, time: time(index, hour, 0.5) })),
    events: events.map(({ title, people, color, day: count, hour: usual, hours }): Timed & { time: ReturnType<typeof time> } => {
      // What would meet a meeting of the case begins half an hour after that one ends.
      const taken = count < meetings.length && usual < hour + 0.5 && hour < usual + hours;
      return { title, people, color, time: time(count, taken ? hour + 1 : usual, hours) };
    }),
  };
}
