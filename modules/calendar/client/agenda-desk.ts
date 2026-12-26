import { useSession } from "@open-workspace/client-core/account";
import { useWidgetAction, useWidgetData } from "@open-workspace/client-core/desk";
import { useLocale, useT } from "@open-workspace/client-core/i18n";
import { displayTimeZone } from "@open-workspace/client-core/localization";
import { displayDate } from "@open-workspace/client-core/model";
import type { PlainDate } from "@open-workspace/core/localization";
import { addDays, calendarDays, createTimeService, instant } from "@open-workspace/intl/time";
import { useCallback, useMemo } from "react";
import { agendaEvents, movedBy, onlyThis, type AgendaEvent } from "./agenda";
import { calendarApi, type EventChanges, type EventView, type Response } from "./api";

/* What the two calendar widgets of the Workbench desk share: the person's own events, and what is done to them in place. */

const service = createTimeService();
const HOUR = 3600000;
const EVENTS = ["calendar.*"];

export const clock = (at: number, locale: string) => displayDate(at, locale, { hour: "numeric", minute: "2-digit" });

/** A few believable days for the gallery, where nobody's own are asked for. */
export function useSampleAgenda(preview: boolean | undefined, today: PlainDate) {
  const t = useT();
  const zone = displayTimeZone();
  return useMemo(() => {
    if (!preview) return undefined;
    const calendar = calendarDays(zone, Date.now());
    const at = (day: number, hour: number) => calendar.start(addDays(today, day)) + hour * HOUR;
    const soon = Math.ceil(Date.now() / HOUR) * HOUR;
    const event = (id: string, title: string, start: number, hours: number, color: string): AgendaEvent =>
      ({ id, event: id, title: t(`calendar.desk.sample.${title}`), href: "#/calendar", start, end: start + hours * HOUR, allDay: false, color });
    return [
      event("a", "review", soon, 1, "#1967d2"), event("b", "planning", soon + 2 * HOUR, .75, "#0b8043"), event("c", "call", soon + 3.5 * HOUR, 1, "#d81b60"),
      event("d", "lunch", at(1, 12), 1, "#0b8043"), event("e", "call", at(1, 15), .75, "#d81b60"), event("f", "review", at(2, 10), 1.5, "#1967d2"), event("g", "planning", at(2, 14), 1, "#8e24aa"),
      event("h", "review", at(3, 11), 1, "#1967d2"), event("i", "call", at(4, 14), 1, "#f09300"), event("j", "lunch", at(4, 12), 1, "#0b8043"), event("k", "planning", at(5, 10), 1, "#8e24aa"),
    ];
  }, [preview, zone, today, t]);
}

/** The person's events from one day up to another, which is not included. */
export function useAgenda(from: PlainDate, to: PlainDate, sample?: AgendaEvent[]) {
  const t = useT();
  const zone = displayTimeZone();
  const me = useSession()?.principal?.user.id;
  const untitled = t("calendar.noTitle");
  const load = useCallback(async () => {
    const { start } = calendarDays(zone, Date.now());
    const [calendars, occurrences] = await Promise.all([
      calendarApi.calendars(),
      calendarApi.events({ from: instant(start(from)), to: instant(start(to)), timeZone: zone }),
    ]);
    return agendaEvents(occurrences, calendars, me, untitled);
  }, [zone, me, untitled, from, to]);
  return useWidgetData(load, { events: EVENTS, sample });
}

export type AgendaActions = ReturnType<typeof useAgendaActions>;

/** Adds, moves and answers where the event stands. Each says what it did, with a way back where Calendar has one. */
export function useAgendaActions({ again, change }: Pick<ReturnType<typeof useAgenda>, "again" | "change">) {
  const t = useT();
  const locale = useLocale();
  const zone = displayTimeZone();
  const { busy, run } = useWidgetAction();
  const span = (start: number, end: number) => ({ kind: "zoned" as const, start: service.toLocal(instant(start), zone), end: service.toLocal(instant(end), zone), timeZone: zone });
  const date = (at: number) => service.toLocal(instant(at), zone).slice(0, 10);
  const when = (at: number) => displayDate(at, locale, { weekday: "short", hour: "numeric", minute: "2-digit" });
  const place = async (event: AgendaEvent, start: number, end: number) => {
    const { version } = await calendarApi.event(event.event);
    await calendarApi.update({ event: event.event, expectedVersion: version, time: span(start, end), ...onlyThis(event) });
    again();
  };
  return {
    busy,
    add(title: string, start: number, end: number, more?: EventChanges) {
      let made = "";
      return run("add", async () => {
        made = (await calendarApi.create({ title, time: span(start, end), ...more })).id;
        again();
      }, () => ({ text: t("calendar.desk.added", { title, when: when(start) }), undo: async () => { await calendarApi.remove({ event: made }); again(); } }));
    },
    move(event: AgendaEvent, days: number, minutes: number) {
      const { start, end } = movedBy(event, days, minutes, zone);
      change(all => all.map(item => item.id === event.id ? { ...item, start, end } : item).sort((a, b) => a.start - b.start));
      return run(event.id, () => place(event, start, end), { text: t("calendar.desk.moved", { title: event.title, when: when(start) }), undo: () => place(event, event.start, event.end) })
        .then(done => { if (!done) again(); return done; });
    },
    /** Gives back time kept for oneself, of a series only what is shown. Undoing keeps the same time again, as an event of its own. */
    release(event: AgendaEvent) {
      let was: EventView;
      return run(event.id, async () => {
        was = await calendarApi.event(event.event);
        await calendarApi.remove({ event: event.event, ...onlyThis(event) });
        again();
      }, () => ({ text: t("calendar.desk.removed", { title: event.title }), undo: async () => {
        const { calendar, title, description, location, color, eventKind, autoDecline, declineMessage, busy, visibility, attendees, attachments, reminderMinutes, time } = was;
        await calendarApi.create({
          calendar, title, description, location, color, eventKind, autoDecline, declineMessage, busy, visibility, attachments, reminderMinutes, attendees: attendees.map(({ id }) => id),
          time: time.kind === "allDay" ? { kind: "allDay", start: date(event.start), end: date(event.end) } : span(event.start, event.end),
        });
        again();
      } }));
    },
    answer: (event: AgendaEvent, response: Response) => run(event.id, async () => {
      await calendarApi.respond({ event: event.event, response, ...(event.recurring && { recurrenceId: event.occurrence }) });
      change(all => all.map(item => item.id === event.id ? { ...item, response } : item));
      again();
    }, { text: t(response === "declined" ? "calendar.desk.declined" : "calendar.desk.accepted", { title: event.title }) }),
  };
}
