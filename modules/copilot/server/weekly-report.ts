import type { ApprovalRequestPage } from "@open-workspace/core/approvals";
import type { MeetingSummary } from "@open-workspace/core/call-artifacts";
import type { ExecutionContext } from "@open-workspace/core/context";
import { isWorkspaceError } from "@open-workspace/core/errors";
import type { CapabilityRegistry } from "@open-workspace/server-core/capabilities";
import type { Events } from "@open-workspace/server-core/events";
import { formatters } from "@open-workspace/intl/format";
import { productLocalization } from "@open-workspace/server-core/localization";
import { copilotMessages } from "./run-messages.ts";

type Registry = Pick<CapabilityRegistry, "execute" | "definitions">;
export interface ReportPeriod { week: string; from: string; to: string }
interface Todo { id: string; title: string; owner: { id: string }; assignedTo?: { id: string }; state: string; completedAt?: string; completedBy?: string }
interface File { name: string; mine: boolean; kind: string; modifiedAt: number; firstDaySample?: boolean }
interface Occurrence { title: string; calendar: string; invited?: true; hidden?: true; response?: string }

/** Only the employee's events identify candidates. Each message or decision is read with current permissions. */
async function readRecent<T>(events: Events | undefined, context: ExecutionContext, type: string, period: ReportPeriod,
  read: (data: Record<string, string>) => Promise<T[]>) {
  const results: T[] = [];
  if (!events) return results;
  let before: string | undefined;
  do {
    const page = await events.list({
      workspace: context.workspace, type, before, limit: 100, actorId: context.actor.id, reader: context.actor,
      since: Date.parse(period.from), until: Date.parse(period.to) + 1,
    });
    for (const event of page) {
      if (event.time < period.from) return results;
      if (event.time > period.to || event.actorkind !== "person" || event.actorid !== context.actor.id) continue;
      try { results.push(...await read(event.data as Record<string, string>)); }
      catch (error) {
        if (!isWorkspaceError(error) || !["forbidden", "not_found", "not_enabled"].includes(error.code)) throw error;
      }
    }
    before = page.length === 100 ? page.at(-1)?.id : undefined;
  } while (before);
  return results;
}

/** Report the source's own labels. Activity on a readable colleague's task, calendar or file is not personal work. */
export async function weeklyReport(registry: Registry, events: Events | undefined, context: ExecutionContext, period: ReportPeriod) {
  const available = new Set(registry.definitions().map(entry => entry.id));
  const read = <T>(id: string, input: unknown) => registry.execute(id, input, context) as Promise<T>;
  const me = context.actor.id;
  const t = await copilotMessages(context);
  const from = Date.parse(period.from);
  const to = Date.parse(period.to);
  const outcomes: [string, string[]][] = [];
  const notes: string[] = [];
  const references: [string, string[]][] = [];
  let open: string[] = [];
  if (available.has("todos.item.list")) {
    const { items } = await read<{ items: Todo[] }>("todos.item.list", {});
    const mine = items.filter(item => (item.assignedTo ?? item.owner).id === me);
    const completed = mine.filter(item => item.state === "done" && item.completedBy === me && item.completedAt
      && Date.parse(item.completedAt) >= from && Date.parse(item.completedAt) <= to);
    const task = (item: Todo) => item.title + " · #/tasks/item/" + item.id;
    outcomes.push([t("copilot.secretary.done"), completed.map(task)]);
    open = mine.filter(item => item.state === "open").map(task);
  }
  if (available.has("approvals.request.list")) {
    try {
      const limit = 200;
      const { items, hasMore } = await read<ApprovalRequestPage>("approvals.request.list", {
        view: "sent", state: "approved", completedFrom: from, completedBefore: to + 1, limit,
      });
      const approved = items.filter(item => item.requester.id === me && item.status === "approved"
        && item.completedAt != null && item.completedAt >= from && item.completedAt <= to);
      const heading = t("copilot.secretary.approved", { count: approved.length, more: hasMore ? "yes" : "no" });
      outcomes.push([heading, approved.map(item => item.title + " · " + item.link)]);
      if (hasMore) notes.push(t("copilot.secretary.partial", { limit }));
    } catch (error) {
      if (!isWorkspaceError(error) || !["forbidden", "not_enabled"].includes(error.code)) throw error;
      notes.push(t("copilot.secretary.unavailable"));
    }
  }
  if (available.has("drive.file.list")) {
    const files = await read<File[]>("drive.file.list", {});
    references.push([t("copilot.secretary.documents"), files.filter(file => file.mine && !file.firstDaySample && ["doc", "smartdoc", "sheet", "slide", "base", "board"].includes(file.kind)
      && file.modifiedAt >= from && file.modifiedAt <= to).map(file => file.name)]);
  }
  if (available.has("calendar.event.list") && available.has("calendar.calendar.list")) {
    const calendars = await read<{ id: string; owner: { id: string } }[]>("calendar.calendar.list", {});
    const own = new Set(calendars.filter(calendar => calendar.owner.id === me).map(calendar => calendar.id));
    const { occurrences } = await read<{ occurrences: Occurrence[] }>("calendar.event.list", { from: period.from, to: period.to });
    references.push([t("copilot.secretary.calendar"), occurrences.filter(event => !event.hidden && event.response !== "declined" && (event.invited || own.has(event.calendar))).map(event => event.title)]);
  }
  if (available.has("minutes.summary.get")) {
    const decisions = await readRecent(events, context, "minutes.summary.ready", period, async ({ summary }) => {
      const current = await read<MeetingSummary>("minutes.summary.get", { summary });
      return current.state === "ready" && current.you?.export ? current.structuredResult.filter(item => item.kind === "decision").map(item => item.text) : [];
    });
    references.push([t("copilot.secretary.decisions"), decisions]);
  }
  if (available.has("chat.message.get")) {
    const replies = await readRecent(events, context, "chat.message.created", period, async ({ conversation, message, sender, thread }) => {
      if (!thread || sender !== me) return [];
      const current = await read<{ removed?: boolean; sender: { id: string }; thread?: string; text: string }>("chat.message.get", { conversation, message });
      return current.sender.id === me && current.thread && !current.removed && current.text ? [current.text] : [];
    });
    references.push([t("copilot.secretary.replies"), replies]);
  }
  const name = t("copilot.secretary.report") + " · " + formatters(context.localization ?? productLocalization).plainDate(period.week);
  const lines: string[] = [];
  function section(title: string, entries: string[], level = "#") {
    if (!entries.length) return;
    const bullets = [...new Set(entries)].map(line => "• " + line.replace(/\s+/g, " ").trim());
    lines.push(level + " " + title, ...bullets, "");
  }
  for (const [title, entries] of outcomes) section(title, entries);
  if (!lines.length) lines.push(t("copilot.secretary.unverified"), "");
  if (notes.length) lines.push(...notes, "");
  section(t("copilot.secretary.open"), open);
  if (references.some(([, entries]) => entries.length)) {
    lines.push("# " + t("copilot.secretary.reference"));
    for (const [title, entries] of references) section(title, entries, "##");
  }
  return { kind: "doc", name, text: lines.join("\n") };
}
