import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import type { FlowDocument, FlowFinding, FlowFunction, FlowRunView, FlowStarter, FlowView } from "@open-workspace/automation-contracts";
import {
  insertTask, moveTask, readFlow, removeTask, replaceTask, requiresOrganizationReview, slotOf, taskAt, walk, type FlowNode, type Slot,
} from "@open-workspace/automation-contracts/tree";
import type { DataSyncSchemaView, NodeUpgradeNotice } from "@open-workspace/automation-contracts/data-sync";
import { needsPersonalActivation } from "@open-workspace/automation-contracts/chat";
import { INCOMING_WEBHOOK_STARTER_KEY } from "@open-workspace/automation-contracts/incoming-webhooks";
import { startsOnAgent } from "@open-workspace/automation-contracts/judgment";
import { useSession } from "@open-workspace/client-core/account";
import { useFormFactor } from "@open-workspace/client-core/form-factor";
import { CapabilityRefusal } from "@open-workspace/client-core/capabilities";
import { useLocale, useT } from "@open-workspace/client-core/i18n";
import { displayDateTime, formatWhen } from "@open-workspace/client-core/model";
import { errorText, Modal } from "@open-workspace/client-core/shell";
import { LoadingBar } from "@open-workspace/client-core/ui/LoadingBar";
import { IconButton } from "@open-workspace/client-core/ui/IconButton";
import { Menu, type MenuEntry } from "@open-workspace/client-core/ui/Menu";
import { SelectControl } from "@open-workspace/client-core/ui/Select";
import { ArrowLeft, CircleAlert, CircleCheck, Download, Ellipsis, FlaskConical, History, List, Maximize, ProgressActivity, Redo2, ShieldCheck, Trash2, Undo2, X, ZoomIn, ZoomOut } from "@open-workspace/client-core/ui/icons";
import { api, finished, useAutomationAdminPrivileges, useLoaded, usePolling } from "./api";
import { diagnostic, inputChoices, inputOption, inputText, type InputSchema } from "./labels";
import { driveLabel, driveTarget } from "./drive-fields";
import { CapabilityPicker } from "./CapabilityPicker";
import { suggestedSteps } from "./suggestions";
import { AiStepPicker } from "./AiStepPicker";
import { taskFor, type Choice } from "./discovery";
import { Chart, runPointer, STARTER, stepName, type Insertion } from "./Chart";
import { RunSummary, StepDetail, stepsByPointer } from "./Run";
import { OrganizationApprovals } from "./OrganizationApprovals";
import { Activity } from "./Home";
import { StepPanel } from "./StepPanel";
import { previewPath } from "./conditions";

/*
 * The flowchart editor (FLW-011, FLW-012, FLW-020 to FLW-022; decision 0034). The starter at the top, the steps below
 * it as cards drawn from the definition, a panel on the right for the selected card, the checks as they are fixed,
 * test runs and versions. Every change is saved as a new draft against the revision it was made from and checked
 * again; what runs changes only when a checked revision is turned on.
 */

type Side = "activity" | "step" | "checks" | "test" | "versions";

