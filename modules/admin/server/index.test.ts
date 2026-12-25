import assert from "node:assert/strict";
import { test } from "node:test";
import { translateSettings, type ConfigDefinition, type ServiceDisplay } from "@open-workspace/core/configuration";
import type { ExecutionContext } from "@open-workspace/core/context";
import { interfaceLanguages } from "@open-workspace/core/localization";
import type { WorkspaceRole } from "@open-workspace/core/organization";
import type { SecurityPostureReport } from "@open-workspace/core/security-posture";
import { readConfig } from "@open-workspace/server-core/config";
import { loadDeployment } from "@open-workspace/server-core/config/loader";
import { memoryConfig, memoryConfiguration } from "@open-workspace/server-core/config/memory";
import { sealedSecrets } from "@open-workspace/server-core/config/secrets";
import { createConfiguration } from "@open-workspace/server-core/config/service";
import { productLocalization } from "@open-workspace/server-core/localization";
import { postureSignals } from "@open-workspace/server-core/security-posture";
import { adminCapabilities } from "./index.ts";
import { securityPostureCapabilities } from "./posture.ts";

const uploads: ConfigDefinition = {
  key: "files.maxUploadMegabytes", version: 1, type: "integer", label: "Largest upload", description: "In megabytes.",
  default: 64, minimum: 1, scopes: ["organization"], narrows: true, effect: "live",
};
const storage: ConfigDefinition = {
  key: "files.storageRoot", version: 1, type: "string", label: "Storage", description: "Where bytes are kept.", default: "/srv/data", scopes: [], effect: "restart",
};

function capabilities() {
  const definitions = [uploads, storage];
  const repository = memoryConfig();
  const configuration = createConfiguration({ definitions, deployment: loadDeployment(definitions, {}), repository, secrets: sealedSecrets(repository, Buffer.alloc(32)) });
  const all = adminCapabilities(configuration);
  return (id: string) => all.find((capability) => capability.definition.id === id)!;
}
const as = (role: WorkspaceRole | undefined, deployment = false): ExecutionContext => ({
  workspace: "acme", ...(role ? { role } : {}), actor: { id: "ada", name: "Ada", kind: "person" },
  scopes: deployment ? ["read", "write", "admin"] : ["read", "write"], channel: "page", requestId: "r",
});
const keys = (settings: unknown) => (settings as { key: string }[]).map((setting) => setting.key);

test("an organization's administrators see and change what their organization may set, and nothing of how the deployment runs", async () => {
  const capability = capabilities();
  const list = capability("admin.setting.list");
  assert.deepEqual(keys(await list.run({ scope: "organization" }, as("admin"))), ["files.maxUploadMegabytes"]);
  assert.deepEqual(keys(await list.run({ scope: "organization" }, as("owner"))), ["files.maxUploadMegabytes"]);
  // The deployment's administrators see every setting, its own included.
  assert.deepEqual(keys(await list.run({ scope: "organization" }, as(undefined, true))).sort(), ["files.maxUploadMegabytes", "files.storageRoot"]);
  await assert.rejects(async () => list.run({ scope: "deployment" }, as("owner")), { code: "forbidden" });
  await assert.rejects(async () => list.run({ scope: "organization" }, as("member")), { code: "forbidden" });

  const input = { key: "files.maxUploadMegabytes", value: 10, expectedVersion: 0 };
  const reader: ExecutionContext = { ...as("owner"), scopes: ["read", "admin"] };
  await capability("admin.setting.preview").run(input, reader);
  await assert.rejects(async () => capability("admin.setting.change").run(input, reader), { code: "forbidden" });
  const changed = await capability("admin.setting.change").run(input, as("admin")) as { effective: unknown };
  assert.deepEqual(changed.effective, { key: "files.maxUploadMegabytes", value: 10, source: "organization" });
  await assert.rejects(async () => capability("admin.setting.change").run({ key: "files.maxUploadMegabytes", value: 20, expectedVersion: 1 }, as("member")), { code: "forbidden" });
});

