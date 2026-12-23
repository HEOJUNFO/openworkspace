import { pickLocalized, translate, translateText, type Locale } from "@open-workspace/client-core/i18n";
import type { ServiceDisplay } from "@open-workspace/core/configuration";

// Only registered terms have translated definitions. An organization's mapping is its own content.
export function termDescription(term: { id: string; description: string }, locale: Locale) {
  if (term.id.startsWith("org.")) return term.description;
  return translateText(`admin.admin.ontology.${term.id}`, term.description, locale);
}

export function termSource(id: string, display: ServiceDisplay | undefined, locale: Locale) {
  if (id === "core") return translate("admin.ontology.graph.legendCore", locale);
  if (id === "organization") return translate("admin.ontology.graph.sourceOrg", locale);
  return pickLocalized(display?.name ?? id, display?.translations, locale, `admin.module.${id}`);
}
