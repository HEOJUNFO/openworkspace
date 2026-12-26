import assert from "node:assert/strict";
import { mkdtempSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test, type TestContext } from "node:test";
import { routes } from "@open-workspace/core/api";
import { interfaceLanguages, localizationContextSchema } from "@open-workspace/core/localization";
import { localizationSettingKeys as keys } from "@open-workspace/core/localization-settings";
import { removeTestDirectory } from "@open-workspace/database/testing/directory";
import { startTestPostgres } from "@open-workspace/database/testing/postgres";
import { readConfig } from "@open-workspace/server-core/config";
import { PLATFORM_API, type ServerModule } from "@open-workspace/server-core/module";
import { TASKS, type Tasks } from "@open-workspace/server-core/tasks";
import { compose, installed, type WorkspaceServer } from "./server.ts";
import { accountsServer } from "./testing.ts";

const get = "localization.preferences.get";
const update = "localization.preferences.update";
const reset = "localization.preferences.reset";
const admin = "admin.setting.change";
const defaults = { WORKSPACE_MODULES: "organization,admin,localization", WORKSPACE_TESTING: "1" };

test("the interface language can follow every bundled editor locale without changing format or time zone (GAT-03)", async context => {
  const { capability, person } = await accountsServer(context, defaults);
  const owner = await person("owner", "owner");
  await capability(update, { changes: { formatLocale: { value: "en-GB", expectedVersion: 0 } } }, owner);
  const before = (await capability(get, {}, owner)).body;
  assert.deepEqual(before.allowedUiLocales, interfaceLanguages.map(language => language.tag));
  let expectedVersion = before.preferences.uiLocale.version;
  for (const { tag, direction } of interfaceLanguages) {
    const result = await capability(update, { changes: { uiLocale: { value: tag, expectedVersion } } }, owner);
    assert.equal(result.status, 200, tag);
    const { context: settings, preferences } = result.body;
    assert.equal(settings.uiLocale, tag);
    assert.equal(settings.direction, direction);
    assert.equal(settings.formatLocale, before.context.formatLocale);
    assert.equal(settings.timeZone, before.context.timeZone);
    expectedVersion = preferences.uiLocale.version;
  }
});

test("dates and numbers follow the interface language until somebody chooses a region", async context => {
  const { capability, person } = await accountsServer(context, defaults);
  const owner = await person("owner", "owner");
  const grace = await person("grace", "member");
  const read = async () => (await capability(get, {}, grace)).body;
  const explained = async () => (await capability("localization.resolution.explain", {}, grace)).body.trace.find(({ field }: { field: string }) => field === "formatLocale");
  const change = async (field: string, value: string) => {
    const { preferences } = await read();
    assert.equal((await capability(update, { changes: { [field]: { value, expectedVersion: preferences[field].version } } }, grace)).status, 200);
  };
  assert.equal((await read()).context.formatLocale, "en-US");
  await change("uiLocale", "de-DE");
  const german = await read();
  assert.deepEqual([german.context.formatLocale, german.context.firstDayOfWeek, german.preferences.formatLocale.own], ["de-DE", 1, undefined]);
  assert.equal(german.context.defaultCurrency, "USD", "a person's language says nothing about the organization's money");
  assert.deepEqual([(await explained()).source, (await explained()).effectiveValue], ["derived", "de-DE"]);

  // A region the organization chose applies whatever the language, and a person's own comes before it.
  assert.equal((await capability(admin, { key: keys.formatLocale, value: "en-GB", expectedVersion: 0 }, owner)).status, 200);
  assert.deepEqual([(await read()).context.uiLocale, (await read()).context.formatLocale, (await explained()).source], ["de-DE", "en-GB", "organization"]);
  await change("formatLocale", "ja-JP");
  await change("uiLocale", "fr-FR");
  assert.equal((await read()).context.formatLocale, "ja-JP");

  // Locking the setting where nobody chose a region keeps the product's own for everyone.
  assert.equal((await capability(admin, { key: keys.formatLocale, lock: "One form for all reports", expectedVersion: 1 }, owner)).status, 200);
  assert.deepEqual([(await read()).context.formatLocale, (await read()).preferences.formatLocale.locked?.reason], ["en-US", "One form for all reports"]);
});

