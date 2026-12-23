import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { callCapability } from "@open-workspace/client-core/capabilities";
import { useLocale, useT } from "@open-workspace/client-core/i18n";
import { displayFormats, displayNumber, displayTimeZone } from "@open-workspace/client-core/localization";
import { usePendingAction } from "@open-workspace/client-core/ui/usePendingAction";
import { formatWhen } from "@open-workspace/client-core/model";
import { UserText } from "@open-workspace/client-core/text";
import { ChevronDown, Clock3, ExternalLink, Info, Play, Plus, StopCircle, Trash2 } from "@open-workspace/client-core/ui/icons";
import { Button } from "@open-workspace/client-core/ui/Button";
import { Checkbox } from "@open-workspace/client-core/ui/Checkbox";
import { LoadingBar } from "@open-workspace/client-core/ui/LoadingBar";
import { Select } from "@open-workspace/client-core/ui/Select";
import { TextArea } from "@open-workspace/client-core/ui/TextArea";
import { TextField } from "@open-workspace/client-core/ui/TextField";
import type { ScheduledActionList, ScheduledActionView } from "@open-workspace/copilot-contracts";
import { taskStates } from "@open-workspace/core/task";
import type { DstPolicy } from "@open-workspace/core/localization";
import { cronFor, type Preset } from "./schedule-time";

const RUN_STATES = new Set<string>([...taskStates, "suppressed"]);
const PRESETS: Preset[] = ["daily", "weekdays", "weekly", "monthly", "custom"];
const WEEKDAYS = ["1", "2", "3", "4", "5", "6", "0"] as const;
const MONTH_DAYS = Array.from({ length: 28 }, (_, index) => String(index + 1));

const WORKSPACE_TOOLS = [
  { id: ["drive", "file", "list"].join("."), key: "drive" },
  { id: ["chat", "message", "list"].join("."), key: "chat" },
  { id: ["calendar", "event", "list"].join("."), key: "calendar" },
  { id: ["todos", "item", "list"].join("."), key: "todos" },
] as const;

function fallbackZones(): string[] {
  try {
    const supported = (Intl as unknown as { supportedValuesOf?: (key: string) => string[] }).supportedValuesOf?.("timeZone");
    if (supported?.length) return supported;
  } catch { /* fall through */ }
  return ["UTC", "America/New_York", "America/Los_Angeles", "Europe/London", "Asia/Tokyo", "Asia/Shanghai"];
}
interface PreviewResponse {
  timeZone: string;
  occurrences: { occurrence: string; at?: string; applied: string; shownAs?: string }[];
}

