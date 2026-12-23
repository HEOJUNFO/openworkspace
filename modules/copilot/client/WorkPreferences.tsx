import { useCallback, useEffect, useState } from "react";
import { callCapability } from "@open-workspace/client-core/capabilities";
import { useLocale, useT } from "@open-workspace/client-core/i18n";
import { displayMoney } from "@open-workspace/client-core/localization";
import { Button } from "@open-workspace/client-core/ui/Button";
import { Card } from "@open-workspace/client-core/ui/Card";
import { Checkbox } from "@open-workspace/client-core/ui/Checkbox";
import { TextField } from "@open-workspace/client-core/ui/TextField";
import { ChartColumn, Clock3, FactCheck, SlidersHorizontal, Video } from "@open-workspace/client-core/ui/icons";
import { usePendingAction } from "@open-workspace/client-core/ui/usePendingAction";
import type { ConfigLayer } from "@open-workspace/core/configuration";
import { wakeIntervalMinutes, type WakePreview } from "@open-workspace/copilot-contracts";
import { repeatIntervalLabel } from "@open-workspace/intl/recurrence";
import { DailyReport } from "./DailyReport";
import { useWorkStatus } from "./work-store";

/** A flow's approval addressed to the person, as automation.decision.list answers it: enough to name the flow. */
interface Asked { flow: string; name?: string }

/**
 * The person's own rule of which flows' approvals their agent gives for them (WA4, WSA-029): the flows that asked
 * them, and every flow. The agent's answer says it was the agent's; the organization's rules still hold.
 */
export function ApprovalRule() {
  const t = useT();
  const [rule, setRule] = useState<{ flows: string[]; version: number }>();
  const [asked, setAsked] = useState<Asked[]>([]);
  const actions = usePendingAction();
  const [problem, setProblem] = useState("");
  const load = useCallback(async () => {
    setRule(await callCapability<{ flows: string[]; version: number }>("copilot.approvals.get").catch(() => undefined));
    const found = await Promise.all((["pending", "approved", "declined"] as const).map((state) => callCapability<Asked[]>("automation.decision.list", { state, limit: 50 }).catch(() => [] as Asked[])));
    const flows = new Map<string, Asked>();
    for (const entry of found.flat()) if (!flows.has(entry.flow)) flows.set(entry.flow, entry);
    setAsked([...flows.values()]);
  }, []);
  useEffect(() => { void load(); }, [load]);
  if (!rule) return null;
  const choose = (flows: string[]) => actions.run("choose", async () => {
    setProblem("");
    try { setRule(await callCapability<{ flows: string[]; version: number }>("copilot.approvals.set", { flows, expectedVersion: rule.version })); } catch (failure) {
      setProblem(failure instanceof Error ? failure.message : String(failure));
      await load();
    }
  });
  const every = rule.flows.includes("*");
  const named: Asked[] = [...asked, ...rule.flows.filter((flow) => flow !== "*" && !asked.some((entry) => entry.flow === flow)).map((flow) => ({ flow }))];
  return <section className="ag-setting" role="group" aria-labelledby="ag-approvals" aria-busy={!!actions.pending}>
    <div className="ag-setting-row">
      <div>
        <h3 id="ag-approvals"><FactCheck size={20} aria-hidden/>{t("copilot.work.approvals")}</h3>
        <p>{t("copilot.work.approvalsLead")}</p>
      </div>
      <label className="ag-check"><Checkbox checked={every} disabled={!!actions.pending} onChange={event => void choose(event.target.checked ? ["*"] : [])}/>{t("copilot.work.approvalsEvery")}</label>
    </div>
    {!every && named.map(entry => <label key={entry.flow} className="ag-check">
      <Checkbox checked={rule.flows.includes(entry.flow)} disabled={!!actions.pending}
        onChange={event => void choose(event.target.checked ? [...rule.flows, entry.flow] : rule.flows.filter(flow => flow !== entry.flow))}/>
      {entry.name ?? entry.flow}
    </label>)}
    {!every && !named.length && <p>{t("copilot.work.approvalsNone")}</p>}
    {problem && <p className="cp-error" role="alert">{problem}</p>}
  </section>;
}