test("personal preferences resolve field by field, with locks, narrowing and versioned resets (GAT-01, GAT-06)", async (context) => {
  const { capability, database, person } = await accountsServer(context, { ...defaults, WORKSPACE_I18N_DEFAULT_FORMAT_LOCALE: "en-GB" });
  const ada = await person("ada", "owner");
  const grace = await person("grace", "member");
  const set = (input: object) => capability(update, input, grace);
  const device = { deviceTimeZone: "Europe/London" };
  const fresh = (await capability(get, device, grace)).body;
  assert.equal(fresh.preferences.followDevice.value, true);
  assert.equal(fresh.context.timeZone, device.deviceTimeZone);
  const zone = { value: "Asia/Tokyo", expectedVersion: 0 };
  assert.equal((await set({ changes: { uiLocale: { value: "zh-CN", expectedVersion: 0 }, timeZone: zone } })).status, 200);
  assert.equal((await capability(admin, { key: keys.formatLocale, value: "de-DE", expectedVersion: 0 }, ada)).status, 200);
  const before = (await capability(get, device, grace)).body;
  assert.equal(before.preferences.followDevice.value, false);
  assert.deepEqual([before.context.uiLocale, before.context.formatLocale, before.context.timeZone], ["zh-CN", "de-DE", "Asia/Tokyo"]);
  assert.equal(before.preferences.formatLocale.source, "organization");
  assert.equal((await capability(admin, { key: keys.timeZone, value: "UTC", lock: "Working hours", expectedVersion: 0 }, ada)).status, 200);
  const locked = (await capability("localization.resolution.explain", {}, grace)).body;
  assert.deepEqual(locked.trace.find(({ field }: { field: string }) => field === "timeZone"), {
    field: "timeZone", source: "organization", effectiveValue: "UTC", requestedValue: "Asia/Tokyo", locked: true,
    fallbackReason: "Working hours", skipped: [{ source: "user", reason: "Working hours" }],
  });
  assert.equal((await set({ changes: { formatLocale: { value: "fr-FR", expectedVersion: 0 }, timeZone: { ...zone, expectedVersion: 1 } } })).status, 403);
  assert.equal((await capability(get, {}, grace)).body.preferences.formatLocale.own, undefined);
  assert.equal((await capability(admin, { key: keys.uiLocale, value: "zh-CN", expectedVersion: 0 }, ada)).status, 200);
  assert.equal((await capability(admin, { key: keys.allowedUiLocales, value: ["en-US"], expectedVersion: 0 }, ada)).status, 200);
  const narrowed = (await capability("localization.resolution.explain", {}, grace)).body;
  assert.equal(narrowed.context.uiLocale, "en-US");
  assert.equal(narrowed.trace[0].skipped[0].source, "user");
  const settings = (await capability("admin.setting.list", { scope: "organization" }, ada)).body;
  const shown = settings.find(({ key }: { key: string }) => key === keys.uiLocale);
  assert.equal(shown.own.value, "zh-CN");
  assert.equal(shown.effective.value, "en-US");
  const cleared = await capability(reset, { expectedVersions: { uiLocale: 1 } }, grace);
  assert.equal(cleared.status, 200);
  assert.equal(cleared.body.preferences.uiLocale.version, 2);
  assert.equal(cleared.body.preferences.uiLocale.own, undefined);
  assert.equal((await set({ changes: { uiLocale: { value: "en-US", expectedVersion: 0 } } })).status, 409);
  const events = await database.work.outbox.list({ workspace: "default", type: "localization.preferences.changed", limit: 20 });
  assert.equal(events.length, 6);
  assert.equal(events.filter(({ actorid }) => actorid === "grace").length, 2);
  assert.ok(events.some(({ data }) => JSON.stringify(data) === JSON.stringify({ scope: "user", versions: { uiLocale: 2 } })));
  assert.ok(events.every(({ data }) => !JSON.stringify(data).includes("Asia/Tokyo")));
});

