import { focusAdminReview } from "@open-workspace/client-core/surface";
import { useEffect, useRef, useState } from "react";
import { routes } from "@open-workspace/core/api";
import { ImpactDialog } from "./ImpactDialog";
import { refreshSession, useSession } from "@open-workspace/client-core/account";
import type { AdminPage, AdminSection } from "@open-workspace/client-core/admin";
import { translateText, useLocale, useT } from "@open-workspace/client-core/i18n";
import { LoadingBar } from "@open-workspace/client-core/ui/LoadingBar";
import { Search } from "@open-workspace/client-core/ui/icons";
import { TextField } from "@open-workspace/client-core/ui/TextField";
import { errorText } from "@open-workspace/client-core/shell";

/*
 * The console's skeleton, after Google's: the pages each section has there. A page nothing here has built yet is kept
 * in its place, greyed, and says which work package brings it; the module that builds it contributes a page with
 * the same id (platform/client-core/src/admin.ts), which takes the place of this one. Each module's settings are
 * pages too: under Apps, and the server's own under Account.
 */

/** A page of the console as the navigation shows it. */
export interface Entry {
  id: string;
  section: AdminSection;
  name: string;
  order: number;
  /** Where it opens. */
  href: string;
  /** Not built: the work package that brings it, or "" when none is planned yet. */
  planned?: string;
  /** The namespace of its name's translation. */
  messages: string;
}

/** The pages Google's console has that nothing here has built yet, with the work package that brings each. */
const placeholders: Omit<Entry, "href" | "messages">[] = [
  { id: "organization.users", section: "directory", name: "Users", order: 10, planned: "W4" },
  { id: "organization.groups", section: "directory", name: "Groups", order: 20, planned: "W4" },
  // Groups are what directories carry, so the organization has no tree of departments (modules/organization).
  { id: "organization.units", section: "directory", name: "Organizational units", order: 30, planned: "" },
  { id: "calendar.resources", section: "directory", name: "Buildings and resources", order: 40, planned: "P1" },
  { id: "devices.endpoints", section: "devices", name: "Mobile and endpoints", order: 10, planned: "" },
  { id: "identity.authentication", section: "security", name: "Authentication", order: 10, planned: "" },
  { id: "authorization.access", section: "security", name: "Access and data control", order: 20, planned: "W5" },
  { id: "console.audit", section: "reporting", name: "Audit and investigation", order: 10, planned: "W7" },
  { id: "console.reports", section: "reporting", name: "Reports", order: 20, planned: "" },
  { id: "console.billing", section: "billing", name: "Subscriptions", order: 10, planned: "" },
  { id: "console.roles", section: "account", name: "Admin roles", order: 20, planned: "W4" },
  { id: "localization.settings", section: "account", name: "Language and region", order: 30, planned: "G2" },
  { id: "region.settings", section: "account", name: "Data regions", order: 40, planned: "G9" },
];

/** The console's own built pages besides the settings. */
export const overview = { id: "console.apps", section: "apps" as const, name: "Overview", order: 0 };

const sectionNames: Record<AdminSection, string> = {
  directory: "Directory", devices: "Devices", apps: "Apps", connections: "Connections", security: "Security", reporting: "Reporting", billing: "Billing", account: "Account",
};
export const sectionName = (section: AdminSection) => translateText(`admin.section.${section}`, sectionNames[section]);
export const entryName = (entry: Pick<Entry, "id" | "name" | "messages">) => translateText(`${entry.messages}.admin.${entry.id}.name`, entry.name);

/**
 * Every page of the console, by section: what modules contribute, the console's own, each module's settings, and the
 * placeholders nothing has replaced. `settings` names the modules that declare settings, with their names. For someone
 * given an admin role (`role`), `contributed` and `settings` are already the ones the role reaches, and what is left is
 * the overview, when the role turns services on and off.
 */
