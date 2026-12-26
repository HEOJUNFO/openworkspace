import { attentionKindName } from "@open-workspace/client-core/attention";
import { appFor, type WidgetProps } from "@open-workspace/client-core/apps";
import { useMinute, useWidgetAction, useWidgetData, useWidgetReport, WidgetWaiting } from "@open-workspace/client-core/desk";
import { useLocale, useT } from "@open-workspace/client-core/i18n";
import { displayNumber } from "@open-workspace/client-core/localization";
import { ProductIcon } from "@open-workspace/client-core/shell";
import { Button } from "@open-workspace/client-core/ui/Button";
import { Bell, BellOff, CircleCheck, MessageSquareText } from "@open-workspace/client-core/ui/icons";
import { Figure, Widget } from "@open-workspace/client-core/widget-kit";
import { ATTENTION_LIVE_EVENTS, type AttentionAppCount, type AttentionDaySummary, type AttentionHourCount } from "@open-workspace/core/attention";
import { useCallback, useMemo, type CSSProperties } from "react";
import { muteAttentionKind, notificationRoute, readAttentionSummary, sourceName, updateAttentionPreferences } from "./data";
import "./statistics-widget.css";

const LIST = notificationRoute("all", "");
/** Sources that have no app of their own to take a mark from. */
const MARKS = { todos: CircleCheck, office: MessageSquareText } as Record<string, typeof Bell | undefined>;

/** A day as it often is: quiet at night, busy around ten and three. */
const SAMPLE: AttentionDaySummary = {
  date: "", timeZone: "", total: 47, interrupted: 6, quiet: 41,
  hours: [0, 0, 0, 0, 0, 0, 0, 1, 3, 6, 7, 4, 2, 3, 6, 7, 5, 3, 0, 0, 0, 0, 0, 0].map((all, hour) => {
    const interrupted = [9, 10, 11, 14, 15].includes(hour) ? hour === 10 ? 2 : 1 : 0;
    return { hour, interrupted, quiet: all - interrupted };
  }),
  apps: [["calendar", 3, 5], ["chat", 3, 14], ["drive", 0, 11], ["mail", 0, 8], ["todos", 0, 3]].map(([app, interrupted, quiet]) => ({ app, interrupted, quiet }) as AttentionAppCount),
  // In two parts, since the check of texts would take a kind of notification for the id of a message.
  suggestion: { kind: "chat" + ".direct", app: "chat", interrupted: 3, ignored: 3 },
};

const countOf = ({ interrupted, quiet }: { interrupted: number; quiet: number }) => interrupted + quiet;

function useHourText() {
  const t = useT();
  const locale = useLocale();
  return useMemo(() => {
    const clock = new Intl.DateTimeFormat(locale, { hour: "numeric", timeZone: "UTC" });
    return ({ hour, interrupted, quiet }: AttentionHourCount) => t("notifications.desk.day.hour", { hour: clock.format(hour * 3600000), count: interrupted, quiet });
  }, [locale, t]);
}

function Apps({ day, most, chips }: { day: AttentionDaySummary; most: number; chips?: boolean }) {
  const t = useT();
  const locale = useLocale();
  const shown = day.apps.slice(0, most);
  const scale = Math.max(...shown.map(countOf));
  return <ul className="ns-apps" data-chips={chips || undefined}>{shown.map(entry => {
    const name = entry.app === "requests" ? t("notifications.desk.day.requests") : sourceName(entry.app, locale);
    const label = t("notifications.desk.day.app", { app: name, count: entry.interrupted, quiet: entry.quiet });
    const Mark = MARKS[entry.app] ?? Bell;
    return <li key={entry.app}><a className="wk-row" href={notificationRoute("all", "", entry.app)} aria-label={label} title={label}>
      {appFor(entry.app) ? <ProductIcon kind={entry.app} size={20}/> : <Mark size={20} aria-hidden/>}
      {!chips && <span className="ns-name">{name}</span>}
      <b>{displayNumber(countOf(entry))}</b>
      {!chips && <span className="ns-share" style={{ "--all": countOf(entry) / scale, "--loud": entry.interrupted / countOf(entry) } as CSSProperties}><i/></span>}
    </a></li>;
  })}</ul>;
}

