import assert from "node:assert/strict";
import { test } from "node:test";
import type { ExecutionContext } from "@open-workspace/core/context";
import type { CapabilityDefinition } from "@open-workspace/core/capability";
import { WorkspaceError } from "@open-workspace/core/errors";
import { interfaceLanguages } from "@open-workspace/core/localization";
import { productLocalization } from "@open-workspace/server-core/localization";
import { createRegistry } from "@open-workspace/server-core/capabilities";
import { weeklyReport } from "./weekly-report.ts";
import { meetingMaterials } from "./meeting-materials.ts";

function sources(results: Record<string, (input: Record<string, unknown>) => unknown>) {
  const registry = createRegistry();
  registry.register(Object.entries(results).map(([id, answer]) => {
    const definition: CapabilityDefinition = { id, module: id.split(".")[0], version: 1, description: "Read a test source.", kind: "query", effect: "none", execution: "inline",
      input: { type: "object" }, output: {}, channels: ["mcp"], requires: { scopes: ["read"] }, acts: [{ act: "read", resource: "test.fixture" }], openWorld: false, idempotent: true };
    return { definition, run: async (input: Record<string, unknown>, caller: ExecutionContext) => { assert.equal(caller.actor.id, "ada"); return answer(input); } };
  }));
  return registry;
}

test("a private meeting brief cites each readable source and excludes inaccessible minutes and files", async () => {
  const ada: ExecutionContext = { workspace: "acme", actor: { kind: "person", id: "ada", name: "Ada" }, channel: "mcp", requestId: "prepare", scopes: ["read", "write"] };
  const results: Record<string, (input: Record<string, unknown>) => unknown> = {
    "todos.item.list": () => ({ items: [{ id: "t", state: "open", title: "Acme estimate" }, { id: "x", state: "done", title: "Acme closed" }] }),
    "minutes.summary.get": input => {
      if (input.summary === "restricted") throw new WorkspaceError("forbidden", "Private minutes");
      return { state: "ready", you: { export: input.summary !== "read-only" }, structuredResult: [{ kind: "decision", text: input.summary === "read-only" ? "No export" : "Approved phase one" }] };
    },
    "drive.file.read": () => "ignored",
    "chat.message.search": () => ({ results: [{ id: "m", conversation: "c", thread: "root", sender: { id: "bob" }, text: "Review the [price](https://outside.example)." }] }),
    "mail.mailbox.list": () => ({ mailboxes: [{ kind: "personal", address: "ada@example.test", rights: { read: true } }, { kind: "personal", address: "bob@example.test", rights: { read: false } }] }),
    "mail.message.search": input => { assert.equal(input.mailbox, "ada@example.test"); return { messages: [{ id: "em", from: "Acme", subject: "Estimates", preview: "Updated quote" }] }; },
  };
  const registry = sources(results);
  const event = { id: "e", title: "Acme", createdBy: "bob", attendees: [{ id: "ada" }], attachments: [
    { type: "minutes.summary", id: "ok" }, { type: "minutes.summary", id: "restricted" }, { type: "minutes.summary", id: "read-only" },
    { type: "drive.file", id: "plan" }, { type: "drive.file", id: "private" },
  ] };
  const brief = await meetingMaterials({ registry, origin: "https://workspace.example", documents: {
    metadata: async (_caller, id) => id === "plan" ? { id, kind: "doc", name: "Specification", mine: false } : undefined,
  } }, ada, event, "2026-12-03T10:00:00.000Z");
  for (const link of ["/meet/minutes/ok/0", "/calendar/tasks/item/t", "/file/plan", "/chat/c/c/t/root/m/m", "/mail/ada%40example.test/all/em"])
    assert.ok(brief.text.includes("https://workspace.example/#" + link), link);
  for (const text of ["Approved phase one", "Acme estimate", "Updated quote", "Specification"]) assert.ok(brief.text.includes(text));
  assert.doesNotMatch(brief.text, /No export|Private minutes|restricted|file\/private|Acme closed|\]\(https:\/\/outside/);
});

