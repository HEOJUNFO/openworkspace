import assert from "node:assert/strict";
import { after, test, type TestContext } from "node:test";
import { setTimeout as delay } from "node:timers/promises";
import { type Session } from "@open-workspace/core/api";
import { toolName, type CatalogEntry } from "@open-workspace/core/capability";
import type { EventEnvelope } from "@open-workspace/core/event";
import {
  FEATURE_SUITE_CAPABILITIES,
  FEATURE_SUITE_IDS,
  featureSuitesUpdatedEvent,
  type FeatureSuiteId,
  type ResolvedFeatureSuitesState,
} from "@open-workspace/core/feature-suites";
import { startTestPostgres, type TestPostgres } from "@open-workspace/database/testing/postgres";
import { EVENTS } from "@open-workspace/server-core/events";
import { PLATFORM_API, type ServerModule } from "@open-workspace/server-core/module";
import { installed } from "./modules.ts";
import { accountsServer, type Headers } from "./testing.ts";

const BOT_TOKEN = "fixture-only-bp93-slack-bot-token";
const ORIGIN = "https://workspace.example";

let pg: TestPostgres | undefined;
after(async () => {
  await pg?.stop();
});

async function until<T>(probe: () => Promise<T | false | undefined>, label: string, timeoutMs = 15_000): Promise<T> {
  const deadline = Date.now() + timeoutMs;
  while (Date.now() < deadline) {
    const value = await probe();
    if (value) return value;
    await delay(50);
  }
  throw new Error(`Timed out waiting for ${label}`);
}

async function setupHarness(
  t: TestContext,
  engine: "sqlite" | "postgres",
  options: { worker?: "off" | "embedded"; workerInterval?: string; modules?: string } = {},
) {
  let dbEnv: Record<string, string> = {};
  if (engine === "postgres") {
    pg ??= await startTestPostgres();
    dbEnv = { WORKSPACE_DATABASE: "postgres", WORKSPACE_DATABASE_URL: await pg.database() };
  }
  const capturedEvents: EventEnvelope[] = [];
  const observer: ServerModule = {
    manifest: {
      id: "bp93probe",
      version: "0.1.0",
      platform: PLATFORM_API,
      testing: true,
      requires: [EVENTS],
    },
    start(_ctx, services) {
      const stop = services.get(EVENTS).listen((ev) => {
        capturedEvents.push(ev);
      });
      return { close() { stop(); } };
    },
  };

  const worker = options.worker ?? "off";
  const slackInvitations = new Map<string, string>();
  const ws = await accountsServer(
    t,
    {
      WORKSPACE_TESTING: "1",
      WORKSPACE_URL: ORIGIN,
      WORKSPACE_WORKER: worker,
      ...(worker === "embedded" ? { WORKSPACE_WORKER_INTERVAL: options.workerInterval ?? "200" } : {}),
      ...(options.modules ? { WORKSPACE_MODULES: options.modules } : {}),
      ...dbEnv,
    },
    [...installed, observer],
    {
      async outsideTransport(request) {
        assert.equal(request.headers.authorization, `Bearer ${BOT_TOKEN}`);
        const method = new URL(request.url).pathname;
        if (method === "/api/auth.test") {
          return { status: 200, body: JSON.stringify({ ok: true, user_id: "U0BP93BOT", bot_id: "B0BP93" }) };
        }
        const parsed = JSON.parse(request.body) as { user?: string; text?: string };
        const linkMatch =
          method === "/api/chat.postEphemeral" && parsed.text
            ? /#\/platform-link\/([\w-]{43})$/.exec(parsed.text)
            : null;
        if (linkMatch && parsed.user) {
          slackInvitations.set(parsed.user, linkMatch[1]!);
          return { status: 200, body: JSON.stringify({ ok: true, message_ts: "100.1" }) };
        }
        return { status: 200, body: JSON.stringify({ ok: true, ts: "1800000001.0001" }) };
      },
    },
  );

  const okHttp = async <T,>(id: string, input: object = {}, headers: Headers = {}): Promise<T> => {
    const res = await ws.capability(id, input, headers);
    assert.equal(res.status, 200, `${id} failed (${res.status}): ${JSON.stringify(res.body)}`);
    return res.body as T;
  };

  const listHttpCatalog = async (headers: Headers): Promise<Set<string>> => {
    const res = await ws.call("GET", "/workspace-api/capabilities", undefined, headers);
    assert.equal(res.status, 200, JSON.stringify(res.body));
    return new Set((res.body as CatalogEntry[]).map((entry) => entry.id));
  };

  const listMcpTools = async (headers: Headers, toolsets = "all"): Promise<Set<string>> => {
    const names = new Set<string>();
    const path = `/workspace-api/mcp?toolsets=${toolsets}`;
    let cursor: string | undefined;
    do {
      const res = await ws.mcp("tools/list", cursor ? { cursor } : {}, headers, path);
      assert.equal(res.status, 200, JSON.stringify(res.body));
      const result = (res.body as { result: { tools: { name: string }[]; nextCursor?: string } }).result;
      for (const tool of result.tools) names.add(tool.name);
      cursor = result.nextCursor;
    } while (cursor);
    return names;
  };

  return { ws, okHttp, listHttpCatalog, listMcpTools, capturedEvents, slackInvitations };
}

