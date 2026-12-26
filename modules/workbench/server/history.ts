import type { ExecutionContext } from "@open-workspace/core/context";
import { isWorkspaceError, WorkspaceError } from "@open-workspace/core/errors";
import { EVENT_STORAGE_DAYS, type EventStorageDays, type EventEnvelope } from "@open-workspace/core/event";
import { conversationRoute, documentRoute } from "@open-workspace/core/navigation";
import { addDays, calendarDays, type TimeZoneId } from "@open-workspace/intl/time";
import { pageBudget } from "@open-workspace/server-core/agent-access";
import { auditActedByOf, type AuditRecord, type AuditRepository } from "@open-workspace/server-core/audit";
import type { Capability, CapabilityRegistry } from "@open-workspace/server-core/capabilities";
import type { Events } from "@open-workspace/server-core/events";
import { textCost } from "@open-workspace/server-core/models";

const sources = ["drive", "chat", "tasks", "approvals"] as const;
type Source = typeof sources[number];
interface Input { from: number; to: number; sources: Source[] }
interface Fact {
  source: Source;
  action: "created" | "edited" | "sent" | "completed" | "submitted" | "decided" | "returned";
  id: string;
  at: number;
  title?: string;
  /** A completed task that is open again now. */
  reopened?: true;
}
interface Dependencies {
  events: Pick<Events, "list">;
  audit: Pick<AuditRepository, "list">;
  registry: Pick<CapabilityRegistry, "execute">;
  now(): number;
  retention(workspace: string): Promise<EventStorageDays>;
}

const day = 86400000;
const pageSize = 500;
/**
 * An assistant is given one page of an answer at a time and has left the others unread, so a summary is one page.
 * `heads` is what the counts take of it, `kept` what is left to each later kind of work: many files hide no task.
 */
const page = { heads: 400, kept: 160, title: 80 };
/** Results come before the traces of work. */
const reviewed: Source[] = ["tasks", "approvals", "drive", "chat"];
const links: Record<Source, (id: string) => string> = {
  tasks: id => "#/tasks/item/" + encodeURIComponent(id), drive: id => "#" + documentRoute(id),
  approvals: id => "#/approvals/" + encodeURIComponent(id), chat: id => "#" + conversationRoute(id),
};

function eventFact(event: EventEnvelope, me: string): Fact | undefined {
  const data = event.data as Record<string, string | boolean>;
  const at = Date.parse(event.time);
  switch (event.type) {
    case "files.file.created":
    case "files.file.saved":
    case "office.document.committed":
      if (typeof data.id !== "string") return;
      return { source: "drive", id: data.id, at, action: event.type === "files.file.created" ? "created" : "edited" };
    case "chat.message.created":
      if (data.sender === me && typeof data.conversation === "string") {
        return { source: "chat", id: data.conversation, at, action: "sent" };
      }
      return;
    case "todos.item.completed":
      if (!data.skipped && typeof data.item === "string") return { source: "tasks", id: data.item, at, action: "completed" };
      return;
    case "approvals.request.created":
      if (data.requesterId === me && typeof data.requestId === "string") return { source: "approvals", id: data.requestId, at, action: "submitted" };
      return;
    case "approvals.request.decided":
      if (data.decidedBy === me && typeof data.requestId === "string") return { source: "approvals", id: data.requestId, at, action: "decided" };
      return;
    case "approvals.request.returned":
      if (data.returnedBy === me && typeof data.requestId === "string") return { source: "approvals", id: data.requestId, at, action: "returned" };
  }
}

// A successful call alone does not prove a change. Only use an explicit resource and an unambiguous act.
// In particular a successful todos.item.complete can be a skipped occurrence.
function auditedFact(row: AuditRecord): Fact | undefined {
  const resource = row.operation?.resource;
  if (!resource || resource.workspace !== row.workspace) return;
  const { id } = resource;
  const at = row.at;
  if (resource.type === "drive.file" && row.capability === "office.document.create") {
    return { source: "drive", id, at, action: "created" };
  }
  if (resource.type !== "approvals.request") return;
  switch (row.capability) {
    case "approvals.request.create": return { source: "approvals", id, at, action: "submitted" };
    case "approvals.request.decide": return { source: "approvals", id, at, action: "decided" };
    case "approvals.request.return": return { source: "approvals", id, at, action: "returned" };
  }
}