test("meeting follow-up needs one active project and skips completed work", async () => {
  const context: ExecutionContext = { workspace: "acme", actor: { kind: "person", id: "ada", name: "Ada" }, channel: "mcp", requestId: "progress", scopes: ["read"] };
  const event = { id: "e", calendar: "team", title: "Review", createdBy: "ada", attendees: [], attachments: [] };
  const goals = [
    { id: "delivery", state: "active", boundResources: [{ type: "calendar.calendar", id: "team" }] },
    { id: "other", state: "archived", boundResources: [{ type: "calendar.event", id: "e" }] },
  ];
  let reads = 0;
  const registry = sources({
    "projects.identity.me": input => {
      assert.deepEqual(input.bindingTargets, [{ type: "calendar.event", id: "e" }, { type: "calendar.calendar", id: "team" }]);
      return { activeGoals: goals };
    },
    "projects.project.get": input => {
      reads++;
      assert.equal(input.projectId, "delivery");
      return { id: "delivery", title: "Delivery", state: "active", bindings: [
        { title: "Already sent", taskSchedule: { state: "done", overdue: true } },
        { title: "Dropped", taskSchedule: { state: "dismissed", overdue: true } },
        { title: "Verify", taskSchedule: { state: "open", overdue: false } },
        { title: "Confirm delivery", taskSchedule: { state: "open", overdue: false, due: { date: "2026-12-04" } } },
      ], plan: { milestones: [
        { title: "Launch", date: "2026-12-10", done: false },
        { title: "Design", date: "2026-11-02", done: true },
        { title: "Handover", date: "2026-12-03", done: false },
      ] } };
    },
  });
  const prepare = () => meetingMaterials({ registry }, context, event, "2026-12-03T10:00:00.000Z");
  const brief = await prepare();
  assert.match(brief.points[1].text, /Delivery.*Open tasks 2.*Overdue 0.*Check on Confirm delivery Dec 4, 2026.*Review milestone Handover Dec 3, 2026/);
  assert.doesNotMatch(brief.text, /Already sent|Dropped|Verify|Design|Launch/);
  goals[1].state = "active";
  assert.deepEqual((await prepare()).points.map(item => item.text), ["Review"]);
  assert.equal(reads, 1);
});

test("meeting briefs and weekly reports use the creator’s language and keep names and source links (WSA-024, WAT-07)", async () => {
  const period = { week: "2026-11-30", from: "2026-11-30T00:00:00.000Z", to: "2026-12-06T23:59:59.000Z" };
  const title = "Microsoft 365 · OpenAI";
  const registry = sources({
    "approvals.request.list": input => {
      assert.equal(input.limit, 200);
      return { hasMore: true, items: [{ requester: { id: "ada" }, status: "approved", completedAt: Date.parse(period.from), title, link: "#/approvals/r1" }] };
    },
  });
  for (const { tag } of interfaceLanguages) {
    const context: ExecutionContext = {
      workspace: "acme", actor: { kind: "person", id: "ada", name: "Ada" }, channel: "mcp", requestId: "draft", scopes: ["read"],
      localization: { ...productLocalization, uiLocale: tag, timeZone: "Asia/Tokyo" },
    };
    const event = { id: "e", title, createdBy: "ada", attendees: [], attachments: [] };
    const brief = await meetingMaterials({ registry }, context, event, "2026-12-03T23:00:00.000Z");
    assert.ok(brief.name.endsWith(" · " + title), tag);
    assert.ok(brief.text.includes("#/calendar/day/2026-12-04?event=e&start=2026-12-03T23%3A00%3A00.000Z"), tag);
    assert.match(brief.text, /Dec 4, 2026.*8.*00/);
    const report = await weeklyReport(registry, undefined, context, period);
    assert.ok(report.text.includes("1+"), tag);
    assert.ok(report.text.includes(title + " · #/approvals/r1"), tag);
    if (tag !== "en-US") {
      assert.doesNotMatch(brief.name, /^Meeting preparation/);
      assert.doesNotMatch(report.text, /My requests approved this week|Only the latest/);
    }
    if (tag === "ja-JP") assert.equal(report.name, "週報 · Nov 30, 2026");
  }
});
