import assert from "node:assert/strict";
import { test } from "node:test";
import {
  actDecisions, agentColors, agentPersonaIds, agentRuleKeys, agentShapes, appAccesses, autonomyLevels,
  delegationRulings, failureKinds, noticeSteps, projectAlertKinds, stepOutcomes, wakeIntervalMinutes, workStates,
} from "@open-workspace/copilot-contracts";
import { configLayers } from "@open-workspace/core/configuration";
import { notebookNoteKinds } from "@open-workspace/core/knowledge";
import { evaluateDetailReviewGate } from "@open-workspace/core/pending-changes";
import { requestStates } from "@open-workspace/core/request";
import { taskStates } from "@open-workspace/core/task";
import { interfaceLanguages } from "@open-workspace/core/localization";
import { readSkillMarkdown, SKILL_LIMITS, skillProblem, skillTemplateCategories, type SkillProblemMessage } from "@open-workspace/core/skills";
import { argumentsOf, compareCatalogs, formatMessage, loadMessageRuntime } from "@open-workspace/intl/messages";
import { reviewReason } from "./review-reasons.ts";
import english from "./messages.ts";
import chinese from "./messages.zh-CN.ts";

async function catalogFor(tag: string): Promise<Record<string, string>> {
  return tag === "en-US" ? english : tag === "zh-CN" ? chinese : (await import(`./locales/${tag}.ts`)).default;
}

test("Copilot's Chinese catalog has every message, with its English source's arguments (GLB-021)", async () => {
  const own = Object.fromEntries(Object.entries(chinese).filter(([id]) => id in english));
  assert.deepEqual(await compareCatalogs(english, own), []);
  // The others translate texts whose English is kept in code: the app's name and what it does, its Admin pages' names, and the skill's kind of file.
  for (const [id, text] of Object.entries(chinese).filter(([id]) => !(id in english))) {
    assert.match(id, /^copilot\.(app|admin|kind|widget)\./);
    assert.equal((await argumentsOf(text)).size, 0, id);
  }
});

test("every language names Copilot reminders, next steps, outcomes, agent appearance and policies (WA2, GLB-021)", async () => {
  const ids = [
    ...[...projectAlertKinds, "meeting", "recap", "pending", "slot"].map((kind) => "copilot.reminder.status." + kind),
    ...noticeSteps.flatMap((step) => ["", "confirm.", "hint.", "draft."].map((group) => "copilot.next." + group + step)),
    ...stepOutcomes.map((outcome) => "copilot.step." + outcome),
    ...Object.keys(english).filter((id) => id.startsWith("copilot.work.cadence") || id.startsWith("copilot.adminControls.cadence.")),
    ...workStates.flatMap((state) => ["copilot.work.state." + state, "copilot.work.reason." + state]),
    ...[...failureKinds, "monthlyBudget"].map((kind) => "copilot.work.failure." + kind),
    "copilot.work.state.paused", "copilot.work.reason.accountPaused", "copilot.work.reason.organizationStopped",
    "copilot.work.reason.monthlyBudget",
    ...agentShapes.map((shape) => "copilot.shape." + shape),
    ...agentColors.map(({ name }) => "copilot.color." + name),
    ...agentPersonaIds.flatMap((id) => ["copilot.persona." + id, "copilot.personaHint." + id]),
    ...agentRuleKeys.map((key) => key.replace(/^copilot\./, "copilot.rule.")),
    ...[...actDecisions, ...appAccesses, ...autonomyLevels].map((value) => "copilot.rules.value." + value),
    ...[...taskStates, "suppressed"].map((state) => "copilot.scheduled.state." + state),
    ...requestStates.map(state => "copilot.handoff." + state),
    "copilot.review.changed", "copilot.review.unchanged",
    ...configLayers.map((layer) => "copilot.adminControls.layer." + layer),
    "copilot.adminControls.source", "copilot.adminControls.ready", "copilot.adminControls.off",
    ...["not_enabled", "not_configured", "unavailable", "unsupported"].map((state) => "copilot.adminControls.outcome." + state),
    ...delegationRulings.map((ruling) => "copilot.adminControls.ruling." + ruling),
  ];
  for (const { tag } of interfaceLanguages) {
    const catalog = await catalogFor(tag);
    for (const id of ids) assert.ok(catalog[id], tag + " " + id);
  }
});

