import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import admin from "../modules/admin/client/messages.ts";
import adminChinese from "../modules/admin/client/messages.zh-CN.ts";
import { localizeStarter } from "../modules/approvals/client/starters.ts";
import { savedStarterText, starterChain, starterChoice, starterSchema, starterSummary } from "../platform/core/src/approval-starters.ts";
import { interfaceLanguages } from "../platform/core/src/localization.ts";
import { STARTER_PACKS } from "../platform/core/src/starter-packs.ts";
import { flowTemplates, starterTemplates } from "../modules/automation/server/draft.ts";
import { starterWords } from "../modules/automation/server/starter-catalog.ts";
import flows from "../modules/automation/client/messages.zh-CN.ts";
import { formTemplates } from "../modules/forms/contracts/templates.ts";
import forms from "../modules/forms/client/messages.zh-CN.ts";
import { starterGroups } from "../modules/office/server/starter-groups.ts";
import { localTemplate, officeStarters } from "../modules/office/client/templates.ts";
import { siteStarters } from "../modules/sites/client/starter-titles.ts";
import { applyLocale, getLocale, missingMessages, registerMessages, translateText } from "../platform/client-core/src/i18n/index.ts";
import { approvalStarterTemplates } from "../platform/core/src/approvals.ts";
import { brandImages } from "../platform/server-core/src/config/brand.ts";
import { catalogProblems, packProblems } from "./message-catalogs.ts";
import { uiContentProblems } from "./ui-content.ts";

test("UI checks cover translated loading placeholders and literal accessible text", () => {
  const check = source => uiContentProblems(source, id => id === "demo.wait" ? "Loading changes…" : "Loading failed.");
  for (const source of [
    "<input placeholder='Search files'/>",
    '<button onClick={() => open()} aria-description="Open editor"/>',
    '<Button icon={<Check/>} aria-label="Open"/>',
    '<button disabled={count > 0} title="Open"/>',
    '<button aria-label={"Open"}/>',
    '<button data-tooltip="Create"/>',
    '<div role="status">{t("demo.wait")}</div>',
    '<p>Loading…</p>',
    '<Suspense fallback={t("demo.wait")}>',
    '<React.Suspense fallback={<Spinner/>}>',
  ]) assert.equal(check(source).length, 1, source);
  for (const source of [
    '<input placeholder={t("demo.search")}/>',
    'options.header.title = "editor.comments.title"',
    'const title = "editor.title"',
    '<div role="alert">{t("demo.error")}</div>',
    '<button disabled>{t("demo.wait")}</button>',
    '<Suspense fallback={<LoadingBar label={t("demo.wait")}/>}>',
    '<progress value={transferred} max={total}/>',
  ]) assert.deepEqual(check(source), [], source);
});

test("paired catalogs reject missing, blank, orphaned and incompatible messages (GLB-021)", async () => {
  const source = { "app.notice": "{named, select, yes {Hello {name}} other {Hello}}" };
  assert.deepEqual(await catalogProblems({ hello: "Hello" }, { hello: "你好" }), ["hello: expected a namespaced message id"]);
  assert.deepEqual(await catalogProblems(source, {}), ["app.notice: missing"]);
  assert.deepEqual(await catalogProblems({}, { "app.notice": "你好" }), ["app.notice: not in the source catalog"]);
  assert.deepEqual(await catalogProblems({ "app.empty": "Empty" }, { "app.empty": "  " }), ["app.empty: empty zh-CN message"]);
  assert.deepEqual(await catalogProblems(source, { "app.notice": "你好，{name}" }), ["app.notice: arguments differ (-named)"]);
  assert.deepEqual(await catalogProblems(source, {
    "app.notice": "{named, select, yes {你好，{name}} other {你好}}",
    "app.template.first.name": "第一个模板",
  }), []);
});

test("partial packs may omit ids but reject unknown labels, blank messages and broken parameters", async () => {
  const source = { "app.name": "OpenAI", "app.greeting": "Hello, {name}", "app.menu.file": "File" };
  assert.deepEqual(await packProblems(source, { "app.name": "OpenAI" }), []);
  assert.deepEqual(await packProblems(source, { "app.menu.file": "Fichier" }), []);
  assert.deepEqual(await packProblems(source, {}), ["empty catalog"]);
  assert.deepEqual(await packProblems(source, { "app.menu.fille": "Fichier" }), ["app.menu.fille: not in the source catalog"]);
  assert.deepEqual(await packProblems(source, { "app.name": "  " }), ["app.name: empty translation"]);
  assert.deepEqual(await packProblems(source, { "app.greeting": "Bonjour" }), ["app.greeting: arguments differ (-name)"]);
});