test("two organizations and an MCP caller resolve independently, and stale administrators cannot overwrite a newer save (GAT-05, GAT-08)", async (context) => {
  const { capability, call, organization, person, app, mcp } = await accountsServer(context, defaults);
  await organization("other", "Other");
  const ada = await person("ada", "owner");
  const hedy = await person("hedy", "admin");
  const grace = await person("grace", "owner", "other");
  const program = await app("Ada's settings tool", ada);
  const [first, second] = await Promise.all([
    capability(admin, { key: keys.timeZone, value: "Asia/Tokyo", expectedVersion: 0 }, ada),
    capability(admin, { key: keys.timeZone, value: "Europe/Berlin", expectedVersion: 0 }, hedy),
  ]);
  assert.deepEqual([first.status, second.status].sort(), [200, 409]);
  const winningZone = (first.status === 200 ? first : second).body.effective.value;
  await capability(admin, { key: keys.timeZone, value: "America/New_York", expectedVersion: 0 }, grace);
  const [a, b] = await Promise.all([
    mcp("tools/call", { name: "localization_preferences_get", arguments: {} }, program.headers),
    capability(get, {}, grace),
  ]);
  assert.equal(JSON.parse(a.body.result.content[0].text).context.timeZone, winningZone);
  assert.equal(b.body.context.timeZone, "America/New_York");
  const updated = await mcp("tools/call", { name: "localization_preferences_update", arguments: { changes: {
    timeZone: { value: "UTC", expectedVersion: 0 }, followDevice: { value: true, expectedVersion: 0 },
  } } }, program.headers);
  assert.ok(!updated.body.result.isError, updated.body.result.content[0].text);
  const devices = await Promise.all(["Europe/London", "Asia/Tokyo"].map((deviceTimeZone) => capability(get, { deviceTimeZone }, ada)));
  assert.deepEqual(devices.map(({ body }) => body.context.timeZone), ["Europe/London", "Asia/Tokyo"]);
  assert.equal((await capability(get, {}, ada)).body.context.timeZone, "UTC");
  await person("ada", "admin", "other");
  assert.equal((await call("PUT", "/workspace-api/session/workspace", { workspace: "other" }, ada)).status, 200);
  assert.equal((await capability(update, { expectedWorkspace: "default", changes: { uiLocale: { value: "zh-CN", expectedVersion: 0 } } }, ada)).status, 409);
  assert.equal((await capability(admin, { expectedWorkspace: "default", key: keys.formatLocale, value: "de-DE", expectedVersion: 0 }, ada)).status, 409);
  const switched = (await capability(get, {}, ada)).body;
  assert.equal(switched.workspace, "other");
  assert.equal(switched.preferences.uiLocale.own, undefined);
  assert.equal(switched.context.timeZone, "America/New_York");

  // The cached runtime details still carry the current version when a saved value matches the inherited one.
  const saved = await capability(update, { expectedWorkspace: "other", changes: {
    timeZone: { value: switched.context.timeZone, expectedVersion: switched.preferences.timeZone.version },
  } }, ada);
  assert.equal(saved.status, 200);
  const current = (await capability(get, {}, ada)).body;
  assert.notEqual(current.context.configRevision, switched.context.configRevision);
  assert.deepEqual(current.context, { ...switched.context, configRevision: current.context.configRevision });
  assert.equal(current.preferences.timeZone.source, "user");
});

