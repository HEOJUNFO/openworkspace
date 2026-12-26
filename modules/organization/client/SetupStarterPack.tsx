import { useCallback, useEffect, useId, useMemo, useRef, useState } from "react";
import { refreshSession, switchWorkspace, useSession } from "@open-workspace/client-core/account";
import type { AdminPageProps } from "@open-workspace/client-core/admin";
import { prepareFileCovers } from "@open-workspace/client-core/covers";
import { ConfirmAction } from "@open-workspace/client-core/shell";
import { Button } from "@open-workspace/client-core/ui/Button";
import { Checkbox } from "@open-workspace/client-core/ui/Checkbox";
import { Building, Folder, ListChecks, Sparkles } from "@open-workspace/client-core/ui/icons";
import { Select, SelectControl } from "@open-workspace/client-core/ui/Select";
import { loadLocale, localeNames, useT } from "@open-workspace/client-core/i18n";
import { displayTimeZone } from "@open-workspace/client-core/localization";
import type { SetupStepProps } from "@open-workspace/client-core/setup";
import { interfaceLanguages } from "@open-workspace/core/localization";
import { localizationSettingKeys } from "@open-workspace/core/localization-settings";
import {
  DEFAULT_STARTER_PACK_LOCALE,
  loadStarterPackLanguage,
  localizeStarterPackText,
  previewStarterPack,
  STARTER_PACKS,
  starterLanguage,
  starterPackById,
  starterPackCapabilities,
  starterPackComponents,
  starterTeamSize,
  type AppliedStarterPack,
  type DemoShareStatus,
  type StarterPackComponent,
  type StarterPackId,
  type StarterPackLanguage,
  type StarterPackLocalizedText,
  type StarterPackPreview,
} from "@open-workspace/core/starter-packs";
import { LoadingBar } from "@open-workspace/client-core/ui/LoadingBar";
import DemoShare from "./DemoShare";
import { CreateOrganization } from "./Organizations";
import { CaseReview, ReviewFiles, reviewFiles, StarterPackDemo, StarterPackExample, StarterPackMarks, StarterTeamPanel } from "./StarterPackDemo";
import { capability, Failure, Heading, useDate, useReader, useRefusal } from "./shared";

/*
 * O5 Workspace Starter Packs (2026-12-08 Plan Part 0 / Z.10 / Z.16 Policies Drive / M.9 Simulated Company):
 * - Setup wizard step (`default` export `SetupStarterPack`)
 * - Reusable Admin manager & cleanup panel (`StarterPackManager`, `StarterPackAdminPage`)
 *
 * Defaults to Clean Slate (`blank`) so administrators are never pressured, supports selective per-component
 * preview and application with zero AI model required (BP70), and tracks every created item for safe removal.
 */

type StarterPackCategory =
  | "all"
  | "general"
  | "finance-legal"
  | "operations"
  | "industry"
  | "demo";

const PACK_LANGUAGES = interfaceLanguages.map(language => language.tag);
const componentIcons = { departments: Building, policiesDrive: Folder, skills: Sparkles, approvals: ListChecks };

// Older servers omit defaultLocale. Read the organization scope without the viewer's overrides.
async function organizationLanguage() {
  const settings = await capability<{ key: string; effective: { value: unknown } }[]>("admin.setting.list", { scope: "organization" });
  return settings.find(item => item.key === localizationSettingKeys.uiLocale)?.effective.value;
}

// The pack language is independent of the viewer's interface. Only the interactive preview
// also needs interface messages for the selected language, not a previously installed team.
function usePackLanguage(tag: string, preview = false) {
  const [loaded, setLoaded] = useState<StarterPackLanguage>(() => starterLanguage());
  const [failure, setFailure] = useState<{ tag: string; error: unknown }>();
  const [attempt, setAttempt] = useState(0);
  useEffect(() => {
    if (tag === DEFAULT_STARTER_PACK_LOCALE) return;
    let active = true;
    Promise.all([loadStarterPackLanguage(tag), preview && loadLocale(tag)]).then(
      ([language]) => {
        if (!active) return;
        setLoaded(language);
        setFailure(undefined);
      },
      error => { if (active) setFailure({ tag, error }); },
    );
    return () => { active = false; };
  }, [tag, preview, attempt]);
  const retry = () => { setFailure(undefined); setAttempt(value => value + 1); };
  const language = tag === DEFAULT_STARTER_PACK_LOCALE ? starterLanguage() : loaded;
  return { language, failure: failure?.tag === tag ? failure : undefined, retry };
}

const CATEGORIES: readonly StarterPackCategory[] = [
  "all",
  "general",
  "finance-legal",
  "operations",
  "industry",
  "demo",
];