export function ScheduledActions() {
  const t = useT();
  const locale = useLocale();
  const createButton = useRef<HTMLButtonElement>(null);
  const [data, setData] = useState<ScheduledActionList>();
  const [zonesList, setZonesList] = useState<string[]>();
  const [creating, setCreating] = useState(false);
  const actions = usePendingAction();
  const [problem, setProblem] = useState("");

  const [name, setName] = useState("");
  const [prompt, setPrompt] = useState("");
  const [preset, setPreset] = useState<Preset>("weekdays");
  const [time, setTime] = useState("09:00");
  const [weekday, setWeekday] = useState("1");
  const [monthDay, setMonthDay] = useState("1");
  const [cron, setCron] = useState("0 9 * * 1-5");
  const [timeZone, setTimeZone] = useState(displayTimeZone);
  const [dstSkipped, setDstSkipped] = useState<DstPolicy["skipped"]>("skip");
  const [dstRepeated, setDstRepeated] = useState<DstPolicy["repeated"]>("earlier");
  const [expired, setExpired] = useState<"cancel" | "keep">("cancel");
  const [tools, setTools] = useState<string[]>([]);
  const [preview, setPreview] = useState<PreviewResponse>();
  const [previewError, setPreviewError] = useState("");

  const load = useCallback(async () => {
    try {
      setData(await callCapability<ScheduledActionList>("copilot.schedule.list"));
    } catch (error) {
      setProblem(error instanceof Error ? error.message : String(error));
    }
  }, []);

  useEffect(() => {
    void load();
    void callCapability<{ zones: string[] }>("calendar.timezone.list")
      .then((result) => setZonesList(result.zones), () => undefined);
  }, [load, locale]);

  const zones = useMemo(() => {
    const set = new Set<string>([displayTimeZone(), ...(zonesList?.length ? zonesList : fallbackZones())]);
    if (timeZone) set.add(timeZone);
    return [...set].sort();
  }, [zonesList, timeZone]);

  useEffect(() => {
    setPreview(undefined);
    setPreviewError("");
    if (!creating || !cron.trim()) return;
    let active = true;
    void callCapability<PreviewResponse>("automation.schedule.preview", {
      cron: cron.trim(),
      timeZone,
      dst: { skipped: dstSkipped, repeated: dstRepeated },
      count: 3,
    }).then((result) => {
      if (active) setPreview(result);
    }, (error: unknown) => {
      if (active) { setPreview(undefined); setPreviewError(error instanceof Error ? error.message : String(error)); }
    });
    return () => { active = false; };
  }, [creating, cron, timeZone, dstSkipped, dstRepeated]);

  const upcoming = (local: string) => displayFormats()?.localDateTime(local, {
    month: "short", day: "numeric", weekday: "short", hour: "numeric", minute: "2-digit",
  }) ?? local;
  const ready = data?.availability.state === "ready";
  const atLimit = Boolean(data && data.activeCount >= data.limit);

  const changePreset = (next: Preset) => {
    setPreset(next);
    if (next !== "custom") setCron(cronFor(next, time, weekday, monthDay));
  };
  const changeTime = (next: string) => {
    setTime(next);
    if (preset !== "custom" && next) setCron(cronFor(preset, next, weekday, monthDay));
  };
  const changeWeekday = (next: string) => {
    setWeekday(next);
    if (preset === "weekly") setCron(cronFor("weekly", time, next, monthDay));
  };
  const changeMonthDay = (next: string) => {
    setMonthDay(next);
    if (preset === "monthly") setCron(cronFor("monthly", time, weekday, next));
  };
  const toggleTool = (toolId: string) => {
    setTools((current) => current.includes(toolId) ? current.filter((item) => item !== toolId) : [...current, toolId]);
  };

  const submit = () => actions.run("create", async () => {
    if (!name.trim() || !prompt.trim() || !cron.trim()) return;
    setProblem("");
    try {
      await callCapability<ScheduledActionView>("copilot.schedule.create", {
        name: name.trim(),
        prompt: prompt.trim(),
        cron: cron.trim(),
        timeZone,
        dst: { skipped: dstSkipped, repeated: dstRepeated },
        expired,
        tools,
        enabled: true,
      });
      setName("");
      setPrompt("");
      setTools([]);
      setCreating(false);
      await load();
    } catch (error) {
      setProblem(error instanceof Error ? error.message : String(error));
    }
  });

  const toggle = (action: ScheduledActionView) => actions.run("toggle:" + action.id, async () => {
    setProblem("");
    try {
      if (action.enabled) await callCapability("automation.flow.turnoff", { id: action.id });
      else await callCapability("automation.flow.turnon", { id: action.id, revision: action.activeRevision ?? action.draftRevision });
      await load();
    } catch (error) {
      setProblem(error instanceof Error ? error.message : String(error));
    }
  });

  const remove = (action: ScheduledActionView) => actions.run("remove:" + action.id, async () => {
    setProblem("");
    try {
      await callCapability("automation.flow.delete", { id: action.id });
      await load();
    } catch (error) {
      setProblem(error instanceof Error ? error.message : String(error));
    }
  });

  return <section className="ag-section ag-scheduled" aria-labelledby="ag-scheduled-heading">
    <div className="ag-scheduled-head">
      <div>
        <h2 id="ag-scheduled-heading"><Clock3 size={20} aria-hidden/>{t("copilot.scheduled.title")}
          {data && <span className="ag-chip" role="status">{t("copilot.scheduled.quota", { active: data.activeCount, limit: data.limit })}</span>}
        </h2>
        <p className="ag-detail">{t("copilot.scheduled.lead")}</p>
      </div>
      {!creating && <Button ref={createButton} icon={Plus} variant="filled" disabled={!ready || atLimit || !!actions.pending}
        onClick={() => { setCreating(true); setProblem(""); }}>{t("copilot.scheduled.new")}</Button>}
    </div>

    {!data && !problem && <LoadingBar label={t("copilot.scheduled.title")}/>}
    {data && !ready && <p className="ag-scheduled-disabled" role="status">
      <Info size={18} aria-hidden/>{data.availability.reason ?? t("copilot.scheduled.unavailable")}
    </p>}
    {atLimit && ready && <p className="ag-detail" role="note">{t("copilot.scheduled.limitReached", { limit: data!.limit })}</p>}
    {problem && <p className="cp-error" role="alert">{problem}
      {!data && <Button onClick={() => { setProblem(""); void load(); }}>{t("workspace.tryAgain")}</Button>}
    </p>}

    {creating && ready && <form className="ag-scheduled-form" aria-label={t("copilot.scheduled.formTitle")} onSubmit={event => { event.preventDefault(); void submit(); }}>
      <TextField label={t("copilot.scheduled.name")} value={name} maxLength={120} required autoFocus
        placeholder={t("copilot.scheduled.namePlaceholder")} onChange={event => setName(event.target.value)}/>
      <TextArea label={t("copilot.scheduled.prompt")} rows={3} value={prompt} maxLength={4000} required
        placeholder={t("copilot.scheduled.promptPlaceholder")} onChange={event => setPrompt(event.target.value)}/>
      <div className="ag-field-grid">
        <Select label={t("copilot.scheduled.recurrence")} value={preset} onChange={event => changePreset(event.target.value as Preset)}>
          {PRESETS.map(entry => <option key={entry} value={entry}>{t(`copilot.scheduled.preset.${entry}`)}</option>)}
        </Select>
        {preset === "weekly" && <Select label={t("copilot.scheduled.weekday")} value={weekday} onChange={event => changeWeekday(event.target.value)}>
          {WEEKDAYS.map(day => <option key={day} value={day}>{t(`copilot.scheduled.day.${day}`)}</option>)}
        </Select>}
        {preset === "monthly" && <Select label={t("copilot.scheduled.dayOfMonth")} value={monthDay} onChange={event => changeMonthDay(event.target.value)}>
          {MONTH_DAYS.map(day => <option key={day} value={day}>{displayNumber(Number(day))}</option>)}
        </Select>}
        {preset === "custom"
          ? <TextField label={t("copilot.scheduled.cron")} value={cron} required onChange={event => setCron(event.target.value)}/>
          : <TextField label={t("copilot.scheduled.time")} type="time" value={time} required onChange={event => changeTime(event.target.value)}/>}
        <Select label={t("copilot.scheduled.timeZone")} value={timeZone} onChange={event => setTimeZone(event.target.value)}>
          {zones.map(zone => <option key={zone} value={zone}>{zone}</option>)}
        </Select>
      </div>
      <details className="ag-advanced">
        <summary>{t("copilot.scheduled.advanced")}<ChevronDown size={18} aria-hidden/></summary>
        <div className="ag-field-grid">
          <Select label={t("copilot.scheduled.dstSkipped")} value={dstSkipped} onChange={event => setDstSkipped(event.target.value as DstPolicy["skipped"])}>
            <option value="skip">{t("copilot.scheduled.dstSkipped.skip")}</option>
            <option value="shiftForward">{t("copilot.scheduled.dstSkipped.shiftForward")}</option>
          </Select>
          <Select label={t("copilot.scheduled.dstRepeated")} value={dstRepeated} onChange={event => setDstRepeated(event.target.value as DstPolicy["repeated"])}>
            <option value="earlier">{t("copilot.scheduled.dstRepeated.earlier")}</option>
            <option value="later">{t("copilot.scheduled.dstRepeated.later")}</option>
          </Select>
          <Select label={t("copilot.scheduled.expired")} value={expired} onChange={event => setExpired(event.target.value as "cancel" | "keep")}>
            <option value="cancel">{t("copilot.scheduled.expired.cancel")}</option>
            <option value="keep">{t("copilot.scheduled.expired.keep")}</option>
          </Select>
        </div>
      </details>
      <fieldset className="ag-scheduled-tools">
        <legend className="ow-ui-field-label">{t("copilot.scheduled.tools")}</legend>
        <div className="ag-scheduled-tool-list">
          {WORKSPACE_TOOLS.map(entry => <label key={entry.id} className="ag-check">
            <Checkbox checked={tools.includes(entry.id)} onChange={() => toggleTool(entry.id)}/>
            {t(`copilot.scheduled.tool.${entry.key}`)}
          </label>)}
        </div>
      </fieldset>
      {preview && preview.occurrences.length > 0 && <div className="ag-scheduled-preview">
        <strong>{t("copilot.scheduled.preview")}</strong> ({preview.timeZone})
        <ul>{preview.occurrences.slice(0, 3).map(item => <li key={item.occurrence}>
          {item.at ? upcoming(item.shownAs ?? item.occurrence) : t("copilot.scheduled.skipped", { time: upcoming(item.occurrence) })}
        </li>)}</ul>
      </div>}
      {previewError && <p className="cp-error" role="alert">{previewError}</p>}
      <div className="ag-buttons">
        <Button disabled={!!actions.pending} onClick={() => {
          setCreating(false);
          requestAnimationFrame(() => createButton.current?.focus());
        }}>{t("copilot.scheduled.cancel")}</Button>
        <Button type="submit" variant="filled" {...actions.button("create", !name.trim() || !prompt.trim() || !cron.trim() || atLimit, t("copilot.scheduled.saving"))}>
          {t("copilot.scheduled.create")}
        </Button>
      </div>
    </form>}

    {ready && !data.actions.length && !creating && <p className="ag-empty">{t("copilot.scheduled.empty")}</p>}
    {data && data.actions.length > 0 && <ul className="ag-list">
      {data.actions.map((action) => <li key={action.id} className="ag-row ag-scheduled-row">
        <div className="ag-text">
          <div className="ag-scheduled-title">
            <strong><UserText>{action.name}</UserText></strong>
            <span className="ag-chip" data-state={action.enabled ? "on" : "off"}>{t(action.enabled ? "copilot.scheduled.on" : "copilot.scheduled.off")}</span>
          </div>
          <span className="ag-detail"><UserText>{action.prompt}</UserText></span>
          <span className="ag-detail">
            {t("copilot.scheduled.rule", { rule: action.cron ?? action.every ?? action.after ?? "", zone: action.timeZone ?? "UTC" })}
            {action.enabled && action.next && ` · ${t("copilot.scheduled.nextRun", { local: upcoming(action.next.occurrence) })}`}
          </span>
          {action.paused && <span className="ag-detail">{t("copilot.scheduled.paused", { reason: action.paused.reason })}</span>}
          <div className="ag-scheduled-links">
            <a className="ag-link" href={`#/flows/f/${encodeURIComponent(action.id)}`}><ExternalLink size={16}/>{t("copilot.scheduled.openFlow")}</a>
            {action.lastRun && <a className="ag-link" href={`#/flows/r/${encodeURIComponent(action.lastRun.id)}`}><ExternalLink size={16}/>{t("copilot.scheduled.lastRun", {
              state: RUN_STATES.has(action.lastRun.state) ? t(`copilot.scheduled.state.${action.lastRun.state}`) : action.lastRun.state,
              when: formatWhen(action.lastRun.at, locale),
            })}</a>}
          </div>
        </div>
        <div className="ag-buttons">
          <Button variant="outlined" icon={action.enabled ? StopCircle : Play} {...actions.button("toggle:" + action.id, !action.enabled && (!ready || atLimit))} onClick={() => void toggle(action)}>
            {t(action.enabled ? "copilot.scheduled.pause" : "copilot.scheduled.resume")}
          </Button>
          <Button icon={Trash2} aria-label={t("copilot.scheduled.deleteNamed", { name: action.name })} {...actions.button("remove:" + action.id)} onClick={() => void remove(action)}>
            {t("copilot.scheduled.delete")}
          </Button>
        </div>
      </li>)}
    </ul>}
  </section>;
}
