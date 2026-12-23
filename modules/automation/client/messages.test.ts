import assert from "node:assert/strict";
import { test } from "node:test";
import { dataConnectionKinds, sqlServiceKinds } from "@open-workspace/automation-contracts/data-sync";
import { applyLocale, getLocale, loadLocale, locales, registerMessages, translate } from "@open-workspace/client-core/i18n";
import { calendarOccurrenceDue } from "@open-workspace/core/calendar-occurrence";
import { deriveContext } from "@open-workspace/intl/context";
import { formatters } from "@open-workspace/intl/format";
import { argumentsOf, compareCatalogs } from "@open-workspace/intl/messages";
import { actionDescription, availabilityHint, eventDetails, eventName, inputOption, inputText, runDuration } from "./labels.ts";
import english from "./messages.ts";
import catalog from "./messages.zh-CN.ts";
import descriptions from "./actions/messages.zh-CN.ts";
import inputs from "./inputs/messages.zh-CN.ts";
import "./action-catalogs.ts";

const chinese: Record<string, string> = { ...catalog, ...descriptions, ...inputs };

registerMessages("flows", { "en-US": () => import("./messages.ts"), "zh-CN": () => import("./messages.zh-CN.ts") },
  locale => import(`./locales/${locale}.ts`));

test("Flow details localize registry events and availability while preserving technical and external text (GLB-021)", async t => {
  const original = getLocale();
  t.after(() => applyLocale(original));
  const reason = "Research in flows is turned off for your organization.";
  const unavailable = { id: "automation.ai.research", availability: { state: "not_enabled", reason } } as const;
  const custom = { type: "external.acme.received", description: "ACME {orderId} received" };
  await applyLocale("en-US");
  assert.deepEqual(eventDetails(calendarOccurrenceDue, translate), { summary: calendarOccurrenceDue.description });
  assert.equal(availabilityHint(unavailable, translate, ""), reason);
  for (const language of ["zh-CN", "de-DE"]) {
    await applyLocale(language);
    const { summary, technical } = eventDetails(calendarOccurrenceDue, translate);
    assert.equal(technical, calendarOccurrenceDue.description);
    assert.equal(summary, translate("flows.panel.eventSummary"));
    assert.notEqual(summary, english["flows.panel.eventSummary"]);
    assert.notEqual(summary, eventName(calendarOccurrenceDue.type, translate));
    assert.deepEqual(eventDetails(custom, translate), { summary: custom.description });
    assert.equal(inputText(undefined, "label", custom.description), custom.description);
    assert.equal(availabilityHint(unavailable, translate, ""), translate("flows.add.not_enabled"));
    assert.equal(availabilityHint({ id: unavailable.id, availability: { state: "ready" } }, translate, custom.description), custom.description);
  }
});

