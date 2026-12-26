import assert from "node:assert/strict";
import { test } from "node:test";
import { setTimeout } from "node:timers/promises";
import type { ApprovalRequestDetail } from "@open-workspace/core/approvals";
import type { AttentionItemView } from "@open-workspace/core/attention";
import type { Desk } from "@open-workspace/core/desk";
import type { ProjectRecord } from "@open-workspace/core/projects";
import type { AppliedStarterPack } from "@open-workspace/core/starter-packs";
import { accountsServer } from "./testing.ts";

type Todo = { title: string; state: string; due?: { date: string } };

test("a sample workspace opens with work to do today, in the hours of the person who opens it", async (context) => {
  const server = await accountsServer(context, { WORKSPACE_TESTING: "1", WORKSPACE_WORKER: "embedded", WORKSPACE_WORKER_INTERVAL: "50" });
  const ada = await server.person("ada", "admin");
  const ok = async <T>(id: string, input: object): Promise<T> => {
    const answer = await server.capability(id, input, ada);
    assert.equal(answer.status, 200, `${id}: ${JSON.stringify(answer.body)}`);
    return answer.body as T;
  };
  const refused = await server.capability("organization.starterpack.apply", { packId: "simulated-company", withTeam: true, timeZone: "Mars/Olympus" }, ada);
  assert.equal(refused.body.code, "invalid_input");

  const zone = "Pacific/Auckland";
  const { resources } = await ok<AppliedStarterPack>("organization.starterpack.apply", { packId: "simulated-company", withTeam: true, timeZone: zone, locale: "en-US" });
  const team = resources.team!;

  const waiting = async () => (await ok<{ items: AttentionItemView[] }>("notifications.attention.list", { status: "todo" })).items.filter(({ kind, actions }) => kind === "notifications.request.pending" && actions.length > 0);
  assert.equal((await waiting()).length, 4, "colleagues' requests wait for the person");
  const requests = () => Promise.all(team.requestIds!.map(id => ok<ApprovalRequestDetail>("approvals.request.get", { id })));
  assert.deepEqual((await requests()).map(({ title, status, requesterId }) => [title, status, team.memberIds.includes(requesterId)]),
    ["Translation of the new website", "Lunch for the workshop", "Train tickets for the customer visit", "Two screens for the meeting room"].map(title => [title, "pending", true]),
    "the largest arrives last and is read first");

  assert.equal(team.eventIds.length, 18);
  const meetings = await Promise.all(team.eventIds.map(event => ok<{ title: string; time: { start: string; end: string; timeZone?: string }; recurrence?: string; color?: string }>("calendar.event.get", { event })));
  assert.ok(new Set(meetings.map(({ color }) => color)).size >= 5, "the kinds of work differ in color");
  const timed = meetings.filter(({ time }) => time.start.length > 10);
  assert.equal(timed.length, 17, "one of them, the visit, takes whole days");
  for (const { title, time } of timed) {
    assert.equal(time.timeZone, zone);
    const at = Number(time.start.slice(11, 13));
    assert.ok(at >= 9 && at < 19, time.start);
    assert.doesNotMatch(title, / · Demo|Globex/, "the title says what the meeting is about and nothing else");
  }
  const once = timed.filter(({ recurrence }) => !recurrence).sort((a, b) => a.time.start.localeCompare(b.time.start));
  for (const [i, { title, time }] of once.entries()) if (i) assert.ok(once[i - 1].time.end <= time.start, `${title} begins after the one before it has ended`);

  const projects = await Promise.all([team.projectId, ...team.projectIds!].map(projectId => ok<ProjectRecord>("projects.project.get", { projectId })));
  assert.deepEqual(projects.map(({ plan }) => `${plan!.milestones.filter(({ done }) => done).length} of ${plan!.milestones.length}`), ["1 of 3", "3 of 4", "1 of 4", "2 of 4"], "the projects stand at different points");
  assert.equal(new Set(projects.map(({ ownerId }) => ownerId)).size, 4, "each has somebody else leading it");
  const rooms = await ok<{ id: string; name: string; unread?: number }[]>("chat.conversation.list", {});
  const room = rooms.find(({ id }) => id === team.roomId)!;
  assert.equal(room.name, "New website");
  assert.ok(room.unread, "it has something new to read");

  const desk = () => ok<Desk>("workbench.desk.get", {});
  assert.deepEqual([(await desk()).backdrop, (await desk()).widgets], ["alps", (await desk()).templates.find(({ id }) => id === "everyday")!.widgets], "the sample's desk is the usual one on a picture");
  const { scheduleId } = await ok<{ scheduleId: string }>("projects.project.get", { projectId: team.projectId });
  const { items } = await ok<{ items: Todo[] }>("todos.item.list", { list: scheduleId });
  const today = new Intl.DateTimeFormat("en-CA", { timeZone: zone }).format();
  assert.equal(items.length, 3);
  assert.equal(items.filter(({ state }) => state === "done").length, 1, "the project has begun");
  assert.ok(items.some(({ due }) => due?.date === today), "something is due on the person's own today");

  await ok("organization.starterpack.remove", { packId: "simulated-company" });
  assert.deepEqual((await requests()).map(({ status }) => status), Array(4).fill("withdrawn"));
  assert.deepEqual(await ok<unknown[]>("chat.conversation.list", {}), [], "the messages their requests sent are gone with them");
  assert.deepEqual((await ok<{ goals: ProjectRecord[] }>("projects.project.list", { state: "active" })).goals, []);
  assert.deepEqual([(await desk()).backdrop, (await desk()).isDefault], ["calm", true], "the desk is the ordinary one again");
  // The list of what waits follows the event.
  const until = Date.now() + 10_000;
  while ((await waiting()).length && Date.now() < until) await setTimeout(50);
  assert.deepEqual(await waiting(), [], "nothing is left to decide for people who are gone");
});

