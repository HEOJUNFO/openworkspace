import assert from "node:assert/strict";
import test from "node:test";
import type { ExecutionContext } from "@open-workspace/core/context";
import { WorkspaceError } from "@open-workspace/core/errors";
import type { EventEnvelope, EventStorageDays } from "@open-workspace/core/event";
import { deriveContext } from "@open-workspace/intl/context";
import { pageBudget } from "@open-workspace/server-core/agent-access";
import { memoryAudit } from "@open-workspace/server-core/audit";
import { memoryOutbox } from "@open-workspace/server-core/events/repository";
import { textCost } from "@open-workspace/server-core/models";
import { personalHistory } from "./history.ts";

const person: ExecutionContext = {
  workspace: "default", role: "member", actor: { id: "ada", kind: "person", name: "Ada" },
  scopes: ["read"], channel: "http", requestId: "read",
};
const time = "2026-12-14T09:00:00.000Z";
const at = Date.parse(time);
const range = { from: at, to: at + 1 };

interface Named { title: string; date: string; link: string; same?: number }
interface Summary { firstDay: string; lastDay: string; timeZone: string; partial: string[]; work: { source: string; action: string; count: number; earlier: number; latest: Named[] }[] }
const zoned = (timeZone: string): ExecutionContext => ({ ...person, localization: deriveContext({ uiLocale: "en-US", formatLocale: "en-US", timeZone }).context });

function fixture(now = at, days: EventStorageDays = 90, chat = false) {
  const audit = memoryAudit();
  const events = memoryOutbox();
  const [history, summary] = personalHistory({
    audit, events, now: () => now, retention: async workspace => { assert.equal(workspace, person.workspace); return days; },
    registry: {
      async execute(id, input, context) {
        assert.equal(context.actor, person.actor);
        const long = (prefix: string) => Array.from({ length: 40 }, (_, i) => ({ id: prefix + i, name: i + "\u5ba1".repeat(100) }));
        if (id === "todos.item.list") return { items: [...long("long"), { id: "one", title: "Sign the lease", state: "done" }, { id: "again", title: "Read the contract", state: "open" }] };
        if (id === "drive.file.list") return [...long("long"), ...long("longer"), { id: "doc", name: "Budget" }, { id: "sample", firstDaySample: true }, ...Array.from({ length: 90 }, (_, i) => ({ id: "file" + i, name: i < 60 ? "Scan " + i : "Untitled" }))];
        if (id === "chat.conversation.list" && chat) return [...long("long"), { id: "direct", name: "", people: [{ id: "ada", name: "Ada" }, { id: "grace", name: "Grace" }] }];
        if (id === "approvals.request.get") {
          if ((input as { id: string }).id === "private") throw new WorkspaceError("forbidden", "Access revoked");
          return { title: (input as { id: string }).id.startsWith("long") ? (input as { id: string }).id + "\u5ba1".repeat(100) : "Renewal" };
        }
        throw new WorkspaceError("not_enabled", "Module unavailable");
      },
    },
  });
  async function publish(id: string, type: string, data: EventEnvelope["data"], change: Partial<EventEnvelope> = {}) {
    await events.add({
      id, specversion: "1.0", source: "/workspaces/default/modules/todos", type, subject: id,
      time, datacontenttype: "application/json", data, typeversion: 1,
      workspace: person.workspace, module: "todos", resourcetype: "todos.item", actorid: person.actor.id,
      actorkind: "person", requestid: id, correlationid: id, causationid: id, ...change,
    }, at);
  }
  return {
    audit, publish, list: (sources: string[]) => history.run({ ...range, sources }, person),
    summarize: (start: string, end: string, timeZone = "UTC", sources?: string[]) =>
      summary.run({ start, end, ...sources && { sources } }, zoned(timeZone)) as Promise<Summary>,
  };
}