test("the detail gate keeps signed reasons and label names intact across languages (BP60, GLB-021)", async () => {
  await loadMessageRuntime();
  const facts = {
    kind: "document" as const, sheetsDeleted: 1, slidesRemoved: 2, tablesDeleted: 1, cellsRemoved: 1800,
    paragraphsRemoved: 200, outsideOrg: true, summaryLines: [],
  };
  const label = "Microsoft 365 (OpenAI) {source}";
  const { reasons } = evaluateDetailReviewGate({
    facts,
    provenance: { triggerKind: "content", outsideOrg: true, suggestedByContent: true },
    thresholds: { detailDeleteCells: 1200, detailDeleteParagraphs: 50 },
    sensitivityLabels: [{ labelId: "private", name: label }],
  });
  const signed = [...reasons];
  assert.equal(reasons.length, 8);
  for (const { tag } of interfaceLanguages) {
    const catalog = await catalogFor(tag);
    const render = (reason: string) => reviewReason((id, params) => {
      if (id.startsWith("workspace.attention.")) return id;
      assert.ok(catalog[id], tag + " " + id);
      return formatMessage(tag, catalog[id], params);
    }, facts, reason);
    const localized = reasons.map(render);
    assert.ok(localized.every((v, i) => v !== reasons[i] || tag === "en-US"), tag);
    assert.ok(localized.some((v) => v.includes(label)), tag);
    assert.equal(render("Deletes 2 sheets"), "Deletes 2 sheets");
    assert.equal(render(label), label);
    if (tag === "de-DE") assert.ok(localized.some((v) => v.includes("Grenzwert: 1.200")));
  }
  assert.deepEqual(reasons, signed);
});