for (const engine of ["sqlite", "postgres"] as const) {
  test(`BP93 (${engine}): Feature Suites defaults, permissions and workspace isolation, Surface 1 enforcement, cascades & P.3 auto-hide`, { timeout: 180_000 }, async (t) => {
    const { ws, okHttp, listHttpCatalog, listMcpTools, capturedEvents } = await setupHarness(t, engine, { worker: "off" });

    const admin = await ws.person("admin-bp93", "owner", "default");
    await ws.database.accounts.addAdministrator("admin-bp93@example.com", Date.now());
    await ws.database.accounts.claimAdministrator("admin-bp93@example.com", "admin-bp93");
    const member = await ws.person("member-bp93", "member", "default");
    const guest = await ws.person("guest-bp93", "guest", "default");
    const memberAgent = await ws.app("BP93MemberBot", member, "read write");
    // Delegated OAuth/MCP token of an org admin WITHOUT `administer`!
    const delegatedAdminApp = await ws.app("BP93DelegatedAdminNoAdminister", admin, "read write");
    // Second independent workspace for cross-workspace isolation verification.
    await ws.organization("org-b-bp93", "Org B BP93");
    const adminB = await ws.person("admin-bp93-orgb", "owner", "org-b-bp93");

    // 1. Default session & admin.featureSuites.list state (model-free P.3)
    const session0 = (await ws.call("GET", "/workspace-api/session", undefined, admin)).body as Session;
    assert.equal(session0.modelsConfigured, false);
    assert.deepEqual(session0.enabledSuites, ["workspace.core", "automation.flows", "projects.core"]);

    const listed0 = await okHttp<ResolvedFeatureSuitesState>(FEATURE_SUITE_CAPABILITIES.list, {}, admin);
    assert.equal(listed0.modelsConfigured, false);
    assert.equal(listed0.suites.length, FEATURE_SUITE_IDS.length);
    assert.deepEqual(listed0.enabledSuites, ["workspace.core", "automation.flows", "projects.core"]);

    const suiteById = (state: ResolvedFeatureSuitesState, id: FeatureSuiteId) => {
      const found = state.suites.find((s) => s.id === id);
      assert.ok(found, `Missing suite ${id}`);
      return found;
    };
    assert.equal(suiteById(listed0, "workspace.core").enabled, true);
    assert.equal(suiteById(listed0, "workspace.core").locked, true);
    assert.equal(suiteById(listed0, "automation.flows").enabled, true);
    assert.equal(suiteById(listed0, "projects.core").enabled, true);
    assert.equal(suiteById(listed0, "policies").enabled, false);
    assert.equal(suiteById(listed0, "ai.assistant").enabled, true);
    assert.equal(suiteById(listed0, "ai.assistant").effectiveVisible, false, "P.3: ai.assistant auto-hidden without model");
    assert.equal(suiteById(listed0, "ai.operations").enabled, false);
    assert.equal(suiteById(listed0, "ai.operations").effectiveVisible, false);

    // 2. Access control hardening: member, guest, AND delegated org-admin token without `administer` all get 403!
    for (const [label, hdrs] of [
      ["member", member],
      ["guest", guest],
      ["delegated org-admin without administer", delegatedAdminApp.headers],
    ] as const) {
      const listRes = await ws.capability(FEATURE_SUITE_CAPABILITIES.list, {}, hdrs);
      assert.equal(listRes.status, 403, `${label} must be refused admin.featureSuites.list, got ${listRes.status}`);
      const setRes = await ws.capability(
        FEATURE_SUITE_CAPABILITIES.set,
        { suiteId: "policies", enabled: true },
        hdrs,
      );
      assert.equal(setRes.status, 403, `${label} must be refused admin.featureSuites.set, got ${setRes.status}`);
    }
    const lockRefused = await ws.capability(FEATURE_SUITE_CAPABILITIES.set, { suiteId: "workspace.core", enabled: false }, admin);
    assert.equal(lockRefused.status, 400);

    // 3. Default-OFF suites return 403 not_enabled AND are omitted from HTTP catalog & MCP tools/list!
    const disabledByDefault: Array<{ id: string; input: object; suite: FeatureSuiteId }> = [
      { id: "models.learning.policy.list", input: {}, suite: "ai.operations" },
      { id: "models.asset.list", input: {}, suite: "ai.operations" },
      { id: "models.release.list", input: {}, suite: "ai.operations" },
      { id: "models.trace.list", input: {}, suite: "ai.operations" },
      { id: "models.task.list", input: {}, suite: "ai.operations" },
      { id: "models.process.list", input: {}, suite: "ai.operations" },
      { id: "projects.policy.inForce", input: {}, suite: "policies" },
      { id: "projects.policy.mine", input: {}, suite: "policies" },
    ];
    const catalog0 = await listHttpCatalog(admin);
    const mcp0 = await listMcpTools(memberAgent.headers, "projects,authorization,knowledge,models");
    for (const check of disabledByDefault) {
      assert.equal(catalog0.has(check.id), false, `${check.id} must be omitted from HTTP catalog while ${check.suite} is OFF`);
      assert.equal(mcp0.has(toolName(check.id)), false, `${check.id} must be omitted from MCP tools/list while ${check.suite} is OFF`);
      const res = await ws.capability(check.id, check.input, admin);
      assert.equal(res.status, 403, `${check.id} must return 403 while ${check.suite} is OFF`);
      const body = res.body as { code?: string; message?: string };
      assert.equal(body.code, "not_enabled");
      assert.match(body.message ?? "", /Admin › Account › Feature suites/);
    }

    // Direct Fastify HTTP route GET /workspace-api/models/learning/exports/:id/download returns 403 not_enabled while ai.operations is OFF!
    const exportDownloadOff = await ws.call("GET", "/workspace-api/models/learning/exports/export-bp93-test/download", undefined, admin);
    assert.equal(exportDownloadOff.status, 403, `Expected 403 on learning export download when ai.operations OFF, got ${exportDownloadOff.status}`);
    assert.equal((exportDownloadOff.body as { code?: string }).code, "not_enabled");

    for (const id of [
      "projects.decision.create", "projects.time.checkDue", "projects.stance.list", "authorization.decisionRights.list",
      "knowledge.extraction.evidence.status", "models.learning.datasets.decisionTraces.preview", "models.learning.datasets.decisionTraces.export",
    ]) {
      assert.equal(catalog0.has(id), false);
      assert.equal(mcp0.has(toolName(id)), false);
    }
    assert.equal(catalog0.has("models.process.standards.listImports"), true);
    assert.equal(catalog0.has("copilot.process.context"), true);

    // Toggling `policies` ON unlocks `projects.policy.*`, then toggling back OFF blocks it again.
    await okHttp(FEATURE_SUITE_CAPABILITIES.set, { suiteId: "policies", enabled: true }, admin);
    const stale = await ws.capability(FEATURE_SUITE_CAPABILITIES.set, {
      suiteId: "policies", enabled: false, expectedRevision: listed0.revision,
    }, admin);
    assert.equal(stale.status, 409);
    const other = await okHttp<ResolvedFeatureSuitesState>(FEATURE_SUITE_CAPABILITIES.list, {}, adminB);
    assert.equal(suiteById(other, "policies").enabled, false);
    const policyOnRes = await okHttp<{ policies: unknown[] }>("projects.policy.inForce", {}, admin);
    assert.ok(Array.isArray(policyOnRes.policies));
    await okHttp(FEATURE_SUITE_CAPABILITIES.set, { suiteId: "policies", enabled: false }, admin);
    const policyOffAgain = await ws.capability("projects.policy.inForce", {}, admin);
    assert.equal(policyOffAgain.status, 403);
    assert.equal((policyOffAgain.body as { code?: string }).code, "not_enabled");
    // 5. Toggling `automation.flows` OFF blocks approvals/forms/automation; toggling `ai.assistant` OFF blocks copilot while keeping pendingchange!
    await okHttp(FEATURE_SUITE_CAPABILITIES.set, { suiteId: "automation.flows", enabled: false }, admin);
    const catalogFlowsOff = await listHttpCatalog(admin);
    const mcpFlowsOff = await listMcpTools(memberAgent.headers, "approvals,forms,automation");
    for (const id of ["approvals.request.list", "forms.form.list"]) {
      assert.equal(catalogFlowsOff.has(id), false, `${id} must be omitted when automation.flows is OFF`);
      assert.equal(mcpFlowsOff.has(toolName(id)), false, `${id} must be omitted from MCP when automation.flows is OFF`);
      const res = await ws.capability(id, {}, member);
      assert.equal(res.status, 403);
      assert.equal((res.body as { code?: string }).code, "not_enabled");
    }
    await okHttp(FEATURE_SUITE_CAPABILITIES.set, { suiteId: "automation.flows", enabled: true }, admin);

    await okHttp(FEATURE_SUITE_CAPABILITIES.set, { suiteId: "ai.assistant", enabled: false }, admin);
    const catalogAiOff = await listHttpCatalog(admin);
    const mcpAiOff = await listMcpTools(memberAgent.headers, "copilot");
    for (const id of ["copilot.session.list", "copilot.gem.list"]) {
      assert.equal(catalogAiOff.has(id), false, `${id} must be omitted when ai.assistant is OFF`);
      assert.equal(mcpAiOff.has(toolName(id)), false, `${id} must be omitted from MCP when ai.assistant is OFF`);
      const res = await ws.capability(id, {}, member);
      assert.equal(res.status, 403);
      assert.equal((res.body as { code?: string }).code, "not_enabled");
    }
    assert.equal(catalogAiOff.has("copilot.pendingchange.list"), true, "P.3 copilot.pendingchange.* must stay available when ai.assistant is OFF");
    await okHttp(FEATURE_SUITE_CAPABILITIES.set, { suiteId: "ai.assistant", enabled: true }, admin);

    const withAiOps = await okHttp<ResolvedFeatureSuitesState>(FEATURE_SUITE_CAPABILITIES.set, { suiteId: "ai.operations", enabled: true }, admin);
    assert.equal(suiteById(withAiOps, "ai.operations").enabled, true);
    assert.equal(suiteById(withAiOps, "ai.operations").effectiveVisible, false, "P.3: ai.operations stays hidden without a model");
    assert.equal(withAiOps.enabledSuites.includes("ai.operations"), false);

    const disabledCore = await okHttp<ResolvedFeatureSuitesState>(
      FEATURE_SUITE_CAPABILITIES.set,
      { suiteId: "projects.core", enabled: false },
      admin,
    );
    assert.equal(suiteById(disabledCore, "projects.core").enabled, false);
    assert.deepEqual(
      new Set(disabledCore.changedSuites),
      new Set(["projects.core"]),
    );

    const catalog2 = await listHttpCatalog(admin);
    const mcp2 = await listMcpTools(memberAgent.headers, "projects,knowledge");
    assert.equal(catalog2.has("projects.project.create"), false);
    assert.equal(mcp2.has(toolName("projects.project.create")), false);
    assert.equal(catalog2.has("projects.stance.list"), false);
    assert.equal(catalog2.has("knowledge.extraction.evidence.status"), false);
    const coreOffRes = await ws.capability("projects.project.create", { title: "Should fail" }, member);
    assert.equal(coreOffRes.status, 403);
    assert.equal((coreOffRes.body as { code?: string }).code, "not_enabled");
    assert.ok(capturedEvents.some(event => event.type === featureSuitesUpdatedEvent.type));
  });
}
