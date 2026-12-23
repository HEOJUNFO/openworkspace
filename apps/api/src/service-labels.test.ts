import assert from "node:assert/strict";
import { test } from "node:test";
import { interfaceLanguages } from "@open-workspace/core/localization";
import { accountModules } from "@open-workspace/identity-server";
import { organizationSettings, platformSettings } from "@open-workspace/server-core/config/platform";
import { subscriptionSettings } from "@open-workspace/server-core/subscriptions";
import { installed, serviceLabels } from "./modules.ts";
import { accountsServer } from "./testing.ts";

function assertDisplay(display: { name: string; translations?: Record<string, string> } | undefined, name: string, chinese: string) {
  assert.ok(display);
  assert.equal(display.name, name);
  assert.equal(display.translations?.["zh-CN"], chinese);
}

test("service discovery translates descriptive labels and preserves connector and protocol names", () => {
  // A connector can have a local brand name in Chinese without needing aliases in other languages.
  const brands = new Set(["Nextcloud", "Slack", "Feishu", "DingTalk", "Discord", "Microsoft Teams", "Google Chat", "WeCom"]);
  for (const display of Object.values(serviceLabels)) {
    if (brands.has(display.name)) {
      for (const [tag, name] of Object.entries(display.translations ?? {})) {
        if (!tag.startsWith("zh-")) assert.equal(name, display.name);
      }
      continue;
    }
    for (const { tag } of interfaceLanguages) {
      if (tag !== "en-US") assert.ok(display.translations?.[tag]?.trim(), display.name + " in " + tag);
    }
  }
  for (const protocol of ["AG-UI", "A2A"]) {
    const adapter = Object.values(serviceLabels).find(({ name }) => name === protocol + " adapter");
    assertDisplay(adapter, protocol + " adapter", protocol + " 适配器");
    for (const name of Object.values(adapter?.translations ?? {})) assert.ok(name.includes(protocol));
  }
});

