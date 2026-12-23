import { useMemo, useRef, useState } from "react";
import { localeNames, useLocale, useT } from "@open-workspace/client-core/i18n";
import { browserFormatLocale, formatRegionChoices } from "@open-workspace/client-core/localization";
import { Modal } from "@open-workspace/client-core/shell";
import { SelectControl } from "@open-workspace/client-core/ui/Select";
import { interfaceLanguages } from "@open-workspace/core/localization";

export function LanguageChooser({ options, value, onChoose, onClose }: {
  options: string[]; value: string; onChoose: (language: string) => void; onClose: () => void;
}) {
  const t = useT();
  const locale = useLocale();
  const search = useRef<HTMLInputElement>(null);
  const [query, setQuery] = useState("");
  const [chosen, setChosen] = useState(value);
  const names = new Intl.DisplayNames(locale, { type: "language" });
  const needle = query.trim().toLocaleLowerCase(locale);
  const matches = options.filter(tag => [tag, localeNames[tag], names.of(tag)].some(name => name?.toLocaleLowerCase(locale).includes(needle)));
  return <Modal className="lr-chooser" labelledBy="lr-choose-title" onClose={onClose} focus={search}>
    <h2 id="lr-choose-title">{t("localization.chooseLanguage")}</h2>
    <input type="search" ref={search} aria-label={t("localization.searchLanguage")} placeholder={t("localization.searchLanguage")} value={query} onChange={event => setQuery(event.target.value)}/>
    <div className="lr-language-results" data-compact={options.length <= 2}>
      {(["complete", "partial"] as const).map(state => {
        const group = interfaceLanguages.filter(language => language.state === state && matches.includes(language.tag));
        if (!group.length) return null;
        const heading = "lr-choices-" + state;
        return <div key={state} role="group" aria-labelledby={heading} className="lr-choices">
          <small id={heading}>{t(`localization.packs.state.${state}`)}</small>
          {group.map(({ tag, direction, name }) => <button type="button" key={tag} lang={tag} dir={direction}
            aria-pressed={chosen === tag} onClick={() => setChosen(tag)}>{name}</button>)}
        </div>;
      })}
      {!matches.length && <p role="status">{t("localization.noLanguages")}</p>}
    </div>
    <div className="dialog-actions">
      <button type="button" className="text-button" onClick={onClose}>{t("localization.cancel")}</button>
      <button type="button" className="text-button" disabled={chosen === value || !options.includes(chosen)} onClick={() => onChoose(chosen)}>{t("localization.save")}</button>
    </div>
  </Modal>;
}

export function FormatRegion({ value, disabled, onChange }: { value: string; disabled: boolean; onChange: (value: string) => void }) {
  const t = useT();
  const locale = useLocale();
  const [custom, setCustom] = useState(false);
  const regions = useMemo(() => formatRegionChoices(locale, browserFormatLocale()), [locale]);
  const manual = custom || !regions.some(region => region.tag === value);
  return <>
    <SelectControl id="formatLocale" value={manual ? "" : value} disabled={disabled} onChange={event => {
      const tag = event.target.value;
      setCustom(!tag);
      if (tag) onChange(tag);
    }}>
      {regions.map(({ tag, name }) => <option key={tag} value={tag}>{name}</option>)}
      <option value="">{t("localization.otherFormatRegion")}</option>
    </SelectControl>
    {manual && <input className="lr-custom-region" aria-label={t("localization.customFormatRegion")} placeholder={t("localization.customFormatRegion")} maxLength={64} required value={value} disabled={disabled} onChange={event => onChange(event.target.value)}/>}
  </>;
}
