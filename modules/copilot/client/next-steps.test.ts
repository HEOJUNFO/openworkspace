import assert from "node:assert/strict";
import { test } from "node:test";
import type { AgentNotice } from "@open-workspace/copilot-contracts";
import type { ProjectRecord } from "@open-workspace/core/projects";
import { receiptKey, reminderItems } from "./reminder-items.ts";
import { contactFor, currentSource, dashboard, focusOf, linkedFiles, suggestions, type ProjectReview } from "./next-steps.ts";

const notice: AgentNotice = { id: "review", title: "Follow-up", at: 1, kind: "work" };
const project: ProjectReview = {
  id: "a", title: "Supplies", items: [{ kind: "milestone", date: "2026-12-19", count: 1, title: "Launch", openTask: { id: "t", title: "Order desks" } }],
};

test("one notification only offers current work in its delivery, including quiet updates", () => {
  const replacement: AgentNotice = { ...notice, id: "new", projects: [
    { ...project, reminder: notice.id, steps: ["report", "mail"] },
    { ...project, id: "b", steps: ["contract"] },
  ] };
  const [row] = reminderItems([replacement], notice.id);
  assert.deepEqual(row.plan, ["report", "mail"]);
  assert.equal(row.source.id, "new");
  assert.equal(row.source.project?.id, "a");
  assert.deepEqual(reminderItems([replacement], "new").map(r => r.source.project?.id), ["b"]);
  assert.notEqual(receiptKey("alice", row), receiptKey("bob", row));
  assert.notEqual(receiptKey("alice", row), receiptKey("alice", { ...row, plan: ["report"] }));
  assert.deepEqual(reminderItems([], notice.id), []);
  assert.deepEqual(reminderItems([{ ...notice, projects: [{ ...project, steps: [] }] }], notice.id)[0].plan, []);
});

test("an urgent time block comes before another project's draft without duplicating the block", () => {
  const block = { start: "09:30", end: "10:00", timeZone: "UTC", startAt: "2026-12-18T09:30:00Z", endAt: "2026-12-18T10:00:00Z" };
  const delivery: AgentNotice = { ...notice, projects: [
    { ...project, id: "b", steps: ["contract"] },
    { ...project, steps: [] },
  ], agenda: [
    { projectId: "a", taskId: "rush", title: "Order desks", version: 1, block },
    { projectId: "b", taskId: "later", title: "Check terms", version: 2, block: {
      ...block, start: "10:00", end: "10:30", startAt: block.endAt, endAt: "2026-12-18T10:30:00Z",
    } },
  ] };
  const rows = reminderItems([delivery], delivery.id);
  assert.deepEqual(rows.map(row => row.slot?.taskId ?? row.plan[0]), ["rush", "contract", "later"]);
});

test("the daily reminder keeps live tasks and the project covering one task after its sibling is completed", () => {
  const daily = ["Budget", "Inventory", "Other"].map((id, index) => ({
    ...notice, id, todo: { id, title: id }, dueGroup: index < 2 ? "first-day" : "another-day",
  }));
  assert.deepEqual(reminderItems(daily, "first-day").map(row => row.source.todo?.id), ["Budget", "Inventory"]);
  assert.deepEqual(reminderItems(daily.slice(1), "first-day").map(row => row.source.todo?.id), ["Inventory"]);
  const linked = { ...notice, projects: [{ ...project, dueGroups: ["first-day"] }] };
  assert.deepEqual(reminderItems([linked, ...daily.slice(1)], "first-day").map(row => row.source.project?.id ?? row.source.todo?.id),
    [project.id, "Inventory"]);
});

test("offer the next decision for one notice without inventing another task", () => {
  const source = { ...notice, project };
  assert.equal(focusOf(source), "Order desks");
  assert.equal(suggestions(source)[0], "report");
  assert.equal(suggestions({ ...notice, project: { ...project, routine: "Order desks" } })[0], "flow");
  assert.deepEqual(suggestions({ ...notice, project: { ...project, steps: [] } }), []);
  assert.deepEqual(suggestions({ ...notice, project: { ...project, steps: ["sheet", "report", "mail"] } }), ["sheet", "report", "mail"]);
  assert.equal(suggestions({ ...notice, minutes: { recording: "a", points: [], questions: ["Where?"] } })[0], "form");
  assert.equal(suggestions({ ...notice, minutes: { recording: "a", points: [], unassigned: ["Call supplier"] } })[0], "task");
  assert.equal(currentSource(source, [{ ...notice, projects: [project] }]), true);
  assert.equal(currentSource(source, [{ ...notice, projects: [{ ...project, items: [] }] }]), false);
  assert.equal(currentSource(source, [{ ...notice, projects: [{ ...project, routine: "Other work" }] }]), false);
  assert.equal(currentSource(source, []), false);
});

test("a suggested recipient must still be the task owner and a project participant", () => {
  const record = {
    id: project.id, workspaceId: "w", participants: [{ userId: "u", name: "Ada", email: "ada@example.com" }],
    bindings: [
      { resource: { type: "todos.item", id: "t", workspace: "w" }, taskSchedule: { state: "open", assignee: { id: "u" } } },
      { resource: { type: "drive.file", id: "current", workspace: "w" }, pinnedNativeRevision: 4 },
      { resource: { type: "drive.file", id: "other", workspace: "x" } },
      { resource: { type: "drive.file", id: "current", workspace: "w" }, pinnedNativeRevision: 0 },
    ],
  } as ProjectRecord;
  const other: ProjectReview = { ...project, items: [
    { ...project.items[0], taskId: "t", prerequisite: { id: "mine", title: "Approve budget" } },
    ...project.items,
  ] };
  assert.equal(focusOf({ ...notice, project: other }), "Approve budget");
  assert.equal(contactFor(other, record, "me"), undefined);
  assert.equal(contactFor(project, { ...record, id: "different" }, "me"), undefined);
  assert.equal(contactFor(project, record, ""), undefined);
  assert.equal(contactFor(project, record, "u"), undefined);
  assert.equal(contactFor(project, record, "me")?.email, "ada@example.com");
  assert.equal(contactFor(project, { ...record, participants: [] }, "me"), undefined);
  assert.deepEqual(linkedFiles(record).map(row => row.resource.id), ["current"]);
  assert.equal(contactFor(project, { ...record, bindings: [] }, "me"), undefined);
});

test("dashboard data stays literal", () => {
  const content = dashboard("</title><script>", ["<img src=x>", "A & B"]);
  assert.doesNotMatch(content, /<script>|<img/);
  assert.match(content, /A &amp; B/);
});