test("department defaults, group exceptions and locks follow the member without rewriting personal preferences", async (context) => {
  const { capability, person } = await accountsServer(context, defaults);
  const owner = await person("ada", "owner");
  const member = await person("lee", "member");
  const manage = async (name: string, input: object) => {
    const result = await capability(name, input, owner);
    assert.equal(result.status, 200, JSON.stringify(result.body));
    return result.body;
  };
  const parent = await manage("organization.department.create", { name: "Company" });
  const team = await manage("organization.department.create", { name: "Sales", parentId: parent.id });
  const sibling = await manage("organization.department.create", { name: "Design" });
  const assign = (id: string) => manage("organization.member.departments.set", { userId: "lee", primaryDepartmentId: id });
  const read = async () => (await capability(get, { deviceTimeZone: "Europe/Paris" }, member)).body;
  await assign(team.id);
  await manage(admin, { departmentId: parent.id, key: keys.formatLocale, value: "de-DE", expectedVersion: 0 });
  await manage(admin, { departmentId: team.id, key: keys.uiLocale, value: "zh-CN", expectedVersion: 0 });
  await manage(admin, { departmentId: parent.id, key: keys.currencyDisplay, value: "name", expectedVersion: 0 });
  const before = await read();
  assert.equal(before.context.uiLocale, "zh-CN");
  assert.equal(before.context.currencyDisplay, "name");
  assert.equal(before.preferences.formatLocale.source, "department");
  assert.equal(before.context.formatLocale, "de-DE");
  assert.equal((await capability(get, {}, owner)).body.context.currencyDisplay, "symbol");
  assert.equal((await capability(admin, { key: keys.currencyDisplay, value: "USD", expectedVersion: 0 }, owner)).status, 400);
  assert.equal((await capability(admin, { key: keys.currencyDisplay, value: "symbol", departmentId: team.id, expectedVersion: 0 }, member)).status, 403);
  const group = await manage("organization.group.create", { name: "Travel" });
  await manage("organization.group.member.add", { id: group.id, kind: "user", member: "lee" });
  await manage(admin, { groupId: group.id, key: keys.formatLocale, value: "en-GB", expectedVersion: 0 });
  await manage(admin, { groupId: group.id, key: keys.currencyDisplay, value: "code", expectedVersion: 0 });
  const grouped = await read();
  assert.equal(grouped.preferences.formatLocale.source, "group");
  assert.equal(grouped.context.currencyDisplay, "code");
  assert.notEqual(grouped.context.configRevision, before.context.configRevision);
  const finance = await manage("organization.group.create", { name: "Finance" });
  await manage("organization.group.member.add", { id: finance.id, kind: "user", member: "lee" });
  await manage(admin, { groupId: finance.id, key: keys.currencyDisplay, value: "narrowSymbol", expectedVersion: 0 });
  const order = (groupIds: string[], expectedVersion: number) =>
    manage("admin.setting.exception.order.set", { key: keys.currencyDisplay, groupIds, expectedVersion });
  await order([finance.id, group.id], 0);
  assert.equal((await read()).context.currencyDisplay, "narrowSymbol");
  await order([group.id, finance.id], 1);
  assert.equal((await read()).context.currencyDisplay, "code");
  await manage(admin, { departmentId: parent.id, key: keys.currencyDisplay, lock: "Company policy", value: "name", expectedVersion: 1 });
  const company = (await capability("localization.resolution.explain", {}, member)).body;
  assert.equal(company.context.currencyDisplay, "name");
  assert.equal(company.trace.find((item: { field: string }) => item.field === "currencyDisplay").locked, true);
  assert.equal((await capability(update, { changes: {
    timeZone: { value: "Asia/Tokyo", expectedVersion: 0 }, followDevice: { value: true, expectedVersion: 0 },
    formatLocale: { value: "fr-FR", expectedVersion: 0 },
  } }, member)).status, 200);
  await manage(admin, { departmentId: parent.id, key: keys.timeZone, value: "Asia/Kathmandu", lock: "Branch hours", expectedVersion: 0 });
  const locked = await read();
  assert.equal(locked.context.timeZone, "Asia/Kathmandu");
  assert.equal(locked.preferences.timeZone.locked.by, "department");
  assert.equal(locked.preferences.timeZone.own, "Asia/Tokyo");
  assert.equal(locked.context.formatLocale, "fr-FR");
  assert.equal((await capability(update, { changes: { timeZone: { value: "UTC", expectedVersion: 1 } } }, member)).status, 403);
  assert.equal((await capability(reset, { expectedVersions: { formatLocale: 1 } }, member)).body.context.formatLocale, "en-GB");
  await manage(admin, { key: keys.allowedUiLocales, value: ["en-US"], expectedVersion: 0 });
  assert.equal((await read()).context.uiLocale, "en-US");
  const inspect = async (primaryDepartmentId: string) => {
    const view = await manage("admin.setting.member", { userId: "lee", assignment: { primaryDepartmentId, secondaryDepartmentIds: [] } });
    return view.settings.find((setting: { key: string }) => setting.key === keys.uiLocale);
  };
  const restricted = await inspect(sibling.id);
  assert.equal(restricted.effective.value, "en-US");
  assert.equal(restricted.next.value, "en-US");
  assert.ok(restricted.trace.some((entry: { value?: string }) => entry.value === "zh-CN"));
  await manage(admin, { key: keys.allowedUiLocales, expectedVersion: 1 });
  assert.equal((await read()).context.uiLocale, "zh-CN");
  await assign(sibling.id);
  const transfer = await inspect(team.id);
  assert.equal(transfer.effective.value, "en-US");
  assert.equal(transfer.next.value, "zh-CN");
  const moved = await read();
  assert.equal(moved.context.uiLocale, "en-US");
  assert.equal(moved.context.timeZone, "Europe/Paris");
  assert.equal(moved.preferences.timeZone.configured, "Asia/Tokyo");
  assert.equal(moved.context.currencyDisplay, "code");
});