export function FlowEditor({ id, back, me }: { id: string; back: string; me?: string }) {
  const t = useT();
  const locale = useLocale();
  const principal = useSession()?.principal;
  const { canManageFlows } = useAutomationAdminPrivileges();
  const administrator = principal?.kind === "person" && !principal.via && canManageFlows;
  const [approvals, setApprovals] = useState(false);
  const [exporting, setExporting] = useState(false);
  const loaded = useLoaded(() => Promise.all([api.flow(id), api.functions(), api.starters()]), [id]);
  const [flow, setFlow] = useState<FlowView>();
  const [definition, setDefinition] = useState<FlowDocument>();
  const [reported, setFindings] = useState<FlowFinding[]>();
  const [status, setStatus] = useState<"saved" | "saving" | "checking" | "failed">("saved");
  const [problem, setProblem] = useState("");
  const [selected, setSelected] = useState<string>(STARTER);
  const [side, setSide] = useState<Side>("step");
  const [adding, setAdding] = useState<Insertion>();
  const [zoom, setZoom] = useState(100);
  const [name, setName] = useState("");
  const [runId, setRunId] = useState<string>();
  const revision = useRef(0);
  const generation = useRef(0);
  const [verified, setVerified] = useState<number>();
  const queue = useRef(Promise.resolve());
  const canvas = useRef<HTMLDivElement>(null);
  const drawn = useRef(false);
  const history = useRef<{ undo: FlowDocument[]; redo: FlowDocument[] }>({ undo: [], redo: [] });
  const insertionButton = useRef<HTMLElement | null>(null);

  const functions = useMemo(() => new Map((loaded.value?.[1] ?? []).map((fn) => [fn.name, fn])), [loaded.value]);
  const test = useLoaded(() => runId ? api.getRun(runId) : Promise.resolve(undefined as FlowRunView | undefined), [runId]);
  usePolling(Boolean(test.value && !finished(test.value.state) && test.value.state !== "waiting"), test.reload);
  const starters = loaded.value?.[2] ?? [];
  const hasSchemaDrift = Boolean(flow?.paused?.reason?.includes("paused_schema_drift"));
  const schemas = useLoaded(() => hasSchemaDrift ? api.dataSyncSchemas(id).then((r) => r.schemas, () => [] as DataSyncSchemaView[]) : Promise.resolve([] as DataSyncSchemaView[]), [id, hasSchemaDrift]);
  const [acknowledging, setAcknowledging] = useState(false);

  const upgradeNodeVersion = (notice: NodeUpgradeNotice) => {
    if (!definition) return;
    const found = taskAt(definition, notice.pointer);
    if (!found) return;
    const currentWith = ((found.task as { with?: Record<string, unknown> }).with ?? {});
    const nextTask = { ...found.task, with: { ...currentWith, nodeVersion: notice.latestVersion } } as Parameters<typeof replaceTask>[2];
    change(replaceTask(definition, notice.pointer, nextTask));
  };

  const acceptSchemaDrift = async (stepKey: string) => {
    setAcknowledging(true);
    setProblem("");
    try {
      await api.acknowledgeSchemaDrift({ flowId: id, stepKey, resume: true });
      const refreshed = await api.flow(id);
      setFlow(refreshed);
      await schemas.reload();
    } catch (error) {
      setProblem(errorText(error));
    } finally {
      setAcknowledging(false);
    }
  };

  const check = useCallback(async (at: number, edit: number) => {
    if (generation.current !== edit) return;
    setStatus("checking");
    const started = performance.now();
    try {
      const { findings: found } = await api.verify(id, at);
      if (generation.current === edit && revision.current === at) { setFindings(found); setVerified(edit); setStatus("saved"); }
      performance.measure("ow-flows-verify", { start: started, end: performance.now() });
    } catch (error) {
      if (generation.current === edit) { setStatus("failed"); setProblem(errorText(error)); }
    }
  }, [id]);

  useEffect(() => {
    const [view] = loaded.value ?? [];
    if (!view || drawn.current) return;
    drawn.current = true;
    performance.mark("ow-flows-chart-start");
    setFlow(view); setDefinition(view.definition); setName(view.name);
    revision.current = view.draftRevision;
    void check(view.draftRevision, generation.current);
  }, [loaded.value, check]);
  useEffect(() => {
    if (!definition || !performance.getEntriesByName("ow-flows-chart-start").length || performance.getEntriesByName("ow-flows-chart").length) return;
    // How long the chart took to draw, from the definition to the cards on the screen (FLW-050).
    requestAnimationFrame(() => performance.measure("ow-flows-chart", "ow-flows-chart-start"));
  }, [definition]);

  /** Keeps a change as a draft against the revision it was made from, then checks the new revision. */
  const save = (next: FlowDocument) => {
    const edit = ++generation.current;
    setRunId(undefined);
    setDefinition(next);
    setFindings(undefined);
    setStatus("saving");
    queue.current = queue.current.then(async () => {
      try {
        const saved = await api.save(id, revision.current, next);
        revision.current = saved.draftRevision;
        setFlow(saved);
        if (generation.current === edit) setProblem("");
        await check(saved.draftRevision, edit);
      } catch (error) {
        if (generation.current !== edit) return;
        setStatus("failed");
        setProblem(error instanceof CapabilityRefusal && error.code === "conflict" ? t("flows.editor.changedElsewhere") : errorText(error));
      }
    });
  };

  if (loaded.error) return <div className="fl-editor"><p className="fl-error" role="alert">{errorText(loaded.error)}</p><a className="fl-text-button" href={back}>{t("flows.editor.back")}</a></div>;
  if (!flow || !definition) return <div className="fl-editor"><LoadingBar label={t("flows.loading")}/></div>;
  const editable = Boolean(flow.canEdit);
  const nodes = readFlow(definition);
  const all = [...walk(nodes)];
  const node = all.find((each) => each.pointer === selected);
  const organizationReview = requiresOrganizationReview(definition);
  const findings = reported?.map((finding) => {
    if (finding.code === "business_scope") return { ...finding, message: t("flows.checks.businessScope"), fix: t("flows.checks.restoreScope") };
    if (finding.code === "no_steps") return { ...finding, message: t("flows.checks.noSteps"), fix: t("flows.checks.addStep") };
    if (finding.code === "condition_incomplete") return { ...finding, message: t("flows.condition.incomplete"), fix: t("flows.condition.complete") };
    if (finding.code === "expression_invalid" || finding.code === "variable_unavailable") {
      const message = diagnostic(finding.code === "expression_invalid" ? "flows.checks.expression" : "flows.checks.unavailableVariable", finding.message, t);
      return { ...finding, message, fix: diagnostic("flows.checks.reselectVariable", finding.fix, t) };
    }
    if (finding.code === "skills_unavailable") return { ...finding, message: t("flows.skills.unavailable"), fix: t("flows.skills.remove") };
    if (finding.code === "skill_off") {
      const step = all.find(each => each.pointer === finding.pointer?.split("/with/")[0]);
      const message = step && finding.skillName
        ? t("flows.skills.checkNamed", { step: step.name, name: finding.skillName })
        : t("flows.skills.checkMissing");
      return { ...finding, message, fix: t("flows.skills.reselect") };
    }
    if (finding.code === "acts_outside" || finding.code === "cannot_undo") {
      const step = all.find(each => each.pointer === finding.pointer);
      if (step?.kind !== "call") return finding;
      const action = stepName(step.function, t);
      const message = t(finding.code === "acts_outside" ? "flows.checks.external" : "flows.checks.destructive", { action });
      return { ...finding, message, fix: t("flows.checks.testConfirm") };
    }
    if (!finding.pointer || !["input_missing", "input_invalid", "input_unknown", "type_mismatch"].includes(finding.code)) return finding;
    const [pointer, key] = finding.pointer.split("/with/");
    const step = all.find(each => each.pointer === pointer);
    if (!key || step?.kind !== "call") return finding;
    const [capability] = step.function.split(":");
    const path = `${capability}.${key}`;
    const target = driveTarget(capability, key);
    const field = target ? driveLabel(target, key, t) : inputText(path, "label", key);
    const action = stepName(step.function, t);
    if (finding.code === "input_unknown") {
      return { ...finding, message: t("flows.checks.unknownInput", { action, field: key }), fix: t("flows.checks.removeInput", { field: key }) };
    }
    if (finding.code === "type_mismatch") {
      return { ...finding, message: t("flows.checks.inputMismatch", { field }), fix: t("flows.checks.changeVariable") };
    }
    if (finding.code === "input_invalid") {
      const properties = functions.get(step.function)?.input.properties as Record<string, InputSchema> | undefined;
      const choices = inputChoices(properties?.[key])?.map(option => inputOption(path, option, t));
      const fix = choices && choices.length <= 10
        ? t("flows.checks.choiceInput", { field, choices: choices.join(" · ") })
        : t("flows.checks.changeInput", { field });
      return { ...finding, message: t("flows.checks.invalidInput", { field }), fix };
    }
    return { ...finding, message: t("flows.checks.missingInput", { action, field }), fix: target ? t("flows.drive.fix") : t("flows.checks.fillInput", { field }) };
  });
  const errors = (findings ?? []).filter((finding) => finding.severity === "error");

  const change = (next: FlowDocument) => {
    history.current.undo.push(definition);
    history.current.redo = [];
    save(next);
  };
  const restore = (direction: "undo" | "redo") => {
    if (!editable) return;
    const previous = history.current[direction].pop();
    if (!previous) return;
    history.current[direction === "undo" ? "redo" : "undo"].push(definition);
    setSelected(STARTER);
    setSide("step");
    setAdding(undefined);
    save(previous);
  };
  const showSide = (next: Side) => { setAdding(undefined); setSide(next); };
  const openPicker = (insertion: Insertion, trigger: HTMLButtonElement) => {
    insertionButton.current = trigger;
    setAdding(insertion);
  };
  const closePicker = () => {
    setAdding(undefined);
    const button = insertionButton.current;
    requestAnimationFrame(() => button?.focus());
  };

  const reveal = (pointer: string) => {
    setSelected(pointer);
    showSide("step");
    requestAnimationFrame(() => {
      const card = canvas.current?.querySelector<HTMLElement>('.fl-card-main[aria-pressed="true"]');
      card?.focus({ preventScroll: true });
      card?.closest(".fl-card")?.scrollIntoView({ block: "nearest", inline: "nearest" });
    });
  };
  const choose = (choice: Choice) => {
    if (!adding) return;
    const { name, task } = taskFor(definition, choice, t);
    const inserted = insertTask(definition, adding.slot.sequence, adding.slot.index, name, task);
    change(inserted.document);
    reveal(inserted.pointer);
  };
  const move = (pointer: string, slot: Slot) => {
    const moved = moveTask(definition, pointer, slot.sequence, slot.index);
    if (moved.document === definition) return;
    change(moved.document);
    reveal(moved.pointer);
  };
  const remove = (pointer: string) => {
    change(removeTask(definition, pointer));
    setSelected(STARTER);
    showSide("step");
  };
  const shift = (pointer: string, offset: -1 | 1) => {
    const slot = slotOf(pointer);
    const target = slot.index + (offset > 0 ? 2 : -1);
    if (target < 0) return;
    move(pointer, { sequence: slot.sequence, index: target });
  };
  const canRun = status === "saved" && verified === generation.current && errors.length === 0;
  const turn = async () => {
    if (!flow.enabled && !canRun) return;
    if (!flow.enabled && (organizationReview || flow.service)) { if (administrator) setApprovals(true); return; }
    const edit = generation.current;
    const at = revision.current;
    setProblem("");
    try {
      const next = flow.enabled ? await api.turnOff(id) : await api.turnOn(id, at);
      setFlow(next);
    } catch (error) {
      setProblem(errorText(error));
      if (!flow.enabled) await check(at, edit);
      setSide("checks");
    }
  };
  const rename = async () => {
    if (!name.trim() || name === flow.name) { setName(flow.name); return; }
    try { await api.rename(id, name.trim()); setFlow((current) => current && { ...current, name: name.trim() }); } catch (error) { setProblem(errorText(error)); setName(flow.name); }
  };
  const changeZoom = (step: number) => setZoom(value => Math.max(30, Math.min(150, value + step)));
  const fit = () => {
    const box = canvas.current;
    const layer = box?.querySelector<HTMLElement>(".fl-zoomed");
    const chart = layer?.querySelector<HTMLElement>(".fl-root");
    if (!box || !layer || !chart) return;
    const width = box.clientWidth - 32;
    const height = box.clientHeight - 32;
    const scale = Math.min(1, width / (chart.scrollWidth || 1), height / (chart.scrollHeight || 1));
    // A narrow canvas can need a smaller overview than the manual zoom controls allow.
    setZoom(Math.max(1, Math.floor(scale * 100)));
    const center = (layer.offsetWidth - box.clientWidth) / 2;
    box.scrollTo({ top: 0, left: getComputedStyle(box).direction === "rtl" ? -center : center });
  };
  const statusText = status === "saving" ? t("flows.editor.saving") : status === "checking" ? t("flows.editor.checking") : status === "failed" ? t("flows.editor.notSaved")
    : errors.length ? t("flows.editor.problems", { count: errors.length }) : t("flows.editor.checksPass");
  const invalid = status === "failed" || errors.length > 0;
  const StatusIcon = invalid ? CircleAlert : status === "saved" ? CircleCheck : ProgressActivity;
  const actions: MenuEntry[] = [
    { id: "versions", label: t("flows.editor.versions"), icon: History, onSelect: () => showSide("versions") },
    { id: "export", label: t("flows.export.button"), icon: Download, onSelect: () => setExporting(true) },
  ];
  if (administrator && editable && (flow.enabled ? flow.service : !organizationReview && !needsPersonalActivation(definition))) {
    actions.push({ id: "organization", label: t("flows.orgApprovals.organization"), icon: ShieldCheck,
      disabled: !flow.enabled && !canRun, onSelect: () => setApprovals(true) });
  }
  if (editable) {
    actions.push({ id: "beforeTrash", separator: true }, {
      id: "trash", label: t("flows.editor.trash"), icon: Trash2, danger: true,
      onSelect: () => api.remove(id).then(() => { location.hash = "#/flows/mine"; }, (error: unknown) => setProblem(errorText(error))),
    });
  }

  return <div className="fl-editor" onKeyDown={(event) => {
    if (!editable || (!event.metaKey && !event.ctrlKey) || event.altKey || event.nativeEvent.isComposing ||
      (event.target instanceof HTMLElement && event.target.closest("input, textarea, select, [contenteditable=true]"))) return;
    const key = event.key.toLowerCase();
    if (key === "z" || key === "y") {
      event.preventDefault();
      restore(key === "y" || event.shiftKey ? "redo" : "undo");
    }
  }}>
    {problem && <p className="fl-error" role="alert">{problem}</p>}
    {flow.newerVersionAvailable && flow.nodeUpgrades && flow.nodeUpgrades.length > 0 && <div className="fl-ds-banner" role="status">
      <div className="fl-ds-banner-list">
        {flow.nodeUpgrades.map((notice) => <div key={`${notice.pointer}:${notice.nodeId}`} className="fl-ds-banner-row">
          <span>{t("flows.datasync.newerVersionBanner", { name: notice.nodeName, pinned: String(notice.pinnedVersion), latest: String(notice.latestVersion) })}</span>
          {editable && <button type="button" className="fl-button" onClick={() => upgradeNodeVersion(notice)}>{t("flows.datasync.upgradeVersion", { latest: String(notice.latestVersion) })}</button>}
        </div>)}
      </div>
    </div>}
    {hasSchemaDrift && <div className="fl-ds-banner fl-ds-banner-drift" role="alert">
      <div className="fl-ds-banner-list">
        <strong>{t("flows.datasync.schemaDriftTitle")}</strong>
        {(schemas.value ?? []).filter((entry) => entry.drift).map((entry) => <div key={entry.stepKey} className="fl-ds-banner-row">
          <span>
            {entry.drift!.missing.length > 0 && `${t("flows.datasync.driftMissing", { cols: entry.drift!.missing.join(", ") })} `}
            {entry.drift!.added.length > 0 && `${t("flows.datasync.driftAdded", { cols: entry.drift!.added.join(", ") })} `}
            {entry.drift!.typeChanges.length > 0 && t("flows.datasync.driftTypes", { cols: entry.drift!.typeChanges.map((c) => `${c.column}: ${c.expected}→${c.actual}`).join(", ") })}
          </span>
          {editable && <button type="button" className="fl-button primary" disabled={acknowledging} onClick={() => void acceptSchemaDrift(entry.stepKey)}>
            {t("flows.datasync.acceptSchemaResume")}
          </button>}
        </div>)}
        {(schemas.value ?? []).filter((entry) => entry.drift).length === 0 && <span>{flow.paused?.reason}</span>}
      </div>
    </div>}
    {!editable && <p className="fl-note" role="note">{t("flows.editor.readOnly", { name: flow.owner.name })}
      <button type="button" className="fl-text-button" onClick={() => api.create(definition, t("flows.editor.copyName", { name: flow.name })).then((copy) => { location.hash = `#/flows/f/${copy.id}`; }, (error: unknown) => setProblem(errorText(error)))}>{t("flows.editor.copy")}</button></p>}
    <div className="fl-editor-body">
      <div className="fl-editor-work">
        <header className="fl-editor-bar">
          <a className="fl-back" href={back} aria-label={t("flows.editor.back")} title={t("flows.editor.back")}><ArrowLeft size={20}/></a>
          <input className="fl-name" aria-label={t("flows.editor.name")} value={name} readOnly={!editable} onChange={(event) => setName(event.target.value)} onBlur={rename}
            onKeyDown={(event) => { if (event.key === "Enter") event.currentTarget.blur(); }}/>
          {flow.paused && <span className="fl-paused" role="note">{t("flows.editor.paused", { reason: flow.paused.reason })}</span>}
          <div className="fl-edit-tools" role="group" aria-label={t("flows.editor.tools")}>
            <IconButton icon={Undo2} label={t("flows.editor.undo")} disabled={!editable || !history.current.undo.length} onClick={() => restore("undo")}/>
            <IconButton icon={Redo2} label={t("flows.editor.redo")} disabled={!editable || !history.current.redo.length} onClick={() => restore("redo")}/>
            <span role="separator" aria-orientation="vertical"/>
            <span className={`fl-status ${invalid ? "invalid" : ""}`} role="status">
              <button type="button" className="fl-tab" title={t("flows.editor.checks")} aria-pressed={!adding && side === "checks"}
                disabled={status !== "saved"} onClick={() => showSide("checks")}><StatusIcon size={18} aria-hidden/>{statusText}</button>
            </span>
            <button type="button" className="fl-tab" aria-pressed={!adding && side === "activity"} onClick={() => showSide("activity")}>
              <List size={18} aria-hidden/>{t("flows.editor.side.activity")}
            </button>
            <Menu trigger={<Ellipsis size={20} aria-hidden/>} triggerClassName="fl-icon-button" triggerLabel={t("flows.editor.more")} entries={actions}/>
          </div>
        </header>
        <div className="fl-canvas" ref={canvas}>
          <div className="fl-zoomed" style={zoom === 100 ? undefined : { transform: `scale(${zoom / 100})` }}>
            <Chart definition={definition} functions={functions} starters={starters} findings={findings} inserting={adding?.slot} selected={side === "test" || side === "step" ? selected : undefined}
              onSelect={(pointer) => { setSelected(pointer); if (side !== "test") showSide("step"); }}
              onRemove={editable && side !== "test" ? remove : undefined} onInsert={editable && side !== "test" ? openPicker : undefined} onMove={editable && side !== "test" ? (pointer, slot) => move(pointer, slot) : undefined}
              steps={side === "test" && test.value ? stepsByPointer(test.value) : undefined} ended={Boolean(test.value && finished(test.value.state))}/>
          </div>
        </div>
        <div className="fl-canvas-tools">
          <div className="fl-zoom" role="toolbar" aria-label={t("flows.editor.zoom")}>
            <IconButton icon={ZoomOut} label={t("flows.editor.zoomOut")} disabled={zoom <= 30} onClick={() => changeZoom(-10)}/>
            <span className="fl-zoom-value" aria-live="polite">{zoom}%</span>
            <IconButton icon={ZoomIn} label={t("flows.editor.zoomIn")} disabled={zoom >= 150} onClick={() => changeZoom(10)}/>
            <span role="separator" aria-orientation="vertical"/>
            <IconButton icon={Maximize} label={t("flows.editor.fit")} onClick={fit}/>
          </div>
          <div className="fl-run-controls">
            <button type="button" className={`fl-tab ${side === "test" ? "on" : ""}`} disabled={!editable} onClick={() => showSide(side === "test" ? "step" : "test")}><FlaskConical size={18}/>{t("flows.editor.test")}</button>
            <button type="button" role="switch" aria-checked={flow.enabled} className="fl-button primary" disabled={!editable || ((organizationReview || flow.service) && !administrator) || (!flow.enabled && !canRun)} onClick={turn}>
              {flow.enabled ? t("flows.editor.turnOff") : t("flows.editor.turnOn")}</button>
          </div>
        </div>
      </div>
      <aside key={adding ? "add" : side === "step" ? selected : side} className="fl-side" aria-label={t(adding ? "flows.add.title" : `flows.editor.side.${side}`)}>
        {adding ? <AddStep definition={definition} insertion={adding} functions={functions} starters={starters}
          onClose={closePicker} onChoose={choose}/> : <>
          {side === "step" && <StepPanel file={id} definition={definition} node={node} selected={selected} functions={functions} starters={starters} findings={findings ?? []} editable={editable} activeSchedule={flow.enabled ? flow.schedule : undefined}
            onChange={change} onRemove={remove} onMove={shift} onPlace={move}/>}
          {side === "step" && selected === STARTER && startsOnAgent(definition) && <Judgments id={id} locale={locale}/>}
          {side === "activity" && <div className="fl-panel"><h2>{t("flows.editor.side.activity")}</h2><Activity compact onlyFlow={id}/></div>}
          {side === "checks" && <Checks findings={findings} nodes={all} onPick={reveal}/>}
          {side === "versions" && <Versions id={id} flow={flow} revision={revision.current} locale={locale}/>}
          {side === "test" && <TestRun flow={flow} definition={definition} first={nodes[0]} revision={revision.current} starters={starters} run={test.value} reload={() => void test.reload()}
            onRun={(started) => { setRunId(started); setSelected(STARTER); }} selected={selected} node={node} me={me} canRun={canRun}/>}
        </>}
      </aside>
    </div>
    {administrator && editable && approvals && <OrganizationApprovals flow={flow} revision={revision.current} onChange={setFlow} onClose={() => setApprovals(false)}/>}
    {exporting && <ExportModal id={id} revision={revision.current} name={flow.name} onClose={() => setExporting(false)}/>}
  </div>;
}

