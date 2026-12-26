import { pendingButton } from "./ui/usePendingAction";
import { AgentEntryMark } from "./AgentEntryMark";
import { LoadingBar } from "./ui/LoadingBar";
import { Select } from "./ui/Select";
import { displayDate, type WorkspaceFile } from "./model";
import { Fragment, useEffect, useId, useMemo, useRef, useState, type ReactNode } from "react";
import { FILE_RESOURCE_TYPE, isContainer } from "@open-workspace/core/files";
import { passageAnchorHref } from "@open-workspace/core/anchors";
import { conversationRoute, isInternalRoute } from "@open-workspace/core/navigation";
import type { KnowledgeAnswer, KnowledgePassage, KnowledgeSearchInput, KnowledgeSearchPage } from "@open-workspace/core/knowledge";
import type { ResourceRef } from "@open-workspace/core/resource";
import { changeFilters, defaults, fileConstraints, searchCatalog, searchRequest, type SearchFilters } from "./search-filters";
import { FileMark, SearchControls, sourceIcon, sourceLabel, type SearchSource } from "./SearchControls";
import { nameFilter } from "./names";
import { composing } from "./text";
import { AiReportProblemMenu } from "./AiReportProblemItem";
import { appById, describe } from "./apps";
import { callCapability } from "./capabilities";
import { useModelFeature } from "./offered-apps";
import { useLocale, useT } from "./i18n";
import { displayNumber, displayTimeZone } from "./localization";
import { uploadFormatLabel, uploadIcon } from "./uploads";
import { errorText, filePath, Modal, ProductIcon } from "./shell";
import { Search, Star, X } from "./ui/icons";
import { loadSkinPart } from "./interface";

import "./search.css";

void loadSkinPart("knowledge");


export function passageHref(passage: KnowledgePassage) {
  const { anchor, resource } = passage;
  if (anchor.kind === "minutes" || anchor.kind === "source") return anchor.href.startsWith("#") && isInternalRoute(anchor.href.slice(1)) ? anchor.href : undefined;
  if (anchor.kind === "message") return "#" + conversationRoute(anchor.conversation, anchor.thread, resource.id);
  return passageAnchorHref(resource, anchor, { passageId: passage.id, revision: passage.revision });
}

function columnName(column: number) {
  let label = "";
  for (let n = column + 1; n > 0; n = Math.floor((n - 1) / 26)) label = String.fromCharCode(65 + (n - 1) % 26) + label;
  return label;
}

function highlightedSnippet(text: string, query?: string): ReactNode {
  const trimmed = query?.trim();
  if (!trimmed) return text;
  const terms = [...new Set(trimmed.split(/\s+/))].slice(0, 8);
  if (!terms.length) return text;
  const escaped = terms.map(term => term.replace(/[.*+?^${}()|[\]\\]/g, "\\$&"));
  const pattern = new RegExp(`(${escaped.join("|")})`, "gi");
  const parts = text.split(pattern);
  if (parts.length <= 1) return text;
  return parts.map((part, idx) => idx % 2 === 1 ? <mark key={idx}>{part}</mark> : <Fragment key={idx}>{part}</Fragment>);
}