async function localServer(context: TestContext, variables: Record<string, string>, available = installed) {
  const data = mkdtempSync(join(tmpdir(), "workspace-localization-"));
  let service: WorkspaceServer | undefined;
  context.after(async () => {
    await service?.close();
    removeTestDirectory(data);
  });
  service = await compose(readConfig({ WORKSPACE_DATA: data, WORKSPACE_WORKER: "off", ...defaults, ...variables }), available);
  return service;
}

for (const database of ["sqlite", "postgres"] as const) test(`${database}: concurrent tasks keep each caller's localization after preferences change (GAT-05, GAT-07)`, async (context) => {
  let tasks: Tasks | undefined;
  let executing = 0;
  let release!: () => void;
  const overlap = new Promise<void>((resolve) => { release = resolve; });
  const probe: ServerModule = {
    manifest: { id: "probe", version: "0.1.0", platform: PLATFORM_API, requires: [TASKS] },
    start(_context, services) {
      tasks = services.get(TASKS);
      return { capabilities: [{
        definition: { acts: [{ act: "read", resource: "workspace.task" }], id: "probe.context.read", version: 1, module: "probe", kind: "query", description: "Reads the task context.",
          input: { type: "object" }, output: { type: "object", properties: {
            workspace: { type: "string" }, user: { type: "string" }, task: { type: "string" }, localization: localizationContextSchema,
          }, required: ["workspace", "user", "task", "localization"] },
          channels: ["http"], requires: { scopes: ["read"] }, effect: "none", execution: "task", idempotent: true },
        async run(_input, execution) {
          executing++;
          await overlap;
          return { workspace: execution.workspace, user: execution.actor.id, task: execution.taskId, localization: execution.localization };
        },
      }] };
    },
  };
  const pg = database === "postgres" ? await startTestPostgres() : undefined;
  const { capability, organization, person } = await accountsServer(context, {
    ...defaults, WORKSPACE_MODULES: "organization,localization,probe",
    ...(pg ? { WORKSPACE_DATABASE: database, WORKSPACE_DATABASE_URL: await pg.database() } : {}),
  }, [...installed, probe]).finally(() => { if (pg) context.after(() => pg.stop()); });
  await organization("other", "Other");
  const people = [
    { id: "ada", workspace: "default", uiLocale: "zh-CN", formatLocale: "de-DE", timeZone: "Asia/Tokyo" },
    { id: "grace", workspace: "other", uiLocale: "en-US", formatLocale: "fr-FR", timeZone: "Europe/Paris" },
  ];
  const callers = await Promise.all(people.map(({ id, workspace }) => person(id, "owner", workspace)));
  const queued = await Promise.all(people.map(async ({ uiLocale, formatLocale, timeZone }, index) => {
    const saved = await capability(update, { changes: {
      uiLocale: { value: uiLocale, expectedVersion: 0 }, formatLocale: { value: formatLocale, expectedVersion: 0 }, timeZone: { value: timeZone, expectedVersion: 0 },
    } }, callers[index]);
    assert.equal(saved.status, 200);
    assert.deepEqual([saved.body.context.uiLocale, saved.body.context.formatLocale, saved.body.context.timeZone], [uiLocale, formatLocale, timeZone]);
    const task = await capability("probe.context.read", {}, callers[index]);
    assert.equal(task.status, 200);
    return { id: task.body.id, localization: saved.body.context };
  }));

  try {
    for (const caller of callers) {
      const changed = await capability(update, { changes: { timeZone: { value: "UTC", expectedVersion: 1 } } }, caller);
      assert.equal(changed.status, 200);
      assert.equal(changed.body.context.timeZone, "UTC");
    }
    await tasks!.tick();
    await context.waitFor(() => assert.equal(executing, 2), { timeout: 10_000 });
  } finally {
    release();
    await tasks!.idle();
  }
  for (const [index, { id, localization }] of queued.entries()) {
    const finished = await tasks!.get(id);
    assert.equal(finished?.state, "done", JSON.stringify(finished?.error));
    assert.deepEqual(finished.output, { workspace: people[index].workspace, user: people[index].id, task: id, localization });
  }
});

