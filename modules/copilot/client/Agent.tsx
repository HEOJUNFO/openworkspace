import { usePendingAction } from "@open-workspace/client-core/ui/usePendingAction";
import { useEffect, useState } from "react";
import { callCapability } from "@open-workspace/client-core/capabilities";
import { useT } from "@open-workspace/client-core/i18n";
import { LoadingBar } from "@open-workspace/client-core/ui/LoadingBar";
import { TextField } from "@open-workspace/client-core/ui/TextField";
import { Lock } from "@open-workspace/client-core/ui/icons";
import { SelectControl } from "@open-workspace/client-core/ui/Select";
import {
  agentPersonaIds, AGENT_NAME_MAX, AGENT_NOTE_MAX, MEMORY_RULE, PROACTIVE_RULE,
  type AgentFace, type AgentNote, type AgentPersona, type AgentRule,
} from "@open-workspace/copilot-contracts";
import { changeAgent, useAgent } from "./agent-store";
import { ReviewReferences } from "./ReviewReferences";
import { KnowledgeContributions } from "./KnowledgeContributions";
import { PlaceMemoryPanel } from "./PlaceMemoryPanel";
import { FaceControls } from "./FaceControls";
import WorkPreferences, { ApprovalRule } from "./WorkPreferences";
import { AgentFaceView } from "./face";
import "./copilot.css";

/*
 * The person's agent (WA1; WSA-001, WSA-004, WSA-063, WSA-064): its name, persona and face, changed within the set
 * with a draw at random and a reset and never by an upload; each of its rules with the value in effect, who set it and
 * whether it is locked, and what is left for the person to choose, with the reason for what is not; and the notes of
 * its memory, which the person reads, corrects and clears.
 */


const ruleName = (key: string) => key.replace(/^copilot\./, "");
const reducedMotion = () => typeof matchMedia === "function" && matchMedia("(prefers-reduced-motion: reduce)").matches;

export function AgentProfile() {
  const t = useT();
  const { agent, error: unread } = useAgent();
  const [draft, setDraft] = useState<{ name: string; persona: AgentPersona; face: AgentFace }>();
  const identity = usePendingAction();
  const [status, setStatus] = useState("");
  const [error, setError] = useState("");
  const fail = (failure: unknown) => setError(failure instanceof Error ? failure.message : String(failure));
  useEffect(() => { if (agent && !draft) setDraft({ name: agent.name, persona: agent.persona, face: agent.face }); }, [agent, draft]);
  if (!agent || !draft) return <div className="cp-agent">{unread ? <p role="status">{unread}</p> : <LoadingBar label={t("copilot.loading")}/>}</div>;

  const save = async () => {
    setStatus(""); setError("");
    try {
      const saved = await changeAgent({ name: draft.name, persona: draft.persona, face: draft.face });
      setDraft({ name: saved.name, persona: saved.persona, face: saved.face });
      setStatus(t("copilot.agent.saved"));
    } catch (failure) { fail(failure); }
  };
  return <div className="cp-agent">
    <form className="cp-agent-identity" aria-label={t("copilot.agent.title")} onSubmit={(event) => { event.preventDefault(); void identity.run("save", save); }}>
      <div className="cp-agent-head">
        <AgentFaceView face={draft.face} seed={agent.id} size={96} label={agent.label} mood="happy" still={agent.state === "suspended" || reducedMotion()}/>
        <div>
          <h2 className="ag-name">{agent.label}</h2>
          {agent.state === "suspended" && <p className="cp-error" role="alert">{t("copilot.agent.suspended")}</p>}
          <p className="cp-intro">{t("copilot.agent.intro")}</p>
        </div>
      </div>
      <div className="cp-field">
        <label htmlFor="cp-agent-name">{t("copilot.agent.name")}</label>
        <input id="cp-agent-name" value={draft.name} maxLength={AGENT_NAME_MAX} required onChange={(event) => setDraft({ ...draft, name: event.target.value })}/>
      </div>
      <div className="cp-field">
        <label htmlFor="cp-agent-persona">{t("copilot.agent.persona")}</label>
        <SelectControl id="cp-agent-persona" value={draft.persona} onChange={(event) => setDraft({ ...draft, persona: event.target.value as AgentPersona })}>
          {agentPersonaIds.map((persona) => <option key={persona} value={persona}>{t(`copilot.persona.${persona}`)}</option>)}
        </SelectControl>
      </div>
      <FaceControls face={draft.face} first={agent.firstFace} onChange={face => setDraft({ ...draft, face })}/>
      {status && <p className="cp-outcome" role="status">{status}</p>}
      <div className="cp-profile-actions"><button type="submit" className="primary" {...identity.button("save")}>{t("copilot.agent.save")}</button></div>
    </form>
    {error && <p className="cp-error" role="alert">{error}</p>}
  </div>;
}

