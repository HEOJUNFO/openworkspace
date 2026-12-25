import { useSyncExternalStore } from "react";
import { defaultCurrencyOf } from "@open-workspace/core/localization";
import type { LocalizationPreferencesView } from "@open-workspace/core/localization-settings";
import { isLocalDateTime, isPlainDate, isPlainTime } from "@open-workspace/intl/time";
import { formatInputNumber, formatMoney, type Formatters } from "@open-workspace/intl/format";
import { applyLoadedLocale, getLocale, locales, useLocale } from "./i18n";
import { changeLanguage } from "./language-change";

export { cancelLanguageChange, changeLanguage, useLanguageChange } from "./language-change";
export { browserFormatLocale, formatRegionChoices } from "./format-regions";

let preferences: LocalizationPreferencesView | undefined;
let formats: Formatters | undefined;
let signInLocales = locales;
const listeners = new Set<() => void>();
const subscribe = (listener: () => void) => { listeners.add(listener); return () => { listeners.delete(listener); }; };
const current = () => preferences;

export const deviceTimeZone = () => Intl.DateTimeFormat().resolvedOptions().timeZone;
export const useLocalizationPreferences = () => useSyncExternalStore(subscribe, current);
export const displayTimeZone = () => preferences?.context.timeZone ?? deviceTimeZone();
export const displayFormats = () => formats;
/** The organization's own currency, for the first value of a new amount. A saved amount keeps the one it has. */
export const defaultCurrency = () => defaultCurrencyOf(preferences?.context);
export function useFormatLocale() {
  const locale = useLocale();
  return useLocalizationPreferences()?.context.formatLocale ?? locale;
}

export function displayNumber(amount: number, options?: Intl.NumberFormatOptions) {
  return formats?.number(amount, options) ?? new Intl.NumberFormat(getLocale(), options).format(amount);
}

export function displayInputNumber(value: number, currency?: string) {
  return formatInputNumber({ number: displayNumber }, value, currency);
}

/** Form dates and clock times have no time zone. Leave incomplete or legacy answers as entered. */
export function displayLocalField(type: string, value: unknown) {
  if (!formats) return;
  if (type === "date") {
    if (isPlainDate(value)) return formats.plainDate(value);
    if (isLocalDateTime(value)) return formats.localDateTime(value);
  }
  if (type === "time" && isPlainTime(value)) return formats.plainTime(value);
}

export function displayMoney(amount: number, currency: string, precision?: Parameters<typeof formatMoney>[3]) {
  return formatMoney({ number: displayNumber }, amount, currency, precision);
}

export const hasLocalizationPreferences = () => preferences !== undefined;
export const interfaceLocales = () => preferences?.preferences.uiLocale.locked ? [preferences.context.uiLocale] : preferences?.allowedUiLocales ?? signInLocales;
export const setSignInLocales = (choices: readonly string[]) => { signInLocales = choices; };
const requests = () => import("./localization-requests");
export const loadWorkspaceLocalization = () => requests().then(({ load }) => load());
export const applyLocalization = (view: LocalizationPreferencesView) => requests().then(({ apply }) => apply(view));
export const refreshLocalization = (options?: { languageChange?: boolean }) => requests().then(({ refresh }) => refresh(options)).then((view) => preferences ?? view);

export function publishLocalization(view: LocalizationPreferencesView, format: Formatters) {
  formats = format;
  preferences = view;
  applyLoadedLocale(view.context.uiLocale, format.messages);
  listeners.forEach((listener) => listener());
}

/** A workspace header changes the same saved preference as the Settings page. */
export function chooseInterfaceLocale(locale: string, prepare?: () => Promise<void>) {
  if (!interfaceLocales().includes(locale)) return;
  const workspace = preferences?.workspace;
  void changeLanguage(locale, async () => {
    const saved = preferences;
    if (saved?.workspace !== workspace || !interfaceLocales().includes(locale)) return;
    if (!saved) {
      applyLoadedLocale(locale, undefined, true);
      return;
    }
    const { saveLanguage } = await requests();
    await saveLanguage(locale, saved.preferences.uiLocale.version, saved.workspace);
  }, prepare);
}
