import { adminPrivilegeIds } from "@open-workspace/core/admin-privileges";
import { holdsPrivilege, useAdminGrants } from "@open-workspace/client-core/admin";
import { focusAdminReview } from "@open-workspace/client-core/surface";
import { useEffect, useState } from "react";
import { callCapability } from "@open-workspace/client-core/capabilities";
import { pickLocalized, useLocale, useT } from "@open-workspace/client-core/i18n";
import { LoadingBar } from "@open-workspace/client-core/ui/LoadingBar";
import { errorText } from "@open-workspace/client-core/shell";
import { SelectControl } from "@open-workspace/client-core/ui/Select";
import { displayNumber } from "@open-workspace/client-core/localization";
import { displayDate, type WorkspaceFile } from "@open-workspace/client-core/model";
import { PassageLinks } from "@open-workspace/client-core/knowledge";
import { ImpactDialog } from "./ImpactDialog";
import { useSession } from "@open-workspace/client-core/account";
import { ancestry, fileRef } from "@open-workspace/core/files";
import type { IndexingModule, IndexingState, IndexingTarget, KnowledgeSearchBackend, KnowledgeSearchPage } from "@open-workspace/core/knowledge";

function ScopeSwitch({ workspace, source, place, name, generation = 0, onChanged }: { workspace: string; source: string; place?: IndexingTarget["place"]; name: string; generation?: number; onChanged?(): void }) {
  const t = useT();
  const locale = useLocale();
  const organization = useSession()?.principal?.workspace?.name;
  const [state, setState] = useState<IndexingState>();
  const progress = state?.progress;
  const [revision, refresh] = useState(0);
  const [review, setReview] = useState(false);
  const [pending, setPending] = useState<boolean>();
  const [failure, setFailure] = useState("");
  useEffect(() => {
    let current = true;
    setState(undefined);
    callCapability<IndexingState>("admin.indexing.get", { module: source, place, includeProgress: true }).then(value => {
      if (current) setState(value);
    }, error => { if (current) setFailure(errorText(error)); });
    return () => { current = false; };
  }, [source, place, revision, generation]);
  useEffect(() => {
    if (review || pending !== undefined || !progress?.pending) return;
    const timer = window.setTimeout(() => refresh(value => value + 1), 4000);
    return () => window.clearTimeout(timer);
  }, [review, pending, progress]);
  async function change() {
    if (!state || pending !== undefined) return;
    const enabled = !state.enabled;
    setPending(enabled); setFailure("");
    try {
      setState(await callCapability<IndexingState>("admin.indexing.change", { module: source, place, enabled, expectedVersion: state.version, expectedWorkspace: workspace }));
      onChanged?.();
      if (enabled) refresh(value => value + 1);
    } catch (error) { setFailure(errorText(error)); refresh(value => value + 1); }
    finally { setPending(undefined); setReview(false); }
  }
  return <div className="ad-indexing-switch">
    {!state && !failure && <LoadingBar label={t("admin.loading")}/>}
    <label className="ad-switch"><input type="checkbox" role="switch" checked={state?.enabled ?? false} disabled={!state || pending !== undefined} onChange={() => setReview(true)}/>{name}</label>
    {review && <ImpactDialog title={organization ? t("admin.review.title", { name: organization }) : name} action={t(state?.enabled ? "admin.indexing.stop" : "admin.indexing.start")}
      busy={pending !== undefined} onCancel={() => setReview(false)} onConfirm={() => void change()}>
      {organization && <strong>{name}</strong>}
      <p>{t(state?.enabled ? "admin.indexing.stopHint" : "admin.indexing.startHint")}</p>
    </ImpactDialog>}
    {!state && failure && <button className="ad-button" onClick={() => { setFailure(""); refresh(value => value + 1); }}>{t("admin.review.reload")}</button>}
    {progress && <div className="ad-hint" aria-live="polite">
      <p>{t("admin.indexing.recent")} · {t("admin.task.state.done")} {displayNumber(progress.completed)} · {t("admin.indexing.pending")} {displayNumber(progress.pending)} · {t("admin.task.state.failed")} {displayNumber(progress.failed)}</p>
      {progress.lastCompleted && <p>{t("admin.indexing.completed")} · {displayDate(progress.lastCompleted, locale, { dateStyle: "medium", timeStyle: "medium" })}</p>}
    </div>}
    {state?.enabled && !state.effective && <p role="status">{t("admin.indexing.inherited")}</p>}
    {failure && <p role="alert" className="ad-error">{t(failure)}</p>}
  </div>;
}