const PACK_CATEGORY: Record<StarterPackId, Exclude<StarterPackCategory, "all">> = {
  blank: "general",
  "small-team": "general",
  "hr-admin": "general",
  finance: "finance-legal",
  "legal-procurement": "finance-legal",
  engineering: "operations",
  "sales-support": "operations",
  "consulting-agency": "operations",
  "marketing-brand": "operations",
  manufacturing: "industry",
  "retail-ops": "industry",
  "logistics-supply": "industry",
  "construction-engineering": "industry",
  "healthcare-clinic": "industry",
  "education-training": "industry",
  "simulated-company": "demo",
};

interface StarterPackSummaryRow {
  id: StarterPackId;
  name: StarterPackLocalizedText;
  tagline: StarterPackLocalizedText;
  description: StarterPackLocalizedText;
  audience: StarterPackLocalizedText;
  defaultComponents: StarterPackComponent[];
  simulatedCompanyId?: string;
  counts: StarterPackPreview["counts"];
  applied?: AppliedStarterPack;
  sharing?: DemoShareStatus;
}

interface StarterPackManagerProps {
  fromCalls?: string;
  /** Present when rendered inside the first-run Setup frame. */
  onApplied?: (applied: AppliedStarterPack) => void;
  /** Optional "Later" handler from the Setup frame. */
  later?: () => void;
  /** Compact heading style inside the Setup card vs full Admin page. */
  inSetup?: boolean;
}

function componentItemsFor(
  preview: StarterPackPreview,
  component: StarterPackComponent,
): { count: number; items: string[] } {
  switch (component) {
    case "departments":
      return {
        count: preview.counts.departments + preview.counts.orgRoles,
        items: [...preview.items.departments, ...preview.items.orgRoles],
      };
    case "policiesDrive":
      return {
        count: preview.counts.policiesDrive + preview.counts.policyDocs,
        items: [
          ...(preview.items.policiesDriveName ? [preview.items.policiesDriveName] : []),
          ...preview.items.policyDocs,
        ],
      };
    case "skills":
      return { count: preview.counts.skills, items: preview.items.skills };
    case "approvals":
      return { count: preview.counts.approvals, items: preview.items.approvals };
    case "samples":
      return { count: preview.counts.samples, items: preview.items.samples };
  }
}

function totalTrackedCount(applied: AppliedStarterPack): number {
  const r = applied.resources;
  const team = r.team;
  const teamItems = team ? team.memberIds.length + team.eventIds.length + team.directIds.length + (team.projectIds?.length ?? 0) + (team.requestIds?.length ?? 0)
    + [team.spaceId, team.roomId, team.groupId, team.projectId, team.flowId].filter(Boolean).length : 0;
  return (
    teamItems
    + r.departmentIds.length
    + r.orgRoleIds.length
    + (r.policiesDriveId ? 1 : 0)
    + r.policyFileIds.length
    + r.skillIds.length
    + r.approvalTemplateIds.length
    + r.sampleFileIds.length
  );
}

/**
 * Reusable starter pack selector, live component previewer, and applied-pack cleanup panel.
 * Used both inside the Setup wizard (`SetupStarterPack`) and in Admin › Account › Starter packs.
 */
