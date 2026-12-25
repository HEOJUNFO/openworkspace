import assert from "node:assert/strict";
import { test } from "node:test";
import { grantActs } from "@open-workspace/core/grant";
import { DEFAULT_LEARNING_EMPLOYEE_NOTICE } from "@open-workspace/core/learning";
import { interfaceLanguages, type LocaleTag } from "@open-workspace/core/localization";
import { computeDocumentFacts, computeRequestFacts, documentCount, requestFact } from "@open-workspace/core/pending-changes";
import { deriveContext } from "@open-workspace/intl/context";
import { formatInputNumber, formatters } from "@open-workspace/intl/format";
import { argumentsOf, compareCatalogs, formatMessage, loadMessageRuntime } from "@open-workspace/intl/messages";
import { capabilityLabel, capabilityText } from "../capabilities.ts";
import { englishMessages, loadLocale, missingMessages, pickLocalized, registerMessages, setOrganizationTexts, translate } from "./index.ts";
import english from "./messages.ts";
import chinese from "./zh-CN.ts";

test("Office action labels describe the affected content or permission and keep custom text intact (GLB-021)", async () => {
  for (const locale of ["en-US", "zh-CN", "de-DE"] as const) {
    await loadLocale(locale);
    const t = (id: string) => translate(id, locale);
    for (const [id, en, zh, de] of [
      ["office.board.add", "Add whiteboard elements", "添加白板元素", "Whiteboard-Elemente hinzufügen"],
      ["office.board.change", "Edit a whiteboard element", "编辑白板元素", "Whiteboard-Element bearbeiten"],
      ["office.part.grant", "Grant edit access to a protected part", "授予受保护区域的编辑权限", "Bearbeitungsrecht für geschützten Bereich erteilen"],
      ["office.range.append", "Append a record to a range or table", "向区域或表格追加记录", "Datensatz an Bereich oder Tabelle anhängen"],
      ["office.range.remove", "Remove a range name", "移除区域名称", "Bereichsnamen entfernen"],
      ["office.review.get", "View review settings for agent changes", "查看智能体改动审核设置", "Prüfeinstellungen für Änderungen durch Agenten anzeigen"],
      ["office.sheet.ai.cell", "Process cells with AI", "使用 AI 处理单元格", "Zellen mit KI verarbeiten"],
      ["office.sheet.canvas", "Create or refine a spreadsheet canvas", "新建或完善电子表格画布", "Tabellenarbeitsfläche erstellen oder verfeinern"],
    ]) {
      assert.equal(capabilityLabel(t, id), locale === "en-US" ? en : locale === "zh-CN" ? zh : de, id);
    }
    assert.equal(capabilityText(t, "office.board.add.xlsx"), "office.board.add.xlsx");
    assert.equal(capabilityText(t, "OpenAI – office.range.remove"), "OpenAI – office.range.remove");
  }
});

test("import names count files and embedded titles retain the product name", async () => {
  await loadMessageRuntime();
  const id = "workspace.import.filesName";
  assert.equal(formatMessage("en-US", english[id], { count: 2 }), "2 files");
  assert.equal(formatMessage("zh-CN", chinese[id], { count: 2 }), "2 个文件");
  for (const key of ["workspace.embedPickerTitle", "workspace.embedEditorTitle"] as const) {
    assert.notEqual(english[key], chinese[key]);
    assert.ok(chinese[key].endsWith(" · Open Workspace"));
  }
});

test("document counts retain their meaning in both languages, without interpreting a custom summary (GLB-021)", async () => {
  await loadMessageRuntime();
  const facts = computeDocumentFacts("doc", {}, { body: { dataStream: "One\rTwo\rThree\r\n" } });
  const metric = documentCount(facts, facts.summaryLines[0]);
  assert.deepEqual(metric, { key: "paragraphsAdded", count: 3 });
  const id = `workspace.attention.document.${metric!.key}` as const;
  assert.equal(formatMessage("en-US", english[id], { count: 3 }), "3 paragraphs added");
  assert.equal(formatMessage("zh-CN", chinese[id], { count: 3 }), "新增了 3 个段落");
  assert.equal(documentCount(facts, "1 paragraph added"), undefined);
  assert.equal(documentCount(facts, "Summary: 3 paragraphs added"), undefined);
});

