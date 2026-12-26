import type { LocalDateTime, PlainDate, TimeZoneId } from "@open-workspace/core/localization";
import { addDays, calendarDays, createTimeService, epochMilliseconds, icalendarDstPolicy, instant, weekDayOf } from "@open-workspace/intl/time";
import type { CalendarView, EventKind, Occurrence, Response } from "./api";

/* What Calendar shows on the Workbench desk: the person's own events and the ones they are invited to. */

const MINUTE = 60000;
const HOUR = 60 * MINUTE;

export interface AgendaEvent {
  id: string;
  event: string;
  title: string;
  href: string;
  start: number;
  end: number;
  allDay: boolean;
  color: string;
  location?: string;
  /** A meeting held elsewhere. One of the workspace's own is `meeting`, and its room is asked for when it is near. */
  join?: string;
  meeting?: boolean;
  /** The start its rule gave this occurrence, by which one of several is named. */
  occurrence?: string;
  recurring?: boolean;
  /** Its time may be changed by this person. */
  editable?: boolean;
  /** An invitation, with what was answered. */
  invited?: boolean;
  response?: Response;
  kind?: EventKind;
}
type Shown = Pick<Occurrence, "id" | "event" | "calendar" | "recurrenceId" | "title" | "start" | "end" | "time" | "color" | "location" | "conferenceUrl" | "meeting" | "invited" | "hidden" | "response" | "visibility"> & Partial<Pick<Occurrence, "recurring" | "canEdit" | "eventKind">>;

export function agendaEvents(occurrences: readonly Shown[], calendars: readonly Pick<CalendarView, "id" | "owner" | "access">[], me: string | undefined, untitled: string): AgendaEvent[] {
  const own = new Set(calendars.filter(({ owner, access }) => me ? owner.id === me : access === "manage").map(({ id }) => id));
  const seen = new Set<string>();
  return occurrences.filter(item => {
    if (item.hidden || !item.event || item.response === "declined" || !own.has(item.calendar) && !item.invited) return false;
    const key = item.event + "/" + item.recurrenceId;
    return !seen.has(key) && seen.add(key);
  }).map(item => ({
    id: item.id, event: item.event, title: item.title || untitled, start: epochMilliseconds(item.start), end: epochMilliseconds(item.end),
    allDay: item.time.kind === "allDay", color: item.color, location: item.location,
    join: item.conferenceUrl && /^https:\/\//i.test(item.conferenceUrl) ? item.conferenceUrl : undefined,
    meeting: item.meeting && !item.conferenceUrl,
    occurrence: item.recurrenceId, recurring: item.recurring, editable: item.canEdit && !item.invited && item.time.kind !== "allDay",
    invited: item.invited, response: item.response, kind: item.eventKind,
    href: "#/calendar?" + new URLSearchParams({ calendar: item.calendar, event: item.event, anchor: "1", occurrence: item.recurrenceId }),
  })).sort((a, b) => Number(b.allDay) - Number(a.allDay) || a.start - b.start || a.end - b.end);
}

/** Names the one occurrence a widget shows. Without it Calendar takes a change to be for the whole series. */
export const onlyThis = ({ recurring, occurrence }: Pick<AgendaEvent, "recurring" | "occurrence">) => recurring ? { scope: "this" as const, recurrenceId: occurrence } : {};

const service = createTimeService();
/**
 * Another day by the clock on the wall, as in Calendar, since a day on which the clocks change has no 24 hours, and minutes
 * as they pass. An event within one day keeps its length, also where the hour it moves to is skipped or comes twice.
 */
export function movedBy({ start, end }: Pick<AgendaEvent, "start" | "end">, days: number, minutes: number, zone: TimeZoneId) {
  const local = (at: number) => service.toLocal(instant(at), zone).slice(0, 19);
  const shift = (at: number) => {
    if (!days) return at;
    const wall = new Date(Date.parse(local(at) + "Z") + days * 24 * HOUR).toISOString().slice(0, 19);
    return epochMilliseconds(service.toInstant(wall as LocalDateTime, zone, icalendarDstPolicy).instant!);
  };
  const from = shift(start);
  const to = local(start).slice(0, 10) === local(end - 1).slice(0, 10) ? from + end - start : shift(end);
  return { start: from + minutes * MINUTE, end: to + minutes * MINUTE };
}

export interface AgendaDay { date: PlainDate; start: number; end: number; events: AgendaEvent[] }