export function StarterPackManager({ onApplied, later, inSetup = false, fromCalls }: StarterPackManagerProps) {
  const t = useT();
  const [defaultLocale, setDefaultLocale] = useState<string>(DEFAULT_STARTER_PACK_LOCALE);
  const [languageOverride, setLanguageOverride] = useState<string>();
  const requested = languageOverride ?? defaultLocale;
  const selectedLanguage = usePackLanguage(requested, true);
  const language = selectedLanguage.language;
  const locale = language.tag;
  const changingLanguage = requested !== locale;
  const session = useSession();
  const current = session?.principal?.workspace;
  const accounts = session?.methods.some(method => method.kind !== "local");
  const [creating, setCreating] = useState(false);
  const [removing, setRemoving] = useState<StarterPackSummaryRow>();
  const industry = useRef<HTMLSelectElement>(null);
  const previewHeading = useRef<HTMLHeadingElement>(null);
  const feedback = useRef<HTMLDivElement>(null);
  const review = useRef<HTMLDivElement>(null);
  const [reviewId, setReviewId] = useState<StarterPackId>();
  const [ready, setReady] = useState<AppliedStarterPack>();
  const date = useDate();
  const id = useId();
  const reader = useReader();
  const refusal = useRefusal();

  const [packs, setPacks] = useState<StarterPackSummaryRow[]>([]);
  const [canStartTeam, setCanStartTeam] = useState(false);
  const [fetching, setLoading] = useState(true);
  // Keep the open details and exercise state mounted while the next catalog loads.
  const loading = fetching || changingLanguage;
  const [customizing, setCustomizing] = useState(false);
  const [includeTeam, setIncludeTeam] = useState(false);
  const [category, setCategory] = useState<StarterPackCategory>("all");
  const [query, setQuery] = useState("");
  const [selectedId, setSelectedId] = useState<StarterPackId>("blank");
  const [components, setComponents] = useState<StarterPackComponent[]>([]);
  const [preview, setPreview] = useState<{ data: StarterPackPreview; locale: string }>();
  const [busyPack, setBusyPack] = useState<string>("");
  const [coverProgress, setCoverProgress] = useState("");
  const preparation = useRef<AbortController | null>(null);
  useEffect(() => () => {
    preparation.current?.abort();
    preparation.current = null;
  }, []);
  // Translating a late catalog must not reload the packs and disable the controls a second time.
  const [problem, setFailure] = useState<string | { error: unknown }>("");
  const failure = typeof problem === "string" ? problem : refusal(problem.error);
  const [statusMessage, setStatusMessage] = useState("");

  const loadPacks = useCallback(async () => {
    setLoading(true);
    try {
      const response = await capability<{ packs: StarterPackSummaryRow[]; canStartTeam?: boolean; defaultLocale?: string }>(
        starterPackCapabilities.list.id,
        {},
      );
      const language = response.defaultLocale ?? await organizationLanguage().catch(() => undefined);
      setDefaultLocale(typeof language === "string" && PACK_LANGUAGES.includes(language) ? language : DEFAULT_STARTER_PACK_LOCALE);
      setPacks(response.packs ?? []);
      setCanStartTeam(Boolean(response.canStartTeam));
      setFailure("");
    } catch (error) {
      setFailure({ error });
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    void loadPacks();
  }, [loadPacks]);

  const catalogPacks = useMemo<StarterPackSummaryRow[]>(() => {
    // Wire objects have no catalog identity. Resolve shipped labels by pack id while retaining
    // the server's availability, applied resources, counts and component selection.
    if (packs.length > 0) return packs.map(row => {
      const pack = starterPackById(row.id);
      if (!pack) return row;
      return { ...row, name: pack.name, tagline: pack.tagline, description: pack.description, audience: pack.audience };
    });
    return STARTER_PACKS.map((pack) => ({
      id: pack.id,
      name: pack.name,
      tagline: pack.tagline,
      description: pack.description,
      audience: pack.audience,
      defaultComponents: [...pack.defaultComponents],
      ...(pack.simulatedCompanyId ? { simulatedCompanyId: pack.simulatedCompanyId } : {}),
      counts: previewStarterPack(pack, pack.defaultComponents, language).counts,
    }));
  }, [packs, language]);

  const selectedPack = useMemo(
    () => catalogPacks.find((entry) => entry.id === selectedId) ?? catalogPacks[0],
    [catalogPacks, selectedId],
  );

  const appliedPacks = useMemo(
    () => catalogPacks.filter((pack) => pack.id !== "blank" && pack.applied?.status === "applied"),
    [catalogPacks],
  );
  const firstRun = inSetup && reader.administrator && !appliedPacks.length;
  const simple = firstRun && !customizing;

  // Full preview (all default components) so unchecked components still show what they contain.
  const fullPreview = useMemo(() => {
    const def = starterPackById(selectedId);
    return def ? previewStarterPack(def, def.defaultComponents, language) : undefined;
  }, [selectedId, language]);

  // Fetch authoritative server preview whenever selected pack or components change.
  useEffect(() => {
    if (!reader.administrator || simple || loading || !fullPreview) return;
    let active = true;
    capability<StarterPackPreview>(starterPackCapabilities.preview.id, {
      packId: selectedId,
      components,
      locale,
    })
      .then((answer) => {
        if (active) setPreview({ data: answer, locale });
      })
      .catch(() => undefined);
    return () => {
      active = false;
    };
  }, [selectedId, components, locale, reader.administrator, simple, loading, fullPreview]);

  function selectPack(pack: StarterPackSummaryRow) {
    setSelectedId(pack.id);
    setIncludeTeam(false);
    if (!inSetup && pack.id !== "blank") requestAnimationFrame(() => {
      previewHeading.current?.focus({ preventScroll: true });
      previewHeading.current?.scrollIntoView({ block: "start" });
    });
    setComponents([...pack.defaultComponents]);
    setFailure("");
    setStatusMessage("");
  }

  function previewDemo() {
    const demo = catalogPacks.find(pack => pack.simulatedCompanyId);
    if (!demo) return;
    setQuery("");
    setCategory("demo");
    selectPack(demo);
  }

  function showCustomization(open: boolean) {
    setCustomizing(open);
    requestAnimationFrame(() => {
      industry.current?.focus({ preventScroll: true });
      window.scrollTo({ top: 0 });
    });
  }

  function toggleComponent(component: StarterPackComponent) {
    if (component === "samples") setIncludeTeam(false);
    setComponents((current) =>
      current.includes(component)
        ? current.filter((item) => item !== component)
        : starterPackComponents.filter((item) => item === component || current.includes(item)),
    );
  }

  async function applyPack(pack: StarterPackSummaryRow, included: StarterPackComponent[], withTeam = false) {
    if (preparation.current) return;
    const effectivePackId = included.length ? pack.id : "blank";
    const effectiveComponents = effectivePackId === "blank" ? [] : included;
    const controller = new AbortController();
    preparation.current = controller;
    setBusyPack(`apply:${effectivePackId}`);
    setFailure("");
    setStatusMessage("");
    try {
      const applied = await capability<AppliedStarterPack>(starterPackCapabilities.apply.id, {
        packId: effectivePackId,
        components: effectiveComponents,
        // A new account has no time zone of its own yet; the sample's days are this device's.
        ...(withTeam ? { withTeam, timeZone: displayTimeZone() } : {}),
        locale,
      });
      if (controller.signal.aborted) return;
      const previous = pack.applied?.status === "applied" ? pack.applied.resources : undefined;
      const { sampleFileIds, policyFileIds } = applied.resources;
      const added = [
        ...sampleFileIds.filter(id => !previous?.sampleFileIds.includes(id)),
        ...policyFileIds.filter(id => !previous?.policyFileIds.includes(id)),
      ];
      if (added.length) {
        // A cold renderer may take a while for the whole set. Only time out a stalled preview.
        const stopIfStalled = () => window.setTimeout(() => controller.abort(), 30_000);
        let timeout = stopIfStalled();
        const updateProgress = (index: number, total: number) => {
          window.clearTimeout(timeout);
          timeout = stopIfStalled();
          setCoverProgress(t("organization.starterPack.preparingCovers", { index, total }));
        };
        const stopped = new Promise<void>(resolve => {
          controller.signal.addEventListener("abort", () => resolve(), { once: true });
        });
        try {
          await Promise.race([prepareFileCovers(added, controller.signal, updateProgress), stopped]);
        } catch {
          // Drive will request any remaining previews when the service recovers.
        } finally {
          window.clearTimeout(timeout);
          setCoverProgress("");
        }
        if (preparation.current !== controller) return;
      }
      if (withTeam && applied.resources.team?.spaceId) {
        window.location.hash = "#/chat/c/" + encodeURIComponent(applied.resources.team.spaceId);
        return;
      }
      await loadPacks();
      setStatusMessage(
        t("organization.starterPack.appliedNotice", {
          name: localizeStarterPackText(
            (starterPackById(effectivePackId) ?? pack).name,
            language,
          ),
        }),
      );
      if (effectiveComponents.includes("samples") && reviewFiles(applied, reader.id)) {
        setReviewId(applied.packId);
        if (inSetup) setReady(applied);
        requestAnimationFrame(() => {
          review.current?.focus({ preventScroll: true });
          review.current?.scrollIntoView({ block: "start" });
        });
      } else {
        onApplied?.(applied);
        if (!inSetup) feedback.current?.scrollIntoView({ block: "nearest" });
      }
    } catch (error) {
      if (withTeam) await loadPacks();
      setFailure({ error });
      feedback.current?.scrollIntoView({ block: "start" });
    } finally {
      preparation.current = null;
      setBusyPack("");
    }
  }

  async function removePack(pack: StarterPackSummaryRow) {
    setBusyPack(`remove:${pack.id}`);
    setFailure("");
    setStatusMessage("");
    try {
      await capability<AppliedStarterPack>(starterPackCapabilities.remove.id, { packId: pack.id });
      await loadPacks();
      setStatusMessage(
        t("organization.starterPack.removedNotice", {
          name: localizeStarterPackText(pack.name, language),
        }),
      );
    } catch (error) {
      setFailure({ error });
      feedback.current?.scrollIntoView({ block: "start" });
    } finally {
      setBusyPack("");
    }
  }

  const visiblePacks = useMemo(() => {
    const needle = query.trim().toLowerCase();
    return catalogPacks.filter((pack) => {
      const packCategory = PACK_CATEGORY[pack.id];
      if (category !== "all" && packCategory !== category) return false;
      if (!needle) return true;
      const categoryLabel = t(`organization.starterPack.category.${packCategory}`).toLowerCase();
      const haystack = [
        localizeStarterPackText(pack.name, language),
        pack.name.en,
        pack.name["zh-CN"],
        localizeStarterPackText(starterPackById(pack.id)?.review?.question ?? pack.tagline, language),
        localizeStarterPackText(pack.tagline, language),
        localizeStarterPackText(pack.description, language),
        localizeStarterPackText(pack.audience, language),
        categoryLabel,
        packCategory,
        pack.id,
      ].join(" ").toLowerCase();
      return haystack.includes(needle);
    });
  }, [catalogPacks, category, query, language, t]);

  const installed = appliedPacks.map(pack => pack.applied!).filter(pack => reviewFiles(pack, reader.id))
    .sort((a, b) => b.appliedAt - a.appliedAt);
  const active = installed.find(pack => pack.packId === reviewId) ?? installed[0];
  const teamLocale = (ready ?? active)?.resources.team?.locale;
  const savedLanguage = usePackLanguage(teamLocale && teamLocale !== locale ? teamLocale : DEFAULT_STARTER_PACK_LOCALE);
  function pending(state: ReturnType<typeof usePackLanguage>) {
    return state.failure
      ? <><Failure text={refusal(state.failure.error)}/><Button onClick={state.retry}>{t("organization.spaces.retry")}</Button></>
      : <LoadingBar label={t("organization.loading")}/>;
  }
  if (selectedLanguage.failure) return pending(selectedLanguage);
  const isBlankChoice = !selectedPack || selectedPack.id === "blank" || components.length === 0;
  const availableComponents = selectedPack?.defaultComponents ?? [];
  const busy = busyPack.length > 0;
  const offerTeam = canStartTeam && reader.administrator && selectedPack?.applied?.status !== "applied";
  const withTeam = inSetup && offerTeam && includeTeam && components.includes("samples");
  const options = availableComponents.map(component => {
    const checked = components.includes(component);
    const source = checked && preview?.locale === locale && preview.data.packId === selectedId
      && preview.data.components.includes(component) ? preview.data : fullPreview;
    const details = source ? componentItemsFor(source, component) : { count: 0, items: [] };
    return { component, checked, ...details };
  });

  const renderInstalled = (pack: AppliedStarterPack) => {
    const files = reviewFiles(pack, reader.id);
    if (pack.resources.team) {
      const teamLanguage = pack.resources.team.locale === locale ? language : savedLanguage.language;
      if (teamLanguage.tag !== pack.resources.team.locale) return pending(savedLanguage);
      return <StarterTeamPanel team={pack.resources.team} locale={teamLanguage} packId={pack.packId} files={files}/>;
    }
    if (inSetup) {
      return files && <div className="og-demo"><ReviewFiles packId={pack.packId} files={files}/></div>;
    }
    return <CaseReview locale={language} key={pack.packId} packId={pack.packId} files={files}/>;
  };

  if (inSetup && ready) {
    return <div className="og-sp-shell" ref={review} tabIndex={-1}>
      <h1>{t("organization.demo.ready")}</h1>
      {renderInstalled(ready)}
      <div className="setup-actions">
        <Button onClick={() => setReady(undefined)}>{t("organization.demo.manage")}</Button>
        <button type="button" className="primary" onClick={() => onApplied?.(ready)}>{t("workspace.setup.next")}</button>
      </div>
    </div>;
  }

  // Keep the recommended example separate from the empty choice. Browsing never applies a pack.
  const blank = catalogPacks.find(pack => pack.id === "blank");
  const example = selectedPack?.id === "blank" ? catalogPacks.find(pack => pack.simulatedCompanyId) : selectedPack;
  const choices = inSetup && (
    <div className="og-sp-choices">
      {/* The browser clones the selected option. Refresh it when its translated label changes. */}
      <Select key={locale} selectRef={industry} label={t("organization.starterPack.industry")} value={simple ? example?.id : selectedId} disabled={busy || loading}
        onChange={event => {
          const pack = catalogPacks.find(item => item.id === event.target.value);
          if (pack) selectPack(pack);
        }}>
        {catalogPacks.filter(pack => !firstRun || pack.id !== "blank").map(pack =>
          <option key={pack.id} value={pack.id}>{localizeStarterPackText(pack.name, language)}</option>)}
      </Select>
      <Select label={t("organization.starterPack.language")} value={requested} disabled={busy || loading}
        onChange={event => setLanguageOverride(event.target.value)}>
        {PACK_LANGUAGES.map(tag => <option key={tag} value={tag}>{localeNames[tag]}</option>)}
      </Select>
    </div>
  );
  if (simple && example && blank) {
    const startingBlank = busyPack === "apply:blank";
    return <div className="og-sp-shell og-sp-quick" ref={feedback}>
      <h1>{t("organization.setup.starterPack.title")}</h1>
      {loading && !packs.length ? <LoadingBar label={t("organization.loading")}/> : <>
        <Failure text={failure}/>
        {changingLanguage && pending(selectedLanguage)}
        {choices}
        <StarterPackExample packId={example.id} locale={language} withTeam={canStartTeam}/>
        <p className="og-hint">{canStartTeam
          ? t("organization.starterPack.quickTeam", { name: current?.name ?? "", count: starterTeamSize(example.id) })
          : t("organization.starterPack.quickFiles", { name: current?.name ?? "" })}</p>
        <div className="og-demo-actions">
          <Button variant="filled" disabled={busy || loading} onClick={() => void applyPack(example, example.defaultComponents, canStartTeam)}>
            {busy && !startingBlank ? coverProgress || t("organization.starterPack.applying")
              : t(canStartTeam ? "organization.demo.teamStart" : "organization.starterPack.applyAction")}
          </Button>
          {coverProgress
            ? <Button onClick={() => preparation.current?.abort()}>{t("organization.starterPack.continueNow")}</Button>
            : <Button variant="outlined" disabled={busy || loading} onClick={() => void applyPack(blank, [])}>
              {t(startingBlank ? "organization.starterPack.applying" : "organization.starterPack.applyBlank")}
            </Button>}
        </div>
        <div className="og-sp-scope-row">
          <Button size="sm" disabled={busy || loading} onClick={() => {
            if (selectedId !== example.id) selectPack(example);
            showCustomization(true);
          }}>{t("organization.starterPack.customize")}</Button>
        </div>
      </>}
    </div>;
  }

  return (
    <div className={inSetup ? "og-sp-shell og-sp-custom" : "og-sp-shell"} ref={feedback}>
      {inSetup && <div className="og-sp-custom-heading">
        <h1>{t("organization.setup.starterPack.title")}</h1>
        {firstRun && <Button size="sm" disabled={busy} onClick={() => showCustomization(false)}>{t("organization.starterPack.back")}</Button>}
      </div>}
      {!firstRun && <div className="og-sp-scope-row">
        <strong>{current ? t("organization.starterPack.scope", { name: current.name }) : t("organization.starterPack.scopeBadge")}</strong>
        {!inSetup && accounts && reader.deployment && <>
          <Button size="sm" variant="outlined" disabled={busy} onClick={() => setCreating(true)}>{t("organization.starterPack.new")}</Button>
          <Button size="sm" href="#/admin/p/organization.organizations" disabled={busy}>{t("organization.organizations.title")}</Button>
        </>}
        {!inSetup && <small>{t(accounts ? "organization.starterPack.switch" : "organization.starterPack.local")}</small>}
      </div>}
      {creating && <CreateOrganization openAfterCreate onClose={() => setCreating(false)} onDone={async organization => {
        try {
          await switchWorkspace(organization.id, "#/admin/p/organization.starterPacks");
        } catch {
          // Creation already succeeded. Offer the existing organization instead of submitting a second create.
          setStatusMessage("");
          setFailure(t("organization.starterPack.switchFailed", { name: organization.name }));
          void refreshSession();
        }
      }}/>}
      {removing && <ConfirmAction
        title={t("organization.starterPack.confirm", { name: localizeStarterPackText(removing.name, language) })}
        action={t("organization.starterPack.removeAction")} onClose={() => setRemoving(undefined)}
        onConfirm={() => { setRemoving(undefined); void removePack(removing); }}>
        <p>{t("organization.starterPack.cleanup", { count: totalTrackedCount(removing.applied!) })}</p>
        {removing.applied?.resources.team && <p>{t("organization.demo.teamCleanup")}</p>}
      </ConfirmAction>}

      {!reader.administrator && <p className="ad-error" role="alert">{t("organization.notAllowed")}</p>}
      <Failure text={failure}/>
      {changingLanguage && pending(selectedLanguage)}
      {statusMessage && !failure && <p className="ad-message" role="status">{statusMessage}</p>}

      {active && <div ref={review} tabIndex={-1}>{renderInstalled(active)}</div>}

      {appliedPacks.length > 0 && (
        <section className="og-sp-applied" aria-labelledby={`${id}-applied`}>
          <h2 id={`${id}-applied`}>{t("organization.starterPack.appliedHeading")}</h2>
          <ul className="og-sp-applied-list">
            {appliedPacks.map((pack) => {
              const record = pack.applied!;
              const count = totalTrackedCount(record);
              return (
                <li key={pack.id} className="og-sp-applied-row">
                  <div className="og-sp-applied-meta">
                    <strong>{localizeStarterPackText(pack.name, language)}</strong>
                    <small>
                      {t("organization.starterPack.appliedMeta", {
                        date: date(record.appliedAt),
                        count,
                      })}
                    </small>
                  </div>
                  {!inSetup && reader.administrator && pack.sharing && <DemoShare key={fromCalls} applied={record} sharing={pack.sharing}
                    adminPage fromCalls={record.resources.team?.memberIds.find(id => id === fromCalls)}/>}
                  {active?.packId !== pack.id && reviewFiles(record, reader.id) && (
                    <Button onClick={() => {
                      setReviewId(pack.id);
                      review.current?.focus();
                    }}>{t(inSetup ? "organization.starterPack.showFiles" : "organization.demo.open")}</Button>
                  )}
                  {reader.administrator && (
                    <button
                      type="button"
                      className="ad-button"
                      disabled={busy || Boolean(record.resources.team && record.appliedBy !== reader.id)}
                      onClick={() => setRemoving(pack)}
                    >
                      {busyPack === `remove:${pack.id}`
                        ? t("organization.starterPack.removing")
                        : t("organization.starterPack.removeAction")}
                    </button>
                  )}
                </li>
              );
            })}
          </ul>
        </section>
      )}

      {inSetup ? <>
        {choices}
        {selectedPack && <section className="og-sp-options" aria-label={localizeStarterPackText(selectedPack.name, language)}>
          {selectedId !== "blank" && <>
            <h2>{t("organization.starterPack.addTo", { name: current?.name ?? "" })}</h2>
            <div className="og-sp-checks">
              {options.map(({ component, checked, count }) => (
                <label key={component}>
                  <Checkbox checked={checked} disabled={busy || loading || !reader.administrator}
                    onChange={() => toggleComponent(component)}/>
                  <span>{t(`organization.starterPack.component.${component}`)}</span>
                  {component === "samples" && checked && <StarterPackMarks packId={selectedId} locale={language} withTeam={false}/>}
                  <small>{t("organization.starterPack.itemCount", { count })}</small>
                </label>
              ))}
              {offerTeam && <label>
                <Checkbox checked={withTeam} disabled={busy || loading || !components.includes("samples")}
                  onChange={event => setIncludeTeam(event.target.checked)}/>
                <span>{t("organization.starterPack.team")}</span>
                {withTeam && <StarterPackMarks packId={selectedId} locale={language} withTeam/>}
                <small>{components.includes("samples")
                  ? t("organization.starterPack.people", { count: starterTeamSize(selectedId) })
                  : t("organization.starterPack.needsFiles")}</small>
              </label>}
            </div>
            {withTeam && <p className="og-hint">{t("organization.demo.teamLead", { count: starterTeamSize(selectedId) })}</p>}
          </>}
          {isBlankChoice ? <p className="og-sp-blank-note">{t("organization.starterPack.blankNote")}</p> :
            <details className="og-sp-details">
              <summary>{t("organization.starterPack.details")}</summary>
              <div className="og-sp-contents" key={selectedId}>
                {components.includes("samples") && <StarterPackExample packId={selectedId} locale={language} withTeam={withTeam} custom/>}
                {options.map(({ component, checked, items }) => {
                  if (!checked || component === "samples") return null;
                  const Icon = componentIcons[component];
                  return <div className="og-sp-included" key={component}>
                    <Icon size={20} aria-hidden/>
                    <strong>{t(`organization.starterPack.component.${component}`)}</strong>
                    <span>{items.join(" · ")}</span>
                  </div>;
                })}
              </div>
            </details>}
          {!isBlankChoice && <p className="og-hint">{t("organization.starterPack.safetyNote")}</p>}
        </section>}
      </> : <>
        <StarterPackDemo locale={language} onPreview={previewDemo} disabled={busy || loading} canStartTeam={canStartTeam}/>

        <div className="og-sp-toolbar">
          <label className="og-sp-scope-row">{t("organization.starterPack.language")}
            <SelectControl className="og-select" value={requested} disabled={busy || loading} onChange={event => setLanguageOverride(event.target.value)}>
              {PACK_LANGUAGES.map(tag => <option key={tag} value={tag}>{localeNames[tag]}</option>)}
            </SelectControl>
          </label>
          <input
            type="search"
            className="og-sp-search"
            value={query}
            aria-label={t("organization.starterPack.searchLabel")}
            placeholder={t("organization.starterPack.searchPlaceholder")}
            onChange={(event) => setQuery(event.target.value)}
          />
          <span className="og-sp-count" aria-live="polite">
            {visiblePacks.length === catalogPacks.length
              ? t("organization.starterPack.countAll", { count: catalogPacks.length })
              : t("organization.starterPack.countFiltered", {
                visible: visiblePacks.length,
                total: catalogPacks.length,
              })}
          </span>
        </div>

        <div className="og-sp-categories" role="group" aria-label={t("organization.starterPack.filterLabel")}>
          {CATEGORIES.map((cat) => (
            <button
              key={cat}
              type="button"
              className={`og-sp-pill${category === cat ? " active" : ""}`}
              aria-pressed={category === cat}
              onClick={() => setCategory(cat)}
            >
              {t(`organization.starterPack.category.${cat}`)}
            </button>
          ))}
        </div>

        {loading && packs.length === 0 ? (
          <LoadingBar label={t("organization.loading")}/>
        ) : visiblePacks.length === 0 ? (
          <div className="og-sp-empty" role="status">
            <span>{t("organization.starterPack.noMatches")}</span>
            <button
              type="button"
              className="ad-button"
              onClick={() => {
                setQuery("");
                setCategory("all");
              }}
            >
              {t("organization.starterPack.clearFilters")}
            </button>
          </div>
        ) : (
          <div className="og-sp-grid" role="list" aria-label={t("organization.starterPack.catalogLabel")}>
            {visiblePacks.map((pack) => {
              const isSelected = selectedPack?.id === pack.id;
              const isApplied = pack.id !== "blank" && pack.applied?.status === "applied";
              return (
                <button
                  key={pack.id}
                  type="button"
                  role="listitem"
                  className={`og-sp-card${isSelected ? " selected" : ""}`}
                  disabled={busy}
                  aria-pressed={isSelected}
                  onClick={() => selectPack(pack)}
                >
                  <div className="og-sp-card-head">
                    <strong>{localizeStarterPackText(pack.name, language)}</strong>
                    <div className="og-sp-card-badges">
                      {isApplied && <span className="og-dept-badge primary">{t("organization.starterPack.statusApplied")}</span>}
                      {pack.simulatedCompanyId && <span className="og-dept-badge">{t("organization.starterPack.demoBadge")}</span>}
                    </div>
                  </div>
                  <p className="og-sp-tagline">{localizeStarterPackText(starterPackById(pack.id)?.review?.question ?? pack.tagline, language)}</p>
                  <small className="og-sp-audience">{localizeStarterPackText(pack.audience, language)}</small>
                </button>
              );
            })}
          </div>
        )}

        {selectedPack && (
          <section className="og-sp-preview" aria-labelledby={`${id}-preview`}>
            <div className="og-sp-preview-head">
              <h2 ref={previewHeading} tabIndex={-1} id={`${id}-preview`}>{localizeStarterPackText(selectedPack.name, language)}</h2>
              <p className="og-hint">{localizeStarterPackText(selectedPack.description, language)}</p>
            </div>

            {selectedPack.id !== active?.packId && components.includes("samples") && <>
              {offerTeam ? <>
                <StarterTeamPanel packId={selectedPack.id} locale={language} organization={current?.name}
                  progress={coverProgress} onContinue={() => preparation.current?.abort()}
                  busy={busy || loading} onStart={() => void applyPack(selectedPack, components, true)}/>
                <details className="og-review-answer">
                  <summary>{t("organization.demo.previewMaterials")}</summary>
                  <CaseReview locale={language} key={selectedPack.id} packId={selectedPack.id}/>
                </details>
              </> : <>
                {!loading && !canStartTeam && <p className="og-hint">{t("organization.demo.teamRequirement")}</p>}
                <CaseReview locale={language} key={selectedPack.id} packId={selectedPack.id}/>
              </>}
            </>}

            {selectedPack.id === "blank" ? (
              <p className="og-sp-blank-note">{t("organization.starterPack.blankNote")}</p>
            ) : (
              <div className="og-sp-components">
                <p className="og-sp-components-label">{t("organization.starterPack.componentsHeading")}</p>
                <ul className="og-sp-component-list">
                  {options.map(({ component, checked, count, items }) => {
                    return (
                      <li key={component} className={`og-sp-component${checked ? " checked" : ""}`}>
                        <label className="og-sp-component-toggle">
                          <input
                            type="checkbox"
                            checked={checked}
                            disabled={busy || !reader.administrator}
                            onChange={() => toggleComponent(component)}
                          />
                          <span className="og-sp-component-title">
                            <strong>{t(`organization.starterPack.component.${component}`)}</strong>
                            <span className="og-dept-badge">{t("organization.starterPack.itemCount", { count })}</span>
                          </span>
                        </label>
                        <small className="og-sp-component-desc">{t(`organization.starterPack.component.${component}.lead`)}</small>
                        {items.length > 0 && (
                          <div className="og-chip-list og-sp-item-chips">
                            {items.map((item) => (
                              <span key={`${component}:${item}`} className="og-sp-item-chip">{item}</span>
                            ))}
                          </div>
                        )}
                      </li>
                    );
                  })}
                </ul>
              </div>
            )}

            <p className="og-sp-safety" role="note">{t("organization.starterPack.safetyNote")}</p>
          </section>
        )}
      </>}

      <div className={inSetup ? "setup-actions" : "og-form-actions"}>
        {!inSetup && !isBlankChoice && current && <span className="og-hint">{t("organization.starterPack.target", { name: current.name, language: localeNames[locale] })}</span>}
        {coverProgress && <Button variant="text" onClick={() => preparation.current?.abort()}>
          {t("organization.starterPack.continueNow")}
        </Button>}
        {later && (
          <button type="button" onClick={later} disabled={busy}>
            {t("workspace.setup.later")}
          </button>
        )}
        {reader.administrator && (
          <button
            type="button"
            className={inSetup ? "primary" : "ad-button primary"}
            disabled={busy || loading || !selectedPack}
            onClick={() => void applyPack(selectedPack, components, withTeam)}
          >
            {busyPack.startsWith("apply:")
              ? coverProgress || t("organization.starterPack.applying")
              : isBlankChoice
                ? t("organization.starterPack.applyBlank")
                : t(withTeam ? "organization.demo.teamStart" : "organization.starterPack.applyAction")}
          </button>
        )}
      </div>
    </div>
  );
}

/** First-run Setup wizard step for O5 Enterprise Starter Packs (platformSteps.starterPack). */
export default function SetupStarterPack({ done, later }: SetupStepProps) {
  return (
    <section className="setup-step">
      <StarterPackManager inSetup onApplied={() => done()} later={later}/>
    </section>
  );
}

/** Standalone Admin console page (Admin › Account › Starter packs) for applying or removing packs. */
export function StarterPackAdminPage({ route }: AdminPageProps) {
  const t = useT();
  const fromCalls = new URLSearchParams(route).get("fromCalls") ?? undefined;
  return (
    <>
      <Heading
        title={t("organization.setup.starterPack.title")}
        lead={t("organization.setup.starterPack.description")}
      />
      <StarterPackManager fromCalls={fromCalls}/>
    </>
  );
}