function Hours({ day, now }: { day: AttentionDaySummary; now: number }) {
  const t = useT();
  const hourText = useHourText();
  const most = Math.max(4, ...day.hours.map(countOf));
  return <div className="ns-hours" role="img" aria-label={t("notifications.desk.day.chart", { total: day.total, count: day.interrupted })}>
    <div>{day.hours.map(entry => <span key={entry.hour} title={hourText(entry)} data-ahead={entry.hour > now || undefined} data-now={entry.hour === now || undefined}>
      <i style={{ "--all": countOf(entry) / most, "--loud": countOf(entry) ? entry.interrupted / countOf(entry) : 0 } as CSSProperties}/>
    </span>)}</div>
    <p className="wk-note" aria-hidden>{[0, 6, 12, 18].map(hour => <span key={hour}>{displayNumber(hour)}</span>)}</p>
  </div>;
}

/** The person's own day of notifications: what interrupted them, what waited in the list, and how to make it quieter. */
export default function StatisticsWidget({ size, compact, preview }: WidgetProps) {
  const t = useT();
  const minute = useMinute();
  // The server counts by the hour in the person's zone, so what was read an hour ago is another day's or misses this hour.
  const turn = Math.floor(minute / 3600000);
  const load = useCallback(() => readAttentionSummary(), [turn]);
  const { data: day, failed, retry, change, again } = useWidgetData(load, { events: ATTENTION_LIVE_EVENTS, sample: preview && SAMPLE });
  const { busy, run } = useWidgetAction();
  useWidgetReport({ empty: day?.total === 0 });
  if (!day) return <Widget compact={compact}><WidgetWaiting failed={failed} retry={retry}/></Widget>;
  const now = preview ? 17 : Number(new Intl.DateTimeFormat("en", { hour: "2-digit", hourCycle: "h23", timeZone: day.timeZone }).format(minute));

  const interrupted = t("notifications.desk.day.interrupted", { count: day.interrupted });
  const quiet = !day.interrupted ? t("notifications.desk.day.allQuiet", { count: day.quiet })
    : day.quiet ? t("notifications.desk.day.quiet", { count: day.quiet }) : t("notifications.desk.day.noneQuiet");
  const said = <div className="ns-said">
    <a className="wk-title" data-lines="2" href={LIST} title={t("notifications.desk.day.means")}>{interrupted}</a>
    <p className="wk-text" data-lines="2">{quiet}</p>
  </div>;

  if (size === "icon") return <Widget compact={compact}>
    <a className="ns-icon" href={LIST} aria-label={`${interrupted}. ${quiet}`}>
      <Figure>{displayNumber(day.interrupted)}</Figure>
      <span aria-hidden><b className="wk-head">{t("notifications.desk.day.times", { count: day.interrupted })}</b>{!compact && <small className="wk-note">{t("notifications.desk.day.total", { count: day.total })}</small>}</span>
    </a>
  </Widget>;
  if (size === "small") return <Widget compact={compact} className="ns-small">{said}<Hours day={day} now={now}/></Widget>;
  if (size === "medium") return <Widget compact={compact} className="ns-medium">
    <div className="ns-side">{said}<Hours day={day} now={now}/></div>
    <Apps day={day} most={compact ? 5 : 4} chips={compact}/>
  </Widget>;

  const { suggestion } = day;
  const kind = suggestion && attentionKindName(t, suggestion.kind);
  function silence(id: string, name: string) {
    let before: string[] = [];
    void run("silence", async () => {
      before = (await muteAttentionKind(id)).mutedKinds.filter(muted => muted !== id);
      change(({ suggestion: _taken, ...rest }) => rest);
    }, () => ({ text: t("notifications.desk.day.silenced", { kind: name }), undo: async () => { await updateAttentionPreferences({ mutedKinds: before }); again(); } }));
  }
  return <Widget compact={compact} className="ns-large">
    <div className="ns-side">
      {said}
      <Hours day={day} now={now}/>
      {!compact && <p className="ns-key wk-note"><span title={t("notifications.desk.day.means")}>{t("notifications.desk.day.loud")}</span><span>{t("notifications.desk.day.listOnly")}</span></p>}
    </div>
    <Apps day={day} most={compact ? suggestion ? 3 : 4 : suggestion ? 5 : 6}/>
    {suggestion && kind && <div className="ns-tip">
      <p className="wk-text" data-lines={compact ? 2 : 3}>{suggestion.ignored === suggestion.interrupted
        ? t("notifications.desk.day.suggestAll", { kind, count: suggestion.interrupted })
        : t("notifications.desk.day.suggest", { kind, count: suggestion.interrupted, ignored: suggestion.ignored })}</p>
      <Button variant="filled" size="sm" disabled={!!busy} aria-busy={busy === "silence"} onClick={() => silence(suggestion.kind, kind)}><BellOff size={18} aria-hidden/>{t("notifications.desk.day.silence")}</Button>
    </div>}
  </Widget>;
}
