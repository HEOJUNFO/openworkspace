import { DepartmentSelect } from "@open-workspace/client-core/people/DepartmentPicker";
import { PeopleSelect } from "@open-workspace/client-core/people/PeoplePicker";
import { errorCodes } from "@open-workspace/core/errors";
import { pendingButton } from "@open-workspace/client-core/ui/usePendingAction";
import { displayMoney, displayNumber } from "@open-workspace/client-core/localization";
import { displayDate, displayStorageBytes } from "@open-workspace/client-core/model";
import { useCallback, useEffect, useRef, useMemo, useState } from "react";
import { holdsPrivilege, useAdminGrants, useOrganizationAdminLink, type AdminPageProps } from "@open-workspace/client-core/admin";
import { adminPrivilegeIds } from "@open-workspace/core/admin-privileges";
import { callCapability, capabilityAvailability } from "@open-workspace/client-core/capabilities";
import { pickLocalized, useLocale, useT } from "@open-workspace/client-core/i18n";
import type { Availability } from "@open-workspace/core/capability";
import type { ConfigLayer, SettingTranslation } from "@open-workspace/core/configuration";
import { errorText } from "@open-workspace/client-core/shell";
import {
  APPOINTMENT_RULES, MEETING_POLICY_RULES, SPACE_POLICY_RULES, WAKE_CONCURRENCY_SETTING, WAKE_MIN_MINUTES_SETTING, WAKE_MINUTES_SETTING, WAKE_SCHEDULE_SETTING, wakeConcurrency, wakeIntervalMinutes,
  type AgentView, type WakePreview,
} from "@open-workspace/copilot-contracts";
import { officeReviewCapabilities } from "@open-workspace/core/office-review";
import {
  PENDING_CHANGES_AUTONOMOUS_SETTING,
  PENDING_CHANGES_DELETE_CELLS_SETTING,
  PENDING_CHANGES_DELETE_PARAGRAPHS_SETTING,
  PENDING_CHANGES_OWN_REQUESTS_SETTING,
  pendingChangeCapabilities,
  WORKTREE_STALE_DISCARD_DAYS_SETTING,
  WORKTREE_STALE_RESYNC_DAYS_SETTING,
  type PromptInjectionFlagView,
  type WorktreeStorageSummary,
} from "@open-workspace/core/pending-changes";
import { AgentAvatar } from "@open-workspace/client-core/AgentAvatar";
import { LoadingBar } from "@open-workspace/client-core/ui/LoadingBar";
import { SelectControl } from "@open-workspace/client-core/ui/Select";
import { OrganizationAgents } from "./OrganizationAgents";
import "./copilot.css";

/*
 * Admin › Apps › Workspace Agent (WSA-041, AGH-030 to AGH-034, HAT-16 to HAT-19, BP60 Part N):
 * - Shared agent profiles, with a separate directory of employees' assistants in the organization settings.
 * - Meetings: 4-level narrowing policy rules, host act ceilings, per-meeting budget & flood limits, and AI features.
 * - Spaces: 4-level narrowing policy rules, space act ceilings, per-space budget & flood limits, and AI features.
 * - Pending changes & safety: initiation defaults, deletion thresholds, worktree staleness/storage, and prompt-injection flags.
 * - Activity: recent appointed agent actions, delegation IDs and link to the full Audit log.
 */

const employeeTabs = ["members", "cadence", "pending"] as const;
const sharedTabs = ["agents", "meetings", "spaces", "activity"] as const;
const TABS = [...sharedTabs, ...employeeTabs] as const;
type Tab = (typeof TABS)[number];

interface SettingEntry {
  key: string;
  label: string;
  description: string;
  type: "boolean" | "enum" | "integer" | "number" | "string" | "list";
  options?: string[];
  optionLabels?: Record<string, string>;
  translations?: Record<string, SettingTranslation>;
  narrows?: boolean;
  effective: { value?: unknown; source: ConfigLayer; locked?: { by: string; reason: string } };
  own?: { value?: unknown; version: number; lock?: string };
}
interface GroupItem { id: string; name: string }
interface DepartmentItem { id: string; name: string; displayPath?: string }
interface FeatureItem {
  id: string; name: string; translations?: Record<string, { name?: string; description?: string }>;
  enabled: boolean; availability: Availability;
}
interface AuditEntry {
  id: string; at: number; capability: string; outcome: string;
  actor: { id: string; name: string; kind: string; agent?: { id: string; name: string } };
  delegation?: { grant?: string; name: string };
  operation?: { appointment?: string; undoes?: string; resource?: { type: string; id: string } };
}

const settingKey = (mod: string, rest: string) => `${mod}.${rest}`;

const MEETING_RULE_KEYS = [
  APPOINTMENT_RULES.host, APPOINTMENT_RULES.attendee,
  MEETING_POLICY_RULES.hear, MEETING_POLICY_RULES.hearWithGuests,
  MEETING_POLICY_RULES.removeParticipant, MEETING_POLICY_RULES.endCall, MEETING_POLICY_RULES.record,
  MEETING_POLICY_RULES.admit, MEETING_POLICY_RULES.mute, MEETING_POLICY_RULES.lock, MEETING_POLICY_RULES.message, MEETING_POLICY_RULES.agenda,
] as const;
const MEETING_LIMIT_KEYS = [
  settingKey("models", "budget.meetingLimit"),
  settingKey("copilot", "callUnpromptedPerHour"),
  settingKey("copilot", "callUnpromptedCooldownSeconds"),
  settingKey("copilot", "callSpeakingShare"),
  settingKey("meet", "agentHostingMinutes"),
] as const;
const MEETING_FEATURES = [
  settingKey("copilot", "callHosting"),
  settingKey("meet", "agentSpeech"),
  settingKey("transcription", "live"),
] as const;