function sourceOfWrite(capability: string): Source | undefined {
  switch (capability) {
    case "todos.item.complete": return "tasks";
    case "chat.message.send": return "chat";
    case "drive.file.create": case "drive.file.save": case "office.document.create": case "office.document.commit": return "drive";
    case "approvals.request.create": case "approvals.request.decide": case "approvals.request.return": return "approvals";
  }
}

async function history(deps: Dependencies, input: Input, context: ExecutionContext) {
  const { actor, workspace } = context;
  if (actor.kind !== "person") throw new WorkspaceError("forbidden", "Personal history requires a person.");
  const now = deps.now();
  const to = Math.min(input.to, now + 1);
  if (input.from >= to || input.to - input.from > (Math.max(...EVENT_STORAGE_DAYS.options) + 1) * day) {
    throw new WorkspaceError("invalid_input", "Choose a valid work activity range.");
  }
  const retentionDays = await deps.retention(workspace);
  const from = Math.max(input.from, now - retentionDays * day);
  const requested = new Set(input.sources);
  const partial = new Set<Source>();
  const assisted = new Set<string>();
  const older = new Map<string, Fact>();
  if (input.from < from) for (const source of requested) partial.add(source);
  const names = new Map<string, string>();
  if (from >= to || !requested.size) return { retentionDays, facts: [], partial: [...partial], names };
  // Even after an increase, only the shortest policy is guaranteed across older deployments.
  // Past that point, match successful writes to retained events before claiming full coverage.
  const guaranteed = now - Math.min(...EVENT_STORAGE_DAYS.options) * day;
  const writes = new Map<string, Source>();
  let before: string | undefined;
  do {
    const rows = await deps.audit.list({
      workspace, actor: actor.id, from, to, outcome: "done", before, limit: pageSize,
      actedBy: from >= guaranteed ? "agent" : undefined,
    });
    for (const row of rows) {
      if (row.workspace !== workspace || row.actor.id !== actor.id || row.actor.kind !== "person" || row.outcome !== "done") continue;
      if (auditActedByOf(row) === "agent") {
        assisted.add(row.requestId);
        continue;
      }
      if (row.at >= guaranteed || row.at < from || row.at >= to) continue;
      const source = sourceOfWrite(row.capability);
      if (source && requested.has(source)) writes.set(row.requestId, source);
      const fact = auditedFact(row);
      if (fact && requested.has(fact.source)) older.set(row.requestId, fact);
    }
    before = rows.length === pageSize ? rows.at(-1)?.id : undefined;
  } while (before);

  const candidates: Fact[] = [];
  do {
    const page = await deps.events.list({ workspace, actorId: actor.id, reader: actor, since: from, until: to, before, limit: pageSize });
    for (const event of page) {
      if (event.workspace !== workspace || event.actorid !== actor.id || event.actorkind !== "person" || assisted.has(event.requestid)) continue;
      if (event.type === "todos.item.completed") writes.delete(event.requestid);
      const fact = eventFact(event, actor.id);
      if (!fact || !requested.has(fact.source) || !(fact.at >= from && fact.at < to)) continue;
      writes.delete(event.requestid);
      older.delete(event.requestid);
      candidates.push(fact);
    }
    before = page.length === pageSize ? page.at(-1)?.id : undefined;
  } while (before);
  for (const source of writes.values()) partial.add(source);
  candidates.push(...older.values());

  // A past action is never an access grant. Re-read under the live principal, even for an old report.
  const read = <T>(id: string, input: object) => deps.registry.execute(id, input, context) as Promise<T>;
  const facts: Fact[] = [];
  for (const source of requested) {
    const rows = candidates.filter(row => row.source === source);
    if (!rows.length) continue;
    try {
      if (source === "approvals") {
        const titles = new Map<string, string>();
        for (const id of new Set(rows.map(row => row.id))) {
          try {
            const request = await read<{ title: string }>("approvals.request.get", { id });
            titles.set(id, request.title);
          } catch (error) {
            if (!isWorkspaceError(error) || !["forbidden", "not_found"].includes(error.code)) throw error;
          }
        }
        for (const row of rows) if (titles.has(row.id)) facts.push({ ...row, title: titles.get(row.id) });
        continue;
      }
      type Item = { id: string; title?: string; name?: string; people?: { id: string; name?: string }[]; state?: string; firstDaySample?: boolean };
      let visible: Item[];
      if (source === "tasks") visible = (await read<{ items: Item[] }>("todos.item.list", { view: "all" })).items;
      else if (source === "chat") visible = await read<Item[]>("chat.conversation.list", {});
      else visible = await read<Item[]>("drive.file.list", {});
      const readable = new Map(visible.filter(row => !row.firstDaySample).map(row => [row.id, row]));
      for (const row of rows) {
        const item = readable.get(row.id);
        if (!item) continue;
        facts.push(item.state === "open" ? { ...row, reopened: true } : row);
        // A direct conversation has no name of its own: it is called by the others in it.
        names.set(row.id, item.title || item.name || (item.people ?? []).filter(({ id }) => id !== actor.id).map(({ name }) => name).filter(Boolean).join(", "));
      }
    } catch {
      partial.add(source);
    }
  }
  for (const { id, title } of facts) if (title) names.set(id, title);
  return { retentionDays, facts, partial: [...partial], names };
}

