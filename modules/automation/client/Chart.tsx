import { chatFlowSend } from "@open-workspace/core/recipient";
import { useEffect, useRef, useState, type PointerEvent as ReactPointerEvent, type ReactNode } from "react";
import type { FlowDocument, FlowFinding, FlowFunction, FlowRunStep, FlowStarter } from "@open-workspace/automation-contracts";
import { connectionSteps } from "@open-workspace/automation-contracts/connections";
import { connectorCalls } from "@open-workspace/automation-contracts/connectors";
import { DATA_ADHOC_SQL_STEP, DATA_NODE_READ_STEP, DATA_NODE_WRITE_STEP, DATA_SYNC_STEP } from "@open-workspace/automation-contracts/data-sync";
import { AI_STEP_PREFIX, isAiStep } from "@open-workspace/automation-contracts/ai";
import { isExpression, piecesOf, type Reference } from "@open-workspace/automation-contracts/expression";
import { escapePointer, listFilterOf, readFlow, slotOf, walk, type FlowNode, type Slot } from "@open-workspace/automation-contracts/tree";
import { capabilityLabel } from "@open-workspace/client-core/capabilities";
import { appName } from "@open-workspace/client-core/apps";
import { useT } from "@open-workspace/client-core/i18n";
import { Popover } from "@open-workspace/client-core/shell";
import { ArrowDown, ArrowUp, Bell, EllipsisVertical, Trash2, ChevronDown, ChevronRight, CircleAlert, Clock3, GitBranch, GripVertical, Hand, Info, Play, Plus, Repeat, ShieldCheck } from "@open-workspace/client-core/ui/icons";
import { decisionSteps, durationParts, waitUntilStep } from "@open-workspace/automation-contracts/durable";
import { ADD_RECORD, tableSteps } from "@open-workspace/automation-contracts/tables";
import { agentSteps } from "@open-workspace/automation-contracts/agents";
import { INCOMING_WEBHOOK_STARTER_KEY, startsOnIncomingWebhook } from "@open-workspace/automation-contracts/incoming-webhooks";
import { AGENT_STEP, agentStarterOf } from "@open-workspace/automation-contracts/judgment";
import { displayProperties, eventName, inputChoices, inputOption, inputText, type InputSchema } from "./labels";
import { callMark, MarkIcon, moduleLabel, starterMark } from "./FlowMarks";
import { api, sharedSqlTargets, useLoaded } from "./api";
import { officeJobCapabilities } from "@open-workspace/core/office-jobs";
import { sheetFields } from "@open-workspace/automation-contracts/action-inputs";
import { driveAttachments, driveLabel, driveTarget } from "./drive-fields";
import { operatorLabels, readCondition, readRules, type Condition, type RuleGroup } from "./conditions";

/*
 * The flowchart (FLW-011, decision 0034): drawn from the definition's tree, top to bottom, the starter first, each step
 * a card with its icon, its app and a line of what it does; a Check if's paths side by side, joining again below; a
 * loop's steps inside a frame. Nothing is placed by hand: the same definition is the same picture for everyone. It is
 * an ordered list of steps, with each path a list of its own, so a screen reader reads it in order (FLW-051).
 * Editing happens only at the + points between cards: a click asks what to add there, and a card dragged by its handle
 * onto one moves there (FLW-012). The drag follows the pointer, so a mouse, a pen and a finger drag alike.
 */

export interface Insertion {
  slot: Slot;
  path: string[];
  detail?: string;
}

export interface ChartProps {
  definition: FlowDocument;
  functions: Map<string, FlowFunction>;
  starters: FlowStarter[];
  selected?: string;
  onSelect?(pointer: string): void;
  /** Where a step is added: shown as a + between cards when given. */
  inserting?: Slot;
  onInsert?(insertion: Insertion, trigger: HTMLButtonElement): void;
  onRemove?(pointer: string): void;
  onMove?(pointer: string, slot: Slot): void;
  findings?: FlowFinding[];
  /** A run's steps, by pointer, to show each card's state. */
  steps?: Map<string, FlowRunStep[]>;
  /** The run has ended: a card it did not reach was skipped. */
  ended?: boolean;
}

/** A schedule's rule and the zone it is read in: the document's own, or the one it gets when it is turned on. */
export function scheduleLine(definition: FlowDocument, t: ReturnType<typeof useT>) {
  const schedule = definition.schedule as { cron?: string; every?: unknown; after?: unknown } | undefined;
  const rule = schedule?.every !== undefined ? t("flows.starter.every", { duration: durationText(schedule.every, t) })
    : schedule?.after !== undefined ? t("flows.starter.after", { duration: durationText(schedule.after, t) }) : schedule?.cron ?? "";
  const zone = (definition.document.metadata?.schedule as { timeZone?: unknown } | undefined)?.timeZone;
  return `${rule} · ${typeof zone === "string" ? zone : t("flows.starter.scheduleOwnZone")}`;
}