const cadenceSource = {
  default: "copilot.profile.source.default", user: "copilot.profile.source.person", organization: "copilot.profile.source.organization",
  department: "copilot.adminControls.cadence.scopeDepartment", group: "copilot.adminControls.scope.group",
  installation: "copilot.profile.source.deployment", file: "copilot.profile.source.deployment", environment: "copilot.profile.source.deployment",
} as const satisfies Record<ConfigLayer, string>;

function PersonalWakeCadence({ onSaved }: { onSaved: () => void }) {
  const t = useT();
  type WakeState = {
    effectiveSchedule: string;
    effectiveMinutes: number;
    source: ConfigLayer;
    ownMinutes?: number;
    ownVersion: number;
    minMinutes: number;
    minSource: string;
    locked?: { by: string; reason: string };
  };
  const [state, setState] = useState<WakeState>();
  const [minutes, setMinutes] = useState("");
  const [preview, setPreview] = useState<WakePreview>();
  const actions = usePendingAction();
  const [notice, setNotice] = useState("");
  const [problem, setProblem] = useState("");

  const load = useCallback(async () => {
    const res = await callCapability<WakeState>("copilot.wake.get").catch(() => undefined);
    if (res) {
      setState(res);
      setMinutes(String(res.ownMinutes ?? res.effectiveMinutes));
    }
  }, []);

  useEffect(() => { void load(); }, [load]);

  const parsed = Number(minutes);
  // Without an explicit minimum the inherited schedule sets the floor. A personal
  // override hides that schedule, so leave the parent check to the server then.
  const minimum = state?.minSource === "default"
    ? state.source === "user" ? undefined : state.effectiveMinutes
    : state?.minMinutes;
  const minMinutes = minimum ?? wakeIntervalMinutes.minimum;
  const valid = !!state && Number.isInteger(parsed) && parsed >= minMinutes && parsed <= wakeIntervalMinutes.maximum;
  useEffect(() => {
    if (!valid) { setPreview(undefined); return; }
    let cancelled = false;
    void callCapability<WakePreview>("copilot.wake.preview", { scope: "person", wakeMinutes: parsed })
      .then((res) => { if (!cancelled) setPreview(res); }, () => { if (!cancelled) setPreview(undefined); });
    return () => { cancelled = true; };
  }, [parsed, valid]);

  if (!state) return null;

  async function save(nextMinutes: number | null) {
    if (!state) return;
    setProblem("");
    setNotice("");
    try {
      const updated = await callCapability<WakeState>("copilot.wake.set", {
        wakeMinutes: nextMinutes,
        expectedVersion: state.ownVersion,
      });
      setState(updated);
      setMinutes(String(updated.ownMinutes ?? updated.effectiveMinutes));
      setNotice(t("copilot.work.cadenceSaved"));
      onSaved();
    } catch (failure) {
      setProblem(failure instanceof Error ? failure.message : String(failure));
    }
  }

  const changed = parsed !== (state.ownMinutes ?? state.effectiveMinutes);
  return <section className="ag-setting ag-cadence" data-testid="personal-wake-cadence">
    <div className="ag-setting-row">
      <div>
        <h3><Clock3 size={20} aria-hidden/>{t("copilot.work.cadenceTitle")}</h3>
        <p>{minimum === undefined ? t(cadenceSource[state.source])
          : t("copilot.work.cadenceFloor", { min: minimum, source: t(cadenceSource[state.source]) })}</p>
      </div>
      <form className="ag-buttons" onSubmit={event => {
        event.preventDefault();
        if (valid && changed && !state.locked) void actions.run("save", () => save(parsed));
      }}>
        <TextField label={t("copilot.work.cadenceInterval")} type="number" min={minMinutes} max={wakeIntervalMinutes.maximum} required value={minutes}
          disabled={!!actions.pending || Boolean(state.locked) || minMinutes > wakeIntervalMinutes.maximum}
          onChange={event => { setMinutes(event.target.value); setProblem(""); setNotice(""); }}/>
        {state.ownMinutes !== undefined && !state.locked &&
          <Button {...actions.click("reset", () => save(null))}>{t("copilot.work.cadenceReset")}</Button>}
        <Button type="submit" variant="outlined" {...actions.button("save", Boolean(state.locked) || !valid || !changed)}>
          {t("copilot.profile.save")}
        </Button>
      </form>
    </div>
    {state.locked && <p>{t("copilot.profile.locked", { reason: state.locked.reason })}</p>}
    {changed && !valid && <p className="cp-error" role="alert">{t("copilot.work.cadenceRange", { min: minMinutes, max: wakeIntervalMinutes.maximum })}</p>}
    {preview && <p className="ag-estimate" data-testid="personal-wake-preview">
      {t("copilot.work.cadencePreview", {
        wakes: preview.totalWakesPerMonth,
        spend: displayMoney(preview.estimatedMonthlySpendUsd, "USD"),
      })}
    </p>}
    {notice && <p className="cp-bp-ok" role="status">{notice}</p>}
    {problem && <p className="cp-error" role="alert">{problem}</p>}
  </section>;
}