const SPACE_RULE_KEYS = [
  APPOINTMENT_RULES.spaceAgent,
  SPACE_POLICY_RULES.managedMode, SPACE_POLICY_RULES.organizationAgent,
  SPACE_POLICY_RULES.pin, SPACE_POLICY_RULES.decisionLog, SPACE_POLICY_RULES.admit,
  SPACE_POLICY_RULES.todos, SPACE_POLICY_RULES.summaries, SPACE_POLICY_RULES.answer,
] as const;
const SPACE_LIMIT_KEYS = [
  settingKey("models", "budget.spaceMonthlyLimit"),
  settingKey("chat", "agents.perHour"),
  settingKey("chat", "agents.perDay"),
  settingKey("chat", "agents.perThread"),
  settingKey("chat", "agents.waitSeconds"),
] as const;
const SPACE_FEATURES = [
  settingKey("chat", "spaceSummaries"),
  settingKey("chat", "spaceTodos"),
  settingKey("knowledge", "answers"),
] as const;
const PENDING_RULE_KEYS = [
  PENDING_CHANGES_OWN_REQUESTS_SETTING,
  PENDING_CHANGES_AUTONOMOUS_SETTING,
  PENDING_CHANGES_DELETE_CELLS_SETTING,
  PENDING_CHANGES_DELETE_PARAGRAPHS_SETTING,
] as const;
const PENDING_LIMIT_KEYS = [
  WORKTREE_STALE_RESYNC_DAYS_SETTING,
  WORKTREE_STALE_DISCARD_DAYS_SETTING,
] as const;
const AGENT_AUDIT_PREFIXES = [
  settingKey("meet", "agent."),
  settingKey("chat", "agent."),
  settingKey("identity", "delegation."),
  settingKey("identity", "activity."),
  settingKey("copilot", "pendingchange."),
  settingKey("copilot", "injection."),
] as const;