test("a desk arranged after the sample was installed stays when the sample goes", async (context) => {
  const server = await accountsServer(context, { WORKSPACE_TESTING: "1", WORKSPACE_WORKER: "embedded", WORKSPACE_WORKER_INTERVAL: "50" });
  const ada = await server.person("ada", "admin");
  const ok = async <T>(id: string, input: object): Promise<T> => {
    const answer = await server.capability(id, input, ada);
    assert.equal(answer.status, 200, `${id}: ${JSON.stringify(answer.body)}`);
    return answer.body as T;
  };
  await ok("organization.starterpack.apply", { packId: "simulated-company", withTeam: true, locale: "en-US" });
  const { version, widgets } = await ok<Desk>("workbench.desk.get", {});
  const mine = await ok<Desk>("workbench.desk.update", { widgets: widgets.slice(1), expectedVersion: version });
  await ok("organization.starterpack.remove", { packId: "simulated-company" });
  assert.deepEqual(await ok<Desk>("workbench.desk.get", {}), mine);

  // Whoever has a desk of their own already keeps it through all of it.
  const { resources } = await ok<AppliedStarterPack>("organization.starterpack.apply", { packId: "simulated-company", withTeam: true, locale: "en-US" });
  assert.deepEqual(await ok<Desk>("workbench.desk.get", {}), mine);

  // Neither a colleague removed by hand nor an app turned off since keeps the sample here.
  const projects = () => ok<{ goals: ProjectRecord[] }>("projects.project.list", { state: "active" });
  const leader = (await projects()).goals.find(({ id }) => id === resources.team!.projectIds![0])!.ownerId;
  await ok("organization.member.remove", { userId: leader });
  await ok("admin.setting.change", { key: "workspace.servicesOff", value: ["approvals"], expectedVersion: 0 });
  await ok("organization.starterpack.remove", { packId: "simulated-company" });
  assert.deepEqual((await projects()).goals, []);
});
