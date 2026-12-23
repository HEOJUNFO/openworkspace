import { useEffect } from "react";
import { localizationPreferencesCapabilities as capabilities, type LocalizationPreferencesView } from "@open-workspace/core/localization-settings";
import { callCapability } from "../capabilities";
import { applyLoadedLocale, localeNames, useLocale, useT } from "../i18n";
import { cancelLanguageChange, changeLanguage, interfaceLocales, useLanguageChange } from "../localization";
import { SelectControl } from "../ui/Select";

// Only an explicit choice in this setup belongs to the new account. The browser's
// sign-in language may belong to somebody else. Keep the choice across a passkey retry.
const key = "ow:setup:language";
let choice: string | undefined;

export function stageSetupLanguage(language?: string) {
  choice = language;
  try {
    if (language) sessionStorage.setItem(key, language);
    else sessionStorage.removeItem(key);
  } catch { /* Without storage the choice lasts until a reload. */ }
}

export async function saveSetupLanguage(workspace: string) {
  let language = choice;
  try { language ??= sessionStorage.getItem(key) ?? undefined; } catch { /* storage unavailable */ }
  if (!language) return;
  const input = { expectedWorkspace: workspace };
  const view = await callCapability<LocalizationPreferencesView>(capabilities.get.id, input);
  const { locked, version } = view.preferences.uiLocale;
  // A retry or a second tab may already have saved a preference.
  if (!locked && version === 0 && view.allowedUiLocales.includes(language)) {
    await callCapability(capabilities.update.id, { ...input, changes: { uiLocale: { value: language, expectedVersion: version } } });
  }
  stageSetupLanguage();
}

export function SetupLanguage({ disabled }: { disabled: boolean }) {
  const t = useT();
  const locale = useLocale();
  const change = useLanguageChange();
  useEffect(() => cancelLanguageChange, []);

  function choose(language: string) {
    void changeLanguage(language, () => {
      applyLoadedLocale(language, undefined, true);
      stageSetupLanguage(language);
    });
  }

  return <label className="setup-language">
    {t("workspace.setup.personal.language")}
    <SelectControl className="ow-ui-select" disabled={disabled} value={change && change.state !== "failed" ? change.locale : locale}
      onChange={event => choose(event.target.value)}>
      {interfaceLocales().map(tag => <option key={tag} value={tag} lang={tag}>{localeNames[tag] ?? tag}</option>)}
    </SelectControl>
  </label>;
}
