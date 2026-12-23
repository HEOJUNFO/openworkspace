import { localeNames, useLocale, useT } from "./i18n";
import { chooseInterfaceLocale, interfaceLocales, useLanguageChange } from "./localization";
import { SelectControl } from "./ui/Select";

export function InterfaceLanguage({ testId }: { testId?: string }) {
  const t = useT();
  const locale = useLocale();
  const choices = interfaceLocales();
  const change = useLanguageChange();
  if (choices.length < 2) return null;
  return <SelectControl className="ow-ui-select" data-testid={testId} aria-label={t("workspace.language")}
    disabled={change?.state === "saving"} value={change && change.state !== "failed" ? change.locale : locale}
    onChange={event => chooseInterfaceLocale(event.target.value)}>
    {choices.map(tag => <option key={tag} value={tag} lang={tag} dir="auto">{localeNames[tag]}</option>)}
  </SelectControl>;
}
