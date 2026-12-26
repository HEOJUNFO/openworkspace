import type { WidgetProps } from "@open-workspace/client-core/apps";
import { callCapability } from "@open-workspace/client-core/capabilities";
import { useMinute, useWidgetReport, WidgetWaiting } from "@open-workspace/client-core/desk";
import { useLocale, useT } from "@open-workspace/client-core/i18n";
import { displayNumber, displayTimeZone, useFormatLocale, useLocalizationPreferences } from "@open-workspace/client-core/localization";
import { displayDate } from "@open-workspace/client-core/model";
import { UserText } from "@open-workspace/client-core/text";
import { Button } from "@open-workspace/client-core/ui/Button";
import { ChevronLeft, ChevronRight, Plus, Video } from "@open-workspace/client-core/ui/icons";
import { IconButton } from "@open-workspace/client-core/ui/IconButton";
import { Menu } from "@open-workspace/client-core/ui/Menu";
import { Figure, QuickField, Widget } from "@open-workspace/client-core/widget-kit";
import type { PlainDate, WeekDay } from "@open-workspace/core/localization";
import { MEETING_CODE } from "@open-workspace/core/meeting-code";
import { addDays, addMonths, calendarDays, daysBetween } from "@open-workspace/intl/time";
import { useEffect, useRef, useState, type CSSProperties, type PointerEvent as ReactPointer } from "react";
import { agendaDays, daysAhead, gaps, lanes, named, nextOf, ribbon, WORKDAY, type AgendaDay, type AgendaEvent, type Gap } from "./agenda";
import { clock, useAgenda, useAgendaActions, useSampleAgenda, type AgendaActions } from "./agenda-desk";
import { calendarApi } from "./api";
import { dateText, dayNumber, hourText } from "./format";
import { monthDays } from "./layout";
import "./agenda-widget.css";

const MINUTE = 60000;
const HOUR = 60 * MINUTE;
const DAYS = 7;

const tint = (color: string) => ({ "--event": color }) as CSSProperties;
const dayHref = (date: PlainDate) => "#/calendar/day/" + date;

/** An hour of the day as an axis names it: 14 where a day has 24 hours, 2 PM where it has twice 12. */
function hourMark(hour: number, locale: string) {
  return new Intl.DateTimeFormat(locale, { hour: "numeric", timeZone: "UTC" }).resolvedOptions().hour12 ? hourText(hour, locale) : displayNumber(hour);
}

/** How far off something is, as people say it: in 25 min, tomorrow, on Tuesday. */
function useUntil() {
  const t = useT();
  const locale = useLocale();
  return ({ start, end }: AgendaEvent, now: number, zone: string) => {
    const say = (value: number, unit: Intl.RelativeTimeFormatUnit) => new Intl.RelativeTimeFormat(locale, { numeric: "auto", style: "short" }).format(value, unit);
    if (start <= now) return t("calendar.desk.underWay", { left: Math.max(1, Math.ceil((end - now) / MINUTE)) });
    const minutes = Math.ceil((start - now) / MINUTE);
    if (minutes < 60) return say(minutes, "minute");
    const calendar = calendarDays(zone, now);
    const date = calendar.day(start);
    if (date === calendar.today) return say(Math.round(minutes / 60), "hour");
    return date === addDays(calendar.today, 1) ? say(1, "day") : displayDate(start, locale, { weekday: "long" });
  };
}

/** The way into the meeting of an event that is about to begin or under way, once it is known. */
function useRoom(next: AgendaEvent | undefined, now: number) {
  const near = !!next && next.start - now < 15 * MINUTE;
  const asked = near && next.meeting ? next.event : undefined;
  const [room, setRoom] = useState<{ event: string; href: string }>();
  useEffect(() => {
    if (!asked) return;
    let active = true;
    void (async () => {
      const { attachments } = await calendarApi.event(asked);
      const meeting = attachments.find(({ type }) => type === "meet.meeting")?.id;
      if (!meeting) return;
      const { meeting: { code } } = await callCapability<{ meeting: { code: string } }>("meet.meeting.get", { meeting });
      if (active && MEETING_CODE.test(code)) setRoom({ event: asked, href: "#/meet/" + code });
    })().catch(() => { /* A meeting this person cannot open has no button; the event says the rest. */ });
    return () => { active = false; };
  }, [asked]);
  if (!near) return undefined;
  return next.join ? { href: next.join, target: "_blank", rel: "noopener noreferrer" } : room && room.event === asked ? { href: room.href } : undefined;
}
type Room = ReturnType<typeof useRoom>;