/** Whether a flow starts by a time: a cron expression, every so often, or some time after its last run (G4, F3). */
export const isTimed = (definition: FlowDocument) => {
  const schedule = definition.schedule as { cron?: unknown; every?: unknown; after?: unknown } | undefined;
  return typeof schedule?.cron === "string" || schedule?.every !== undefined || schedule?.after !== undefined;
};

/** A length of time in words: "1 day 2 h 30 min", from an ISO 8601 duration or the DSL's parts. */
export function durationText(value: unknown, t: ReturnType<typeof useT>) {
  const parts = durationParts(value);
  if (!parts) return typeof value === "string" ? value : JSON.stringify(value);
  const seconds = Math.round(parts.ms / 1000);
  const shown = [
    parts.days ? t("flows.duration.days", { count: parts.days }) : "", Math.floor(seconds / 3600) ? t("flows.duration.hours", { count: Math.floor(seconds / 3600) }) : "",
    Math.floor((seconds % 3600) / 60) ? t("flows.duration.minutes", { count: Math.floor((seconds % 3600) / 60) }) : "", seconds % 60 ? t("flows.duration.seconds", { count: seconds % 60 }) : "",
  ].filter(Boolean);
  return shown.join(" ") || t("flows.duration.seconds", { count: 0 });
}

export const STARTER = "starter";

/** A Check if card represents its switch. The wrapping do has no success record of its own. */
export function runPointer(node: FlowNode) {
  return node.kind === "branch" ? `${node.pointer}/do/0/${escapePointer(node.condition)}` : node.pointer;
}

/** A step's words: The capability name with the verb first. */
export function stepTitle(fn: string) {
  const id = fn.split(":")[0];
  const parts = id.split(".");
  const verb = parts[parts.length - 1];
  if (!verb) return id;
  return `${verb[0].toUpperCase()}${verb.slice(1)} ${parts.slice(1, -1).join(" ")}`.trim();
}

/** A step's words for a person: an AI step by its own name (Extract, Decide), any other by its capability's. */
export function stepName(fn: string, t: (id: string) => string) {
  const id = fn.split(":")[0];
  if (id === chatFlowSend) return t("flows.chatMessage.send");
  if (id === decisionSteps.ask.id) return t("flows.step.ask");
  if (id === waitUntilStep.id) return t("flows.step.waitUntil");
  // The steps of tables and of agents (F4) by their own names.
  if (id === tableSteps.find.id) return t("flows.step.findRecords");
  if (id === ADD_RECORD) return t("flows.step.addRecord");
  if (id === agentSteps.send.id) return t("flows.step.sendToAgent");
  if (id === AGENT_STEP) return t("flows.step.askMyAgent");
  return isAiStep(id) ? t(`flows.ai.${id.slice(AI_STEP_PREFIX.length)}`) : capabilityLabel(t, id, { description: stepTitle(fn) });
}

/** A chip's words: "Extract › amount", "Starter › subject". */
export function chipLabel(reference: Reference, t: (id: string, params?: Record<string, string>) => string) {
  if (reference.variable === "context") {
    const [step, field] = reference.path;
    if (reference.path.length === 2 && field === "text") return t("flows.chip.stepText", { step: String(step) });
    return reference.path.join(" › ");
  }
  if (reference.variable === "workflow" && reference.path[0] === "input") {
    const rest = reference.path.slice(1).filter((part) => part !== 0 && part !== "data");
    return [t("flows.chip.starter"), ...rest].join(" › ");
  }
  return [reference.variable, ...reference.path].join(" › ");
}

/** A value as one line on a card: text as it is, a chip as its words in brackets. */
export function valueLine(value: unknown, t: (id: string, params?: Record<string, string>) => string, schema?: InputSchema, path?: string): string {
  if (path && inputChoices(schema)?.includes(value)) return inputOption(path, value, t);
  if (path && typeof value === "boolean") return t(value ? "flows.panel.yes" : "flows.panel.no");
  const pieces = piecesOf(value);
  if (pieces) return pieces.map((piece) => typeof piece === "string" ? piece : `[${chipLabel(piece, t)}]`).join("");
  if (typeof value === "string") return value;
  if (value === null || value === undefined) return "";
  if (Array.isArray(value)) {
    const items = schema?.items as InputSchema | undefined;
    const itemPath = path && items && !inputChoices(items) ? `${path}.item` : path;
    return value.map(item => valueLine(item, t, items, itemPath)).join(", ");
  }
  if (typeof value !== "object") return String(value);
  const properties = displayProperties(schema);
  return Object.entries(value).map(([key, item]) => {
    const declared = Object.hasOwn(properties, key) ? properties[key] : undefined;
    const extra = schema?.additionalProperties;
    const child = declared ?? (extra && typeof extra === "object" ? extra as InputSchema : undefined);
    const childPath = path && child ? `${path}.${declared ? key : "entry"}` : undefined;
    const label = declared ? inputText(childPath, "label", key) : key;
    return t("flows.panel.inputSummary", { label, value: valueLine(item, t, child, childPath) });
  }).join(", ");
}

