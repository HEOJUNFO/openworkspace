import { NoticeDraftProvider } from "./NoticeDraft";
import { PeopleSelect } from "@open-workspace/client-core/people/PeoplePicker";
import { ensurePanelOpen, useAssistantAvailable } from "@open-workspace/client-core/panels";
import { Activity, Suspense, useCallback, useEffect, useId, useLayoutEffect, useMemo, useRef, useState, type ComponentProps, type FormEvent, type KeyboardEvent, type ReactNode } from "react";
import { currencies } from "@open-workspace/intl/currency";
import { frequencies, parseRepeatInterval, repeatIntervalLabel, type Frequency } from "@open-workspace/intl/recurrence";
import { intlZoneRules } from "@open-workspace/intl/time";
import { routes } from "@open-workspace/core/api";
import { appAccessSettingKey } from "@open-workspace/core/developer";
import { localizationSettingKeys } from "@open-workspace/core/localization-settings";
import type { ConfigLayer, ConfigValue, EffectiveSetting, GroupExceptionOrder, ServiceDisplay, SettingTranslation, StoredSettingState } from "@open-workspace/core/configuration";
import { departmentCapabilities, departmentSettingKeys, type Department } from "@open-workspace/core/departments";
import { administers, type Group } from "@open-workspace/core/organization";
import { AgentEntryMark } from "@open-workspace/client-core/AgentEntryMark";
import { isSuiteEnabled, refreshSession, sessionScope, useSession } from "@open-workspace/client-core/account";
import {
  AdminGrantsContext, AdminPageMemory, administersOrganization, adminPages, adminSections, holdsPrivilege, holdsPrivilegeSomewhere, mayOpenAdminPage,
  useAdminGrants, useDelegatedAdminScopes, type AdminGrants, type AdminPage,
} from "@open-workspace/client-core/admin";
import { transportSettingKeys } from "@open-workspace/core/transport";
import { trustedDomainSettingKeys } from "@open-workspace/core/trusted-domains";
import { KIND_OVERRIDES_SETTING } from "@open-workspace/core/attention";
import { ImpactDialog } from "./ImpactDialog";
import { FEATURE_SUITES } from "@open-workspace/core/feature-suites";
import { adminPrivilegeIds } from "@open-workspace/core/admin-privileges";
import { aiopsCapabilities, type SettingExplanation } from "@open-workspace/core/aiops";
import { appName, startPageApps, type AppPageProps } from "@open-workspace/client-core/apps";
import { useFormFactor } from "@open-workspace/client-core/form-factor";
import { PhoneDrawer } from "@open-workspace/client-core/home/dialogs";
import { PageSurface, SurfaceSearchBox } from "@open-workspace/client-core/frames/PageSurface";
import { localeNames, locales, pickLocalized, useLocale, useT, type Locale } from "@open-workspace/client-core/i18n";
import { displayFormats, displayNumber, formatRegionChoices, refreshLocalization } from "@open-workspace/client-core/localization";
import { errorText } from "@open-workspace/client-core/shell";
import { askSecretary, focusAdminReview, provideAdminSurface } from "@open-workspace/client-core/surface";
import { LoadingBar } from "@open-workspace/client-core/ui/LoadingBar";
import { ArrowLeft, ChevronRight, Layers, Lock, Menu, Pencil, Search } from "@open-workspace/client-core/ui/icons";
import { Tabs } from "@open-workspace/client-core/ui/Tabs";
import { TextField } from "@open-workspace/client-core/ui/TextField";
import { Checkbox } from "@open-workspace/client-core/ui/Checkbox";
import { SelectControl } from "@open-workspace/client-core/ui/Select";
import { entries, entryName, Overview, overview, Planned, sectionName, settingsModuleOf, settingsPageOf } from "./console";
import { Navigation, NavigationSection, OrganizationSwitcher, SectionCard } from "./navigation";
import { IncidentsSummary } from "./incidents";
import { SetupList } from "./setup-list";
import OntologyMappings, { type OntologyFocusRequest } from "./ontology-mappings";
import { knowledgeOcrMode, knowledgeOcrSettings, ontologySuggestionSetting, searchBackendSettings } from "@open-workspace/core/knowledge";
import Indexing from "./indexing";
import KnowledgeConflicts from "./knowledge-conflicts";
import Ontology from "./ontology";
import SearchBackend from "./search-backend";
import { ChoiceList, StartPageOptions, useSettingChoices, workspaceSettingKey } from "./setting-choices";
import "./admin.css";

/*
 * The Admin console, laid out as Google's: Home, then the sections Directory, Devices, Apps, Security, Reporting,
 * Billing and Account (console.tsx). Every module's settings are a page under Apps, drawn as forms from their
 * definitions (ADM-02); the server's own are under Account, shown as its environment set them. Only the
 * organization's are changed here, against the version they were read at (ADM-05). Modules add pages of their own
 * by registering them (platform/client-core/src/admin.ts); what nothing has built yet is shown greyed.
 *
 * A member who was given an admin role over the whole organization has the same console with the pages and settings the
 * role reaches; one who administers departments alone has the smaller DelegatedConsole. Each page says which privileges
 * open it (AdminPage.privileges), and the server decides every call whatever is shown.
 */

/** A setting as admin.setting.list answers it (modules/admin/server). */
interface Setting {
  key: string; module: string; moduleDisplay?: ServiceDisplay; label: string; description: string; type: string; variable: string;
  repeatInterval?: { fallbackMinutes: string };
  options?: string[]; optionLabels?: Record<string, string>; translations?: Record<string, SettingTranslation>;
  minimum?: number; maximum?: number; default?: ConfigValue;
  scopes: string[]; narrows?: boolean; floor?: boolean; effect: string;
  effective: EffectiveSetting; own?: StoredSettingState;
  deploymentChoice?: boolean;
  deployment?: { allowed: boolean; effective?: EffectiveSetting; own?: StoredSettingState };
}

class Refusal extends Error {
  constructor(readonly code: string, message: string) { super(message); }
}

async function capability<T>(id: string, input: object): Promise<T> {
  const response = await fetch(routes.capability(id), {
    method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify(input), cache: "no-store",
  });
  // Without the workspace server, what answers is not the server, and its answer is not one.
  const body = await response.json().catch(() => ({ code: "internal" }));
  if (!response.ok) throw new Refusal(body.code ?? "internal", body.message ?? response.statusText);
  return body as T;
}

function fieldTranslations(setting: Pick<Setting, "translations">, field: "label" | "description"): Record<string, string> | undefined {
  if (!setting.translations) return undefined;
  const map: Record<string, string> = {};
  for (const [tag, entry] of Object.entries(setting.translations)) {
    if (entry[field] !== undefined) map[tag] = entry[field]!;
  }
  return map;
}

const label = (setting: Setting, locale: Locale) =>
  pickLocalized(setting.label, fieldTranslations(setting, "label"), locale, `admin.setting.${setting.key}.label`);
const description = (setting: Setting, locale: Locale) =>
  pickLocalized(setting.description, fieldTranslations(setting, "description"), locale, `admin.setting.${setting.key}.description`);

function optionLabel(setting: Setting, option: string, locale: Locale) {
  const english = setting.optionLabels?.[option] ?? option;
  const translations: Record<string, string> = {};
  for (const [tag, entry] of Object.entries(setting.translations ?? {})) {
    if (entry.options?.[option] !== undefined) translations[tag] = entry.options[option]!;
  }
  const id = setting.optionLabels?.[option] !== undefined || Object.keys(translations).length > 0
    ? `admin.setting.${setting.key}.option.${option}` : undefined;
  return pickLocalized(english, translations, locale, id);
}

function shown(setting: Setting, value: ConfigValue | undefined, locale: string, t: (id: string, params?: Record<string, string | number>) => string) {
  if (setting.type === "secret") return setting.effective.set ? t("admin.secretSet") : t("admin.secretNotSet");
  if (value === undefined) return t("admin.notSet");
  if (typeof value === "boolean") return value ? t("admin.on") : t("admin.off");
  if (setting.repeatInterval && typeof value === "string") return t("admin.repeat.every", { interval: repeatIntervalLabel(value, locale) });
  if (typeof value === "number") return displayNumber(value, { maximumSignificantDigits: 21 });
  if (Array.isArray(value)) return value.length ? displayFormats()?.list(value) ?? value.join(", ") : t("admin.none");
  if (setting.key === workspaceSettingKey("startPage")) {
    if (value === "company") return t("admin.startPage.companyHome");
    const app = startPageApps().find(item => item.id === value);
    return app ? appName(app, locale) : String(value);
  }
  if (setting.key === localizationSettingKeys.uiLocale) return localeNames[value] ?? String(value);
  if (setting.key === localizationSettingKeys.formatLocale) return formatRegionChoices(locale).find(region => region.tag === value)?.name ?? String(value);
  if (setting.key === localizationSettingKeys.defaultCurrency) return currencyLabel(String(value), locale);
  return setting.type === "enum" ? optionLabel(setting, String(value), locale) : String(value);
}

/** The code comes first, so that typing it finds the currency in the list whatever the interface language. */
function currencyLabel(code: string, locale: string) {
  const name = new Intl.DisplayNames(locale, { type: "currency", fallback: "none" }).of(code);
  return name ? `${code} · ${name}` : code;
}

/** Where a value in effect comes from, as the row says it. */
const sources: Record<ConfigLayer, string> = {
  default: "admin.source.default", file: "admin.source.file", environment: "admin.source.environment",
  department: "admin.source.department", group: "admin.source.group", organization: "admin.source.organization", installation: "admin.source.installation", user: "admin.source.user",
};
/** Who locked a setting, inside a sentence. */
const layers: Record<ConfigLayer, string> = {
  default: "admin.layer.default", file: "admin.layer.file", environment: "admin.layer.environment",
  department: "admin.layer.department", group: "admin.layer.group", organization: "admin.layer.organization", installation: "admin.layer.installation", user: "admin.layer.user",
};

function RepeatIntervalField({ value, disabled, onChange }: { value: string; disabled?: boolean; onChange: (value: string) => void }) {
  const t = useT();
  const [initial] = useState(() => parseRepeatInterval(value));
  const [count, setCount] = useState(String(initial.interval));
  const [unit, setUnit] = useState<Frequency>(initial.freq);
  const change = (amount: string, frequency: Frequency) => {
    setCount(amount);
    setUnit(frequency);
    onChange(amount ? `FREQ=${frequency};INTERVAL=${amount}` : "");
  };
  return <div className="ad-repeat">
    <input autoFocus className="ad-input" type="number" required min={1} max={100000} step={1} disabled={disabled} aria-label={t("admin.repeat.count")}
      value={count} onChange={event => change(event.target.value, unit)}/>
    <SelectControl className="ad-input" aria-label={t("admin.repeat.unit")} value={unit} disabled={disabled} onChange={event => change(count, event.target.value as Frequency)}>
      {frequencies.map(freq => <option key={freq} value={freq}>{t(`admin.repeat.${freq}`)}</option>)}
    </SelectControl>
  </div>;
}