interface Shared { now: number; actions: AgendaActions; compact: boolean }

const Join = ({ room }: { room: NonNullable<Room> }) => {
  const t = useT();
  return <a className="ow-ui-btn" data-variant="filled" data-size="sm" {...room}><Video size={18} aria-hidden/>{t("calendar.feed.join")}</a>;
};

/** Going or not, asked where the invitation stands. */
function Answer({ event, actions }: { event: AgendaEvent; actions: AgendaActions }) {
  const t = useT();
  return <span className="ag-answer" role="group" aria-label={t("calendar.going")}>
    <Button size="sm" disabled={!!actions.busy} onClick={() => void actions.answer(event, "accepted")}>{t("calendar.desk.go")}</Button>
    <Button size="sm" variant="tonal" disabled={!!actions.busy} onClick={() => void actions.answer(event, "declined")}>{t("calendar.desk.skip")}</Button>
  </span>;
}

/** The time of an event. Someone who may change it does so from here. */
function Time({ event, actions, short }: { event: AgendaEvent; actions: AgendaActions; short?: boolean }) {
  const t = useT();
  const locale = useLocale();
  const text = <bdi>{short ? clock(event.start, locale) : t("calendar.desk.range", { from: clock(event.start, locale), to: clock(event.end, locale) })}</bdi>;
  if (!event.editable) return <span className="ag-time">{text}</span>;
  return <Menu trigger={text} triggerLabel={t("calendar.desk.change", { title: event.title })} triggerClassName="ag-time" entries={[
    { id: "15", label: t("calendar.desk.later", { minutes: 15 }), onSelect: () => void actions.move(event, 0, 15) },
    { id: "30", label: t("calendar.desk.later", { minutes: 30 }), onSelect: () => void actions.move(event, 0, 30) },
    { id: "day", label: t("calendar.desk.nextDay"), onSelect: () => void actions.move(event, 1, 0) },
    { id: "line", separator: true },
    { id: "open", label: t("calendar.desk.open"), onSelect: () => { location.hash = event.href; } },
  ]}/>;
}

/** One line that puts an event into a day. It names the time it would take, and gives way to one written before the title. */
function Adding({ day, gap, actions, close }: { day: AgendaDay; gap: Gap; actions: AgendaActions; close(): void }) {
  const t = useT();
  const locale = useLocale();
  return <QuickField label={t("calendar.desk.addAt", { time: clock(gap.start, locale) })} action={t("calendar.desk.add")} icon={Plus} focus cancel={close} max={500} send={async text => {
    const { minutes, title } = named(text);
    const start = minutes === undefined ? gap.start : day.start + minutes * MINUTE;
    const next = day.events.find(event => !event.allDay && event.start > start)?.start ?? Infinity;
    const taken = await actions.add(title, start, Math.max(start + 15 * MINUTE, Math.min(start + HOUR, next)));
    if (taken) close();
    return taken;
  }}/>;
}
const firstGap = (day: AgendaDay, now: number): Gap => gaps(day, now)[0] ?? { start: Math.max(day.start + WORKDAY.from * HOUR, Math.ceil(now / (30 * MINUTE)) * 30 * MINUTE), end: day.end };

function Today({ day, now, compact }: { day: AgendaDay; now: number; compact: boolean }) {
  const t = useT();
  const locale = useLocale();
  const format = useFormatLocale();
  const { blocks } = ribbon(day, now);
  const left = day.events.filter(({ end, allDay }) => allDay || end > now);
  return <Widget compact={compact}>
    <a className="ag-icon" href="#/calendar" aria-label={t("calendar.desk.left", { date: displayDate(day.start, locale, { weekday: "long", month: "long", day: "numeric" }), count: left.length })}>
      <span><small>{displayDate(day.start, locale, { weekday: "short" })}</small><Figure>{dayNumber(day.date, format)}</Figure></span>
      {!compact && <span className="ag-column">{blocks.map(block => <i key={block.id} data-past={block.past || undefined} style={{ ...tint(block.color), insetBlockStart: block.start * 100 + "%", height: `max(4px, ${block.length * 100}%)` }}/>)}</span>}
    </a>
  </Widget>;
}