/** The next days with their events, today first. An event over several days is on each of them. */
export function agendaDays(events: readonly AgendaEvent[], zone: string, now: number, count: number): AgendaDay[] {
  const calendar = calendarDays(zone, now);
  return Array.from({ length: count }, (_, index) => {
    const date = addDays(calendar.today, index);
    const start = calendar.start(date);
    const end = calendar.end(date);
    return { date, start, end, events: events.filter(event => event.start < end && event.end > start) };
  });
}

/** The one to be ready for: under way or next. An event of the whole day waits for nothing. */
export const nextOf = (events: readonly AgendaEvent[], now: number) =>
  events.filter(({ allDay, end }) => !allDay && end > now).sort((a, b) => a.start - b.start)[0] as AgendaEvent | undefined;

/** The days worth a column: today, and after it the working days and the others that have something. */
export function daysAhead(days: readonly AgendaDay[], count: number): AgendaDay[] {
  const worth = days.filter((day, index) => !index || weekDayOf(day.date) < 6 || day.events.length > 0);
  return [...worth, ...days.filter(day => !worth.includes(day))].slice(0, count).sort((a, b) => a.start - b.start);
}

/** The hours a gap or an uninterrupted stretch is looked for in, and the shortest that is worth naming. */
export const WORKDAY = { from: 9, to: 18 };
const WORTH = 30 * MINUTE;

export interface Gap { start: number; end: number }

/** What is still free of a day's working hours, from the next five minutes on. */
export function gaps({ start, events }: AgendaDay, now: number, { from, to } = WORKDAY): Gap[] {
  const free: Gap[] = [];
  const last = start + to * HOUR;
  let at = Math.max(start + from * HOUR, now > start ? Math.ceil(now / (5 * MINUTE)) * 5 * MINUTE : 0);
  for (const event of [...events].filter(({ allDay }) => !allDay).sort((a, b) => a.start - b.start)) {
    if (Math.min(event.start, last) - at >= WORTH) free.push({ start: at, end: Math.min(event.start, last) });
    at = Math.max(at, event.end);
  }
  if (last - at >= WORTH) free.push({ start: at, end: last });
  return free;
}

/** What someone writes to put an event in: its title, after a time when they name one. */
export function named(text: string): { minutes?: number; title: string } {
  const found = /^\s*([01]?\d|2[0-3])[:\uff1a.]([0-5]\d)\s*(?:-|\u2013|,|\uff0c)?\s*(\S.*)$/u.exec(text);
  return found ? { minutes: Number(found[1]) * 60 + Number(found[2]), title: found[3].trim() } : { title: text.trim() };
}

/** Where a day's timed events stand side by side when they overlap: the lane of each and how many there are beside it. */
export function lanes<T extends Pick<AgendaEvent, "start" | "end">>(events: readonly T[]): { event: T; lane: number; of: number }[] {
  const placed: { event: T; lane: number; of: number }[] = [];
  let group: typeof placed = [];
  let until = -Infinity;
  const close = () => { const of = Math.max(0, ...group.map(({ lane }) => lane + 1)); for (const item of group) item.of = of; group = []; };
  for (const event of [...events].sort((a, b) => a.start - b.start || b.end - a.end)) {
    if (event.start >= until) close();
    let lane = 0;
    while (group.some(item => item.lane === lane && item.event.end > event.start)) lane++;
    const item = { event, lane, of: 1 };
    group.push(item); placed.push(item);
    until = Math.max(until, event.end);
  }
  close();
  return placed;
}

/** A day as a ribbon over the working hours, longer when something is earlier or later. Positions are shares of its length. */
export function ribbon({ start, end, events }: AgendaDay, now: number) {
  const timed = events.filter(({ allDay }) => !allDay);
  const from = Math.max(start, Math.min(start + WORKDAY.from * HOUR, ...timed.map(event => Math.floor((event.start - start) / HOUR) * HOUR + start)));
  const to = Math.min(end, Math.max(start + WORKDAY.to * HOUR, ...timed.map(event => Math.ceil((event.end - start) / HOUR) * HOUR + start)));
  const share = (at: number) => Math.max(0, Math.min(1, (at - from) / (to - from)));
  return {
    from, to, now: now > from && now < to ? share(now) : undefined,
    blocks: timed.map(event => ({ id: event.id, color: event.color, past: event.end <= now, start: share(event.start), length: share(event.end) - share(event.start) })),
  };
}