/** The control a setting's type asks for, holding its text until it is saved. */
function Field({ setting, name, value, disabled, onChange }: { setting: Setting; name: string; value: string; disabled?: boolean; onChange: (value: string) => void }) {
  const t = useT();
  const locale = useLocale();
  const list = useId();
  if (setting.repeatInterval) return <RepeatIntervalField value={value} disabled={disabled} onChange={onChange}/>;
  if (setting.type === "boolean") {
    const checked = value === "true";
    return <label className="ad-switch">
      <input autoFocus type="checkbox" role="switch" aria-label={name} disabled={disabled}
        checked={checked} onChange={(event) => onChange(String(event.target.checked))}/>
      <span>{checked ? t("admin.on") : t("admin.off")}</span>
    </label>;
  }
  if (setting.key === workspaceSettingKey("startPage")) {
    return <SelectControl autoFocus className="ad-input" required disabled={disabled} aria-label={name} value={value} onChange={event => onChange(event.target.value)}>
      <option value="" disabled>{t("admin.startPage.selectTarget")}</option>
      <StartPageOptions value={value}/>
    </SelectControl>;
  }
  if (setting.key === localizationSettingKeys.uiLocale) {
    return <SelectControl autoFocus className="ad-input" disabled={disabled} aria-label={name} value={value} onChange={event => onChange(event.target.value)}>
      {locales.map(tag => <option key={tag} value={tag} lang={tag}>{localeNames[tag] ?? tag}</option>)}
    </SelectControl>;
  }
  if (setting.key === localizationSettingKeys.defaultCurrency) {
    return <SelectControl autoFocus className="ad-input" disabled={disabled} aria-label={name} value={value} onChange={event => onChange(event.target.value)}>
      {currencies.map(code => <option key={code} value={code}>{currencyLabel(code, locale)}</option>)}
    </SelectControl>;
  }
  // Suggestions keep less common format tags and IANA aliases editable.
  if (setting.key === localizationSettingKeys.formatLocale || setting.key === localizationSettingKeys.timeZone) {
    return <>
      <input autoFocus className="ad-input" disabled={disabled} aria-label={name} list={list} value={value} onChange={event => onChange(event.target.value)}/>
      <datalist id={list}>
        {setting.key === localizationSettingKeys.formatLocale
          ? formatRegionChoices(locale).map(({ tag, name }) => <option key={tag} value={tag}>{name}</option>)
          : intlZoneRules.zones().map(zone => <option key={zone} value={zone}/>)}
      </datalist>
    </>;
  }
  if (setting.type === "enum") {
    return <SelectControl autoFocus className="ad-input" disabled={disabled} aria-label={name} value={value} onChange={(event) => onChange(event.target.value)}>
      {setting.options?.map((option) => <option key={option} value={option}>{optionLabel(setting, option, locale)}</option>)}
    </SelectControl>;
  }
  const kind = setting.type === "integer" || setting.type === "number" ? "number" : setting.type === "secret" ? "password" : setting.type === "url" ? "url" : "text";
  return <input autoFocus className="ad-input" disabled={disabled} aria-label={name} type={kind} value={value} min={setting.minimum} max={setting.maximum}
    step={setting.type === "integer" ? 1 : "any"} autoComplete="off" placeholder={setting.type === "list" ? t("admin.listHint") : undefined}
    onChange={(event) => onChange(event.target.value)}/>;
}

const asText = (setting: Setting) => {
  const value = setting.own?.value ?? setting.effective.value;
  if (setting.type === "secret" || value === undefined) return setting.type === "boolean" ? "false" : "";
  return Array.isArray(value) ? value.join(", ") : String(value);
};
const listItems = (text: string) => text.split(",").map(item => item.trim()).filter(Boolean);

function fromText(setting: Setting, text: string): unknown {
  if (setting.type === "boolean") return text === "true";
  if (setting.type === "integer" || setting.type === "number") return text.trim() === "" ? undefined : Number(text);
  if (setting.type === "list") return listItems(text);
  return text;
}

function ExceptionOrderEditor({ settingKey, workspace, groups, groupsById, onSaved }: {
  settingKey: string;
  workspace?: string;
  groups: readonly Group[];
  groupsById: ReadonlyMap<string, string>;
  onSaved: () => void;
}) {
  const t = useT();
  const [order, setOrder] = useState<GroupExceptionOrder>();
  const [groupIds, setGroupIds] = useState<string[]>([]);
  const [picked, setPicked] = useState("");
  const [busy, setBusy] = useState(false);
  const [status, setStatus] = useState("");
  const [error, setError] = useState("");

  useEffect(() => {
    let current = true;
    void capability<GroupExceptionOrder>("admin.setting.exception.order.get", { key: settingKey }).then(
      (result) => { if (current) { setOrder(result); setGroupIds(result.groupIds); setError(""); } },
      (failure: unknown) => { if (current) setError(errorText(failure)); },
    );
    return () => { current = false; };
  }, [settingKey]);

  const move = (index: number, delta: -1 | 1) => {
    const next = [...groupIds];
    const target = index + delta;
    if (target < 0 || target >= next.length) return;
    [next[index], next[target]] = [next[target], next[index]];
    setGroupIds(next);
    setStatus("");
  };

  const add = () => {
    if (!picked || groupIds.includes(picked)) return;
    setGroupIds([...groupIds, picked]);
    setPicked("");
    setStatus("");
  };

  const remove = (id: string) => {
    setGroupIds(groupIds.filter((item) => item !== id));
    setStatus("");
  };

  async function saveOrder() {
    setBusy(true); setError(""); setStatus("");
    try {
      const saved = await capability<GroupExceptionOrder>("admin.setting.exception.order.set", {
        key: settingKey, groupIds, expectedVersion: order?.version, expectedWorkspace: workspace,
      });
      setOrder(saved);
      setGroupIds(saved.groupIds);
      setStatus(t("admin.exceptionOrderSaved"));
      onSaved();
    } catch (failure) {
      setError(errorText(failure));
    } finally {
      setBusy(false);
    }
  }

  const remaining = groups.filter((group) => !groupIds.includes(group.id));

  return <div className="ad-order-box" role="region" aria-label={t("admin.exceptionOrder")}>
    <p className="ad-hint">{t("admin.exceptionOrderLead")}</p>
    {error && <p className="ad-error" role="alert">{error}</p>}
    {status && <p className="ad-hint" role="status">{status}</p>}
    {groupIds.length === 0
      ? <p className="ad-hint">{t("admin.exceptionOrderEmpty")}</p>
      : <ol className="ad-order-list">
          {groupIds.map((id, index) => <li key={id} className="ad-order-item">
            <span className="ad-order-rank">#{index + 1}</span>
            <span>{groupsById.get(id) ?? id}</span>
            <div className="ad-actions">
              <button type="button" className="ad-button" disabled={busy || index === 0} onClick={() => move(index, -1)}>{t("admin.exceptionOrderMoveUp")}</button>
              <button type="button" className="ad-button" disabled={busy || index === groupIds.length - 1} onClick={() => move(index, 1)}>{t("admin.exceptionOrderMoveDown")}</button>
              <button type="button" className="ad-button" disabled={busy} onClick={() => remove(id)}>{t("admin.exceptionOrderRemove")}</button>
            </div>
          </li>)}
        </ol>}
    {remaining.length > 0 && <div className="ad-actions">
      <PeopleSelect className="ad-input" label={t("admin.exceptionOrderAdd")} value={picked}
        groups={remaining} empty={t("admin.exceptionOrderAdd")} onChange={setPicked}/>
      <button type="button" className="ad-button" disabled={!picked || busy} onClick={add}>{t("admin.exceptionOrderAdd")}</button>
    </div>}
    <div className="ad-actions">
      <button type="button" className="ad-button primary" disabled={busy} onClick={() => void saveOrder()}>{t("admin.save")}</button>
    </div>
  </div>;
}

function matchesSetting(setting: Setting, locale: Locale, words: string) {
  return `${label(setting, locale)} ${description(setting, locale)} ${setting.key}`.toLocaleLowerCase(locale).includes(words);
}

function configuredHere({ own }: Setting) {
  return Boolean(own && (own.value !== undefined || own.set || own.lock));
}

function useSettingGroup(settings: Setting[] | undefined) {
  const hasFilesModule = useMemo(() => (settings ?? []).some((setting) => setting.module === "files"), [settings]);
  // The files and drive server modules both belong to Drive in Admin (matching Overview in console.tsx),
  // so group `drive.*` settings under `#/admin/files` instead of rendering two identical "Drive" links.
  return useCallback((id: string) => (id === "drive" && hasFilesModule ? "files" : id), [hasFilesModule]);
}

function moduleLabel(id: string, display: ServiceDisplay | undefined, locale: Locale) {
  const english = display?.name ?? (id ? id[0].toUpperCase() + id.slice(1) : "");
  return pickLocalized(english, display?.translations, locale, `admin.module.${id}`);
}

function identityGroup(key: string) {
  if (/^identity\.scim\./.test(key)) return "directory";
  if (/^identity\.platform\./.test(key)) return "delivery";
  if (/^identity\.(grant|app|terminalTrust|taskCredential|signingKey)/.test(key)) return "apps";
  if (/^identity\.(password|credential|recovery|administratorLink)/.test(key)) return "credentials";
  if (/^identity\.(memberCan|defaultAvatar)/.test(key)) return "profile";
  return "signIn";
}

interface IdentityDraft { value: string; version: number }
interface IdentityMemory { query: string; group: string; drafts: Map<string, IdentityDraft> }

/** Mount editors on demand. A filtered-out draft keeps its original version until saved or discarded. */
function IdentitySettings({ settings, memory, appAccess, ...row }: Omit<ComponentProps<typeof SettingRow>, "setting"> & { settings: Setting[]; memory: IdentityMemory; appAccess?: AdminPage }) {
  const t = useT();
  const locale = useLocale();
  const [query, setQuery] = useState(memory.query);
  const [active, setActive] = useState(memory.group);
  const [dirty, setDirty] = useState(() => new Set(memory.drafts.keys()));
  useLayoutEffect(() => {
    memory.query = query;
    memory.group = active;
  }, [memory, query, active]);
  const container = useRef<HTMLDivElement>(null);
  const words = query.trim().toLocaleLowerCase(locale);
  const groups = ["signIn", "credentials", "apps", "delivery", "directory", "profile"];
  const matched = settings.filter(setting => !words || matchesSetting(setting, locale, words)
    || t(`admin.identity.${identityGroup(setting.key)}`).toLocaleLowerCase(locale).includes(words));
  function moveGroup(event: KeyboardEvent<HTMLButtonElement>) {
    if (!["ArrowDown", "ArrowUp", "Home", "End"].includes(event.key) || event.altKey || event.ctrlKey || event.metaKey) return;
    const buttons = Array.from(container.current?.querySelectorAll<HTMLButtonElement>(".ad-identity-section:not([hidden]) > .ad-identity-group") ?? []);
    const index = buttons.indexOf(event.currentTarget);
    if (index < 0) return;
    event.preventDefault();
    const next = event.key === "Home" ? 0 : event.key === "End" ? buttons.length - 1
      : (index + (event.key === "ArrowDown" ? 1 : -1) + buttons.length) % buttons.length;
    buttons[next].focus();
  }
  function focusFirst() {
    const first = Array.from(container.current?.querySelectorAll<HTMLElement>(".ad-setting") ?? []).find(item => item.getClientRects().length);
    first?.querySelector<HTMLElement>("button, a")?.focus();
    first?.scrollIntoView({ block: "center" });
  }
  const track = useCallback((key: string, changed: boolean, draft?: IdentityDraft) => {
    if (draft) memory.drafts.set(key, draft);
    else memory.drafts.delete(key);
    setDirty(previous => {
      if (previous.has(key) === changed) return previous;
      const next = new Set(previous);
      if (changed) next.add(key);
      else next.delete(key);
      return next;
    });
  }, [memory]);
  return <div className="ad-settings-list" ref={container}>
    <div className="ad-setting-filter ad-identity-search">
      <div className="ad-filter-input">
        <Search size={20}/>
        <TextField inputRef={focusAdminReview} type="search" aria-label={t("admin.filterSettings")} placeholder={t("admin.identity.find")} value={query}
          onChange={event => setQuery(event.target.value)}
          onKeyDown={event => { if (event.key === "Enter" && !event.nativeEvent.isComposing) { event.preventDefault(); focusFirst(); } }}/>
      </div>
      <span aria-live="polite">{t("admin.identity.count", { count: matched.length, edited: dirty.size })}</span>
    </div>
    {!matched.length && <p role="status">{t("admin.noSettings")}</p>}
    {groups.map(group => {
      const items = settings.filter(item => identityGroup(item.key) === group);
      if (!items.length) return null;
      const hits = items.filter(item => matched.includes(item));
      const open = words ? hits.length > 0 : active === group;
      const title = t(`admin.identity.${group}`);
      return <div className="ad-identity-section" key={group} hidden={!hits.length}>
        <button type="button" className="ad-button ad-identity-group" aria-expanded={open} onKeyDown={moveGroup} onClick={() => { setQuery(""); setActive(open && !words ? "" : group); }}>
          {title} · {t("admin.identity.count", { count: hits.length, edited: items.filter(item => dirty.has(item.key)).length })}
        </button>
        <div className="ad-setting-rows" hidden={!open}>
          {items.map(setting => {
            const visible = open && hits.includes(setting);
            if (!visible && !dirty.has(setting.key)) return null;
            return <Activity key={setting.key} mode={visible ? "visible" : "hidden"}>
              <SettingRow key={setting.own?.version} {...row} setting={setting} context={title} relatedPage={setting.key === appAccessSettingKey ? appAccess : undefined}
                onDraft={track} restored={memory.drafts.get(setting.key)}
                onFailure={() => { setQuery(current => current === query ? current : ""); setActive(group); }}/>
            </Activity>;
          })}
        </div>
      </div>;
    })}
  </div>;
}