function PolicyControlsPanel({
  area, ruleKeys, limitKeys, featureIds,
}: {
  area: "meetings" | "spaces" | "pending";
  ruleKeys: readonly string[];
  limitKeys: readonly string[];
  featureIds: readonly string[];
}) {
  const t = useT();
  const locale = useLocale();
  const [scope, setScope] = useState<"organization" | "department" | "group">("organization");
  const [departments, setDepartments] = useState<DepartmentItem[]>([]);
  const [departmentId, setDepartmentId] = useState("");
  const [groups, setGroups] = useState<GroupItem[]>([]);
  const [groupId, setGroupId] = useState("");
  const [settings, setSettings] = useState<SettingEntry[]>();
  const [features, setFeatures] = useState<FeatureItem[]>();
  const [drafts, setDrafts] = useState<Record<string, string>>({});
  const [lockReason, setLockReason] = useState("");
  const [busy, setBusy] = useState<string>();
  const [error, setError] = useState("");
  const [savedNotice, setSavedNotice] = useState("");

  useEffect(() => {
    void callCapability<{ departments?: DepartmentItem[] } | DepartmentItem[]>("organization.department.list", {})
      .then((res) => setDepartments(Array.isArray(res) ? res : res.departments ?? []))
      .catch(() => setDepartments([]));
    void callCapability<{ groups?: GroupItem[] } | GroupItem[]>("organization.group.list", {})
      .then((res) => setGroups(Array.isArray(res) ? res : res.groups ?? []))
      .catch(() => setGroups([]));
  }, []);

  useEffect(() => {
    let current = true;
    void callCapability<{ features: FeatureItem[] }>("models.feature.list", {})
      .then((res) => { if (current) setFeatures(res.features.filter((entry) => featureIds.includes(entry.id))); })
      .catch(() => { if (current) setFeatures([]); });
    return () => { current = false; };
  }, [featureIds, locale]);

  // Keep unsaved input when only the translated descriptions change.
  useEffect(() => { setDrafts({}); }, [scope, departmentId, groupId, area]);
  const settingsRequest = useRef(0);
  const load = useCallback(async () => {
    const request = ++settingsRequest.current;
    if ((scope === "group" && !groupId) || (scope === "department" && !departmentId)) { setSettings([]); return; }
    setError("");
    try {
      const all = await callCapability<SettingEntry[]>("admin.setting.list", {
        scope,
        ...(scope === "department" ? { departmentId } : scope === "group" ? { groupId } : {}),
      });
      const wanted = new Set([...ruleKeys, ...(scope === "organization" ? limitKeys : [])]);
      if (request === settingsRequest.current) setSettings(all.filter((entry) => wanted.has(entry.key)));
    } catch (failure) {
      if (request === settingsRequest.current) setError(errorText(failure));
    }
  }, [scope, departmentId, groupId, ruleKeys, limitKeys, locale]);

  useEffect(() => { void load(); }, [load]);

  const byKey = useMemo(() => new Map((settings ?? []).map((entry) => [entry.key, entry])), [settings]);

  async function saveSetting(entry: SettingEntry, value: unknown, lock?: string | null) {
    setBusy(entry.key);
    setError("");
    setSavedNotice("");
    try {
      await callCapability("admin.setting.change", {
        key: entry.key,
        ...(scope === "department" ? { departmentId } : scope === "group" ? { groupId } : {}),
        expectedVersion: entry.own?.version ?? 0,
        ...(value !== undefined ? { value } : {}),
        ...(lock !== undefined ? { lock } : {}),
      });
      setDrafts(previous => {
        const next = { ...previous };
        delete next[entry.key];
        return next;
      });
      await load();
      setSavedNotice(t("copilot.adminControls.saved"));
    } catch (failure) {
      setError(errorText(failure));
    } finally {
      setBusy(undefined);
    }
  }

  const fieldOf = (entry: SettingEntry | undefined, field: "label" | "description") => {
    if (!entry?.translations) return undefined;
    const map: Record<string, string> = {};
    for (const [tag, item] of Object.entries(entry.translations)) if (item[field] !== undefined) map[tag] = item[field]!;
    return map;
  };
  const labelOf = (key: string) => {
    const entry = byKey.get(key);
    return entry ? pickLocalized(entry.label, fieldOf(entry, "label"), locale, `admin.setting.${key}.label`) : key;
  };
  const descriptionOf = (key: string) => {
    const entry = byKey.get(key);
    return entry ? pickLocalized(entry.description, fieldOf(entry, "description"), locale, `admin.setting.${key}.description`) : "";
  };
  const optionOf = (key: string, opt: string) => {
    const entry = byKey.get(key);
    if (!entry) return t(`copilot.adminControls.ruling.${opt}`);
    const translations: Record<string, string> = {};
    for (const [tag, item] of Object.entries(entry.translations ?? {})) if (item.options?.[opt] !== undefined) translations[tag] = item.options[opt]!;
    if (entry.optionLabels?.[opt] !== undefined || Object.keys(translations).length > 0) {
      return pickLocalized(entry.optionLabels?.[opt] ?? opt, translations, locale, `admin.setting.${key}.option.${opt}`);
    }
    return t(`copilot.adminControls.ruling.${opt}`);
  };

  function renderRow(key: string, showLock: boolean) {
    const entry = byKey.get(key);
    if (!entry) return null;
    const lockedAbove = Boolean(entry.effective.locked && entry.effective.locked.by !== scope);
    const lockedHere = Boolean(entry.own?.lock);
    const isBusy = busy === key;
    const effectiveVal = entry.effective.value;
    const draft = drafts[key] ?? String(entry.own?.value ?? effectiveVal ?? "");
    return <tr key={key} data-setting-key={key}>
      <td className="cp-policy-rule">
        <strong>{labelOf(key)}</strong>
        <div className="ad-hint">{descriptionOf(key)}</div>
        <div className="ad-hint">
          <code>{key}</code> · {t("copilot.adminControls.source", { source: t(`copilot.adminControls.layer.${entry.effective.source}`) })}
          {entry.effective.locked && <> · <span className="ad-status task-waiting">{t("copilot.adminControls.locked", { reason: entry.effective.locked.reason })}</span></>}
        </div>
      </td>
      <td className="cp-policy-val">
        {entry.type === "boolean" && <label className="ad-switch">
          <input type="checkbox" role="switch" aria-label={labelOf(key)} checked={effectiveVal !== false} disabled={isBusy || lockedAbove}
            onChange={(event) => void saveSetting(entry, event.target.checked)}/>
          <span>{effectiveVal !== false ? t("copilot.adminControls.on") : t("copilot.adminControls.off")}</span>
        </label>}
        {entry.type === "enum" && entry.options && <SelectControl className="ad-input" aria-label={labelOf(key)} value={String(effectiveVal ?? entry.options.at(-1) ?? "")}
          disabled={isBusy || lockedAbove} onChange={(event) => void saveSetting(entry, event.target.value)}>
          {entry.options.map((opt) => <option key={opt} value={opt}>{optionOf(key, opt)}</option>)}
        </SelectControl>}
        {(entry.type === "number" || entry.type === "integer") && <div className="ad-row-actions cp-policy-num-row">
          <input className="ad-input" type="number" step={entry.type === "number" ? "any" : 1} min={0} aria-label={labelOf(key)}
            placeholder={t("copilot.adminControls.unset")} value={draft} disabled={isBusy || lockedAbove}
            onChange={(event) => setDrafts((prev) => ({ ...prev, [key]: event.target.value }))}/>
          <button type="button" className="ad-button" disabled={isBusy || lockedAbove} onClick={() => {
            const raw = draft.trim();
            void saveSetting(entry, raw === "" ? undefined : Number(raw));
          }}>{t("copilot.adminControls.save")}</button>
        </div>}
      </td>
      {showLock && <td className="ad-row-actions cp-policy-lock">
        {entry.narrows && !lockedAbove && (lockedHere
          ? <button type="button" className="ad-button" disabled={isBusy} onClick={() => void saveSetting(entry, entry.own?.value, null)}>{t("copilot.adminControls.unlock")}</button>
          : <button type="button" className="ad-button" disabled={isBusy} onClick={() => void saveSetting(entry, entry.own?.value ?? effectiveVal, lockReason.trim() || t("copilot.adminControls.defaultLockReason"))}>{t("copilot.adminControls.lock")}</button>)}
      </td>}
    </tr>;
  }

  const rulesHaveLock = ruleKeys.some((key) => byKey.get(key)?.narrows);
  const limitsHaveLock = limitKeys.some((key) => byKey.get(key)?.narrows);

  return <section aria-label={t(`copilot.adminControls.${area}.title`)}>
    <p className="ad-lead">{t(`copilot.adminControls.${area}.lead`)}</p>
    <div className="ad-filters">
      <label className="ad-field">{t("copilot.adminControls.scope")}
        <SelectControl className="ad-input" aria-label={t("copilot.adminControls.scope")} value={scope} onChange={(event) => setScope(event.target.value as "organization" | "department" | "group")}>
          <option value="organization">{t("copilot.adminControls.scope.organization")}</option>
          {departments.length > 0 && <option value="department">{t("copilot.adminControls.cadence.scopeDepartment")}</option>}
          {groups.length > 0 && <option value="group">{t("copilot.adminControls.scope.group")}</option>}
        </SelectControl>
      </label>
      {scope === "department" && <label className="ad-field">{t("copilot.adminControls.cadence.department")}
        <DepartmentSelect className="ad-input" label={t("copilot.adminControls.cadence.department")} value={departmentId}
          items={departments} empty={t("copilot.adminControls.cadence.chooseDepartment")} onChange={setDepartmentId}/>
      </label>}
      {scope === "group" && <label className="ad-field">{t("copilot.adminControls.group")}
        <PeopleSelect className="ad-input" label={t("copilot.adminControls.group")} value={groupId}
          groups={groups} empty={t("copilot.adminControls.chooseGroup")} onChange={setGroupId}/>
      </label>}
      <label className="ad-field ad-field-wide">{t("copilot.adminControls.lockReason")}
        <input className="ad-input" aria-label={t("copilot.adminControls.lockReason")} placeholder={t("copilot.adminControls.lockReasonHint")} value={lockReason} onChange={(event) => setLockReason(event.target.value)}/>
      </label>
    </div>
    {error && <p className="ad-error" role="alert">{error}</p>}
    {savedNotice && <p className="ad-message" role="status">{savedNotice}</p>}
    {!settings && !error && <LoadingBar label={t("copilot.adminControls.loading")}/>}
    {settings && <>
      <div className="ad-section">
        <h2>{t(`copilot.adminControls.${area}.rulesHeading`)}</h2>
        <p className="ad-hint">{t("copilot.adminControls.narrowingHint")}</p>
        <div className="ad-scroll"><table className="ad-table cp-policy-table" aria-label={t(`copilot.adminControls.${area}.rulesHeading`)}>
          <thead><tr><th>{t("copilot.adminControls.rule")}</th><th>{t("copilot.adminControls.value")}</th>{rulesHaveLock && <th>{t("copilot.adminControls.lockColumn")}</th>}</tr></thead>
          <tbody>{ruleKeys.map((key) => renderRow(key, rulesHaveLock))}</tbody>
        </table></div>
      </div>
      {scope === "organization" && <div className="ad-section">
        <h2>{t(`copilot.adminControls.${area}.limitsHeading`)}</h2>
        <p className="ad-hint">{t("copilot.adminControls.budgetsLinkLead")} <a href="#/admin/p/models.ai/policies">{t("copilot.adminControls.openAiModels")}</a></p>
        <div className="ad-scroll"><table className="ad-table cp-policy-table" aria-label={t(`copilot.adminControls.${area}.limitsHeading`)}>
          <thead><tr><th>{t("copilot.adminControls.rule")}</th><th>{t("copilot.adminControls.value")}</th>{limitsHaveLock && <th>{t("copilot.adminControls.lockColumn")}</th>}</tr></thead>
          <tbody>{limitKeys.map((key) => renderRow(key, limitsHaveLock))}</tbody>
        </table></div>
      </div>}
      {features && features.length > 0 && <div className="ad-section">
        <h2>{t("copilot.adminControls.featuresHeading")}</h2>
        <p className="ad-hint"><a href="#/admin/p/models.ai/features">{t("copilot.adminControls.manageFeatures")}</a></p>
        <div className="ad-scroll"><table className="ad-table" aria-label={t("copilot.adminControls.featuresHeading")}>
          <thead><tr><th>{t("copilot.adminControls.feature")}</th><th>{t("copilot.adminAgents.state")}</th></tr></thead>
          <tbody>{features.map((feature) => {
            const names = feature.translations && Object.fromEntries(Object.entries(feature.translations).flatMap(([tag, entry]) => entry.name !== undefined ? [[tag, entry.name]] : []));
            const state = feature.availability.state;
            const status = !feature.enabled ? t("copilot.adminControls.off")
              : state === "ready" ? t("copilot.adminControls.ready") : t(`copilot.adminControls.outcome.${state}`);
            return <tr key={feature.id}>
              <td><strong>{pickLocalized(feature.name, names, locale, `models.feature.${feature.id}.name`)}</strong> <code className="ad-code">{feature.id}</code></td>
              <td><span className={`ad-status${feature.enabled && state === "ready" ? "" : " not_loaded"}`}>
                {status}
              </span></td>
            </tr>;
          })}</tbody>
        </table></div>
      </div>}
    </>}
  </section>;
}