function Ribbon({ day, now, next }: { day: AgendaDay; now: number; next?: AgendaEvent }) {
  const format = useFormatLocale();
  const { from, to, blocks, now: mark } = ribbon(day, now);
  const first = Math.round((from - day.start) / HOUR), last = Math.round((to - day.start) / HOUR);
  const step = last - first > 14 ? 4 : last - first > 8 ? 3 : 2;
  const marks = Array.from({ length: Math.floor((last - first) / step) + 1 }, (_, index) => first + index * step);
  return <span className="ag-ribbon" aria-hidden>
    <span>
      {blocks.map(block => <i key={block.id} data-past={block.past || undefined} data-next={block.id === next?.id || undefined} style={{ ...tint(block.color), insetInlineStart: block.start * 100 + "%", width: `max(6px, calc(${block.length * 100}% - 2px))` }}/>)}
      {mark !== undefined && <b style={{ insetInlineStart: mark * 100 + "%" }}/>}
    </span>
    <small>{marks.map(hour => <bdi key={hour} style={{ insetInlineStart: (hour - first) / (last - first) * 100 + "%" }} data-edge={hour === first ? "start" : hour === last ? "end" : undefined}>{hourMark(hour, format)}</bdi>)}</small>
  </span>;
}

function Next({ events, days, zone, now, compact, actions }: Shared & { events: AgendaEvent[]; days: AgendaDay[]; zone: string }) {
  const t = useT();
  const locale = useLocale();
  const format = useFormatLocale();
  const until = useUntil();
  const next = nextOf(events, now);
  const room = useRoom(next, now);
  const day = next ? days.find(({ start, end }) => next.start < end && next.end > start) ?? days[0] : days[0];
  const left = days[0].events.filter(event => !event.allDay && event.start > now && event.id !== next?.id).length;
  const asked = !!next?.invited && !next.response;
  return <Widget compact={compact} className="ag-next">
    <div className="ag-top">
      <div>
        <p className="wk-kicker"><span>{next ? until(next, now, zone) : displayDate(days[0].start, locale, { weekday: "long" })}</span></p>
        {next ? <a className="wk-title" data-lines={compact ? 3 : 1} href={next.href}><UserText>{next.title}</UserText></a> : <p className="wk-title">{t("calendar.desk.none")}</p>}
        {next && <p className="wk-note ag-line"><Time event={next} actions={actions}/>{!compact && (next.location ? <bdi>{next.location}</bdi> : left > 0 && <span>{t("calendar.desk.leftToday", { count: left })}</span>)}</p>}
      </div>
      {!compact && <a className="ag-date" href={dayHref(day.date)} aria-label={displayDate(day.start, locale, { weekday: "long", month: "long", day: "numeric" })}>
        <small>{displayDate(day.start, locale, { weekday: "short" })}</small><Figure>{dayNumber(day.date, format)}</Figure>
      </a>}
    </div>
    {room || asked ? <div className="wk-do">{asked && next && <Answer event={next} actions={actions}/>}{room && <Join room={room}/>}</div> : <Ribbon day={day} now={now} next={next}/>}
  </Widget>;
}