export function PassageLinks({ passages, files, name, newTab, highlight, action, compact }: {
  passages: KnowledgePassage[];
  files?: WorkspaceFile[];
  name?(source: KnowledgePassage): string | undefined;
  newTab?: boolean;
  highlight?: string;
  compact?: boolean;
  action?(source: KnowledgePassage): ReactNode;
}) {
  const t = useT();
  const locale = useLocale();
  const catalog = useMemo(() => files && new Map(files.map(file => [file.id, file])), [files]);
  return <ol className="ws-sources">{passages.map(source => {
    const { anchor } = source;
    const moduleId = source.resource.type.split(".")[0];
    const badge = sourceLabel(moduleId, source.resource.type, t);
    const file = source.resource.type === FILE_RESOURCE_TYPE ? catalog?.get(source.resource.id) : undefined;
    const href = file && isContainer(file.kind) ? filePath(file) : passageHref(source);
    const Upload = file?.kind === "upload" ? uploadIcon(file) : undefined;
    const knownTitle = name?.(source) ?? file?.name;
    const label = knownTitle ?? badge ?? t("workspace.search.openSource");
    const position = anchor.kind === "cell" ? columnName(anchor.column) + (anchor.row + 1)
      : anchor.kind === "range" ? columnName(anchor.startColumn) + (anchor.startRow + 1) + "–" + columnName(anchor.endColumn) + (anchor.endRow + 1)
      : anchor.kind === "page" ? t("workspace.search.page", { number: anchor.page })
      : anchor.kind === "outsideRecord" ? (anchor.field ? `${anchor.recordId} · ${anchor.field}` : anchor.recordId)
      : anchor.kind === "minutes" || anchor.kind === "transcriptSegment" ? Math.floor(anchor.startMs / 60000) + ":" + String(Math.floor(anchor.startMs / 1000) % 60).padStart(2, "0") : "";
    const when = source.updatedAt > 0 ? displayDate(source.updatedAt, locale, { dateStyle: "medium" }) : "";
    if (compact) {
      const first = source.text.split("\n", 1)[0].trim();
      const title = knownTitle ?? (first && first.length <= 120 ? first : badge);
      const snippet = first === title ? source.text.slice(source.text.indexOf(first) + first.length).trim() : source.text;
      return <Result key={source.id} title={title} href={href} newTab={newTab} file={file} app={moduleId} badge={badge}
        position={position} when={when} query={highlight} snippet={snippet} action={action?.(source)}/>;
    }
    return <li key={source.id} className="ws-result-card">
      <div className="ws-result-head">
        {Upload ? <Upload size={20}/> : <ProductIcon kind={file?.kind ?? moduleId} size={20}/>}
        {label !== badge && <span className="ws-result-badge">{badge}</span>}
        {href ? <a href={href} target={newTab ? "_blank" : undefined} rel={newTab ? "noopener noreferrer" : undefined}>{label}{position && " · " + position}</a>
          : <strong>{label}{position && " · " + position}</strong>}
        {when && <span className="ws-result-meta">{when}</span>}
        {action?.(source)}
      </div>
      <blockquote className="ws-result-snippet" dir="auto">{highlightedSnippet(source.text, highlight)}</blockquote>
    </li>;
  })}</ol>;
}

export interface NameMatch {
  title: string;
  href: string;
  app: string;
  /** What it is, where the name of its app does not say it. */
  badge?: string;
  file?: WorkspaceFile;
}

function Result({ file, app, title, href, badge, position, when, query, snippet, newTab, action }: Omit<NameMatch, "href"> & {
  href?: string; position?: string; when?: string; query?: string; snippet?: string; newTab?: boolean; action?: ReactNode;
}) {
  const kind = file?.kind === "upload" ? uploadFormatLabel(file) : file && describe(file.kind).label;
  const text = <bdi>{highlightedSnippet(title, query)}</bdi>;
  return <li className="ws-hit">
    {file ? <FileMark kind={file.kind} file={file}/> : <ProductIcon kind={sourceIcon(app)} size={20}/>}
    <div className="ws-copy">
      <div>
        {href ? <a href={href} aria-label={title} target={newTab ? "_blank" : undefined} rel={newTab ? "noopener noreferrer" : undefined}>{text}</a>
          : <strong>{text}</strong>}
        {file?.starred && <Star size={16} filled aria-hidden/>}
        {position && <small>{position}</small>}
      </div>
      {snippet && <blockquote className="ws-result-snippet" dir="auto">{highlightedSnippet(snippet, query)}</blockquote>}
    </div>
    <span className="ws-kind">{kind ?? badge}</span>
    {when && <span className="ws-when">{when}</span>}
    {action}
  </li>;
}