export function AgentPermissions() {
  return <AgentPolicy section="permissions"/>;
}

export function AgentPolicy({ section }: { section: "permissions" | "background" | "memory" }) {
  const t = useT();
  const { agent } = useAgent();
  const [filter, setFilter] = useState("");
  const [rules, setRules] = useState<AgentRule[]>();
  const [groups, setGroups] = useState<Map<string, string>>(new Map());
  const [error, setError] = useState("");
  const fail = (failure: unknown) => setError(failure instanceof Error ? failure.message : String(failure));
  const loadRules = () => callCapability<AgentRule[]>("copilot.policy.get").then(setRules, fail);
  useEffect(() => {
    void loadRules();
    // A group's rule names the group: its name, where the person may see the organization's groups.
    void callCapability<{ id: string; name: string }[]>("organization.group.list").then((found) => setGroups(new Map(found.map((group) => [group.id, group.name]))), () => undefined);
  }, []);
  const level = (rule: AgentRule) => rule.level === "group"
    ? t("copilot.rules.level.group", { groups: (rule.groups ?? []).map((id) => groups.get(id) ?? id).join(", ") })
    : t(`copilot.rules.level.${rule.level}`);
  const valueName = (value: string | boolean) => {
    if (value === "never" || value === "free") return t(`copilot.adminControls.ruling.${value}`);
    return t(`copilot.rules.value.${String(value)}`);
  };
  const choose = async (rule: AgentRule, value: string) => {
    setError("");
    const chosen = value === "" ? null : rule.options.includes("true") ? value === "true" : value;
    try {
      const changed = await callCapability<AgentRule>("copilot.policy.update", { key: rule.key, value: chosen, expectedVersion: rule.version });
      setRules(previous => previous?.map(entry => entry.key === rule.key ? changed : entry));
    } catch (failure) { fail(failure); }
  };
  const renderRule = (rule: AgentRule) => <div key={rule.key} className="cp-rule" role="group" aria-label={t(`copilot.rule.${ruleName(rule.key)}`)} data-rule={rule.key}>
    <label htmlFor={`cp-rule-${rule.key}`}>{t(`copilot.rule.${ruleName(rule.key)}`)}</label>
    <SelectControl id={`cp-rule-${rule.key}`} value={rule.own === undefined ? "" : String(rule.own)} disabled={Boolean(rule.locked)} onChange={(event) => void choose(rule, event.target.value)}>
      <option value="">{t("copilot.rules.useAbove", { value: valueName(rule.value) })}</option>
      {rule.choices.map((choice) => <option key={String(choice.value)} value={String(choice.value)} disabled={!choice.available} title={choice.reason}>
        {choice.available ? valueName(choice.value) : t("copilot.rules.notOffered", { value: valueName(choice.value), reason: choice.reason ?? "" })}</option>)}
    </SelectControl>
    <p className="cp-in-effect">
      {t("copilot.rules.inEffect", { value: valueName(rule.value), level: level(rule) })}
      {rule.locked && <span className="cp-source"><Lock size={14}/>{t("copilot.rules.locked", { reason: rule.locked.reason })}</span>}
      {rule.overridden && <span className="cp-source cp-overridden">{t("copilot.rules.overridden", { value: valueName(rule.own!) })}</span>}
    </p>
  </div>;

  const proactive = rules?.find(rule => rule.key === PROACTIVE_RULE);
  const memory = rules?.find(rule => rule.key === MEMORY_RULE);
  const query = filter.trim().toLowerCase();
  const permissions = rules?.filter(rule => {
    if (rule === memory || rule === proactive) return false;
    if (!query) return true;
    return [t(`copilot.rule.${ruleName(rule.key)}`), valueName(rule.value), level(rule)].some(text => text.toLowerCase().includes(query));
  });
  return <div className="cp-agent">
    {error && <p className="cp-error" role="alert">{error}</p>}
    {!rules && !error && <LoadingBar label={t("copilot.loading")}/>}
    {section === "background" && <>
      {agent && <p className="cp-intro">{t("copilot.work.preferencesLead", { name: agent.name })}</p>}
      {proactive && renderRule(proactive)}
      <WorkPreferences/>
    </>}
    {section === "permissions" && <>
      <ApprovalRule/>
      <section className="cp-rules" aria-label={t("copilot.rules.title")}>
        <h2>{t("copilot.rules.title")}</h2>
        <p className="cp-intro">{t("copilot.rules.intro")}</p>
        <TextField type="search" value={filter} onChange={event => setFilter(event.target.value)}
          aria-label={t("copilot.rules.filter")} placeholder={t("copilot.rules.filter")}
          onKeyDown={event => { if (event.key === "Escape") setFilter(""); }}/>
        {query && permissions?.length === 0 && <p role="status">{t("copilot.rules.noMatches")}</p>}
        {permissions?.map(renderRule)}
      </section>
    </>}
    {section === "memory" && rules && <>
      {memory && renderRule(memory)}
      <MemoryNotes memoryOff={memory?.value === false}/>
      <ReviewReferences key={String(memory?.value)}/>
      <KnowledgeContributions/>
      <PlaceMemoryPanel/>
    </>}
  </div>;
}