test("a complete pack cannot fall back to English for a missing inline label", async () => {
  const source = { "app.name": "OpenAI", "app.menu.share": "Share" };
  const pack = { "app.name": "OpenAI" };
  assert.deepEqual(await packProblems(source, pack, "partial"), []);
  assert.deepEqual(await packProblems(source, pack, "complete"), ["app.menu.share: missing"]);
  assert.deepEqual(await packProblems(source, { ...pack, "app.menu.share": "Partager" }, "complete"), []);
});

test("the setup checklist translates registered steps and the effect of deferring them (SET-053)", async () => {
  const { installed } = await import("../apps/api/src/modules.ts");
  const { administratorStep } = await import("../modules/identity/server/index.ts");
  const { interfaceSetupStep } = await import("../modules/admin/server/interface.ts");
  const steps = [administratorStep, interfaceSetupStep, ...installed.flatMap(({ manifest }) => manifest.setup ?? [])];
  for (const step of steps) {
    const [module, name] = step.id.split(".");
    for (const { tag } of interfaceLanguages) {
      const file = tag === "en-US" ? "messages" : tag === "zh-CN" ? "messages.zh-CN" : "locales/" + tag;
      const { default: catalog } = await import(`../modules/${module}/client/${file}.ts`);
      for (const field of ["title", "description", "meanwhile"]) {
        if (!step[field]) continue;
        const id = `${module}.setup.${name}.${field}`;
        assert.ok(catalog[id]?.trim(), tag + " " + id);
      }
    }
  }
});

test("restore reports cover every action, skip reason and invalidated credential (ENT-043)", async () => {
  const { restoreActions, restoreSkips } = await import("../platform/core/src/operations.ts");
  const { invalidations } = await import("../platform/database/src/schema/operations.ts");
  const ids = [
    ...restoreActions.map(id => "admin.restore.action." + id),
    ...restoreSkips.map(id => "admin.restore.skip." + id),
    ...invalidations.map(([id]) => "admin.restore.invalidated." + id),
  ];
  for (const { tag } of interfaceLanguages) {
    const catalog = tag === "en-US" ? admin : tag === "zh-CN" ? adminChinese : (await import(`../modules/admin/client/locales/${tag}.ts`)).default;
    for (const id of ids) assert.ok(catalog[id]?.trim(), tag + " " + id);
  }
});

test("Admin translates every registered feature suite and its included items (BP93)", async () => {
  const { FEATURE_SUITES_CATALOG } = await import("../platform/core/src/feature-suites.ts");
  for (const { tag } of interfaceLanguages) {
    const catalog = tag === "en-US" ? admin : tag === "zh-CN" ? adminChinese : (await import(`../modules/admin/client/locales/${tag}.ts`)).default;
    for (const suite of FEATURE_SUITES_CATALOG) {
      const prefix = "admin.featureSuites.suite." + suite.id;
      for (const field of ["name", "summary", ...suite.includes.map((_, index) => "include." + index)]) {
        const id = prefix + "." + field;
        assert.ok(catalog[id]?.trim(), tag + " " + id);
      }
    }
  }
});

test("Admin describes every registered ontology term in each language without translating its id", async () => {
  const { installed } = await import("../apps/api/src/modules.ts");
  const { coreTypes, coreRelations } = await import("../platform/core/src/ontology.ts");
  const terms = [...coreTypes, ...coreRelations, ...installed.flatMap(({ manifest: { knowledge } }) => [
    ...(knowledge?.types ?? []), ...(knowledge?.relations ?? []),
  ])];
  for (const { tag } of interfaceLanguages) {
    const catalog = tag === "en-US" ? undefined : tag === "zh-CN" ? adminChinese : (await import(`../modules/admin/client/locales/${tag}.ts`)).default;
    for (const { id, description } of terms) {
      const label = catalog ? catalog[`admin.admin.ontology.${id}`] : description;
      assert.ok(label?.trim(), tag + " " + id);
      if (catalog) assert.notEqual(label, description, tag + " " + id);
    }
  }
});

