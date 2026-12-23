import { getLocale, translateText } from "@open-workspace/client-core/i18n";
import { displayFormats } from "@open-workspace/client-core/localization";

// Only registry entries have derived message IDs. Connection names, model IDs and override reasons belong to the user.
export function presetText<Field extends "name" | "description">(preset: { id: string } & Record<Field, string>, field: Field) {
  return translateText(`models.preset.${preset.id}.${field}`, preset[field]);
}

export function presetModelNote(preset: string, model: { id: string; note: string }) {
  return translateText(`models.admin.preset.${preset}.model.${model.id.replaceAll("/", ".")}.note`, model.note);
}

export function modelUseLabel(id: string, label: string) {
  return translateText(`models.admin.use.${id}.label`, label);
}

export function modelUseDescription(id: string, description: string) {
  return translateText(`models.admin.use.${id}.description`, description);
}

export function displayList(values: string[]) {
  return displayFormats()?.list(values, { style: "short" }) ?? new Intl.ListFormat(getLocale(), { style: "short" }).format(values);
}
