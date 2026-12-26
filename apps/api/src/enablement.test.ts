import assert from "node:assert/strict";
import { randomUUID } from "node:crypto";
import { test } from "node:test";
import { toolName } from "@open-workspace/core/capability";
import type { TaskView } from "@open-workspace/core/task";
import type { AuditRecord } from "@open-workspace/server-core/audit";
import { accountsServer, type Headers } from "./testing.ts";

/*
 * What each organization has, and what an app may do there (W9): an organization's administrators turn the
 * deployment's services on and off for their people (EXT-11, AT-28, AT-29), administration reaches apps over MCP only
 * once the organization opens it (ADM-06, AT-50), and work an app asked for runs only while its grant stands (AG-04,
 * AT-13).
 */

type Entry = { id: string; availability: { state: string; reason?: string } };
type Mcp = (method: string, params: object, headers: Headers) => Promise<{ body: { result: { tools: { name: string }[]; nextCursor?: string } } }>;

/** Every tool a client is offered, page by page, as a client lists them. */
async function toolNames(mcp: Mcp, headers: Headers) {
  const found: string[] = [];
  let cursor: string | undefined;
  do {
    const { result } = (await mcp("tools/list", cursor ? { cursor } : {}, headers)).body;
    found.push(...result.tools.map((tool) => tool.name));
    cursor = result.nextCursor;
  } while (cursor);
  return found;
}

test("two organizations have different services: each discovers and may call only what it has on (AT-28, AT-29)", async (context) => {
  const { capability, mcp, call, person, organization, app } = await accountsServer(context);
  await organization("other", "Other organization");
  const ada = await person("ada", "admin");
  const bob = await person("bob", "member");
  const cy = await person("cy", "admin", "other");
  const bobs = await app("Bob's assistant", bob);

  // Before: Automation is on for both, and Bob's assistant lists its tools.
  assert.ok((await toolNames(mcp, bobs.headers)).includes("automation_flow_list"));

  // Only an administrator turns a service off, and never one every other stands on.
  assert.equal((await capability("workspace.module.turn", { module: "automation", on: false }, bob)).status, 403);
  const essential = await capability("workspace.module.turn", { module: "files", on: false }, ada);
  assert.deepEqual([essential.status, essential.body.code], [403, "forbidden"]);
  assert.equal((await capability("workspace.module.turn", { module: "nothing", on: false }, ada)).status, 404);
  const [snapshot] = (await capability("workspace.module.list", {}, ada)).body as { revision: string }[];
  assert.ok(snapshot.revision);
  assert.deepEqual((await capability("workspace.module.turn", { module: "automation", on: false, expectedRevision: snapshot.revision }, ada)).body, { module: "automation", on: false });
  assert.equal((await capability("workspace.module.turn", { module: "automation", on: true, expectedRevision: snapshot.revision }, ada)).status, 409);

  // The default organization no longer has it: the catalog says why, MCP leaves its tools out, the page leaves its app out.
  const catalog = (await call("GET", "/workspace-api/capabilities", undefined, bob)).body as Entry[];
  const flows = catalog.find((entry) => entry.id === "automation.flow.list")!;
  assert.equal(flows.availability.state, "not_enabled");
  assert.match(flows.availability.reason!, /turned automation off/);
  assert.equal(catalog.find((entry) => entry.id === "drive.file.list")!.availability.state, "ready");
  const listed = (await toolNames(mcp, bobs.headers));
  assert.ok(!listed.some((name) => name.startsWith("automation_")));
  assert.ok(listed.includes("drive_file_list"));
  assert.deepEqual((await call("GET", "/workspace-api/session", undefined, bob)).body.servicesOff, ["automation"]);
  const modules = (await capability("workspace.module.list", {}, ada)).body as { id: string; on: boolean; essential: boolean }[];
  assert.deepEqual(modules.find((module) => module.id === "automation"), { ...modules.find((module) => module.id === "automation"), on: false, essential: false });
  assert.equal(modules.find((module) => module.id === "files")!.essential, true);

  // A client that kept the old list is refused, with the reason, over MCP and over HTTP alike.
  const old = (await mcp("tools/call", { name: "automation_flow_list", arguments: {} }, bobs.headers)).body.result;
  assert.equal(old.isError, true);
  assert.match(old.content[0].text, /turned automation off/);
  const refused = await capability("automation.flow.list", {}, bob);
  assert.deepEqual([refused.status, refused.body.code], [403, "not_enabled"]);

  // The other organization still has it.
  const other = (await call("GET", "/workspace-api/capabilities", undefined, cy)).body as Entry[];
  assert.equal(other.find((entry) => entry.id === "automation.flow.list")!.availability.state, "ready");
  assert.equal((await capability("automation.flow.list", {}, cy)).status, 200);
  assert.equal((await call("GET", "/workspace-api/session", undefined, cy)).body.servicesOff, undefined);

  // Turned on again, it is back at once.
  await capability("workspace.module.turn", { module: "automation", on: true }, ada);
  assert.equal((await capability("automation.flow.list", {}, bob)).status, 200);
  assert.ok((await toolNames(mcp, bobs.headers)).includes("automation_flow_list"));
});