/** Exports the current draft revision as an Open Workflow DSL 1.0 YAML or JSON document (FLW-015, FLW-BP-001). */
function ExportModal({ id, revision, name, onClose }: { id: string; revision: number; name: string; onClose(): void }) {
  const t = useT();
  const [format, setFormat] = useState<"yaml" | "json">("yaml");
  const [copied, setCopied] = useState(false);
  const exported = useLoaded(() => api.exportFlow(id, format, revision), [id, format, revision]);
  const copy = async () => {
    if (!exported.value) return;
    await navigator.clipboard?.writeText(exported.value.content).catch(() => undefined);
    setCopied(true);
    setTimeout(() => setCopied(false), 2000);
  };
  const download = () => {
    if (!exported.value) return;
    const blob = new Blob([exported.value.content], { type: exported.value.mediaType });
    const url = URL.createObjectURL(blob);
    const link = document.createElement("a");
    const slug = name.toLowerCase().replace(/[^a-z0-9]+/g, "-").replace(/^-|-$/g, "") || "flow";
    link.href = url;
    link.download = `${slug}.${format}`;
    link.click();
    URL.revokeObjectURL(url);
  };
  return <Modal className="fl-io-modal" labelledBy="fl-export-title" onClose={onClose}>
    <div className="fl-add-head">
      <h2 id="fl-export-title">{t("flows.export.title")}</h2>
      <button type="button" className="fl-icon-button" aria-label={t("flows.add.close")} onClick={onClose}><X size={20}/></button>
    </div>
    <p className="fl-panel-lead">{t("flows.export.lead")}</p>
    <div className="fl-io-formats" role="group" aria-label={t("flows.export.format")}>
      <button type="button" className={`fl-button ${format === "yaml" ? "primary" : ""}`} onClick={() => setFormat("yaml")}>{t("flows.export.yaml")}</button>
      <button type="button" className={`fl-button ${format === "json" ? "primary" : ""}`} onClick={() => setFormat("json")}>{t("flows.export.json")}</button>
    </div>
    {Boolean(exported.error) && <p className="fl-error" role="alert">{errorText(exported.error)}</p>}
    {!exported.value && !exported.error && <LoadingBar label={t("flows.loading")}/>}
    {exported.value && <textarea className="fl-io-code" aria-label={t("flows.export.content")} readOnly rows={14} value={exported.value.content}/>}
    <div className="fl-describe-actions">
      <button type="button" className="fl-button" onClick={onClose}>{t("flows.cancel")}</button>
      <button type="button" className="fl-button" disabled={!exported.value} onClick={copy}>{copied ? t("flows.export.copied") : t("flows.export.copy")}</button>
      <button type="button" className="fl-button primary" disabled={!exported.value} onClick={download}><Download size={16}/>{t("flows.export.download")}</button>
    </div>
  </Modal>;
}