function Ahead({ events, days, now, compact, actions }: Shared & { events: AgendaEvent[]; days: AgendaDay[] }) {
  const t = useT();
  const locale = useLocale();
  const format = useFormatLocale();
  const [adding, setAdding] = useState<PlainDate>();
  const next = nextOf(events, now);
  const room = useRoom(next, now);
  return <Widget compact={compact} className="ag-days">
    {days.map((day, index) => {
      const left = index ? day.events : day.events.filter(({ end, allDay }) => allDay || end > now);
      const fits = adding === day.date ? 2 : 3;
      const shown = left.slice(0, fits);
      const full = displayDate(day.start, locale, { weekday: "long", month: "long", day: "numeric" });
      return <section key={day.date} data-today={!index || undefined}>
        <header>
          <a href={dayHref(day.date)} aria-label={full}><b>{dayNumber(day.date, format)}</b><span>{displayDate(day.start, locale, { weekday: "short" })}</span></a>
          {!compact && <IconButton icon={Plus} label={t("calendar.desk.addOn", { day: full })} size="sm" title={t("calendar.desk.add")} aria-expanded={adding === day.date} onClick={() => setAdding(adding === day.date ? undefined : day.date)}/>}
        </header>
        {adding === day.date && <Adding day={day} gap={firstGap(day, now)} actions={actions} close={() => setAdding(undefined)}/>}
        {shown.map(event => <div key={event.id} className="ag-chip" style={tint(event.color)}>
          {!index && !compact && <time>{event.allDay ? t("calendar.allDay") : clock(event.start, locale)}</time>}
          <a href={event.href} title={event.allDay ? event.title : `${clock(event.start, locale)} ${event.title}`}><UserText>{event.title}</UserText></a>
          {!index && room && event.id === next?.id && <a className="ag-enter" {...room} aria-label={t("calendar.feed.join")} title={t("calendar.feed.join")}><Video size={16} aria-hidden/></a>}
        </div>)}
        {left.length > shown.length && <a className="ag-more" href={dayHref(day.date)}>{t("calendar.desk.more", { count: displayNumber(left.length - shown.length) })}</a>}
        {!left.length && adding !== day.date && <p className="ag-more">{t(!index && day.events.length ? "calendar.desk.over" : "calendar.desk.free")}</p>}
      </section>;
    })}
  </Widget>;
}

/** The month as dots. A press shows that day beside it. */
function Month({ events, date, today, chosen, firstDay, zone, go, choose }: {
  events: AgendaEvent[]; date: PlainDate; today: PlainDate; chosen: PlainDate; firstDay: WeekDay; zone: string; go(months: number): void; choose?(date: PlainDate): void;
}) {
  const t = useT();
  const locale = useLocale();
  const format = useFormatLocale();
  const dates = monthDays(date, firstDay);
  const { start } = calendarDays(zone);
  const month = date.slice(0, 7);
  return <div className="ag-month">
    <header>
      <a className="wk-title" href={"#/calendar/month/" + date}>{dateText(date, locale, { month: "long", year: "numeric" })}</a>
      <IconButton icon={ChevronLeft} label={t("calendar.desk.monthBefore")} size="sm" onClick={() => go(-1)}/>
      <IconButton icon={ChevronRight} label={t("calendar.desk.monthAfter")} size="sm" onClick={() => go(1)}/>
    </header>
    <div style={{ "--weeks": dates.length / 7 } as CSSProperties}>
      {dates.slice(0, 7).map(day => <span key={day} aria-hidden>{dateText(day, locale, { weekday: "narrow" })}</span>)}
      {dates.map(day => {
        if (day.slice(0, 7) !== month) return <i key={day}/>;
        const from = start(day), to = start(addDays(day, 1));
        const held = events.filter(event => event.start < to && event.end > from);
        const label = t("calendar.desk.day", { date: dateText(day, locale, { weekday: "long", month: "long", day: "numeric" }), count: held.length });
        const body = <><b>{dayNumber(day, format)}</b><i>{held.slice(0, 3).map(({ id, color }) => <u key={id} style={tint(color)}/>)}</i></>;
        const state = { "data-today": day === today || undefined, "data-past": day < today || undefined };
        return choose ? <button key={day} type="button" {...state} aria-label={label} aria-pressed={day === chosen} onClick={() => choose(day)}>{body}</button>
          : <a key={day} {...state} aria-label={label} href={dayHref(day)}>{body}</a>;
      })}
    </div>
  </div>;
}