test("AI model settings translate every registered use and speech model note (GLB-021)", async () => {
  const { installed } = await import("../apps/api/src/modules.ts");
  const { presets } = await import("../modules/models/server/presets.ts");
  const sources = new Map();
  for (const use of installed.flatMap(({ manifest }) => manifest.models ?? [])) {
    sources.set(`models.admin.use.${use.id}.label`, use.label);
    sources.set(`models.admin.use.${use.id}.description`, use.description);
  }
  for (const preset of presets) {
    for (const model of [...(preset.speechModels ?? []), ...(preset.ttsModels ?? [])]) {
      const key = `models.admin.preset.${preset.id}.model.${model.id.replaceAll("/", ".")}.note`;
      assert.ok(!sources.has(key), key);
      sources.set(key, model.note);
    }
  }
  for (const { tag } of interfaceLanguages) {
    const file = tag === "en-US" ? "messages" : tag === "zh-CN" ? "messages.zh-CN" : "locales/" + tag;
    const { default: catalog } = await import(`../modules/models/client/${file}.ts`);
    for (const { id } of presets) {
      for (const field of ["name", "description"]) {
        const key = `models.preset.${id}.${field}`;
        assert.ok(catalog[key]?.trim(), tag + " " + key);
      }
    }
    for (const [key, source] of sources) {
      const text = tag === "en-US" ? source : catalog[key];
      assert.ok(text?.trim(), tag + " " + key);
      for (const token of ["=AI()", "PDF", "PNG", "Copilot"]) {
        if (source.includes(token)) assert.ok(text.includes(token), tag + " " + key + " " + token);
      }
    }
  }
});

test("interface packs preserve registered provider names and machine values in every language", async () => {
  const names = {
    models: ["models.preset.openai.name", "models.preset.anthropic.name", "models.preset.deepseek.name"],
    mail: ["mail.provider.microsoft", "mail.add.microsoft"],
    calendar: ["calendar.coex.provider.microsoft", "calendar.coex.provider.google"],
    automation: ["flows.datasync.kind.postgres", "flows.webhook.placeholder.signatureHeader", "flows.webhook.timestampFormat.timestampRaw"],
  };
  for (const [module, ids] of Object.entries(names)) {
    const { default: source } = await import(`../modules/${module}/client/messages.ts`);
    for (const { tag } of interfaceLanguages) {
      if (tag === "en-US") continue;
      const file = tag === "zh-CN" ? "messages.zh-CN" : "locales/" + tag;
      const { default: translated } = await import(`../modules/${module}/client/${file}.ts`);
      for (const id of ids) {
        assert.ok(source[id]);
        assert.equal(translated[id], source[id], tag + " " + id);
      }
    }
  }
});

test("apps with the same name in the launcher and module directory agree in every language", async () => {
  const apps = [
    "approvals", "calendar", "chat", "contacts", "copilot", "drive", "forms",
    "mail", "meet", "notifications", "projects", "sites", "workbench",
  ];
  for (const app of apps) {
    const path = new URL(`../modules/${app}/module.json`, import.meta.url);
    const { translations } = JSON.parse(readFileSync(path, "utf8"));
    const id = `${app}.app.${app}.name`;
    for (const { tag } of interfaceLanguages) {
      if (tag === "en-US") continue;
      const file = tag === "zh-CN" ? "messages.zh-CN" : "locales/" + tag;
      const { default: messages } = await import(`../modules/${app}/client/${file}.ts`);
      assert.ok(messages[id]?.trim(), tag + " " + id);
      assert.equal(messages[id], translations[tag].name, tag + " " + id);
    }
  }
});

test("the flow gallery and the saved starter agree on each localized name, description and step", async () => {
  for (const { tag } of interfaceLanguages) {
    if (tag === "en-US") continue;
    const catalog = tag === "zh-CN" ? flows : (await import(`../modules/automation/client/locales/${tag}.ts`)).default;
    for (const { id, name, description, steps } of starterTemplates(starterWords(tag))) {
      const prefix = `flows.template.${id}.`;
      assert.equal(name, catalog[prefix + "name"], tag + " " + id);
      assert.equal(description, catalog[prefix + "description"], tag + " " + id);
      assert.deepEqual(steps, steps.map((_, i) => catalog[prefix + "step" + (i + 1)]), tag + " " + id);
    }
  }
});

