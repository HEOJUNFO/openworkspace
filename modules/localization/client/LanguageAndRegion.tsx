import { startTransition, useActionState, useEffect, useMemo, useOptimistic, useRef, useState, type FormEvent, type ReactNode } from "react";
import { useModelsConfigured, useSession } from "@open-workspace/client-core/account";
import { appName, startPageApps, type AppPageProps } from "@open-workspace/client-core/apps";
import { callCapability, CapabilityRefusal } from "@open-workspace/client-core/capabilities";
import { DEFAULT_LEARNING_EMPLOYEE_NOTICE } from "@open-workspace/core/learning";
import { Button } from "@open-workspace/client-core/ui/Button";
import { Checkbox } from "@open-workspace/client-core/ui/Checkbox";
import { Dialog } from "@open-workspace/client-core/ui/Dialog";
import { useOfferedApps } from "@open-workspace/client-core/shell";
import { ProductBar } from "@open-workspace/client-core/home/bar";
import { localeNames, useLocale, useT } from "@open-workspace/client-core/i18n";
import { applyLocalization, browserFormatLocale, cancelLanguageChange, changeLanguage, deviceTimeZone, formatRegionChoices, refreshLocalization, useLanguageChange, useLocalizationPreferences } from "@open-workspace/client-core/localization";
import { LoadingBar } from "@open-workspace/client-core/ui/LoadingBar";
import { Snackbar } from "@open-workspace/client-core/ui/Snackbar";
import { SelectControl } from "@open-workspace/client-core/ui/Select";
import { localizationPreferencesCapabilities as capabilities, type LocalizationPreferencesView } from "@open-workspace/core/localization-settings";
import type { LearningEmployeeNotice, LearningErasureRecord } from "@open-workspace/core/learning";
import { formatMoney, formatters } from "@open-workspace/intl/format";
import { negotiate } from "@open-workspace/intl/negotiate";
import { FormatRegion, LanguageChooser } from "./PreferenceChoices";
import "./settings.css";

type Field = keyof LocalizationPreferencesView["preferences"];
type Values = { [K in Field]: LocalizationPreferencesView["preferences"][K]["value"] };
type Draft = { [K in Field]?: { value: Values[K]; expectedVersion: number } };
const sources = {
  default: "localization.source.default", file: "localization.source.deployment", environment: "localization.source.deployment",
  department: "localization.source.department", group: "localization.source.group", organization: "localization.source.organization", installation: "localization.source.installation", user: "localization.source.user", device: "localization.source.device",
} as const;
const labels = {
  uiLocale: "localization.language", formatLocale: "localization.formatRegion", timeZone: "localization.timeZone", followDevice: "localization.followDevice",
} as const;
const zones = () => ["UTC", ...Intl.supportedValuesOf("timeZone")];

interface StartPagePreferenceView {
  startPage: string;
  address: string;
  reason: string;
  organizationDefault: string;
  personalAllowed: boolean;
  personalChoice: string | null;
  companyHomeAvailable: boolean;
}