function NameResults({ rows, query, newTab, first = 5 }: { rows: NameMatch[]; query: string; newTab?: boolean; first?: number }) {
  const t = useT(), locale = useLocale();
  const [limit, setLimit] = useState(first);
  return <section className="ws-group" aria-label={t("workspace.search.names")}>
    <div className="ws-heading"><h3>{t("workspace.search.names")}</h3><span>{displayNumber(rows.length)}</span></div>
    <ol className="ws-sources">{rows.slice(0, limit).map(row =>
      <Result key={row.href} {...row} badge={row.badge ?? sourceLabel(row.app, "", t)} query={query} newTab={newTab}
        when={row.file && displayDate(row.file.modifiedAt, locale, { dateStyle: "medium" })}/>)}</ol>
    {rows.length > limit && <button type="button" className="text-button" onClick={() => setLimit(limit + 12)}>{t("workspace.search.moreNames")}</button>}
  </section>;
}

function NothingFound() {
  const t = useT();
  return <div className="ws-empty" role="status">
    <Search size={48} aria-hidden/><strong>{t("workspace.search.empty")}</strong><span>{t("workspace.search.tryAgain")}</span>
  </div>;
}

type Place = { place?: ResourceRef; module?: string; label: string };

interface SearchBodyProps {
  files?: WorkspaceFile[];
  initial?: string;
  scope?: Place;
  name?(source: KnowledgePassage): string | undefined;
  newTab?: boolean;
  zone?: string;
  inputRef?: React.RefObject<HTMLInputElement | null>;
  barSearch?: {
    query: string;
    formRef: React.RefObject<HTMLFormElement | null>;
    input: React.RefObject<HTMLInputElement | null>;
    nameMatches?(query: string): NameMatch[];
    advanced: boolean;
    setAdvanced(open: boolean): void;
  };
  action?(source: KnowledgePassage): ReactNode;
}

interface Results extends KnowledgeSearchPage {
  request: KnowledgeSearchInput;
  filters: SearchFilters;
}

// The Workbench field lives in the shell, outside the search page. Keep ordinary Tab and link
// activation intact while letting either field reach the results directly.
function useResultNavigation(input: React.RefObject<HTMLInputElement | null>, list: React.RefObject<HTMLDivElement | null>) {
  useEffect(() => {
    const field = input.current, region = list.current;
    if (!field || !region) return;
    function move(event: KeyboardEvent) {
      if (region?.inert || composing(event) || event.altKey || event.ctrlKey || event.metaKey || event.shiftKey) return;
      if (event.key !== "ArrowDown" && event.key !== "ArrowUp") return;
      const links = [...region!.querySelectorAll<HTMLAnchorElement>(".ws-hit a")];
      const index = links.findIndex(link => link === event.target);
      if (index < 0 && event.target !== field) return;
      const next = event.key === "ArrowDown" ? links[index + 1] : index === 0 ? field : links[index - 1];
      if (next) { event.preventDefault(); next.focus(); }
    }
    field.addEventListener("keydown", move);
    region.addEventListener("keydown", move);
    return () => { field.removeEventListener("keydown", move); region.removeEventListener("keydown", move); };
  }, [input, list]);
}