/** What is left of one day, with the room between things to put more in. */
function Plan({ day, today, now, compact, actions, height }: Shared & { day: AgendaDay; today: boolean; height: number }) {
  const t = useT();
  const locale = useLocale();
  const [adding, setAdding] = useState<number>();
  const next = nextOf(day.events, now);
  const room = useRoom(today ? next : undefined, now);
  useEffect(() => setAdding(undefined), [day.date]);
  const left = day.events.filter(event => event.allDay || event.end > now || !today);
  let free = day.end > now ? gaps(day, now) : [];
  const EVENT = 46, FREE = 36;
  // The shortest gaps go first when the day is too full for its place, then the last events.
  while (free.length && left.length * EVENT + free.length * FREE > height && !(adding !== undefined && free.length === 1)) {
    const least = free.reduce((a, b) => a.end - a.start <= b.end - b.start ? a : b);
    free = free.filter(gap => gap !== least);
  }
  const fit = Math.max(1, Math.floor((height - free.length * FREE) / EVENT));
  const shown = left.length > fit ? left.slice(0, fit - 1) : left;
  const rows = [...shown.map(event => ({ at: event.allDay ? 0 : event.start, event, gap: undefined })), ...free.map(gap => ({ at: gap.start, gap, event: undefined }))].sort((a, b) => a.at - b.at);
  const span = (ms: number) => {
    const hours = Math.floor(ms / HOUR), minutes = Math.round(ms % HOUR / MINUTE);
    return t("calendar.desk.span", { hours, minutes });
  };
  return <div className="ag-plan">
    <header>
      <a className="wk-head" href={dayHref(day.date)}>{displayDate(day.start, locale, { weekday: "long", month: "long", day: "numeric" })}</a>
      <span className="wk-note">{t(today && day.events.length && !left.length ? "calendar.desk.over" : "calendar.desk.count", { count: left.length })}</span>
    </header>
    <div>
      {rows.map(({ event, gap }) => event
        ? <div key={event.id} className="ag-block" style={{ ...tint(event.color), flexGrow: event.allDay ? 0 : Math.max(.5, Math.min(2, (event.end - event.start) / HOUR)) }}>
            <a href={event.href}><UserText>{event.title}</UserText></a>
            {event.invited && !event.response && !compact ? <Answer event={event} actions={actions}/>
              : room && event.id === next?.id ? <Join room={room}/>
              : event.allDay ? <span className="ag-time">{t("calendar.allDay")}</span> : <Time event={event} actions={actions}/>}
          </div>
        : adding === gap.start ? <Adding key={gap.start} day={day} gap={gap} actions={actions} close={() => setAdding(undefined)}/>
        : <button key={gap.start} type="button" className="ag-gap" style={{ flexGrow: Math.min(2, (gap.end - gap.start) / HOUR) * .6 }} aria-label={t("calendar.desk.addAt", { time: clock(gap.start, locale) })} onClick={() => setAdding(gap.start)}>
            <span><i>{t("calendar.desk.gap", { span: span(gap.end - gap.start) })}</i><b><Plus size={16} aria-hidden/>{t("calendar.desk.add")}</b></span>
          </button>)}
      {left.length > shown.length && <a className="ag-more" href={dayHref(day.date)}>{t("calendar.desk.more", { count: displayNumber(left.length - shown.length) })}</a>}
      {!rows.length && <p className="wk-text">{t(day.events.length ? "calendar.desk.over" : "calendar.desk.free")}</p>}
    </div>
  </div>;
}

