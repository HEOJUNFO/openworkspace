import assert from "node:assert/strict";
import { test } from "node:test";
import type { ApprovalHubItem } from "@open-workspace/core/approvals";
import type { OntologyMappingState, OwnedDefinitions } from "@open-workspace/core/knowledge";
import type { WorkspaceRequest } from "@open-workspace/core/request";
import { startTestPostgres } from "@open-workspace/database/testing/postgres";
import { installed } from "./modules.ts";
import { accountsServer } from "./testing.ts";

for (const engine of ["sqlite", "postgres"] as const) test(engine + ": type owner submits a definition and an organization administrator publishes the reviewed change", async t => {
  const pg = engine === "postgres" ? await startTestPostgres() : undefined;
  if (pg) t.after(() => pg.stop());
  const api = await accountsServer(t, {
    WORKSPACE_TESTING: "1", ...(pg && { WORKSPACE_DATABASE: engine, WORKSPACE_DATABASE_URL: await pg.database() }),
  }, installed);
  const admin = await api.person("ada", "owner");
  const another = await api.person("emma", "admin");
  const owner = await api.person("bob", "member");
  const member = await api.person("carol", "member");
  const ok = async <T,>(id: string, input: object, actor = admin): Promise<T> => {
    const out = await api.capability(id, input, actor);
    assert.equal(out.status, 200, id + " " + JSON.stringify(out.body));
    return out.body as T;
  };
  const change = (expectedRevision: number, mappings?: object[]) => ok<OntologyMappingState>("knowledge.ontology.change",
    { expectedWorkspace: "default", expectedRevision, ...(mappings ? { action: "draft", mappings } : { action: "publish" }) });
  const state = () => ok<OntologyMappingState>("knowledge.ontology.settings", {});
  const type = { id: "org.Invoice", kind: "type", source: "Document", ownerId: "bob", description: "Invoice", aliases: ["Bill"], states: ["Held", "Paid"] };
  const other = { ...type, id: "org.Claim", ownerId: "carol", aliases: ["Claim"] };
  await change(0, [type, other]);
  assert.deepEqual((await ok<OwnedDefinitions>("knowledge.ontology.owned", {}, owner)).types, []);
  await change(1);
  const mine = await ok<OwnedDefinitions>("knowledge.ontology.owned", {}, owner);
  assert.deepEqual(mine.types, [{ id: type.id, description: "Invoice", aliases: ["Bill"], states: type.states, watchStates: [] }]);
  const definition = { description: "Invoice", aliases: ["Bill"], states: type.states, watchStates: ["Held"] };
  const submission = { expectedWorkspace: "default", version: 2, id: type.id, definition, reason: "Review holds" };
  const submit = (version = 2, description = "Invoice") => ok<{ id: string }>("knowledge.ontology.submit", {
    ...submission, version, definition: { ...definition, description },
  }, owner);
  assert.notEqual((await api.capability("knowledge.ontology.settings", {}, owner)).status, 200);
  assert.equal((await api.capability("knowledge.ontology.submit", submission, member)).status, 403);
  for (const patch of [{ expectedWorkspace: "another" }, { version: 1 }, { id: other.id }, { ownerId: "carol" },
    { definition: { ...definition, source: "Task" } }, { definition: { ...definition, watchStates: ["Unknown"] } },
    { definition: { ...definition, watchStates: [] } }]) {
    assert.notEqual((await api.capability("knowledge.ontology.submit", { ...submission, ...patch }, owner)).status, 200);
  }
  const first = await submit();
  assert.deepEqual(await submit(), first);
  const decide = (id: string, decision = "approve", actor = admin) => api.capability("workspace.request.decide", { id, decision }, actor);
  assert.notEqual((await decide(first.id, "approve", owner)).status, 200);
  assert.notEqual((await api.capability("workspace.request.get", first, member)).status, 200);
  const hub = await ok<{ items: ApprovalHubItem[] }>("approvals.hub.list", { view: "awaiting_me", kind: "definition" });
  assert.equal(hub.items[0]?.subjectRefId, first.id);
  assert.equal(hub.items[0].canDecide, false);
  const detail = (id: string, actor = admin) => ok<WorkspaceRequest>("workspace.request.get", { id }, actor);
  assert.deepEqual((await detail(first.id)).input?.after, definition);
  assert.equal((await state()).published, 2);
  assert.equal((await decide(first.id, "decline")).status, 200);
  assert.equal((await state()).published, 2);
  const withdrawn = await submit();
  await ok("workspace.request.cancel", withdrawn, owner);
  assert.notEqual((await decide(withdrawn.id)).status, 200);
  const pending = await submit();
  const stale = await submit(2, "Finance invoice");
  const unchanged = { ...other, description: "Unrelated edit" };
  await change(2, [type, unchanged]);
  assert.equal((await decide(pending.id)).status, 409);
  assert.equal((await detail(pending.id)).state, "waiting");
  assert.deepEqual((await state()).mappings, [type, unchanged]);
  await change(3);
  const published = await decide(pending.id);
  assert.equal(published.status, 200, JSON.stringify(published.body));
  assert.equal((await decide(pending.id)).status, 200);
  assert.equal((await detail(pending.id, owner)).state, "approved");
  assert.deepEqual((await state()).mappings, [{ ...type, watchStates: ["Held"] }, unchanged]);
  assert.equal((await decide(stale.id)).status, 409);
  assert.equal((await state()).published, 5);
  const race = await submit(5, "Payment record");
  const results = await Promise.all([decide(race.id), decide(race.id, "decline", another)]);
  assert.equal(results.filter(out => out.status === 200).length, 1);
  const final = await state();
  const approved = (await detail(race.id, owner)).state === "approved";
  assert.equal(final.published, approved ? 6 : 5);
  assert.equal(final.mappings[0].description, approved ? "Payment record" : "Invoice");
  const revoked = await submit(final.published, "Updated invoice");
  await api.person("bob", "guest");
  assert.equal((await decide(revoked.id)).status, 409);
  assert.equal((await detail(revoked.id)).state, "waiting");
  assert.deepEqual(await state(), final);
});