test("Flow choices distinguish schema meanings and preserve external values (GLB-021)", async t => {
  const original = getLocale();
  t.after(() => applyLocale(original));
  for (const language of ["en-US", "zh-CN", "de-DE"]) {
    await applyLocale(language);
    for (const [path, zh, de] of [
      ["mail.message.label.add", "添加标签", "Labels hinzufügen"],
      ["chat.spacegroup.preview.add", "自动邀请新群组成员", "Neue Gruppenmitglieder automatisch einladen"],
      ["chat.spacegroup.apply.add", "自动邀请新群组成员", "Neue Gruppenmitglieder automatisch einladen"],
      ["meet.meeting.create.languages.caption", "字幕语言", "Untertitelsprache"],
      ["meet.translation.interpret.caption", "字幕标识", "Untertitel-ID"],
      ["projects.project.bind.communication.column", "列号", "Spaltennummer"],
      ["automation.datanode.read.aggregate.column", "数值列名", "Name der numerischen Spalte"],
      ["models.learning.export.create.bucket", "S3 存储桶", "S3-Bucket"],
      ["copilot.feedback.submit.channel", "反馈渠道", "Feedbackkanal"],
      ["automation.trace.list.channel", "协议通道", "Protokollkanal"],
      ["rtc.call.leave.endpoint", "退出通话的设备", "Gerät zum Verlassen des Anrufs"],
      ["models.learning.export.create.endpoint", "服务地址", "Endpunktadresse"],
      ["office.sheet.generate.plan.headers", "列标题列表", "Liste der Spaltenüberschriften"],
      ["automation.outsideAgents.telemetry.record.headers", "HTTP 请求头", "HTTP-Anfrageheader"],
      ["mail.account.imap.add.imap.host", "服务器主机名", "Hostname des Servers"],
      ["calendar.appointment.create.settings.hostName", "公开显示的主办人姓名", "Öffentlicher Name des Gastgebers"],
      ["calendar.access.share.level", "访问权限级别", "Zugriffsstufe"],
      ["notifications.attention.create.level", "通知优先级", "Benachrichtigungspriorität"],
      ["office.doc.place.blocks.item.level", "标题级别", "Überschriftenebene"],
      ["drive.approval.request.approvers.item.level", "主管汇报层级", "Vorgesetztenebene"],
      ["mail.message.search.position", "跳过的邮件数", "Anzahl zu überspringender E-Mails"],
      ["todos.item.update.position", "排序值", "Sortierwert"],
      ["meet.meeting.create.postMinutes", "发布会议纪要", "Besprechungsprotokoll posten"],
      ["office.sheet.import.preview.quote", "引号字符", "Anführungszeichen"],
      ["knowledge.fact.record.quote", "引文", "Zitat"],
      ["meet.agent.floor.release", "交还发言权", "Rederecht zurückgeben"],
      ["sites.release.restore.release", "发布版本", "Veröffentlichte Version"],
      ["calendar.event.update.descriptionLines.item.runs", "文本片段", "Textabschnitte"],
      ["calendar.time.resolve.dst.skipped", "时间跳过时", "Bei übersprungener Uhrzeit"],
      ["calendar.businesscalendar.compare.with", "对比版本", "Vergleichsversion"],
      ["calendar.event.list.search.words", "搜索关键词", "Suchbegriffe"],
      ["mail.shared.member.set.sendAs", "允许以此邮箱的身份发件", "Senden unter dieser Postfachadresse zulassen"],
      ["office.presentation.outline.slides", "幻灯片页数", "Anzahl der Folien"],
      ["office.slide.add.slides", "幻灯片列表", "Folienliste"],
      ["sites.proposal.create.content.theme.text", "文字颜色", "Textfarbe"],
      ["meet.meeting.create.autoCapture.transcript", "自动转写录制内容", "Aufzeichnung automatisch transkribieren"],
      ["media.image.transform.turns", "逆时针旋转 90° 的次数", "Anzahl der 90°-Drehungen gegen den Uhrzeigersinn"],
    ] as const) {
      const field = path.split(".").at(-1)!;
      const expected = language === "en-US" ? field : language === "zh-CN" ? zh : de;
      assert.equal(inputText(path, "label", field), expected, path);
      assert.equal(inputText(undefined, "label", field), field);
    }
    for (const [path, raw, zh, de] of [
      ["office.slide.change.placement", "below", "下方", "Darunter"],
      ["sites.binding.query.filters.item.operator", "below", "小于", "Kleiner als"],
      ["office.board.add.items.item.type", "connector", "连接线", "Verbindungslinie"],
      ["chat.message.send.mentions.item.ref.kind", "connector", "连接器", "Konnektor"],
      ["sites.project.create.template", "club", "俱乐部", "Verein"],
      ["copilot.agent.face.face.shape", "controller", "游戏手柄", "Gamecontroller"],
      ["meet.followup.list.state", "following", "跟进中", "Nachverfolgung läuft"],
      ["notifications.device.register.service", "honor", "荣耀设备", "HONOR"],
      ["todos.item.complete.steps", "complete", "一并完成所有步骤", "Alle Schritte ebenfalls abschließen"],
      ["todos.item.complete.steps", "leave", "保留未完成状态", "Schritte offen lassen"],
      ["organization.group.browse.filter", "managed", "由我管理的群组", "Von mir verwaltete Gruppen"],
      ["chat.agent.mode.set.mode", "managed", "托管模式", "Verwalteter Modus"],
      ["mail.access.policy.get.protocol", "pop", "POP 协议", "POP"],
      ["chat.thread.list.resolution", "open", "未解决", "Ungelöst"],
      ["chat.poll.list.state", "open", "进行中", "Läuft"],
      ["meet.meeting.create.access", "open", "组织成员凭链接加入", "Organisationsmitglieder können per Link beitreten"],
      ["meet.meeting.update.access", "open", "组织成员凭链接加入", "Organisationsmitglieder können per Link beitreten"],
      ["organization.group.create.settings.joinPolicy", "open", "自由加入", "Alle können beitreten"],
      ["sites.proposal.list.state", "open", "待审核", "Prüfung ausstehend"],
      ["calendar.event.update.time.dst.skipped", "reject", "报错", "Fehler melden"],
      ["automation.trace.list.channel", "cloudevents", "CloudEvents 协议", "CloudEvents-Protokoll"],
    ] as const) {
      const expected = language === "en-US" ? raw : language === "zh-CN" ? zh : de;
      assert.equal(inputOption(path, raw, translate), expected, path);
      assert.equal(inputOption(undefined, raw, translate), raw);
    }
  }
});

