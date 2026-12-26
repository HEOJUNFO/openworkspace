import type { WidgetProps } from "@open-workspace/client-core/apps";
import { useMinute, WidgetWaiting } from "@open-workspace/client-core/desk";
import { useLocale, useT } from "@open-workspace/client-core/i18n";
import { displayNumber, displayTimeZone } from "@open-workspace/client-core/localization";
import { displayDate } from "@open-workspace/client-core/model";
import { Button } from "@open-workspace/client-core/ui/Button";
import { Figure, Widget } from "@open-workspace/client-core/widget-kit";
import { addDays, calendarDays, weekDayOf } from "@open-workspace/intl/time";
import { agendaDays, gaps, WORKDAY, type AgendaDay, type Gap } from "./agenda";
import { clock, useAgenda, useAgendaActions, useSampleAgenda } from "./agenda-desk";
import "./agenda-widget.css";

const MINUTE = 60000;
const HOUR = 60 * MINUTE;
/** Today and the next five working days. */
const DAYS = 8;
/** The longest a single press keeps free; Calendar takes any other length. */
const KEEP = 2 * HOUR;

const length = ({ start, end }: Gap) => end - start;
const longest = (free: readonly Gap[]) => free.reduce<Gap | undefined>((best, gap) => !best || length(gap) > length(best) ? gap : best, undefined);
const hoursOf = (ms: number) => Math.floor(ms / (30 * MINUTE)) / 2;

/** What one day has: the stretches nobody has taken, and the ones already kept for oneself. */
function read(day: AgendaDay, now: number) {
  const kept = day.events.filter(({ kind, end }) => kind === "focusTime" && end > now);
  const meetings = day.events.filter(({ kind, allDay }) => kind !== "focusTime" && !allDay);
  const whole = gaps({ ...day, events: meetings }, now);
  return { kept, whole, open: gaps(day, now), total: whole.reduce((sum, gap) => sum + length(gap), 0) };
}