export function entries(contributed: AdminPage[], settings: { module: string; name: string }[], role?: { overview: boolean }): Entry[] {
  // A module that contributes its settings page itself (`<module>.settings`) has one entry, its own, and the console
  // draws the module's settings under what the page shows.
  const own = new Set(contributed.map((page) => page.id));
  const managed = new Set(contributed.map(settingsModuleOf));
  // When both pages are available the shared profile editor is reached from the agent page.
  const agents = contributed.some(page => `#/admin/p/${page.id}` === "#/admin/p/copilot.agents");
  const listed = contributed.filter(page => !page.unlisted && !(agents && `#/admin/p/${page.id}` === "#/admin/p/identity.sharedagents"));
  const all: Entry[] = [
    ...(!role || role.overview ? [{ ...overview, href: `#/admin/p/${overview.id}`, messages: "admin" }] : []),
    ...settings.filter(({ module }) => !managed.has(module)).map(({ module, name }, index) => module === "workspace" || module === "localization"
      ? { id: `${module}.settings`, section: "account" as const, name, order: module === "workspace" ? 10 : 30, href: `#/admin/${module}`, messages: "admin" }
      : { id: `${module}.settings`, section: "apps" as const, name, order: module === "copilot" ? 32 : 100 + index, href: `#/admin/${module}`, messages: "admin" }),
    ...listed.map((page) => ({ id: page.id, section: page.section, name: page.name, order: page.order, href: `#/admin/p/${page.id}`, messages: page.messages })),
  ];
  for (const placeholder of role ? [] : placeholders) {
    if (!own.has(placeholder.id) && !all.some((entry) => entry.id === placeholder.id)) all.push({ ...placeholder, href: `#/admin/p/${placeholder.id}`, messages: "admin" });
  }
  return all.sort((left, right) => left.order - right.order);
}

/** The id of the page a module's settings are on, which a module contributes to put something of its own above them. */
export const settingsPageOf = (module: string) => `${module}.settings`;
/** A module can place its settings inside its own tabbed page or above the standard form. */
export function settingsModuleOf(page: AdminPage) {
  if (page.settingsInPage) return page.id.split(".")[0];
  return page.id.endsWith(".settings") ? page.id.slice(0, -".settings".length) : undefined;
}

/** The page of a part of the console that is not built yet. */
export function Planned({ entry }: { entry: Entry }) {
  const t = useT();
  return <>
    <h1>{entryName(entry)}</h1>
    <p className="ad-lead">{t("admin.planned.lead")}</p>
    <p className="ad-message">{entry.planned ? t("admin.planned.comesWith", { package: entry.planned }) : t("admin.planned.notPlanned")}</p>
  </>;
}

/** A module as the host's list of modules answers it. */
export interface Listed { id: string; name?: string; translations?: Record<string, string>; version: string; state: "running" | "not_loaded" | "planned"; on?: boolean; essential?: boolean; revision: string; requires: string[]; provides: string[] }

export function visibleServices(listed: Listed[]) {
  // The files service represents Drive here, including the Team Drive runtime and its events.
  return listed.some(({ id }) => id === "files") ? listed.filter(({ id }) => id !== "drive") : listed;
}

const call = (address: string, input: object) => fetch(address, { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify(input), cache: "no-store" });

/**
 * Apps › Overview: every service this server has, whether the server runs it, and whether the organization's people
 * have it, as Google's console lists its services with their status. An administrator turns a service on or off for
 * the organization here (EXT-11); the ones every other stands on stay on.
 */