export default function LanguageAndRegion({ app }: AppPageProps) {
  const t = useT();
  const locale = useLocale();
  const who = useSession();
  const candidates = useMemo(() => who?.principal?.workspace ? startPageApps(who.servicesOff) : [], [who]);
  const startApps = useOfferedApps(candidates);
  const modelsConfigured = useModelsConfigured();
  const initial = useLocalizationPreferences();
  const [view, setView] = useState(initial);
  const [edits, setEdits] = useState<Draft>({});
  const [timeZones] = useState(zones);
  const [choosingLanguage, setChoosingLanguage] = useState(false);
  const languageChange = useLanguageChange();
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<{ code: string; message: string }>();
  const [notice, setNotice] = useState<{ section: "language" | "start" | "learning"; text: string }>();
  useEffect(() => {
    if (!notice) return;
    const timer = window.setTimeout(() => setNotice(undefined), 4000);
    return () => window.clearTimeout(timer);
  }, [notice]);
  const [startPage, setStartPage] = useState<StartPagePreferenceView>();
  const [choice, previewChoice] = useOptimistic(startPage?.personalChoice ?? "");
  const [learningNotice, setLearningNotice] = useState<LearningEmployeeNotice>();
  const [confirmErasure, setConfirmErasure] = useState(false);
  const [learningBusy, setLearningBusy] = useState(false);
  const [erasureResult, setErasureResult] = useState<LearningErasureRecord>();
  useEffect(() => {
    let active = true;
    void callCapability<StartPagePreferenceView>("workspace.startpage.get", {})
      .then((res) => { if (active) setStartPage(res); })
      .catch(() => undefined);
    return () => { active = false; };
  }, []);
  const startPageOptions = useMemo(() => {
    const list: { id: string; label: string }[] = [];
    if (startPage?.companyHomeAvailable) {
      list.push({ id: "company", label: t("localization.startPage.companyHome") });
    }
    for (const entry of startApps) {
      list.push({ id: entry.id, label: appName(entry, locale) });
    }
    return list;
  }, [startPage?.companyHomeAvailable, startApps, locale, t]);
  // Keep each confirmed value for rollback, but only report the last selection.
  const latestStartPage = useRef(0);
  const [, saveStartPage] = useActionState(async (_: void, { next, request }: { next: string; request: number }) => {
    try {
      const updated = await callCapability<StartPagePreferenceView>("workspace.startpage.set", {
        scope: "personal",
        target: next || null,
      });
      setStartPage(updated);
      if (request === latestStartPage.current) setNotice({ section: "start", text: t("localization.startPage.saved") });
    } catch (err) {
      if (request !== latestStartPage.current) return;
      setNotice(undefined);
      setError({ code: "internal", message: err instanceof Error ? err.message : String(err) });
    }
  }, undefined);
  function updateStartPage(next: string) {
    setNotice(undefined);
    setError(undefined);
    startTransition(() => {
      previewChoice(next);
      saveStartPage({ next, request: ++latestStartPage.current });
    });
  }
  useEffect(() => {
    if (!modelsConfigured) { setLearningNotice(undefined); return; }
    let active = true;
    void callCapability<LearningEmployeeNotice>("models.learning.notice.get", {})
      .then((res) => { if (active) setLearningNotice(res); })
      .catch(() => undefined);
    return () => { active = false; };
  }, [modelsConfigured]);
  async function updateLearningOptOut(patch: { structureOptOut?: boolean; contentOptOut?: boolean }) {
    const previous = learningNotice;
    if (learningNotice) {
      setLearningNotice({
        ...learningNotice,
        optOut: {
          ...learningNotice.optOut,
          ...(patch.structureOptOut !== undefined ? { structureOptOut: patch.structureOptOut } : {}),
          ...(patch.contentOptOut !== undefined ? { contentOptOut: patch.contentOptOut } : {}),
        },
      });
    }
    setLearningBusy(true); setNotice(undefined); setError(undefined);
    try {
      const updated = await callCapability<LearningEmployeeNotice>("models.learning.optout.set", patch);
      setLearningNotice(updated);
      setNotice({ section: "learning", text: t("localization.learning.saved") });
    } catch (err) {
      if (previous) setLearningNotice(previous);
      setError({ code: "internal", message: err instanceof Error ? err.message : String(err) });
    } finally { setLearningBusy(false); }
  }
  async function requestLearningErasure() {
    setLearningBusy(true); setNotice(undefined); setError(undefined);
    try {
      const record = await callCapability<LearningErasureRecord>("models.learning.erasure.request", { reason: "Employee self-service erasure" });
      setErasureResult(record);
      const updated = await callCapability<LearningEmployeeNotice>("models.learning.notice.get", {});
      setLearningNotice(updated);
      setNotice({ section: "learning", text: t("localization.learning.erased") });
    } catch (err) {
      setError({ code: "internal", message: err instanceof Error ? err.message : String(err) });
    } finally { setLearningBusy(false); }
  }
  const command = async (action?: { changes: Draft } | { reset: Field }) => {
    function accept(answer: LocalizationPreferencesView) {
      setView(answer);
      if (action && "reset" in action) {
        setEdits(current => {
          const remaining = { ...current };
          delete remaining[action.reset];
          return remaining;
        });
      } else {
        setEdits({});
      }
      if (action) setNotice({ section: "language", text: "localization.saved" });
    }
    setBusy(true);
    setError(undefined);
    setNotice(undefined);
    try {
      let answer: LocalizationPreferencesView;
      if (action && view) {
        const context = { deviceTimeZone: deviceTimeZone(), expectedWorkspace: view.workspace };
        answer = "reset" in action
          ? await callCapability<LocalizationPreferencesView>(capabilities.reset.id, { ...context, expectedVersions: { [action.reset]: edits[action.reset]?.expectedVersion ?? view.preferences[action.reset].version } })
          : await callCapability<LocalizationPreferencesView>(capabilities.update.id, { ...context, changes: action.changes });
        // The inherited language is known only after a reset. Retry the read, never the write.
        if ("reset" in action && action.reset === "uiLocale" && answer.context.uiLocale !== locale) {
          await changeLanguage(answer.context.uiLocale, async () => {
            await applyLocalization(answer);
            accept(answer);
          });
          return;
        } else {
          await applyLocalization(answer);
        }
      } else {
        answer = await refreshLocalization();
      }
      accept(answer);
    } catch (failure) {
      setError({ code: failure instanceof CapabilityRefusal ? failure.code : "internal", message: failure instanceof Error ? failure.message : String(failure) });
    } finally {
      setBusy(false);
    }
  };
  useEffect(() => { void command(); }, []);
  const editing = Object.keys(edits).length > 0;
  useEffect(() => { if (!editing && initial) setView(initial); }, [editing, initial]);

  function edit<K extends Field>(field: K, value: Values[K]) {
    if (!prefs) return;
    cancelLanguageChange();
    setEdits(current => ({ ...current, [field]: { value, expectedVersion: current[field]?.expectedVersion ?? prefs[field].version } }));
    setNotice(undefined);
  }
  const prefs = view?.preferences;
  const firstLanguage = view && prefs?.uiLocale.version === 0 && !prefs.uiLocale.locked
    ? negotiate(navigator.languages, view.allowedUiLocales, view.context.uiLocale).locale : undefined;
  const firstFormat = useMemo(() => {
    if (prefs?.formatLocale.version !== 0 || prefs.formatLocale.locked) return;
    const tag = browserFormatLocale();
    return formatRegionChoices(locale, tag).find(region => region.tag === tag);
  }, [locale, prefs]);
  const firstZone = prefs?.timeZone.version === 0 && !prefs.timeZone.locked ? deviceTimeZone() : undefined;
  const suggested = firstLanguage || firstFormat || firstZone;

  function save(event: FormEvent) {
    event.preventDefault();
    if (!prefs || busy) return;
    const language = edits.uiLocale?.value;
    if (language && language !== locale) {
      void changeLanguage(language, () => command({ changes: edits }));
    } else {
      void command({ changes: edits });
    }
  }
  const field = (name: Field, control: ReactNode) => {
    const current = prefs![name];
    return <div id={`settings-${name}`} tabIndex={-1} className="lr-field">
      <div className={name === "followDevice" ? "lr-toggle" : "lr-control"}>
        <label htmlFor={name}>{t(labels[name])}</label>
        {control}
      </div>
      <div className="lr-detail">
        <small>{current.locked ? t("localization.locked", { reason: current.locked.reason, by: current.locked.by })
          : t(name === "formatLocale" && current.source === "default" ? "localization.source.language" : sources[current.source])}</small>
        {current.own !== undefined && !current.locked && <button type="button" className="text-button" disabled={busy} onClick={() => {
          cancelLanguageChange();
          void command({ reset: name });
        }}>{t("localization.inherit")}</button>}
      </div>
    </div>;
  };
  const example = view && formatters(view.context);
  const follows = edits.followDevice?.value ?? prefs?.followDevice.value;
  const shownZone = prefs?.timeZone.locked ? prefs.timeZone.value
    : follows ? deviceTimeZone() : edits.timeZone?.value ?? prefs?.timeZone.own ?? prefs?.timeZone.configured ?? prefs?.timeZone.value;

  return <div className="ph lr-shell">
    <ProductBar app={app}/>
    <div className="lr-layout">
      <nav className="lr-nav" aria-label={t("localization.title")}>
        {(["uiLocale", "formatLocale", "timeZone"] as const).map(name =>
          <button type="button" key={name} disabled={!prefs} onClick={() => document.getElementById(`settings-${name}`)?.focus()}>{t(labels[name])}</button>)}
        {startPage?.personalAllowed && (
          <button type="button" onClick={() => document.getElementById("settings-startPage")?.focus()}>{t("localization.startPage.title")}</button>
        )}
        {learningNotice && <Button onClick={() => document.getElementById("settings-learning")?.focus()}>{t("localization.learning.title")}</Button>}
      </nav>
      <main className="ac-page lr-settings">
        <h1>{t("localization.title")}</h1>
        {error && <div className="lr-message" role="alert">
          <p>{error.code === "conflict" ? t("localization.conflict") : error.message}</p>
          {error.code === "conflict" || !prefs
            ? <button type="button" className="text-button" onClick={() => window.location.reload()}>{t("localization.reload")}</button>
            : <button type="button" className="text-button" onClick={() => setError(undefined)}>{t("workspace.close")}</button>}
        </div>}
        {!prefs && !error && <LoadingBar label={t("localization.loading")}/>}
        {prefs && view && <form className="lr-form" onSubmit={save}>
          {suggested && <aside className="lr-suggested">
            <p>{t("localization.suggestion", { values: [firstLanguage && localeNames[firstLanguage], firstFormat?.name, firstZone].filter(Boolean).join(" · ") })}</p>
            <button type="button" className="text-button" disabled={busy} onClick={() => {
              if (firstLanguage) edit("uiLocale", firstLanguage);
              if (firstFormat) edit("formatLocale", firstFormat.tag);
              if (firstZone && !follows) edit("timeZone", firstZone);
            }}>{t("localization.useSuggestion")}</button>
          </aside>}
          {field("uiLocale", <button id="uiLocale" type="button" aria-haspopup="dialog" aria-expanded={choosingLanguage} aria-describedby="lr-language-value"
            disabled={busy || Boolean(prefs.uiLocale.locked)} onClick={() => setChoosingLanguage(true)}>
            <span id="lr-language-value">{localeNames[edits.uiLocale?.value ?? prefs.uiLocale.value]}</span>
          </button>)}
          {field("formatLocale", <FormatRegion key={prefs.formatLocale.version} value={edits.formatLocale?.value ?? prefs.formatLocale.value}
            disabled={busy || Boolean(prefs.formatLocale.locked)} onChange={value => edit("formatLocale", value)}/>)}
          {field("timeZone", <><input id="timeZone" maxLength={64} required list="workspace-time-zones" value={shownZone}
            disabled={busy || Boolean(prefs.timeZone.locked) || follows} onChange={(event) => edit("timeZone", event.target.value)}/>
            <datalist id="workspace-time-zones">{timeZones.map((zone) => <option key={zone} value={zone}/>)}</datalist></>)}
          {field("followDevice", <input id="followDevice" type="checkbox" checked={follows}
            disabled={busy || Boolean(prefs.followDevice.locked)} onChange={(event) => edit("followDevice", event.target.checked)}/>)}
          <div className="lr-detail">
            <p>{t("localization.preview", { number: example!.number(12345.67), amount: formatMoney(example!, 12345.67, "USD"), time: example!.dateTime(Date.UTC(2026, 0, 15, 12), { dateStyle: "medium", timeStyle: "short" }) })}</p>
            <button className="lr-save" type="submit" disabled={busy || !editing || languageChange?.state === "loading"}>{t("localization.save")}</button>
          </div>
          {notice?.section === "language" && !editing && <Snackbar className="lr-saved" message={t(notice.text)}/>}
        </form>}
        {choosingLanguage && prefs && view && !prefs.uiLocale.locked && <LanguageChooser
          options={view.allowedUiLocales.length ? view.allowedUiLocales : [prefs.uiLocale.value]} value={edits.uiLocale?.value ?? prefs.uiLocale.value}
          onClose={() => setChoosingLanguage(false)} onChoose={tag => { edit("uiLocale", tag); setChoosingLanguage(false); }}/>}
        {startPage?.personalAllowed && <section id="settings-startPage" tabIndex={-1} className="lr-form" aria-label={t("localization.startPage.sectionTitle")}>
          <h2>{t("localization.startPage.sectionTitle")}</h2>
          <div className="lr-field">
            <div className="lr-control">
              <label htmlFor="startPage">{t("localization.startPage.title")}</label>
              <SelectControl
                id="startPage"
                value={choice}
                onChange={(event) => updateStartPage(event.target.value)}
              >
                <option value="">{t("localization.startPage.useOrganization")}</option>
                {startPageOptions.map((option) => (
                  <option key={option.id} value={option.id}>{option.label}</option>
                ))}
              </SelectControl>
            </div>
            <div className="lr-detail">
              <small>{t("localization.startPage.lead")}</small>
            </div>
          </div>
          {notice?.section === "start" && !error && <Snackbar className="lr-saved" message={notice.text}/>}
        </section>}
        {learningNotice && <section id="settings-learning" tabIndex={-1} className="lr-form" aria-label={t("localization.learning.title")}>
          <h2>{t("localization.learning.title")}</h2>
          <p>{learningNotice.notice === DEFAULT_LEARNING_EMPLOYEE_NOTICE ? t("workspace.learning.notice") : learningNotice.notice}</p>
          <p>
            {learningNotice.contentEnabledApps.length > 0
              ? t("localization.learning.contentOn", { apps: learningNotice.contentEnabledApps.join(", ") })
              : t("localization.learning.contentOff")}
          </p>
          <div className="lr-field">
            <div className="lr-toggle">
              <label htmlFor="learningContentOptOut">{t("localization.learning.optOutContent")}</label>
              <Checkbox
                id="learningContentOptOut"
                checked={learningNotice.optOut.contentOptOut}
                disabled={learningBusy || learningNotice.erased}
                onChange={(e) => void updateLearningOptOut({ contentOptOut: e.target.checked })}
              />
            </div>
          </div>
          <div className="lr-field">
            <div className="lr-toggle">
              <label htmlFor="learningStructureOptOut">{t("localization.learning.optOutStructure")}</label>
              <Checkbox
                id="learningStructureOptOut"
                checked={learningNotice.optOut.structureOptOut}
                disabled={learningBusy || learningNotice.erased}
                onChange={(e) => void updateLearningOptOut({ structureOptOut: e.target.checked })}
              />
            </div>
          </div>
          <div className="lr-detail">
            <Button variant="outlined" disabled={learningBusy} onClick={() => setConfirmErasure(true)}>
              {t("localization.learning.requestErasure")}
            </Button>
          </div>
          {notice?.section === "learning" && <Snackbar className="lr-saved" message={notice.text}/>}
          {erasureResult && <p role="status">{erasureResult.adminNotice}</p>}
        </section>}
        {confirmErasure && <Dialog open className="ac-confirm" onOpenChange={setConfirmErasure} title={t("workspace.learning.eraseTitle")} actions={<>
          <Button onClick={() => setConfirmErasure(false)}>{t("workspace.cancel")}</Button>
          <Button variant="danger" onClick={() => { setConfirmErasure(false); void requestLearningErasure(); }}>{t("workspace.learning.erase")}</Button>
        </>}>
          {t("workspace.learning.eraseBody")}
        </Dialog>}
      </main>
    </div>
  </div>;
}