test("a new module carries its own display name and setting translations into Admin without editing any central list (ADM-02)", async () => {
  const widgetSettings = translateSettings([{
    key: "widgets.mode", version: 1, type: "enum", options: ["strict", "open"],
    optionLabels: { strict: "Strict", open: "Open" },
    label: "Widget mode", description: "How widgets behave.", default: "strict", scopes: ["organization"], effect: "live",
  } satisfies ConfigDefinition], {
    "zh-CN": {
      "widgets.mode": {
        label: "组件模式",
        description: "控制组件的行为方式。",
        options: { strict: "严格", open: "开放" },
      },
    },
  });
  const labels: Record<string, ServiceDisplay> = {
    widgets: { name: "Widgets", translations: { "zh-CN": "组件" } },
  };
  const repository = memoryConfig();
  const configuration = createConfiguration({ definitions: widgetSettings, deployment: loadDeployment(widgetSettings, {}), repository, secrets: sealedSecrets(repository, Buffer.alloc(32)) });
  const list = adminCapabilities(configuration, undefined, undefined, undefined, labels).find((entry) => entry.definition.id === "admin.setting.list")!;
  const items = await list.run({ scope: "organization" }, as("admin")) as {
    key: string; module: string; moduleDisplay?: ServiceDisplay; optionLabels?: Record<string, string>;
    translations?: Record<string, { label?: string; description?: string; options?: Record<string, string> }>;
  }[];
  assert.equal(items.length, 1);
  assert.equal(items[0].module, "widgets");
  assert.deepEqual(items[0].moduleDisplay, { name: "Widgets", translations: { "zh-CN": "组件" } });
  assert.deepEqual(items[0].optionLabels, { strict: "Strict", open: "Open" });
  assert.deepEqual(items[0].translations, {
    "zh-CN": { label: "组件模式", description: "控制组件的行为方式。", options: { strict: "严格", open: "开放" } },
  });
});

test("only a deployment administrator can change an explicitly offered installation choice", async () => {
  const key = "recording.outputFormat";
  const choice: ConfigDefinition = {
    key, version: 1, type: "enum", options: ["mp4", "webm"], label: "Recording format", description: "Video output",
    default: "mp4", scopes: ["installation"], deploymentChoice: true, effect: "live",
  };
  const definitions = [choice, { ...choice, key: "profile.private", deploymentChoice: false }];
  const repository = memoryConfig();
  const configuration = createConfiguration({ definitions, deployment: loadDeployment(definitions, {}), repository, secrets: sealedSecrets(repository, Buffer.alloc(32)) });
  const all = adminCapabilities(configuration);
  const capability = (id: string) => all.find(entry => entry.definition.id === "admin.setting." + id)!;
  const administrator = as(undefined, true);
  const select = { key, value: "webm", deployment: true, expectedVersion: 0 };
  assert.deepEqual(keys(await capability("list").run({ scope: "organization" }, as("owner"))), []);
  for (const action of ["preview", "change"]) {
    const run = (input: Record<string, unknown>, context = administrator) => capability(action).run(input, context);
    await assert.rejects(async () => run(select, as("owner")), { code: "forbidden" });
    await assert.rejects(async () => run({ ...select, deployment: false }, as("owner")), { code: "forbidden" });
    await assert.rejects(async () => run({ ...select, key: "profile.private" }), { code: "forbidden" });
    await assert.rejects(async () => run(select, { ...administrator, scopes: ["admin", "read"] }), { code: "forbidden" });
  }
  await capability("change").run(select, administrator);
  await assert.rejects(async () => capability("change").run(select, administrator), { code: "conflict" });
  const at = { organization: "second" };
  assert.equal(await configuration.value(key, at), "webm");
  assert.equal((await (await configuration.snapshot(at, [key])).resolve(key, at)).value, "webm");
  await capability("change").run({ key, deployment: true, expectedVersion: 1 }, administrator);
  assert.equal(await configuration.value(key, at), "mp4");
});