test("call diagnostics preserve deployment keys, protocols and TURN URL examples in every language", async () => {
  const { default: source } = await import("../modules/rtc/server/messages.ts");
  for (const { tag } of interfaceLanguages) {
    if (tag === "en-US") continue;
    const file = tag === "zh-CN" ? "messages.zh-CN" : "locales/" + tag;
    const { default: translated } = await import(`../modules/rtc/server/${file}.ts`);
    assert.deepEqual(await packProblems(source, translated, "complete"), [], tag);
    for (const [id, text] of Object.entries(source)) {
      const tokens = text.match(/WORKSPACE_RTC_[A-Z_]+|turn:…\?transport=tcp|turns:…|TCP|TLS|UDP|STUN|TURN|Matrix|SIP/g) ?? [];
      for (const token of tokens) assert.ok(translated[id].includes(token), tag + " " + id + " " + token);
    }
  }
});

test("translated instructions keep product names, service paths and endpoints intact", async () => {
  const examples = {
    admin: {
      "admin.brand.colorForm": ["#rrggbb", "#0b5c4a"],
      "admin.brand.navigationHint": ["https://", "#/files"],
      "admin.brand.imageLimits": ["PNG", "JPEG", "GIF", "WebP", "SVG"],
      "admin.brand.builtIn": ["Open Workspace"],
      "admin.mail.step.route.relay": ["smtp-relay.gmail.com", "Google Workspace", "smtp.office365.com", "Microsoft 365", "587", "STARTTLS"],
      "admin.mail.step.verify.text": ["TXT", "no-reply"],
      "admin.mail.record.unknown.spf": ["v=spf1 include:_spf.google.com ~all", "Google Workspace"],
    },
    contacts: {
      "contacts.carddav.lead": ["Apple", "Thunderbird", "Android", "DAVx⁵"],
      "contacts.carddav.url": ["CardDAV"],
    },
    copilot: {
      "copilot.step.createOffice": ["Univer"],
      "copilot.profile.title": ["agent.md"],
      "copilot.profile.import": ["agent.md"],
      "copilot.profile.export": ["agent.md"],
      "copilot.next.scope": ["projects.project.get"],
    },
    mail: { "mail.admin.setupExternal": ["Gmail", "Microsoft 365", "iCloud"] },
    models: {
      "models.preset.openai-compatible.description": ["OpenAI", "API", "vLLM", "SGLang", "Ollama", "Xinference"],
      "models.preset.self-hosted.description": ["Open Workspace", "services/llm"],
      "models.preset.deepl.description": ["DeepL", "https://api-free.deepl.com/v2"],
    },
  };
  for (const [module, labels] of Object.entries(examples)) {
    const { default: source } = await import(`../modules/${module}/client/messages.ts`);
    for (const { tag } of interfaceLanguages) {
      if (tag === "en-US") continue;
      const file = tag === "zh-CN" ? "messages.zh-CN" : "locales/" + tag;
      const { default: translated } = await import(`../modules/${module}/client/${file}.ts`);
      for (const [id, tokens] of Object.entries(labels)) {
        assert.notEqual(translated[id], source[id], tag + " " + id);
        for (const token of tokens) assert.ok(translated[id]?.includes(token), tag + " " + id + " " + token);
      }
    }
  }
});

test("every brand image has labels for its preview and controls in every interface language (U4)", async () => {
  for (const { tag } of interfaceLanguages) {
    const catalog = tag === "en-US" ? admin : tag === "zh-CN" ? adminChinese : (await import(`../modules/admin/client/locales/${tag}.ts`)).default;
    for (const slot of brandImages) {
      for (const suffix of ["", "Hint", "Current", "File", "Remove"]) {
        const id = `admin.brand.${slot}${suffix}`;
        assert.ok(catalog[id]?.trim(), tag + " " + id);
        if (tag === "zh-CN") assert.match(catalog[id], /\p{Script=Han}/u, id);
        if (tag !== "en-US") assert.notEqual(catalog[id], admin[id], tag + " " + id);
      }
    }
  }
});