/** The days as a timetable. An event is dragged to another time or day, and an empty place takes a new one. */
function Week({ days, now, compact, actions }: Shared & { days: AgendaDay[] }) {
  const t = useT();
  const locale = useLocale();
  const format = useFormatLocale();
  const board = useRef<HTMLDivElement>(null);
  const dragged = useRef(false);
  const [drag, setDrag] = useState<{ id: string; minutes: number; column: number }>();
  const [adding, setAdding] = useState<{ date: PlainDate; start: number }>();
  const spans = days.map(day => ribbon(day, now));
  const first = Math.min(...spans.map(({ from }, index) => (from - days[index].start) / HOUR)), last = Math.max(...spans.map(({ to }, index) => (to - days[index].start) / HOUR));
  const hours = last - first;
  const place = (at: number, day: AgendaDay) => ((at - day.start) / HOUR - first) / hours * 100;
  const step = hours > 6 ? 3 : 2;

  function grab(down: ReactPointer, event: AgendaEvent, column: number) {
    dragged.current = false;
    if (!event.editable || down.button || down.pointerType !== "mouse" || !board.current || actions.busy) return;
    const box = board.current.getBoundingClientRect();
    const across = getComputedStyle(board.current).direction === "rtl" ? -1 : 1;
    let to: { id: string; minutes: number; column: number } | undefined;
    const move = (at: PointerEvent) => {
      const x = (at.clientX - down.clientX) * across, y = at.clientY - down.clientY;
      if (!to && Math.hypot(x, y) < 5) return;
      dragged.current = true;
      to = { id: event.id, minutes: Math.round(y / box.height * hours * 4) * 15, column: Math.max(0, Math.min(days.length - 1, column + Math.round(x / (box.width / days.length)))) };
      setDrag(to);
    };
    const stop = () => { window.removeEventListener("pointermove", move); window.removeEventListener("pointerup", drop); window.removeEventListener("keydown", quit); setDrag(undefined); };
    const quit = (key: KeyboardEvent) => { if (key.key === "Escape") { to = undefined; stop(); } };
    const drop = () => {
      stop();
      if (to && (to.minutes || to.column !== column)) void actions.move(event, daysBetween(days[column].date, days[to.column].date), to.minutes);
    };
    window.addEventListener("pointermove", move); window.addEventListener("pointerup", drop); window.addEventListener("keydown", quit);
  }

  return <Widget compact={compact} className="ag-week" style={{ "--days": days.length } as CSSProperties}>
    <div className="ag-heads"><i/>{days.map((day, index) => {
      const whole = day.events.filter(({ allDay }) => allDay);
      const full = displayDate(day.start, locale, { weekday: "long", month: "long", day: "numeric" });
      return <header key={day.date} data-today={!index || undefined}>
        <a href={dayHref(day.date)} aria-label={full}><b>{dayNumber(day.date, format)}</b><span>{displayDate(day.start, locale, { weekday: "short" })}</span></a>
        {whole[0] && <a className="ag-chip" href={whole[0].href} style={tint(whole[0].color)} title={whole.map(({ title }) => title).join(", ")}><UserText>{whole[0].title}</UserText></a>}
        <IconButton icon={Plus} label={t("calendar.desk.addOn", { day: full })} size="sm" title={t("calendar.desk.add")} onClick={() => setAdding({ date: day.date, start: firstGap(day, now).start })}/>
      </header>;
    })}</div>
    <div className="ag-table">
      <div className="ag-hours" aria-hidden>{Array.from({ length: Math.floor(hours / step) + 1 }, (_, index) => <span key={index} style={{ insetBlockStart: index * step / hours * 100 + "%" }}>{hourMark(first + index * step, format)}</span>)}</div>
      <div ref={board} className="ag-board" data-dragging={drag ? "" : undefined}>
        {Array.from({ length: hours + 1 }, (_, index) => <hr key={index} aria-hidden data-main={index % step === 0 || undefined} style={{ insetBlockStart: index / hours * 100 + "%" }}/>)}
        {days.map((day, column) => <div key={day.date} data-today={!column || undefined} onClick={click => {
          if (click.target !== click.currentTarget) return;
          const box = click.currentTarget.getBoundingClientRect();
          setAdding({ date: day.date, start: day.start + (first + Math.floor((click.clientY - box.top) / box.height * hours * 2) / 2) * HOUR });
        }}>
          {lanes(day.events.filter(({ allDay }) => !allDay)).map(({ event, lane, of }) => {
            const shift = drag?.id === event.id ? drag : undefined;
            const low = (Math.min(event.end, day.end) - event.start) / HOUR / hours * 100;
            return <a key={event.id} href={event.href} draggable={false} className="ag-event" data-past={event.end <= now || undefined} data-short={(event.end - event.start) / HOUR / hours * 330 < 34 || undefined} data-drag={shift ? "" : undefined} data-grab={event.editable || undefined}
              title={`${clock(event.start, locale)} – ${clock(event.end, locale)} ${event.title}`}
              onPointerDown={down => grab(down, event, column)} onClick={click => {
                // Letting go of it is no press on it. Enter, which comes without a pointer, always opens it.
                if (dragged.current && click.detail) click.preventDefault();
                dragged.current = false;
              }}
              style={{ ...tint(event.color), insetBlockStart: place(event.start, day) + "%", height: `max(18px, calc(${low}% - 2px))`, insetInlineStart: lane / of * 100 + "%", width: `calc(${100 / of}% - 3px)`,
                ...(shift && { translate: `${(shift.column - column) * 100 * of}% ${shift.minutes / 60 / hours * (board.current?.clientHeight ?? 0)}px` }) }}>
              <b><UserText>{event.title}</UserText></b><small>{clock(event.start + (shift?.minutes ?? 0) * MINUTE, locale)}</small>
            </a>;
          })}
          {!column && now > day.start + first * HOUR && now < day.start + last * HOUR && <em aria-hidden style={{ insetBlockStart: place(now, day) + "%" }}/>}
          {adding?.date === day.date && <div className="ag-put" style={{ insetBlockStart: `min(${place(adding.start, day)}%, calc(100% - 40px))` }}><Adding day={day} gap={{ start: adding.start, end: adding.start + HOUR }} actions={actions} close={() => setAdding(undefined)}/></div>}
        </div>)}
      </div>
    </div>
  </Widget>;
}

