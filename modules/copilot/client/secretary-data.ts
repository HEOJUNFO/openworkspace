import { attentionFacts, documentSummary, openAttentionDetail } from "@open-workspace/client-core/attention";
import { callCapability, capabilityLabel, capabilityText, CapabilityRefusal } from "@open-workspace/client-core/capabilities";
import { displayLocalField, displayNumber } from "@open-workspace/client-core/localization";
import type { AgentStatus, RunView } from "@open-workspace/copilot-contracts";
import type { ActivityTask } from "@open-workspace/core/agent-activity";
import type { AttentionItemView } from "@open-workspace/core/attention";
import { pendingChangeCapabilities as changes, pendingComparisonHref, type DirectSecretaryEditView, type PendingChangeView } from "@open-workspace/core/pending-changes";
import { requestOperations, type WorkspaceRequest } from "@open-workspace/core/request";
import { TASK_RESOURCE } from "@open-workspace/core/subscription";
import { FILE_RESOURCE } from "@open-workspace/core/surface";
import { hrefOf } from "./work-store";

type Translate = Parameters<typeof attentionFacts>[0];

/** Something the secretary cannot finish without its person: a draft it wrote, or a step it asks leave for. */
export interface Waiting {
  id: string;
  kind: "draft" | "wish";
  title: string;
  href: string;
  facts: string[];
  /** What the draft would change, by name. */
  name?: string;
  at: number;
  /** Its text or its rows can be shown beside the buttons. */
  legible: boolean;
  canUndo: boolean;
  /** It has to be read in full before it can be accepted. */
  review: boolean;
}

export interface Secretary {
  status?: AgentStatus;
  items: PendingChangeView[];
  wishes: WorkspaceRequest[];
  edits: DirectSecretaryEditView[];
}

/** Guests and people without a secretary are refused; for them there is nothing to show, not a failure. */
const orNothing = (error: unknown) => {
  if (error instanceof CapabilityRefusal) return undefined;
  throw error;
};

/** Drafts and proposals of the person's own agent, not those of other programs or of colleagues who ask for approval. */
const isOwn = ({ worktreeId, provenance: { sourceKind, sourceId, sourceLabel } }: PendingChangeView, agent: string) =>
  sourceId === `agent:${agent}` || Boolean(worktreeId && sourceLabel && (sourceKind === undefined || sourceKind === TASK_RESOURCE));

export async function readSecretary(whole: boolean): Promise<Secretary> {
  const [status, found] = await Promise.all([
    callCapability<AgentStatus>("copilot.agent.status").catch(orNothing),
    callCapability<{ items: PendingChangeView[]; directEdits?: DirectSecretaryEditView[] }>(changes.list, {
      statuses: whole ? ["pending", "confirmed"] : ["pending"], limit: 40, ...(whole && { includeDirectEdits: true }),
    }).catch(orNothing),
  ]);
  const items = status && found ? found.items.filter(item => isOwn(item, status.agent.id)) : [];
  // What a proposal is about is in the request itself; most of the time there is none to ask for.
  const wishes = items.some(item => !item.worktreeId && item.status === "pending")
    ? await callCapability<WorkspaceRequest[]>(requestOperations.list.id, { role: "decider", limit: 50 }) : [];
  return { status, items, wishes, edits: found?.directEdits ?? [] };
}

export function waitingOf(t: Translate, { items, wishes }: Secretary): Waiting[] {
  const list = items.filter(({ status }) => status === "pending").map((item): Waiting => {
    const shared = { id: item.id, at: item.updatedAt, canUndo: item.canUndo, review: item.requiresDetailReview && item.detailOpenedAt === undefined };
    if (item.worktreeId) {
      const said = capabilityText(t, documentSummary(item.summary, item.targetLabel, item.provenance.sourceLabel));
      const kind = item.computedFacts.kind === "document" ? item.computedFacts.documentKind : undefined;
      return {
        ...shared, kind: "draft", href: pendingComparisonHref(item.targetId, item.id), name: item.targetLabel, facts: attentionFacts(t, item.computedFacts),
        legible: kind === "doc" || kind === "smartdoc" || kind === "sheet", title: said === item.targetLabel ? t("copilot.desk.revised", { name: said }) : said,
      };
    }
    const request = wishes.find(({ id }) => id === item.requestId);
    const capability = request?.capability ?? item.computedFacts.capability;
    const action = capability ? capabilityLabel(t, capability, { description: item.summary }) : item.summary;
    const given = request?.input as Record<string, unknown> | undefined;
    const name = [given?.title, given?.name, given?.subject].find((value): value is string => typeof value === "string" && value.trim() !== "");
    const time = given?.time as { start?: unknown } | undefined;
    const when = displayLocalField("date", time?.start ?? given?.start ?? given?.due);
    return { ...shared, kind: "wish", href: `#/requests/${encodeURIComponent(item.requestId ?? item.id)}`, facts: when ? [when] : [], legible: false, title: name ? t("copilot.desk.about", { action, name }) : action };
  });
  // A finished draft first, then what it asks; the newest of each on top.
  return list.sort((a, b) => Number(a.kind === "wish") - Number(b.kind === "wish") || b.at - a.at);
}