/** How much of the day is still in one piece, and one press to keep it so. */
export default function FocusWidget({ size, compact, preview }: WidgetProps) {
  const t = useT();
  const locale = useLocale();
  const zone = displayTimeZone();
  const now = useMinute();
  const { today } = calendarDays(zone, now);
  const agenda = useAgenda(today, addDays(today, DAYS), useSampleAgenda(preview, today));
  const { data, failed, retry } = agenda;
  const { busy, add, release } = useAgendaActions(agenda);
  if (!data) return <Widget compact={compact}><WidgetWaiting failed={failed} retry={retry}/></Widget>;
  const days = agendaDays(data, zone, now, DAYS);
  const day = days[0];
  const { kept, whole, open, total } = read(day, now);
  const best = longest(open);
  // A day that has no room left offers the next one that has.
  const ahead = days.filter(({ date }) => date !== today && weekDayOf(date) < 6);
  const other = best ? undefined : ahead.map(day => ({ day, best: longest(read(day, now).open) })).find(({ best }) => best);
  const range = (gap: Gap) => t("calendar.desk.range", { from: clock(gap.start, locale), to: clock(gap.end, locale) });
  const piece = (gap: Gap) => range({ start: gap.start, end: Math.min(gap.end, gap.start + KEEP) });
  const weekday = (day: AgendaDay) => displayDate(day.start, locale, { weekday: "long" });
  const keep = (gap: Gap) => void add(t("calendar.eventKind.focusTime"), gap.start, Math.min(gap.end, gap.start + KEEP), { eventKind: "focusTime", busy: true });
  const under = kept.find(({ start }) => start <= now);
  const next = under ?? kept[0];
  const from = day.start + WORKDAY.from * HOUR, to = day.start + WORKDAY.to * HOUR;
  const width = to - from;
  /** The working hours of a day as one line: what is free, what is kept, and on today the time it is. */
  const line = (start: number, free: readonly Gap[], own: readonly Gap[] = []) => {
    const at = (time: number) => Math.max(0, Math.min(1, (time - start - WORKDAY.from * HOUR) / width)) * 100;
    const part = (gap: Gap) => ({ insetInlineStart: at(gap.start) + "%", width: at(gap.end) - at(gap.start) + "%" });
    return <span className="fo-bar" aria-hidden>
      {free.map(gap => <i key={gap.start} style={part(gap)}/>)}
      {own.map(gap => <i key={gap.start} data-kept style={part(gap)}/>)}
      {start === day.start && now > from && now < to && <b style={{ insetInlineStart: at(now) + "%" }}/>}
    </span>;
  };

  const narrow = compact && size === "small";
  const hero = <>
    <div className="fo-now">
      {next ? <div>
          <p className="wk-note">{under ? t("calendar.focusDesk.under") : t("calendar.focusDesk.kept")}</p>
          <a className="wk-title" data-lines={1} href={next.href}>{under ? t("calendar.focusDesk.until", { time: clock(under.end, locale) }) : range(next)}</a>
          {!compact && <p className="wk-text">{t("calendar.focusDesk.declines")}</p>}
        </div>
      : !total ? <div>
          <p className="wk-title" data-lines={2}>{t("calendar.focusDesk.none")}</p>
          {other?.best && !compact && <p className="wk-text">{t("calendar.focusDesk.instead", { day: weekday(other.day), hours: hoursOf(read(other.day, now).total) })}</p>}
        </div>
      : <><Figure>{displayNumber(hoursOf(total))}</Figure><div>
          <p className={narrow ? "wk-text" : "wk-head"}>{t("calendar.focusDesk.hours", { hours: hoursOf(total) })}</p>
          {!narrow && best && <p className="wk-note">{t("calendar.focusDesk.longest", { range: range(best) })}</p>}
        </div></>}
    </div>
    {!narrow && line(day.start, whole, kept)}
    <div className="wk-do">
      {next ? <Button variant="tonal" size="sm" disabled={!!busy} onClick={() => void release(next)}>{t("calendar.focusDesk.release")}</Button>
        : best && <Button variant="tonal" size="sm" disabled={!!busy} onClick={() => keep(best)}>{compact ? t("calendar.focusDesk.keep") : t("calendar.focusDesk.keepRange", { range: piece(best) })}</Button>}
      {!next && other?.best && <Button size="sm" variant="tonal" disabled={!!busy} onClick={() => keep(other.best!)}>{compact ? t("calendar.focusDesk.keepShort", { day: displayDate(other.day.start, locale, { weekday: "short" }) }) : t("calendar.focusDesk.keepDay", { day: weekday(other.day), range: piece(other.best) })}</Button>}
    </div>
  </>;
  if (size === "small" || compact) return <Widget compact={compact} surface={under ? "solid" : "plain"} className={narrow ? "fo fo-narrow" : "fo"}>{hero}</Widget>;
  return <Widget className="fo-wide">
    <div className="fo-left">{hero}</div>
    <ol>{ahead.map(day => {
      const { kept, whole, open, total } = read(day, now);
      const best = longest(open);
      const name = displayDate(day.start, locale, { weekday: "long", month: "long", day: "numeric" });
      return <li key={day.date}><button type="button" className="fo-day" data-kept={kept.length > 0 || undefined} disabled={!!busy || !best && !kept.length}
        title={kept[0] ? t("calendar.focusDesk.releaseOn", { day: name, range: range(kept[0]) }) : best ? t("calendar.focusDesk.keepOn", { day: name, range: piece(best) }) : undefined}
        onClick={() => kept[0] ? void release(kept[0]) : best && keep(best)}>
        <span>{displayDate(day.start, locale, { weekday: "short" })}</span>
        {line(day.start, whole, kept)}
        <small>{kept.length ? range(kept[0]) : t("calendar.focusDesk.short", { hours: hoursOf(total) })}</small>
      </button></li>;
    })}</ol>
  </Widget>;
}