function PendingSafetyPanel() {
  const t = useT();
  const locale = useLocale();
  const [storage, setStorage] = useState<WorktreeStorageSummary | null>();
  const [flags, setFlags] = useState<PromptInjectionFlagView[]>();
  const [clearReasons, setClearReasons] = useState<Record<string, string>>({});
  const [busy, setBusy] = useState("");
  const [notice, setNotice] = useState("");
  const [error, setError] = useState("");

  const load = useCallback(async () => {
    setError("");
    const [wtStorage, injFlags] = await Promise.all([
      capabilityAvailability(officeReviewCapabilities.storage).then(availability => {
        if (availability?.state === "ready") return callCapability<WorktreeStorageSummary>(officeReviewCapabilities.storage, {});
      }).catch(() => undefined),
      callCapability<PromptInjectionFlagView[]>(pendingChangeCapabilities.injectionList, {}).catch(() => []),
    ]);
    setStorage(wtStorage ?? null);
    setFlags(injFlags);
  }, []);

  useEffect(() => { void load(); }, [load]);

  async function runSweep() {
    setBusy("sweep"); setError(""); setNotice("");
    try {
      const res = await callCapability<{ checked: number; reminded: number; discarded: number }>(officeReviewCapabilities.sweepStale, {});
      setNotice(t("copilot.adminControls.pending.sweepDone", { checked: res.checked, reminded: res.reminded, discarded: res.discarded }));
      await load();
    } catch (failure) {
      setError(errorText(failure));
    } finally {
      setBusy("");
    }
  }

  async function clearFlag(flag: PromptInjectionFlagView) {
    const reason = (clearReasons[flag.id] ?? "").trim();
    if (!reason) { setError(t("copilot.adminControls.pending.clearReasonRequired")); return; }
    setBusy(flag.id); setError(""); setNotice("");
    try {
      await callCapability(pendingChangeCapabilities.injectionClear, { id: flag.id, reason });
      setNotice(t("copilot.adminControls.pending.clearedNotice"));
      await load();
    } catch (failure) {
      setError(errorText(failure));
    } finally {
      setBusy("");
    }
  }

  const formatTime = (at: number) => displayDate(at, locale, { dateStyle: "medium", timeStyle: "short" });

  return <>
    <PolicyControlsPanel area="pending" ruleKeys={PENDING_RULE_KEYS} limitKeys={PENDING_LIMIT_KEYS} featureIds={[]}/>
    {error && <p className="ad-error" role="alert">{error}</p>}
    {notice && <p className="ad-message" role="status">{notice}</p>}

    <section className="ad-section" aria-label={t("copilot.adminControls.pending.storageHeading")}>
      <h2>{t("copilot.adminControls.pending.storageHeading")}</h2>
      {storage && <p className="ad-hint">
        {t("copilot.adminControls.pending.storageSummary", {
          bytes: displayStorageBytes(storage.totalBytes),
          active: storage.activeCount,
          stale: storage.staleCount,
        })}
      </p>}
      {storage === null && <p className="ad-hint">{t("copilot.adminControls.pending.storageUnavailable")}</p>}
      <p><button type="button" className="ad-button" {...pendingButton(busy === "sweep", !storage || busy !== "")} onClick={() => void runSweep()}>
        {t("copilot.adminControls.pending.runSweep")}
      </button></p>
    </section>

    <section className="ad-section" aria-label={t("copilot.adminControls.pending.injectionHeading")}>
      <h2>{t("copilot.adminControls.pending.injectionHeading")}</h2>
      <p className="ad-hint">{t("copilot.adminControls.pending.injectionLead")}</p>
      {flags && flags.length === 0 && <p className="ad-message">{t("copilot.adminControls.pending.injectionEmpty")}</p>}
      {flags && flags.length > 0 && <div className="ad-scroll"><table className="ad-table" aria-label={t("copilot.adminControls.pending.injectionHeading")}>
        <thead><tr>
          <th>{t("copilot.adminControls.when")}</th>
          <th>{t("copilot.adminControls.pending.sourceCol")}</th>
          <th>{t("copilot.adminControls.pending.rulesCol")}</th>
          <th>{t("copilot.adminControls.pending.excerptCol")}</th>
          <th>{t("copilot.adminAgents.state")}</th>
          <th>{t("copilot.adminControls.pending.actionCol")}</th>
        </tr></thead>
        <tbody>{flags.map((flag) => <tr key={flag.id}>
          <td>{formatTime(flag.flaggedAt)}</td>
          <td><code>{flag.sourceKind}</code> · {flag.sourceId}</td>
          <td>{flag.matchedRules.join(", ")}</td>
          <td>{flag.excerptRedacted}</td>
          <td><span className={`ad-status${flag.status === "flagged" ? " refused" : ""}`}>{t(`copilot.adminControls.flag.${flag.status}`)}</span></td>
          <td>
            {flag.status === "flagged" ? <div className="ad-row-actions">
              <input className="ad-input" type="text" placeholder={t("copilot.adminControls.pending.clearReasonPlaceholder")}
                value={clearReasons[flag.id] ?? ""} onChange={(e) => setClearReasons((prev) => ({ ...prev, [flag.id]: e.target.value }))}/>
              <button type="button" className="ad-button" {...pendingButton(busy === flag.id, busy !== "")} onClick={() => void clearFlag(flag)}>
                {t("copilot.adminControls.pending.clearAction")}
              </button>
            </div> : (flag.clearReason ?? "—")}
          </td>
        </tr>)}</tbody>
      </table></div>}
    </section>
  </>;
}