test("only the person's own confirmed completions on readable resources are counted", async () => {
  const { audit, publish, list } = fixture();
  const complete = "todos.item.completed";
  await publish("ok", complete, { item: "one" });
  await publish("other", complete, { item: "one" }, { actorid: "another" });
  await publish("unrelated", complete, { item: "one" }, { workspace: "another" });
  await publish("gone", complete, { item: "two" });
  await publish("skipped", complete, { item: "one", skipped: true });
  await publish("agent", complete, { item: "one" });
  await audit.add({
    ...person, at, id: "entry", requestId: "agent", outcome: "done", capability: "todos.item.complete", actedBy: "agent",
  });
  await publish("unreadable", "approvals.request.created", { requestId: "private", requesterId: "ada" });
  await publish("approved", "approvals.request.decided", { requestId: "public", decidedBy: "ada" });
  await publish("chat", "chat.message.created", { sender: "ada", conversation: "room" });
  assert.deepEqual(await list(["tasks", "approvals", "chat"]), {
    retentionDays: 90, facts: [
      { source: "tasks", id: "one", action: "completed", at },
      { source: "approvals", id: "public", title: "Renewal", action: "decided", at },
    ],
    partial: ["chat"],
  });
});

test("old, unambiguous audit facts supplement retained events without double-counting or implying coverage", async () => {
  const { audit, publish, list } = fixture(at + 31 * 86400000);
  const record = {
    ...person, at, id: "entry", requestId: "create", outcome: "done" as const, capability: "office.document.create",
    operation: { resource: { workspace: person.workspace, type: "drive.file", id: "doc" } },
  };
  await audit.add(record);
  await audit.add({ ...record, id: "refused", requestId: "refused", outcome: "forbidden" });
  const expected = { retentionDays: 90, facts: [{ source: "drive", id: "doc", action: "created", at }], partial: ["drive"] };
  assert.deepEqual(await list(["drive"]), expected);
  await publish("create", "files.file.created", { id: "doc" });
  await publish("intro", "files.file.created", { id: "sample" });
  assert.deepEqual(await list(["drive"]), { ...expected, partial: [] });
});

test("a full page of unrelated events cannot hide earlier work in the same millisecond", async () => {
  const { publish, list } = fixture();
  await publish("first", "todos.item.completed", { item: "one" });
  for (let i = 0; i < 500; i++) await publish("later" + i, "files.file.saved", { id: "doc" });
  assert.deepEqual(await list(["tasks"]), {
    retentionDays: 90, facts: [{ source: "tasks", id: "one", action: "completed", at }], partial: [],
  });
});

test("changing the effective window limits even a retained event or a successful audit entry", async () => {
  for (const days of [30, 90, 180, 365] as const) {
    const { publish, list, audit } = fixture(at + 60 * 86400000, days);
    await publish("one", "todos.item.completed", { item: "one" });
    await audit.add({ ...person, id: "missed", at, requestId: "expired", outcome: "done", capability: "chat.message.send" });
    assert.deepEqual(await list(["tasks", "chat"]), {
      retentionDays: days,
      facts: days === 30 ? [] : [{ id: "one", source: "tasks", at, action: "completed" }],
      partial: days === 30 ? ["tasks", "chat"] : ["chat"],
    });
    assert.deepEqual(await list([]), { retentionDays: days, facts: [], partial: [] });
  }
});

test("a summary counts each item once per action, names it, and leaves out what is open again", async () => {
  const { publish, summarize } = fixture(at, 90, true);
  await publish("done", "todos.item.completed", { item: "one" });
  await publish("reopened", "todos.item.completed", { item: "again" });
  await publish("made", "files.file.created", { id: "file1" });
  await publish("first save", "files.file.saved", { id: "file1" });
  await publish("save", "files.file.saved", { id: "doc" });
  await publish("save again", "files.file.saved", { id: "doc" });
  await publish("decided", "approvals.request.decided", { requestId: "public", decidedBy: "ada" });
  await publish("said", "chat.message.created", { sender: "ada", conversation: "direct" });
  const date = "2026-12-14";
  const { work, partial, timeZone } = await summarize("2026-12-14", "2026-12-15");
  assert.deepEqual({ partial, timeZone }, { partial: [], timeZone: "UTC" });
  // Results come first, whatever happened last.
  assert.deepEqual(work.map(({ source }) => source), ["tasks", "approvals", "drive", "drive", "chat"]);
  assert.deepEqual(new Map(work.map(({ source, action, ...rest }) => [source + "." + action, rest])), new Map(Object.entries({
    "tasks.completed": { count: 1, earlier: 0, latest: [{ title: "Sign the lease", date, link: "#/tasks/item/one" }] },
    "approvals.decided": { count: 1, earlier: 0, latest: [{ title: "Renewal", date, link: "#/approvals/public" }] },
    "drive.created": { count: 1, earlier: 0, latest: [{ title: "Scan 1", date, link: "#/file/file1" }] },
    "drive.edited": { count: 1, earlier: 0, latest: [{ title: "Budget", date, link: "#/file/doc" }] },
    "chat.sent": { count: 1, earlier: 0, latest: [{ title: "Grace", date, link: "#/chat/c/direct" }] },
  })));
  assert.deepEqual((await summarize("2026-12-14", "2026-12-15", "UTC", ["chat"])).work.map(({ source }) => source), ["chat"]);
});

