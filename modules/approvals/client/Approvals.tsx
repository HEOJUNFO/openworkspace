import type { ApprovalCatalog, ApprovalReportFilter } from "@open-workspace/core/approvals";
import { Categories } from "./Categories";
import { Analytics } from "./Analytics";
import { FormattedText } from "@open-workspace/client-core/ui/FormattedText";
import { StageProgress } from "./StageProgress";
import { PersonChip } from "@open-workspace/client-core/people/PersonCard";
import { LoadingBar } from "@open-workspace/client-core/ui/LoadingBar";
import { CapabilityRefusal, capabilityText } from "@open-workspace/client-core/capabilities";
import { displayMoney } from "@open-workspace/client-core/localization";
import { activityCalendar, displayDate } from "@open-workspace/client-core/model";
import { appById } from "@open-workspace/client-core/apps";
import { Suspense, useEffect, useRef, useState } from "react";
import { useSession } from "@open-workspace/client-core/account";
import type { AppPageProps, EmbeddedPageProps } from "@open-workspace/client-core/apps";
import { DepartmentPicker } from "@open-workspace/client-core/people/DepartmentPicker";
import { PageSurface, SurfaceSidebar } from "@open-workspace/client-core/frames/PageSurface";
import { useLocale, useT } from "@open-workspace/client-core/i18n";
import { useSidebarHeaderAction } from "@open-workspace/client-core/interface";
import { ConfirmAction, errorText } from "@open-workspace/client-core/shell";
import { Button } from "@open-workspace/client-core/ui/Button";
import { IconButton } from "@open-workspace/client-core/ui/IconButton";
import { PeoplePicker } from "@open-workspace/client-core/people/PeoplePicker";
import {
  ArrowLeft, ChartColumn, ClipboardList, Tag, Check, CircleCheckBig, Clock3, Copy, ExternalLink, FilePlus, LayoutTemplate, Send, Settings, X,
} from "@open-workspace/client-core/ui/icons";
import { SelectControl } from "@open-workspace/client-core/ui/Select";
import {
  approvalRequestStatuses,
  approvalSubjectKinds,
  type ApprovalHubItem,
  type ApprovalHubView,
  type ApprovalRequestStatus,
  type ApprovalStarterTemplate,
  type ApprovalSubjectKind,
  type ApprovalTemplateView,
} from "@open-workspace/core/approvals";
import { requestPage } from "@open-workspace/core/request";
import { savedStarterText } from "@open-workspace/core/approval-starters";
import { canSelect, decideItem, InboxTools } from "./InboxTools";
import { DateField } from "./DateField";
import { approvalsApi } from "./api";
import { DelegationModal } from "./DelegationModal";
import { RequestDetail } from "./RequestDetail";
import { RequestModal } from "./RequestModal";
import { TemplateDesigner } from "./TemplateDesigner";
import "./approvals.css";

function formatTime(ts: number, locale: string) {
  return displayDate(ts, locale, { dateStyle: "medium", timeStyle: "short" });
}

function fileRequest(item: ApprovalHubItem) {
  return item.kind === "file" && item.canDecide && item.actionableStepId && item.ap3RequestId
    ? requestPage(item.ap3RequestId)
    : undefined;
}

export default function Approvals({ app, route }: AppPageProps) {
  return <ApprovalInbox app={app} base="/approvals" route={route}/>;
}