test("every language includes registered settings, their options and AI features (GLB-021)", () => {
  const tokens: Record<string, string[]> = {
    "copilot.profile": ["agent.md", "Markdown"],
    "copilot.profile.language": ["en-US", "zh-CN"],
    "copilot.policy": ["agent.md"],
    "copilot.agentAutonomy": ["WSA-011", "suggest", "forMe", "forMeAndOthers"],
    "copilot.maxTurns": ["Copilot", "OpenAI Agents SDK", "max_turns", "10"],
    "copilot.retentionDays": ["Copilot", "Google", "Gemini", "548", "18"],
    "copilot.agentDailyBudget": ["Copilot", "250", "Google", "Gemini API", "Gemini 2.5 Flash"],
    "copilot.agentWakeConcurrency": ["copilot.agents", "4", "64"],
    "copilot.agentApprovalFlows": ["*"],
    "copilot.callUnpromptedPerHour": ["AGH-032"],
    "copilot.callUnpromptedCooldownSeconds": ["AGH-032"],
    "copilot.pendingChanges.ownRequests": ["pending", "direct"],
    "copilot.pendingChanges.autonomous": ["pending", "direct", "MCP", "OAuth"],
    "identity.platform.linkLifetimeMinutes": ["RFC 6749", "4.1.2"],
    "identity.memberCanEditName": ["SSO", "SCIM"],
    "identity.memberCanEditAvatar": ["PNG", "JPEG", "GIF", "WebP"],
    "identity.providerBinding": ["address", "off"],
    "identity.sessionMaxHours": ["Google Workspace", "336"],
    "identity.appSessionMaxHours": ["identity.appSessionScope", "Google Cloud", "16"],
    "identity.appSessionScope": ["administration", "all", "Google Cloud"],
    "identity.secondStepFrom": ["YYYY-MM-DD"],
    "identity.passwordHistory": ["Google", "Microsoft", "24"],
    "identity.requireEncryptedConnections": ["TLS", "API", "X-Forwarded-Proto", "WORKSPACE_TRUSTED_PROXIES"],
    "identity.scim.ownsDepartmentTree": ["SCIM 2.0"],
    "knowledge.openSearchUser": ["Basic", "Bearer"],
    "knowledge.uploadTextMaxMiB": ["Office", "PDF", "OCR"],
    "workspace.searchEngine": ["Tantivy"],
    "workspace.data": ["SQLite"],
    "workspace.s3.endpoint": ["http://seaweedfs:8333", "Amazon S3"],
    "workspace.s3.accessKeyId": ["AWS"],
    "workspace.bus": ["Redis", "Valkey", "redis://", "rediss://"],
    "workspace.liveRouter": ["ows_live.wasm", "API"],
    "workspace.secretKey": ["Base64", "32"],
    "workspace.auth": ["local", "oidc", "accounts"],
    "workspace.androidApps": ["Android", "SHA-256", "com.example.workspace@AB:CD:"],
    "workspace.appleApps": ["iOS", "ABCDE12345.com.example.workspace"],
    "workspace.worker": ["embedded", "off", "only", "API"],
    "workspace.roles": ["api", "collab", "worker", "gateway", "live", "search", "exchange", "Office", "ows start --roles"],
    "workspace.modelProxies": ["HTTP", "HTTPS", "SOCKS5", "JSON"],
    "workspace.trustedProxies": ["X-Forwarded-Proto", "CIDR", "127.0.0.1", "10.0.0.0/8"],
    "workspace.journal": ["syslog://host:514", "s3://bucket/prefix"],
    "workspace.nativeMail.gatewayUrl": ["open-workspace-mail", "/internal/mail-gateway/v1/*"],
    "workspace.nativeMail.proxyProtocol": ["HAProxy PROXY", "open-workspace-mail"],
    "workspace.nativeMail.rspamdUrl": ["Rspamd", "open-workspace-mail"],
    "workspace.nativeMail.clamavAddr": ["ClamAV", "TCP", "open-workspace-mail"],
    "workspace.logLevel": ["error", "warn", "info", "debug"],
    "workspace.metrics": ["Prometheus", "/metrics", "host:port", "127.0.0.1:9464"],
    "workspace.feedbackIssueToken": ["WORKSPACE_FEEDBACK_ISSUE_URL"],
    "workspace.startPage": ["drive", "chat", "mail", "calendar", "tasks", "meet", "sites", "company", "sites.home.landing"],
    "workspace.brand.color": ["#rrggbb", "4.5:1", "WCAG 2.2"],
    "region.id": ["local-primary"],
    "region.sendDestinations": ["api.example.com", "*.example.com"],
    "organization.welcomeSkillDepartments": ['{"skill-1":["dept-fin"]}'],
    "organization.directoryVisibleFields": ["employeeId", "costCenter", "customAttributes"],
    "outbound.smtp.host": ["smtp-relay.gmail.com", "Google Workspace", "smtp.office365.com", "Microsoft 365"],
    "outbound.smtp.port": ["587", "465", "STARTTLS", "RFC 8314"],
    "mail.native.mode": ["openworkspace.test", "ows add mail --test", "Unix", "HTTP", "HTTPS", "open-workspace-mail"],
    "mail.native.url": ["unix:///var/run/open-workspace-mail.sock", "http://127.0.0.1:8026", "https://mail-internal.example.com"],
    "mail.connect.providers": ["gmail", "microsoft", "imap", "IMAP", "SMTP", "Microsoft 365"],
    "mail.google.clientId": ["Google", "Gmail", "OAuth", "URI"],
    "mail.google.serviceAccount": ["JSON", "Google Workspace", "https://www.googleapis.com/auth/gmail.modify"],
    "mail.microsoft.clientId": ["Microsoft Entra", "URI", "Mail.ReadWrite", "Mail.Send", "Mail.ReadWrite.Shared", "Mail.Send.Shared", "User.Read"],
    "mail.microsoft.tenant": ["Microsoft Entra", "organizations"],
    "mail.imap.servers": ["IMAP", "SMTP", "imap.example.com", "*.example.com"],
    "mail.imap.oauth.authorizeEndpoint": ["OAuth 2.0", "OAUTHBEARER", "RFC 7628", "XOAUTH2", "https://sso.example.com/oauth2/authorize"],
    "mail.imap.oauth.scope": ["https://mail.google.com/", "Exchange Online", "https://outlook.office.com/IMAP.AccessAsUser.All https://outlook.office.com/SMTP.Send offline_access"],
    "chat.guests.allowed": ["Google Workspace"],
    "chat.retention.directDays": ["Google Workspace"],
    "chat.retention.spaceDays": ["Google Workspace"],
    "chat.messages.perMinute": ["Google Chat API"],
    "mail.security.blockExecutableAttachments": [".exe", ".bat", ".cmd", ".scr", ".pif", ".com", ".vbs"],
    "mail.gateway.from": ["MAIL FROM", "From", "no-reply@example.com"],
    "notifications.apns.key": [".p8", "VoIP"],
    "notifications.oppo.appKey": ["OPPO", "AppKey"],
    "notifications.oppo.masterSecret": ["OPPO", "MasterSecret"],
    "notifications.vivo.appId": ["vivo", "AppID"],
    "notifications.vivo.appSecret": ["vivo", "AppSecret"],
    "notifications.attention.kindOverrides": ["approvals.request.pending:P1:15"],
  };
  const modules = [...installed, ...accountModules()];
  const settings = [...platformSettings, ...organizationSettings, ...subscriptionSettings,
    ...modules.flatMap(({ manifest }) => manifest.configuration ?? [])];
  for (const { tag } of interfaceLanguages) {
    if (tag === "en-US") continue;
    for (const setting of settings) {
      const entry = setting.translations?.[tag];
      assert.ok(entry && entry.label && entry.description, setting.key + " in " + tag);
      assert.ok(entry.label.trim() && entry.description.trim(), setting.key + " has empty text in " + tag);
      for (const option of setting.options ?? []) {
        assert.ok(entry.options?.[option]?.trim(), setting.key + "." + option + " in " + tag);
      }
      for (const token of tokens[setting.key] ?? []) {
        assert.ok(entry.description.includes(token), setting.key + " lost " + token + " in " + tag);
      }
    }
    for (const { manifest } of modules) {
      for (const feature of manifest.aiFeatures ?? []) {
        const entry = feature.translations?.[tag];
        assert.ok(entry?.name?.trim() && entry.description?.trim(), feature.id + " in " + tag);
        for (const reason of ["off", "noModel"] as const) {
          if (feature.translations?.["zh-CN"]?.[reason]) assert.ok(entry?.[reason]?.trim(), feature.id + " " + reason + " in " + tag);
        }
        if (feature.id === "copilot.assistant") assert.equal(entry?.name, tag === "zh-CN" ? "智能助手" : "Copilot", tag);
        if (feature.id === "mail.assistant") assert.ok(entry?.description?.includes("CRM"), tag);
        if (feature.id === "office.sheetAi") assert.ok(entry?.description?.includes("=AI()"), tag);
      }
    }
  }
});

