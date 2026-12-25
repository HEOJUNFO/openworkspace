import type { WeekDay } from "@open-workspace/core/localization";
import { addDays, calendarDays, weekDayOf } from "@open-workspace/intl/time";
import type { Fact } from "../activity";

export const WEEKS = 12;
export interface Rhythm {
  /** From the first day of the first week to today. */
  days: { date: string; count: number }[];
  weeks: number;
  total: number;
  /** What the current week holds so far. */
  week: { tasks: number; files: number; decisions: number };
}

/** The first day shown: whole weeks, no more than the organization keeps. */
export function firstShown(zone: string, now: number, firstDay: WeekDay, retentionDays: number) {
  const { today } = calendarDays(zone, now);
  const week = addDays(today, -((weekDayOf(today) - firstDay + 7) % 7));
  const weeks = Math.max(1, Math.min(WEEKS, Math.floor(retentionDays / 7)));
  return { today, week, weeks, from: addDays(week, -7 * (weeks - 1)) };
}

/**
 * A person's recorded work by day. A file saved many times in a day, or a conversation with many messages, is one
 * piece of work that day.
 */
export function rhythm(facts: readonly Fact[], zone: string, now: number, firstDay: WeekDay, retentionDays: number): Rhythm {
  const calendar = calendarDays(zone, now);
  const { today, week, weeks, from } = firstShown(zone, now, firstDay, retentionDays);
  const byDay = new Map<string, Set<string>>();
  const thisWeek = { tasks: new Set<string>(), files: new Set<string>(), decisions: new Set<string>() };
  for (const { source, action, id, at, reopened } of facts) {
    const date = calendar.day(at);
    if (date < from || date > today) continue;
    const day = byDay.get(date) ?? new Set();
    byDay.set(date, day);
    day.add(source === "drive" || source === "chat" ? source + id : [source, id, action, at].join());
    if (date < week) continue;
    // The square keeps what was done that day. A task that is open again is not among the week's results.
    if (source === "tasks") { if (!reopened) thisWeek.tasks.add(id); }
    else if (source === "drive") thisWeek.files.add(id);
    else if (source === "approvals" && action !== "submitted") thisWeek.decisions.add(id);
  }
  const days: Rhythm["days"] = [];
  for (let date = from; date <= today; date = addDays(date, 1)) days.push({ date, count: byDay.get(date)?.size ?? 0 });
  return {
    days, weeks, total: days.reduce((sum, { count }) => sum + count, 0),
    week: { tasks: thisWeek.tasks.size, files: thisWeek.files.size, decisions: thisWeek.decisions.size },
  };
}

/** Four depths of color above none. A quiet twelve weeks is not drawn as if one task were a busy day. */
export function depth(count: number, most: number) {
  return count ? Math.min(4, Math.ceil(count / Math.max(4, most) * 4)) : 0;
}