test("administration is not offered to apps over MCP until the organization opens it, and is then checked call by call (AT-50)", async (context) => {
  const { capability, mcp, person, app } = await accountsServer(context);
  const ada = await person("ada", "admin");
  const bob = await person("bob", "member");
  const adas = await app("Ada's admin tool", ada, "read write administer");
  const bobs = await app("Bob's assistant", bob);

  // By default an administering app does not even see administration over MCP, and cannot call it there.
  // What Admin offers everyone, apps included, is not administration: reading the organization's brand (U4),
  // a member's own effective admin standing (SR-I.2), a member's own personal Takeout (BP37), member
  // self-service file-based export imports (BP53), and member product feedback (BP82).
  const forEveryone = [
    "admin_appearance_get", "admin_appearance_update",
    "admin_brand_get", "admin_brand_color_check", "admin_interface_get", "admin_me",
    "admin_export_personal_sources", "admin_export_personal_create", "admin_export_personal_list", "admin_export_personal_get", "admin_export_personal_cancel",
    "admin_feedback_get", "admin_feedback_list", "admin_feedback_submit",
    "admin_import_cancel", "admin_import_get", "admin_import_list", "admin_import_preview", "admin_import_start",
  ];
  const before = (await toolNames(mcp, adas.headers));
  assert.ok(forEveryone.every((name) => before.includes(name)));
  assert.ok(!before.some((name) => (name.startsWith("admin_") && !forEveryone.includes(name)) || name === "organization_member_update" || name === "identity_client_policy"));
  const hidden = (await mcp("tools/call", { name: "admin_setting_list", arguments: { scope: "organization" } }, adas.headers)).body.result;
  assert.equal(hidden.isError, true);
  assert.match(hidden.content[0].text, /not offered to MCP clients/);

  // An administrator opens it for the organization.
  assert.equal((await capability("admin.setting.change", { key: "workspace.mcpAdministration", value: true, expectedVersion: 0 }, ada)).status, 200);
  const after = (await toolNames(mcp, adas.headers));
  // More than one page of them now, each listed once, in the order of their names (AT-38).
  assert.ok((await mcp("tools/list", {}, adas.headers)).body.result.nextCursor);
  assert.deepEqual(after, [...new Set(after)].sort());
  assert.ok(after.includes("admin_setting_list") && after.includes("organization_member_update") && after.includes("workspace_module_turn"));
  const read = (await mcp("tools/call", { name: "admin_setting_list", arguments: { scope: "organization" } }, adas.headers)).body.result;
  assert.ok(!read.isError, read.content[0].text);
  // The list is longer than one answer: read it to its end.
  let settings = read.content[0].text as string;
  for (let cursor = read.structuredContent?.cursor; cursor;) {
    const page = (await mcp("tools/call", { name: "workspace_result_continue", arguments: { cursor } }, adas.headers)).body.result;
    assert.ok(!page.isError, page.content[0].text);
    settings += page.content[0].text;
    cursor = page.structuredContent?.cursor;
  }
  assert.ok(JSON.parse(settings).some((setting: { key: string }) => setting.key === "workspace.mcpAdministration"));

  const unreviewed = (await mcp("tools/call", { name: "workspace_module_turn", arguments: { module: "automation", on: false } }, adas.headers)).body.result;
  assert.equal(unreviewed.isError, true);
  assert.match(unreviewed.content[0].text, /workspace.module.list/);

  // Seeing the tool is not being allowed to use it: a member's app is refused each call.
  assert.ok((await toolNames(mcp, bobs.headers)).includes("admin_setting_list"));
  const member = (await mcp("tools/call", { name: "workspace_module_turn", arguments: { module: "automation", on: false } }, bobs.headers)).body.result;
  assert.equal(member.isError, true);
  assert.match(member.content[0].text, /Only the organization's administrators/);
});

test("work an app asked for runs only while its grant stands, and stops at its next step once taken back (AT-13, AG-04)", async (context) => {
  const { capability, database, person, app, mcp } = await accountsServer(context, { WORKSPACE_WORKER: "embedded", WORKSPACE_WORKER_INTERVAL: "50" });
  const ada = await person("ada", "admin");
  const adas = await app("Ada's sync", ada);
  const grant = ((await capability("identity.app.list", {}, ada)).body as { grant: string }[])[0].grant;

  // A task as the app left it in the queue: the worker runs it as Ada, through the app.
  async function asked(run: { capability: string; input: object }, grantId = grant, delay = 0, user = "ada") {
    const now = Date.now();
    const id = randomUUID();
    await database.work.tasks.add({
      id, workspace: "default", kind: "workspace.capability.run", queue: "capabilities", priority: "interactive", state: "queued", input: { ...run, channel: "mcp" },
      attempts: 0, maxAttempts: 3, runAfter: now + delay, actor: { id: user, name: user, kind: "person" }, scopes: ["read", "write"],
      requestId: randomUUID(), correlationId: randomUUID(), cancelRequested: false, createdAt: now, grantId,
    });
    return id;
  }
  async function ended(id: string, who: Headers = ada): Promise<TaskView> {
    for (let tries = 0; tries < 100; tries++) {
      const task = (await capability("workspace.task.get", { id }, who)).body as TaskView;
      if (["done", "failed", "cancelled"].includes(task.state)) return task;
      await new Promise((resolve) => setTimeout(resolve, 50));
    }
    throw new Error(`Task ${id} did not end.`);
  }

  const first = await ended(await asked({ capability: "drive.folder.create", input: { name: "Made by a task" } }));
  assert.equal(first.state, "done", JSON.stringify(first));
  // The audit names the app the work was done through.
  const audit = (await capability("admin.audit.list", { capability: "drive.folder.create" }, ada)).body as { delegation?: { name: string }; taskId?: string }[];
  assert.equal(audit[0].delegation?.name, "Ada's sync");
  assert.equal(audit[0].taskId, first.id);

  // Ada takes the access back: what the app asked for and has not run yet stops, and does nothing.
  const waiting = await asked({ capability: "drive.folder.create", input: { name: "Never made" } }, grant, 500);
  assert.equal((await capability("identity.app.revoke", { grant }, ada)).status, 200);
  const stopped = await ended(waiting);
  assert.equal(stopped.state, "failed");
  assert.equal(stopped.error?.code, "forbidden");
  assert.match(stopped.error!.message, /taken back/);
  const names = ((await capability("drive.file.list", {}, ada)).body as { name: string }[]).map((file) => file.name);
  assert.ok(names.includes("Made by a task") && !names.includes("Never made"));
  assert.equal(adas.tokens.token_type, "Bearer");

  // A task of a service the organization turned off stops too, whoever asked.
  const bob = await person("bob", "member");
  const other = await app("Bob's flows", bob);
  const otherGrant = ((await capability("identity.app.list", {}, bob)).body as { grant: string; name: string }[]).find((entry) => entry.name === "Bob's flows")!.grant;
  const list = { capability: "automation.flow.list", input: {} };
  const serviceTask = await asked(list, otherGrant, 1_000, "bob");
  assert.equal((await capability("workspace.module.turn", { module: "automation", on: false }, ada)).status, 200);
  const off = await ended(serviceTask, bob);
  assert.deepEqual([off.state, off.error?.code], ["failed", "not_enabled"]);
  assert.equal((await capability("workspace.module.turn", { module: "automation", on: true }, ada)).status, 200);
  assert.ok((await toolNames(mcp, other.headers)).includes("automation_flow_list"));

  // A suite can also withdraw the same capability while its service stays on.
  const suite = async (enabled: boolean) => {
    const current = await capability("admin.featureSuites.list", {}, ada);
    assert.equal(current.status, 200);
    const changed = await capability("admin.featureSuites.set", {
      suiteId: "automation.flows", enabled, expectedRevision: current.body.revision,
    }, ada);
    assert.equal(changed.status, 200);
  };
  const suiteTask = await asked(list, otherGrant, 1_000, "bob");
  await suite(false);
  const held = await ended(suiteTask, bob);
  assert.deepEqual([held.state, held.error?.code], ["failed", "not_enabled"]);
  assert.ok(!(await toolNames(mcp, other.headers)).includes("automation_flow_list"));
  const cached = await mcp("tools/call", { name: "automation_flow_list", arguments: {} }, other.headers);
  assert.equal(cached.body.result.isError, true);

  // Reactivation restores the member's access but cannot recreate their revoked app grant.
  assert.equal((await capability("identity.app.revoke", { grant: otherGrant }, bob)).status, 200);
  await suite(true);
  assert.equal((await capability(list.capability, {}, bob)).status, 200);
  assert.equal((await capability(list.capability, {}, other.headers)).status, 401);
  const retry = await ended(await asked(list, otherGrant, 0, "bob"), bob);
  assert.deepEqual([retry.state, retry.error?.code], ["failed", "forbidden"]);
});

test("suspended in one organization, a person's apps lapse there and nowhere else (AT-04)", async (context) => {
  const { call, database, person, organization, app } = await accountsServer(context);
  await organization("other", "Other organization");
  const ada = await person("ada", "member");
  const there = await app("Ada's sync", ada);
  // Ada belongs to the other organization too, and has an app there.
  await database.organization.putMember("other", "ada", "member", "active", "test", Date.now());
  assert.equal((await call("PUT", "/workspace-api/session/workspace", { workspace: "other" }, ada)).status, 200);
  const elsewhere = await app("Ada's other sync", ada);
  assert.equal((await call("GET", "/workspace-api/files", undefined, there.headers)).status, 200);

  await database.organization.putMember("default", "ada", "member", "suspended", "test", Date.now());
  assert.equal((await call("GET", "/workspace-api/files", undefined, there.headers)).status, 401);
  assert.equal((await call("GET", "/workspace-api/files", undefined, elsewhere.headers)).status, 200);
});

test("Admin review: SCIM, trusted domains and transport diagnostics grant no other organization settings", async context => {
  const { capability, person, app, mcp } = await accountsServer(context);
  const owner = await person("owner", "admin");
  const reader = await person("reader", "member");
  async function assign(privilege: string) {
    const result = await capability("admin.role.create", { name: "Test " + privilege, privileges: [privilege] }, owner);
    assert.equal(result.status, 200);
    const grant = await capability("admin.role.assignment.assign", {
      roleId: result.body.id, principalKind: "user", principalId: "reader", scopeKind: "organization",
    }, owner);
    assert.equal(grant.status, 200);
    return grant.body.id;
  }
  const list = async (headers: Headers) => {
    const result = await capability("admin.setting.list", { scope: "organization" }, headers);
    assert.equal(result.status, 200);
    return result.body as { key: string; own?: { version: number }; effective: { value?: unknown } }[];
  };
  const changes = [
    { key: "identity.sessionMaxHours", value: 12 },
    { key: "identity.appAccess", value: "trusted" },
    { key: "identity.credentialOverlapHours", value: 12 },
    { key: "organization.trustedDomainsOnly", value: true },
    { key: "identity.requireEncryptedConnections", value: true },
    { key: "notifications.attention.kindOverrides", value: ["identitynotices.bot.revoked:P0:10"] },
  ];
  const before = (await list(owner)).filter(row => changes.some(change => row.key === change.key));
  assert.equal(before.length, changes.length);
  const scim = await assign("identity.scim.manage");
  const rows = await list(reader);
  const key = "identity.scim.ownsDepartmentTree";
  assert.deepEqual(rows.map(row => row.key), [key]);
  const changeTree = { key, value: true, expectedVersion: rows[0].own?.version ?? 0 };
  assert.equal((await capability("admin.setting.preview", changeTree, reader)).status, 200);
  assert.equal((await capability("admin.setting.change", changeTree, reader)).status, 200);
  const saved = (await list(reader))[0];
  assert.equal(saved.effective.value, true);
  assert.equal(saved.own?.version, changeTree.expectedVersion + 1);
  await assign("organization.trusteddomains.manage");
  await assign("identity.transport.read");
  assert.equal((await capability("organization.trusteddomain.list", {}, reader)).status, 200);
  assert.equal((await capability("identity.transport.get", {}, reader)).status, 200);
  assert.equal((await capability("notifications.attention.kinds", {}, reader)).status, 200);
  assert.equal((await capability("admin.setting.change", { key: "workspace.mcpAdministration", value: true, expectedVersion: 0 }, owner)).status, 200);
  const client = await app("Review reader", reader, "read write administer");
  for (const change of changes) {
    const input = { ...change, expectedVersion: before.find(row => row.key === change.key)?.own?.version ?? 0 };
    for (const action of ["admin.setting.preview", "admin.setting.change"]) {
      assert.equal((await capability(action, input, reader)).status, 403, change.key);
    }
    const reply = (await mcp("tools/call", { name: "admin_setting_change", arguments: input }, client.headers)).body.result;
    assert.equal(reply.isError, true, change.key);
  }
  assert.deepEqual((await list(owner)).filter(row => changes.some(change => row.key === change.key)), before);
  assert.equal((await capability("admin.role.assignment.revoke", { id: scim }, owner)).status, 200);
  const stale = { key, value: false, expectedVersion: saved.own?.version };
  assert.equal((await capability("admin.setting.change", stale, reader)).status, 403);
  const denied = (await mcp("tools/call", { name: "admin_setting_change", arguments: stale }, client.headers)).body.result;
  assert.equal(denied.isError, true);
  assert.deepEqual((await list(owner)).find(row => row.key === key), saved);
  const after = await capability("admin.setting.list", { scope: "organization" }, reader);
  assert.ok(after.status === 403 || (after.status === 200 && !after.body.some((row: { key: string }) => row.key.startsWith("identity.scim."))));
});

test("Admin review: an administrator's grant without write cannot change policy through HTTP, default MCP or all tools", async context => {
  const { capability, mcp, person, organization, app } = await accountsServer(context);
  const owner = await person("owner", "owner");
  const reader = await app("Policy reader", owner, "read administer");
  const writer = await app("Policy writer", owner, "read write administer");
  const settings = async () => {
    const result = await capability("admin.setting.list", { scope: "organization" }, owner);
    assert.equal(result.status, 200);
    return result.body as { key: string; own?: { version: number }; effective: { value?: unknown } }[];
  };
  const policy = "workspace.mcpAdministration";
  const enable = async (value: boolean, expectedVersion: number) => {
    const result = await capability("admin.setting.change", { key: policy, value, expectedVersion }, owner);
    assert.equal(result.status, 200);
    return result.body.own.version as number;
  };
  const reads: [string, object][] = [
    ["notifications.notice.list", {}], ["workspace.module.list", {}],
    ["admin.indexing.get", { module: "drive" }], ["admin.setting.list", { scope: "organization" }],
    ["organization.trusteddomain.list", {}], ["identity.transport.get", {}],
    ["admin.featureSuites.list", {}], ["notifications.attention.kinds", {}],
  ];
  const before = await toolNames(mcp, writer.headers);
  assert.ok(!before.includes("admin_setting_change"));
  assert.ok(before.includes("notifications_notice_list"));
  const version = await enable(true, 0);
  const all = await toolNames(mcp, reader.headers);
  const writable = await toolNames(mcp, writer.headers);
  const core = "/workspace-api/mcp";
  const standard = await toolNames((method, params, headers) => mcp(method, params, headers, core), reader.headers);
  const invoke = async (id: string, input: object, headers: Headers, path?: string) =>
    (await mcp("tools/call", { name: toolName(id), arguments: input }, headers, path)).body.result;
  const snapshots: unknown[] = [];
  for (const [read, query] of reads) {
    assert.ok(all.includes(toolName(read)), read);
    assert.ok(!standard.includes(toolName(read)), read);
    const direct = await capability(read, query, owner);
    assert.equal(direct.status, 200, read);
    snapshots.push(direct.body);
    for (const path of [core, "/workspace-api/mcp?toolsets=all"]) {
      const response = await invoke(read, query, reader.headers, path);
      assert.ok(!response.isError, read);
      let text = response.content[0].text as string;
      for (let cursor = response.structuredContent?.cursor; cursor;) {
        const page = await invoke("workspace.result.continue", { cursor }, reader.headers, path);
        assert.ok(!page.isError, read);
        text += page.content[0].text;
        cursor = page.structuredContent?.cursor;
      }
      assert.deepEqual(JSON.parse(text), direct.body, read);
    }
  }
  const initial = await settings();
  const writes: [string, object][] = [
    ["notifications.notice.send", { audience: { kind: "organization" }, title: "Restricted", text: "Never sent", channels: ["bell"] }],
    ["workspace.module.turn", { module: "office", on: false }],
    ["admin.indexing.change", { module: "drive", enabled: false, expectedVersion: 0 }],
    ["admin.featureSuites.set", { suiteId: "projects.core", enabled: false }],
    ["admin.setting.change", { key: "identity.sessionMaxHours", value: 12, expectedVersion: 0 }],
    ["admin.setting.change", { key: "organization.trustedDomainsOnly", value: true, expectedVersion: 0 }],
    ["admin.setting.change", { key: "identity.requireEncryptedConnections", value: true, expectedVersion: 0 }],
    ["admin.setting.change", { key: "notifications.attention.kindOverrides", value: ["identitynotices.bot.revoked:P0:10"], expectedVersion: 0 }],
  ];
  for (const [write, change] of writes) {
    assert.ok(writable.includes(toolName(write)), write);
    assert.ok(!all.includes(toolName(write)), write);
    const direct = await capability(write, change, reader.headers);
    assert.equal(direct.status, 403, write);
    assert.equal(direct.body.code, "forbidden", write);
    for (const path of [core, "/workspace-api/mcp?toolsets=all"]) {
      assert.equal((await invoke(write, change, reader.headers, path)).isError, true, write);
    }
  }
  assert.deepEqual(await settings(), initial);
  for (const [index, [id, input]] of reads.entries()) {
    assert.deepEqual((await capability(id, input, owner)).body, snapshots[index], id);
  }
  // Existing credentials and previously selected tools must honor a narrower client policy immediately.
  const restricted = await app("Drive reader", owner, "read write administer");
  assert.ok(!(await invoke("admin.featureSuites.list", {}, restricted.headers)).isError);
  const restrict = (everyone: boolean) => capability("identity.client.policy", {
    id: restricted.client, policy: "trusted", rules: { audience: { everyone }, readOnly: true, allowedToolsets: ["drive"] },
  }, owner);
  assert.equal((await restrict(true)).status, 200);
  const remaining = await toolNames(mcp, restricted.headers);
  assert.ok(remaining.includes("drive_file_list"));
  assert.ok(!remaining.includes("drive_folder_create"));
  for (const [id, input] of [...reads, ...writes]) {
    assert.ok(!remaining.includes(toolName(id)), id);
    assert.equal((await capability(id, input, restricted.headers)).status, 403, id);
    assert.equal((await invoke(id, input, restricted.headers)).isError, true, id);
  }
  assert.equal((await capability("drive.file.list", {}, restricted.headers)).status, 200);
  assert.equal((await restrict(false)).status, 200);
  assert.equal((await capability("drive.file.list", {}, restricted.headers)).status, 403);
  assert.equal((await mcp("tools/list", {}, restricted.headers)).status, 403);
  assert.deepEqual(await settings(), initial);

  // A continuation belongs to one authorized reader. Another grant for the same owner cannot use it.
  const page = await invoke("admin.setting.list", { scope: "organization" }, reader.headers);
  const cursor = page.structuredContent?.cursor;
  assert.ok(cursor);
  assert.equal((await invoke("workspace.result.continue", { cursor }, writer.headers)).isError, true);
  const apps = (await capability("identity.app.list", {}, owner)).body as { name: string; grant: string }[];
  const grant = apps.find(item => item.name === "Policy reader")!.grant;
  assert.equal((await capability("identity.app.revoke", { grant }, owner)).status, 200);
  assert.equal((await mcp("tools/call", {
    name: "workspace_result_continue", arguments: { cursor },
  }, reader.headers)).status, 401);
  for (const [read, query] of reads) {
    assert.equal((await capability(read, query, reader.headers)).status, 401, read);
    assert.equal((await mcp("tools/call", { name: toolName(read), arguments: query }, reader.headers)).status, 401, read);
  }

  // Even the same owner with write access to a second organization must review its own state.
  await organization("second", "Second");
  await person("owner", "owner", "second");
  const other = await app("Policy writer", owner, "read write administer", "second");
  const service = (snapshots[1] as { revision: string }[])[0].revision;
  const suite = (snapshots[6] as { revision: string }).revision;
  const stale: [string, object][] = [
    ["workspace.module.turn", { module: "office", on: false, expectedRevision: service }],
    ["admin.featureSuites.set", { suiteId: "projects.core", enabled: false, expectedRevision: suite }],
    ["admin.indexing.change", { module: "drive", enabled: false, expectedVersion: 0, expectedWorkspace: "default" }],
    ...writes.slice(4).map(([id, input]): [string, object] => [id, { ...input, expectedWorkspace: "default" }]),
  ];
  for (const [id, input] of stale) {
    const answer = await capability(id, input, other.headers);
    assert.equal(answer.status, 409, id);
    assert.equal(answer.body.code, "conflict", id);
  }
  const otherSuites = (await capability("admin.featureSuites.list", {}, other.headers)).body;
  assert.equal(otherSuites.workspace, "second");
  assert.ok(otherSuites.enabledSuites.includes("projects.core"));
  assert.deepEqual(await settings(), initial);

  // Only the writer may change this setting. Closing administration invalidates its cached tool.
  const [id, input] = writes[4];
  assert.ok(!(await invoke(id, input, writer.headers)).isError);
  assert.equal((await settings()).find(row => row.key === "identity.sessionMaxHours")?.effective.value, 12);
  const audit = (await capability("admin.audit.list", { capability: id }, owner)).body as AuditRecord[];
  const completed = audit.filter(row => row.delegation && row.outcome === "done");
  assert.equal(completed.length, 1);
  assert.equal(completed[0].delegation?.name, "Policy writer");
  assert.equal(completed[0].actor.id, "owner");
  assert.equal(completed[0].channel, "mcp");
  assert.equal(completed[0].workspace, "default");
  await enable(false, version);
  assert.equal((await invoke(id, { ...input, value: 24, expectedVersion: 1 }, writer.headers)).isError, true);
  assert.equal((await settings()).find(row => row.key === "identity.sessionMaxHours")?.effective.value, 12);
});