/** What the owner's agent decided each time it was asked, with its reasons and the run it started (WA4, WSA-027). */
function Judgments({ id, locale }: { id: string; locale: string }) {
  const t = useT();
  const judged = useLoaded(() => api.judgments(id), [id]);
  return <section className="fl-panel-form fl-judgments" aria-labelledby={`${id}-judgments`}>
    <h2 id={`${id}-judgments`}>{t("flows.judgments.title")}</h2>
    {!judged.value?.length && <p className="fl-panel-lead" role="status">{t("flows.judgments.none")}</p>}
    {Boolean(judged.value?.length) && <ol className="fl-judgment-list">
      {judged.value!.map((entry) => <li key={entry.id} className="fl-judgment" data-decision={entry.decision}>
        <span className="fl-judgment-head"><strong>{t(`flows.judgments.decision.${entry.decision}`)}</strong> · {formatWhen(entry.at, locale)}</span>
        {entry.reasons && <span className="fl-field-hint">{entry.reasons}</span>}
        {entry.startAt !== undefined && <span className="fl-field-hint">{t("flows.judgments.startAt", { at: formatWhen(entry.startAt, locale) })}</span>}
        {entry.sources.length > 0 && <span className="fl-field-hint">{t("flows.judgments.sources", { count: entry.sources.length })}</span>}
      </li>)}
    </ol>}
  </section>;
}

