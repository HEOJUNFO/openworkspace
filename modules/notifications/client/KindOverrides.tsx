import { adminDraft } from "@open-workspace/client-core/admin";
import { focusAdminReview } from "@open-workspace/client-core/surface";
import { useEffect, useState } from "react";
import { attentionKindName } from "@open-workspace/client-core/attention";
import { callCapability, CapabilityRefusal } from "@open-workspace/client-core/capabilities";
import { useLocale, useT } from "@open-workspace/client-core/i18n";
import { errorText } from "@open-workspace/client-core/shell";
import { SelectControl } from "@open-workspace/client-core/ui/Select";
import {
  attentionLevels, formatAttentionKindOverrides, KIND_OVERRIDES_SETTING, parseAttentionKindOverrides,
  type AttentionKindDeclaration, type AttentionLevel,
} from "@open-workspace/core/attention";

interface Setting { key: string; effective: { value?: unknown }; own?: { version: number } }
interface Draft { level: string; minutes: string; original: string }

const useFilter = adminDraft("");
const useOnlyOverrides = adminDraft(false);
const useSelectedKind = adminDraft("");
const useKindDrafts = adminDraft<Record<string, Draft>>({});

function normalized(draft: Draft) {
  return draft.level + ":" + (draft.minutes ? String(Number(draft.minutes)) : "");
}

function lines(entry?: Setting): string[] {
  return Array.isArray(entry?.effective.value) ? entry.effective.value : [];
}

function draftOf(entry: Setting | undefined, id: string): Draft {
  const rule = parseAttentionKindOverrides(lines(entry)).get(id);
  const level = rule?.level ?? "";
  const minutes = String(rule?.escalationMinutes ?? "");
  return { level, minutes, original: level + ":" + minutes };
}