function MemoryNotes({ memoryOff }: { memoryOff: boolean }) {
  const t = useT();
  const [notes, setNotes] = useState<AgentNote[]>();
  const memory = usePendingAction();
  const [note, setNote] = useState("");
  const [error, setError] = useState("");
  const fail = (failure: unknown) => setError(failure instanceof Error ? failure.message : String(failure));
  const loadNotes = () => callCapability<AgentNote[]>("copilot.memory.list").then(setNotes, fail);
  useEffect(() => { void loadNotes(); }, []);
  const addNote = async () => {
    if (!note.trim()) return;
    try { await callCapability("copilot.memory.save", { text: note }); setNote(""); await loadNotes(); } catch (failure) { fail(failure); }
  };
  const followNote = async ({ id, text }: AgentNote) => {
    try { await callCapability("copilot.memory.save", { id, text }); await loadNotes(); } catch (failure) { fail(failure); }
  };
  const removeNote = async (id?: string) => {
    try { await callCapability("copilot.memory.remove", id ? { id } : {}); await loadNotes(); } catch (failure) { fail(failure); }
  };
  return <>
    <section className="cp-memory" aria-label={t("copilot.memory.title")}>
      <h2>{t("copilot.memory.title")}</h2>
      <p className="cp-intro">{memoryOff ? t("copilot.memory.off") : t("copilot.memory.intro")}</p>
      {notes && !notes.length && <p className="cp-in-effect">{t("copilot.memory.empty")}</p>}
      <ul>{notes?.map((entry) => <li key={entry.id}><span>{entry.text}{!entry.followed && <small>{t("copilot.memory.background")}</small>}</span>
        {!entry.followed && !memoryOff && <button type="button" className="secondary" {...memory.click("follow:" + entry.id, () => followNote(entry))}>{t("copilot.memory.follow")}</button>}
        <button type="button" className="secondary" {...memory.click("remove:" + entry.id, () => removeNote(entry.id))}>{t("copilot.memory.remove")}</button></li>)}</ul>
      {!memoryOff && <form onSubmit={(event) => { event.preventDefault(); void memory.run("add", addNote); }}>
        <label htmlFor="cp-memory-note">{t("copilot.memory.add")}</label>
        <input id="cp-memory-note" disabled={!!memory.pending} value={note} maxLength={AGENT_NOTE_MAX} placeholder={t("copilot.memory.placeholder")} onChange={(event) => setNote(event.target.value)}/>
        <button type="submit" className="secondary" {...memory.button("add", !note.trim())}>{t("copilot.memory.add")}</button>
      </form>}
      {Boolean(notes?.length) && <button type="button" className="secondary" {...memory.click("clear", () => removeNote())}>{t("copilot.memory.clear")}</button>}
    </section>
    {error && <p className="cp-error" role="alert">{error}</p>}
  </>;
}