test("every form, flow and approval starter has a Chinese gallery entry (GLB-024)", () => {
  function check(catalog, prefix, fields) {
    for (const field of fields) {
      const id = `${prefix}.${field}`;
      assert.match(catalog[id] ?? "", /\p{Script=Han}/u, id);
    }
  }
  for (const { id } of formTemplates) check(forms, `forms.template.form.${id}`, ["name", "subtitle"]);
  for (const { id, steps } of flowTemplates) {
    check(flows, `flows.template.${id}`, ["name", "description", ...steps.map((_, index) => `step${index + 1}`)]);
  }
  for (const starter of approvalStarterTemplates) {
    const summary = starterSummary(starter, "zh-CN");
    assert.match(summary.name, /\p{Script=Han}/u);
    assert.match(summary.description, /\p{Script=Han}/u);
    assert.equal(localizeStarter(starter, "zh-CN").name, summary.name);
    assert.deepEqual(localizeStarter(starter, "en-US"), starter);
  }
});

test("every approval starter translates labels without changing stored choices or routing predicates", () => {
  const industry = STARTER_PACKS.flatMap(pack => pack.customApprovals ?? []);
  for (const item of industry) {
    for (const key of ["name", "description"]) {
      assert.equal(savedStarterText(item.slug, key, item[key].en, "zh-CN"), item[key]["zh-CN"]);
      assert.equal(savedStarterText(item.slug, key, "Custom wording", "zh-CN"), "Custom wording");
    }
  }
  const starters = [...approvalStarterTemplates, ...industry];
  for (const { slug, formSchema, chainSpec } of starters) {
    const before = structuredClone({ formSchema, chainSpec });
    const localized = starterSchema(slug, formSchema, "zh-CN");
    const translated = text => assert.match(text, /\p{Script=Han}/u, slug + " " + text);
    for (const field of localized.fields) {
      translated(field.label);
      if (field.description) translated(field.description);
      if (field.placeholder) translated(field.placeholder);
      for (const column of field.columns ?? []) translated(column.label);
      for (const option of field.options ?? []) {
        if (field.id !== formSchema.currencyFieldId) translated(starterChoice(slug, field, option, "zh-CN"));
        assert.equal(starterChoice(slug, field, option, "en-US"), option);
      }
      assert.deepEqual(field.options, formSchema.fields.find(f => f.id === field.id).options);
    }
    function checkNodes(nodes, source) {
      for (const [index, node] of nodes.entries()) {
        translated(node.label);
        assert.equal(node.id, source[index].id);
        if (node.kind !== "branch") continue;
        for (const [i, branch] of node.branches.entries()) {
          translated(branch.label);
          const original = source[index].branches[i];
          assert.deepEqual(branch.when, original.when);
          checkNodes(branch.steps, original.steps);
        }
        checkNodes(node.defaultSteps, source[index].defaultSteps);
      }
    }
    checkNodes(starterChain(slug, chainSpec, "zh-CN").nodes, chainSpec.nodes);
    assert.deepEqual({ formSchema, chainSpec }, before);
  }
});

test("every built-in has a default category in both languages without changing its identity", async () => {
  const english = (await import("../platform/client-core/src/i18n/messages.ts")).default;
  const chinese = (await import("../platform/client-core/src/i18n/zh-CN.ts")).default;
  const groups = [...officeStarters, ...siteStarters.map(entry => ({ ...entry, kind: "site" })),
    ...formTemplates.map(entry => ({ ...entry, kind: "form" }))];
  assert.equal(groups.length, 180);
  const catalog = {};
  for (const { kind, category, id } of groups) {
    const categories = catalog[kind] ??= {};
    (categories[category] ??= []).push(id);
  }
  assert.deepEqual(starterGroups, catalog);
  for (const entry of groups) {
    const key = `workspace.templates.category.${entry.category}`;
    assert.ok(english[key] && chinese[key], entry.id);
  }
});

test("Office and Sites localize every gallery title and subtitle", async () => {
  const office = (await import("../modules/office/client/messages.zh-CN.ts")).default;
  const sites = (await import("../modules/sites/client/messages.zh-CN.ts")).default;
  function check(catalog, module, kind, { id, name, subtitle }) {
    for (const [key, value] of Object.entries({ name, subtitle })) {
      const message = `${module}.template.${kind}.${id}.${key}`;
      assert.match(catalog[message], /\p{Script=Han}/u, message);
      assert.doesNotMatch(value, /\p{Script=Han}/u, message);
    }
  }
  for (const entry of officeStarters) check(office, "office", entry.kind, entry);
  for (const entry of siteStarters) check(sites, "sites", "site", entry);
  assert.equal(siteStarters.length, 20);
  for (const kind of ["doc", "smartdoc", "sheet", "slide", "board", "base", "pdf"]) {
    assert.equal(officeStarters.filter(entry => entry.kind === kind).length, 20, kind);
  }
});