test("the facts of a request read in every language, with amounts in the reader's format (GLB-021)", async () => {
  await loadMessageRuntime();
  const facts = computeRequestFacts({
    capability: "mail.message.send", effect: "external", organizationDomains: ["example.com"],
    shown: { to: ["ada@example.com", "vendor@outside.example"], text: "Pay USD 12500." },
  });
  const lines = async (tag: LocaleTag, computed = facts) => {
    const catalog: Record<string, string> = tag === "en-US" ? english : tag === "zh-CN" ? chinese : (await import(`./locales/${tag}.ts`)).default;
    const display = formatters(deriveContext({ uiLocale: tag, formatLocale: tag, timeZone: "UTC" }).context);
    return computed.summaryLines.map(line => {
      const fact = requestFact(computed, line, (amount, currency) => formatInputNumber(display, amount, currency))!;
      const id = `workspace.attention.request.${fact.key}`;
      assert.ok(catalog[id], tag + " " + id);
      return formatMessage(tag, catalog[id], fact.params, display.messages);
    });
  };
  assert.deepEqual(await lines("en-US"), [
    "Recipients: ada@example.com, vendor@outside.example", "Reaches outside organization (vendor@outside.example)",
    "Amounts: $12,500.00", "Affects 2 people", "Cannot be undone once confirmed",
  ]);
  assert.deepEqual(await lines("zh-CN"), [
    "收件人：ada@example.com, vendor@outside.example", "涉及组织外部（vendor@outside.example）",
    "金额：US$12,500.00", "影响 2 人", "确认后不可撤销",
  ]);
  const many = computeRequestFacts({ effect: "external", shown: { to: Array.from({ length: 6 }, (_, index) => `p${index}@example.com`) } });
  const unnamed = computeRequestFacts({ effect: "external" });
  assert.match((await lines("en-US", many))[0], /, p4@example\.com \(\+1 more\)$/);
  assert.match((await lines("zh-CN", many))[0], /, p4@example\.com（另有 1 人）$/);
  assert.equal((await lines("zh-CN", unnamed))[0], "涉及组织外部");
  for (const { tag } of interfaceLanguages) {
    const read = [...await lines(tag), ...await lines(tag, many), ...await lines(tag, unnamed)];
    if (tag !== "en-US") for (const line of read) assert.doesNotMatch(line, /Recipients|Reaches|Amounts|Affects|Cannot/, tag);
  }
});

test("every grant act has a consent phrase in English and Chinese (AGP-030)", () => {
  const prefix = "workspace.grantAct.";
  const expected = [...grantActs, "other"].map(act => prefix + act).sort();
  for (const catalog of [english, chinese]) {
    assert.deepEqual(Object.keys(catalog).filter(id => id.startsWith(prefix)).sort(), expected);
  }
});

test("the workspace's Chinese catalog has every message, with its English source's arguments (GLB-021)", async () => {
  const own = Object.fromEntries(Object.entries(chinese).filter(([id]) => id in english));
  assert.deepEqual(await compareCatalogs(english, own), []);
  // The others translate texts whose English is kept beside them in code: the names of the sample files.
  for (const [id, text] of Object.entries(chinese).filter(([id]) => !(id in english))) {
    assert.match(id, /^workspace\.sample\./);
    assert.equal((await argumentsOf(text)).size, 0, id);
  }
});

