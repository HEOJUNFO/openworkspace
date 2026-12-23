export { interfaceLanguageTag as starterPackTag } from "./localization.ts";
import type { StarterPackLocalizedText } from "./starter-packs.ts";

type Text = StarterPackLocalizedText;
type Arguments = Readonly<Record<string, string>>;

export interface StarterPackLanguage {
  tag: string;
  text: (field: Text, args?: Arguments) => string;
  number: (value: number) => string;
}

// Templates belong only to their original fields. A saved document or a user value with identical
// words can never become a template. All serialized pack definitions remain plain bilingual data.
const templates = new WeakMap<Text, (language: StarterPackLanguage) => string>();

export function packLanguage(tag: string, lookup?: (field: Text) => string | undefined): StarterPackLanguage {
  const numbers = new Intl.NumberFormat(tag);
  const language: StarterPackLanguage = {
    tag,
    number: value => numbers.format(value),
    text(field, args) {
      const message = lookup?.(field) ?? (lookup && templates.get(field)?.(language))
        ?? (tag === "zh-CN" ? field["zh-CN"] : field.en);
      if (!args) return message;
      return message.replace(/\{(\w+)\}/g, (token, key: string) => args[key] ?? token);
    },
  };
  return language;
}

const english = packLanguage("en-US");
const chinese = packLanguage("zh-CN");

export function starterLanguage(locale?: string | StarterPackLanguage): StarterPackLanguage {
  if (typeof locale === "object") return locale;
  return locale?.toLowerCase().startsWith("zh") ? chinese : english;
}

export function generatedPackText(render: (language: StarterPackLanguage) => string): Text {
  const field = { en: render(english), "zh-CN": render(chinese) };
  templates.set(field, render);
  return field;
}