function MeetingPreparation() {
  const t = useT();
  type Setting = { enabled: boolean; allowed: boolean; version: number; lightweight: boolean; formatVersion: number };
  const [setting, setSetting] = useState<Setting>();
  const [saving, setSaving] = useState(false);
  const [problem, setProblem] = useState("");
  useEffect(() => { void callCapability<Setting>("copilot.meetingprep.settings").then(setSetting, () => {}); }, []);
  if (!setting) return null;
  async function choose(enabled: boolean, format = false) {
    setSaving(true); setProblem("");
    try {
      setSetting(format ? await callCapability<Setting>("copilot.meetingprep.format", { lightweight: enabled, expectedVersion: setting!.formatVersion })
        : await callCapability<Setting>("copilot.meetingprep.configure", { enabled, expectedVersion: setting!.version }));
    }
    catch (error) { setProblem(error instanceof Error ? error.message : String(error)); }
    finally { setSaving(false); }
  }
  return <section className="ag-setting" aria-busy={saving}>
    <h3><Video size={20} aria-hidden/>{t("copilot.work.meetingTitle")}</h3>
    <label className="ag-check"><Checkbox checked={setting.enabled} disabled={saving || !setting.allowed && !setting.enabled}
      onChange={event => void choose(event.target.checked)}/>{t("copilot.work.prepareMeetings")}</label>
    {setting.enabled && <label className="ag-check"><Checkbox checked={setting.lightweight} disabled={saving || !setting.allowed}
      onChange={event => void choose(event.target.checked, true)}/>{t("copilot.work.lightPreparation")}</label>}
    {!setting.allowed && <p>{t("copilot.work.preparationDisabled")}</p>}
    {problem && <p className="cp-error" role="alert">{problem}</p>}
  </section>;
}

export default function WorkPreferences() {
  const t = useT();
  const locale = useLocale();
  const { status, error, load } = useWorkStatus({ ensureAgent: true });
  return <Card className="ag-options">
    {error && <p className="cp-error" role="alert">{error}</p>}
    {status && <section className="ag-setting" aria-labelledby="ag-settings">
      <h3 id="ag-settings"><SlidersHorizontal size={20} aria-hidden/>{t("copilot.work.settingsTitle")}</h3>
      <p>{t(status.hours.source === "calendar" ? "copilot.work.hoursCalendar" : "copilot.work.hoursDefault", {
        hours: status.hours.hours.map((segment) => `${segment.start}–${segment.end}`).join(", "), zone: status.hours.timeZone,
      })}</p>
      {status.wakeSchedule && <p>{t("copilot.work.checkInterval", { interval: repeatIntervalLabel(status.wakeSchedule, locale) })}</p>}
    </section>}
    <PersonalWakeCadence onSaved={() => { void load(); }}/>
    {status && (status.state !== "notConfigured" || status.budget.used > 0) &&
      <section className="ag-section ag-setting" aria-labelledby="ag-budget">
        <div className="ag-setting-row">
          <h2 id="ag-budget"><ChartColumn size={20} aria-hidden/>{t("copilot.work.budget")}</h2>
          <p>{t("copilot.work.budgetUsed", { used: status.budget.used, limit: status.budget.limit })}</p>
        </div>
        <div className="ag-meter" role="meter" aria-label={t("copilot.work.budget")} aria-valuemin={0} aria-valuemax={status.budget.limit} aria-valuenow={status.budget.used}>
          <span style={{ width: `${status.budget.limit ? Math.min(100, Math.round(status.budget.used / status.budget.limit * 100)) : 100}%` }}/>
        </div>
      </section>
    }
  </Card>;
}

export function ScheduledReports() {
  return <Card className="ag-options">
    <MeetingPreparation/>
    <DailyReport/>
  </Card>;
}