interface Period { start: string; end: string; sources?: Source[] }
interface Named { title: string; date: string; link: string; same?: number }

/** The same record by dates and item, for a person's question: the statistics of a period without arithmetic on instants. */
async function summary(deps: Dependencies, { start, end, sources: asked = reviewed }: Period, context: ExecutionContext) {
  const timeZone = context.localization?.timeZone ?? "UTC";
  const days = calendarDays(timeZone as TimeZoneId, deps.now());
  if (start >= end) throw new WorkspaceError("invalid_input", "The end is the day after the last one, so it has to come after the start.");
  const { facts, partial, retentionDays, names } = await history(deps, {
    from: days.start(start), to: days.start(end), sources: asked,
  }, context);
  const made = new Set(facts.filter(({ action }) => action === "created").map(({ id }) => id));
  const seen = new Set<string>();
  const groups = new Map<string, { source: Source; action: Fact["action"]; count: number; named: Map<string, Named> }>();
  for (const { source, action, id, at, reopened } of facts.sort((a, b) => b.at - a.at)) {
    // A task that is open again is no result of the period, and the edits of a new file are part of making it.
    if (reopened || action === "edited" && made.has(id)) continue;
    const item = [source, action, id].join();
    if (seen.has(item)) continue;
    seen.add(item);
    const kind = source + "." + action;
    const group = groups.get(kind) ?? { source, action, count: 0, named: new Map() };
    groups.set(kind, group);
    group.count++;
    // Items of one name, such as many new files without a title, are one line.
    const letters = Array.from(names.get(id) ?? "");
    const title = letters.length > page.title ? letters.slice(0, page.title - 1).join("") + "\u2026" : letters.join("");
    const known = group.named.get(title);
    if (known) known.same = (known.same ?? 1) + 1;
    else group.named.set(title, { title, date: days.day(at), link: links[source](id) });
  }
  const present = reviewed.flatMap(source => [...groups.values()].filter(group => group.source === source));
  let room = pageBudget - page.heads;
  const work = present.map(({ source, action, count, named }, index) => {
    const items: Named[] = [];
    let earlier = count;
    for (const item of named.values()) {
      const cost = textCost(JSON.stringify(item));
      if (cost > room - page.kept * (present.length - index - 1)) break;
      room -= cost;
      earlier -= item.same ?? 1;
      items.push(item);
    }
    // Called "named" and "more", they were told to people as "29 unnamed tasks".
    return { source, action, count, latest: items, earlier };
  });
  // The last day itself: read back as an exclusive end, it was told to people as one day too many.
  return { firstDay: start, lastDay: addDays(end, -1), timeZone, retentionDays, partial, work };
}