/** The checks, each naming its card and how to fix it (FLW-020). */
function Checks({ findings, nodes, onPick }: { findings?: FlowFinding[]; nodes: FlowNode[]; onPick(pointer: string): void }) {
  const t = useT();
  if (!findings) return <p className="fl-panel-empty" role="status">{t("flows.editor.checking")}</p>;
  if (!findings.length) return <div className="fl-panel-form"><h2>{t("flows.editor.checks")}</h2><p className="fl-panel-lead">{t("flows.checks.none")}</p></div>;
  const cardOf = (pointer?: string) => pointer ? [...nodes].sort((left, right) => right.pointer.length - left.pointer.length).find((node) => pointer === node.pointer || pointer.startsWith(`${node.pointer}/`)) : undefined;
  return <div className="fl-panel-form">
    <h2>{t("flows.editor.checks")}</h2>
    <ul className="fl-findings">
      {findings.map((finding, index) => {
        const card = cardOf(finding.pointer);
        return <li key={index} className={finding.severity}>
          <span className="fl-finding-kind">{t(`flows.checks.${finding.severity}`)}</span>
          <p>{finding.message}</p><p className="fl-field-hint">{finding.fix}</p>
          {(card || finding.pointer?.startsWith("/schedule") || finding.pointer?.startsWith(`/document/metadata/${INCOMING_WEBHOOK_STARTER_KEY}`) || finding.pointer === "/input" || finding.pointer?.startsWith("/input/")) && <button type="button" className="fl-text-button" onClick={() => onPick(card?.pointer ?? STARTER)}>{t("flows.checks.goTo", { name: card?.name ?? t("flows.chart.starter") })}</button>}
        </li>;
      })}
    </ul>
  </div>;
}