test("Flow choices stay distinguishable within one selector in every interface language (GLB-021)", async t => {
  const original = getLocale();
  t.after(() => applyLocale(original));
  for (const locale of locales) {
    await applyLocale(locale);
    for (const [path, left, right] of [
      ["meet.assistant.ask.mode", "ask", "questions"],
      ["models.learning.capture.list.outcome", "declined", "rejected"],
      ["models.learning.capture.record.outcome", "declined", "rejected"],
      ["contacts.trash.change.action", "recover", "undo"],
      ["projects.project.report.generate.generatedByKind", "model", "template"],
    ]) {
      const first = inputOption(path, left, translate);
      const second = inputOption(path, right, translate);
      assert.notEqual(first, second, `${locale} ${path}`);
      if (locale !== "en-US") {
        assert.notEqual(first, left, path);
        assert.notEqual(second, right, path);
      }
      assert.equal(inputOption(undefined, left, translate), left);
      assert.equal(inputOption(undefined, right, translate), right);
    }
  }
});

test("Flow descriptions and input hints preserve technical names, read semantics and defaults (GLB-021)", async t => {
  const original = getLocale();
  t.after(() => applyLocale(original));
  const description = (id: string, text: string) => actionDescription({
    id, name: `${id}:1@default`, version: 1, description: text,
    effect: "none", availability: { state: "ready" }, input: { type: "object" }, output: { type: "object" },
  });
  for (const locale of locales) {
    await applyLocale(locale);
    assert.match(description("organization.seats.get", "Read Business Plus seat usage."), /Business Plus/);
    assert.match(description("transcription.transcript.export", "Download WebVTT subtitles."), /WebVTT/);
    const sources = inputText("copilot.run.start.sourceSelection", "hint", "Use IDs from automation.connection.operations and knowledge.source.list.");
    assert.ok(sources.includes("automation.connection.operations") && sources.includes("knowledge.source.list"), locale);
    assert.match(inputText("office.document.create.text", "hint", "Use Markdown."), /Markdown/);
    const formats = inputText("office.document.export.format", "hint", "Formats include XLSX, DOCX, PPTX and PDF.");
    for (const extension of ["XLSX", "DOCX", "PPTX", "PDF"]) assert.ok(formats.includes(extension), locale);
    const custom = "Acme's {orderId} in Microsoft Teams";
    assert.equal(description("external.acme.get", custom), custom);
  }
  await applyLocale("zh-CN");
  assert.equal(description("office.range.read", "Read a named range by ID."), "按标识读取工作簿中的命名区域或表格。");
  assert.equal(description("office.sheet.cell.get", "Read the computed value."), "读取单元格的计算结果，查看其中是否为普通输入。");
  assert.equal(inputText("todos.item.create.busy", "hint", "Defaults to free for a shared project task and busy otherwise."),
    "共享项目任务的计划时段默认标为空闲，其他任务默认标为忙碌。");
  assert.equal(inputText("copilot.run.start.sourceSelection", "hint", "Read only these projects, outside accounts and workspace source types."),
    "私人问题仅查所选项目、外部账号和工作区来源类型。请使用 automation.connection.operations 和 knowledge.source.list 中的准确标识。");
  assert.equal(inputText("office.document.create.text", "hint", "Complete Markdown for doc or smartdoc."),
    "普通文档和智能文档都支持 Markdown，段落间留空行。只有智能文档支持分栏组。");
  assert.equal(inputText("office.document.export.format", "hint", "Defaults by file type."),
    "默认将电子表格和智能表格导出为 XLSX，文档为 DOCX，演示文稿和白板为 PPTX，PDF 文件为 PDF。");
  const minutes = "New meetings default to review. False allows automatic posting.";
  for (const operation of ["create", "update"]) {
    assert.equal(inputText(`meet.meeting.${operation}.postMinutes.reviewBeforePost`, "hint", minutes),
      "新会议默认由主持人先审核，选否允许自动发布。");
  }
  assert.equal(inputText(undefined, "hint", minutes), minutes);
  await applyLocale("de-DE");
  assert.equal(description("office.range.read", "Read a named range by ID."), "Liest einen benannten Bereich oder eine Tabelle der Arbeitsmappe anhand der ID.");
  assert.equal(description("office.sheet.cell.get", "Read the computed value."), "Liest den berechneten Zellwert und zeigt an, ob die Zelle eine einfache Eingabe enthält.");
});

