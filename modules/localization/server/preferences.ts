import { createHash } from "node:crypto";
import type { ConfigLayer, EffectiveSetting, StoredSettingState } from "@open-workspace/core/configuration";
import { BUNDLED_CATALOG, packRevision, type LanguagePackVersion } from "@open-workspace/core/language-packs";
import type { CurrencyDisplay, ResolutionTrace } from "@open-workspace/core/localization";
import { localizationSettingKeys as keys, type LocalizationPreferencesView, type LocalizationResolution } from "@open-workspace/core/localization-settings";
import { deriveContext } from "@open-workspace/intl/context";
import { placesOf, type ConfigContext, type ConfigReader, type ConfigurationService } from "@open-workspace/server-core/config/service";
import type { LocalizationSubject } from "@open-workspace/server-core/localization";
import { availableLanguages, fallbackKey, timeZone } from "./settings.ts";

/** The same person may keep different preferences in each organization. */
export function places({ workspace, user }: LocalizationSubject): ConfigContext {
  // The configuration service scopes personal keys to the organization and uses the raw id for membership.
  return placesOf(workspace, user);
}

export const offeredLanguages = (setting: EffectiveSetting) => (setting.value as string[]).filter((tag) => availableLanguages.includes(tag));
const traceSource = (source: ConfigLayer | "device") => source === "default" ? "product" : source === "file" || source === "environment" ? "deployment" : source;
type Skipped = NonNullable<ResolutionTrace["skipped"]>;
const MAX_DERIVED_CONTEXTS = 64;

async function uiLanguage(reader: ConfigReader, at: ConfigContext, setting: EffectiveSetting, choices: string[], policy: EffectiveSetting, fallback: EffectiveSetting) {
  let selected = setting;
  let locked = setting.locked;
  let allowed = choices;
  const skipped: Skipped = [];
  if (!allowed.length) {
    const reason = "The organization and deployment have no interface language in common.";
    const deployment = await reader.resolve(keys.allowedUiLocales);
    selected = await reader.resolve(keys.uiLocale);
    allowed = offeredLanguages(deployment);
    policy = deployment;
    locked = { by: "organization", reason };
    skipped.push({ source: "organization", reason });
  }
  // A narrower language policy can temporarily hide a saved preference at any level.
  for (const scope of ["user", "group", "department", "organization"] as const) {
    if (allowed.includes(String(selected.value))) break;
    if (selected.source !== scope) continue;
    skipped.push({ source: scope, reason: `${selected.value} is outside the allowed languages.` });
    selected = await reader.resolve(keys.uiLocale, at, scope);
  }
  if (!allowed.includes(String(selected.value))) {
    skipped.push({ source: traceSource(selected.source), reason: `${selected.value} is outside the allowed languages.` });
    selected = allowed.includes(String(fallback.value)) ? fallback : { ...policy, value: allowed[0] };
  }
  return { ...selected, key: keys.uiLocale, locked, skipped };
}

export async function defaultLanguage(configuration: ConfigurationService, organization?: string, target?: ConfigContext, projection?: ConfigReader): Promise<EffectiveSetting> {
  const at = { ...target, organization };
  const reader = projection ?? await configuration.snapshot(at, [keys.allowedUiLocales, keys.uiLocale, fallbackKey]);
  const policy = await reader.resolve(keys.allowedUiLocales, at);
  const setting = await reader.resolve(keys.uiLocale, at);
  const fallback = await reader.resolve(fallbackKey);
  const { skipped: _skipped, ...effective } = await uiLanguage(reader, at, setting, offeredLanguages(policy), policy, fallback);
  return effective;
}

function traceOf(field: "uiLocale" | "formatLocale" | "timeZone" | "currencyDisplay" | "defaultCurrency", setting: EffectiveSetting, own: StoredSettingState = { version: 0 },
  source: ConfigLayer | "device" = setting.source, passed: Skipped = []): ResolutionTrace {
  const locked = setting.locked;
  const skipped = locked && own.value !== undefined ? [...passed, { source: "user", reason: locked.reason }] : passed;
  const reason = locked?.reason ?? skipped[0]?.reason;
  return { field, effectiveValue: setting.value, source: traceSource(source), locked: Boolean(locked),
    ...(own.value !== undefined ? { requestedValue: own.value } : {}), ...(reason ? { fallbackReason: reason } : {}), ...(skipped.length ? { skipped } : {}) };
}

function preference<T>(setting: EffectiveSetting, own: StoredSettingState, value: T, source: ConfigLayer | "device" = setting.source) {
  return { value, source, version: own.version, ...(own.value !== undefined ? { own: own.value as T } : {}), ...(setting.locked ? { locked: setting.locked } : {}) };
}