test("deployment startup refuses invalid settings before they reach a request (GLB-018)", async (context) => {
  const invalid: Record<string, string>[] = [
    { WORKSPACE_I18N_DEFAULT_UI_LOCALE: "xx-XY" },
    { WORKSPACE_I18N_DEFAULT_FORMAT_LOCALE: "zz-ZZ" },
    { WORKSPACE_TIME_DEFAULT_ZONE: "City/Nowhere" },
    { WORKSPACE_I18N_FALLBACK_UI_LOCALE: "ja-JP" },
    { WORKSPACE_I18N_SUPPORTED_UI_LOCALES: "" },
  ];
  for (const variables of invalid) {
    const [name] = Object.keys(variables);
    await assert.rejects(localServer(context, variables), (error: unknown) => error instanceof Error && error.message.includes(name));
  }
});

test("Admin settings and AI features ship Chinese labels and descriptions (GLB-021)", async (context) => {
  const { capability, person } = await accountsServer(context, {}, installed.filter((module) => !module.manifest.id.endsWith("fixture")));
  const owner = await person("owner", "owner");
  const settings = await capability("admin.setting.list", { scope: "organization" }, owner);
  assert.equal(settings.status, 200);
  assert.ok(settings.body.length);
  for (const setting of settings.body) {
    const text = setting.translations?.["zh-CN"];
    assert.ok(text?.label && text.description, setting.key);
    for (const option of setting.options ?? []) {
      assert.ok(text.options?.[option], `${setting.key}.${option}`);
    }
  }

  const features = await capability("models.feature.list", {}, owner);
  assert.equal(features.status, 200);
  assert.ok(features.body.features.length);
  for (const feature of features.body.features) {
    const text = feature.translations?.["zh-CN"];
    assert.ok(text?.name && text.description, feature.id);
  }
});