function WakeCadencePanel() {
  const t = useT();
  const [scope, setScope] = useState<"organization" | "department" | "group">("organization");
  const [departments, setDepartments] = useState<DepartmentItem[]>([]);
  const [groups, setGroups] = useState<GroupItem[]>([]);
  const [targetId, setTargetId] = useState("");
  const [wakeMinutes, setWakeMinutes] = useState(String(wakeIntervalMinutes.default));
  const [minMinutes, setMinMinutes] = useState(String(wakeIntervalMinutes.default));
  const [loadedMinMinutes, setLoadedMinMinutes] = useState(String(wakeIntervalMinutes.default));
  const [concurrency, setConcurrency] = useState(String(wakeConcurrency.default));
  const [loadedConcurrency, setLoadedConcurrency] = useState(String(wakeConcurrency.default));
  const [scheduleHasOwn, setScheduleHasOwn] = useState(false);
  const [versions, setVersions] = useState<Record<string, number>>({});
  const [preview, setPreview] = useState<WakePreview>();
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState("");
  const [notice, setNotice] = useState("");

  useEffect(() => {
    void callCapability<{ departments?: DepartmentItem[] } | DepartmentItem[]>("organization.department.list", {})
      .then((res) => setDepartments(Array.isArray(res) ? res : res.departments ?? []))
      .catch(() => setDepartments([]));
    void callCapability<{ groups?: GroupItem[] } | GroupItem[]>("organization.group.list", {})
      .then((res) => setGroups(Array.isArray(res) ? res : res.groups ?? []))
      .catch(() => setGroups([]));
  }, []);

  const loadSettings = useCallback(async () => {
    if (scope !== "organization" && !targetId) return;
    setError("");
    try {
      const list = await callCapability<SettingEntry[]>("admin.setting.list", {
        scope,
        ...(scope === "department" ? { departmentId: targetId } : scope === "group" ? { groupId: targetId } : {}),
      });
      const map = new Map(list.map((entry) => [entry.key, entry]));
      const wm = map.get(WAKE_MINUTES_SETTING);
      const ws = map.get(WAKE_SCHEDULE_SETTING);
      const wmin = map.get(WAKE_MIN_MINUTES_SETTING);
      const wcon = map.get(WAKE_CONCURRENCY_SETTING);
      const parseSchedMinutes = (val: unknown): number | undefined => {
        if (typeof val !== "string") return undefined;
        const m = /^FREQ=(MINUTELY|HOURLY|DAILY|WEEKLY)(?:;INTERVAL=(\d+))?$/i.exec(val.trim());
        if (!m) return undefined;
        const n = m[2] ? Number(m[2]) : 1;
        const unit = m[1].toUpperCase();
        if (unit === "MINUTELY") return n;
        if (unit === "HOURLY") return n * 60;
        if (unit === "DAILY") return n * 1440;
        return n * 10080;
      };
      const effectiveSchedMinutes = parseSchedMinutes(ws?.effective.value);
      const nextWake = String(wm?.own?.value ?? effectiveSchedMinutes ?? wm?.effective.value ?? wakeIntervalMinutes.default);
      const nextMin = String(wmin?.own?.value ?? wmin?.effective.value ?? wakeIntervalMinutes.default);
      const nextConc = String(wcon?.own?.value ?? wcon?.effective.value ?? wakeConcurrency.default);
      setWakeMinutes(nextWake);
      setMinMinutes(nextMin);
      setLoadedMinMinutes(nextMin);
      setConcurrency(nextConc);
      setLoadedConcurrency(nextConc);
      setScheduleHasOwn(ws?.own?.value !== undefined);
      setVersions({
        [WAKE_MINUTES_SETTING]: wm?.own?.version ?? 0,
        [WAKE_SCHEDULE_SETTING]: ws?.own?.version ?? 0,
        [WAKE_MIN_MINUTES_SETTING]: wmin?.own?.version ?? 0,
        [WAKE_CONCURRENCY_SETTING]: wcon?.own?.version ?? 0,
      });
    } catch (failure) {
      setError(errorText(failure));
    }
  }, [scope, targetId]);

  useEffect(() => { void loadSettings(); }, [loadSettings]);

  const parsedMinutes = Number(wakeMinutes);
  const parsedConcurrency = Number(concurrency);
  useEffect(() => {
    if (!Number.isInteger(parsedMinutes) || parsedMinutes < wakeIntervalMinutes.minimum || parsedMinutes > wakeIntervalMinutes.maximum) { setPreview(undefined); return; }
    if (scope !== "organization" && !targetId) { setPreview(undefined); return; }
    let cancelled = false;
    void callCapability<WakePreview>("copilot.wake.preview", {
      scope,
      ...(scope !== "organization" ? { targetId } : {}),
      wakeMinutes: parsedMinutes,
      ...(Number.isInteger(parsedConcurrency) && parsedConcurrency >= wakeConcurrency.minimum && parsedConcurrency <= wakeConcurrency.maximum ? { concurrency: parsedConcurrency } : {}),
    }).then((res) => { if (!cancelled) setPreview(res); }, () => { if (!cancelled) setPreview(undefined); });
    return () => { cancelled = true; };
  }, [scope, targetId, parsedMinutes, parsedConcurrency]);

  async function saveCadence() {
    if (!Number.isInteger(parsedMinutes) || parsedMinutes < wakeIntervalMinutes.minimum || parsedMinutes > wakeIntervalMinutes.maximum) {
      setError(t("copilot.adminControls.cadence.invalidMinutes", wakeIntervalMinutes));
      return;
    }
    setBusy(true);
    setError("");
    setNotice("");
    try {
      const targetArgs = scope === "department" ? { departmentId: targetId } : scope === "group" ? { groupId: targetId } : {};
      // Only write WAKE_MIN_MINUTES_SETTING when edited OR when an org admin explicitly lowers the org interval below the current floor.
      const parsedMin = Number(minMinutes);
      const parsedLoadedMin = Number(loadedMinMinutes);
      const minEdited = minMinutes !== loadedMinMinutes;
      const shouldAlignOrgFloor = scope === "organization" && !minEdited && Number.isInteger(parsedLoadedMin) && parsedMinutes < parsedLoadedMin;
      const floorToWrite = minEdited ? parsedMin : (shouldAlignOrgFloor ? parsedMinutes : undefined);
      if (floorToWrite !== undefined && Number.isInteger(floorToWrite) && floorToWrite >= wakeIntervalMinutes.minimum && floorToWrite <= wakeIntervalMinutes.maximum) {
        await callCapability("admin.setting.change", {
          key: WAKE_MIN_MINUTES_SETTING,
          ...targetArgs,
          value: floorToWrite,
          expectedVersion: versions[WAKE_MIN_MINUTES_SETTING] ?? 0,
        });
      }
      // Clear any same-scope legacy schedule override so WakeCadencePanel works seamlessly with #/admin/copilot.
      if (scheduleHasOwn) {
        await callCapability("admin.setting.change", {
          key: WAKE_SCHEDULE_SETTING,
          ...targetArgs,
          expectedVersion: versions[WAKE_SCHEDULE_SETTING] ?? 0,
        });
      }
      await callCapability("admin.setting.change", {
        key: WAKE_MINUTES_SETTING,
        ...targetArgs,
        value: parsedMinutes,
        expectedVersion: versions[WAKE_MINUTES_SETTING] ?? 0,
      });
      if (scope === "organization" && concurrency !== loadedConcurrency && Number.isInteger(parsedConcurrency) && parsedConcurrency >= wakeConcurrency.minimum && parsedConcurrency <= wakeConcurrency.maximum) {
        await callCapability("admin.setting.change", {
          key: WAKE_CONCURRENCY_SETTING,
          value: parsedConcurrency,
          expectedVersion: versions[WAKE_CONCURRENCY_SETTING] ?? 0,
        });
      }
      await loadSettings();
      setNotice(t("copilot.adminControls.saved"));
    } catch (failure) {
      setError(errorText(failure));
    } finally {
      setBusy(false);
    }
  }

  return <section aria-label={t("copilot.adminControls.cadence.title")}>
    <p className="ad-lead">{t("copilot.adminControls.cadence.lead", wakeIntervalMinutes)}</p>
    <div className="ad-filters">
      <label className="ad-field">{t("copilot.adminControls.scope")}
        <SelectControl className="ad-input" aria-label={t("copilot.adminControls.scope")} value={scope}
          onChange={(event) => { setScope(event.target.value as "organization" | "department" | "group"); setTargetId(""); }}>
          <option value="organization">{t("copilot.adminControls.scope.organization")}</option>
          {departments.length > 0 && <option value="department">{t("copilot.adminControls.cadence.scopeDepartment")}</option>}
          {groups.length > 0 && <option value="group">{t("copilot.adminControls.scope.group")}</option>}
        </SelectControl>
      </label>
      {scope === "department" && <label className="ad-field">{t("copilot.adminControls.cadence.department")}
        <DepartmentSelect className="ad-input" label={t("copilot.adminControls.cadence.department")} value={targetId}
          items={departments} empty={t("copilot.adminControls.cadence.chooseDepartment")} onChange={setTargetId}/>
      </label>}
      {scope === "group" && <label className="ad-field">{t("copilot.adminControls.group")}
        <PeopleSelect className="ad-input" label={t("copilot.adminControls.group")} value={targetId}
          groups={groups} empty={t("copilot.adminControls.chooseGroup")} onChange={setTargetId}/>
      </label>}
    </div>
    {error && <p className="ad-error" role="alert">{error}</p>}
    {notice && <p className="ad-message" role="status">{notice}</p>}
    <div className="ad-section">
      <h2>{t("copilot.adminControls.cadence.settingsHeading")}</h2>
      <div className="ad-card cp-cadence-card">
        <div className="cp-cadence-fields">
          <label className="ad-field">{t("copilot.adminControls.cadence.intervalLabel", wakeIntervalMinutes)}
            <input className="ad-input" type="number" min={wakeIntervalMinutes.minimum} max={wakeIntervalMinutes.maximum} value={wakeMinutes}
              onChange={(event) => setWakeMinutes(event.target.value)} disabled={busy}/>
          </label>
          <label className="ad-field">{t("copilot.adminControls.cadence.minIntervalLabel")}
            <input className="ad-input" type="number" min={wakeIntervalMinutes.minimum} max={wakeIntervalMinutes.maximum} value={minMinutes}
              onChange={(event) => setMinMinutes(event.target.value)} disabled={busy}/>
          </label>
          {scope === "organization" && <label className="ad-field">{t("copilot.adminControls.cadence.concurrencyLabel", wakeConcurrency)}
            <input className="ad-input" type="number" min={wakeConcurrency.minimum} max={wakeConcurrency.maximum} value={concurrency}
              onChange={(event) => setConcurrency(event.target.value)} disabled={busy}/>
          </label>}
        </div>
        <div className="ad-actions cp-cadence-actions">
          <button type="button" className="ad-button primary" disabled={busy || (scope !== "organization" && !targetId)} onClick={() => void saveCadence()}>
            {t("copilot.adminControls.save")}
          </button>
        </div>
      </div>
    </div>
    {preview && <div className="ad-section" data-testid="wake-preview">
      <h2>{t("copilot.adminControls.cadence.previewHeading")}</h2>
      <p className="ad-hint">{t("copilot.adminControls.cadence.idleGuarantee")}</p>
      <div className="cp-cadence-preview-wrap"><table className="ad-table cp-cadence-preview" aria-label={t("copilot.adminControls.cadence.previewHeading")}>
        <tbody>
          <tr><th>{t("copilot.adminControls.cadence.affectedPeople")}</th><td>{displayNumber(preview.affectedPeople)}</td></tr>
          <tr><th>{t("copilot.adminControls.cadence.wakesPerMonth")}</th><td>{displayNumber(preview.totalWakesPerMonth)}</td></tr>
          <tr><th>{t("copilot.adminControls.cadence.estimatedSpend")}</th><td>{displayMoney(preview.estimatedMonthlySpendUsd, "USD")}</td></tr>
          <tr><th>{t("copilot.adminControls.cadence.peakRate")}</th><td>{displayNumber(preview.peakWakesPerMinute)}</td></tr>
          <tr><th>{t("copilot.adminControls.cadence.recommendedConcurrency")}</th><td>{displayNumber(preview.recommendedConcurrency)}</td></tr>
          <tr><th>{t("copilot.adminControls.cadence.queueWait")}</th><td>{displayNumber(preview.estimatedQueueWaitSeconds, { style: "unit", unit: "second" })}</td></tr>
        </tbody>
      </table></div>
    </div>}
  </section>;
}