test("module discovery carries the feature and service display names on HTTP and MCP", async (context) => {
  const { capability, app, mcp, person } = await accountsServer(context, {
    WORKSPACE_TESTING: "1", WORKSPACE_MODULES: "files,organization,authorization,admin,models,modelsfixture",
  });
  const owner = await person("ada", "admin");
  const listed = await capability("workspace.module.list", {}, owner);
  assert.equal(listed.status, 200);
  type Service = { id: string; name: string; translations: Record<string, string> };
  const display = (items: Service[], id: string) => {
    const service = items.find((entry) => entry.id === id);
    assert.ok(service);
    return [service.name, service.translations["zh-CN"]];
  };
  assert.deepEqual(display(listed.body, "files"), ["Drive", "云端硬盘"]);
  assert.deepEqual(display(listed.body, "modelsfixture"), ["AI models test fixture", "AI 模型测试夹具"]);
  const client = await app("Catalog", owner, "read");
  const answer = await mcp("tools/call", { name: "workspace_module_list", arguments: {} }, client.headers);
  assert.equal(answer.status, 200);
  assert.ok(!answer.body.result.isError);
  assert.deepEqual(display(JSON.parse(answer.body.result.content[0].text), "modelsfixture"), display(listed.body, "modelsfixture"));
});