test("Flow stage and trace durations follow the format region at unit boundaries (GLB-020)", () => {
  const { number } = formatters(deriveContext({ uiLocale: "en-US", formatLocale: "zh-CN", timeZone: "UTC" }).context);
  assert.equal(runDuration(undefined, number), "0毫秒");
  assert.equal(runDuration(999, number), "999毫秒");
  assert.equal(runDuration(1_000, number), "1.0秒");
  assert.equal(runDuration(60_000, number), "1.0分钟");
  assert.equal(runDuration(3_600_000, number), "1.0小时");
});

test("Flow counts use the active language's number formats and plural rules (GLB-021)", async () => {
  for (const language of ["en-US", "zh-CN", "ru-RU", "ar-SA"]) await loadLocale(language);
  for (const [id, one, many] of [
    ["flows.admin.steps", "1 step", "2 steps"],
    ["flows.chart.folded", "1 step folded away", "2 steps folded away"],
    ["flows.condition.first", "1 path · First match wins", "2 paths · First match wins"],
    ["flows.condition.enter", "Open branch · 1 path", "Open branch · 2 paths"],
    ["flows.trace.hopCount", "1 hop", "2 hops"],
    ["flows.trace.redactedCount", "1 restricted span hidden", "2 restricted spans hidden"],
    ["flows.health.totalCalls", "1 call", "2 calls"],
    ["flows.judgments.sources", "Read 1 source", "Read 2 sources"],
  ] as const) {
    assert.equal(translate(id, "en-US", { count: 1 }), one);
    assert.equal(translate(id, "en-US", { count: 2 }), many);
  }
  assert.equal(translate("flows.connections.some", "en-US", { people: 1, groups: 0 }), "1 person, 0 groups");
  assert.equal(translate("flows.health.probeRecovered", "en-US", { name: "CRM", resumed: 1 }), "Probe succeeded for CRM: circuit breaker closed and 1 held run resumed.");
  assert.equal(translate("flows.health.resetDone", "en-US", { name: "CRM", resumed: 1234 }), "Circuit breaker reset for CRM: 1,234 held runs resumed.");
  assert.equal(translate("flows.health.tokensSummary", "en-US", { input: 2345, output: 1234 }), "Tokens: 2,345 in / 1,234 out");
  assert.equal(translate("flows.stages.llmopsRate", "en-US", { percent: 0.346, count: 1234 }), "AI error rate (LLMOps): 35% (1,234)");
  assert.equal(translate("flows.stages.outcomesUnknown", "zh-CN", { percent: 0.5, count: 1234 }), "未知：1,234（50%）");
  assert.equal(translate("flows.connectors.accessCounts", "en-US", { people: 1234, groups: 1, flows: 1 }), "1,234 people · 1 group · 1 flow");
  assert.equal(translate("flows.datasync.runCounts", "en-US", { total: 1000, sample: 1 }), "1,000 rows synced · showing 1 sample row (max 20 kept in history)");
  assert.equal(translate("flows.datasync.prunedNotice", "en-US", { count: 1, days: 2 }), "Pruned 1 step record older than 2 days.");
  assert.equal(translate("flows.datasync.prunedNotice", "zh-CN", { count: 1000, days: 2 }), "已清理 1,000 条超过 2 天的步骤记录。");
  assert.equal(translate("flows.chart.folded", "zh-CN", { count: 1000 }), "已折叠 1,000 个步骤");
  assert.equal(translate("flows.admin.steps", "ru-RU", { count: 2 }), "2 шага");
  assert.equal(translate("flows.admin.steps", "ru-RU", { count: 5 }), "5 шагов");
  assert.equal(translate("flows.condition.enter", "ar-SA", { count: 2 }), "فتح الفرع · مساران");
});

