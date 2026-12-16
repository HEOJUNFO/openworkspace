import { useMemo, useState } from "react";
import type { FlowDocument } from "@open-workspace/automation-contracts";
import { insertTask } from "@open-workspace/automation-contracts/tree";
import { capabilityCatalog } from "@open-workspace/client-core/capabilities";
import { translateText, useT } from "@open-workspace/client-core/i18n";
import { errorText, Modal } from "@open-workspace/client-core/shell";
import { X } from "@open-workspace/client-core/ui/icons";
import { api, useLoaded } from "./api";
import { CapabilityPicker, useShortcuts } from "./CapabilityPicker";
import { describeFlow, taskFor, types, type Entry } from "./discovery";
import { emptyFlow, open } from "./Home";
import { actionDescription, availabilityHint } from "./labels";

export function CapabilityLibrary() {
  const t = useT();
  const loaded = useLoaded(() => Promise.all([api.functions(), api.starters()]), []);
  const [selected, setSelected] = useState<Entry>();
  return <main>
    <h1>{t("flows.catalog.title")}</h1>
    {loaded.error ? <p role="alert">{errorText(loaded.error)}</p> : !loaded.value ? <p role="status">{t("flows.loading")}</p> :
      <CapabilityPicker library functions={loaded.value[0]} starters={loaded.value[1]} onChoose={setSelected}/>}
    {selected && <Details key={selected.id} entry={selected} onClose={() => setSelected(undefined)}/>}
  </main>;
}

function Details({ entry, onClose }: { entry: Entry; onClose(): void }) {
  const t = useT();
  const { choice, label, hint, id, type } = entry;
  const fn = choice.kind === "call" ? choice.fn : undefined;
  const event = choice.kind === "event" ? choice.starter : undefined;
  const [busy, setBusy] = useState(false);
  const [problem, setProblem] = useState("");
  const recent = useShortcuts("recent");
  const access = useLoaded(async () => fn ? (await capabilityCatalog()).find(item => item.id === id)?.requires.scopes : undefined, [id]);
  const usage = useLoaded(async () => {
    const [flows, templates] = await Promise.all([api.flows(), api.discover()]);
    return { flows, templates: templates.templates };
  }, []);
  const related = useMemo(() => {
    const matches = (definition: FlowDocument) => {
      const summary = describeFlow(definition, t);
      if (fn) return summary.calls.has(id);
      if (event) return summary.events.has(id);
      return summary.controls.has(id);
    };
    return {
      flows: usage.value?.flows.filter(flow => matches(flow.definition)) ?? [],
      examples: usage.value?.templates.filter(template => template.definition && matches(template.definition)) ?? [],
    };
  }, [usage.value, t, id, fn, event]);
  const create = async () => {
    setBusy(true);
    try {
      let definition = emptyFlow(label);
      if (choice.kind === "event") definition.schedule = { on: { one: { with: { type: id } } } };
      else {
        const { name, task } = taskFor(definition, choice, t);
        definition = insertTask(definition, "/do", 0, name, task).document;
      }
      const flow = await api.create(definition, label);
      recent.update(id);
      open(`#/flows/f/${flow.id}`);
    } catch (error) { setProblem(errorText(error)); setBusy(false); }
  };
  return <Modal className="fl-io-modal fl-capability" labelledBy="fl-capability-title" onClose={onClose}>
    <div className="fl-add-head">
      <h2 id="fl-capability-title">{label}</h2>
      <button type="button" className="fl-icon-button" aria-label={t("flows.add.close")} onClick={onClose}><X size={20}/></button>
    </div>
    <div>{[entry.app, t(types[type]), fn && t(`flows.add.effect.${fn.effect}`)].filter(Boolean).join(" · ")}</div>
    <p>{fn ? actionDescription(fn) : event?.description ?? hint}</p>
    {fn && <div>{t("flows.catalog.access", { scopes: access.value?.join(", ") || t("flows.catalog.accessCheck") })}</div>}
    {Boolean(access.error) && <p role="alert">{errorText(access.error)}</p>}
    <details>
      <summary>{t("flows.panel.technicalDetails")}</summary>
      <code>{id}</code>
      {fn && <><h3>{t("flows.panel.inputs")}</h3><pre>{JSON.stringify(fn.input, null, 2)}</pre></>}
      {(event || fn) && <><h3>{t("flows.panel.availableOutputs")}</h3><pre>{JSON.stringify(event?.data ?? fn?.output, null, 2)}</pre></>}
    </details>
    {usage.error ? <p role="alert">{errorText(usage.error)}</p> : !usage.value ? <p role="status">{t("flows.loading")}</p> : <>
      {!!related.examples.length && <div><h3>{t("flows.catalog.examples")}</h3>
        <ul>{related.examples.map(template => <li key={template.id}>{translateText(`flows.template.${template.id}.name`, template.name)}</li>)}</ul>
      </div>}
      <div><h3>{t("flows.catalog.used", { count: related.flows.length })}</h3>
        {related.flows.map(flow => <a key={flow.id} href={`#/flows/f/${flow.id}`}>{flow.name}</a>)}
      </div>
    </>}
    {problem && <p role="alert">{problem}</p>}
    {fn && fn.availability.state !== "ready" && <p role="note">{availabilityHint(fn, t, hint)}</p>}
    <button type="button" className="fl-button" disabled={busy || fn && fn.availability.state !== "ready"} onClick={create}>{t("flows.catalog.create")}</button>
  </Modal>;
}