function SearchBody({ files, initial = "", scope, name, newTab, zone = displayTimeZone(), inputRef, barSearch, action }: SearchBodyProps) {
  const t = useT(), locale = useLocale();
  const [words, setQuery] = useState(initial), [local, setLocal] = useState(Boolean(scope));
  const query = (barSearch?.query ?? words).trim();
  const [advanced, setAdvanced] = useState(false);
  const [filters, setFilters] = useState(defaults);
  const [sources, setSources] = useState<SearchSource[]>([]);
  const [results, setResults] = useState<Results>();
  const [answer, setAnswer] = useState<KnowledgeAnswer>();
  const [busy, setBusy] = useState<"sources" | "answer">();
  const [error, setError] = useState<{ message: string; retry: "search" | "more" | "answer" }>();
  const turn = useRef(0);
  const pending = useRef<AbortController>(undefined);
  const timer = useRef<number>(undefined);
  const ownInput = useRef<HTMLInputElement>(null);
  const list = useRef<HTMLDivElement>(null);
  const input = inputRef ?? barSearch?.input ?? ownInput;
  useResultNavigation(input, list);
  const canAnswer = useModelFeature("knowledge.answer");
  const Identity = appById("agent")?.Identity;
  const fullPage = !inputRef;
  const place = local ? scope?.place : undefined;
  const module = local ? scope?.module : undefined;
  const visibleSources = sources.filter(source => !module || module === source.module);
  // The whole file catalog cannot stand in for the contents of a particular folder or meeting.
  const drive = !place && visibleSources.some(source => source.type === FILE_RESOURCE_TYPE) ? files : undefined;
  const catalog = useMemo(() => searchCatalog(drive ?? [], filters, zone),
    [drive, files, filters.kind, filters.location, filters.starred, filters.owner, zone]);
  const invalid = filters.date === "custom" && Boolean(filters.from && filters.to && filters.from > filters.to);
  const namesOnly = filters.titleOnly || filters.kind === "folder";
  const browse = Boolean(drive && !query && filters.type === FILE_RESOURCE_TYPE && !filters.field && !filters.person.trim());
  const canRun = !invalid && Boolean(query || browse);

  function cancel() {
    ++turn.current;
    window.clearTimeout(timer.current);
    pending.current?.abort();
  }

  async function runSearch(cursor?: string) {
    if (!canRun) return;
    cancel();
    const run = turn.current;
    const controller = new AbortController();
    pending.current = controller;
    setBusy("sources"); setError(undefined); setAnswer(undefined);
    try {
      const request = cursor && results ? results.request : { ...searchRequest(query, filters, zone), place, module };
      // Knowledge pages are permission checked. A file filter can empty a page, so keep its cursor
      // and never treat a page with a continuation as a negative answer.
      const page: KnowledgeSearchPage = namesOnly || !query ? { passages: [] }
        : await callCapability("knowledge.search", { ...request, cursor, limit: fileConstraints(filters) ? 100 : request.limit }, { signal: controller.signal });
      if (run !== turn.current) return;
      setResults(prior => ({ ...page, request, filters, passages: cursor ? [...prior?.passages ?? [], ...page.passages] : page.passages }));
    } catch (e) {
      if (run === turn.current) {
        if (!cursor) setResults(undefined);
        setError({ message: errorText(e), retry: cursor ? "more" : "search" });
      }
    } finally { if (run === turn.current) setBusy(undefined); }
  }

  useEffect(() => {
    const controller = new AbortController();
    void callCapability<{ sources: SearchSource[] }>("knowledge.source.list", {}, { signal: controller.signal })
      .then(page => setSources(page.sources), () => {});
    return () => controller.abort();
  }, []);

  useEffect(() => {
    cancel();
    setBusy(undefined); setError(undefined); setAnswer(undefined);
    if (!canRun) { setResults(undefined); return; }
    // Debounce typing in either entry point. Enter bypasses the delay and cancels the scheduled request.
    timer.current = window.setTimeout(() => void runSearch(), 250);
    return cancel;
  }, [query, filters, place?.id, module, zone, browse]);

  const current = results && results.filters === filters && results.request.query === query;
  const passages = useMemo(() => {
    if (!results) return [];
    const filtered = fileConstraints(results.filters)
      ? results.passages.filter(item => item.resource.type === FILE_RESOURCE_TYPE && catalog.has(item.resource.id))
      : results.passages;
    if (!fullPage) return filtered;
    // The title is already the link on a body hit. Prefer its precise anchor and retain distinct passages.
    const title = (item: KnowledgePassage) => item.anchor.kind === "file" && item.text === catalog.get(item.resource.id)?.name;
    const content = new Set(filtered.filter(item => item.resource.type === FILE_RESOURCE_TYPE && !title(item)).map(item => item.resource.id));
    return filtered.filter(item => item.resource.type !== FILE_RESOURCE_TYPE || !content.has(item.resource.id) || !title(item));
  }, [results, catalog, fullPage]);

  const names = useMemo((): NameMatch[] => {
    if (!results || !drive) return [];
    const { request } = results;
    if (request.field || request.person || (request.type && request.type !== FILE_RESOURCE_TYPE)) return [];
    const found = new Set(passages.filter(item => item.resource.type === FILE_RESOURCE_TYPE).map(item => item.resource.id));
    const matches = nameFilter(request.query, locale);
    const matched: WorkspaceFile[] = [];
    for (const file of catalog.values()) {
      if (found.has(file.id) || (request.from !== undefined && file.modifiedAt < request.from)
        || (request.to !== undefined && file.modifiedAt >= request.to) || !matches(file.name)) continue;
      matched.push(file);
    }
    return matched.sort((a, b) => b.modifiedAt - a.modifiedAt).map(file => ({
      file, title: file.name, href: filePath(file), app: "drive", badge: describe(file.kind).label,
    }));
  }, [results, passages, drive, catalog, locale]);
  const request = results?.request;
  const otherNames = request && !request.type && !request.field && !request.person && request.from === undefined && request.to === undefined
    ? barSearch?.nameMatches?.(request.query) : undefined;
  const rows = otherNames?.length ? names.concat(otherNames) : names;

  async function ask() {
    if (!canAnswer || !current || !passages.length) return;
    const run = ++turn.current;
    setBusy("answer"); setAnswer(undefined); setError(undefined);
    try {
      const { query: question, ...constraints } = results.request;
      const result = await callCapability<KnowledgeAnswer>("knowledge.answer", {
        ...constraints, question,
        evidence: passages.slice(0, constraints.limit).map(({ id, revision }) => ({ id, revision })),
      });
      if (run === turn.current) setAnswer(result);
    } catch (e) {
      if (run === turn.current) {
        const stale = ["precondition_failed", "not_found", "forbidden"].includes((e as { code?: string }).code ?? "");
        if (stale) setResults(undefined);
        setError({ message: errorText(e), retry: stale ? "search" : "answer" });
      }
    } finally { if (run === turn.current) setBusy(undefined); }
  }

  const showAdvanced = barSearch?.advanced ?? advanced;
  const toggleAdvanced = barSearch?.setAdvanced ?? setAdvanced;
  return <>
    <form ref={barSearch?.formRef} onSubmit={event => {
      event.preventDefault();
      if (canRun) { toggleAdvanced(false); void runSearch(); }
      input.current?.focus();
    }}>
      {!barSearch && <div className="ws-query">
        <Search size={20} aria-hidden/>
        <input type="search" ref={input} value={words} maxLength={2000} aria-label={t("workspace.search.query")}
          placeholder={t("workspace.search.query")} onChange={e => setQuery(e.target.value)}/>
        <button type="submit">{t("workspace.search.run")}</button>
      </div>}
      {scope && <Select label={t("workspace.search.scope")} value={local ? "place" : "workspace"}
        onChange={e => { setFilters(defaults); setLocal(e.target.value === "place"); setResults(undefined); }}>
        <option value="place">{scope.label}</option><option value="workspace">{t("workspace.search.workspace")}</option>
      </Select>}
      <SearchControls sources={visibleSources} files={drive}
        filters={filters} advanced={showAdvanced} setAdvanced={toggleAdvanced} zone={zone}
        update={patch => setFilters(value => changeFilters(value, patch))}/>
    </form>
    {invalid && <p role="alert">{t("workspace.search.invalidDate")}</p>}
    {busy === "sources" ? <LoadingBar label={t("workspace.search.loading")}/> : busy && <p role="status">{t("workspace.search.answering")}</p>}
    {error && (error.retry !== "answer" || canAnswer) && <p role="alert">{error.message} <button type="button" className="text-button" onClick={() => {
      if (error.retry === "answer") void ask();
      else void runSearch(error.retry === "more" ? results?.nextCursor : undefined);
    }}>{t("workspace.search.retry")}</button></p>}
    {answer && <section aria-live="polite">
      <div className="ws-result-head">
        <p>{answer.found ? answer.answer : t("workspace.search.noAnswer")}</p>
        {answer.found && <AiReportProblemMenu outputId={`search-answer:${query.slice(0, 120)}`} outputKind="search_result"/>}
      </div>
      {answer.found && <PassageLinks files={files} passages={answer.sources} name={name} newTab={newTab} highlight={query}/>}</section>}
    {results?.unavailableModules?.length ? <p role="status">{t("workspace.search.partial", { sources: results.unavailableModules.map(id => sourceLabel(id, "", t)).join(", ") })}</p> : null}
    <div ref={list} aria-busy={busy === "sources"} inert={!!results && !current}>
      {results && rows.length > 0 && <NameResults key={JSON.stringify(results.request)} rows={rows} query={results.request.query} newTab={newTab}/>}
      {results && (passages.length > 0 || results.nextCursor) && <section className="ws-group" aria-label={t("workspace.search.sources")}>
        <div className="ws-heading">
          <h3>{t("workspace.search.sources")}</h3>
          <span>{displayNumber(passages.length)}{results.nextCursor && "+"}</span>
          {passages.length > 0 && <AiReportProblemMenu outputId={`search:${results.request.query.slice(0, 120)}`} outputKind="search_result"/>}
          {canAnswer && passages.length > 0 && Identity && <Identity>{identity => identity?.active && <button type="button" className="ws-ask" {...pendingButton(busy === "answer", Boolean(busy || !current))} onClick={() => void ask()}>
            <AgentEntryMark size={20}/>{t("workspace.search.ask", { name: identity.name })}</button>}</Identity>}
        </div>
        <PassageLinks files={files} passages={passages} name={name} newTab={newTab} highlight={results.request.query} action={action} compact={fullPage}/>
        {results.nextCursor && <button type="button" className="text-button" disabled={Boolean(busy || !current)} onClick={() => void runSearch(results.nextCursor)}>{t("workspace.search.more")}</button>}
      </section>}
    </div>
    {current && !rows.length && !passages.length && !results.nextCursor && !error && <NothingFound/>}
    {!query && !browse && fullPage && <p className="ws-empty">{t(drive && !filters.type ? "workspace.search.hint" : "workspace.search.enter")}</p>}
  </>;
}