function settingCategory(page: string | undefined, key: string) {
  if (page === "workspace") {
    if (/^workspace\.(database|data|s3|storage|searchEngine)/.test(key)) return "admin.category.storage";
    if (/^workspace\.(auth|oidc|trusted|embedOrigins|secretKey|mcpAdministration)/.test(key)) return "admin.category.signIn";
    if (/^workspace\.(events|bus|worker|chat|live|gateway|journal|log|metrics|drain|requestLife)/.test(key)) return "admin.category.runtime";
    if (/^workspace\.(mail|nativeMail|ocr|covers|renderPage|modelProxies|feedback|webhooks)/.test(key)) return "admin.category.services";
    return "admin.category.general";
  }
  if (page === "files") {
    if (/sharedDrive/i.test(key)) return "admin.category.drives";
    if (/^files\.(max|newPart)/.test(key)) return "admin.category.upload";
    return "admin.category.creation";
  }
  if (page === "office") {
    if (/^office\.(branding|template)\./.test(key)) return "admin.category.brand";
    if (/^office\.generation\./.test(key)) return "admin.category.generation";
    return "admin.category.review";
  }
  if (page === "copilot") {
    if (/^copilot\.(profile(\.|$)|policy$)/.test(key)) return "admin.category.defaults";
    if (/^copilot\.(agentHost|agentHear|call|meeting)/.test(key)) return "admin.category.meetings";
    if (/^copilot\.agent(OrganizationAgent)?Space/.test(key)) return "admin.category.spaces";
    if (/^copilot\.(agent|pendingChanges)/.test(key)) return "admin.category.agent";
    return "admin.category.general";
  }
  return "";
}

/** Keep drafts mounted when an administrator filters a long list or looks up a related policy. */
function SettingsList({ settings, policy, panel, panelOf, picker, provider, ...row }: Omit<ComponentProps<typeof SettingRow>, "setting"> & {
  settings: Setting[]; policy?: boolean; panel?: string; panelOf?: (key: string) => string;
  provider?: string | null;
  picker?: NonNullable<AdminPage["panels"]>["items"][number]["picker"];
}) {
  const t = useT();
  const locale = useLocale();
  const [filter, setFilter] = useState("");
  const input = useRef<HTMLInputElement>(null);
  const words = filter.trim().toLocaleLowerCase(locale);
  const scoped = panelOf ? settings.filter(setting => panelOf(setting.key) === panel) : settings;
  const available = new Set<string>(scoped.map(setting => settingCategory(row.page, setting.key)).filter(Boolean));
  // Keep the initial tab in view on a phone, independent of the order settings arrive in.
  const categories = row.page === "workspace"
    ? ["admin.category.general", "admin.category.storage", "admin.category.signIn", "admin.category.runtime", "admin.category.services"]
        .filter(id => available.has(id))
    : [...available];
  const [category, setCategory] = useState(row.page === "workspace" ? categories[0] ?? ""
    : row.page === "copilot" && available.has("admin.category.defaults") ? "admin.category.defaults" : "");
  const [service, setService] = useState("");
  const settingGroup = useSettingGroup(settings);
  const services = new Map<string, string>();
  if (policy) {
    for (const item of scoped) {
      const id = settingGroup(item.module);
      if (services.has(id)) continue;
      if (id === "nextcloud") services.set(id, t("admin.externalDrives"));
      else if (id === "workspace" && row.groupId) services.set(id, t("admin.startPage.title"));
      else services.set(id, moduleLabel(id, item.moduleDisplay, locale));
    }
  }
  const pickerBar = useRef<HTMLDivElement>(null);
  const options = Object.entries(picker?.options ?? {}).filter(([id]) => scoped.some(item => picker?.group(item.key) === id));
  const picked = options.find(([id]) => id === provider)?.[0] ?? options[0]?.[0];
  const matching = new Set(scoped.filter(setting => {
    if (words) {
      const serviceName = services.get(settingGroup(setting.module));
      return matchesSetting(setting, locale, words) || serviceName?.toLocaleLowerCase(locale).includes(words)
        || (row.groupId && setting.key === workspaceSettingKey("servicesOff") && t("admin.excludedStartPages").toLocaleLowerCase(locale).includes(words));
    }
    if (policy) {
      if (!service) return configuredHere(setting);
      return service === "*" || settingGroup(setting.module) === service;
    }
    if (category && settingCategory(row.page, setting.key) !== category) return false;
    const group = picker?.group(setting.key);
    return !group || group === picked;
  }));
  useEffect(() => {
    setFilter("");
    if (provider && provider === picked) {
      const frame = requestAnimationFrame(() => pickerBar.current?.scrollIntoView({ block: "start" }));
      return () => cancelAnimationFrame(frame);
    }
  }, [panel, picked, provider]);
  const prompt = t(policy ? "admin.filterPolicies" : "admin.filterSettings");
  if (!settings.length) return null;
  return <div className="ad-settings-list" hidden={!scoped.length}>
    {categories.length > 1 && <div className="ad-panel-tabs">
      <Tabs aria-label={t("admin.category.label")} value={words ? "" : category}
        items={["", ...categories].map(value => ({ value, label: t(value || "admin.category.all") }))}
        onValueChange={value => { setFilter(""); setCategory(value); }}/>
    </div>}
    {(policy || scoped.length > 1 || filter || options.length > 0) && <div ref={pickerBar} className="ad-setting-filter">
      {policy && <SelectControl className="ad-input" aria-label={t("admin.policyView")} value={words ? "*" : service}
        onChange={event => { setService(event.target.value); setFilter(""); }}>
        <option value="">{t(row.groupId ? "admin.groupOverrides" : "admin.departmentOverrides")}</option>
        <option value="*">{t("admin.allPolicies")}</option>
        {[...services].sort(([, a], [, b]) => a.localeCompare(b, locale)).map(([id, name]) => <option key={id} value={id}>{name}</option>)}
      </SelectControl>}
      <div className="ad-filter-input">
        <Search size={20}/>
        <TextField inputRef={input} type="search" aria-label={prompt} placeholder={policy ? t("admin.searchAllPolicies") : prompt} value={filter}
          onChange={event => setFilter(event.target.value)}/>
      </div>
      {picker && options.length > 0 && !words && <label className="ad-field">{t(picker.label)}
        <SelectControl className="ad-input" value={picked} onChange={event => {
          location.hash = `#/admin/p/${row.page}/${panel}?provider=${encodeURIComponent(event.target.value)}`;
        }}>
          {options.map(([id, label]) => <option key={id} value={id}>{t(label)}</option>)}
        </SelectControl>
      </label>}
      {(!policy || matching.size > 0 || words) && <span className="ad-hint" aria-live="polite" aria-atomic="true">{t("admin.settingCount", { count: matching.size })}</span>}
    </div>}
    {!matching.size && policy && !words && !service
      ? <div className="ad-policy-empty">
          <Layers size={20}/>
          <span>{t(row.groupId ? "admin.noGroupOverrides" : "admin.noDepartmentOverrides")}</span>
          <button type="button" className="ad-text-button" onClick={() => setService("*")}>{t("admin.browsePolicies")}</button>
        </div>
      : !matching.size && <div className="ad-filter-empty">
          {t("admin.noSettings")}
          <button type="button" className="ad-text-button" onClick={() => { setFilter(""); input.current?.focus(); }}>{t("admin.clearFilter")}</button>
        </div>}
    <div className="ad-setting-rows" hidden={!matching.size}>
      {settings.map(setting => <Activity key={setting.key} mode={matching.has(setting) ? "visible" : "hidden"}>
        {/* Saving group priority changes provenance without replacing the group's own setting. */}
        <SettingRow key={`${setting.own?.version ?? 0}:${row.groupId ?? JSON.stringify(setting.effective)}`} setting={setting} {...row}/>
      </Activity>)}
    </div>
  </div>;
}

function SettingRow(props: Omit<ComponentProps<typeof SettingEditor>, "installation">) {
  const { setting } = props;
  if (setting.deploymentChoice) return <SettingEditor {...props} installation/>;
  const limit = setting.deployment;
  if (!limit?.effective) return <SettingEditor {...props}/>;
  return <>
    <SettingEditor {...props} key={limit.own?.version} installation
      setting={{ ...setting, effective: limit.effective, own: limit.own }}/>
    {(limit.allowed || setting.own?.value !== undefined) && <SettingEditor {...props}/>}
  </>;
}