test("spreadsheet prompts keep formula tokens, ranges and user labels in all languages (SAI-001, SAI-003)", async () => {
  await loadMessageRuntime();
  for (const { tag } of interfaceLanguages) {
    const catalog = await catalogFor(tag);
    const prefix = "copilot.sheetAi.";
    for (const id of Object.keys(english).filter((id) => id.startsWith(prefix))) assert.ok(catalog[id], tag + " " + id);
    for (const key of ["start", "title", "scanFormulas", "results"]) {
      assert.ok(catalog[prefix + "cell." + key].includes("=AI()"), tag + " " + key);
    }
    assert.match(catalog[prefix + "cell.hint"], /=AI\("[^"]+", [^)]+\)/, tag);
    assert.match(catalog[prefix + "cell.targetExample"], /C2:C5/, tag);
    assert.match(catalog[prefix + "revise.rangePlaceholder"], /A1:D10/, tag);
    const table = "Microsoft {row}", column = "OpenAI";
    const label = formatMessage(tag, catalog[prefix + "canvas.cell"], { table, column, row: 1234 });
    assert.ok(label.includes(table) && label.includes(column), tag);
    assert.ok(formatMessage(tag, catalog[prefix + "cell.applied"], { count: 4, range: "C2:C5" }).includes("C2:C5"), tag);
    if (tag === "de-DE") assert.match(label, /Zeile 1\.234/);
  }
});

test("every notebook note kind is named, and source and note counts inflect independently (KNO-BP-AT-04)", async () => {
  await loadMessageRuntime();
  for (const { tag } of interfaceLanguages) {
    const catalog = await catalogFor(tag);
    for (const kind of notebookNoteKinds) {
      const label = kind === "answer" ? "kindAnswer" : kind === "note" ? "kindNote" : "brief." + kind;
      assert.ok(catalog["copilot.notebooks." + label], tag + " " + kind);
    }
    const counts = (sources: number, notes: number) => formatMessage(tag, catalog["copilot.notebooks.counts"], { sources, notes });
    if (tag === "en-US") assert.equal(counts(1, 0), "1 source · 0 notes");
    if (tag === "de-DE") assert.equal(counts(2, 1), "2 Quellen · 1 Notiz");
    if (tag === "ru-RU") assert.equal(counts(22, 5), "22 источника · 5 заметок");
    if (tag === "ar-SA") assert.equal(counts(1, 2), "مصدر واحد · ملاحظتان");
  }
});

test("workspace tool labels preserve connector names and address formats (COP-BP-008)", async () => {
  for (const { tag } of interfaceLanguages) {
    const catalog = await catalogFor(tag);
    for (const id of Object.keys(english).filter(id => id.startsWith("copilot.bp29."))) assert.ok(catalog[id], tag + " " + id);
    for (const field of ["repositoryPlaceholder", "baseUrlPlaceholder", "githubApiPlaceholder", "emailPlaceholder"] as const) {
      const id = `copilot.bp29.connectors.${field}` as const;
      assert.equal(catalog[id], english[id], tag + " " + field);
    }
    for (const token of ["HubSpot", "Salesforce", "Pipedrive"]) {
      assert.ok(catalog["copilot.bp29.connectors.vendorPlaceholder"].includes(token), tag + " " + token);
    }
  }
});

test("the import preview explains missing and oversized skill fields in every language (WA6, GLB-021)", async () => {
  await loadMessageRuntime();
  const skill = { name: "Microsoft", description: "Review", instructions: "Keep OpenAI unchanged." };
  for (const { tag } of interfaceLanguages) {
    const catalog = await catalogFor(tag);
    const explain: SkillProblemMessage = (issue, params) => formatMessage(tag, catalog["copilot.skillValidation." + issue], params);
    for (const category of ["all", ...skillTemplateCategories]) {
      assert.ok(catalog["copilot.skillPicker.category." + category], tag + " " + category);
    }
    for (const reference of ["SKILL.md", "anthropics/skills", "knowledge-work-plugins", "erphq/skills"]) {
      assert.ok(catalog["copilot.skillPicker.importIntro"].includes(reference), tag + " " + reference);
    }
    const example = readSkillMarkdown(catalog["copilot.skillPicker.importPlaceholder"], explain);
    assert.equal(example.name, "my-skill", tag);
    assert.equal(skillProblem(example, explain), undefined, tag);
    assert.match(explain("frontmatter"), /SKILL\.md/);
    assert.equal(skillProblem(skill, explain), undefined);
    for (const [key, limit] of Object.entries(SKILL_LIMITS)) {
      const missing = skillProblem({ ...skill, [key]: "" }, explain);
      const long = skillProblem({ ...skill, [key]: "x".repeat(limit + 1) }, explain);
      assert.ok(missing && long && missing !== long, tag + " " + key);
      if (tag === "de-DE" && key === "instructions") assert.match(long, /20\.000 Zeichen/);
    }
  }
});

test("wake limits and daily usage follow the reader's number format (WSA-014, WSA-015)", async () => {
  await loadMessageRuntime();
  const german = (await import("./locales/de-DE.ts")).default;
  const range = "copilot.work.cadenceRange";
  const limits = { min: wakeIntervalMinutes.minimum, max: wakeIntervalMinutes.maximum };
  assert.match(formatMessage("en-US", english[range], limits), /1 and 1,440 minutes/);
  assert.match(formatMessage("de-DE", german[range], limits), /1 und 1\.440 Minuten/);
  assert.match(formatMessage("de-DE", german["copilot.work.budgetUsed"], { used: 1001, limit: 2000 }), /1\.001 von 2\.000/);
});

test("slide, row and spoken document totals use the language's plural rules (GLB-020)", async () => {
  await loadMessageRuntime();
  assert.equal(formatMessage("en-US", english["copilot.driveOrganize.appliedSummary"], { folders: 1, moved: 0, labeled: 2 }),
    "Applied organization: 1 folder created, 0 files moved, 2 labels applied.");
  const deck = "copilot.deck.made";
  const meta = "copilot.spokenDoc.meta";
  const russian = (await import("./locales/ru-RU.ts")).default;
  const arabic = (await import("./locales/ar-SA.ts")).default;
  assert.equal(formatMessage("ar-SA", arabic["copilot.work.failureCount"], { count: 2 }), "فشلت محاولتان");
  assert.equal(formatMessage("ru-RU", russian["copilot.work.planActs"], { count: 22 }), "План на 22 административных действия");
  assert.equal(formatMessage("ar-SA", arabic["copilot.material.slides"], { count: 2 }), "شريحتان");
  assert.match(formatMessage("ar-SA", arabic["copilot.material.rows"], { count: 3 }), /صفوف$/);
  assert.match(formatMessage("ar-SA", arabic["copilot.material.rows"], { count: 15 }), /صفًا$/);
  assert.match(formatMessage("en-US", english[deck], { count: 1 }), /^1 slide with speaker notes was added/);
  assert.match(formatMessage("en-US", english[deck], { count: 2 }), /^2 slides were added/);
  assert.equal(formatMessage("en-US", english[meta], { count: 1, revision: 7 }), "Reads revision 7 · 1 section");
  assert.equal(formatMessage("zh-CN", chinese[meta], { count: 2, revision: 7 }), "朗读版本 7 · 2 个章节");
  for (const [count, total] of [[1, "1 раздел"], [2, "2 раздела"], [5, "5 разделов"], [21, "21 раздел"]] as const) {
    assert.equal(formatMessage("ru-RU", russian[meta], { count, revision: 7 }), "Озвучена версия 7 · " + total);
  }
});