const prefixOf = (pointer: string, of: string) => of === pointer || of.startsWith(`${pointer}/`);

/** Each finding on the deepest card it names. */
function findingsByCard(nodes: FlowNode[], findings: FlowFinding[]) {
  const pointers: string[] = [];
  const visit = (list: FlowNode[]) => {
    for (const node of list) {
      pointers.push(node.pointer);
      if (node.kind === "loop" || node.kind === "group") visit(node.body);
      if (node.kind === "try") { visit(node.body); visit(node.recovery); }
      if (node.kind === "branch") for (const path of node.paths) visit(path.steps);
    }
  };
  visit(nodes);
  pointers.sort((left, right) => right.length - left.length);
  const found = new Map<string, FlowFinding[]>();
  for (const finding of findings) {
    const at = finding.pointer === "/schedule" || finding.pointer?.startsWith("/schedule/") || finding.pointer?.startsWith("/document/metadata/schedule") || finding.pointer?.startsWith("/document/metadata/agentStarter") || finding.pointer?.startsWith(`/document/metadata/${INCOMING_WEBHOOK_STARTER_KEY}`) || finding.pointer === "/input" || finding.pointer?.startsWith("/input/") ? STARTER : finding.pointer && pointers.find((pointer) => prefixOf(pointer, finding.pointer!));
    const key = !nodes.length && finding.pointer === "/do" ? "/do" : at || STARTER;
    found.set(key, [...found.get(key) ?? [], finding]);
  }
  return found;
}

/** Keep workbook-local ids in the definition. The card can show the address without opening every workbook. */
function cardInputs(node: Extract<FlowNode, { kind: "call" }>) {
  const id = node.function.split(":")[0];
  const input = (node.task as { with?: Record<string, unknown> }).with ?? {};
  const sheet = sheetFields(id);
  return Object.entries(input).filter(([key, value]) => {
    if (id === officeJobCapabilities.submit.id) return key === "capability";
    if (!sheet || isExpression(value)) return true;
    if (sheet.record || sheet.removal) return !sheet.keys.includes(key);
    return key !== "sheetId";
  }).slice(0, 2).map(([key, value]) => {
    const attachments = key === "attachments" && driveAttachments(id, value);
    if (attachments) return { key, value: attachments.ids, target: "file" as const };
    return { key, value, target: driveTarget(id, key) };
  });
}

function connectionSource(id: string, key: string) {
  if (id === DATA_ADHOC_SQL_STEP && key === "connectionId") return "sql";
  if (id === DATA_NODE_READ_STEP || id === DATA_NODE_WRITE_STEP || id === DATA_SYNC_STEP) {
    if (key === "connectionId") return "personal";
    if (key === "nodeId") return "node";
  }
  if (key === "connection" && (id === connectionSteps.call.id || id === connectionSteps.wait.id)) return "service";
  if ((key === "connector" || key === "connection") && (id === connectorCalls.read.id || id === connectorCalls.write.id)) return "account";
}

/** Resolve names from the viewer's catalogs only. A flow can outlive its grant. */
function useConnectionNames(nodes: FlowNode[]) {
  const references = [...walk(nodes)].flatMap(node => node.kind !== "call" ? [] : cardInputs(node).flatMap(({ key, value }) => {
    const source = connectionSource(node.function.split(":")[0], key);
    return source && typeof value === "string" && !isExpression(value) ? [{ source, value }] : [];
  }));
  return useLoaded(async signal => {
    const names = new Map<string, string>();
    for (const source of new Set(references.map(ref => ref.source))) {
      if (source === "account") {
        for (const connector of (await api.connectorChoices(signal)).connectors) {
          names.set(source + connector.id, connector.name);
          for (const link of connector.organization) names.set(source + link.id, link.name);
          if (connector.connection) names.set(source + connector.connection.id, connector.connection.account || connector.name);
        }
      } else if (source === "sql") {
        const [personal, published] = await Promise.all([api.dataConnections("personal"), api.dataNodes()]);
        for (const entry of [...personal.connections, ...sharedSqlTargets(published.nodes)]) names.set(source + entry.id, entry.name);
      } else {
        const entries = source === "personal" ? (await api.dataConnections("personal")).connections
          : source === "node" ? (await api.dataNodes()).nodes : await api.usableConnections();
        for (const entry of entries) names.set(source + entry.id, entry.name);
      }
    }
    return names;
  }, [JSON.stringify(references)]);
}