function SettingEditor({ context, relatedPage, setting, installation, onSaved, onDraft, restored, onFailure, workspace, departmentId, groupId, departmentsById, groupsById, allGroups, page, onSelect }: {
  installation?: boolean;
  onDraft?: (key: string, changed: boolean, draft?: IdentityDraft) => void;
  restored?: IdentityDraft;
  onFailure?: () => void;
  context?: string;
  relatedPage?: AdminPage;
  setting: Setting;
  onSaved: () => void;
  workspace?: string;
  departmentId?: string;
  groupId?: string;
  departmentsById?: ReadonlyMap<string, string>;
  groupsById?: ReadonlyMap<string, string>;
  allGroups?: readonly Group[];
  page?: string;
  onSelect?: (setting: Setting) => void;
}) {
  const t = useT();
  const locale = useLocale();
  const assistant = useAssistantAvailable();
  const headingId = useId();
  // Keep only scalar policy choices in this console. Secrets, free text, lock reasons and deployment settings stay in the editor.
  const remember = !installation && !setting.deployment && ["number", "integer", "enum", "boolean"].includes(setting.type);
  const [original, setOriginal] = useState(() => remember ? restored : undefined);
  const [editing, setEditing] = useState(Boolean(original));
  const changeButton = useRef<HTMLButtonElement>(null);
  const returnFocus = useRef(false);
  useLayoutEffect(() => {
    if (!editing && returnFocus.current) {
      changeButton.current?.focus();
      returnFocus.current = false;
    }
  }, [editing]);
  function cancel() {
    returnFocus.current = true;
    setOriginal(undefined);
    setEditing(false);
    setError(undefined);
    setText(asText(setting));
    if (conflict) onSaved();
  }
  const [text, setText] = useState(() => original?.value ?? asText(setting));
  const [lock, setLock] = useState<string | undefined>(setting.own?.lock ?? undefined);
  const [error, setError] = useState<{ code: string; message: string; current?: EffectiveSetting }>();
  const [busy, setBusy] = useState(false);
  const [preview, setPreview] = useState<EffectiveSetting & {
    impact?: { evaluated: number; changed: number; sample: { name: string; before: EffectiveSetting; after: EffectiveSetting }[] };
  }>();
  const [history, setHistory] = useState<StoredSettingState[]>();
  const [explanationResult, setExplanation] = useState<{ locale: Locale; data: SettingExplanation }>();
  const explanation = explanationResult?.locale === locale ? explanationResult.data : undefined;
  const [showOrder, setShowOrder] = useState(false);
  const { effective, own } = setting;
  const localization = setting.module === "localization";
  const services = setting.key === workspaceSettingKey("servicesOff");
  const [reviewServices, setReviewServices] = useState(false);
  const grants = useAdminGrants();
  const target = setting.key === transportSettingKeys.requireEncrypted ? "#/admin/p/identity.transport"
    : setting.key === trustedDomainSettingKeys.only ? "#/admin/p/organization.trustedDomains"
    : setting.key === KIND_OVERRIDES_SETTING ? "#/admin/p/notifications.settings" : undefined;
  const pageAvailable = target && adminPages().some(item => "#/admin/p/" + item.id === target && (!grants || mayOpenAdminPage(item, grants)));
  const languages = setting.key === localizationSettingKeys.allowedUiLocales;
  const { choices, pending, failed, retry } = useSettingChoices(setting.key,
    editing || Boolean(history) || (Array.isArray(effective.value) && effective.value.length > 0), Boolean(groupId));
  const display = (value: ConfigValue | undefined) => {
    if (choices && Array.isArray(value) && value.length) return value.map(id => choices.get(id) ?? id).join(", ");
    return shown(setting, value, locale, t);
  };
  // Nobody chose a format region, so there is no one region to show: each person's formats follow their language (decision 0144).
  const followsLanguage = ({ source, locked }: Pick<EffectiveSetting, "source" | "locked">) => setting.key === localizationSettingKeys.formatLocale && source === "default" && !locked;
  const inEffect = (at: EffectiveSetting) => followsLanguage(at) ? t("admin.followsLanguage") : display(at.value);
  const missingLanguage = languages && !listItems(text).some(tag => locales.includes(tag));
  const invalid = pending || missingLanguage || (lock !== undefined && !lock.trim()) || (setting.key === workspaceSettingKey("startPage") && !text);
  const modified = text !== asText(setting) || lock !== (own?.lock ?? undefined);
  const version = own?.version ?? 0;
  const stale = editing && original !== undefined && original.version !== version;
  const conflict = stale || (Boolean(onDraft) && error?.code === "conflict");
  const latest = stale ? effective : error?.current;
  useLayoutEffect(() => {
    if (!onDraft) return;
    const changed = editing && (modified || stale);
    const draft = changed && remember && lock === (own?.lock ?? undefined)
      ? { value: text, version: original?.version ?? version } : undefined;
    onDraft(setting.key, changed, draft);
  }, [onDraft, setting.key, editing, modified, stale, remember, text, lock, own?.lock, original, version]);
  const changeText = (value: string) => { setText(value); setPreview(undefined); };
  const scope = installation ? "installation" : departmentId ? "department" : groupId ? "group" : "organization";
  const lockedHere = Boolean(effective.locked) && effective.locked!.by === scope
    && (scope !== "department" || !effective.locked!.departmentId || effective.locked!.departmentId === departmentId)
    && (scope !== "group" || !effective.locked!.groupId || effective.locked!.groupId === groupId);
  const deploymentSwitch = installation && setting.deployment;
  const heading = services && groupId ? t("admin.excludedStartPages") : label(setting, locale);
  const name = deploymentSwitch ? t("admin.deploymentSwitch", { label: heading }) : heading;
  function help() {
    if (deploymentSwitch) return t("admin.deploymentSwitchHint");
    if (services) return t(groupId ? "admin.groupServicesHint" : "admin.servicesHint");
    if (languages) return t("admin.languagesHint");
    if (setting.key === departmentSettingKeys.directoryVisibleDepartments) return t("admin.visibleDepartmentsHint");
    if (setting.key === workspaceSettingKey("startPage")) return t("admin.startPage.organizationDefaultHint");
    return description(setting, locale);
  }
  const blocked = !installation && setting.deployment?.allowed === false;
  const dedicated = scope === "organization" && target;
  const editable = Boolean(own) && setting.scopes.includes(scope) && (!effective.locked || lockedHere);
  const assistantSetting = setting.module === "copilot" && scope === "organization" && setting.scopes.includes(scope);
  const personalDefault = assistantSetting && setting.scopes.includes("user") && !setting.narrows;
  const canLock = localization || personalDefault || setting.scopes.includes("group") || setting.scopes.includes("department");
  const kept = configuredHere(setting);
  const targetParams = installation ? { deployment: true } : departmentId ? { departmentId } : groupId ? { groupId } : {};

  async function save(change: { value?: unknown; lock?: string | null }) {
    setBusy(true);
    setError(undefined);
    try {
      await capability("admin.setting.change", { key: setting.key, ...targetParams, ...change, expectedVersion: own?.version ?? 0, expectedWorkspace: workspace });
      setOriginal(undefined);
      setEditing(false);
      onSaved();
      // Re-resolve the administrator's own preferences before displaying an inherited change.
      if (localization) void refreshLocalization({ languageChange: true }).catch(() => undefined);
    } catch (failure) {
      onFailure?.();
      if (onDraft && failure instanceof Refusal && failure.code === "conflict" && setting.type !== "secret") {
        const listed = await capability<Setting[]>("admin.setting.list", { scope: "organization" }).catch(() => []);
        const item = listed.find(entry => entry.key === setting.key);
        const current = installation ? item?.deployment?.effective : item?.effective;
        setPreview(undefined);
        setError({ code: failure.code, message: failure.message, current });
        return;
      }
      setError(failure instanceof Refusal ? { code: failure.code, message: failure.message } : { code: "internal", message: errorText(failure) });
    } finally {
      setBusy(false);
    }
  }
  function draft() {
    const value = fromText(setting, text);
    return canLock ? { value: localization && text === asText(setting) && own?.value === undefined && !followsLanguage(effective) ? undefined : value, lock: lock?.trim() || null } : { value };
  }
  async function inspect(action: "preview" | "history") {
    setBusy(true); setError(undefined);
    try {
      if (action === "preview") setPreview(await capability<EffectiveSetting>("admin.setting.preview", {
        key: setting.key, ...targetParams, includeImpact: true, expectedVersion: own?.version ?? 0, expectedWorkspace: workspace, ...draft(),
      }));
      else setHistory(await capability<StoredSettingState[]>("admin.setting.history", { key: setting.key, ...targetParams }));
    } catch (failure) {
      setError(failure instanceof Refusal ? failure : { code: "internal", message: errorText(failure) });
    } finally { setBusy(false); }
  }
  const submit = (event: FormEvent) => {
    event.preventDefault();
    if (busy || invalid || conflict) return;
    // An empty secret field leaves the secret as it is.
    if (setting.type === "secret" && !text) { cancel(); return; }
    if (services && scope === "organization") setReviewServices(true);
    else void save(draft());
  };

  const provenanceLabel = () => {
    if (effective.source === "department" && effective.sourceDepartment) {
      return t("admin.sourceDepartment", { name: departmentsById?.get(effective.sourceDepartment) ?? effective.sourceDepartment });
    }
    if (effective.source === "group" && effective.sourceGroups?.length) {
      const groups = effective.sourceGroups.map((id) => groupsById?.get(id) ?? id);
      const names = displayFormats()?.list(groups) ?? groups.join(", ");
      return effective.sourceGroupRank !== undefined
        ? t("admin.sourceGroupRanked", { name: names, rank: effective.sourceGroupRank })
        : t("admin.sourceGroupNamed", { name: names });
    }
    return t(sources[effective.source]);
  };

  const lockLayerLabel = () => {
    if (!effective.locked) return "";
    if (effective.locked.by === "department" && effective.locked.departmentId) {
      return departmentsById?.get(effective.locked.departmentId) ?? t(layers.department);
    }
    if (effective.locked.by === "group" && effective.locked.groupId) {
      return groupsById?.get(effective.locked.groupId) ?? t(layers.group);
    }
    return t(layers[effective.locked.by]);
  };

  async function explainWhy() {
    onSelect?.(setting);
    if (explanation) { setExplanation(undefined); return; }
    setBusy(true);
    setError(undefined);
    try {
      const data = await capability<SettingExplanation>(aiopsCapabilities.explainSetting.id, {
        key: setting.key,
        ...targetParams,
      });
      setExplanation({ locale, data });
    } catch (failure) {
      setError(failure instanceof Refusal ? { code: failure.code, message: failure.message } : { code: "internal", message: errorText(failure) });
    } finally {
      setBusy(false);
    }
  }

  return <section className="ad-setting" aria-labelledby={headingId} data-setting-key={setting.key} data-setting-scope={scope} onClick={() => { if (!installation) onSelect?.(setting); }}>
    <div className="ad-setting-head">
      {context && <span className="ad-setting-context">{context}</span>}
      <h3 id={headingId}>{name}</h3>
      {assistantSetting && <span className="ad-preference-scope">{t(effective.locked ? "admin.assistant.enforced"
        : setting.narrows ? "admin.assistant.limit" : personalDefault ? "admin.assistant.default" : "admin.assistant.policy")}</span>}
      <p>{help()}</p>
      {deploymentSwitch && !own && <p>{t("admin.deploymentSwitchHost", { variable: setting.variable })}</p>}
      {blocked && <p>{t("admin.deploymentSwitchOff")}</p>}
    </div>
    <div className="ad-setting-body">
      {!editing && <>
        <div className="ad-value" data-state={setting.type === "boolean" && typeof effective.value === "boolean" ? String(effective.value) : undefined}>{inEffect(effective)}</div>
        <div className="ad-source">
          <span>{provenanceLabel()}</span>
          {effective.locked && <span className="ad-locked"><Lock size={16}/>{t("admin.lockedBy", { layer: lockLayerLabel(), reason: effective.locked.reason })}</span>}
          {setting.floor && <span className="ad-floor-badge">{t("admin.safetyFloor")}</span>}
          {!installation && !languages && setting.narrows && !setting.floor && <span>{t("admin.narrows")}</span>}
          {effective.pending && <span className="ad-pending">{t("admin.pending")}</span>}
          {!setting.scopes.length && <span>{t("admin.deploymentOnly", { variable: setting.variable })}</span>}
          {localization && !own && setting.scopes.length > 0 && <span>{t("admin.deploymentOnly", { variable: setting.variable })}</span>}
          {localization && own && !effective.locked && <span className="ad-preference-scope">
            {t(setting.scopes.includes("user") ? "admin.memberPreference" : "admin.managedPreference")}
          </span>}
        </div>
        <div className="ad-actions">
          {editable && dedicated && pageAvailable && !blocked && <a className="ad-button" href={dedicated + (setting.key === KIND_OVERRIDES_SETTING ? "/attention" : "")}>{t("admin.change")}</a>}
          {editable && !dedicated && !blocked && <button ref={changeButton} type="button" className="ad-button" disabled={busy} onClick={() => { if (!installation) onSelect?.(setting); setText(services && groupId && !kept ? "" : asText(setting)); setLock(own?.lock ?? undefined); setError(undefined); setPreview(undefined); setEditing(true); }}><Pencil size={16}/>{t("admin.change")}</button>}
          {relatedPage && <a className="ad-button" href={"#/admin/p/" + relatedPage.id}>{entryName(relatedPage)}</a>}
          {editable && !dedicated && kept && <button type="button" className="ad-button" disabled={busy} onClick={() => void save(own?.lock ? { lock: null } : {})}>{t(own?.lock ? "admin.unlockAndInherit" : "admin.inherit")}</button>}
          {(departmentId || groupId) && <button type="button" className="ad-button" disabled={busy} aria-expanded={Boolean(history)}
            onClick={() => history ? setHistory(undefined) : void inspect("history")}>{t("admin.groupHistory")}</button>}
          {groupId && !setting.floor && allGroups && groupsById && <button type="button" className="ad-button" disabled={busy} aria-expanded={showOrder}
            onClick={() => setShowOrder((previous) => !previous)}>{t("admin.exceptionOrder")}</button>}
          {!installation && <button type="button" className="ad-text-button" disabled={busy} aria-expanded={Boolean(explanation)} data-explain-setting={setting.key} onClick={() => void explainWhy()}>
            {t("admin.aiops.explainWhy")}
          </button>}
          {!installation && assistant && <button
            type="button"
            className="ad-text-button"
            data-ask-setting={setting.key}
            onClick={() => {
              onSelect?.(setting);
              askSecretary({
                adminContext: {
                  app: "admin",
                  page: page || setting.module,
                  selectedSettingKey: setting.key,
                  settingSource: effective.source,
                  settingLocked: Boolean(effective.locked),
                  ...(departmentId ? { selectedDepartmentId: departmentId } : {}),
                  ...(groupId ? { selectedGroupId: groupId } : {}),
                },
                surfaceId: typeof window !== "undefined" ? (window.location.hash || "#/admin") : "#/admin",
                prompt: t("admin.aiops.askSecretarySettingPrompt", { key: setting.key }),
              });
            }}
          >
            <AgentEntryMark size={16}/>{t("admin.aiops.askSecretary")}
          </button>}
        </div>
        {explanation && <div className="aiops-explain-box" role="region" aria-label={t("admin.aiops.explainHeading")} data-testid={`explain-setting-${setting.key}`}>
          <strong>{t("admin.aiops.explainSource", { source: t(layers[explanation.effectiveSource]) })}</strong>
          {explanation.locked && <span className="ad-locked"><Lock size={16}/>{t("admin.aiops.explainLocked", { layer: t(layers[explanation.lockLayer ?? explanation.effectiveSource]), reason: explanation.lockReason || t("admin.aiops.noReason") })}</span>}
          <p style={{ margin: 0 }}>{explanation.reason}</p>
          {explanation.layers.length > 0 && <ol className="aiops-explain-layers">
            {explanation.layers.map((layer, index) => (
              <li key={`${layer.layer}-${index}`}>
                <strong>{t(layers[layer.layer])}</strong>{layer.scopeId ? ` (${layer.scopeId})` : ""}:{" "}
                {setting.type === "secret"
                  ? (layer.set ? t("admin.secretSet") : t("admin.secretNotSet"))
                  : layer.layer === "default" && followsLanguage({ source: "default", locked: effective.locked }) ? t("admin.followsLanguage") : shown(setting, layer.value, locale, t)}
                {layer.lock ? ` · ${t("admin.access.locked")} (${layer.lock})` : ""}
              </li>
            ))}
          </ol>}
        </div>}
        {showOrder && groupId && !setting.floor && allGroups && groupsById && <ExceptionOrderEditor
          settingKey={setting.key} workspace={workspace} groups={allGroups} groupsById={groupsById} onSaved={onSaved}/>}
        {history && (history.length ? <ol>{history.map((change) => <li key={change.version}>
          {t("admin.settingVersion", { version: change.version })} · {change.value === undefined ? t("admin.inherit") : display(change.value)}
          {change.lock && <span> · {change.lock}</span>}
        </li>)}</ol> : <p>{t("admin.noGroupHistory")}</p>)}
      </>}
      {reviewServices && <ImpactDialog title={t("admin.review.title", { name })} busy={busy} action={t("admin.save")}
        onCancel={() => setReviewServices(false)} onConfirm={() => { setReviewServices(false); void save(draft()); }}>
        <p>{display(effective.value)} → {display(listItems(text))}</p>
        <p>{t("admin.review.jobs")}</p>
      </ImpactDialog>}
      {editing && <form className="ad-edit" onSubmit={submit} onKeyDown={event => {
        if (event.key === "Escape" && !event.defaultPrevented && !event.nativeEvent.isComposing && !busy) {
          event.stopPropagation();
          cancel();
        }
      }}>
        {pending && failed && <div className="ad-error" role="alert">
          {t("admin.choicesFailed")} <button type="button" className="ad-text-button" onClick={retry}>{t("admin.reload")}</button>
        </div>}
        {pending && !failed && <LoadingBar label={t("admin.loading")}/>}
        {choices && <ChoiceList choices={choices} name={name} selected={listItems(text)} settingKey={setting.key} disabled={busy} onChange={changeText}/>}
        {!choices && !pending && <Field setting={setting} name={name} value={text} disabled={busy} onChange={changeText}/>}
        {missingLanguage && <p className="ad-error" role="alert">{t("admin.languageRequired")}</p>}
        {canLock && (!languages || own?.lock) && <label className="ad-lock-option">
          <Checkbox disabled={busy} checked={lock !== undefined} onChange={event => {
            setLock(event.target.checked ? own?.lock ?? "" : undefined);
            setPreview(undefined);
          }}/>
          <Lock size={16}/>{t(personalDefault ? "admin.assistant.lock" : "admin.lockSetting")}
        </label>}
        {lock !== undefined && <label className="ad-hint">{t("admin.settingLockReason")}
          <TextField required className="ad-input" disabled={busy} value={lock} placeholder={t("admin.lockReasonHelp")}
            onChange={event => { setLock(event.target.value); setPreview(undefined); }}/>
        </label>}
        {setting.type === "secret" && <p className="ad-hint">{t("admin.secretHint")}</p>}
        {preview?.impact && <div className="ad-hint" role="status">
          <strong>{t("admin.policyImpact", {
            changed: preview.impact.changed, count: preview.impact.evaluated, shown: preview.impact.sample.length,
          })}</strong>
          {preview.impact.sample.map(({ name, before, after }, i) => <div key={i}>
            {name} · {inEffect(before)} {before.locked?.reason} → {inEffect(after)} {after.locked?.reason}
          </div>)}
        </div>}
        {latest && <p role="status">{t("admin.identity.latest", { value: inEffect(latest) })}</p>}
        {!conflict && preview && <p role="status">{t("admin.previewValue", { value: inEffect(preview) })}</p>}
        <div className="ad-actions">
          {(departmentId || groupId || (workspace && canLock && setting.type !== "secret")) && <button type="button" className="ad-button" disabled={busy || invalid || conflict} onClick={() => void inspect("preview")}>{t("admin.previewGroupPolicy")}</button>}
          <button type="button" className="ad-button" disabled={busy} onClick={cancel}>{t("admin.cancel")}</button>
          <button type="submit" className="ad-button primary" disabled={busy || invalid || conflict || (!!onDraft && !modified)}>{t("admin.save")}</button>
        </div>
      </form>}
      {(error || stale) && <div className="ad-error" role="alert">
        {stale || error?.code === "conflict" ? t("admin.conflict") : error?.message}
        {(stale || error?.code === "conflict") && <button type="button" className="ad-button" onClick={onDraft ? cancel : onSaved}>{t("admin.reload")}</button>}
      </div>}
    </div>
  </section>;
}

