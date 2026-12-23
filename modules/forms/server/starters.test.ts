import assert from "node:assert/strict";
import { test } from "node:test";
import { interfaceLanguages } from "@open-workspace/core/localization";
import { evaluateFormPath, formTemplates, localizeStarter, starterCatalog, validateFormStructure } from "@open-workspace/forms-contracts";
import { starterDefaults } from "./starters.ts";

test("every language has complete starter text and preserves artwork, branching and grading", async () => {
  assert.equal(formTemplates.length, 20);
  assert.equal(new Set(formTemplates.map((form) => form.id)).size, formTemplates.length);
  assert.equal(new Set(formTemplates.map((form) => form.theme.accentColor)).size, formTemplates.length);
  const chinese = await starterCatalog("zh-CN");
  for (const { tag } of interfaceLanguages) {
    const catalog = await starterCatalog(tag);
    const defaults = starterDefaults(tag);
    assert.ok(defaults.responses("MCP").includes("MCP"));
    assert.ok(defaults.numberedQuestion(12).includes("12"));
    if (tag !== "en-US") assert.notEqual(defaults.title, starterDefaults().title);
    for (const template of formTemplates) {
      const { id } = template;
      assert.equal(template.theme.headerArtwork, id);
      if (tag !== "en-US") {
        for (const key of Object.keys(chinese[id])) assert.ok(catalog[id][key]?.trim(), `${tag} ${id} ${key}`);
      }
      const form = localizeStarter(template, catalog);
      assert.deepEqual(validateFormStructure(form), [], template.id);
      assert.deepEqual(form.questions.map(q => q.quiz?.correctAnswers), template.questions.map(q => q.quiz?.correctAnswers));
      if (id === "event-registration") {
        const remote = form.questions.find(q => q.id === "q-mode")!.options!.find(o => o.id === "opt-remote")!;
        assert.deepEqual(evaluateFormPath(form, { "q-mode": remote.label }).visitedSectionIds, ["sec-main", "sec-remote"]);
      }
      if (template.id === "wedding-rsvp") {
        assert.deepEqual(evaluateFormPath(form, { "q-attend": "opt-1" }).visitedSectionIds, ["sec-main", "sec-details"]);
        assert.deepEqual(evaluateFormPath(form, { "q-attend": "opt-2" }).visitedSectionIds, ["sec-main"]);
      }
    }
  }
  const template = formTemplates[0];
  const validate = (headerArtwork: string | null) => validateFormStructure({ ...template, theme: { ...template.theme, headerArtwork } });
  assert.deepEqual(validate(null), []);
  assert.equal(validate("https://example.com/art.webp")[0].field, "theme.headerArtwork");
});

test("Chinese form starters translate the full draft without changing branching or quiz answers", async () => {
  for (const template of formTemplates) {
    const original = structuredClone(template);
    const form = localizeStarter(template, await starterCatalog("zh-CN"));
    const texts = [form.name, form.description, form.postSubmit.confirmationMessage];
    for (const section of form.sections) texts.push(section.title, section.description ?? "");
    for (const q of form.questions) {
      texts.push(q.title);
      for (const items of [q.options, q.gridRows, q.gridColumns, q.lineItemColumns]) {
        for (const item of items ?? []) if (!["MCP", "FTP", "SMTP"].includes(item.label)) texts.push(item.label);
      }
      for (const label of [q.scaleMinLabel, q.scaleMaxLabel, q.quiz?.correctFeedback, q.quiz?.incorrectFeedback]) {
        if (label) texts.push(label);
      }
    }
    for (const text of texts) assert.match(text, /\p{Script=Han}/u, `${template.id}: ${text}`);
    if (template.id === "event-registration") {
      assert.deepEqual(evaluateFormPath(form, { "q-mode": "线上参会" }).visitedSectionIds, ["sec-main", "sec-remote"]);
      assert.deepEqual(evaluateFormPath(form, { "q-mode": "opt-inperson" }).visitedSectionIds, ["sec-main", "sec-inperson"]);
    }
    if (template.id === "knowledge-quiz") assert.deepEqual(form.questions[0].quiz?.correctAnswers, ["MCP"]);
    assert.deepEqual(template, original);
    assert.deepEqual(localizeStarter(template, await starterCatalog("en-US")), original);
    assert.deepEqual(localizeStarter(template, await starterCatalog("../templates")), original);
  }
});
