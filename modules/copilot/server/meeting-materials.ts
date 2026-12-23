import type { MeetingSummary } from "@open-workspace/core/call-artifacts";
import type { ExecutionContext } from "@open-workspace/core/context";
import { isWorkspaceError } from "@open-workspace/core/errors";
import { conversationRoute, documentRoute } from "@open-workspace/core/navigation";
import { DISCUSSION_EVENT, PROJECT_CAPABILITIES, projectForSchedule, type ProjectIdentitySnapshot, type ProjectRecord } from "@open-workspace/core/projects";
import type { CapabilityRegistry } from "@open-workspace/server-core/capabilities";
import { callerOf, type Documents } from "@open-workspace/server-core/documents";
import type { Events } from "@open-workspace/server-core/events";
import { formatters } from "@open-workspace/intl/format";
import { productLocalization } from "@open-workspace/server-core/localization";
import { copilotMessages } from "./run-messages.ts";
import { dayOf } from "./hours.ts";

export interface BriefEvent {
  id: string; calendar?: string; title: string; description?: string; createdBy: string; hidden?: boolean;
  attendees: { id: string }[]; attachments: { type: string; id: string }[];
  occurrences?: { recurrenceId: string; attendees: { id: string }[] }[];
}

// Source text stays text when it is inserted into an editable Markdown document.
const plain = (value: string) => value.replace(/\s+/g, " ").trim().slice(0, 600).replace(/[\\`*_{}\[\]()<>#!|~:]/g, "\\$&");
const segment = (id: string) => encodeURIComponent(id).replace(/[()]/g, c => c === "(" ? "%28" : "%29");
type Source = { text: string; route: string };

function projectProgress(project: ProjectRecord, date: string, t: Awaited<ReturnType<typeof copilotMessages>>, display: ReturnType<typeof formatters>): Source[] {
  const open = project.bindings.filter(({ taskSchedule }) => taskSchedule?.state === "open" || taskSchedule?.state === "pending");
  const overdue = open.filter(item => item.taskSchedule?.overdue);
  const milestone = project.plan?.milestones.filter(item => !item.done).sort((a, b) => a.date.localeCompare(b.date))[0];
  if (!open.length && !milestone) return [];
  const route = "/projects/p/" + segment(project.id) + "?section=progress";
  const summary = [project.title, t("copilot.meetingPrep.open", { count: open.length }), t("copilot.meetingPrep.overdue", { count: overdue.length })];
  const next = (overdue.length ? overdue : open).filter(item => item.title)
    .sort((a, b) => (a.taskSchedule?.due?.date ?? "9999-12-31").localeCompare(b.taskSchedule?.due?.date ?? "9999-12-31"))[0];
  if (next?.title) {
    const due = next.taskSchedule?.due?.date;
    summary.push([t("copilot.meetingPrep.follow", { title: next.title }), due && display.plainDate(due)].filter(Boolean).join(" "));
  }
  if (milestone) {
    const key = milestone.date <= date ? "copilot.meetingPrep.due" : "copilot.meetingPrep.milestone";
    summary.push(t(key, { title: milestone.title }) + " " + display.plainDate(milestone.date));
  }
  return [{ text: summary.join(" · "), route }];
}

export async function meetingMaterials(options: { registry: Pick<CapabilityRegistry, "definitions" | "execute" | "check">; documents?: Pick<Documents, "metadata">;
  events?: Pick<Events, "list">; origin?: string }, context: ExecutionContext, event: BriefEvent, start: string) {
  const { registry } = options;
  const t = await copilotMessages(context);
  const display = formatters(context.localization ?? productLocalization);
  const available = new Set(registry.definitions().map(definition => definition.id));
  async function read<T>(id: string, input: object): Promise<T | undefined> {
    if (!available.has(id)) return;
    try { return await registry.execute(id, input, context) as T; } catch (error) {
      if (!isWorkspaceError(error) || !["forbidden", "not_found", "not_enabled", "not_configured", "unavailable"].includes(error.code)) throw error;
    }
  }
  const sections: string[] = [], points: Source[] = [];
  const prefix = options.origin ? options.origin.replace(/\/$/, "") + "/#" : "#";
  function section(name: string, items: Source[]) {
    if (!items.length) return;
    if (points.length < 3) points.push({ text: items[0].text.replace(/\s+/g, " ").trim().slice(0, 240), route: items[0].route });
    sections.push("## " + name, ...items.slice(0, 12).map(item => "- " + plain(item.text) + " [" + t("copilot.meetingPrep.source") + "](" + prefix + item.route + ")"), "");
  }
  const title = event.title.trim();
  const topic = title.split(/\s+/).filter(word => !/^(meeting|weekly|review|sync|the|with|about)$/i.test(word)).join(" ") || title;
  const related = (s: string) => !!topic && s.toLowerCase().includes(topic.toLowerCase());
  const date = dayOf(Date.parse(start), context.localization?.timeZone ?? "UTC");
  section(t("copilot.meetingPrep.agenda"), [{ text: title + (event.description ? " — " + event.description : ""), route: "/calendar/day/" + date + "?event=" + segment(event.id) + "&start=" + segment(start) }]);
  if (available.has(PROJECT_CAPABILITIES.goalGet)) {
    const slot = { event: event.id, calendar: event.calendar ?? "" };
    const bindingTargets = [{ type: DISCUSSION_EVENT, id: event.id }];
    if (event.calendar) bindingTargets.push({ type: "calendar.calendar", id: event.calendar });
    const identity = await read<ProjectIdentitySnapshot>(PROJECT_CAPABILITIES.identityMe, { bindingTargets });
    const goal = identity && projectForSchedule(identity.activeGoals, [slot]);
    if (goal) {
      const project = await read<ProjectRecord>(PROJECT_CAPABILITIES.goalGet, { projectId: goal.id, scheduleZone: context.localization?.timeZone ?? "UTC", taskBindingsOnly: true });
      if (project?.state === "active") section(t("copilot.meetingPrep.progress"), projectProgress(project, date, t, display));
    }
  }
  const tasks = await read<{ items: { id: string; title: string; state: string; source?: { type: string; id?: string; available: boolean } }[] }>("todos.item.list", { view: "open" });
  const summaries = new Set(event.attachments.filter(link => link.type === "minutes.summary").map(link => link.id));
  const actionItems = tasks?.items.filter(item => item.state === "open" && (related(item.title) || item.source?.id && summaries.has(item.source.id))) ?? [];
  for (const item of actionItems) if (item.source?.type === "minutes.summary" && item.source.available && item.source.id) summaries.add(item.source.id);
  const decisions: Source[] = [];
  if (available.has("minutes.summary.get")) {
    const recent = await options.events?.list({ workspace: context.workspace, type: "minutes.summary.ready", limit: 40 }) ?? [];
    const recentIds = recent.map(entry => (entry.data as { summary: string }).summary);
    for (const id of new Set([...summaries, ...recentIds])) {
      const summary = await read<MeetingSummary>("minutes.summary.get", { summary: id });
      if (summary?.state !== "ready" || !summary.you?.export) continue;
      for (const [index, point] of summary.structuredResult.entries()) if (point.kind === "decision" && (summaries.has(id) || related(point.text))) {
        decisions.push({ text: point.text, route: "/meet/minutes/" + segment(id) + "/" + index });
      }
      if (decisions.length >= 12) break;
    }
  }
  section(t("copilot.meetingPrep.decisions"), decisions);
  section(t("copilot.meetingPrep.tasks"), actionItems.map(item => ({ text: item.title, route: "/calendar/tasks/item/" + segment(item.id) })));
  const files: Source[] = [];
  for (const link of event.attachments) if (link.type === "drive.file" && available.has("drive.file.read") && !(await registry.check("drive.file.read", { id: link.id }, context)).refusal) {
    const file = await options.documents?.metadata?.(callerOf(context), link.id);
    if (file) files.push({ text: file.name, route: documentRoute(file.id) });
  }
  section(t("copilot.meetingPrep.files"), files);
  if (topic) {
    const found = await read<{ results: { id: string; conversation: string; thread?: string; sender: { name?: string; id: string }; text: string; removed?: boolean }[] }>("chat.message.search", { query: topic, limit: 8 });
    section(t("copilot.meetingPrep.chat"), (found?.results ?? []).filter(item => !item.removed && item.text).map(item => ({
      text: (item.sender.name ?? item.sender.id) + " — " + item.text, route: conversationRoute(item.conversation) + (item.thread ? "/t/" + segment(item.thread) : "") + "/m/" + segment(item.id),
    })));
    const boxes = await read<{ mailboxes: { address: string; kind: string; state?: string; rights: { read: boolean } }[] }>("mail.mailbox.list", {});
    const mail: Source[] = [];
    for (const box of boxes?.mailboxes ?? []) if (box.kind === "personal" && box.rights.read && box.state !== "reconnect") {
      const messages = await read<{ messages: { id: string; subject: string; from: string; preview?: string }[] }>("mail.message.search", { mailbox: box.address, folder: "all", text: topic, limit: 5 });
      for (const message of messages?.messages ?? []) mail.push({ text: message.from + " — " + message.subject + (message.preview ? " — " + message.preview : ""),
        route: "/mail/" + segment(box.address) + "/all/" + segment(message.id) });
    }
    section(t("copilot.meetingPrep.mail"), mail);
  }
  const when = display.dateTime(start, { year: "numeric", month: "short", day: "numeric", hour: "numeric", minute: "2-digit", timeZoneName: "short" });
  return { points, kind: "smartdoc", name: t("copilot.meetingPrep.brief") + " · " + title, text: ["# " + plain(title), plain(when), "", ...sections].join("\n") };
}