/** One way back from something the secretary did. */
export type Way = { operation: string } | { change: string; kind: "pending_change" | "direct_edit" };
export interface Deed {
  id: string;
  at: number;
  /** What it says it did, in one line. */
  text: string;
  /** What it had been asked. */
  asked?: string;
  state: RunView["state"];
  href?: string;
  ways: Way[];
  undone?: boolean;
  /** It ended in something that still waits for the person. */
  waits?: Waiting["kind"];
}
export interface Work { turns: RunView[]; tasks: ActivityTask[] }

export async function readWork(person: string, agent: string, whole: boolean): Promise<Work> {
  const [session, activity] = await Promise.all([
    callCapability<{ turns: RunView[] }>("copilot.session.read", { id: `agent-work:${person}` }).catch(orNothing),
    whole ? callCapability<{ tasks: ActivityTask[] }>("identity.activity.list", { agent, limit: 20 }).catch(orNothing) : undefined,
  ]);
  return { turns: session?.turns ?? [], tasks: activity?.tasks ?? [] };
}

/** The first line of an answer as plain words. */
export function firstLine(answer: string) {
  const line = answer.split("\n").map(each => each.replace(/^\s*(?:#{1,6}|[-*+>]|\d+[.)])\s+/, "").trim()).find(Boolean) ?? "";
  // A line that stands as a title carries no full stop.
  return line.replace(/!?\[([^\]]*)\]\([^)]*\)/g, "$1").replace(/(\*\*|__|`|\*)(.+?)\1/g, "$2").replace(/([^.\u3002])[.\u3002]$/, "$1");
}

/** What the secretary did since `since`, oldest first, each with the ways back the workspace has for it. */
export function deedsOf(t: Translate, { turns, tasks }: Work, { items, edits }: Pick<Secretary, "items" | "edits">, since: number): Deed[] {
  const RUN = "copilot.run:";
  const spare = new Set(edits.filter(({ canUndo, createdAt }) => canUndo && createdAt >= since));
  const back = (steps: ActivityTask["steps"]) => {
    const did = steps.filter(({ outcome, acts }) => outcome === "done" && acts.some(({ act }) => act !== "read"));
    const ways: Way[] = did.filter(({ undo }) => undo.available && !undo.undoneAt).map(({ operation }) => ({ operation })).reverse();
    for (const edit of spare) if (did.some(({ resource, at }) => resource?.id === edit.fileId && Math.abs(at - edit.createdAt) < 60000)) {
      spare.delete(edit);
      if (!edit.undoneAt) ways.push({ change: edit.id, kind: "direct_edit" });
    }
    const made = [...did].reverse().find(({ resource }) => hrefOf(resource));
    const accepted = items.find(item => item.status === "confirmed" && item.worktreeId
      && did.some(({ resource, at }) => resource?.id === item.targetId && at >= item.createdAt - 10000 && at <= item.updatedAt));
    if (accepted?.canUndo && !accepted.undoneAt) ways.push({ change: accepted.id, kind: "pending_change" });
    return { did, ways, href: hrefOf(made?.resource), undone: !ways.length && (did.some(({ undo }) => undo.undoneAt) || Boolean(accepted?.undoneAt)) };
  };
  const deeds = turns.filter(({ state, startedAt }) => startedAt >= since && (state === "done" || state === "failed")).map((turn): Deed => {
    const { ways, href, undone } = back(tasks.find(({ id }) => id === RUN + turn.id)?.steps ?? []);
    const ended = turn.endedAt ?? turn.startedAt;
    const left = items.find(item => item.status === "pending" && [item.createdAt, item.updatedAt].some(time => time >= turn.startedAt && time <= ended + 5000));
    return {
      id: turn.id, at: ended, text: firstLine(turn.answer) || firstLine(turn.prompt), asked: firstLine(turn.prompt), state: turn.state, href, ways, undone,
      waits: left && (left.worktreeId ? "draft" : "wish"),
    };
  });
  // What it did for its person in a conversation is in the record only, as actions.
  for (const task of tasks) {
    if (task.startedAt < since || turns.some(({ id }) => RUN + id === task.id)) continue;
    const { did, ways, href, undone } = back(task.steps);
    const main = did.find(({ resource }) => resource?.name) ?? did[0];
    if (!main?.capability) continue;
    const action = capabilityLabel(t, main.capability, { description: main.title });
    deeds.push({
      id: task.id, at: task.endedAt, asked: task.title && firstLine(task.title), state: "done", href, ways, undone,
      text: main.resource?.name ? t("copilot.desk.about", { action, name: main.resource.name }) : action,
    });
  }
  for (const edit of spare) deeds.push({
    id: edit.id, at: edit.createdAt, text: t("copilot.desk.about", { action: capabilityLabel(t, edit.capability), name: edit.fileName ?? "" }), state: "done",
    href: hrefOf({ workspace: "", type: FILE_RESOURCE, id: edit.fileId }), ways: edit.undoneAt ? [] : [{ change: edit.id, kind: "direct_edit" }], undone: Boolean(edit.undoneAt),
  });
  return deeds.sort((a, b) => a.at - b.at);
}

export async function goBack(ways: readonly Way[]) {
  for (const way of ways) await ("operation" in way
    ? callCapability("identity.activity.undo", { operation: way.operation })
    : callCapability(changes.undo, { id: way.change, kind: way.kind }));
}

export const wake = (task: string) => callCapability<AgentStatus>("copilot.agent.wake", { task });
export const stopRun = (id: string) => callCapability("copilot.run.cancel", { id });

export async function accept(id: string, conflict: string) {
  const answer = await callCapability<{ status: "confirmed" | "conflict" }>(changes.confirm, { id, fromCard: true });
  if (answer.status === "conflict") throw new CapabilityRefusal("conflict", conflict);
}
export const refuse = (id: string) => callCapability(changes.discard, { id });

/** Sends a draft back with what to change, and has the secretary start on it: the note alone would lie there until its next round. */
export async function sendBack(id: string, note: string, task: string) {
  await callCapability(changes.requestChanges, { id, note });
  return wake(task).then(() => true, () => false);
}

/** The full reading the workspace asks for before some changes, in the panel every app opens for it. */
export async function readInFull(id: string) {
  const { items } = await callCapability<{ items: AttentionItemView[] }>("notifications.attention.list", { status: "todo", limit: 100 });
  const found = items.find(({ resource }) => resource?.id === id);
  if (found) openAttentionDetail(found.id);
  else location.hash = "#/copilot/approvals";
}

/** The part of a draft worth seeing beside its buttons: the first lines that changed, or the rows. */
export interface Excerpt { lines: { text: string; fresh?: boolean }[]; rows: { cells: string[]; fresh?: boolean }[] }
interface Snapshot { body?: { dataStream?: string }; sheetOrder?: string[]; sheets?: Record<string, { cellData?: Record<string, Record<string, { v?: unknown }>> }> }

const paragraphs = (snapshot?: Snapshot) => (snapshot?.body?.dataStream ?? "").split("\r").map(line => line.replace(/[\u0000-\u001f]/g, "").trim()).filter(Boolean);
function table(snapshot?: Snapshot) {
  const sheet = snapshot?.sheets?.[snapshot.sheetOrder?.[0] ?? Object.keys(snapshot.sheets)[0]];
  return Object.entries(sheet?.cellData ?? {}).sort(([a], [b]) => Number(a) - Number(b))
    .map(([, row]) => [0, 1, 2, 3].map(column => row[column]?.v).map(value => typeof value === "number" ? displayNumber(value) : String(value ?? ""))).filter(cells => cells.some(Boolean));
}

export async function readExcerpt(id: string): Promise<Excerpt> {
  const { preview } = await callCapability<{ preview?: { beforeSnapshot?: Snapshot; afterSnapshot?: Snapshot } }>(changes.get, { id, includePreview: true });
  const before = new Set(paragraphs(preview?.beforeSnapshot));
  const lines = paragraphs(preview?.afterSnapshot).map(text => ({ text, fresh: !before.has(text) }));
  const old = new Set(table(preview?.beforeSnapshot).map(cells => cells.join("\t")));
  const now = table(preview?.afterSnapshot);
  const rows = now.map(cells => ({ cells: cells.filter((_, column) => now.some(row => row[column])), fresh: !old.has(cells.join("\t")) }));
  // Marked where a few things changed; a page that is new throughout reads better plain.
  const marked = <T extends { fresh?: boolean }>(all: T[], count: number) => {
    const few = all.filter(({ fresh }) => fresh).length * 2 <= all.length;
    const first = all.findIndex(({ fresh }) => fresh);
    const from = first > count - 2 ? first - 1 : 0;
    return all.slice(from, from + count).map(each => ({ ...each, fresh: few && each.fresh }));
  };
  return { lines: marked(lines, 8), rows: marked(rows, 7) };
}