/** A place whose indexing has a switch of its own: a folder or shared drive of Drive, a space of Chat. */
type Place = { id: string; label: string };
type PlacePage = { places: Place[]; after?: string };
type Folder = Pick<WorkspaceFile, "id" | "name" | "kind" | "parentId">;
type Conversation = { id: string; kind: string; name: string };

/** Select only folders visible to this caller. Index administration alone grants no access to samples. */
async function driveFolders(files: WorkspaceFile[], words: string, after?: string): Promise<PlacePage> {
  const page = await callCapability<{ files: Folder[]; nextCursor?: string }>("drive.file.search", { query: words, limit: 50, cursor: after });
  const folders = page.files.filter(item => item.kind === "folder" || item.kind === "project");
  // A search can find a new folder before the local catalog refreshes. Never use the administrator's
  // inventory to fill gaps in the caller's own folder tree.
  let visible = files;
  if (folders.some(item => item.parentId && !files.some(file => file.id === item.parentId))) {
    visible = await callCapability<WorkspaceFile[]>("drive.file.list", {});
  }
  const places = folders.map(item => {
    const parent = item.parentId && visible.find(file => file.id === item.parentId);
    const path = parent ? [...ancestry(visible, parent), parent].map(file => file.name) : [];
    return { id: item.id, label: [...path, item.name].join(" / ") };
  });
  return { places, after: page.nextCursor };
}
/** Spaces by name, from the conversations Chat's administration lists: names and members, never messages. */
async function chatSpaces(words: string, after?: string): Promise<PlacePage> {
  const page = await callCapability<Conversation[]>("chat.admin.conversation.list", { limit: 200, ...(after ? { after } : {}) });
  const wanted = words.toLocaleLowerCase();
  return {
    places: page.filter(item => item.kind === "space" && item.name.toLocaleLowerCase().includes(wanted)).map(item => ({ id: item.id, label: item.name })),
    ...(page.length === 200 ? { after: page.at(-1)?.id } : {}),
  };
}

function Places({ load, field, find, none, choose }: { load(words: string, after?: string): Promise<PlacePage>; field: string; find: string; none: string; choose(place: Place): void }) {
  const t = useT();
  const [query, setQuery] = useState(""), [submitted, setSubmitted] = useState("");
  const [rows, setRows] = useState<Place[]>(), [after, setAfter] = useState<string>();
  const [busy, setBusy] = useState(false), [failure, setFailure] = useState("");
  async function search(more: boolean) {
    const words = more ? submitted : query.trim();
    setBusy(true); setFailure("");
    try {
      const page = await load(words, more ? after : undefined);
      setRows(previous => more ? [...(previous ?? []), ...page.places] : page.places);
      setAfter(page.after);
      setSubmitted(words);
    } catch (error) { setFailure(errorText(error)); }
    finally { setBusy(false); }
  }
  return <>
    <form className="ad-filters ad-indexing-search" onSubmit={event => { event.preventDefault(); void search(false); }}>
      <label className="ad-indexing-label"><span>{t(field)}</span><input className="ad-input" value={query} onChange={event => setQuery(event.target.value)}/></label>
      <button type="submit" disabled={busy} className="ad-button">{t(find)}</button>
    </form>
    {failure && <p role="alert" className="ad-error">{t(failure)}</p>}
    {busy && <LoadingBar label={t("admin.loading")}/>}
    {rows && rows.length === 0 && !after && <p role="status">{t(none)}</p>}
    {rows && rows.length > 0 && <ul>{rows.map(row => {
      const label = rows.some(other => other.id !== row.id && other.label === row.label) ? row.label + " · " + row.id : row.label;
      return <li key={row.id}>
        <button className="ad-button" onClick={() => choose({ ...row, label })}>{label}</button>
      </li>;
    })}</ul>}
    {after && <button className="ad-button" disabled={busy} onClick={() => void search(true)}>{t("admin.indexing.more")}</button>}
  </>;
}