export function ApprovalInbox({ app, base, route }: EmbeddedPageProps & { app?: AppPageProps["app"] }) {
  const embedded = !app;
  const t = useT();
  const headerAction = useSidebarHeaderAction();
  const locale = useLocale();
  const session = useSession();
  const role = session?.principal?.workspace?.role;
  const baseCanManage =
    role === "owner" ||
    role === "admin" ||
    Boolean(session?.principal?.scopes?.includes("admin"));
  const [canManageFromServer, setCanManageFromServer] = useState(false);
  const canManage = baseCanManage || canManageFromServer;

  const [pathPart, queryPart = ""] = route.split("?");
  const segment = pathPart.slice(base.length + 1).split("/")[0];
  const isTemplatesRoute = segment === "templates";
  const initialStarterSlug = new URLSearchParams(queryPart).get("starter") ?? undefined;
  const managing = !embedded && ["categories", "analytics", "records"].includes(segment);
  const records = managing && segment === "records";
  const detailId = segment && !managing && !isTemplatesRoute ? decodeURIComponent(segment) : "";
  const [catalog, setCatalog] = useState<ApprovalCatalog>();
  const [catalogError, setCatalogError] = useState("");
  const [category, setCategory] = useState<string>();
  const [department, setDepartment] = useState<string>();
  const [original, setOriginal] = useState(false);

  const [view, setView] = useState<ApprovalHubView>("awaiting_me");
  const [kindFilter, setKindFilter] = useState<ApprovalSubjectKind | "">("");
  const [stateFilter, setStateFilter] = useState<ApprovalRequestStatus | "">(embedded ? "pending" : "");
  const [templateFilter, setTemplateFilter] = useState("");
  const [personFilter, setPersonFilter] = useState<{ id: string; name: string } | null>(null);
  const [dateFrom, setDateFrom] = useState("");
  const [dateTo, setDateTo] = useState("");
  const [filtersOpen, setFiltersOpen] = useState(false);
  const filterCount = Number(category !== undefined) + Number(department !== undefined) + Number(original) + [kindFilter, stateFilter, templateFilter, personFilter, dateFrom, dateTo].filter(Boolean).length;

  const navigation = useRef<HTMLButtonElement>(null);
  const queue = useRef<HTMLElement>(null);
  const [items, setItems] = useState<ApprovalHubItem[]>([]);
  const [awaitingCount, setAwaitingCount] = useState(0);
  const [templates, setTemplates] = useState<ApprovalTemplateView[]>([]);
  const [starters, setStarters] = useState<ApprovalStarterTemplate[]>([]);
  const [loading, setLoading] = useState(true);
  const [page, setPage] = useState(0);
  const [more, setMore] = useState(false);
  const perPage = 100;
  const [busyId, setBusyId] = useState("");
  const [error, setError] = useState("");
  const [decisionError, setDecisionError] = useState("");
  const [notice, setNotice] = useState("");
  const [refreshTick, setRefreshTick] = useState(0);

  const [selected, select] = useState<ApprovalHubItem[] | null>(null);
  async function approveSelected(rows: ApprovalHubItem[]) {
    if (busyId || !rows.length) return;
    setBusyId("batch");
    setDecisionError("");
    const failures: string[] = [];
    try {
      for (const item of rows) {
        try { await decideItem(item, "approved"); }
        catch { failures.push(item.title); }
      }
      setNotice(t("approvals.batch.done", { count: rows.length - failures.length }));
      if (failures.length) setDecisionError(t("approvals.batch.fail", { names: failures.join(", ") }));
    } finally {
      setBusyId("");
      select(null);
      refreshAll();
    }
  }
  const FileReview = appById("drive")?.fileApprovalReview;
  const [fileReview, setFileReview] = useState<ApprovalHubItem>();
  const [newModalTemplateId, setNewModalTemplateId] = useState<string | null>(null);
  const [delegationOpen, setDelegationOpen] = useState(false);

  function go(hash: string) {
    window.location.hash = hash;
  }

  function refreshAll() {
    setRefreshTick((n) => n + 1);
  }

  function showRecords(filter: ApprovalReportFilter = {}) {
    setCategory(filter.categoryId);
    setOriginal(Boolean(filter.original));
    setDepartment(filter.departmentId);
    setKindFilter(filter.kind ?? "");
    setStateFilter(filter.state ?? "");
    setTemplateFilter(filter.templateId ?? "");
    setPersonFilter(null);
    const days = activityCalendar();
    setDateFrom(filter.dateFrom === undefined ? "" : days.day(filter.dateFrom));
    setDateTo(filter.dateTo === undefined ? "" : days.day(filter.dateTo));
    setView("all");
    go(`#${base}/records`);
  }

  useEffect(() => {
    if (embedded) return;
    let live = true;
    void approvalsApi.catalog().then(result => {
      if (live) { setCatalog(result); setCatalogError(""); }
    }).catch(cause => { if (live) setCatalogError(errorText(cause)); });
    return () => { live = false; };
  }, [embedded, locale, refreshTick, segment]);

  // Old Studio bookmarks still open the same template in the full center.
  useEffect(() => {
    if (embedded && isTemplatesRoute) window.location.replace(`#/approvals/templates${queryPart ? `?${queryPart}` : ""}`);
  }, [embedded, isTemplatesRoute, queryPart]);

  useEffect(() => {
    if (embedded) return;
    let live = true;
    void Promise.all([
      approvalsApi.listTemplates({ includeAll: true }),
      approvalsApi.listStarters(),
      approvalsApi.listHub({ view: "awaiting_me", state: "pending", limit: 100 }),
    ])
      .then(([tplRes, starterRes, awaitingRes]) => {
        if (!live) return;
        setTemplates(tplRes.templates);
        setCanManageFromServer(Boolean(tplRes.canManageTemplates));
        setStarters(starterRes.starters);
        if (awaitingRes) setAwaitingCount(awaitingRes.items.length);
      })
      .catch(() => {
        /* Handled by primary hub query */
      });
    return () => {
      live = false;
    };
  }, [baseCanManage, embedded, refreshTick]);

  // Keep the filtered list while navigating between requests in the reading pane.
  useEffect(() => setPage(0), [records, category, department, original, view, kindFilter, stateFilter, templateFilter, personFilter, dateFrom, dateTo]);
  const loadList = (!managing || records) && !isTemplatesRoute && !(embedded && detailId);
  useEffect(() => {
    select(null);
    if (!loadList) return;
    let live = true;
    setLoading(true);
    setError("");
    const days = activityCalendar();
    const from = days.bounds(dateFrom);
    const to = days.bounds(dateTo);
    approvalsApi
      .listHub({
        view: records ? "all" : view,
        records, offset: page * perPage, limit: perPage,
        categoryId: category, departmentId: department, original,
        ...(kindFilter ? { kind: kindFilter } : {}),
        ...(stateFilter ? { state: stateFilter } : {}),
        ...(templateFilter ? { templateId: templateFilter } : {}),
        ...(personFilter ? { personId: personFilter.id } : {}),
        ...(from ? { dateFrom: from.start } : {}),
        ...(to ? { dateTo: to.end - 1 } : {}),
      })
      .then((res) => {
        if (live) {
          setItems(res.items);
          setMore(!!res.hasMore);
          if (view === "awaiting_me" && !filterCount) setAwaitingCount(res.items.length);
          setLoading(false);
        }
      })
      .catch((cause) => {
        if (live) {
          setItems([]);
          setError(errorText(cause));
          setLoading(false);
        }
      });
    return () => {
      live = false;
    };
  }, [loadList, page, records, category, department, original, detailId, view, kindFilter, stateFilter, templateFilter, personFilter, dateFrom, dateTo, refreshTick]);

  useEffect(() => {
    const nav = navigation.current?.parentElement;
    if (!nav) return;
    function reveal() {
      if (!nav || nav.scrollWidth <= nav.clientWidth) return;
      nav.querySelector(".ap-active")?.scrollIntoView({ block: "nearest", inline: "center" });
    }
    const resize = new ResizeObserver(reveal);
    resize.observe(nav);
    reveal();
    return () => resize.disconnect();
  }, [embedded, segment, catalog?.canManage, catalog?.canAnalyze, isTemplatesRoute, detailId, view, headerAction]);

  useEffect(() => {
    const list = queue.current;
    const active = list?.querySelector<HTMLElement>('[aria-current="page"]');
    if (!list || !active || !list.clientHeight) return;
    // Scroll only the queue. A background refresh should never move the open request.
    if (active.offsetTop < list.scrollTop || active.offsetTop + active.offsetHeight > list.scrollTop + list.clientHeight) {
      list.scrollTop = active.offsetTop - (list.clientHeight - active.offsetHeight) / 2;
    }
  }, [detailId, items]);

  const [confirm, setConfirm] = useState<{ item: ApprovalHubItem; decision: "approved" | "declined" }>();
  function requestDecision(item: ApprovalHubItem, decision: "approved" | "declined") {
    if (item.kind === "file" || item.kind === "template") setConfirm({ item, decision });
    else void quickDecide(item, decision);
  }

  async function quickDecide(item: ApprovalHubItem, decision: "approved" | "declined") {
    if (busyId) return;
    setBusyId(item.id);
    setDecisionError("");
    setNotice("");
    try {
      await decideItem(item, decision);
      setNotice(decision === "approved" ? t("approvals.notice.approved") : t("approvals.notice.declined"));
      refreshAll();
    } catch (cause) {
      if ((item.kind === "file" || item.kind === "template") && cause instanceof CapabilityRefusal &&
          (cause.code === "conflict" || cause.code === "forbidden")) {
        setDecisionError(t("approvals.notice.changed"));
        refreshAll();
      } else {
        setDecisionError(errorText(cause));
      }
    } finally {
      setBusyId("");
    }
  }

  function openHubView(nextView: ApprovalHubView) {
    setView(nextView);
    setDecisionError("");
    setNotice("");
    setError("");
    if (records) {
      setCategory(undefined);
      setDepartment(undefined);
      setOriginal(false);
      setTemplateFilter("");
      setKindFilter("");
      setStateFilter("");
      setDateFrom("");
      setDateTo("");
    }
    if (managing || isTemplatesRoute || detailId) go(`#${base}`);
  }

  if (embedded && isTemplatesRoute) return null;

  return (
    <PageSurface
      mode="workspace"
      app={app}
      className={embedded ? undefined : "ph ap-page"}
      chrome={{ bodyClassName: "ap-layout" }}
      sidebarAction={!embedded && headerAction ? (
        <IconButton icon={FilePlus} size="sm" label={t("approvals.nav.newRequest")} onClick={() => setNewModalTemplateId("")}/>
      ) : undefined}
      sidebar={!embedded && (
        <SurfaceSidebar className="ap-nav" data-managing={managing || isTemplatesRoute} aria-label={t("approvals.nav.label")}
          action={!headerAction && (
            <button
              type="button"
              className="ap-create"
              onClick={() => setNewModalTemplateId("")}
            >
              <span>{t("approvals.nav.newRequest")}</span>
            </button>
          )}>
          {(managing || isTemplatesRoute) && <div className="ap-mobile-manage">
            <Button icon={ArrowLeft} onClick={() => openHubView("awaiting_me")}>{t("approvals.action.back")}</Button>
            <SelectControl aria-label={t("approvals.manage")} value={segment} onChange={e =>
              e.target.value === "records" ? showRecords() : go(`#${base}/${e.target.value}`)}>
              <option value="templates">{t("approvals.nav.templates")}</option>
              {catalog?.canManage && <option value="categories">{t("approvals.categories")}</option>}
              {(canManage || catalog?.canAnalyze) && <option value="records">{t("approvals.records")}</option>}
              {catalog?.canAnalyze && <option value="analytics">{t("approvals.analytics")}</option>}
            </SelectControl>
            {isTemplatesRoute && !headerAction && <IconButton icon={FilePlus} label={t("approvals.nav.newRequest")}
              onClick={() => setNewModalTemplateId("")}/>}
          </div>}
          <button
            ref={navigation}
            type="button"
            className={!managing && !isTemplatesRoute && !detailId && view === "awaiting_me" ? "ap-active" : undefined}
            onClick={() => openHubView("awaiting_me")}
          >
            <Clock3 size={18} filled={!managing && !isTemplatesRoute && !detailId && view === "awaiting_me"} />
            <span>{t("approvals.view.awaiting_me")}</span>
            {awaitingCount > 0 && <span className="ap-badge-count">{awaitingCount}</span>}
          </button>

          <button
            type="button"
            className={!managing && !isTemplatesRoute && !detailId && view === "sent" ? "ap-active" : undefined}
            onClick={() => openHubView("sent")}
          >
            <Send size={18} filled={!managing && !isTemplatesRoute && !detailId && view === "sent"} />
            <span>{t("approvals.view.sent")}</span>
          </button>

          <button
            type="button"
            className={!managing && !isTemplatesRoute && !detailId && view === "decided_by_me" ? "ap-active" : undefined}
            onClick={() => openHubView("decided_by_me")}
          >
            <CircleCheckBig size={18} filled={!managing && !isTemplatesRoute && !detailId && view === "decided_by_me"} />
            <span>{t("approvals.view.decided_by_me")}</span>
          </button>

          <button
            type="button"
            className={!managing && !isTemplatesRoute && !detailId && view === "copied_to_me" ? "ap-active" : undefined}
            onClick={() => openHubView("copied_to_me")}
          >
            <Copy size={18} />
            <span>{t("approvals.view.copied_to_me")}</span>
          </button>

          <button
            type="button"
            className={!managing && !isTemplatesRoute && !detailId && view === "all" ? "ap-active" : undefined}
            onClick={() => openHubView("all")}
          >
            <Check size={18} />
            <span>{t("approvals.view.all")}</span>
          </button>

          <button type="button" onClick={() => setDelegationOpen(true)}>
            <Settings size={18} filled={delegationOpen} />
            <span>{t("approvals.nav.delegations")}</span>
          </button>
          <div className="ap-nav-divider" />
          {(canManage || catalog?.canAnalyze || catalog?.canManage) && <strong className="ap-nav-group">{t("approvals.manage")}</strong>}

          <button
            type="button"
            className={isTemplatesRoute ? "ap-active" : undefined}
            onClick={() => go(`#${base}/templates`)}
          >
            <LayoutTemplate size={18} />
            <span>{t("approvals.nav.templates")}</span>
          </button>

          {catalog?.canManage && <button type="button" className={segment === "categories" ? "ap-active" : undefined}
            onClick={() => go(`#${base}/categories`)}><Tag size={18}/>{t("approvals.categories")}</button>}
          {(canManage || catalog?.canAnalyze) && <button type="button" className={records ? "ap-active" : undefined}
            onClick={() => showRecords()}><ClipboardList size={18}/>{t("approvals.records")}</button>}
          {catalog?.canAnalyze && <button type="button" className={segment === "analytics" ? "ap-active" : undefined}
            onClick={() => go(`#${base}/analytics`)}><ChartColumn size={18}/>{t("approvals.analytics")}</button>}
        </SurfaceSidebar>
      )}
      overlays={<>
        {fileReview?.fileId && FileReview && <Suspense fallback={<LoadingBar placement="dialog"/>}>
          <FileReview fileId={fileReview.fileId} approvalId={fileReview.subjectRefId}
            onClose={() => setFileReview(undefined)} onChanged={refreshAll}/>
        </Suspense>}
        {newModalTemplateId !== null && (
          <RequestModal
            categories={catalog?.categories}
            templates={templates}
            onOpenTemplates={canManage ? () => {
              setNewModalTemplateId(null);
              go(`#${base}/templates`);
            } : undefined}
            initialTemplateId={newModalTemplateId || undefined}
            onClose={() => setNewModalTemplateId(null)}
            onCreated={(created) => {
              setNewModalTemplateId(null);
              setView("sent");
              refreshAll();
              go(`#${base}/${encodeURIComponent(created.id)}`);
            }}
          />
        )}

        {delegationOpen && (
          <DelegationModal
            templates={templates}
            onClose={() => setDelegationOpen(false)}
          />
        )}
      </>}
    >
        <main className={embedded ? "ap-panel ap-inbox" : "ap-panel"}>
          {catalogError && <p role="alert" className="ap-error">{catalogError}</p>}
          {managing && !catalog ? (!catalogError && <LoadingBar/>) :
            managing && segment === "categories" ? (catalog?.canManage
              ? <Categories catalog={catalog} onChange={next => { setCatalog(next); refreshAll(); }}/>
              : <p role="alert">{t("approvals.noCategories")}</p>) :
            managing && segment === "analytics" ? (catalog?.canAnalyze
              ? <Analytics catalog={catalog} onOpen={showRecords} initial={new URLSearchParams(queryPart).get("report")}/>
              : <p role="alert">{t("approvals.denied")}</p>) :
            detailId ? (
            <div className="ap-reader">
              {!embedded && items.length > 0 && (
                <nav ref={queue} className="ap-queue" aria-label={t(`approvals.view.${view}`)}>
                  <strong>{t(`approvals.view.${view}`)}</strong>
                  {items.filter(item => !item.progressOnly).map((item) => (
                    <a
                      key={item.id}
                      href={item.kind === "template" ? `#${base}/${encodeURIComponent(item.id)}` : fileRequest(item) ?? item.link}
                      aria-current={item.kind === "template" && item.id === detailId ? "page" : undefined}
                    >
                      <span>{item.kind === "agent" ? capabilityText(t, item.title) : item.title}</span>
                      <small>
                        {item.requester.name} · {t(`approvals.status.${item.status}`)}
                        {item.kind !== "template" && <ExternalLink size={14} />}
                      </small>
                    </a>
                  ))}
                </nav>
              )}
              <div className="ap-reading-pane" key={detailId}>
                <RequestDetail
                  id={detailId}
                  onBack={() => go(`#${base}`)}
                  onChanged={refreshAll}
                />
              </div>
            </div>
          ) : isTemplatesRoute ? (
            <TemplateDesigner
              categories={catalog?.categories ?? []}
              templates={templates}
              starters={starters}
              canManage={canManage}
              initialEditId={new URLSearchParams(queryPart).get("edit") ?? undefined}
              initialStarterSlug={initialStarterSlug}
              onRefresh={refreshAll}
              onStartRequest={(tplId) => setNewModalTemplateId(tplId)}
            />
          ) : (
            <>
              <div className="ap-panel-head">
                <h1>{t(records ? "approvals.records" : `approvals.view.${view}`)}</h1>
                {embedded ? (
                  <a className="ap-btn-inline" href="#/approvals">
                    {t("approvals.inbox.open")} <ExternalLink size={16} />
                  </a>
                ) : (
                  <div className="ap-row">
                    <button
                      type="button"
                      className="ap-filter-toggle ap-secondary"
                      aria-controls="ap-filters"
                      aria-expanded={filtersOpen}
                      onClick={() => setFiltersOpen((open) => !open)}
                    >
                      {filterCount ? t("approvals.filter.count", { count: filterCount }) : t("approvals.filter.toggle")}
                    </button>
                    <button type="button" className="ap-primary ap-btn-inline" onClick={() => setNewModalTemplateId("")}>
                      {t("approvals.nav.newRequest")}
                    </button>
                  </div>
                )}
              </div>

              {records && <p className="ap-caption">{t("approvals.recordsHint")}</p>}
              <div className="ap-filters" id={embedded ? undefined : "ap-filters"} data-expanded={filtersOpen}>
                <label>
                  <span className={embedded ? "sr-only" : undefined}>{t("approvals.filter.kind")}</span>
                  <SelectControl value={kindFilter} onChange={(e) => {
                    const kind = e.target.value as ApprovalSubjectKind | "";
                    setKindFilter(kind);
                    if (kind && !["template", "file"].includes(kind)) {
                      setCategory(undefined);
                      setDepartment(undefined);
                      setOriginal(false);
                    }
                    if (kind && kind !== "template") setTemplateFilter("");
                  }}>
                    <option value="">{t("approvals.filter.all")}</option>
                    {approvalSubjectKinds.filter(k => !records || k === "template" || k === "file").map((k) => (
                      <option key={k} value={k}>
                        {t(`approvals.subject.${k}`)}
                      </option>
                    ))}
                  </SelectControl>
                </label>

                {!embedded && <>
                  <div className="ap-filter-person">
                    <span>{t("approvals.filter.person")}</span>
                    {personFilter ? (
                      <span className="ap-pill">
                        <PersonChip id={personFilter.id} name={personFilter.name} size={22}/>
                        <button
                          type="button"
                          aria-label={t("approvals.filter.clearPerson")}
                          style={{ padding: 2 }}
                          onClick={() => setPersonFilter(null)}
                        >
                          <X size={14} />
                        </button>
                      </span>
                    ) : (
                      <PeoplePicker
                        label={t("approvals.filter.person")}
                        placeholder={t("approvals.filter.personPlaceholder")}
                        kinds={["person"]}
                        onPick={(entry) => setPersonFilter({ id: entry.id, name: entry.name })}
                      />
                    )}
                  </div>
                  {(!kindFilter || ["template", "file"].includes(kindFilter)) && <>
                    <label><span>{t("approvals.classification")}</span>
                      <SelectControl value={category === undefined ? "" : "c" + category}
                        onChange={e => setCategory(e.target.value ? e.target.value.slice(1) : undefined)}>
                        <option value="">{t("approvals.filter.all")}</option>
                        {catalog?.categories.filter(c => original || !c.mergedInto).map(c => <option key={c.id} value={"c" + c.id}>{c.name}</option>)}
                        <option value="c">{t("approvals.unclassified")}</option>
                      </SelectControl>
                    </label>
                    {!!catalog?.departments.length && <div className="ap-field"><span>{t("approvals.department")}</span>
                      <DepartmentPicker label={t("approvals.department")} empty={t("approvals.filter.all")}
                        ids={department === undefined ? [] : [department]} onChange={ids => setDepartment(ids[0])}
                        items={[...catalog.departments, { id: "", name: t("approvals.noDepartment") }]}/>
                    </div>}
                    {catalog?.categories.some(c => c.mergedInto) && <label><span>{t("approvals.grouping")}</span>
                      <SelectControl value={original ? "original" : "current"} onChange={e => {
                        setOriginal(e.target.value === "original");
                        setCategory(undefined);
                      }}>
                        <option value="current">{t("approvals.combined")}</option>
                        <option value="original">{t("approvals.original")}</option>
                      </SelectControl>
                    </label>}
                  </>}
                  <label>
                    <span>{t("approvals.filter.state")}</span>
                    <SelectControl value={stateFilter} onChange={(e) => setStateFilter(e.target.value as ApprovalRequestStatus | "")}>
                      <option value="">{t("approvals.filter.all")}</option>
                      {approvalRequestStatuses.map((s) => (
                        <option key={s} value={s}>
                          {t(`approvals.status.${s}`)}
                        </option>
                      ))}
                    </SelectControl>
                  </label>

                  <label>
                    <span>{t("approvals.filter.template")}</span>
                    <SelectControl value={templateFilter} disabled={Boolean(kindFilter && kindFilter !== "template")} onChange={(e) => setTemplateFilter(e.target.value)}>
                      <option value="">{t("approvals.filter.all")}</option>
                      {templates.map((tpl) => (
                        <option key={tpl.id} value={tpl.id}>
                          {savedStarterText(tpl.slug, "name", tpl.name, locale)}
                        </option>
                      ))}
                    </SelectControl>
                  </label>

                  <label>
                    <span>{t("approvals.filter.from")}</span>
                    <DateField max={dateTo} value={dateFrom} onChange={(e) => setDateFrom(e.target.value)} />
                  </label>

                  <label>
                    <span>{t("approvals.filter.to")}</span>
                    <DateField min={dateFrom} value={dateTo} onChange={(e) => setDateTo(e.target.value)} />
                  </label>

                  {filterCount > 0 && (
                    <button type="button" onClick={() => {
                      setCategory(undefined);
                      setOriginal(false);
                      setDepartment(undefined);
                      setKindFilter("");
                      setStateFilter("");
                      setTemplateFilter("");
                      setDateFrom("");
                      setDateTo("");
                      setPersonFilter(null);
                    }}>{t("approvals.filter.clear")}</button>
                  )}
                </>}
              </div>

              {decisionError && <p role="alert" className="ap-error">{decisionError}</p>}
              {error && (
                <p role="alert" className="ap-error">
                  {error}
                </p>
              )}
              {notice && <p className="ap-notice" role="status">{notice}</p>}

              {error ? null : loading ? (
                <LoadingBar label={t("approvals.loading")}/>
              ) : items.length === 0 ? (
                <div className="ap-empty">
                  {embedded && <CircleCheckBig size={48}/>}
                  <h2>{t(embedded && stateFilter === "pending" ? "approvals.inbox.noPending" : "approvals.empty.title")}</h2>
                  <p className="ap-muted">{t(embedded && stateFilter === "pending" ? "approvals.inbox.pendingHint" : "approvals.empty.body")}</p>
                </div>
              ) : (
                <div className="ap-list">
                  {!embedded && <InboxTools items={items} selected={selected} select={select} busy={!!busyId} approve={approveSelected}/>}
                  {items.map((item) => {
                    if (item.progressOnly) return <article className="ap-card" key={item.id}>
                      <strong>{item.title} · {item.id.slice(0, 8)}</strong>
                      <StageProgress {...item.progressOnly} showVotes/>
                      <small className="ap-muted">{t("approvals.progress.private")}</small>
                    </article>;
                    const review = fileRequest(item);
                    return <article key={item.id} className="ap-card">
                      <div className="ap-card-top">
                        <div className="ap-row">
                          {selected && canSelect(item) && <input type="checkbox" aria-label={item.title} disabled={!!busyId}
                            checked={selected.includes(item)} onChange={event => select(event.target.checked
                              ? [...selected, item] : selected.filter(entry => entry !== item))}/>}
                          <span className="ap-pill">{t(`approvals.subject.${item.kind}`)}</span>
                          <span className={`ap-pill ap-pill-status-${item.status}`}>
                            {t(`approvals.status.${item.status}`)}
                          </span>
                          {item.kind === "template" ? (
                            <a
                              className="ap-card-title"
                              href={`#${base}/${encodeURIComponent(item.id)}`}
                            >
                              {item.title}
                            </a>
                          ) : (
                            <a className="ap-card-title ap-btn-inline" href={review ?? item.link} onClick={event => {
                              if (FileReview && item.kind === "file" && item.fileId && !event.ctrlKey && !event.metaKey && !event.shiftKey) {
                                event.preventDefault();
                                setFileReview(item);
                              }
                            }}>
                              <span>{item.kind === "agent" ? capabilityText(t, item.title) : item.title}</span>
                              <ExternalLink size={16} />
                            </a>
                          )}
                        </div>

                        <div className="ap-card-actions">
                          {item.kind === "definition" && item.status === "pending" &&
                            <a className="ap-definition-review" href={item.link}>{t("approvals.definition.review")}</a>}
                          {!selected && item.canDecide && (
                            <>
                              <button
                                type="button"
                                className="ap-decline ap-btn-inline"
                                disabled={Boolean(busyId)}
                                onClick={() => requestDecision(item, "declined")}
                              >
                                <X size={16} />
                                {t("approvals.action.decline")}
                              </button>
                              <button
                                type="button"
                                className="ap-primary ap-btn-inline"
                                disabled={Boolean(busyId)}
                                onClick={() => requestDecision(item, "approved")}
                              >
                                <Check size={16} />
                                {t("approvals.action.approve")}
                              </button>
                            </>
                          )}
                          {review && (
                            <Button variant="outlined" href={review} onClick={event => {
                              if (!FileReview || !item.fileId || event.metaKey || event.ctrlKey || event.shiftKey) return;
                              event.preventDefault();
                              setFileReview(item);
                            }}>{t("approvals.action.reviewFile")}</Button>
                          )}
                          {item.kind === "template" && (
                            <button
                              type="button"
                              className="ap-secondary"
                              onClick={() => go(`#${base}/${encodeURIComponent(item.id)}`)}
                            >
                              {t("approvals.action.open")}
                            </button>
                          )}
                        </div>
                      </div>

                      <div className="ap-card-meta">
                        {item.kind === "definition" ? <PersonChip id={item.requester.id} name={item.requester.name} size={22}/>
                          : <span>{t("approvals.detail.requester", { name: item.requester.name })}</span>}
                        {item.fileVersionNumber !== undefined && <strong>{t("approvals.fileVersion", { version: item.fileVersionNumber })}</strong>}
                        {item.dueAt && item.status === "pending" && <span>{t("approvals.due", { date: formatTime(item.dueAt, locale) })}</span>}
                        {(item.kind === "file" || item.kind === "template") && <span>{item.classification?.name ?? t("approvals.unclassified")}</span>}
                        {item.templateName && <span>{item.templateName}</span>}
                        {item.currentStepLabel && <span>{item.currentStepLabel}</span>}
                        {item.amount !== undefined && (
                          <strong>
                            {item.currency ? displayMoney(item.amount, item.currency) : item.amount}
                          </strong>
                        )}
                        {(item.kind !== "definition" || item.status !== "pending") && <span>{formatTime(item.updatedAt, locale)}</span>}
                      </div>

                      {item.summary && item.summary !== item.title && (item.kind === "file"
                        ? <div className="ap-muted ap-file-summary"><FormattedText value={item.summary}/></div>
                        : <p className="ap-muted">{item.kind === "agent" ? capabilityText(t, item.summary) : item.summary}</p>)}
                    </article>;
                  })}
                </div>
              )}
              {!loading && (more || page > 0) && <div className="ap-actions">
                <Button disabled={page === 0} onClick={() => setPage(page - 1)}>{t("approvals.page.previous")}</Button>
                <span>{t("approvals.page.number", { page: page + 1 })}</span>
                <Button disabled={!more} onClick={() => setPage(page + 1)}>{t("approvals.page.next")}</Button>
              </div>}
            </>
          )}
          {confirm && <ConfirmAction
            title={t(confirm.decision === "approved" ? "approvals.decision.approveTitle" : "approvals.decision.declineTitle")}
            action={t(confirm.decision === "approved" ? "approvals.decision.confirmApprove" : "approvals.decision.confirmDecline")}
            onClose={() => setConfirm(undefined)} onConfirm={() => {
              setConfirm(undefined);
              void quickDecide(confirm.item, confirm.decision);
            }}>
            <p>{confirm.item.title}</p>
            <p>{t("approvals.detail.requester", { name: confirm.item.requester.name })}
              {confirm.item.fileVersionNumber !== undefined && <> · {t("approvals.fileVersion", { version: confirm.item.fileVersionNumber })}</>}
            </p>
            {confirm.item.amount !== undefined && <p>{confirm.item.currency ? displayMoney(confirm.item.amount, confirm.item.currency) : confirm.item.amount}</p>}
          </ConfirmAction>}
        </main>
    </PageSurface>
  );
}