test("localized defaults and failures keep provider names, user text and technical identifiers (GLB-006, GLB-019)", async (context) => {
  const app = await accountsServer(context, { WORKSPACE_TESTING: "0" });
  await app.database.accounts.addAdministrator("owner@example.com", Date.now());
  const owner = await app.person("owner", "owner");
  await app.database.accounts.claimAdministrator("owner@example.com", "owner");
  const member = await app.person("member", "member");
  const request = async (id: string, input: object, actor = owner) => {
    const result = await app.capability(id, input, actor);
    assert.equal(result.status, 200, id);
    return result.body;
  };
  for (const key of ["calendar.timeInsightsEnabled", "calendar.workingLocationEnabled"]) {
    await request(admin, { key, value: false, expectedVersion: 0 });
  }
  await request(admin, { key: "files.allowedCreationKinds", value: ["doc"], expectedVersion: 0 });
  const field = { id: "count", label: "Count", type: "number" };
  const design = {
    name: "Review", formSchema: { fields: [field, field] },
    chainSpec: { nodes: [{ id: "lead", kind: "step", mode: "all", label: "Lead", target: { kind: "manager" } }] },
  };
  const flow = (name: string, title?: string) => ({
    definition: { document: { dsl: "1.0.0", namespace: "default", name, version: "1.0.0", title }, do: [] },
  });
  const saved = await request("automation.flow.create", flow("original"), member);
  assert.equal(saved.name, "Untitled flow");
  for (const [index, uiLocale] of ["en-US", "zh-CN"].entries()) {
    for (const actor of [owner, member]) {
      await request(update, { changes: { uiLocale: { value: uiLocale, expectedVersion: index } } }, actor);
    }
    const chinese = uiLocale === "zh-CN";
    const localized = (message: string) => {
      assert.ok(message);
      assert.equal(/\p{Script=Han}/u.test(message), chinese, message);
    };
    for (const type of ["member", "role", "department"]) {
      const malformed = await app.capability(`organization.${type}.import.csv`, { csv: 'email,name\n"unfinished', dryRun: true }, owner);
      assert.equal(malformed.body.code, "invalid_input");
      localized(malformed.body.message);
    }
    const rows = await request("organization.member.import.csv", {
      csv: "email,name,title\nnew@example.com,Pat,OpenAI\ninvalid,Test,", dryRun: true,
    });
    assert.equal(rows.rows[0].action, "create");
    assert.ok(rows.rows[0].changes.includes(chinese ? "职位：OpenAI" : "title: OpenAI"));
    localized(rows.rows[1].error);
    const roles = await request("organization.role.import.csv", { csv: "role,email\nunknown,member@example.com", dryRun: true });
    localized(roles.rows[0].error);
    assert.match(roles.rows[0].error, /unknown/);
    const departments = await request("organization.department.import.csv", { csv: "department_path,email\n/Sales,nobody@example.com", dryRun: true });
    assert.equal(departments.errors[0].code, "member_not_found");
    localized(departments.errors[0].message);
    const review = await request("approvals.template.review", { design });
    localized(review.issues.find((issue: { code: string }) => issue.code === "form").message);
    assert.match(review.issues.at(-1).message, /count/);
    const policy = await request("drive.policy.creation.get", {}, member);
    localized(policy.disabledKinds.sheet);
    assert.deepEqual(policy.allowedKinds, ["doc"]);
    for (const [id, payload] of [
      ["calendar.insights.get", { from: "2036-07-07T00:00:00.000Z", to: "2036-07-12T00:00:00.000Z", timeZone: "UTC" }],
      ["calendar.worklocation.set", { kind: "home", date: "2036-07-08" }],
    ] as const) {
      const refused = await app.capability(id, payload, member);
      assert.equal(refused.status, 403);
      assert.equal(refused.body.code, "not_enabled");
      localized(refused.body.message);
    }
    const mail = await request("mail.status.get", {}, member);
    for (const [provider, brand] of Object.entries({ gmail: "Google", microsoft: "Microsoft", imap: "IMAP" })) {
      const { reason } = mail.connect.find((option: { provider: string }) => option.provider === provider);
      localized(reason);
      assert.ok(reason.includes(brand));
    }
    const patrol = await request("admin.patrol.run", { certificateDaysRemaining: 3, openIncidents: false });
    const history = await request("admin.patrol.list", {});
    assert.ok(history.length >= index + 1);
    for (const previous of history) {
      for (const check of previous.checks) {
        localized(check.title);
        localized(check.summary);
      }
      const certificate = previous.predictions.find((item: { kind: string }) => item.kind === "certificate_expiry");
      localized(certificate.title);
      localized(certificate.summary);
      assert.ok(certificate.title.includes("TLS"));
    }
    assert.ok(patrol.checks.length);
    for (const check of patrol.checks) {
      localized(check.title);
      localized(check.summary);
    }
    const { body } = await app.call("GET", routes.capabilities, undefined, owner);
    const reasons = body.map((entry: { availability?: { reason?: string } }) => entry.availability?.reason).filter(Boolean) as string[];
    for (const identifier of ["WORKSPACE_COVERS_URL", "pnpm covers", "recording.recorderUrl"]) {
      localized(reasons.find(reason => reason.includes(identifier))!);
    }
  }
  assert.equal((await request("automation.flow.get", { id: saved.id }, member)).name, saved.name);
  const created = await request("automation.flow.create", flow("example"), member);
  assert.equal(created.name, "未命名流程");
  assert.equal(created.definition.document.name, "example");
  const named = await request("automation.flow.create", flow("named", "OpenAI / Microsoft"), member);
  assert.equal(named.name, "OpenAI / Microsoft");
});