function DeploymentLanguage() {
  const t = useT();
  const locale = useLocale();
  const [settings, setSettings] = useState<Setting[]>();
  const [failure, setFailure] = useState<string>();
  useEffect(() => {
    let current = true;
    void capability<Setting[]>("admin.setting.list", { scope: "deployment" }).then((answer) => {
      if (!current) return;
      setSettings(answer.filter(({ module }) => module === "localization"));
      setFailure(undefined);
    }).catch(() => { if (current) setFailure(t("admin.notAdministrator")); });
    return () => { current = false; };
  }, [locale]);
  return <>
    <a className="ad-button" href="#/admin/localization">{t("admin.organizationLanguages")}</a>
    <h1>{t("admin.deploymentLanguages")}</h1>
    {failure ? <p role="alert">{failure}</p> : settings
      ? <SettingsList settings={settings} onSaved={() => {}}/>
      : <LoadingBar label={t("admin.loading")}/>}
  </>;
}

function ConsoleShell({ app, search, navigation, page, children }: {
  app: AppPageProps["app"]; search?: { label: string; value: string; onChange: (value: string) => void };
  navigation: ReactNode; page: string; children: ReactNode;
}) {
  const t = useT();
  const phone = useFormFactor() === "mobile";
  const [open, setOpen] = useState(false);
  const [collapsed, setCollapsed] = useState(false);
  const main = useRef<HTMLElement>(null);
  const searching = !!search?.value.trim();
  useLayoutEffect(() => { main.current?.scrollTo(0, 0); }, [page, searching]);
  const button = useRef<HTMLButtonElement>(null);
  useEffect(() => { if (!phone) setOpen(false); }, [phone]);
  const close = () => { setOpen(false); button.current?.focus(); };
  const nav = navigation && <nav className="ad-nav" aria-label={t("admin.navigation")} onClick={(event) => {
    if (!(event.target as Element).closest("a[href]")) return;
    if (search?.value) search.onChange("");
    if (phone) close();
  }}><OrganizationSwitcher/>{navigation}</nav>;
  return <PageSurface
    mode="workspace"
    app={app}
    className="ph ad-shell"
    barLeading={nav && <button ref={button} type="button" className="ph-icon-button"
      aria-label={t("workspace.mainMenu")} title={t("workspace.mainMenu")} aria-haspopup={phone ? "dialog" : undefined}
      aria-expanded={phone ? open : !collapsed} onClick={() => phone ? setOpen(true) : setCollapsed(!collapsed)}><Menu size={24}/></button>}
    barSearch={search && <SurfaceSearchBox label={search.label} value={search.value} onChange={search.onChange}/>}
    sidebar={!phone && !collapsed ? nav : undefined}
    chrome={{ bodyClassName: "ad-body" }}
    overlays={phone && nav ? <div className="ad-drawer"><PhoneDrawer open={open} onClose={close}>{nav}</PhoneDrawer></div> : undefined}
  >
    <main ref={main} className="ad-main">
      <Suspense fallback={<LoadingBar label={t("admin.loading")}/>}>{children}</Suspense>
    </main>
  </PageSurface>;
}

/** `grants` are the admin roles of a member who is not the organization's administrator; without them the console is whole. */
function PanelHeading({ page, panel }: { page: AdminPage; panel?: string }) {
  const t = useT();
  const bar = useRef<HTMLDivElement>(null);
  const { panels } = page;
  const selected = panels?.items.find(item => item.id === panel);
  useEffect(() => {
    const node = bar.current;
    if (!node) return;
    const reveal = () => node.querySelector('[aria-selected="true"]')?.scrollIntoView({ block: "nearest", inline: "nearest" });
    const observer = new ResizeObserver(reveal);
    observer.observe(node);
    return () => observer.disconnect();
  }, [panel]);
  if (!panels || !selected) return null;
  return <>
    <h1>{t(panels.title)}</h1>
    <div ref={bar} className="ad-panel-tabs">
      <Tabs aria-label={t(panels.title)} value={selected.id}
        items={panels.items.map(item => ({ value: item.id, label: t(item.label) }))}
        onValueChange={id => { location.hash = `#/admin/p/${page.id}/${id}`; }}/>
    </div>
    <p className="ad-lead">{t(selected.help)}</p>
  </>;
}

function currentPanel(page: AdminPage | undefined, route: string) {
  const items = page?.panels?.items;
  return items?.find(item => item.id === route.split("?")[0])?.id ?? items?.[0]?.id;
}

function ConfigurationSummary({ settings }: { settings: Setting[] }) {
  const t = useT();
  const upload = settings.find(setting => setting.key === "files.maxUploadMegabytes")?.effective.value;
  const review = settings.find(setting => setting.key === "features.worktree.enabled")?.effective.value;
  const configured = settings.filter(setting => setting.effective.source === "organization").length;
  const locked = settings.filter(setting => setting.effective.locked).length;
  if (!settings.length) return null;
  return <div className="ad-setup-options ad-summary">
    <div><span>{t("admin.summary.organization")}</span><strong>{t("admin.settingCount", { count: configured })}</strong></div>
    <div><span>{t("admin.summary.locked")}</span><strong>{t("admin.settingCount", { count: locked })}</strong></div>
    {typeof upload === "number" && <a href="#/admin/files"><span>{t("admin.summary.upload")}</span>
      <strong>{t("admin.summary.megabytes", { size: upload })}</strong></a>}
    {typeof review === "boolean" && <a href="#/admin/features"><span>{t("admin.summary.review")}</span>
      <strong>{t(review ? "admin.on" : "admin.off")}</strong></a>}
  </div>;
}