test("Office starters and files using older template IDs resolve in Chinese", async t => {
  const initial = getLocale();
  t.after(() => applyLocale(initial));
  registerMessages("office", {
    "en-US": () => import("../modules/office/client/messages.ts"),
    "zh-CN": () => import("../modules/office/client/messages.zh-CN.ts"),
  });
  await applyLocale("zh-CN");
  const legacyIds = [
    "brief", "notes", "guidelines", "resume", "letter", "proposal", "weekly", "wiki", "onepager",
    "budget", "roadmap", "inventory", "todo", "schedule", "launch", "pitch", "workshop", "idea", "album",
  ];
  for (const id of legacyIds) {
    assert.ok(!officeStarters.some(entry => entry.id === id), id);
    const file = localTemplate(id, "zh-CN");
    assert.ok(file, id);
    translateText(`office.template.${file.kind}.${id}.name`, file.name);
    translateText(`office.template.${file.kind}.${id}.subtitle`, file.subtitle);
  }
  for (const { id, kind, name, subtitle } of officeStarters) {
    translateText(`office.template.${kind}.${id}.name`, name);
    translateText(`office.template.${kind}.${id}.subtitle`, subtitle);
    assert.ok(localTemplate(id, "zh-CN"), id);
  }
  assert.deepEqual(missingMessages("zh-CN").filter(({ id }) => id.startsWith("office.template.")), []);
});

test("Meet telephone outcomes and Admin line options have messages in every interface language", async () => {
  const admin = ["twilio", "telnyx", "sip"];
  const dynamic = {
    admin: [...admin, ...admin.map(key => key + "Hint"), ...admin.map(key => key + "Steps"),
      "connect", "assign", "review", "register", "digest", "ip", "both", "verification", "country", "outboundProfile",
      "pending", "registered", "failedRegistration", "identity", "budget", "limit", "credentials", "rejected", "destination", "incompatible", "busy", "unreachable"],
    meet: ["ringing", "connecting", "connected", "interrupted", "ended", "missed", "declined", "cancelled", "failed",
      "busy", "occupied", "failure", "mic", "codec", "audio", "transferred", "elsewhere", "transferFailed", "refused"],
  };
  for (const [module, keys] of Object.entries(dynamic)) {
    const english = (await import(`../modules/${module}/client/messages.ts`)).default;
    const prefix = module + ".phone.";
    for (const key of keys) assert.ok(english[prefix + key]?.trim(), prefix + key);
    const ids = Object.keys(english).filter(key => key.startsWith(prefix));
    for (const { tag, state } of interfaceLanguages) {
      if (tag === "en-US" || state === "fallback") continue;
      const path = tag === "zh-CN" ? "messages.zh-CN" : `locales/${tag}`;
      const catalog = (await import(`../modules/${module}/client/${path}.ts`)).default;
      for (const id of ids) assert.ok(catalog[id]?.trim(), `${tag}: ${id}`);
    }
  }
});

test("agent calls, meeting actions, draft actions and alert severity keep their context", async () => {
  const high = { "fr-FR": "Élevée", "es-ES": "Alta", "ca-ES": "Alta", "it-IT": "Alta", "pt-BR": "Alta", "pl-PL": "Wysoka", "ar-SA": "مرتفعة" };
  for (const { tag } of interfaceLanguages) {
    const path = tag === "en-US" ? "messages" : tag === "zh-CN" ? "messages.zh-CN" : `locales/${tag}`;
    const catalog = async module => (await import(`../modules/${module}/client/${path}.ts`)).default;
    const flows = await catalog("automation");
    const meet = await catalog("meet");
    const skills = await catalog("copilot");
    assert.notEqual(flows["flows.health.callsCol"], meet["meet.home.calls"], tag);
    assert.notEqual(skills["copilot.skills.draft"], flows["flows.versions.draft"], tag);
    if (tag === "ja-JP" || tag === "de-DE" || tag === "ko-KR" || tag === "id-ID") {
      const office = await catalog("office");
      assert.notEqual(meet["meet.agenda.record"], office["office.parts.kind.base.record"], tag);
    }
    if (high[tag]) assert.equal((await catalog("admin"))["admin.alerts.severity.high"], high[tag], tag);
  }
});
