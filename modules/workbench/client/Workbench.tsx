import { sessionScope, useSession } from "@open-workspace/client-core/account";
import type { AppPageProps } from "@open-workspace/client-core/apps";
import { capabilityAvailability } from "@open-workspace/client-core/capabilities";
import { PageSurface, SurfaceSearchBox } from "@open-workspace/client-core/frames/PageSurface";
import { useLocale, useT } from "@open-workspace/client-core/i18n";
import { NameSearch, UnifiedSearch } from "@open-workspace/client-core/knowledge";
import { nameFilter } from "@open-workspace/client-core/names";
import { filePath } from "@open-workspace/client-core/shell";
import { LoadingBar } from "@open-workspace/client-core/ui/LoadingBar";
import { isContainer, trashedIds } from "@open-workspace/core/files";
import { lazy, Suspense, useEffect, useMemo, useRef, useState } from "react";
import { Management } from "./Management";
import { useNames, type NamedApp } from "./names";
import { areaOffered } from "./offered";
import { managementSources } from "./responsibilities";
import "./workbench.css";

const Desk = lazy(() => import("./desk/Desk"));

/** The person's desk, and what they are responsible for at `?view=management`. Every other address is the desk, also the one its overview of statistics had. */
export default function Workbench(props: AppPageProps) {
  const session = useSession();
  const manage = new URLSearchParams(props.route.split("?")[1]).get("view") === "management";
  return <WorkbenchPage key={JSON.stringify([sessionScope(session), manage])} {...props} session={session} manage={manage}/>;
}

function WorkbenchPage({ app, files, session, manage }: AppPageProps & { session: ReturnType<typeof useSession>; manage: boolean }) {
  const t = useT();
  const locale = useLocale();
  const [query, setQuery] = useState("");
  const [advanced, setAdvanced] = useState(false);
  const [explore, setExplore] = useState(false);
  const searchForm = useRef<HTMLFormElement>(null);
  const searchInput = useRef<HTMLInputElement>(null);
  /** Whether content can be searched. Unknown at first, and the other search is not shown in the meantime. */
  const [searchable, setSearchable] = useState<boolean>();
  const checkSearch = !manage && !!session?.principal && !session.servicesOff?.includes("knowledge");
  useEffect(() => {
    setSearchable(session === undefined || checkSearch ? undefined : false);
    if (!checkSearch) return;
    let live = true;
    void capabilityAvailability("knowledge.search").then(availability => {
      if (live) setSearchable(availability?.state === "ready");
    }, () => { if (live) setSearchable(false); });
    return () => { live = false; };
  }, [checkSearch, session === undefined]);
  // A program that signed in as a service has no desk and no responsibilities of a person.
  const person = session?.principal?.kind === "person";
  const duties = useMemo(() => managementSources.filter(id => areaOffered(session, id) && (id !== "agents" && id !== "groups" ||
    person && session?.principal?.workspace?.role !== "guest" && !session?.principal?.via)), [session, person]);
  const searching = !manage && (!!query.trim() || explore);
  const { names, loading } = useNames(session, searching);
  const drive = areaOffered(session, "drive");
  const term = query.trim();
  const label = manage ? t("workbench.manage.search") : searchable === false ? t("workbench.search") : t("workspace.search.title");
  /** The loaded names that match, in the order of the apps, whichever answered first. */
  const matching = (text: string, apps: readonly NamedApp[]) => {
    const matches = nameFilter(text, locale);
    return apps.flatMap(app => (names[app] ?? []).filter(({ title }) => matches(title)).map(row => ({ ...row, app: app === "tasks" ? "todos" : app })));
  };
  return <PageSurface mode="workspace" app={app} className="wb-page" chrome={{ bodyClassName: "wb-body" }}
    barSearch={<SurfaceSearchBox label={label} value={query} maxLength={searchable ? 2000 : undefined}
      advanced={searchable ? { open: advanced, active: explore, input: searchInput, toggle() {
        setExplore(!advanced);
        setAdvanced(!advanced);
      } } : undefined}
      onChange={value => {
        setQuery(value);
        if (!value) { setExplore(false); setAdvanced(false); }
      }} onSearch={() => searchForm.current?.requestSubmit()}/>}>
    {manage && session?.principal ? <Management key={JSON.stringify(duties)}
      me={session.principal.user.id} files={files} sources={duties} query={query} clearQuery={() => setQuery("")}/> :
      searching && searchable ? <main>
        <UnifiedSearch files={drive ? files : undefined}
          barSearch={{ query: term, formRef: searchForm, input: searchInput, advanced, setAdvanced, nameMatches: text => matching(text, unindexed) }}
          name={({ anchor }) => {
            if (anchor.kind === "task") return names.tasks?.find(({ href }) => href === "#/tasks/item/" + encodeURIComponent(anchor.taskId))?.title;
            if (anchor.kind === "source") return names.projects?.find(({ href }) => href === anchor.href)?.title;
          }}/>
      </main> :
      searching && searchable === undefined ? <LoadingBar label={t("workbench.loading")}/> :
      searching ? <main>
        <NameSearch query={term} loading={loading} rows={[...matching(term, namedApps), ...(drive ? namedFiles(files, nameFilter(term, locale)) : [])]}/>
      </main> :
      person ? <Suspense fallback={<LoadingBar label={t("workbench.loading")}/>}>
        <Desk requests={duties.includes("requests")} groups={duties.includes("groups")}/>
      </Suspense> :
      session !== undefined ? <main className="wb-main"><p>{t("workbench.noDesk")}</p></main> : null}
  </PageSurface>;
}

/** Every app that is read, and those among them whose names the search of content does not know. */
const namedApps = ["tasks", "calendar", "approvals", "chat", "projects", "groups"] as const;
const unindexed = ["groups", "approvals", "chat"] as const;

function namedFiles(files: AppPageProps["files"], matches: (name: string) => boolean) {
  const trash = trashedIds(files);
  return files.filter(file => matches(file.name) && !trash.has(file.id) && !isContainer(file.kind))
    .sort((a, b) => b.modifiedAt - a.modifiedAt).map(file => ({ file, title: file.name, href: filePath(file), app: "drive" }));
}