test("the dates of a summary are the days of the caller's time zone", async () => {
  const { publish, summarize } = fixture();
  // 09:00 in UTC is still the evening before in Honolulu.
  await publish("done", "todos.item.completed", { item: "one" });
  assert.equal((await summarize("2026-12-14", "2026-12-15", "Asia/Shanghai")).work[0].latest[0].date, "2026-12-14");
  await assert.rejects(summarize("2026-12-14", "2026-12-15", "Pacific/Honolulu"), /valid work activity range/);
  const { work, firstDay, lastDay } = await summarize("2026-12-07", "2026-12-14", "Pacific/Honolulu");
  assert.deepEqual([work[0].latest[0].date, firstDay, lastDay], ["2026-12-13", "2026-12-07", "2026-12-13"]);
  await assert.rejects(summarize("2026-12-14", "2026-12-14"), /day after the last/);
});

test("many files hide no task, one name is one line, and what is not listed is counted", async () => {
  const { publish, summarize } = fixture();
  await publish("done", "todos.item.completed", { item: "one" });
  for (let i = 0; i < 90; i++) await publish("made" + i, "files.file.created", { id: "file" + i });
  const answer = await summarize("2026-12-14", "2026-12-15");
  const [tasks, files] = answer.work;
  assert.equal(tasks.latest[0].title, "Sign the lease");
  assert.equal(files.count, 90);
  assert.ok(files.latest.length > 20);
  assert.equal(files.latest.reduce((sum, { same = 1 }) => sum + same, files.earlier), 90);
  assert.equal(files.latest.find(({ title }) => title === "Untitled")?.same ?? 30, 30);
  // An assistant is given one page of an answer at a time, and has left the other pages unread.
  assert.ok(textCost(JSON.stringify(answer)) <= pageBudget);
});

test("the longest names in every kind of work still fit one page", async () => {
  const { publish, summarize } = fixture(at, 90, true);
  for (let i = 0; i < 40; i++) {
    await publish("task" + i, "todos.item.completed", { item: "long" + i });
    await publish("made" + i, "files.file.created", { id: "long" + i });
    await publish("saved" + i, "files.file.saved", { id: "longer" + i });
    await publish("said" + i, "chat.message.created", { sender: "ada", conversation: "long" + i });
    await publish("created" + i, "approvals.request.created", { requesterId: "ada", requestId: "long" + i });
    await publish("decided" + i, "approvals.request.decided", { decidedBy: "ada", requestId: "long" + i });
    await publish("returned" + i, "approvals.request.returned", { returnedBy: "ada", requestId: "long" + i });
  }
  const answer = await summarize("2026-12-14", "2026-12-15");
  assert.equal(answer.work.length, 7);
  for (const { source, action, count, latest } of answer.work) {
    assert.equal(count, 40, source + action);
    assert.ok(latest.length, source + action);
    assert.ok(latest.every(({ title }) => title.length === 80 && title.endsWith("\u2026")));
  }
  assert.ok(textCost(JSON.stringify(answer)) <= pageBudget);
});

test("a summary says which sources are incomplete before the organization's window", async () => {
  const { publish, summarize } = fixture(at, 30);
  await publish("done", "todos.item.completed", { item: "one" });
  const { partial, work } = await summarize("2026-10-01", "2026-12-15", "UTC", ["tasks"]);
  assert.deepEqual([partial, work[0].count], [["tasks"], 1]);
});