/** The organization's current pack of a language, which the context's catalogRevision names. */
export type CurrentPack = (workspace: string, locale: string) => Promise<Pick<LanguagePackVersion, "locale" | "version" | "hash"> | undefined>;

export function createPreferences(configuration: ConfigurationService, currentPack: CurrentPack = async () => undefined) {
  // Reuse runtime-derived fields by their effective values. Each call still reads the policies and their revisions.
  const contexts = new Map<string, ReturnType<typeof deriveContext>>();
  function derive(uiLocale: string, formatLocale: string, timeZone: string) {
    const key = JSON.stringify([uiLocale, formatLocale, timeZone]);
    const cached = contexts.get(key);
    if (cached) return cached;
    const result = deriveContext({ uiLocale, formatLocale, timeZone });
    contexts.set(key, result);
    if (contexts.size > MAX_DERIVED_CONTEXTS) contexts.delete(contexts.keys().next().value!);
    return result;
  }

  return async (subject: LocalizationSubject, deviceTimeZone?: string): Promise<LocalizationPreferencesView & LocalizationResolution> => {
    const at = places(subject);
    const prefs = [keys.uiLocale, keys.formatLocale, keys.timeZone, keys.followDevice] as const;
    const settings = [keys.allowedUiLocales, ...prefs, keys.currencyDisplay, keys.defaultCurrency];
    const reader = await configuration.snapshot(at, [...settings, fallbackKey]);
    const [policy, language, region, zone, follow, display, currency] = await Promise.all(settings.map((key) => reader.resolve(key, at)));
    const [ownLanguage, ownRegion, ownZone, ownFollow] = await Promise.all(prefs.map((key) => at.user ? reader.stored(key, "user", at) : { version: 0 }));
    const organizationVersions = await Promise.all(settings.map(async (key) => (await reader.stored(key, "organization", at)).version));
    const allowedUiLocales = offeredLanguages(policy);
    const fallback = await reader.resolve(fallbackKey);
    const selected = await uiLanguage(reader, at, language, allowedUiLocales, policy, fallback);
    // Until somebody chooses a region, dates and numbers are written the way of the language around them (decision 0144).
    const followsLanguage = region.source === "default" && !region.locked;
    const formats = followsLanguage ? { ...region, value: selected.value } : region;
    // A saved time zone predates the device default. Only an explicit follow preference can override it.
    const followsDevice = Boolean(follow.value) && (follow.source !== "default" || zone.source === "default");
    const deviceZone = deviceTimeZone && followsDevice && !zone.locked ? timeZone(deviceTimeZone) : undefined;
    const source = deviceZone ? "device" : zone.source;
    const revision = createHash("sha256").update(JSON.stringify([policy, language, region, zone, follow, display, currency, fallback, selected.value,
      organizationVersions, ownLanguage.version, ownRegion.version, ownZone.version, ownFollow.version])).digest("hex");
    const derived = derive(String(selected.value), String(formats.value), deviceZone ?? String(zone.value));
    // The texts are those of the organization's current pack of the language when it has one: the page loads that
    // version, and caches by it, so an older load never replaces a newer one (GLB-022, GAT-08).
    const pack = await currentPack(subject.workspace, String(selected.value));
    const context = Object.freeze({ ...derived.context,
      currencyDisplay: display.value as CurrencyDisplay, defaultCurrency: String(currency.value),
      configRevision: revision, catalogRevision: pack ? packRevision(pack) : BUNDLED_CATALOG });
    return {
      workspace: subject.workspace, context, allowedUiLocales,
      preferences: {
        uiLocale: preference(selected, ownLanguage, context.uiLocale), formatLocale: preference(formats, ownRegion, context.formatLocale),
        timeZone: { ...preference(zone, ownZone, context.timeZone, source), ...(deviceZone ? { configured: String(zone.value) } : {}) },
        followDevice: preference(follow, ownFollow, followsDevice),
      },
      trace: [traceOf("uiLocale", selected, ownLanguage, selected.source, selected.skipped),
        { ...traceOf("formatLocale", formats, ownRegion), ...(followsLanguage ? { source: "derived" } : {}) },
        traceOf("timeZone", { ...zone, value: context.timeZone }, ownZone, source), traceOf("currencyDisplay", display),
        // Until somebody chooses one it is worked out from the organization's format region, like the calendar.
        { ...traceOf("defaultCurrency", currency), ...(currency.source === "default" ? { source: "derived" } : {}) },
        ...derived.trace.map((entry) => ({ ...entry }))],
    };
  };
}