const employeePages = ["members", "cadence", "pending"];

function EmployeeTabs({ value, settings }: { value: string; settings: boolean }) {
  const t = useT();
  const items = settings ? ["settings", ...employeePages] : employeePages;
  const bar = useRef<HTMLDivElement>(null);
  useEffect(() => {
    bar.current?.querySelector('[aria-selected="true"]')?.scrollIntoView({ block: "nearest", inline: "nearest" });
  }, [value, settings]);
  return <div className="ad-panel-tabs" ref={bar}>
    <Tabs aria-label={t("admin.assistant.title")} value={value}
      items={items.map(id => ({ value: id, label: t(`admin.assistant.${id}`) }))}
      onValueChange={id => { location.hash = id === "settings" ? "#/admin/copilot" : `#/admin/p/copilot.agents/${id}`; }}/>
  </div>;
}

/** The settings below control how the assistant behaves. Opening it follows the same checks as the header. */
function AssistantStatus({ offers, canSetUp }: { offers: (href: string) => boolean; canSetUp: boolean }) {
  const t = useT();
  const who = useSession();
  const ready = useAssistantAvailable();
  if (!who) return null;
  const models = "#/admin/p/models.ai";
  const suites = "#/admin/p/workspace.featureSuites";
  const setup = canSetUp && offers(models);
  const connect = who.principal?.scopes.includes("admin") && offers(models);
  if (who.servicesOff?.includes("copilot")) return <p className="ad-lead">{t("admin.assistant.serviceOff")}</p>;
  if (!who.modelsConfigured) return <div className="ad-actions">
    <span className="ad-message">{t(connect ? "admin.assistant.connect" : "admin.assistant.askDeployment")}</span>
    {connect && <a className="ad-button primary" href={models + "/connections"}>{t("admin.noModelPage.action")}</a>}
  </div>;
  if (!isSuiteEnabled(who, FEATURE_SUITES.aiAssistant)) return <div className="ad-actions">
    <span className="ad-message">{t("admin.assistant.suiteOff")}</span>
    {offers(suites) && <a className="ad-button primary" href={suites}>{t("admin.disabledSuitePage.action")}</a>}
  </div>;
  return <div className="ad-actions">
    <span className="ad-message" role="status">{t(ready ? "admin.assistant.ready" : setup ? "admin.assistant.check" : "admin.assistant.askAdmin")}</span>
    {ready ? <button type="button" className="ad-button primary" onClick={() => ensurePanelOpen("copilot")}>
      <AgentEntryMark size={16}/>{t("admin.assistant.open")}
    </button> : setup && <a className="ad-button primary" href={models + "/features/setup/copilot.assistant"}>{t("admin.assistant.setup")}</a>}
    {ready && <a className="ad-button" href="#/agent/profile">{t("admin.assistant.mine")}</a>}
  </div>;
}