function BackendStatus() {
  const t = useT();
  const [state, setState] = useState<KnowledgeSearchBackend>();
  const [revision, refresh] = useState(0);
  const [failure, setFailure] = useState("");
  useEffect(() => {
    let current = true;
    let timer: number | undefined;
    function load() {
      callCapability<KnowledgeSearchBackend>("knowledge.searchbackend.status").then(value => {
        if (!current) return;
        setState(value);
        setFailure("");
        if (value.local?.state === "catching_up") timer = window.setTimeout(load, 3000);
      }, error => { if (current) setFailure(errorText(error)); });
    }
    load();
    return () => { current = false; window.clearTimeout(timer); };
  }, [revision]);
  return <>
    <h3>{t("admin.indexing.build")}</h3>
    {state?.local && <p aria-live="polite">{t(`admin.searchBackend.${state.local.state}`)} {state.local.state !== "fallback_database" && t("admin.searchBackend.statistics", { docs: state.local.docs, lag: state.local.lag, bytes: state.local.diskBytes })}</p>}
    {failure && <p className="ad-error" role="alert">{failure}</p>}
    <button className="ad-button" type="button" onClick={() => refresh(value => value + 1)}>{t("admin.review.reload")}</button>
  </>;
}

function CheckIndex({ source, place, files }: { files: WorkspaceFile[]; source: string; place?: IndexingTarget["place"] }) {
  const t = useT();
  const [query, setQuery] = useState("");
  const [result, setResult] = useState<KnowledgeSearchPage>();
  const [verifiedAt, setVerifiedAt] = useState<number>();
  const locale = useLocale();
  const [searchError, setSearchError] = useState("");
  const [busy, setBusy] = useState(false);
  async function search() {
    if (!query.trim() || busy) return;
    setResult(undefined);
    setSearchError("");
    setBusy(true);
    try {
      const page = await callCapability<KnowledgeSearchPage>("knowledge.search", {
        query: query.trim(), ranking: "keyword", ...(place ? { place } : { module: source }), limit: 5,
      });
      setResult(page);
      if (page.passages.length) setVerifiedAt(Date.now());
    } catch (error) { setSearchError(errorText(error)); }
    finally { setBusy(false); }
  }
  return <>
    <h3>{t("admin.indexing.verify")}</h3>
    <p>{t("admin.indexing.readable")}</p>
    <form className="ad-filters ad-indexing-search" onSubmit={event => { event.preventDefault(); void search(); }}>
      <label className="ad-indexing-label">{t("admin.indexing.example")}
        <input className="ad-input" type="search" maxLength={2000} disabled={busy} value={query} onChange={event => { setQuery(event.target.value); setResult(undefined); }}/>
      </label>
      <button className="ad-button primary" type="submit" disabled={busy || !query.trim()}>{t(searchError ? "admin.review.reload" : "admin.indexing.search")}</button>
    </form>
    {busy && <LoadingBar label={t("admin.loading")}/>}
    {verifiedAt && <p className="ad-hint" aria-live="polite">{t("admin.indexing.verified")} · {displayDate(verifiedAt, locale, { dateStyle: "medium", timeStyle: "medium" })}</p>}
    {searchError && <p className="ad-error" role="alert">{searchError}</p>}
    {result && (result.passages.length ? <PassageLinks passages={result.passages} files={files} newTab highlight={query}/> : <p>{t("admin.indexing.noHit")}</p>)}
  </>;
}

