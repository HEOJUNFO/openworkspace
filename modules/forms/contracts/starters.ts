import { interfaceLanguages } from "@open-workspace/core/localization";
import type { FormTemplateDefinition } from "./types.ts";
import { chineseStarters } from "./starters.zh-CN.ts";
import { formTemplates } from "./templates.ts";

type StarterCatalog = Record<string, Record<string, string>>;
const english = Promise.resolve<StarterCatalog>({});
const catalogs = new Map<string, Promise<StarterCatalog>>([
  ["en-US", english],
  ["zh-CN", Promise.resolve(Object.fromEntries(formTemplates.map(({ id, zhName, zhDescription }) => [
    id, { ...chineseStarters[id], name: zhName, description: zhDescription },
  ])))],
]);

// React previews and server creation share one catalog per language. Keep the promise stable across renders.
export function starterCatalog(locale?: string): Promise<StarterCatalog> {
  if (!locale || !interfaceLanguages.some(({ tag }) => tag === locale)) return english;
  const cached = catalogs.get(locale);
  if (cached) return cached;
  const catalog = import(`./starter-locales/${locale}.ts`).then(module => module.default);
  catalogs.set(locale, catalog);
  return catalog;
}

// Translate only the built-in seed. Branch targets, quiz keys and names supplied by the author stay intact.
export function localizeStarter(source: FormTemplateDefinition, catalog: StarterCatalog): FormTemplateDefinition {
  const form = structuredClone(source);
  const words = catalog[form.id];
  if (!words) return form;
  form.name = words.name;
  form.description = words.description;
  form.postSubmit.confirmationMessage = words.confirmation ?? form.postSubmit.confirmationMessage;
  for (const section of form.sections) {
    section.title = words[section.id] ?? section.title;
    if (section.description) section.description = words[`${section.id}.description`] ?? section.description;
  }
  for (const q of form.questions) {
    q.title = words[q.id] ?? q.title;
    if (q.scaleMinLabel) q.scaleMinLabel = words[`${q.id}.min`] ?? q.scaleMinLabel;
    if (q.scaleMaxLabel) q.scaleMaxLabel = words[`${q.id}.max`] ?? q.scaleMaxLabel;
    if (q.quiz?.correctFeedback) q.quiz.correctFeedback = words[`${q.id}.correct`] ?? q.quiz.correctFeedback;
    if (q.quiz?.incorrectFeedback) q.quiz.incorrectFeedback = words[`${q.id}.incorrect`] ?? q.quiz.incorrectFeedback;
    for (const items of [q.options, q.gridRows, q.gridColumns, q.lineItemColumns]) {
      for (const item of items ?? []) item.label = words[`${q.id}.${item.id}`] ?? item.label;
    }
  }
  return form;
}
