import { useEffect, useMemo, useState } from "react";
import { useSession } from "@open-workspace/client-core/account";
import { appName, startPageApps } from "@open-workspace/client-core/apps";
import { callCapability } from "@open-workspace/client-core/capabilities";
import { locales, localeNames, useLocale, useT } from "@open-workspace/client-core/i18n";
import { Checkbox } from "@open-workspace/client-core/ui/Checkbox";
import { TextField } from "@open-workspace/client-core/ui/TextField";
import { departmentCapabilities, departmentSettingKeys, type Department } from "@open-workspace/core/departments";
import { localizationSettingKeys } from "@open-workspace/core/localization-settings";
import { visibleServices, type Listed } from "./console";

export function workspaceSettingKey(name: "startPage" | "servicesOff") {
  return `workspace.${name}`;
}

export function useStartPageOptions(companyHomeAvailable?: boolean) {
  const t = useT();
  const locale = useLocale();
  const off = useSession()?.servicesOff;
  return useMemo(() => {
    const options = startPageApps(off).map(app => ({ id: app.id, label: appName(app, locale) }));
    if (companyHomeAvailable) options.unshift({ id: "company", label: t("admin.startPage.companyHome") });
    return options;
  }, [companyHomeAvailable, off, locale, t]);
}

export function StartPageOptions({ value }: { value: string }) {
  const [company, setCompany] = useState(false);
  const options = useStartPageOptions(company);
  useEffect(() => {
    let current = true;
    void callCapability<{ companyHomeAvailable: boolean }>("workspace.startpage.get", {}).then(
      result => { if (current) setCompany(result.companyHomeAvailable); },
      () => { if (current) setCompany(false); },
    );
    return () => { current = false; };
  }, []);
  return <>
    {value && !options.some(option => option.id === value) && <option value={value}>{value}</option>}
    {options.map(option => <option key={option.id} value={option.id}>{option.label}</option>)}
  </>;
}

const languages = new Map(locales.map(tag => [tag, localeNames[tag]]));

async function loadOptions(key: string, group: boolean, locale: string) {
  if (key === departmentSettingKeys.directoryVisibleDepartments) {
    const { departments } = await callCapability<{ departments: Department[] }>(departmentCapabilities.list.id, {});
    return new Map(departments.filter(item => item.state === "active").map(item => [item.id, item.displayPath ?? item.name]));
  }
  const listed = await callCapability<Listed[]>("workspace.module.list", {});
  // Group exclusions only affect start pages. Drive uses the files service and Tasks uses todos.
  const targets = new Set(startPageApps().map(app => app.id === "drive" ? "files" : app.service ?? app.id));
  const names = visibleServices(listed)
    .filter(item => item.state === "running" && !item.essential && (!group || (item.on !== false && targets.has(item.id))))
    .map(item => [item.id, item.translations?.[locale] ?? item.name ?? item.id] as const);
  return new Map(names.sort((a, b) => a[1].localeCompare(b[1], locale)));
}

export function useSettingChoices(key: string, needed: boolean, group: boolean) {
  const locale = useLocale();
  const [options, setOptions] = useState<Map<string, string>>();
  const [failed, setFailed] = useState(false);
  const [revision, setRevision] = useState(0);
  const load = needed && (key === workspaceSettingKey("servicesOff") || key === departmentSettingKeys.directoryVisibleDepartments);
  useEffect(() => {
    if (!load) return;
    let current = true;
    setFailed(false);
    void loadOptions(key, group, locale).then(
      result => { if (current) setOptions(result); },
      () => { if (current) setFailed(true); },
    );
    return () => { current = false; };
  }, [load, key, group, locale, revision]);

  const choices = key === localizationSettingKeys.allowedUiLocales ? languages : options;
  return { choices, pending: load && !choices, failed, retry: () => setRevision(value => value + 1) };
}

/** Keep ids from older installations until the administrator explicitly clears them. */
export function ChoiceList({ choices, name, selected, disabled, settingKey, onChange }: {
  choices: ReadonlyMap<string, string>; name: string; selected: string[]; disabled?: boolean; settingKey: string;
  onChange: (value: string) => void;
}) {
  const t = useT();
  const locale = useLocale();
  const [query, setQuery] = useState("");
  const [reviewing, setReviewing] = useState(false);
  const words = query.trim().toLocaleLowerCase(locale);
  const departments = settingKey === departmentSettingKeys.directoryVisibleDepartments;
  const searchable = departments || settingKey === workspaceSettingKey("servicesOff");
  const prompt = t(departments ? "admin.filterDepartments" : "admin.overview.filter");
  const ids = reviewing ? selected : [...selected.filter(id => !choices.has(id)), ...choices.keys()]
    .filter(id => !words || [id, choices.get(id)].some(text => text?.toLocaleLowerCase(locale).includes(words)));
  return <div className="ad-choice-list" role="group" aria-label={name}>
    {searchable && <TextField autoFocus type="search" aria-label={prompt} placeholder={prompt}
      value={query} disabled={disabled} onChange={event => { setQuery(event.target.value); setReviewing(false); }}
      onKeyDown={event => { if (event.key === "Enter") event.preventDefault(); }}/>}
    {searchable && <div className="ad-choice-count">
      <span aria-live="polite">{t("admin.choicesSelected", { count: selected.length })}</span>
      <button type="button" className="ad-text-button" disabled={disabled || !selected.length} onClick={() => {
        setReviewing(!reviewing);
        setQuery("");
      }}>{t(reviewing ? "admin.showChoices" : "admin.reviewChoices")}</button>
    </div>}
    <div className="ad-choices">
      {!ids.length && <span role="status">{t(departments ? "admin.noDepartments" : "admin.overview.empty")}</span>}
      {ids.map((id, index) => <label key={id}>
        <Checkbox autoFocus={!searchable && !index} checked={selected.includes(id)} disabled={disabled}
          onChange={event => {
            const next = event.target.checked ? [...selected, id] : selected.filter(item => item !== id);
            if (!next.length) setReviewing(false);
            onChange(next.join(", "));
          }}/>
        {choices.get(id) ?? t("admin.unavailableChoice", { id })}
        {!departments && choices.has(id) && <code>{id}</code>}
      </label>)}
    </div>
  </div>;
}