export default function Indexing({ workspace, files, standalone = false }: { workspace: string; files: WorkspaceFile[]; standalone?: boolean }) {
  const t = useT();
  const locale = useLocale();
  const grants = useAdminGrants();
  const listSpaces = !grants || holdsPrivilege(grants, adminPrivilegeIds.chatSpacesManage);
  const [modules, setModules] = useState<IndexingModule[]>(), [source, setSource] = useState("");
  const [attempt, retry] = useState(0);
  const [generation, setGeneration] = useState(0);
  const [folder, setFolder] = useState<{ name: string; place: NonNullable<IndexingTarget["place"]> }>();
  const [failure, setFailure] = useState("");
  useEffect(() => {
    let current = true;
    setFailure("");
    callCapability<IndexingModule[]>("admin.indexing.modules", {}).then(items => {
      // Drive is in every installation and opens first; the other sources follow in the list.
      if (current) { setModules(items); setSource((items.find(item => item.module === "drive") ?? items[0])?.module ?? ""); }
    }, error => { if (current) setFailure(errorText(error)); });
    return () => { current = false; };
  }, [attempt]);
  const name = (id: string) => {
    const display = modules?.find((item) => item.module === id)?.display;
    return pickLocalized(display?.name ?? id, display?.translations, locale, `admin.module.${id}`);
  };
  return <section className="ad-section" aria-label={t("admin.indexing.title")}>
    {!standalone && <h2>{t("admin.indexing.title")}</h2>}
    <p className="ad-lead">{t("admin.indexing.steps")}</p>
    {failure && <p role="alert" className="ad-error">{t(failure)}</p>}
    {!modules && !failure && <LoadingBar label={t("admin.loading")}/>}
    {!modules && failure && <button type="button" className="ad-button" onClick={() => retry(value => value + 1)}>{t("admin.review.reload")}</button>}
    <div className="ad-card ad-indexing-panel">
      <h3 ref={focusAdminReview} tabIndex={-1}>{t("admin.indexing.connect")}</h3>
      {modules && modules.length > 1 && <label className="ad-indexing-source"><span>{t("admin.indexing.source")}</span><SelectControl className="ad-input" value={source} onChange={event => { setFolder(undefined); setSource(event.target.value); }}>
        {modules.map(item => <option key={item.module} value={item.module}>{name(item.module)}</option>)}
      </SelectControl></label>}
      {source && grants && <h3>{t("admin.indexing.build")}</h3>}
      {source && <ScopeSwitch key={source} workspace={workspace} source={source} onChanged={() => setGeneration(value => value + 1)} name={t("admin.indexing.whole", { source: name(source) })}/>}
      {source === "drive" && <Places key="drive-places" load={(words, after) => driveFolders(files, words, after)} field="admin.indexing.folder" find="admin.indexing.find" none="admin.indexing.noPlaces"
        choose={row => setFolder({ name: row.label, place: fileRef(workspace, row.id) })}/>}
      {source === "chat" && listSpaces && <Places key="chat-places" load={chatSpaces} field="admin.indexing.space" find="admin.indexing.findSpaces" none="admin.indexing.noSpaces"
        choose={row => setFolder({ name: row.label, place: { workspace, type: "chat.conversation", id: row.id } })}/>}
      {folder && <ScopeSwitch key={folder.place.id} generation={generation} workspace={workspace} source={source} place={folder.place} onChanged={() => setGeneration(value => value + 1)} name={t("admin.indexing.place", { name: folder.name })}/>}
      {source && !grants && <BackendStatus key={"backend:" + source + ":" + (folder?.place.id ?? "") + ":" + generation}/>}
      {source && <CheckIndex key={source + ":" + (folder?.place.id ?? "") + ":" + generation} source={source} place={folder?.place} files={files}/>}
    </div>
  </section>;
}