const summaryOf = (deps: Dependencies): Capability => ({
  definition: {
    id: "workbench.activity.summary", version: 1, module: "workbench", execution: "inline", openWorld: false,
    kind: "query", effect: "none", idempotent: true, requires: { scopes: ["read"] },
    channels: ["http", "mcp", "cli", "automation"], acts: [{ act: "read", resource: "identity.activity" }],
    description: "Summarizes the caller's own work between two dates: tasks completed and still complete, files created and edited, approval requests submitted, decided and returned, and chats posted in. Use it for a review of a day, a week or a month, or for a work report. Tells for each kind of work how many items there are and lists the latest with title, date and link. Only items the caller can read now are included, without the work of their agents. Partial names sources whose record is incomplete.",
    input: {
      type: "object", additionalProperties: false, required: ["start", "end"],
      properties: {
        start: { type: "string", pattern: "^\\d{4}-\\d{2}-\\d{2}$", description: "First day, as 2026-11-30, in the caller's time zone." },
        end: { type: "string", pattern: "^\\d{4}-\\d{2}-\\d{2}$", description: "The day after the last day, as 2026-12-07 for the week that starts on 2026-11-30." },
        sources: { type: "array", minItems: 1, maxItems: 4, items: { type: "string", enum: [...sources] }, description: "What to include. Everything when left out." },
      },
    },
    output: {
      type: "object", required: ["firstDay", "lastDay", "timeZone", "retentionDays", "partial", "work"], additionalProperties: false,
      properties: {
        firstDay: { type: "string" }, lastDay: { type: "string", description: "The last day included." }, timeZone: { type: "string" },
        retentionDays: { type: "integer", description: "How many days back the organization keeps this record." },
        partial: { type: "array", items: { type: "string", enum: [...sources] } },
        work: { type: "array", description: "One entry for each kind of work, results first.", items: {
          type: "object", required: ["source", "action", "count", "latest", "earlier"], additionalProperties: false,
          properties: {
            source: { type: "string", enum: [...sources] }, action: { type: "string" },
            count: { type: "integer", description: "All items of this kind in the period." },
            earlier: { type: "integer", description: "How many earlier items there are besides the latest ones listed here. They have titles too." },
            latest: { type: "array", items: { type: "object", required: ["title", "date", "link"], additionalProperties: false, properties: {
              title: { type: "string" }, date: { type: "string", description: "The last day it happened." }, link: { type: "string" },
              same: { type: "integer", description: "How many items have this same title. One when left out." },
            } } },
          },
        } },
      },
    },
  },
  run: (input, context) => summary(deps, input as unknown as Period, context),
});

export function personalHistory(deps: Dependencies): Capability[] {
  return [{
    definition: {
      id: "workbench.activity.list", version: 1, module: "workbench", execution: "inline", openWorld: false,
      kind: "query", effect: "none", idempotent: true, requires: { scopes: ["read"] },
      channels: ["http", "mcp", "cli", "automation"], acts: [{ act: "read", resource: "identity.activity" }],
      description: "Lists the caller's own recorded actions on currently readable resources in a half-open time interval within the organization’s event storage window. Returns the effective retentionDays even when sources is empty. Excludes identified agent work and skipped tasks. Partial names sources with incomplete coverage.",
      input: {
        type: "object", additionalProperties: false, required: ["from", "to", "sources"],
        properties: {
          from: { type: "integer", minimum: 0, description: "Inclusive start in epoch milliseconds." },
          to: { type: "integer", minimum: 1, description: "Exclusive end in epoch milliseconds. Older ranges are clipped to the organization’s storage window and marked partial." },
          sources: { type: "array", minItems: 0, maxItems: 4, items: { type: "string", enum: [...sources] } },
        },
      },
      output: {
        type: "object", required: ["facts", "partial", "retentionDays"], additionalProperties: false,
        properties: {
          retentionDays: { type: "integer", enum: [...EVENT_STORAGE_DAYS.options] },
          partial: { type: "array", items: { type: "string", enum: [...sources] } },
          facts: { type: "array", items: { type: "object", required: ["source", "action", "id", "at"], additionalProperties: false,
            properties: { source: { type: "string", enum: [...sources] }, action: { type: "string" }, id: { type: "string" },
              at: { type: "integer" }, title: { type: "string" },
              reopened: { type: "boolean", description: "True for a completed task that is open again now." } } } },
        },
      },
    },
    async run(input, context) {
      const { retentionDays, facts, partial } = await history(deps, input as unknown as Input, context);
      return { retentionDays, facts, partial };
    },
  }, summaryOf(deps)];
}