export function Chart(props: ChartProps) {
  const t = useT();
  const nodes = readFlow(props.definition);
  const connections = useConnectionNames(nodes);
  const namedApprovers = [...walk(nodes)].some(node => {
    if (node.kind !== "call" || node.function.split(":")[0] !== decisionSteps.ask.id) return false;
    const ids = (node.task as { with?: { approvers?: unknown } }).with?.approvers;
    return Array.isArray(ids) && ids.some(id => typeof id === "string" && !isExpression(id));
  });
  const members = useLoaded(async () => namedApprovers ? await api.members() : [], [namedApprovers]);
  // Resolve the visible file references in one request, including when a flow is reopened.
  const fileIds = [...walk(nodes)].flatMap(node => node.kind === "call" ? cardInputs(node)
    .flatMap(({ target, value }) => target ? (Array.isArray(value) ? value : [value]) : []) : [])
    .filter(id => typeof id === "string" && !isExpression(id));
  const names = useLoaded(async () => fileIds.length ? new Map((await api.folders()).map(file => [file.id, file.name])) : undefined, [JSON.stringify(fileIds)]);
  const findings = findingsByCard(nodes, props.findings ?? []);
  const [folded, setFolded] = useState<Set<string>>(new Set());
  const [focus, setFocus] = useState<string>();
  const chart = useRef<HTMLOListElement>(null);
  const branches = [...walk(nodes)].filter(node => node.kind === "branch");
  const trail = (pointer: string) => branches.flatMap(branch => {
    const path = branch.paths.find(path => pointer.startsWith(path.sequence + "/"));
    return path ? [{ branch, path }] : [];
  });
  // Open the selected step even if a check or a move led into a previously collapsed branch.
  const selected = props.selected;
  const highlighted = props.inserting ? undefined : selected;
  const running = Boolean(props.steps);
  useEffect(() => {
    if (running) {
      setFocus(undefined);
      setFolded(new Set());
    } else if (selected) setFolded(current => {
      if (!current.size) return current;
      return new Set([...current].filter(pointer => !selected.startsWith(pointer + "/")));
    });
  }, [selected, running]);
  const requested = branches.find(branch => branch.pointer === focus);
  const parents = selected ? trail(selected) : [];
  const active = requested && (!selected || prefixOf(requested.pointer, selected)) ? requested : undefined;
  const visibleParents = active ? parents.filter(({ branch }) => prefixOf(active.pointer, branch.pointer)) : parents;
  // A check can jump past several unopened branches. Show the parent that contains the selected card.
  const scope = visibleParents.length > 2 ? visibleParents.at(-1)?.branch : active;
  const focused = running || !props.onInsert ? undefined : scope;
  const crumbs = focused ? trail(focused.pointer) : [];
  const navigate = (pointer: string, whole = false) => {
    setFocus(whole ? undefined : pointer);
    setFolded(current => { const next = new Set(current); next.delete(pointer); return next; });
    props.onSelect?.(pointer);
    requestAnimationFrame(() => chart.current?.querySelector<HTMLElement>('[aria-pressed="true"]')?.focus());
  };
  const [over, setOver] = useState<string>();
  const [dragging, setDragging] = useState<string>();
  const fold = (pointer: string) => setFolded((current) => { const next = new Set(current); if (next.has(pointer)) next.delete(pointer); else next.add(pointer); return next; });

  /** Drags a card by its handle: the + under the pointer is where it goes when let go. */
  const drag = (event: ReactPointerEvent, pointer: string) => {
    if (!props.onMove || event.button !== 0) return;
    event.preventDefault();
    setDragging(pointer);
    const target = (x: number, y: number) => (document.elementFromPoint(x, y)?.closest(".fl-plus") as HTMLElement | null)?.dataset.slot;
    const move = (moved: PointerEvent) => setOver(target(moved.clientX, moved.clientY));
    const up = (released: PointerEvent) => {
      window.removeEventListener("pointermove", move);
      window.removeEventListener("pointerup", up);
      const key = target(released.clientX, released.clientY);
      setOver(undefined);
      setDragging(undefined);
      if (!key) return;
      const at = key.lastIndexOf("#");
      props.onMove!(pointer, { sequence: key.slice(0, at), index: Number(key.slice(at + 1)) });
    };
    window.addEventListener("pointermove", move);
    window.addEventListener("pointerup", up);
  };

  // Describe the insertion point, even when a containing path is above the current view.
  function insertion(slot: Slot, previous?: FlowNode): Insertion {
    const path: string[] = [];
    let detail: string | undefined;
    for (const node of walk(nodes)) {
      if (!prefixOf(node.pointer, slot.sequence)) continue;
      if (node.kind === "branch") {
        const route = node.paths.find(item => prefixOf(item.sequence, slot.sequence));
        if (!route) continue;
        path.push(route.label);
        if (route.sequence === slot.sequence) {
          if (route.when === undefined) detail = t("flows.condition.fallback");
          else if (readRules(route.when)) detail = conditionLine(route.when);
        }
      } else if (node.kind === "loop") path.push(t("flows.step.forEach"));
      else if (node.kind === "group") path.push(node.name);
      else if (node.kind === "try") path.push(t(prefixOf(node.handler, slot.sequence) ? "flows.chart.catchBody" : "flows.chart.tryBody"));
    }
    if (previous?.kind === "branch") {
      path.push(t("flows.condition.merge"));
      detail = t("flows.add.afterPaths");
    } else if (previous?.kind === "loop") {
      path.push(t("flows.step.afterLoop"));
      detail = undefined;
    }
    return { slot, path, detail };
  }

  const plus = (slot: Slot, previous?: FlowNode, last = false) => {
    if (!props.onInsert) return null;
    const key = `${slot.sequence}#${slot.index}`;
    const active = props.inserting?.sequence === slot.sequence && props.inserting.index === slot.index;
    return <li role="none" key={`plus-${key}`} data-slot={key} className={`fl-plus ${last ? "last" : ""} ${over === key ? "over" : ""} ${dragging ? "dropping" : ""}`}>
      <button type="button" aria-label={t("flows.chart.add")} title={t("flows.chart.add")} aria-expanded={active} aria-haspopup="dialog"
        onClick={event => props.onInsert!(insertion(slot, previous), event.currentTarget)}><Plus size={16}/>{last && slot.sequence === "/do" && <span>{t("flows.add.title")}</span>}</button>
    </li>;
  };

  const state = (pointer: string): { label: string; className: string; count?: number } | undefined => {
    const runs = props.steps?.get(pointer);
    if (!runs?.length) return props.steps && props.ended ? { label: t("flows.state.skipped"), className: "skipped" } : undefined;
    const last = runs[runs.length - 1];
    const shown = last.state === "done" && last.preview ? "preview" : last.state === "waiting" && last.confirm ? "confirm" : last.state;
    return { label: t(`flows.state.${shown}`), className: shown, ...(runs.length > 1 ? { count: runs.length } : {}) };
  };

  const sequenceLengths = new Map<string, number>();
  const stepMenu = (node: FlowNode) => {
    if (!props.onMove || !props.onRemove || node === focused) return null;
    const slot = slotOf(node.pointer);
    return <Popover className="fl-step-menu" label={t("flows.chart.manage")} icon={<EllipsisVertical size={18}/>}>
      <button type="button" disabled={!slot.index} onClick={() => props.onMove?.(node.pointer, { sequence: slot.sequence, index: slot.index - 1 })}><ArrowUp size={16}/>{t("flows.panel.moveUp")}</button>
      <button type="button" disabled={slot.index + 1 === sequenceLengths.get(slot.sequence)} onClick={() => props.onMove?.(node.pointer, { sequence: slot.sequence, index: slot.index + 2 })}><ArrowDown size={16}/>{t("flows.panel.moveDown")}</button>
      <button type="button" onClick={() => props.onRemove?.(node.pointer)}><Trash2 size={16}/>{t("flows.panel.remove")}</button>
    </Popover>;
  };
  const card = (node: FlowNode, icon: ReactNode, title: string, app: string | undefined, line: ReactNode, open?: () => void) => {
    const problems = findings.get(node.pointer) ?? [];
    const errors = problems.filter((finding) => finding.severity === "error");
    const recorded = runPointer(node);
    const shown = state(props.steps?.has(recorded) ? recorded : node.pointer);
    return <div className={`fl-card ${highlighted === node.pointer ? "selected" : ""} ${errors.length ? "invalid" : problems.length ? "warned" : ""} ${shown ? `run ${shown.className}` : ""} ${dragging === node.pointer ? "dragging" : ""}`}>
      <button type="button" className="fl-card-main" aria-pressed={highlighted === node.pointer} onClick={open ?? (() => props.onSelect?.(node.pointer))} data-pointer={node.pointer}>
        <span className="fl-card-icon" aria-hidden>{icon}</span>
        <span className="fl-card-text">
          <span className="fl-card-heading"><span className="fl-card-title">{title}</span>
            {app && <span className="fl-card-app">{app}</span>}
          </span>
          {line && <span className="fl-card-line">{line}</span>}
        </span>
        {shown && <span className={`fl-badge ${shown.className}`}>{shown.label}{shown.count ? ` ×${shown.count}` : ""}</span>}
        {errors.length > 0 && <span className="fl-card-problem" title={errors[0].message}><CircleAlert size={18}/><span className="sr-only">{errors[0].message}</span></span>}
        {!errors.length && problems.length > 0 && <span className="fl-card-warning" title={problems[0].message}><Info size={18}/><span className="sr-only">{problems[0].message}</span></span>}
      </button>
      {stepMenu(node)}
      {props.onMove && node !== focused && <span className="fl-grip" aria-hidden onPointerDown={(event) => drag(event, node.pointer)}><GripVertical size={16}/></span>}
      {errors.length > 0 && <p className="fl-card-finding" role="note">{errors[0].message} {errors[0].fix}</p>}
    </div>;
  };

  function conditionLine(when: string) {
    const rules = readRules(when);
    if (!rules) return when || t("flows.condition.incomplete");
    if (rules.always) return t("flows.condition.always");
    return groupLine(rules);
  }

  function comparisonLine({ left, right, operator, missing, quoted }: Condition) {
    if (!left || missing) return t("flows.condition.incomplete");
    const properties = props.definition.input?.schema?.document?.properties as Record<string, { title?: string }> | undefined;
    const title = left.variable === "workflow" && left.path.length === 2 && left.path[0] === "input" ? properties?.[left.path[1]]?.title : undefined;
    const field = left.variable === "item" ? left.path.join(" › ") || t("flows.panel.wholeItem") : title || chipLabel(left, t);
    if (operator === "empty") return `${field} ${t(operatorLabels.empty)}`;
    const comparison = operator === "contains" ? t(operatorLabels.contains) : { "==": "=", "!=": "≠", ">=": "≥", "<=": "≤", ">": ">", "<": "<" }[operator];
    const shown = quoted ? JSON.stringify(right) : right === "true" ? t("flows.panel.yes") : right === "false" ? t("flows.panel.no") : right;
    return `${field} ${comparison} ${shown}`;
  }

  function groupLine(rules: RuleGroup): string {
    const terms = rules.rows.map(row => "rows" in row ? `(${groupLine(row)})` : comparisonLine(row));
    return terms.join(` ${t(rules.join === "and" ? "flows.condition.and" : "flows.condition.or")} `);
  }

  function approvalLine(input: Record<string, unknown>) {
    const ids = input.approvers;
    const details: string[] = [];
    if (Array.isArray(ids) && ids.length) {
      const people = ids.map(id => isExpression(id) ? valueLine(id, t) : members.value?.find(member => member.userId === id)?.name);
      details.push(people.every(Boolean) && people.length <= 3 ? people.join(", ") : t("flows.step.approvers", { count: ids.length }));
      if (ids.length > 1) details.push(t("flows.step.firstReply"));
    } else details.push(isExpression(ids) ? valueLine(ids, t) : t("flows.step.runner"));
    if (input.requirePerson === true) details.push(t("flows.step.inPerson"));
    const timeout = input.timeoutSeconds;
    const duration = typeof timeout === "number" ? durationText({ seconds: timeout }, t) : valueLine(timeout, t);
    details.push(duration ? t("flows.step.limit", { duration }) : t("flows.step.defaultLimit"));
    return <><span className="fl-summary">{details.join(" · ")}</span>{valueLine(input.message, t).slice(0, 120)}</>;
  }

  const callCard = (node: Extract<FlowNode, { kind: "call" }>) => {
    const fn = props.functions.get(node.function);
    const id = node.function.split(":")[0];
    const module = id.split(".")[0];
    const ai = isAiStep(id);
    const input = (node.task as { with?: Record<string, unknown> }).with ?? {};
    if (id === decisionSteps.ask.id) return card(node, <Hand size={20}/>, t("flows.step.ask"), undefined, approvalLine(input));
    const mark = callMark(id, input, t);
    const icon = <MarkIcon mark={mark} size={"app" in mark ? 24 : 20}/>;
    const properties = fn?.input.properties as Record<string, InputSchema> | undefined;
    const line = cardInputs(node).map(({ key, value, target }) => {
      if (id === officeJobCapabilities.submit.id && typeof value === "string" && !isExpression(value)) return stepName(value, t);
      const path = properties?.[key] && `${id}.${key}`;
      const label = target ? driveLabel(target, key, t) : inputText(path, "label", key);
      const source = connectionSource(id, key);
      if (source && typeof value === "string" && !isExpression(value)) {
        return connections.value?.get(source + value) ?? t("flows.connectors.unavailable");
      }
      const display = (item: unknown) => target && typeof item === "string" && !isExpression(item)
        ? names.value?.get(item) ?? t("flows.drive.reference") : valueLine(item, t, properties?.[key], path);
      const shown = target && Array.isArray(value) ? value.map(display).join(", ") : display(value);
      return t("flows.panel.inputSummary", { label, value: shown });
    }).join(" · ");
    return card(node, icon, stepName(fn?.name ?? node.function, t), ai ? t("flows.ai.group") : "app" in mark ? appName(mark.app) : moduleLabel(module), line.slice(0, 120));
  };

  const sequence = (list: FlowNode[], at: string): ReactNode[] => {
    sequenceLengths.set(at, list.length);
    return [
      ...list.flatMap((node, index) => [plus({ sequence: at, index }, list[index - 1]), <li key={node.pointer} className={`fl-node fl-${node.kind}`}>{draw(node)}</li>]),
      plus({ sequence: at, index: list.length }, list.at(-1), true),
    ];
  };

  const draw = (node: FlowNode): ReactNode => {
    switch (node.kind) {
      case "call": return callCard(node);
      case "branch": {
        const depth = trail(node.pointer).length - crumbs.length;
        const separate = props.onInsert && !running && depth >= 2;
        const open = !separate && !folded.has(node.pointer);
        const run = props.steps?.get(runPointer(node));
        // A loop can visit a different path in each iteration.
        const taken = new Set(run?.flatMap(step => step.path ? [step.path] : []));
        const multiple = node.paths.length > 2;
        const nested = node.paths.some(path => path.steps.some(step => step.kind === "branch" || step.kind === "loop" || step.kind === "try" || step.kind === "group"));
        const lines = node.paths.map(path => path.when === undefined ? t("flows.condition.fallback") : conditionLine(path.when));
        const summary = multiple ? t("flows.condition.first", { count: node.paths.length }) : lines[0];
        return <>
          <div className="fl-branch-head">
            {card(node, <GitBranch size={20}/>, t("flows.step.checkIf"), undefined, summary, separate ? () => navigate(node.pointer) : undefined)}
            {!separate && <button type="button" className="fl-fold" aria-expanded={open} aria-label={t(open ? "flows.chart.fold" : "flows.chart.unfold")} title={t(open ? "flows.chart.fold" : "flows.chart.unfold")}
              onClick={() => {
                if (props.inserting && prefixOf(node.pointer, props.inserting.sequence)) props.onSelect?.(node.pointer);
                fold(node.pointer);
              }}>{open ? <ChevronDown size={18}/> : <ChevronRight size={18}/>}</button>}
          </div>
          {separate ? <button type="button" className="fl-text-button fl-enter" onClick={() => navigate(node.pointer)}>
            {t("flows.condition.enter", { count: node.paths.length })}<ChevronRight size={16}/>
          </button> : open ? <div className={`fl-paths${multiple ? " multiple" : ""}${nested ? " nested" : ""}`} role="group" aria-label={t("flows.chart.paths")}>
            {node.paths.map((path, index) => <section key={path.name} className={`fl-path ${taken.has(path.caseName) ? "taken" : taken.size ? "not-taken" : ""}`} aria-label={path.label}>
              <div className="fl-path-heading">
                <span className="fl-path-label">{multiple && `${index + 1}. `}{path.label}</span>
                {taken.has(path.caseName) && <span className="fl-path-match">{t("flows.condition.matched")}</span>}
              </div>
              {multiple && <span className="fl-path-rule">{lines[index]}</span>}
              {!path.steps.length && <span className="fl-path-empty">{t("flows.condition.skip")}</span>}
              <ol className="fl-seq">{sequence(path.steps, path.sequence)}</ol>
            </section>)}
          </div> : <p className="fl-folded">{t("flows.chart.folded", { count: node.paths.reduce((sum, path) => sum + path.steps.length, 0) })}</p>}
          {open && <span className="fl-join">{t("flows.condition.merge")}</span>}
        </>;
      }
      case "loop": {
        const line = node.task.for.in === "${ [] }" ? t("flows.step.chooseList") : t("flows.step.loopLine", { source: valueLine(node.task.for.in, t) });
        return <>
          <div className="fl-frame">
            {card(node, <Repeat size={20}/>, t("flows.step.forEach"), undefined, line)}
            <ol className="fl-seq">{sequence(node.body, node.sequence)}</ol>
          </div>
          <span className="fl-join">{t("flows.step.afterLoop")}</span>
        </>;
      }
      case "group": return <div className="fl-frame">
        {card(node, <Repeat size={20}/>, node.name, undefined, "")}
        <ol className="fl-seq">{sequence(node.body, node.sequence)}</ol>
      </div>;
      case "wait": return card(node, <Clock3 size={20}/>, t("flows.step.wait"), undefined, t("flows.step.waitLine", { duration: durationText(node.task.wait, t) }));
      case "listen": {
        const starter = node.event ? props.starters.find((entry) => entry.type === node.event) : undefined;
        const event = node.event ? eventName(node.event, t, starter?.description) : t("flows.step.chooseEvent");
        const timeout = node.task.timeout?.after;
        const limit = timeout ? t("flows.step.limit", { duration: durationText(timeout, t) }) : t("flows.step.defaultLimit");
        return card(node, <Bell size={20}/>, t("flows.step.listen"), undefined, <span className="fl-summary">{event} · {limit}</span>);
      }
      case "try": return <div className="fl-frame fl-try">
        {card(node, <ShieldCheck size={20}/>, t("flows.step.try"), undefined, t("flows.step.tryLine"))}
        <section className="fl-try-part" aria-label={t("flows.chart.tryBody")}>
          <span className="fl-path-label">{t("flows.chart.tryBody")}</span>
          <ol className="fl-seq">{sequence(node.body, node.sequence)}</ol>
        </section>
        <section className="fl-try-part catch" aria-label={t("flows.chart.catchBody")}>
          <span className="fl-path-label">{t("flows.chart.catchBody")}</span>
          <ol className="fl-seq">{sequence(node.recovery, node.handler)}</ol>
        </section>
      </div>;
      case "set": {
        const filter = listFilterOf(node.task);
        if (!filter) return card(node, <Play size={20}/>, t("flows.step.set"), undefined, valueLine((node.task as { set: unknown }).set, t).slice(0, 120));
        const row = readCondition(filter.when, true);
        const source = filter.list === "${ [] }" ? t("flows.step.chooseList") : valueLine(filter.list, t);
        const rule = row?.left && t("flows.step.keep", { condition: comparisonLine(row) });
        return card(node, <GitBranch size={20}/>, t("flows.step.filter"), undefined, <span className="fl-summary">{[source, rule].filter(Boolean).join(" · ")}</span>);
      }
      case "raise": return card(node, <CircleAlert size={20}/>, t("flows.step.raise"), undefined, "");
      case "unknown": return card(node, <CircleAlert size={20}/>, node.name, undefined, t("flows.chart.unknown", { kind: node.what }));
    }
  };

  const schedule = props.definition.schedule as { cron?: string; on?: { one?: { with?: Record<string, unknown> } } } | undefined;
  const timed = isTimed(props.definition);
  const type = schedule?.on?.one?.with?.type as string | undefined;
  const starter = type ? props.starters.find((entry) => entry.type === type) : undefined;
  const starterProblems = findings.get(STARTER) ?? [];
  const filter = Object.entries((schedule?.on?.one?.with?.data ?? {}) as Record<string, unknown>).map(([key, value]) => `${key} = ${String(value)}`).join(", ");
  const mark = starterMark(props.definition, t);
  // A flow on its owner's agent's judgment (WA4) says its condition, and how many kinds of change the agent watches.
  const judged = agentStarterOf(props.definition);
  const webhook = startsOnIncomingWebhook(props.definition);
  const watched = ((schedule?.on as { any?: unknown[] } | undefined)?.any ?? []).length;
  if (focused && crumbs.length) return <ol ref={chart} className="fl-seq fl-root" aria-label={t("flows.chart.steps")}>
    <li className="fl-breadcrumbs">
      <nav aria-label={t("flows.condition.location")}>
        <button type="button" className="fl-text-button" onClick={() => navigate(crumbs[0].branch.pointer, true)}>{t("flows.condition.whole")}</button>
        {crumbs.map(({ branch, path }) => <span key={branch.pointer}><ChevronRight size={14}/>
          <button type="button" className="fl-text-button" onClick={() => navigate(branch.pointer, branch === crumbs[0].branch)}>
            {path.label === t("flows.panel.yesPath") && path.when ? conditionLine(path.when) : path.label}
          </button>
        </span>)}
      </nav>
    </li>
    <li className="fl-node fl-branch">{draw(focused)}</li>
  </ol>;
  return <ol ref={chart} className="fl-seq fl-root" aria-label={t("flows.chart.steps")}>
    <li className="fl-node fl-starter">
      <span className="fl-chart-label">{t("flows.chart.starter")}</span>
      <div className={`fl-card starter ${highlighted === STARTER ? "selected" : ""} ${starterProblems.some((finding) => finding.severity === "error") ? "invalid" : ""}`}>
        <button type="button" className="fl-card-main" aria-pressed={highlighted === STARTER} onClick={() => props.onSelect?.(STARTER)} data-pointer={STARTER}>
          <span className="fl-card-icon" aria-hidden><MarkIcon mark={mark} size={"app" in mark ? 24 : 20}/></span>
          <span className="fl-card-text">
            <span className="fl-card-heading">
              <span className="fl-card-title">{judged ? t("flows.starter.agent") : webhook ? t("flows.starter.incomingWebhook") : timed ? t("flows.starter.schedule") : type ? eventName(type, t, starter?.description) : t("flows.starter.manual")}</span>
            </span>
            <span className="fl-card-line">{judged ? t("flows.starter.agentLine", { condition: judged.condition, count: watched }) : webhook ? t("flows.starter.incomingWebhookLine") : timed ? scheduleLine(props.definition, t) : type ? ["app" in mark ? appName(mark.app) : "", filter].filter(Boolean).join(" · ") : t("flows.starter.manualLine")}</span>
          </span>
        </button>
        {starterProblems.filter((finding) => finding.severity === "error").slice(0, 1).map((finding) => <p key={finding.code} className="fl-card-finding" role="note">{finding.message} {finding.fix}</p>)}
      </div>
    </li>
    <li role="none" className="fl-chart-label">{t("flows.chart.actions")}</li>
    {nodes.length ? sequence(nodes, "/do") : <li className="fl-node fl-empty-step">
      <div className={`fl-card ${findings.has("/do") ? "invalid" : ""}`}>
        {props.onInsert
          ? <button type="button" className="fl-card-main" aria-expanded={Boolean(props.inserting)} aria-haspopup="dialog"
            onClick={event => props.onInsert?.({ slot: { sequence: "/do", index: 0 }, path: [] }, event.currentTarget)}>
            <span className="fl-card-icon" aria-hidden><Plus size={20}/></span>{t("flows.chart.chooseStep")}
          </button>
          : <span className="fl-card-main">{t("flows.chart.noSteps")}</span>}
        {findings.get("/do")?.map((finding) => <p className="fl-card-finding" role="note" key={finding.code}>{finding.message} {finding.fix}</p>)}
      </div>
    </li>}
  </ol>;
}
