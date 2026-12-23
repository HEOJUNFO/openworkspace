import { useEffect, useId, useState } from "react";
import { useSession } from "@open-workspace/client-core/account";
import { callCapability, CapabilityRefusal } from "@open-workspace/client-core/capabilities";
import { useT } from "@open-workspace/client-core/i18n";
import { Modal } from "@open-workspace/client-core/shell";
import { IconButton } from "@open-workspace/client-core/ui/IconButton";
import { LoadingBar } from "@open-workspace/client-core/ui/LoadingBar";
import { SelectControl } from "@open-workspace/client-core/ui/Select";
import { ShieldCheck, Tag, X } from "@open-workspace/client-core/ui/icons";
import { definitionFields, definitionSubmission, type BusinessDefinition, type OwnedDefinitions } from "@open-workspace/core/knowledge";
import { requestPage } from "@open-workspace/core/request";

export function useDefinitions(enabled: boolean, scope: string) {
  const off = useSession()?.servicesOff?.includes("knowledge");
  const [attempt, retry] = useState(0);
  const [result, setResult] = useState<{ scope: string; data?: OwnedDefinitions; failed?: boolean }>();
  const active = enabled && !off;
  useEffect(() => {
    if (!active) return;
    const controller = new AbortController();
    const signal = controller.signal;
    void callCapability<OwnedDefinitions>("knowledge.ontology.owned", {}, { signal }).then(data => {
      if (!signal.aborted) setResult({ scope, data });
    }, error => {
      const unavailable = error instanceof CapabilityRefusal && ["not_found", "not_enabled", "forbidden"].includes(error.code);
      if (!signal.aborted) setResult({ scope, failed: !unavailable });
    });
    return () => controller.abort();
  }, [active, scope, attempt]);
  const current = active && result?.scope === scope ? result : undefined;
  return { data: current?.data, failed: current?.failed, loading: active && !current,
    retry: () => { setResult(undefined); retry(n => n + 1); } };
}

export function DefinitionChoice({ open, failed, retry }: { open?: () => void; failed?: boolean; retry(): void }) {
  const t = useT();
  if (failed) return <p className="ap-error" role="alert">{t("approvals.definition.failed")}
    <button type="button" onClick={retry}>{t("approvals.definition.retry")}</button></p>;
  return open && <button className="ap-definition-choice ap-btn-inline" type="button" onClick={open}>
    <Tag size={18}/>{t("approvals.definition.title")}</button>;
}

function words(value: string, original: string[]) {
  if (value === original.join(", ")) return original;
  return value.split(/[,，]/u).map(word => word.trim()).filter(Boolean);
}

export function DefinitionRequest({ data, close }: { data: OwnedDefinitions; close(): void }) {
  const [id, setId] = useState(data.types[0].id);
  const [drafts, setDrafts] = useState<Record<string, { description: string; aliases: string; states: string; watch: string[]; reason: string }>>({});
  const type = data.types.find(item => item.id === id)!;
  const draft = drafts[id] ?? { description: type.description, aliases: type.aliases.join(", "), states: type.states.join(", "), watch: type.watchStates, reason: "" };
  const [error, setError] = useState("");
  const [busy, setBusy] = useState(false);
  const t = useT();
  const titleId = useId();
  const aliases = words(draft.aliases, type.aliases);
  const states = words(draft.states, type.states);
  const invalid = aliases.length > 16 || states.length > 32 || aliases.some(word => word.length > 120) || states.some(word => word.length > 80)
    || new Set(aliases).size !== aliases.length || new Set(states).size !== states.length;
  const definition: BusinessDefinition = { description: draft.description, aliases, states, watchStates: draft.watch.filter(word => states.includes(word)) };
  const changed = definitionFields.some(field => JSON.stringify(type[field]) !== JSON.stringify(definition[field]));
  function update(patch: Partial<typeof draft>) {
    setError("");
    setDrafts({ ...drafts, [id]: { ...draft, ...patch } });
  }
  async function submit() {
    if (busy || !changed || invalid || !definition.description.trim()) return;
    setBusy(true);
    setError("");
    try {
      const request = await callCapability<{ id: string }>(definitionSubmission, {
        expectedWorkspace: data.workspace, version: data.version, id, definition, reason: draft.reason.trim() || undefined,
      });
      close();
      location.hash = requestPage(request.id).slice(1);
    } catch (cause) {
      setBusy(false);
      setError(cause instanceof CapabilityRefusal ? cause.message : t("approvals.definition.failedSubmit"));
    }
  }
  return <Modal className="ap-modal ap-compact" labelledBy={titleId} onClose={() => { if (!busy) close(); }}>
    <div className="ap-panel-head">
      <h2 id={titleId}>{t("approvals.definition.title")}</h2>
      <IconButton icon={X} label={t("approvals.action.close")} disabled={busy} onClick={close}/>
    </div>
    <div className="ap-modal-body ap-form ap-definition">
      <div className="ap-definition-scope"><ShieldCheck size={18}/><span>{t("approvals.definition.notice")}</span></div>
      {data.types.length === 1 ? <div className="ap-row"><Tag size={18}/><strong>{type.aliases[0] ?? id}</strong></div>
        : <label className="ap-field"><span>{t("approvals.definition.type")}</span>
        <SelectControl value={id} disabled={busy} onChange={e => { setId(e.target.value); setError(""); }}>
          {data.types.map(term => <option key={term.id} value={term.id}>{term.aliases[0] ? term.aliases[0] + " · " + term.id : term.id}</option>)}
        </SelectControl>
      </label>}
      <label className="ap-field"><span>{t("approvals.definition.description")}</span>
        <textarea maxLength={400} rows={2} disabled={busy} value={draft.description} onChange={e => update({ description: e.target.value })}/>
      </label>
      <div className="ap-definition-words">
        {(["aliases", "states"] as const).map(field => <label key={field} className="ap-field">
          <span>{t(`approvals.definition.${field}`)}</span>
          <input disabled={busy} value={draft[field]} placeholder={t("approvals.definition.words")} onChange={e => update({ [field]: e.target.value })}/>
        </label>)}
      </div>
      {invalid ? <p className="ap-error" role="alert">{t("approvals.definition.invalid")}</p> : states.length > 0 &&
        <fieldset className="ap-watch"><legend>{t("approvals.definition.watch")}</legend>
          {states.map(state => <label key={state}><input type="checkbox" disabled={busy} checked={draft.watch.includes(state)}
            onChange={e => update({ watch: e.target.checked ? [...draft.watch, state] : draft.watch.filter(s => s !== state) })}/>
            <span>{state}</span></label>)}
        </fieldset>}
      <label className="ap-field"><span>{t("approvals.definition.reason")}</span>
        <input disabled={busy} maxLength={1000} value={draft.reason} onChange={e => update({ reason: e.target.value })}/>
      </label>
    </div>
    {busy && <LoadingBar label={t("approvals.loading")}/>}
    {error && <p role="alert" className="ap-error">{error}</p>}
    <footer className="ap-modal-footer">
      <button type="button" disabled={busy} onClick={close}>{t("approvals.action.cancel")}</button>
      <button type="button" className="ap-primary" disabled={busy || !changed || invalid || !definition.description.trim()}
        onClick={submit}>{t("approvals.definition.submit")}</button>
    </footer>
  </Modal>;
}