export function KindOverrides({ kinds, setting, workspace, onRead, busy, setBusy }: {
  kinds: AttentionKindDeclaration[]; setting?: Setting; workspace?: string; onRead(entry: Setting): void;
  busy: boolean; setBusy(key: string): void;
}) {
  const t = useT();
  const locale = useLocale();
  const [services, setServices] = useState<Map<string, string>>(() => new Map());
  useEffect(() => {
    let active = true;
    // Display labels are optional. A missing service must not make an existing override impossible to find.
    callCapability<{ id: string; name?: string; translations?: Record<string, string> }[]>("workspace.module.list", {}).then(list => {
      if (active) setServices(new Map(list.map(item => [item.id, item.translations?.[locale] ?? item.name ?? item.id])));
    }, () => { if (active) setServices(new Map()); });
    return () => { active = false; };
  }, [locale, workspace]);
  const [filter, setFilter] = useFilter();
  const [only, setOnly] = useOnlyOverrides();
  const [selected, setSelected] = useSelectedKind();
  const [drafts, setDrafts] = useKindDrafts();
  const [failure, setFailure] = useState("");
  const [status, setStatus] = useState("");
  const saved = parseAttentionKindOverrides(lines(setting));
  const groups = new Map<string, AttentionKindDeclaration[]>();
  const name = (kind: AttentionKindDeclaration) => attentionKindName(t, kind.id, kind.description);
  const groupName = (id: string) => services.get(id === "identitynotices" ? "identity" : id) ?? id;
  const words = filter.trim().toLocaleLowerCase(locale);
  for (const kind of kinds) {
    if (only && !saved.has(kind.id)) continue;
    const app = kind.id.split(".")[0];
    if (words && ![name(kind), kind.id, groupName(app)].join(" ").toLocaleLowerCase(locale).includes(words)) continue;
    if (!groups.has(app)) groups.set(app, []);
    groups.get(app)!.push(kind);
  }

  function update(id: string, draft?: Draft) {
    setDrafts(previous => {
      const next = { ...previous };
      if (!draft || (normalized(draft) === draft.original)) delete next[id];
      else next[id] = draft;
      return next;
    });
    setStatus("");
    setFailure("");
  }

  async function read() {
    const entries = await callCapability<Setting[]>("admin.setting.list", { scope: "organization" });
    const current = entries.find(item => item.key === KIND_OVERRIDES_SETTING);
    if (!current) throw new Error(t("notifications.admin.noOverrideAccess"));
    onRead(current);
    return current;
  }

  async function save(kind: AttentionKindDeclaration, draft: Draft) {
    if (busy || !setting) return;
    const id = kind.id;
    setBusy(KIND_OVERRIDES_SETTING);
    setFailure("");
    setStatus("");
    try {
      // Replace only this kind. Keep unrecognized rows and future fields on other kinds byte for byte.
      const value = lines(setting).filter(line => line.split(":")[0].trim() !== id);
      value.push(...formatAttentionKindOverrides([{ kind: id, level: draft.level as AttentionLevel || undefined,
        escalationMinutes: draft.minutes ? Number(draft.minutes) : undefined }]));
      await callCapability("admin.setting.change", { key: KIND_OVERRIDES_SETTING, value, expectedWorkspace: workspace, expectedVersion: setting.own?.version ?? 0 });
      const current = await read();
      if (draftOf(current, id).original !== normalized(draft)) {
        setFailure(t("notifications.admin.concurrent", { kind: name(kind) }));
        return;
      }
      update(id);
      setStatus(name(kind) + " · " + t("notifications.admin.overridesSaved"));
    } catch (error) {
      if (error instanceof CapabilityRefusal && error.code === "conflict") {
        try {
          await read();
          setFailure(t("notifications.admin.concurrent", { kind: name(kind) }));
        } catch (failed) { setFailure(errorText(failed)); }
      } else setFailure(errorText(error));
    } finally { setBusy(""); }
  }

  function editor(kind: AttentionKindDeclaration) {
    const id = kind.id;
    const current = draftOf(setting, id);
    const draft = drafts[id] ?? current;
    const conflict = draft.original !== current.original;
    const valid = !draft.minutes || (Number.isInteger(Number(draft.minutes)) && Number(draft.minutes) >= 1 && Number(draft.minutes) <= 240);
    return <div className="nt-kind-editor">
      <p>{t("notifications.admin.compare", { base: kind.defaultLevel, current: current.level || kind.defaultLevel,
        minutes: current.minutes || t("notifications.admin.useDefault") })}</p>
      <label>{t("notifications.admin.colOverrideLevel")}
        <SelectControl className="ad-input" aria-label={t("notifications.admin.overrideLevelFor", { kind: name(kind) })}
          value={draft.level} disabled={busy} onChange={event => update(id, { ...draft, level: event.target.value })}>
          <option value="">{t("notifications.admin.useDefault")}</option>
          {attentionLevels.map(level => <option key={level}>{level}</option>)}
        </SelectControl>
      </label>
      <label>{t("notifications.admin.colOverrideEscalation")}
        <input type="number" aria-label={t("notifications.admin.overrideEscalationFor", { kind: name(kind) })} min={1} max={240} disabled={busy} className="ad-input" aria-invalid={!valid}
          placeholder={t("notifications.admin.useDefault")} value={draft.minutes}
          onChange={event => update(id, { ...draft, minutes: event.target.value })}/>
      </label>
      {!valid && <p role="alert">{t("notifications.admin.invalidRange", { min: 1, max: 240 })}</p>}
      {(draft.level || kind.defaultLevel) === "P0" && <p role="note">{t("notifications.admin.urgentRisk")}</p>}
      {conflict && <button className="ad-button" disabled={busy} onClick={() => update(id, { ...draft, original: current.original })}>{t("notifications.admin.rebase")}</button>}
      <div className="ad-actions">
        <button type="button" className="ad-button" disabled={busy || !(draft.level || draft.minutes)} onClick={() => update(id, { ...draft, level: "", minutes: "" })}>{t("notifications.admin.resetKind", { kind: name(kind) })}</button>
        <button type="button" className="ad-button" disabled={busy || !drafts[id]} onClick={() => update(id)}>{t("admin.cancel")}</button>
        <button type="button" className="ad-button primary" disabled={busy || !setting || !valid || !drafts[id] || conflict} onClick={() => void save(kind, draft)} data-testid="admin-attention-save-overrides">{t("notifications.admin.save")}</button>
      </div>
    </div>;
  }
  return <>
    <div className="nt-kind-filter">
      <input ref={focusAdminReview} className="ad-input" type="search" aria-label={t("notifications.admin.findKind")} placeholder={t("notifications.admin.findKind")} value={filter} onChange={event => setFilter(event.target.value)}/>
      <label className="ad-switch"><input type="checkbox" checked={only} onChange={event => setOnly(event.target.checked)}/>{t("notifications.admin.onlyOverrides")}</label>
    </div>
    {failure && <p role="alert" className="ad-error">{failure}</p>}
    {status && <p role="status">{status}</p>}
    {!groups.size && !!kinds.length && <p role="status">{t("notifications.admin.noKinds")}</p>}
    <div className="nt-kind-groups">{[...groups].map(([app, items]) => <details key={app} className="nt-kind-group" open={!!words || items.some(item => item.id === selected) || undefined}>
      <summary>{groupName(app)}<span>{t("notifications.admin.groupCount", { total: items.length, edited: items.filter(item => drafts[item.id]).length })}</span></summary>
      {items.map(kind => <div key={kind.id}>
        <button type="button" className="ad-button" aria-expanded={selected === kind.id} onClick={() => setSelected(selected === kind.id ? "" : kind.id)}>
          {name(kind)} · {saved.get(kind.id)?.level ?? kind.defaultLevel}{drafts[kind.id] && " *"}
        </button>
        {selected === kind.id && editor(kind)}
      </div>)}
    </details>)}</div>
  </>;
}