export function Overview() {
  const t = useT();
  const locale = useLocale();
  const serviceName = (module: Listed) => module.translations?.[locale] ?? module.name ?? module.id;
  const [filter, setFilter] = useState("");
  const workspace = useSession()?.principal?.workspace;
  const submitting = useRef(false);
  const [review, setReview] = useState<Listed>();
  const [modules, setModules] = useState<Listed[]>();
  const [failure, setFailure] = useState<string>();
  const [busy, setBusy] = useState<string>();
  const load = () => call(routes.capability("workspace.module.list"), {})
    .then(async (response) => {
      if (!response.ok) throw new Error(t("admin.noServer"));
      const listed = await response.json() as Listed[];
      if (listed.some(item => item.state === "running" && !item.revision)) throw new Error(t("admin.conflict"));
      setModules(listed);
      setFailure(undefined);
      return listed;
    })
    .catch((error: unknown) => {
      setModules(undefined);
      setFailure(errorText(error));
    });
  // eslint-disable-next-line react-hooks/exhaustive-deps
  useEffect(() => void load(), []);
  async function turn(module: Listed, on: boolean) {
    if (submitting.current || !module.revision) return;
    submitting.current = true;
    setBusy(module.id);
    setFailure(undefined);
    try {
      const response = await call(routes.capability("workspace.module.turn"), { module: module.id, on, expectedRevision: module.revision });
      if (response.status === 409) throw new Error(t("admin.conflict"));
      if (!response.ok) throw new Error((await response.json().catch(() => ({}))).message ?? response.statusText);
      // The launcher follows what the session says the organization has.
      await refreshSession();
      const current = await load();
      if (current && current.find(item => item.id === module.id)?.on !== on) setFailure(t("admin.conflict"));
    } catch (error) {
      if (await load()) setFailure(errorText(error));
    } finally {
      setReview(undefined);
      setBusy(undefined);
      submitting.current = false;
    }
  }
  const words = filter.trim().toLocaleLowerCase(locale);
  const dependents = modules?.filter(item => item.id !== review?.id && item.state === "running" && item.on && item.requires.some(key => review?.provides.includes(key)));
  const matches = modules && visibleServices(modules).filter(module => serviceName(module).toLocaleLowerCase(locale).includes(words) || module.id.includes(words));
  const order = { running: 0, not_loaded: 1, planned: 2 };
  return <>
    <h1>{entryName({ ...overview, messages: "admin" })}</h1>
    <p className="ad-lead">{t("admin.overview.lead")}</p>
    <p>{workspace?.name}</p>
    {failure && <p className="ad-message" role="alert">{failure} <button type="button" className="ad-button" onClick={() => void load()}>{t("admin.review.reload")}</button></p>}
    {review && <ImpactDialog title={t("admin.review.title", { name: workspace?.name ?? serviceName(review) })}
      busy={Boolean(busy)} action={t("admin.review.disable", { name: serviceName(review) })}
      onCancel={() => setReview(undefined)} onConfirm={() => void turn(review, false)}>
      <strong>{serviceName(review)} · {t("admin.overview.offForEveryone")}</strong>
      <p>{t("admin.review.jobs")}</p>
      <p>{t("admin.review.consumers", { names: dependents?.map(serviceName).join(", ") || t("admin.review.none") })}</p>
    </ImpactDialog>}
    {!failure && !modules && <LoadingBar label={t("admin.loading")}/>}
    {modules && <div className="ad-filter-input">
      <Search size={20}/>
      <TextField inputRef={focusAdminReview} type="search" aria-label={t("admin.overview.filter")} placeholder={t("admin.overview.filter")}
        value={filter} onChange={event => setFilter(event.target.value)}/>
    </div>}
    {matches?.length === 0 && <p className="ad-message" role="status">{t("admin.overview.empty")}</p>}
    {matches && matches.length > 0 && <div className="ad-scroll"><table className="ad-table ad-records ad-overview-table">
      <thead><tr><th>{t("admin.overview.service")}</th><th>{t("admin.overview.status")}</th><th>{t("admin.overview.organization")}</th><th>{t("admin.overview.version")}</th></tr></thead>
      <tbody>
        {matches.sort((left, right) => order[left.state] - order[right.state] || serviceName(left).localeCompare(serviceName(right), locale)).map((module) =>
          <tr key={module.id} className={module.state === "planned" ? "planned" : undefined}>
            <td ref={focusAdminReview} tabIndex={-1} data-review-control={module.id} className="ad-record-title" aria-label={serviceName(module)}>{serviceName(module)}<code className="ad-service-id">{module.id}</code></td>
            <td className="ad-record-status"><span className={`ad-status ${module.state}`}>{t(`admin.status.${module.state}`)}</span></td>
            <td>{module.state === "running" && <label className="ad-switch" title={module.essential ? t("admin.overview.essential") : undefined}>
              <input type="checkbox" role="switch" aria-label={t("admin.overview.turn", { service: serviceName(module) })}
                checked={module.on !== false} disabled={module.essential || busy !== undefined} onChange={() => module.on === false ? void turn(module, true) : setReview(module)}/>
              <span>{module.on === false ? t("admin.overview.offForEveryone") : t("admin.overview.onForEveryone")}</span>
            </label>}{module.essential && <p className="ad-hint">{t("admin.overview.essential")}</p>}</td>
            <td data-label={t("admin.overview.version")}>{module.state === "planned" ? "" : module.version}</td>
          </tr>)}
      </tbody>
    </table></div>}
  </>;
}