function Versions({ id, flow, revision, locale }: { id: string; flow: FlowView; revision: number; locale: string }) {
  const t = useT();
  const versions = useLoaded(() => api.revisions(id), [id, revision, flow.enabled, flow.activeRevision]);
  return <div className="fl-panel-form">
    <h2>{t("flows.editor.versions")}</h2>
    <p className="fl-panel-lead">{t("flows.versions.lead")}</p>
    <ul className="fl-versions">
      {(versions.value ?? []).map((entry) => <li key={entry.revision} className={entry.active ? "active" : ""}>
        <span>{formatWhen(entry.savedAt, locale)}</span>
        {entry.by && <span>{entry.by.name}</span>}
        {entry.active && <span className="fl-badge done">{t("flows.versions.runs")}</span>}
        {entry.revision === revision && <span className="fl-badge">{t("flows.versions.draft")}</span>}
        {entry.verified && !entry.active && <span className="fl-badge">{t("flows.versions.verified")}</span>}
      </li>)}
    </ul>
  </div>;
}

/** Chooses what is added at a + point: a Check if, a loop, a wait, a failure path, an approval, or any step a module offers to flows. */
function AddStep({ definition, insertion, functions, starters, onClose, onChoose }: {
  definition: FlowDocument; insertion: Insertion; functions: Map<string, FlowFunction>; starters: FlowStarter[]; onClose(): void;
  onChoose(choice: Choice): void;
}) {
  const t = useT();
  const available = useLoaded(api.suggestionAvailability, []);
  const { slot, path, detail } = insertion;
  const phone = useFormFactor() === "mobile";
  const search = useRef<HTMLInputElement>(null);
  const close = useRef<HTMLButtonElement>(null);
  const [ask, setAsk] = useState(false);
  useEffect(() => {
    if (!ask && !phone) search.current?.focus();
  }, [ask, phone, slot]);
  const choices = useMemo(() => [...functions.values()], [functions]);
  const suggestions = useMemo(() => suggestedSteps(definition, slot, functions, starters, t), [definition, slot, functions, starters, t]);
  const content = <>
    <div className="fl-add-head">
      <h2 id="fl-add-title">{t("flows.add.title")}</h2>
      {available.value?.state === "ready" && <button type="button" className="fl-text-button" aria-pressed={ask} onClick={() => setAsk(!ask)}>
        {t(ask ? "flows.suggest.browse" : "flows.suggest.ask")}
      </button>}
      <button ref={close} type="button" className="fl-icon-button" aria-label={t("flows.add.close")} onClick={onClose}><X size={20}/></button>
    </div>
    {path.length > 0 && <div className="fl-insertion" aria-live="polite">
      <strong>{path.join(" › ")}</strong>{detail && <span>{detail}</span>}
    </div>}
    {ask ? <AiStepPicker key={`${slot.sequence}#${slot.index}`} definition={definition} slot={slot} functions={functions} starters={starters} choices={choices} onChoose={onChoose}
      fallback={suggestions}/> : <CapabilityPicker searchRef={search} compact={phone} functions={choices} suggestions={suggestions}
      onChoose={({ choice }) => { if (choice.kind !== "event") onChoose(choice); }}/>}
  </>;
  if (phone) return <Modal className="fl-add fl-add-sheet" labelledBy="fl-add-title" focus={close} onClose={onClose}>{content}</Modal>;
  return <div className="fl-add" role="dialog" aria-labelledby="fl-add-title" onKeyDown={event => {
    if (event.key === "Escape" && !event.defaultPrevented && !event.nativeEvent.isComposing) { event.stopPropagation(); onClose(); }
  }}>{content}</div>;
}