test("only deployment administrators can opt in, and a host denial takes precedence over saved consent", async () => {
  const key = "recording.allowed";
  const definitions: ConfigDefinition[] = [uploads, {
    key, version: 1, type: "boolean", label: "Allow recording", description: "Recording",
    default: false, scopes: ["installation", "organization"], narrows: true, effect: "live",
  }];
  const repository = memoryConfig();
  function server(env = {}) {
    const configuration = createConfiguration({ definitions, deployment: loadDeployment(definitions, env), repository, secrets: sealedSecrets(repository, Buffer.alloc(32)) });
    const all = adminCapabilities(configuration);
    return { configuration, capability: (id: string) => all.find(entry => entry.definition.id === "admin.setting." + id)! };
  }
  const { configuration, capability } = server();
  const administrator = as(undefined, true);
  const enable = { key, value: true, deployment: true, expectedVersion: 0 };
  for (const action of ["preview", "change"]) {
    const run = (input: Record<string, unknown>, context = administrator) => capability(action).run(input, context);
    await assert.rejects(async () => run(enable, as("owner")), { code: "forbidden" });
    await assert.rejects(async () => run(enable, { ...administrator, scopes: ["admin", "read"] }), { code: "forbidden" });
    await assert.rejects(async () => run({ ...enable, key: uploads.key }), { code: "forbidden" });
    await assert.rejects(async () => run({ ...enable, groupId: "a" }), { code: "invalid_input" });
    await assert.rejects(async () => run({ ...enable, expectedWorkspace: "other" }), { code: "conflict" });
  }
  await capability("change").run(enable, administrator);
  await capability("change").run({ key, value: false, expectedVersion: 0 }, as("owner"));
  assert.equal(await configuration.value(key, { organization: "acme" }), false);
  assert.equal(await configuration.value(key, { organization: "second" }), true);
  const locked = server({ WORKSPACE_RECORDING_ALLOWED: "false" });
  assert.equal(await locked.configuration.value(key, { organization: "second" }), false);
  await assert.rejects(async () => locked.capability("change").run({ ...enable, expectedVersion: 1 }, administrator), { code: "forbidden" });
  await capability("change").run({ ...enable, value: false, expectedVersion: 1 }, administrator);
  assert.equal(await configuration.value(key, { organization: "second" }), false);
});

test("BP31: the reader's language changes posture text and preserves individual mail verification counts", async () => {
  const signals = postureSignals();
  signals.registerIdentity(async () => ({
    ssoProviderCount: 2, enabledSsoProviderCount: 1, scimActiveTokenCount: 2,
    ownAccountsEnabled: true, deploymentUrlHttps: false,
  }));
  signals.registerMail(async () => ({
    nativeMailMode: "on", configuredDomains: 3, dkimReadyDomains: 3, spfReadyDomains: 2, dmarcReadyDomains: 1,
  }));
  const [posture] = securityPostureCapabilities({
    config: readConfig({}), signals, configuration: await memoryConfiguration(),
  });
  const read = async (uiLocale: string) => await posture.run({}, {
    ...as("owner"), localization: { ...productLocalization, uiLocale, formatLocale: "en-US" },
  }) as SecurityPostureReport;
  const source = await read("en-US");
  for (const { tag } of interfaceLanguages) {
    const report = await read(tag);
    assert.equal(report.score, source.score);
    const mail = report.checks.find(check => check.id === "mail.security")!;
    assert.equal(mail.status, "action_needed");
    assert.match(mail.summary, /DKIM 3\/3.*SPF 2\/3.*DMARC 1\/3/);
    for (const check of report.checks) {
      const original = source.checks.find(c => c.id === check.id)!;
      assert.equal(check.remediationCapability, original.remediationCapability);
      assert.equal(check.remediationHref, original.remediationHref);
      assert.equal(check.settingKey, original.settingKey);
      if (tag !== "en-US") {
        for (const field of ["title", "summary", "recommendation"] as const) {
          assert.notEqual(check[field], original[field], [tag, check.id, field].join(" "));
        }
      }
    }
  }
});