/** Full-page unified cross-app search view (BP35; KNO-BP-001). */
export function UnifiedSearch(props: Omit<SearchBodyProps, "inputRef">) {
  const t = useT();
  return <section className="ws-search-page" aria-label={t("workspace.search.title")}>
    <header><h2>{t(props.barSearch ? "workspace.searchResults" : "workspace.search.title")}</h2></header>
    <SearchBody {...props}/>
  </section>;
}

/** The same page where an organization has no search of content: what the caller found by name, and nothing else to choose. */
export function NameSearch({ rows, query, loading }: { rows: NameMatch[]; query: string; loading: boolean }) {
  const t = useT();
  return <section className="ws-search-page" aria-label={t("workspace.searchResults")}>
    <header><h2>{t("workspace.searchResults")}</h2></header>
    {rows.length > 0 ? <NameResults key={query} rows={rows} query={query} first={20}/>
      : loading ? <LoadingBar label={t("workspace.search.loading")}/> : <NothingFound/>}
  </section>;
}

export function WorkspaceSearch({ close, ...props }: Omit<SearchBodyProps, "inputRef" | "barSearch"> & { close(): void }) {
  const t = useT(), title = useId(), input = useRef<HTMLInputElement>(null);
  return <Modal labelledBy={title} className="ws-knowledge" focus={input} onClose={close}>
    <header><h2 id={title}>{t("workspace.search.title")}</h2><button type="button" className="ws-search-close" onClick={close} aria-label={t("workspace.search.close")}><X size={20}/></button></header>
    <SearchBody {...props} inputRef={input}/>
  </Modal>;
}
