import { useSession } from "@open-workspace/client-core/account";
import type { WidgetProps } from "@open-workspace/client-core/apps";
import { callCapability } from "@open-workspace/client-core/capabilities";
import { useMinute, useWidgetData, WidgetWaiting } from "@open-workspace/client-core/desk";
import { useLocale, useT } from "@open-workspace/client-core/i18n";
import { displayNumber, displayTimeZone, useLocalizationPreferences } from "@open-workspace/client-core/localization";
import { displayDate } from "@open-workspace/client-core/model";
import { useAssistantAvailable } from "@open-workspace/client-core/panels";
import { focusSecretaryComposer } from "@open-workspace/client-core/surface";
import type { EventStorageDays } from "@open-workspace/core/event";
import { calendarDays } from "@open-workspace/intl/time";
import { useCallback, useMemo, type ReactNode } from "react";
import type { Fact, Recorded } from "../activity";
import { areaOffered } from "../offered";
import { depth, firstShown, rhythm, WEEKS, type Rhythm } from "./rhythm";
import "./rhythm.css";

const recorded: readonly Recorded[] = ["tasks", "drive", "approvals", "chat"];

/** An unremarkable twelve weeks, for the dialog: quiet weekends, one slow week, a busy end. */
function sample(days: Rhythm["days"], weeks: number): Rhythm {
  const counted = days.map(({ date }, index) => ({
    date, count: index % 7 > 4 ? 0 : Math.max(0, Math.round(4 + 3.5 * Math.sin(Math.floor(index / 7) * 1.7 + index % 7 * 2.3) + index / 40)),
  }));
  return { days: counted, weeks, total: counted.reduce((sum, { count }) => sum + count, 0), week: { tasks: 9, files: 14, decisions: 5 } };
}

/** Asks the secretary what the week held. The question waits in the composer for the person to send it. */
function Ask({ children }: { children: ReactNode }) {
  const t = useT();
  if (!useAssistantAvailable()) return <span className="wr-total">{children}</span>;
  return <button type="button" className="wr-total" title={t("workbench.rhythm.ask")}
    onClick={() => focusSecretaryComposer({ starter: t("workbench.rhythm.ask") })}>{children}</button>;
}

/** Workbench's own widget: twelve weeks of the person's recorded work, a square a day. */
export default function RhythmWidget({ size, compact, preview }: WidgetProps) {
  const t = useT();
  const locale = useLocale();
  const session = useSession();
  const zone = displayTimeZone();
  const firstDay = useLocalizationPreferences()?.context.firstDayOfWeek ?? 7;
  const now = useMinute();
  const { today } = calendarDays(zone, now);
  const sources = recorded.filter(id => areaOffered(session, id)).join();
  const load = useCallback(async (signal: AbortSignal) => {
    const to = Date.now();
    const from = calendarDays(zone, to).start(firstShown(zone, to, firstDay, WEEKS * 7).from);
    const { facts, retentionDays } = await callCapability<{ facts: Fact[]; retentionDays: EventStorageDays }>("workbench.activity.list",
      { from, to: to + 1, sources: sources ? sources.split(",") : [] }, { signal });
    return rhythm(facts, zone, to, firstDay, retentionDays);
    // `today` starts a new square at midnight.
  }, [zone, firstDay, sources, today]);
  const example = useMemo(() => {
    if (!preview) return undefined;
    const { days, weeks } = rhythm([], zone, Date.now(), firstDay, 90);
    return sample(days, weeks);
  }, [preview, zone, firstDay]);
  const { data, failed, retry } = useWidgetData(load, { sample: example });
  if (!data) return <WidgetWaiting failed={failed} retry={retry}/>;
  const most = Math.max(...data.days.map(({ count }) => count));
  const total = t("workbench.rhythm.total", { count: data.total, weeks: data.weeks });
  const map = <div className="wr-map" role="img" aria-label={total} style={{ aspectRatio: size === "medium" || compact ? `${data.weeks} / 7` : undefined }}>
    {data.days.map(({ date, count }) => <i key={date} data-depth={depth(count, most)}
      title={t("workbench.rhythm.day", { date: displayDate(calendarDays(zone, now).start(date), locale, { month: "short", day: "numeric", weekday: "short" }), count })}/>)}
  </div>;
  if (size === "small") return <div className="wr" data-compact={compact || undefined}>
    {map}
    {data.total ? <Ask>{total}</Ask> : <span className="wr-total">{t("workbench.rhythm.none")}</span>}
  </div>;
  return <div className="wr wr-wide" data-compact={compact || undefined}>
    {map}
    {/* Three zeros say nothing: until something was recorded, the sentence stands in their place. */}
    {data.total === 0 ? <span className="wr-total wr-none">{t("workbench.rhythm.none")}</span> : <div className="wr-week">
      <Ask>{t("workbench.rhythm.week")}</Ask>
      <dl>{(["tasks", "files", "decisions"] as const).map(id => <div key={id}>
        <dt>{t(`workbench.rhythm.${id}`)}</dt><dd>{displayNumber(data.week[id])}</dd>
      </div>)}</dl>
    </div>}
  </div>;
}