function ActivityPanel() {
  const t = useT();
  const locale = useLocale();
  const [records, setRecords] = useState<AuditEntry[]>();
  const [error, setError] = useState("");
  const when = (at: number) => displayDate(at, locale, { dateStyle: "medium", timeStyle: "medium" });

  useEffect(() => {
    void callCapability<AuditEntry[]>("admin.audit.list", { limit: 100 }).then((all) => {
      setRecords(all.filter((record) => Boolean(record.operation?.appointment)
        || AGENT_AUDIT_PREFIXES.some((prefix) => record.capability.startsWith(prefix))));
    }, (failure) => setError(errorText(failure)));
  }, []);

  return <section className="ad-section" aria-label={t("copilot.adminControls.tab.activity")}>
    <p className="ad-lead">{t("copilot.adminControls.activityLead")}</p>
    <div className="ad-actions"><a className="ad-button" href="#/admin/p/console.audit">{t("copilot.adminControls.openAudit")}</a></div>
    {error && <p className="ad-error" role="alert">{error}</p>}
    {!records && !error && <LoadingBar label={t("copilot.adminControls.loading")}/>}
    {records && records.length === 0 && <p className="ad-message">{t("copilot.adminControls.activityEmpty")}</p>}
    {records && records.length > 0 && <div className="ad-scroll"><table className="ad-table" aria-label={t("copilot.adminControls.tab.activity")}>
      <thead><tr>
        <th>{t("copilot.adminControls.when")}</th>
        <th>{t("copilot.adminAgents.agent")}</th>
        <th>{t("copilot.adminControls.capability")}</th>
        <th>{t("copilot.adminControls.delegationId")}</th>
        <th>{t("copilot.adminAgents.state")}</th>
      </tr></thead>
      <tbody>{records.map((record) => <tr key={record.id}>
        <td>{when(record.at)}</td>
        <td>{record.actor.agent ? `${record.actor.agent.name} (${record.actor.name})` : record.actor.name}</td>
        <td><code className="ad-code">{record.capability}</code></td>
        <td>{(record.operation?.appointment ?? record.delegation?.grant) ? <code className="ad-code">{record.operation?.appointment ?? record.delegation?.grant}</code> : "—"}</td>
        <td><span className={`ad-status${record.outcome === "done" ? "" : " refused"}`}>{record.outcome === "done" || errorCodes.some((code) => code === record.outcome)
          ? t(`copilot.adminControls.outcome.${record.outcome}`) : record.outcome}</span></td>
      </tr>)}</tbody>
    </table></div>}
  </section>;
}