test("pickLocalized honors organization language packs, registers English sources, follows BCP-47 fallbacks, and reports missing translations (GLB-021, GLB-023, GLB-024)", async () => {
  try {
    // (a) Org language-pack override precedence + englishMessages() includes dynamic IDs.
    const overrideId = "admin.module.widgets";
    setOrganizationTexts({
      locale: "zh-CN",
      revision: "pack:zh-CN:1:abc",
      entries: new Map([[overrideId, { source: "Widgets", text: "自定义组件" }]]),
    });
    assert.equal(pickLocalized("Widgets", { "zh-CN": "组件" }, "zh-CN", overrideId), "自定义组件");
    const sources = await englishMessages();
    assert.equal(sources.get(overrideId), "Widgets");
    // Stale source falls back to the module's own catalog translation.
    assert.equal(pickLocalized("Widgets v2", { "zh-CN": "组件" }, "zh-CN", overrideId), "组件");
    setOrganizationTexts(undefined);

    // (b) BCP-47 fallback chains: zh-Hans-CN -> zh-CN, en-GB -> English.
    assert.equal(pickLocalized("Document tools", { "zh-CN": "文档工具" }, "zh-Hans-CN", "admin.module.office"), "文档工具");
    assert.equal(pickLocalized("Document tools", { "zh-CN": "文档工具" }, "en-GB", "admin.module.office"), "Document tools");

    // (c) missingMessages("zh-CN") records missing translations when translations is empty/undefined AND when only a fallback tag (en-US) matches.
    const emptyId = "admin.setting.widgets.empty.label";
    const fallbackOnlyId = "admin.setting.widgets.fallback.label";
    const translatedId = "admin.setting.widgets.translated.label";
    assert.equal(pickLocalized("Empty setting", undefined, "zh-CN", emptyId), "Empty setting");
    assert.equal(pickLocalized("Fallback setting", { "en-US": "Fallback setting (US)" }, "zh-CN", fallbackOnlyId), "Fallback setting (US)");
    assert.equal(pickLocalized("Translated setting", { "zh-CN": "已翻译设置" }, "zh-CN", translatedId), "已翻译设置");

    const missing = missingMessages("zh-CN").map((entry) => entry.id);
    assert.ok(missing.includes(emptyId), `expected ${emptyId} in missingMessages`);
    assert.ok(missing.includes(fallbackOnlyId), `expected ${fallbackOnlyId} in missingMessages`);
    assert.ok(!missing.includes(translatedId), `did not expect ${translatedId} in missingMessages`);

    // Once a matching zh-CN translation is provided, the entry is cleared from missingMessages.
    assert.equal(pickLocalized("Fallback setting", { "zh-CN": "回退设置", "en-US": "Fallback setting (US)" }, "zh-CN", fallbackOnlyId), "回退设置");
    assert.ok(!missingMessages("zh-CN").some((entry) => entry.id === fallbackOnlyId));
  } finally {
    setOrganizationTexts(undefined);
  }
});

test("The localized learning notice tracks the default notice served to employees", () => {
  assert.equal(english["workspace.learning.notice"], DEFAULT_LEARNING_EMPLOYEE_NOTICE);
});

test("a failed English catalog waits for other modules before first paint and can be retried", async () => {
  let fail = true;
  let release!: () => void;
  const slow = new Promise<void>(resolve => { release = resolve; });
  registerMessages("missingChunk", {
    "en-US": async () => {
      if (fail) throw new Error("unavailable");
      return { default: { "missingChunk.ready": "Ready" } };
    },
  });
  registerMessages("delayedChunk", {
    "en-US": async () => ({ default: { "delayedChunk.title": "Title" } }),
    "zh-CN": async () => {
      await slow;
      return { default: { "delayedChunk.title": "标题" } };
    },
  });
  await assert.rejects(loadLocale("en-US"), /unavailable/);
  const painting = loadLocale("zh-CN").catch((error: Error) => {
    assert.equal(error.message, "unavailable");
    return translate("delayedChunk.title", "zh-CN");
  });
  await new Promise(resolve => setTimeout(resolve, 0));
  release();
  assert.equal(await painting, "标题");
  fail = false;
  await loadLocale("zh-CN");
  assert.equal(translate("missingChunk.ready", "zh-CN"), "Ready");
});

test("a language switch includes catalogs registered while the organization pack is pending (GAT-11)", async () => {
  let release!: () => void;
  let entered!: () => void;
  const pack = new Promise<void>(resolve => { release = resolve; });
  const started = new Promise<void>(resolve => { entered = resolve; });
  let attempts = 0;
  registerMessages("offlineModule", {
    "de-DE": async () => {
      attempts++;
      entered();
      throw new Error("offline");
    },
  });
  const switching = loadLocale("de-DE", { organizationPack: pack });
  await started;
  assert.equal(attempts, 1);
  registerMessages("lateModule", {
    "en-US": async () => ({ default: { "lateModule.subject": "Subject" } }),
    "de-DE": async () => ({ default: { "lateModule.subject": "Betreff" } }),
  });
  await loadLocale("en-US");
  release();
  await switching;
  assert.equal(translate("lateModule.subject", "de-DE"), "Betreff");
  assert.equal(attempts, 1);
});