test("admin.setting.list and models.feature.list serve module display names and module-owned translations without central catalogs", async (context) => {
  const { capability, person } = await accountsServer(context, {
    WORKSPACE_TESTING: "1", WORKSPACE_MODULES: "files,office,organization,authorization,admin,localization,models,modelsfixture",
  });
  const owner = await person("ada", "admin");

  const settings = await capability("admin.setting.list", { scope: "organization" }, owner);
  assert.equal(settings.status, 200);
  type SettingRow = {
    key: string; module: string; moduleDisplay?: { name: string; translations?: Record<string, string> };
    translations?: Record<string, { label?: string; description?: string; options?: Record<string, string> }>;
  };
  const byKey = (key: string) => (settings.body as SettingRow[]).find((entry) => entry.key === key);

  const officeSetting = byKey("office.generation.maxSlides");
  assert.ok(officeSetting);
  assertDisplay(officeSetting.moduleDisplay, "Document tools", "文档工具");
  assert.equal(officeSetting.translations?.["zh-CN"]?.label, "生成的演示文稿的幻灯片数");

  const filesSetting = byKey("files.maxUploadMegabytes");
  assert.ok(filesSetting);
  assert.equal(filesSetting.moduleDisplay?.name, "Drive");
  assert.equal(filesSetting.moduleDisplay?.translations?.["zh-CN"], "云端硬盘");
  assert.equal(filesSetting.translations?.["zh-CN"]?.label, "最大上传文件");

  const serverSetting = byKey("workspace.mcpAdministration");
  assert.ok(serverSetting);
  assertDisplay(serverSetting.moduleDisplay, "Server", "服务器");
  assert.equal(serverSetting.translations?.["zh-CN"]?.label, "通过 MCP 管理");

  const features = await capability("models.feature.list", {}, owner);
  assert.equal(features.status, 200);
  type FeatureRow = { id: string; translations?: Record<string, { name?: string; description?: string }> };
  const featureById = (id: string) => (features.body as { features: FeatureRow[] }).features.find((entry) => entry.id === id);
  assert.equal(featureById("office.generation")?.translations?.["zh-CN"]?.name, "生成演示文稿");
  assert.equal(featureById("modelsfixture.summaries")?.translations?.["zh-CN"]?.name, "测试摘要");

  const changed = await capability("localization.preferences.update", {
    changes: { uiLocale: { value: "ja-JP", expectedVersion: 0 } },
  }, owner);
  assert.equal(changed.status, 200);
  const japanese = await capability("admin.setting.list", { scope: "organization" }, owner);
  assert.equal(japanese.status, 200);
  const row = (japanese.body as SettingRow[]).find(entry => entry.key === "workspace.mcpAdministration");
  assert.deepEqual(Object.keys(row?.moduleDisplay?.translations ?? {}), ["ja-JP"]);
  const departments = (japanese.body as SettingRow[]).find(entry => entry.key === "organization.directoryVisibility");
  assert.deepEqual(Object.keys(departments?.translations ?? {}), ["ja-JP"]);
  assert.equal(departments?.translations?.["ja-JP"]?.options?.selected_departments, "選択した部門のみ");
  const language = (japanese.body as SettingRow[]).find(entry => entry.module === "localization");
  assert.deepEqual(Object.keys(language?.translations ?? {}), ["ja-JP"]);
  const translated = await capability("models.feature.list", {}, owner);
  assert.equal(translated.status, 200);
  const generation = (translated.body.features as FeatureRow[]).find(entry => entry.id === "office.generation");
  assert.deepEqual(Object.keys(generation?.translations ?? {}), ["ja-JP"]);
});

test("Chat explains unavailable summaries in each reader's language (GLB-019, HAT-88)", async (context) => {
  const { capability, person, call } = await accountsServer(context, {
    WORKSPACE_MODULES: "files,drive,organization,authorization,admin,localization,chat,models",
  });
  const reader = await person("ada", "member");
  const other = await person("grace", "member");
  const updated = await capability("localization.preferences.update", {
    changes: { uiLocale: { value: "zh-CN", expectedVersion: 0 } },
  }, reader);
  assert.equal(updated.status, 200);
  async function reasons(headers: typeof reader) {
    const catalog = await call("GET", "/workspace-api/capabilities", undefined, headers);
    assert.equal(catalog.status, 200);
    return ["chat.agent.catchup", "chat.summary.create"].map(id =>
      catalog.body.find((entry: { id: string }) => entry.id === id)?.availability);
  }
  const reason = "你的组织尚未开启“聊天未读摘要”。管理员可以前往“管理控制台 › 应用 › AI 模型与策略 › 功能”开启。";
  const [chinese, english] = await Promise.all([reasons(reader), reasons(other)]);
  for (const entry of chinese) assert.deepEqual(entry, { state: "not_enabled", reason });
  for (const entry of english) assert.match(entry.reason, /^Catch-up in Chat is turned off/);

  const feature = installed.flatMap(({ manifest }) => manifest.aiFeatures ?? []).find(({ id }) => id === "chat.catchUp");
  assert.ok(feature);
  let expectedVersion = updated.body.preferences.uiLocale.version;
  for (const { tag } of interfaceLanguages) {
    if (tag === "en-US" || tag === "zh-CN") continue;
    const changed = await capability("localization.preferences.update", {
      changes: { uiLocale: { value: tag, expectedVersion } },
    }, reader);
    assert.equal(changed.status, 200, tag);
    expectedVersion = changed.body.preferences.uiLocale.version;
    const label = feature.translations?.[tag]?.name;
    assert.ok(label, tag);
    for (const entry of await reasons(reader)) {
      assert.equal(entry.state, "not_enabled");
      assert.ok(entry.reason.includes(label), entry.reason);
      assert.doesNotMatch(entry.reason, /is turned off for your organization|你的组织尚未开启/);
    }
  }
});
