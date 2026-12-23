import type { ExecutionContext } from "@open-workspace/core/context";
import type { EffectiveSetting } from "@open-workspace/core/configuration";
import { FALLBACK_LANGUAGE, interfaceLanguages, productDefaults, type LocalizationContext } from "@open-workspace/core/localization";
import { deriveContext } from "@open-workspace/intl/context";
import { formatters } from "@open-workspace/intl/format";
import { formatMessage, loadMessageRuntime, type MessageParams } from "@open-workspace/intl/messages";
import { fallbackChain, negotiate } from "@open-workspace/intl/negotiate";
import type { ConfigContext, ConfigReader } from "./config/service.ts";
import { token } from "./module.ts";

export interface LocalizationSubject { workspace: string; user?: string }
export type LocalizationResolver = (subject: LocalizationSubject) => Promise<LocalizationContext>;
export interface LocalizationService {
  resolve: LocalizationResolver;
  defaultLanguage(organization?: string, target?: ConfigContext, reader?: ConfigReader): Promise<EffectiveSetting>;
}
export const LOCALIZATION = token<LocalizationService>("workspace.localization", "the language, format region and time zone of one call");

export const productLocalization = Object.freeze(deriveContext(productDefaults).context);

const messageLanguages = interfaceLanguages.map(({ tag }) => tag);

/** Speech and saved proposals may specify their own language, including a bare or regional tag. */
export function messageLocalization(language?: string, reader: LocalizationContext = productLocalization): LocalizationContext {
  if (!language) return reader;
  const { locale } = negotiate([language], messageLanguages, reader.uiLocale);
  if (locale === reader.uiLocale) return reader;
  const direction = interfaceLanguages.find(({ tag }) => tag === locale)?.direction ?? reader.direction;
  return { ...reader, uiLocale: locale, direction };
}

export const subjectOf = ({ workspace, actor }: Pick<ExecutionContext, "workspace" | "actor">): LocalizationSubject =>
  actor.kind === "system" ? { workspace } : { workspace, user: actor.id };

/**
 * A list can repeat one module's labels on hundreds of rows. Sending every language with each row
 * can push even a small group policy response past the MCP result limit. English is already inline.
 * Keep the original English/Chinese pair for English callers and send other readers their own labels.
 */
export function readerTranslations<T>(translations: Record<string, T> | undefined, context: Pick<ExecutionContext, "localization">): Record<string, T> | undefined {
  if (!translations) return undefined;
  const locale = context.localization?.uiLocale ?? FALLBACK_LANGUAGE;
  const tag = locale === FALLBACK_LANGUAGE ? "zh-CN" : locale;
  return Object.hasOwn(translations, tag) ? { [tag]: translations[tag] } : undefined;
}

export type CatalogLoader = (locale: string) => Promise<{ default: Record<string, string> }>;

/** Only shipped language tags reach a package's dynamic import. Readers can share patterns, never formatters. */
export function lazyCatalog(load: CatalogLoader) {
  const pending = new Map<string, Promise<Record<string, string> | undefined>>();
  return (tag: string) => {
    if (tag === FALLBACK_LANGUAGE || !interfaceLanguages.some(language => language.tag === tag)) return undefined;
    let loading = pending.get(tag);
    if (!loading) {
      loading = load(tag).then(pack => pack.default).catch(() => {
        // A rolling deployment can briefly lack a language chunk. Retry it on the next request.
        pending.delete(tag);
        return undefined;
      });
      pending.set(tag, loading);
    }
    return loading;
  };
}

/** Bind a module's ICU messages to one caller. Missing entries fall back individually, without crossing scripts. */
export function moduleMessages<Key extends string>(
  source: Record<Key, string>,
  translations: Record<string, Partial<Record<Key, string>>>,
  loadTranslation?: CatalogLoader,
) {
  const languages = loadTranslation ? messageLanguages : Object.keys(translations);
  const extra = loadTranslation && lazyCatalog(loadTranslation);
  return async (context: Pick<ExecutionContext, "localization">) => {
    const reader = context.localization ?? productLocalization;
    const chain = fallbackChain(reader.uiLocale, languages, FALLBACK_LANGUAGE);
    const display = formatters(reader).messages;
    const catalogs = await Promise.all(chain.map(tag => translations[tag] ?? extra?.(tag)));
    await loadMessageRuntime();
    return (id: Key, params?: MessageParams) => {
      for (const [index, messages] of catalogs.entries()) {
        const pattern = messages?.[id];
        if (pattern !== undefined) return formatMessage(chain[index], pattern, params, display);
      }
      return formatMessage(FALLBACK_LANGUAGE, source[id], params, display);
    };
  };
}