test("The Flows app's Chinese catalog has every message, with its English source's arguments (GLB-021)", async () => {
  const own = Object.fromEntries(Object.entries(chinese).filter(([id]) => id in english));
  assert.deepEqual(await compareCatalogs(english, own), []);
  // The others translate the names kept in English beside the code: the app, the kind of file, the Admin page, and
  // the templates, action descriptions and input schemas whose English the server supplies.
  for (const [id, text] of Object.entries(chinese).filter(([id]) => !(id in english))) {
    assert.match(id, /^flows\.(app|kind|admin|template|actionDescription|actionInput)\./);
    assert.equal((await argumentsOf(text)).size, 0, id);
  }
});

test("BP52 connection providers, service hints, authentication modes and Studio tabs have bilingual labels", () => {
  const keys = [
    ...dataConnectionKinds.map(kind => "flows.datasync.kind." + kind),
    ...sqlServiceKinds.map(kind => "flows.hub.hint." + kind),
    ...["none", "basic", "header", "bearer"].map(kind => "flows.hub.auth." + kind),
    ...["mine", "shared", "catalog", "nodes"].map(tab => "flows.hub.tabs." + tab),
  ];
  for (const locale of [english, chinese] as Record<string, string>[]) {
    for (const key of keys) assert.ok(locale[key]?.trim() && locale[key] !== key, key);
  }
});

test("Studio names each discovery filter, template topic and search alias in both locales", () => {
  for (const locale of [english, chinese] as Record<string, string>[]) {
    for (const topic of ["files", "ai", "meetings", "tasks", "reports", "sync", "mail", "team", "approvals", "other"]) {
      assert.ok(locale[`flows.templates.${topic}`]?.trim(), topic);
    }
    for (const name of ["event", "query", "action", "data", "human", "wait"]) {
      assert.ok(locale[`flows.catalog.${name}`]?.trim(), name);
    }
    const aliases = ["sendMail", "receiveMail", "sendChat", "receiveChat"].map(name => `flows.catalog.${name}`);
    for (const key of [...aliases, ...Object.keys(english).filter(key => key.startsWith("flows.search."))]) {
      assert.ok(locale[key]?.split("|").every(alias => alias.trim()), key);
    }
  }
});