/** A test run of the draft on chosen input, watched card by card on the chart (FLW-021). */
function TestRun({ flow, definition, first, revision, starters, run, reload, onRun, selected, node, me, canRun }: {
  first?: FlowNode; node?: FlowNode;
  flow: FlowView; definition: FlowDocument; revision: number; starters: FlowStarter[]; run?: FlowRunView; reload(): void;
  onRun(id?: string): void; selected: string; me?: string; canRun: boolean;
}) {
  const t = useT();
  const type = (definition.schedule as { on?: { one?: { with?: { type?: string } } } } | undefined)?.on?.one?.with?.type;
  const events = useLoaded(signal => type ? api.recentEvents(type, signal) : Promise.resolve([]), [type]);
  const [picked, setPicked] = useState<string>("");
  const [values, setValues] = useState<Record<string, string>>({});
  const changeValue = (key: string, value: string) => {
    setValues({ ...values, [key]: value });
    if (run && finished(run.state)) onRun(undefined);
  };
  const [problem, setProblem] = useState("");
  const schema = definition.input?.schema?.document as { properties?: Record<string, { type?: string; title?: string }>; required?: string[] } | undefined;
  const manual = Object.fromEntries(Object.entries(values).filter(([, value]) => value !== "").map(([key, value]) => {
    const kind = schema?.properties?.[key]?.type;
    if (kind === "number" || kind === "integer") return [key, Number(value)];
    if (kind === "boolean") return [key, value === "true"];
    return [key, value];
  }));
  const predicted = !run && canRun && !definition.schedule && Object.keys(manual).length ? previewPath(first, manual) : undefined;
  const start = async () => {
    setProblem("");
    let input: unknown = manual;
    if (type) {
      const event = (events.value ?? []).find((entry) => entry.id === picked);
      const data = starters.find((entry) => entry.type === type)?.data as { properties?: Record<string, { type?: string }> } | undefined;
      input = [event ?? { id: "sample", type, subject: "sample", data: Object.fromEntries(Object.entries(data?.properties ?? {}).map(([key, value]) => [key, value.type === "number" || value.type === "integer" ? 1 : value.type === "boolean" ? true : `sample ${key}`])) }];
    }
    try { onRun((await api.run({ id: flow.id, mode: "test", revision, input })).run); } catch (error) { setProblem(errorText(error)); }
  };
  const mine = Boolean(me && run?.actor?.id === me);
  const recorded = node ? runPointer(node) : selected;
  const reached = run && selected !== STARTER && run.steps.some((step) => step.pointer === recorded) ? recorded
    : run?.steps.find((step) => step.state === "waiting" || step.state === "failed")?.pointer;
  return <div className="fl-panel-form fl-test">
    <h2>{t("flows.test.title")}</h2>
    <p className="fl-panel-lead">{t("flows.test.lead")}</p>
    {type ? <fieldset className="fl-test-input">
      <legend>{t("flows.test.event")}</legend>
      <label className="fl-radio"><input type="radio" name="fl-event" checked={picked === ""} onChange={() => setPicked("")}/>{t("flows.test.sample")}</label>
      {(events.value ?? []).map((event) => <label key={event.id} className="fl-radio"><input type="radio" name="fl-event" checked={picked === event.id} onChange={() => setPicked(event.id)}/>
        {String(event.data.subject ?? event.data.name ?? event.subject ?? event.id)} · {displayDateTime(event.time)}</label>)}
    </fieldset> : Object.keys(schema?.properties ?? {}).length > 0 ? <fieldset className="fl-test-input">
      <legend>{t("flows.test.values")}</legend>
      {Object.entries(schema?.properties ?? {}).map(([key, field]) => <div key={key} className="fl-field">
        <label htmlFor={`fl-test-${key}`}>{field.title || key}{schema?.required?.includes(key) ? " *" : ""}</label>
        {field.type === "boolean"
          ? <SelectControl id={`fl-test-${key}`} value={values[key] ?? ""} onChange={event => changeValue(key, event.target.value)}>
            <option value="">—</option><option value="true">{t("flows.panel.yes")}</option><option value="false">{t("flows.panel.no")}</option>
          </SelectControl>
          : <input id={`fl-test-${key}`} type={field.type === "number" || field.type === "integer" ? "number" : "text"}
            step={field.type === "integer" ? 1 : "any"} value={values[key] ?? ""} onChange={event => changeValue(key, event.target.value)}/>}
      </div>)}
      {predicted && <p className="fl-field-hint" role="status">{t("flows.condition.preview", { path: predicted })}</p>}
    </fieldset> : null}
    <button type="button" className="fl-button primary" disabled={!canRun} title={canRun ? undefined : t("flows.test.fixFirst")} onClick={start}><FlaskConical size={16}/>{t("flows.test.start")}</button>
    {problem && <p className="fl-error" role="alert">{problem}</p>}
    {run && <>
      <RunSummary run={run} flow={flow} mine={mine} onChanged={reload}/>
      <p className="fl-field-hint">{t("flows.test.pick")}</p>
      {reached && <StepDetail run={run} pointer={reached} node={reached === recorded ? node : undefined} mine={mine} onChanged={reload}/>}
    </>}
  </div>;
}