export default function AdminAgents({ route = "" }: Partial<AdminPageProps>) {
  const t = useT();
  const grants = useAdminGrants();
  const managesAccounts = !grants || holdsPrivilege(grants, adminPrivilegeIds.identityServiceAccountsManage);
  const [agents, setAgents] = useState<AgentView[]>();
  const [error, setError] = useState("");
  const first = route.split(/[/?]/)[0];
  const tab: Tab = (TABS as readonly string[]).includes(first) ? first as Tab : "agents";
  const employees = employeeTabs.some(id => id === tab);
  const heading = t("copilot.adminAgents.public");
  const manage = useOrganizationAdminLink("#/admin/p/identity.sharedagents");
  const activeTab = useRef<HTMLAnchorElement>(null);
  useEffect(() => { activeTab.current?.scrollIntoView({ block: "nearest", inline: "nearest" }); }, [tab]);

  useEffect(() => {
    if (tab !== "members") return;
    let active = true;
    setError("");
    void callCapability<AgentView[]>("copilot.agent.list").then(items => {
      if (active) setAgents(items);
    }, failure => { if (active) setError(errorText(failure)); });
    return () => { active = false; };
  }, [tab]);

  return <>
    {!employees && <>
      <h1>{heading}</h1>
      <p className="ad-lead">{t("copilot.adminAgents.sharedLead")}</p>
      <div className="ad-tabs" role="tablist" aria-label={heading}>
        {sharedTabs.map((each) => <a key={each} ref={tab === each ? activeTab : undefined} role="tab" aria-selected={tab === each} className="ad-tab"
          href={each === "agents" ? "#/admin/p/copilot.agents" : `#/admin/p/copilot.agents/${each}`}>
          {t(`copilot.adminControls.tab.${each}`)}
        </a>)}
      </div>
    </>}
    {tab === "agents" && <>
      {managesAccounts ? <OrganizationAgents manage={manage}/> : manage
        ? <a className="ad-button primary" href={manage}>{t("copilot.organizationAgents.manage")}</a>
        : <p className="ad-message">{t("copilot.adminAgents.restricted")}</p>}
      <div className="ad-actions">
        <span className="ad-message">{t("copilot.adminAgents.individual")}</span>
        <a className="ad-button" href="#/admin/p/copilot.agents/members">{t("copilot.adminControls.tab.members")}</a>
      </div>
    </>}
    {tab === "members" && <>
      <p className="ad-lead">{t("copilot.adminAgents.lead")}</p>
      {!agents && !error && <LoadingBar label={t("copilot.loading")}/>}
      {error && <p className="ad-error" role="alert">{error}</p>}
      {agents && !agents.length && <p>{t("copilot.adminAgents.empty")}</p>}
      {agents && agents.length > 0 && <div className="ad-scroll"><table className="cp-admin-agents ad-records" aria-label={t("copilot.adminAgents.title")}>
        <thead><tr><th scope="col">{t("copilot.adminAgents.agent")}</th><th scope="col">{t("copilot.agent.persona")}</th><th scope="col">{t("copilot.adminAgents.state")}</th></tr></thead>
        <tbody>{agents.map((agent) => <tr key={agent.id}>
          <td className="ad-record-title"><div className="cp-agent-cell"><AgentAvatar agentId={agent.id} agentName={agent.label} face={agent.face} size={32} still owner={agent.owner ?? { kind: "person", id: agent.person }}/><span>{agent.label}</span></div></td>
          <td data-label={t("copilot.agent.persona")}>{t(`copilot.persona.${agent.persona}`)}</td>
          <td className="ad-record-status">{t(`copilot.adminAgents.${agent.state}`)}</td>
        </tr>)}</tbody>
      </table></div>}
    </>}
    {tab === "cadence" && <WakeCadencePanel/>}
    {tab === "meetings" && <PolicyControlsPanel area="meetings" ruleKeys={MEETING_RULE_KEYS} limitKeys={MEETING_LIMIT_KEYS} featureIds={MEETING_FEATURES}/>}
    {tab === "spaces" && <PolicyControlsPanel area="spaces" ruleKeys={SPACE_RULE_KEYS} limitKeys={SPACE_LIMIT_KEYS} featureIds={SPACE_FEATURES}/>}
    {tab === "pending" && <PendingSafetyPanel/>}
    {tab === "activity" && <ActivityPanel/>}
  </>;
}