function OrganizationConsole({ app, route, files, grants }: AppPageProps & { grants?: AdminGrants }) {
  const t = useT();
  const locale = useLocale();
  const [settingsRevision, setSettingsRevision] = useState(0);
  const [ontologyRevision, setOntologyRevision] = useState(0);
  const [ontologyExternalRevision, setOntologyExternalRevision] = useState(0);
  const [ontologyFocus, setOntologyFocus] = useState<OntologyFocusRequest>();
  const [settings, setSettings] = useState<Setting[]>();
  const [forbiddenSettings, setForbiddenSettings] = useState(false);
  const [focusedSetting, setFocusedSetting] = useState<Setting>();
  const [failure, setFailure] = useState<string>();
  const [query, setQuery] = useState("");
  const routePath = route.split("?")[0];
  const module = routePath.split("/")[2] ?? "";
  const deploymentLanguages = module === "localization" && routePath.split("/")[3] === "deployment";
  useEffect(() => { setFocusedSetting(undefined); }, [route]);

  const assigned = Boolean(grants);
  const pageMemory = useMemo(() => new Map<symbol, unknown>(), []);
  const identityMemory = useMemo<IdentityMemory>(() => ({ query: "", group: "", drafts: new Map() }), []);
  const settingsRequest = useRef(0);
  const load = useCallback(() => {
    const request = ++settingsRequest.current;
    capability<Setting[]>("admin.setting.list", { scope: "organization" })
      .then((answer) => {
        if (request !== settingsRequest.current) return;
        setSettings(answer); setForbiddenSettings(false); setFailure(undefined);
      })
      .catch((error: unknown) => {
        if (request !== settingsRequest.current) return;
        const isForbidden = error instanceof Refusal && error.code === "forbidden";
        setForbiddenSettings(isForbidden);
        // A role such as Audit reader has pages and no settings.
        if (isForbidden && assigned) { setSettings([]); setFailure(undefined); return; }
        setFailure(error instanceof Refusal && (error.code === "forbidden" || error.code === "unauthenticated")
          ? t("admin.notAdministrator") : error instanceof Refusal && error.code === "internal" ? t("admin.noServer") : errorText(error));
      });
  }, [assigned, t]);
  useEffect(load, [load]);
  const lastModule = useRef(module);
  useEffect(() => {
    if (module === "identity" && lastModule.current !== module && identityMemory.drafts.size) load();
    lastModule.current = module;
  }, [module, load, identityMemory]);

  const delegatedIndexing = holdsPrivilege(grants, adminPrivilegeIds.adminIndexingManage);
  const displayByModule = useMemo(() => {
    const map = new Map<string, ServiceDisplay>();
    for (const setting of settings ?? []) {
      if (setting.moduleDisplay && !map.has(setting.module)) map.set(setting.module, setting.moduleDisplay);
    }
    return map;
  }, [settings]);
  const moduleName = useCallback((id: string) => {
    if (id === "identity") return t("admin.identity.title");
    if (id === "knowledge" && delegatedIndexing && !displayByModule.has(id)) return t("admin.indexing.title");
    if (id === "copilot") return t("admin.assistant.title");
    if (id === "nextcloud") return t("admin.externalDrives");
    return moduleLabel(id, displayByModule.get(id), locale);
  }, [displayByModule, locale, t, delegatedIndexing]);

  const settingGroup = useSettingGroup(settings);

  const who = useSession();
  const projectsEnabled = isSuiteEnabled(who, FEATURE_SUITES.projectsCore);
  const modules = useMemo(() => {
    // A suite-hidden settings page must not reappear as an automatic module link.
    const ids = [...new Set((settings ?? []).map((setting) => settingGroup(setting.module)))]
      .filter((id) => id !== "projects" || projectsEnabled);
    // Index controls are a separate grant and need no organization settings.
    if (delegatedIndexing && !ids.includes("knowledge")) ids.push("knowledge");
    return ids.sort((left, right) => moduleName(left).localeCompare(moduleName(right), locale));
  }, [settings, locale, moduleName, settingGroup, projectsEnabled, delegatedIndexing]);
  // A page for the deployment's administrators is not offered to an organization's; pages requiring a model are hidden when none is configured.
  const principal = who?.principal;
  const deployment = Boolean(principal?.scopes.includes("admin"));
  const modelsConfigured = Boolean(who?.modelsConfigured);
  const mayOpen = useCallback(
    (entry: AdminPage) => grants ? mayOpenAdminPage(entry, grants) : deployment || !entry.deployment,
    [grants, deployment],
  );
  const contributedPages = useMemo(
    () => adminPages().filter((entry) => mayOpen(entry) && (!entry.requiresModel || modelsConfigured) && (!entry.requiresSuite || isSuiteEnabled(who, entry.requiresSuite))),
    [mayOpen, modelsConfigured, who],
  );
  const pages = useMemo(() => entries(contributedPages, modules.map((id) => ({ module: id, name: displayByModule.get(id)?.name ?? (id ? id[0].toUpperCase() + id.slice(1) : "") })),
    grants && { overview: holdsPrivilege(grants, adminPrivilegeIds.workspaceServicesManage) }), [modules, contributedPages, displayByModule, grants]);
  const words = query.trim().toLocaleLowerCase(locale);
  const minuteFallbacks = new Set(settings?.flatMap(setting => setting.repeatInterval ? [setting.repeatInterval.fallbackMinutes] : []));
  const searchSettings = [...Object.values(searchBackendSettings), ...Object.values(knowledgeOcrSettings)];
  const organizationSearchSettings = [searchBackendSettings.enabled, knowledgeOcrSettings.mode, knowledgeOcrSettings.tier, knowledgeOcrSettings.maxMiB];
  const selected = settings?.find(setting => setting.key === knowledgeOcrSettings.mode);
  const legacy = settings?.find(setting => setting.key === knowledgeOcrSettings.enabled);
  const ocrMode = selected ? knowledgeOcrMode(selected.effective, selected.own?.version ?? 0, legacy?.effective.value === true) : "off";
  const remoteSettings = [knowledgeOcrSettings.address, knowledgeOcrSettings.region, knowledgeOcrSettings.credential];
  const ocrFields = [knowledgeOcrSettings.mode, knowledgeOcrSettings.tier, ...remoteSettings];
  const searchVersion = settings?.filter(setting => searchSettings.includes(setting.key)).map(setting => setting.own?.version).join(",");
  const searchable = (settings ?? []).filter(({ key, module }) => {
    if (module === "projects" && !projectsEnabled) return false;
    if (key === knowledgeOcrSettings.enabled) return false;
    if (key === knowledgeOcrSettings.tier && ocrMode !== "local") return false;
    if (remoteSettings.includes(key)) return deployment && ocrMode === "remote";
    return deployment || organizationSearchSettings.includes(key) || !searchSettings.includes(key);
  }).map(setting => setting === selected && ocrMode !== setting.effective.value && legacy
    ? { ...setting, effective: { ...setting.effective, value: ocrMode, source: legacy.effective.source } } : setting);
  const listed = searchable.filter(setting => settingGroup(setting.module) === settingGroup(module) && !minuteFallbacks.has(setting.key));
  const results = words ? searchable.filter(setting => matchesSetting(setting, locale, words)) : [];
  // `#/admin/p/<id>` is a page of the console's own or a module's; `#/admin/<module>` a module's settings.
  const rawPageId = module === "p" ? routePath.split("/")[3] ?? "" : module === "projects" ? settingsPageOf(module) : "";
  const pageId = rawPageId === legacyChatOverviewPageId ? settingsPageOf("chat") : rawPageId;
  const routeDeptId = pageId === departmentPageId ? departmentFromRoute(routePath) : undefined;
  const canEditPolicies = !grants || editsDepartmentPolicies(grants);
  const policyPage = Boolean(routeDeptId && canEditPolicies && routePath.endsWith("/policies"));
  const routeGroupId = pageId === groupPageId ? groupFromRoute(routePath) : undefined;
  useEffect(() => provideAdminSurface({
    app: "admin",
    page: pageId || module || "home",
    ...(focusedSetting ? {
      selectedSettingKey: focusedSetting.key,
      settingSource: focusedSetting.effective.source,
      settingLocked: Boolean(focusedSetting.effective.locked),
    } : {}),
    ...(routeDeptId ? { selectedDepartmentId: routeDeptId } : {}),
    ...(routeGroupId ? { selectedGroupId: routeGroupId } : {}),
  }, `#${route}`, "section"), [pageId, module, route, focusedSetting, routeDeptId, routeGroupId]);
  const page = pageId ? pages.find((entry) => entry.id === pageId) : undefined;
  const contributed = pageId ? contributedPages.find((entry) => entry.id === pageId) : undefined;
  const hiddenByNoModel = pageId && !contributed
    ? adminPages().find((entry) => entry.id === pageId && entry.requiresModel && !modelsConfigured && mayOpen(entry))
    : undefined;
  const hiddenBySuite = pageId && !contributed && !hiddenByNoModel
    ? adminPages().find((entry) => entry.id === pageId && entry.requiresSuite && !isSuiteEnabled(who, entry.requiresSuite) && mayOpen(entry))
    : undefined;
  const employeePage = page?.href === "#/admin/p/copilot.agents" && employeePages.find(id => id === routePath.split("/")[4]);
  const employeeSettings = pages.find(entry => entry.href === "#/admin/copilot");
  const current = (employeePage && employeeSettings)
    || (routePath === "/admin/p/identity.sharedagents" && pages.find(entry => entry.href === "#/admin/p/copilot.agents"))
    || (module === "models" && pages.find(entry => entry.href === "#/admin/p/models.ai"))
    || page || pages.find(entry => entry.href === `#/admin/${settingGroup(module)}`);
  const name = (entry: (typeof pages)[number]) => {
    if (entry.href === "#/admin/p/contacts.external") return t("admin.nav.sharedContacts");
    return entry.href.startsWith("#/admin/p/") ? entryName(entry) : moduleName(entry.href.split("/")[2]);
  };

  const routeQuery = route.includes("?") ? route.slice(route.indexOf("?")) : "";
  const advanced = new URLSearchParams(routeQuery).get("advanced") === "1";
  function toggleAdvanced() {
    const params = new URLSearchParams(routeQuery);
    if (advanced) params.delete("advanced");
    else params.set("advanced", "1");
    location.hash = "#" + routePath + (params.size ? "?" + params.toString() : "");
  }
  const pageSubpath = routePath.split("/").slice(4).join("/");
  const pageRoute = pageSubpath + routeQuery;
  const panel = currentPanel(contributed, pageRoute);
  const full = contributed?.fullPage?.(pageSubpath);
  if (contributed && full) {
    const back = `#/admin/p/${contributed.id}${full.backRoute ? "/" + full.backRoute : ""}`;
    return <div className="ph ad-shell ad-full-page">
      <header className="ad-task-bar"><a href={back} aria-label={t("workspace.back")}><ArrowLeft size={24}/></a>{t(full.title)}</header>
      <main><contributed.Page route={pageRoute} delegatedScopes={grants?.scopes} roleAssignments={grants?.roleAssignments}/></main>
    </div>;
  }

  const matches = words ? pages.filter(entry => name(entry).toLocaleLowerCase(locale).includes(words)
    || (entry.href === "#/admin/identity" && moduleLabel("identity", displayByModule.get("identity"), locale).toLocaleLowerCase(locale).includes(words))
    || (entry.href === "#/admin/knowledge" && t("admin.indexing.title").toLocaleLowerCase(locale).includes(words))) : [];
  const navigation = <Navigation key={current?.id} pages={pages} name={name} current={words ? undefined : current} home={!module && !words}/>;
  const offers = (href: string) => contributedPages.some((entry) => `#/admin/p/${entry.id}` === href);
  const formModule = contributed && settingsModuleOf(contributed);
  const fields = formModule && contributed ? settings?.filter(setting => settingGroup(setting.module) === formModule
    && !contributed.managedSettings?.includes(setting.key) && !minuteFallbacks.has(setting.key)) : undefined;
  const moduleSettings = contributed && fields?.length ? <SettingsList key={contributed.id} panel={panel} panelOf={contributed.panels?.setting}
    provider={new URLSearchParams(routeQuery).get("provider")}
    picker={contributed.panels?.items.find(item => item.id === panel)?.picker}
    settings={fields}
    onSaved={() => { setSettingsRevision(value => value + 1); load(); }} workspace={principal?.workspace?.id} page={contributed.id} onSelect={setFocusedSetting}/> : undefined;
  const nonAdminKnowledgeReview = module === "knowledge" && !words && !pageId && Boolean(principal?.workspace)
    && !delegatedIndexing && (settings ? assigned && !listed.length : forbiddenSettings);
  return <ConsoleShell app={app} page={routePath} search={{ label: t("admin.searchSettings"), value: query, onChange: setQuery }} navigation={navigation}>
    {failure && (!pageId || words) && !nonAdminKnowledgeReview && <p className="ad-message" role="alert">{failure}</p>}
    {!failure && !settings && (!pageId || words) && <LoadingBar label={t("admin.loading")}/>}
    {nonAdminKnowledgeReview && principal?.workspace && <>
      <h1>{moduleName(module)}</h1>
      <KnowledgeConflicts workspace={principal.workspace.id}/>
    </>}
    {!module && !words && settings && <>
      <h1>{t("admin.welcome")}</h1>
      <p className="ad-lead">{t("admin.lead")}</p>
      <ConfigurationSummary settings={searchable}/>
      {offers(alertsPage) && <IncidentsSummary/>}
      {/* The set-up pages are the organization's administrators' own. */}
      {!grants && <SetupList/>}
      <div className="ad-cards">
        {adminSections.filter((section) => pages.some((entry) => entry.section === section)).map((section) => <SectionCard key={section} section={section} name={name}
          pages={pages.filter((entry) => entry.section === section)}
          count={(id) => settings.filter((setting) => settingGroup(setting.module) === id).length}/>)}
      </div>
    </>}
    <AdminPageMemory.Provider value={pageMemory}>
    <NoticeDraftProvider><Activity mode={words ? "hidden" : "visible"}>
      {employeePage && <><h1>{t("admin.assistant.title")}</h1><EmployeeTabs value={employeePage} settings={!!employeeSettings}/></>}
      {pageId && !policyPage && (contributed ? <><PanelHeading page={contributed} panel={panel}/><contributed.Page route={pageRoute} panel={panel} settings={contributed.settingsInPage ? moduleSettings : undefined} settingsRevision={settingsRevision} delegatedScopes={grants?.scopes} roleAssignments={grants?.roleAssignments}/></>
        : hiddenByNoModel ? <section className="ad-section" data-testid="admin-no-model-page">
            <h1>{entryName({ id: hiddenByNoModel.id, name: hiddenByNoModel.name, messages: hiddenByNoModel.messages })}</h1>
            <p className="ad-message" role="status">{t("admin.noModelPage.body")}</p>
            {offers("#/admin/p/models.ai") && <p><a className="ad-button primary" href="#/admin/p/models.ai/connections">{t("admin.noModelPage.action")}</a></p>}
          </section>
        : hiddenBySuite ? <section className="ad-section" data-testid="admin-disabled-suite-page">
            <h1>{entryName({ id: hiddenBySuite.id, name: hiddenBySuite.name, messages: hiddenBySuite.messages })}</h1>
            <p className="ad-message" role="status">{t("admin.disabledSuitePage.body", { suite: hiddenBySuite.requiresSuite ?? "" })}</p>
            {offers("#/admin/p/workspace.featureSuites") && <p><a className="ad-button primary" href="#/admin/p/workspace.featureSuites">{t("admin.disabledSuitePage.action")}</a></p>}
          </section>
        : page && pageId === overview.id ? <Overview/>
        : page ? <Planned entry={page}/>
        : grants ? <p role="alert">{t("admin.noGroupAccess")}</p>
        : <p className="ad-message">{t("admin.noPage")}</p>)}
      {/* A module's own settings page: what it contributes, then its settings as the console draws any module's. */}
      {!contributed?.settingsInPage && moduleSettings}
      {pageId === groupPageId && groupFromRoute(route) && (!grants || holdsPrivilege(grants, adminPrivilegeIds.adminSettingsManage, adminPrivilegeIds.settingsDepartment)) && <GroupPolicy key={route} groupId={groupFromRoute(route)!} workspace={principal?.workspace?.id}/>}
      {routeDeptId && canEditPolicies && <DepartmentPolicy key={routeDeptId} departmentId={routeDeptId} workspace={principal?.workspace?.id} standalone={policyPage}/>}
      {deploymentLanguages && <DeploymentLanguage/>}
      {settings && !nonAdminKnowledgeReview && !pageId && !deploymentLanguages && module && <>
        <h1>{moduleName(module)}</h1>
        {module === "copilot" && listed.length > 0 && <>
          {offers("#/admin/p/copilot.agents") && <EmployeeTabs value="settings" settings/>}
          <div className="ad-ai-status">
            <p>{t("admin.assistant.scope")}</p>
            <AssistantStatus offers={offers} canSetUp={deployment || !grants || [
              adminPrivilegeIds.modelsConnectionsManage, adminPrivilegeIds.modelsBudgetManage, adminPrivilegeIds.modelsFeaturesManage,
            ].every(privilege => holdsPrivilege(grants, privilege))}/>
          </div>
        </>}
        {module === "localization" && <>
          <p className="ad-lead">{t("admin.preferencesLead")}</p>
          <div className="ad-actions">
            <a className="ad-button" href="#/settings">{t("admin.myPreferences")}</a>
            {deployment && <a className="ad-button" href="#/admin/localization/deployment">{t("admin.deploymentLanguages")}</a>}
          </div>
        </>}
        {module === "knowledge" && principal?.workspace && <div key={principal.workspace.id}>
          {(delegatedIndexing || (!grants && listed.length > 0)) && <Indexing workspace={principal.workspace.id} files={files} standalone={delegatedIndexing && !displayByModule.has(module)}/>}
          {listed.length > 0 && !grants && <>
            <button type="button" className="ad-button" aria-expanded={advanced} onClick={toggleAdvanced}>{t("admin.indexing.advanced")}</button>
            {advanced && <>
              <nav className="ad-knowledge-jump" aria-label={t("admin.mappings.jump")}>
                <button type="button" className="ad-button" onClick={() => document.getElementById("knowledge-ontology")?.focus()}>
                  <Layers size={18}/>{t("admin.ontology.title")}
                </button>
                <button type="button" className="ad-button" onClick={() => document.getElementById("ontology-mappings")?.focus()}>
                  <Pencil size={18}/>{t("admin.mappings.edit")}
                </button>
              </nav>
              <SearchBackend key={searchVersion} deployment={deployment} mode={ocrMode}>
                {ocrFields.flatMap(key => listed.filter(setting => setting.key === key))
                  .map(setting => <SettingRow key={setting.key + ":" + setting.own?.version} setting={setting} onSaved={load}
                    workspace={principal.workspace?.id} page={module} onSelect={setFocusedSetting}/>)}
              </SearchBackend>
              <Ontology
                workspace={principal.workspace.id}
                revision={ontologyRevision}
                onOpenMapping={(termId, kind, createFromSource) => setOntologyFocus((prev) => ({ termId, kind, ...(createFromSource ? { createFromSource } : {}), seq: (prev?.seq ?? 0) + 1 }))}
                onDraftCreated={(rev) => { setOntologyRevision(rev); setOntologyExternalRevision(rev); }}
              />
              <OntologyMappings
                workspace={principal.workspace.id}
                onPublished={setOntologyRevision}
                suggestions={settings.some(setting => setting.key === ontologySuggestionSetting && setting.effective.value === true)}
                focusRequest={ontologyFocus}
                externalRevision={ontologyExternalRevision}
              />
            </>}
          </>}
          <KnowledgeConflicts workspace={principal.workspace.id}/>
        </div>}
        {module === "nextcloud" && <p className="ad-lead">{t("admin.nextcloudHelp")}</p>}
        {module === "features" && offers("#/admin/p/copilot.agents") && <p className="ad-lead">
          <a className="ad-link" href="#/admin/p/copilot.agents/pending">{t("admin.pendingPolicy")}</a>
        </p>}
        {module === "workspace" && <p className="ad-lead">{t("admin.serverLead")}</p>}
        {module === "identity" ? <IdentitySettings settings={listed} memory={identityMemory} appAccess={contributedPages.find(entry => entry.id === "security.apps")}
          onSaved={load} workspace={principal?.workspace?.id} page={module} onSelect={setFocusedSetting}/>
          : <SettingsList key={module} settings={listed.filter(({ key }) => module !== "knowledge" || grants || (!ocrFields.includes(key) && (advanced || !searchSettings.includes(key))))}
          onSaved={load} workspace={principal?.workspace?.id} page={module} onSelect={setFocusedSetting}/>}
        {!listed.length && !(module === "knowledge" && delegatedIndexing) && <p className="ad-message">{t("admin.noSettings")}</p>}
      </>}
    </Activity></NoticeDraftProvider>
    </AdminPageMemory.Provider>
    {settings && words && <>
      <h1>{t("admin.searchResults")}</h1>
      {matches.length > 0 && <ul className="ad-page-results">
        {matches.map((entry) => <li key={entry.id}><a href={entry.href} onClick={() => setQuery("")}>
          <span>{sectionName(entry.section)}</span>{name(entry)}<ChevronRight size={18}/>
        </a></li>)}
      </ul>}
      {results.map(setting => <SettingRow key={`${setting.key}:${setting.own?.version ?? 0}`}
        setting={setting} context={moduleName(settingGroup(setting.module))} onSaved={load} workspace={principal?.workspace?.id}
        page={module || "settings"} onSelect={setFocusedSetting}/>)}
      {!results.length && !matches.length && <p className="ad-message" role="status">{t("admin.noSettings")}</p>}
    </>}
  </ConsoleShell>;
}