/** Calendar on the Workbench desk: the date, the next event, the days ahead, the month, or the days as a timetable. */
export default function AgendaWidget({ size, compact, preview }: WidgetProps) {
  const t = useT();
  const zone = displayTimeZone();
  const firstDay = (useLocalizationPreferences()?.context.firstDayOfWeek ?? 7) as WeekDay;
  const now = useMinute();
  const { today, start, end } = calendarDays(zone, now);
  const [chosen, setChosen] = useState<PlainDate>();
  const [month, setMonth] = useState<PlainDate>();
  const wide = size === "large" || size === "xlarge" && compact;
  const shownMonth = month ?? today;
  const weeks = monthDays(shownMonth, firstDay);
  const from = wide && weeks[0] < today ? weeks[0] : today;
  const ahead = addDays(today, DAYS);
  const to = wide && weeks[weeks.length - 1] >= ahead ? addDays(weeks[weeks.length - 1], 1) : ahead;
  const agenda = useAgenda(from, to, useSampleAgenda(preview, today));
  const actions = useAgendaActions(agenda);
  const { data, failed, retry } = agenda;
  const soon = data && nextOf(data, now);
  useWidgetReport({ headline: soon && soon.start - now < HOUR && soon.start > now ? t("calendar.desk.headline", { minutes: Math.ceil((soon.start - now) / MINUTE), title: soon.title }) : undefined });
  if (!data) return <Widget compact={compact}><WidgetWaiting failed={failed} retry={retry}/></Widget>;
  const days = agendaDays(data, zone, now, DAYS);
  const shared = { now, actions, compact };
  if (size === "icon") return <Today day={days[0]} now={now} compact={compact}/>;
  if (size === "small") return <Next {...shared} events={data} days={days} zone={zone}/>;
  if (size === "medium") return <Ahead {...shared} events={data} days={daysAhead(days, compact ? 3 : 5)}/>;
  if (!wide) return <Week {...shared} days={daysAhead(days, 5)}/>;
  const date = chosen ?? today;
  const plan: AgendaDay = { date, start: start(date), end: end(date), events: data.filter(event => event.start < end(date) && event.end > start(date)) };
  const grid = <Month events={data} date={shownMonth} today={today} chosen={date} firstDay={firstDay} zone={zone}
    go={months => setMonth(addMonths(shownMonth.slice(0, 8) + "01" as PlainDate, months))} choose={compact && size === "large" ? undefined : setChosen}/>;
  if (compact && size === "large") return <Widget compact className="ag-full">{grid}</Widget>;
  return <Widget compact={compact} className="ag-full">{grid}<Plan {...shared} day={plan} today={daysBetween(today, date) === 0} height={compact ? 190 : 336}/></Widget>;
}