const groupPath = "/admin/p/organization.groups";
const groupPageId = groupPath.slice("/admin/p/".length);
const departmentPath = "/admin/p/organization.units";
const departmentPageId = departmentPath.slice("/admin/p/".length);
const orgChartPath = "/admin/p/organization.orgchart";
const orgChartPageId = orgChartPath.slice("/admin/p/".length);
const legacyChatOverviewPath = "/admin/p/chat.overview";
const legacyChatOverviewPageId = legacyChatOverviewPath.slice("/admin/p/".length);
const auditPageId = "console.audit";
const alertsPage = "#/admin/p/console.alerts";

function segmentAfter(route: string, prefix: string) {
  if (!route.startsWith(prefix + "/")) return undefined;
  const encoded = route.slice(prefix.length + 1);
  if (!encoded || encoded.includes("/")) return undefined;
  try { return decodeURIComponent(encoded); } catch { return undefined; }
}

const groupFromRoute = (route: string) => segmentAfter(route, groupPath);
const departmentFromRoute = (route: string) => segmentAfter(route.replace(/\/policies$/, ""), departmentPath);

function DepartmentPolicy({ departmentId, workspace, standalone }: { departmentId: string; workspace?: string; standalone?: boolean }) {
  const t = useT();
  const locale = useLocale();
  const [settings, setSettings] = useState<Setting[]>();
  const [departments, setDepartments] = useState<Department[]>([]);
  const [error, setError] = useState("");
  const [revision, setRevision] = useState(0);
  useEffect(() => {
    let current = true;
    void Promise.all([
      capability<Setting[]>("admin.setting.list", { scope: "department", departmentId }),
      capability<{ departments: Department[] }>(departmentCapabilities.list.id, { includeArchived: true }).catch(() => ({ departments: [] as Department[] })),
    ]).then(
      ([result, deptAnswer]) => {
        if (current) { setSettings(result); setDepartments(deptAnswer.departments); setError(""); }
      },
      (failure: unknown) => {
        if (current) { setSettings(undefined); setError(errorText(failure)); }
      },
    );
    return () => { current = false; };
  }, [departmentId, revision, locale]);

  const departmentsById = useMemo(
    () => new Map(departments.map((dept) => [dept.id, dept.displayPath ?? dept.name])),
    [departments],
  );

  const path = departmentsById.get(departmentId);
  return <section className={standalone ? "ad-section" : "ad-policy-section"} aria-label={t("admin.departmentPolicies")}>
    {standalone ? <>
      <a className="ad-text-button" href={`#${departmentPath}/${encodeURIComponent(departmentId)}`}>
        <ArrowLeft size={18}/>{t("admin.backToDepartment")}
      </a>
      <h1>{t("admin.departmentPolicies")}</h1>
      {path && <p className="ad-department-path">{path}</p>}
    </> : <h2>{t("admin.departmentPolicies")}</h2>}
    <p className="ad-lead">{t("admin.departmentPoliciesLead")}</p>
    {error && <p className="ad-error" role="alert">{error}</p>}
    {!error && !settings && <LoadingBar label={t("admin.loading")}/>}
    {settings && <SettingsList policy settings={settings} workspace={workspace} departmentId={departmentId} departmentsById={departmentsById}
      onSaved={() => setRevision((previous) => previous + 1)}/>}
  </section>;
}

function GroupPolicy({ groupId, workspace }: { groupId: string; workspace?: string }) {
  const t = useT();
  const locale = useLocale();
  const [settings, setSettings] = useState<Setting[]>();
  const [groups, setGroups] = useState<Group[]>([]);
  const [error, setError] = useState("");
  const [revision, setRevision] = useState(0);
  useEffect(() => {
    let current = true;
    void Promise.all([
      capability<Setting[]>("admin.setting.list", { scope: "group", groupId }),
      capability<Group[]>("organization.group.list", {}).catch(() => [] as Group[]),
    ]).then(
      ([result, allGroups]) => { if (current) { setSettings(result); setGroups(allGroups); setError(""); } },
      (failure: unknown) => { if (current) { setSettings(undefined); setError(errorText(failure)); } },
    );
    return () => { current = false; };
  }, [groupId, revision, locale]);

  const groupsById = useMemo(
    () => new Map(groups.map((group) => [group.id, group.name])),
    [groups],
  );

  return <section className="ad-policy-section" aria-label={t("admin.groupPolicies")}>
    <h2>{t("admin.groupPolicies")}</h2>
    <p className="ad-lead">{t("admin.groupPoliciesLead")}</p>
    {error && <p className="ad-error" role="alert">{error}</p>}
    {!error && !settings && <LoadingBar label={t("admin.loading")}/>}
    {settings && <SettingsList policy settings={settings} workspace={workspace} groupId={groupId} groupsById={groupsById} allGroups={groups}
      onSaved={() => setRevision((previous) => previous + 1)}/>}
  </section>;
}

/** Department policies are opened by the whole of a department's settings, or by one app's privilege over it. */
const editsDepartmentPolicies = (grants: AdminGrants) => holdsPrivilegeSomewhere(grants,
  adminPrivilegeIds.settingsDepartment, adminPrivilegeIds.chatPolicyManage, adminPrivilegeIds.adminSettingsManage);

/** The console of someone who administers departments and not the organization: the pages their departments need. */
function DelegatedConsole({ app, route, identity, workspace, grants }: AppPageProps & { identity?: string; workspace?: string; grants?: AdminGrants }) {
  const t = useT();
  const who = useSession();
  const normalized = route.split("?")[0].replace(/\/$/, "");
  const routeQuery = route.includes("?") ? route.slice(route.indexOf("?")) : "";
  const isKnowledgeConflictsRoute = normalized === "/admin/knowledge" && Boolean(identity && workspace);
  const pageId = normalized.startsWith("/admin/p/") ? normalized.split("/")[3] ?? "" : "";
  const pageRoute = (normalized.startsWith("/admin/p/") ? normalized.split("/").slice(4).join("/") : "") + routeQuery;

  const reached = grants ? adminPages().filter((page) => mayOpenAdminPage(page, grants)).sort((left, right) => left.order - right.order) : [];
  const enabled = (page: AdminPage) => (!page.requiresModel || Boolean(who?.modelsConfigured)) && (!page.requiresSuite || isSuiteEnabled(who, page.requiresSuite));
  const available = reached.filter(enabled);
  const offered = available.filter(page => !page.unlisted);
  const managesDepartments = Boolean(grants && (grants.scopes.length || editsDepartmentPolicies(grants)
    || holdsPrivilegeSomewhere(grants, adminPrivilegeIds.departmentsManage, adminPrivilegeIds.peopleManage)));
  const defaultPage = managesDepartments ? undefined
    : offered.find((page) => page.id === auditPageId) ?? offered.find((page) => page.privileges !== "any");
  const activePageId = pageId || defaultPage?.id || departmentPageId;
  const active = available.find((page) => page.id === activePageId);
  const hiddenBySuite = active ? undefined : reached.find((page) => page.id === activePageId && page.requiresSuite && !isSuiteEnabled(who, page.requiresSuite));
  const selectedDeptId = activePageId === departmentPageId ? departmentFromRoute(normalized) : undefined;
  const policyPage = Boolean(selectedDeptId && grants && editsDepartmentPolicies(grants) && normalized.endsWith("/policies"));

  useEffect(() => provideAdminSurface({
    app: "admin",
    page: activePageId || "home",
    ...(selectedDeptId ? { selectedDepartmentId: selectedDeptId } : {}),
  }, `#${route}`, "section"), [activePageId, selectedDeptId, route]);

  const navigation = offered.length > 0 && adminSections.map((section) => {
    const pages = offered.filter((page) => page.section === section);
    return pages.length > 0 && <NavigationSection key={section} section={section}>
      {pages.map((page) => <a key={page.id} href={`#/admin/p/${page.id}`} aria-current={activePageId === page.id ? "page" : undefined}>{entryName(page)}</a>)}
    </NavigationSection>;
  });

  return <ConsoleShell app={app} page={activePageId} navigation={navigation}>
    {isKnowledgeConflictsRoute && workspace ? <>
      <h1>{t("admin.conflicts.title")}</h1>
      <KnowledgeConflicts workspace={workspace}/>
    </> : identity && !grants ? <LoadingBar label={t("admin.loading")}/>
      : hiddenBySuite ? <section className="ad-section" data-testid="admin-disabled-suite-page">
          <h1>{entryName(hiddenBySuite)}</h1>
          <p className="ad-message" role="status">{t("admin.disabledSuitePage.body", { suite: hiddenBySuite.requiresSuite ?? "" })}</p>
        </section>
      : !grants || !active ? <p role="alert">{t("admin.noGroupAccess")}</p>
      : <>
          {!policyPage && <>
            <PanelHeading page={active} panel={currentPanel(active, pageRoute)}/>
            <active.Page route={pageRoute} panel={currentPanel(active, pageRoute)} delegatedScopes={grants.scopes} roleAssignments={grants.roleAssignments}/>
          </>}
          {selectedDeptId && editsDepartmentPolicies(grants)
            && <DepartmentPolicy key={selectedDeptId} departmentId={selectedDeptId} workspace={workspace} standalone={policyPage}/>}
        </>}
  </ConsoleShell>;
}

/** The console of a member who was given admin roles or departments to administer, or of one who was given nothing. */
function AssignedConsole({ identity, workspace, ...props }: AppPageProps & { identity?: string; workspace?: string }) {
  const read = useDelegatedAdminScopes(identity, props.route);
  // The grants are read again at each address. The whole console stays as it is meanwhile, as it does for an administrator.
  const [known, setKnown] = useState<AdminGrants>();
  useEffect(() => { if (read) setKnown(read); }, [read]);
  const latest = read ?? known;
  const organization = latest && administersOrganization(latest) ? latest : undefined;
  // Drop the previous settings, search results and drafts before loading a different set of grants.
  const held = organization && JSON.stringify(organization.roleAssignments.map(entry => [entry.id, entry.version, entry.effectivePrivileges]));
  return <AdminGrantsContext.Provider value={organization ?? read}>
    {organization ? <OrganizationConsole key={held} {...props} grants={organization}/>
      : <DelegatedConsole {...props} identity={identity} workspace={workspace} grants={read}/>}
  </AdminGrantsContext.Provider>;
}

export default function Admin(props: AppPageProps) {
  const who = useSession();
  const t = useT();
  useEffect(() => { void refreshSession(); }, []);
  if (who === undefined) return <PageSurface mode="workspace" app={props.app} className="ph ad-shell"><LoadingBar label={t("admin.loading")}/></PageSurface>;
  const principal = who?.principal;
  if (!who || principal?.scopes.includes("admin") || administers(principal?.workspace?.role))
    return <OrganizationConsole key={sessionScope(who)} {...props}/>;
  const workspace = principal?.workspace;
  const identity = workspace?.role !== "guest" ? sessionScope(who) : undefined;
  return <AssignedConsole key={identity} {...props} identity={identity} workspace={workspace?.id}/>;
}
