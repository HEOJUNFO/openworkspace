import { agentAttribution, attentionFacts, documentSummary } from "@open-workspace/client-core/attention";
import { Suspense, useCallback, useEffect, useRef, useState } from "react";
import { kindById, type FileRevisions } from "@open-workspace/client-core/apps";
import { LoadingBar } from "@open-workspace/client-core/ui/LoadingBar";
import { usePendingAction } from "@open-workspace/client-core/ui/usePendingAction";
import { Checkbox } from "@open-workspace/client-core/ui/Checkbox";
import { Button } from "@open-workspace/client-core/ui/Button";
import { callCapability, capabilityLabel, capabilityText } from "@open-workspace/client-core/capabilities";
import { useT } from "@open-workspace/client-core/i18n";
import { displayNumber } from "@open-workspace/client-core/localization";
import { displayDateTime, displayStorageBytes } from "@open-workspace/client-core/model";
import { UserText } from "@open-workspace/client-core/text";
import { Check, ExternalLink, X } from "@open-workspace/client-core/ui/icons";
import {
  DRIVE_FILE_TARGET_KIND,
  PENDING_CHANGE_RESOURCE,
  pendingComparisonHref,
  pendingChangeCapabilities as pcIds,
  type DirectSecretaryEditView,
  type PendingChangeView,
} from "@open-workspace/core/pending-changes";
import { ReviewReferences } from "./ReviewReferences";
import { reviewReason } from "./review-reasons";
import "./copilot.css";

const SNOOZE_MINUTES = 30;

/*
 * Unified Pending Changes & Direct Secretary Edit Undo panel (BP60 Part N, N.3–N.8).
 *
 * - Displays document worktrees and non-document confirmation requests together with deterministic server-computed
 *   facts, provenance badges ("Suggested by content"), "Cannot be undone" warnings, and sibling conflict badges.
 * - Low-impact changes offer one-click Confirm right on the card.
 * - High-impact or external-content changes hide card-only Confirm until "View details" is opened (`markopened`).
 * - Supports "Ask for changes" (keeping the same worktree), Discard, and one-step Undo for reversible confirmed
 *   changes as well as direct "by your secretary" document edits.
 */

export function usePendingChanges(listedRequests: string[]) {
  // A proposal and its linked change must reflect the same set of outstanding requests.
  const requestKey = listedRequests.join(",");
  const latest = useRef({ requestKey, revision: 0 });
  const [result, setResult] = useState<{
    requestKey: string; loaded: boolean; items: PendingChangeView[]; directEdits: DirectSecretaryEditView[];
  }>();

  const refresh = useCallback(async () => {
    const { requestKey } = latest.current;
    const revision = ++latest.current.revision;
    await callCapability<{ items: PendingChangeView[]; directEdits?: DirectSecretaryEditView[] }>(pcIds.list, {
      statuses: ["pending", "changes_requested", "confirmed"],
      includeDirectEdits: true,
      limit: 50,
    }).then(res => {
      if (revision === latest.current.revision) setResult({ requestKey, loaded: true, items: res.items, directEdits: (res.directEdits ?? []).filter(edit => edit.canUndo) });
    }, () => {
      if (revision === latest.current.revision) setResult({ requestKey, loaded: false, items: [], directEdits: [] });
    });
  }, []);

  useEffect(() => {
    latest.current.requestKey = requestKey;
    void refresh();
    return () => { latest.current.revision++; };
  }, [requestKey, refresh]);

  const current = result?.requestKey === requestKey ? result : undefined;
  return {
    items: current?.items ?? [], directEdits: current?.directEdits ?? [], loaded: current?.loaded,
    refresh,
  };
}

export function PendingChangesPanel({ changes, listedRequests = [], compact, showClear, settled, submittedText }: {
  changes: ReturnType<typeof usePendingChanges>; listedRequests?: string[]; compact?: boolean; showClear?: boolean; submittedText?: string; settled?(state: "confirmed" | "discarded"): void;
}) {
  const t = useT();
  const { items, directEdits, loaded, refresh } = changes;
  const [excluded, setExcluded] = useState<string[]>([]);
  const [expandedId, setExpandedId] = useState<string>();
  const [noteForId, setNoteForId] = useState<string>();
  const [revisionNote, setRevisionNote] = useState("");
  const actions = usePendingAction();
  const [snoozedIds, setSnoozedIds] = useState<string[]>([]);
  const [showSnoozed, setShowSnoozed] = useState(false);
  const [statusMsg, setStatusMsg] = useState("");
  const [error, setError] = useState("");

  const comparing = useRef<string | undefined>(undefined);
  useEffect(() => {
    // The reviewer can finish the change in Office. Reconcile it before offering to merge it again.
    let active = true;
    const returned = async () => {
      const id = comparing.current;
      if (!id) return;
      comparing.current = undefined;
      const result = await callCapability<{ item: PendingChangeView }>(pcIds.get, { id }).catch(() => undefined);
      if (!active) return;
      const status = result?.item.status;
      if (settled && (status === "confirmed" || status === "discarded")) settled(status);
      else void refresh();
    };
    window.addEventListener("focus", returned);
    return () => { active = false; window.removeEventListener("focus", returned); };
  }, [refresh, settled]);

  const runAction = (key: string, work: () => Promise<void>, successMessage?: string) => actions.run(key, async () => {
    setError("");
    setStatusMsg("");
    try {
      await work();
      if (successMessage) setStatusMsg(successMessage);
      await refresh();
    } catch (failure) {
      setError(failure instanceof Error ? failure.message : String(failure));
    }
  });

  const openDetails = (item: PendingChangeView) => runAction("details:" + item.id, async () => {
    if (!item.detailOpenedAt && (item.status === "pending" || item.status === "changes_requested")) {
      await callCapability(pcIds.markOpened, { id: item.id });
    }
    setExpandedId((prev) => prev === item.id ? undefined : item.id);
  });

  const confirmItem = (item: PendingChangeView, fromCard: boolean) => runAction("confirm:" + item.id, async () => {
    const res = await callCapability<{ status: "confirmed" | "conflict"; conflictMessage?: string }>(pcIds.confirm, {
      id: item.id,
      fromCard,
      ...(excluded.includes(item.id) && { excludeFromLearning: true }),
    });
    if (res.status === "conflict") {
      setExpandedId(item.id);
      throw new Error(t("copilot.pending.conflict"));
    }
    settled?.("confirmed");
  }, t(excluded.includes(item.id) ? "copilot.reference.confirmed" : "copilot.pending.confirmedNotice"));

  const requestChanges = (item: PendingChangeView) => runAction("revise:" + item.id, async () => {
    const trimmed = revisionNote.trim();
    if (!trimmed) throw new Error(t("copilot.pending.noteRequired"));
    await callCapability(pcIds.requestChanges, { id: item.id, note: trimmed });
    setNoteForId(undefined);
    setRevisionNote("");
  }, t("copilot.pending.changesRequestedNotice"));

  const discardItem = (item: PendingChangeView) => runAction("discard:" + item.id, async () => {
    await callCapability(pcIds.discard, { id: item.id });
    settled?.("discarded");
  }, t(item.worktreeId ? "copilot.reference.discarded" : "copilot.pending.discardedNotice"));

  const snoozeItem = (item: PendingChangeView) => runAction("snooze:" + item.id, async () => {
    const attList = await callCapability<{ items?: Array<{ id: string; resource?: { type: string; id: string } }> }>("notifications.attention.list", {
      status: "todo",
      kind: PENDING_CHANGE_RESOURCE,
      limit: 100,
    }).catch(() => undefined);
    const matching = attList?.items?.find((entry) => entry.resource?.type === PENDING_CHANGE_RESOURCE && entry.resource.id === item.id);
    if (matching) {
      await callCapability("notifications.attention.snooze", { id: matching.id, until: Date.now() + SNOOZE_MINUTES * 60_000 }).catch(() => undefined);
    }
    setSnoozedIds((prev) => prev.includes(item.id) ? prev : [...prev, item.id]);
  }, t("copilot.pending.snoozedNotice", { minutes: SNOOZE_MINUTES }));

  const undoPending = (item: PendingChangeView) => runAction("undoPending:" + item.id, async () => {
    await callCapability(pcIds.undo, { id: item.id, kind: "pending_change" });
  }, t("copilot.pending.undoneNotice"));

  const undoDirect = (edit: DirectSecretaryEditView) => runAction("undoDirect:" + edit.id, async () => {
    await callCapability(pcIds.undo, { id: edit.id, kind: "direct_edit" });
  }, t("copilot.pending.undoneNotice"));

  const allActiveItems = items.filter((i) => i.status === "pending" || i.status === "changes_requested");
  const snoozedSet = new Set(snoozedIds);
  const activeItems = showSnoozed ? allActiveItems : allActiveItems.filter((i) => !snoozedSet.has(i.id));
  const snoozedCount = allActiveItems.filter((i) => snoozedSet.has(i.id)).length;
  // Only document changes retain a snapshot that the pending-change undo operation can restore.
  const undoableConfirmed = items.filter(item => item.status === "confirmed" && item.worktreeId && item.canUndo && !item.undoneAt).slice(0, 5);

  const represented = (item: PendingChangeView) => Boolean(item.requestId && listedRequests.includes(item.requestId));
  const standalone = activeItems.filter((item) => !represented(item));
  const related = activeItems.filter(represented);
  function renderItem(item: PendingChangeView) {
    const action = item.computedFacts.capability;
    const summary = item.worktreeId ? documentSummary(item.summary, item.targetLabel, item.provenance.sourceLabel) : item.summary;
    const title = settled && item.targetLabel ? item.targetLabel
      : compact && action ? capabilityLabel(t, action, { description: item.summary }) : capabilityText(t, summary);
    const facts = attentionFacts(t, item.computedFacts).filter(line => line !== title);
    const source = item.provenance.sourceLabel;
    const attribution = source && item.worktreeId && !item.provenance.outsideOrg ? agentAttribution(t, source) : source;
    const isExpanded = expandedId === item.id;
    const canConfirmCard = !item.requiresDetailReview || item.detailOpenedAt !== undefined;
    return <li key={item.id} className="cp-pending-card" data-pending-id={item.id} data-priority={item.priority}>
      <div className="cp-pending-head">
        <div className="cp-pending-badges">
          <span className="cp-bp-badge">{item.priority}</span>
          {compact && <span className="ag-time">{displayDateTime(item.createdAt)}</span>}
          {item.provenance.suggestedByContent && <span className="cp-bp-badge cp-pending-warn">{t("copilot.pending.suggestedByContent")}</span>}
          {!item.canUndo && <span className="cp-bp-badge cp-pending-warn">{t("copilot.pending.cannotUndo")}</span>}
          {(item.siblingConflict || item.conflictMessage) && <span className="cp-bp-badge cp-pending-warn">{t("copilot.pending.conflictBadge")}</span>}
          {item.status === "changes_requested" && <span className="cp-bp-badge">{t("copilot.pending.changesRequestedBadge")}</span>}
        </div>
        <strong><UserText>{title}</UserText></strong>
        {item.targetLabel && item.targetLabel !== title && <span className="ag-detail"><UserText>{item.targetLabel}</UserText></span>}
      </div>

      {submittedText && <div className="cp-pending-draft">
        <strong>{t("copilot.reminder.append")}</strong>
        <p><UserText>{submittedText}</UserText></p>
      </div>}
      {!submittedText && facts.length > 0 && <ul className="cp-pending-facts">
        {facts.map((line) => <li key={line}>{line}</li>)}
      </ul>}

      {item.requiresDetailReview && !item.detailOpenedAt && (
        <p className="cp-pending-gate">{t("copilot.pending.detailsRequired")}</p>
      )}

      {isExpanded && <div className="cp-pending-details">
        {compact && !settled && title !== summary && <p className="ag-detail"><UserText>{summary}</UserText></p>}
        {item.requireDetailReasons.length > 0 && <p className="ag-detail">
          <strong>{t("copilot.pending.reasonsLabel")}:</strong> {item.requireDetailReasons.map((reason) => reviewReason(t, item.computedFacts, reason)).join(" · ")}
        </p>}
        <p className="ag-detail">
          <strong>{t("copilot.pending.provenanceLabel")}:</strong> {t(`workspace.attention.trigger.${item.provenance.triggerKind}`)}{" "}
          {attribution && <UserText>{attribution}</UserText>}
          {item.provenance.outsideOrg ? ` · ${t("copilot.pending.outsideOrg")}` : ""}
        </p>
        {item.storageBytes > 0 && <p className="ag-detail">
          <strong>{t("copilot.pending.storageLabel")}:</strong> {displayStorageBytes(item.storageBytes)}
        </p>}
        {item.conflictMessage && <p className="cp-error" role="alert">{t("copilot.pending.conflict")}</p>}
        {item.targetKind === DRIVE_FILE_TARGET_KIND && <a className="ag-link" href={`#/file/${encodeURIComponent(item.targetId)}`}>
          <ExternalLink size={16}/>{t("copilot.pending.openDocument")}
        </a>}
        {item.worktreeId && <>
          <label className="cp-review-learning">
            <Checkbox disabled={!!actions.pending} checked={excluded.includes(item.id)} onChange={event => {
              const checked = event.target.checked;
              setExcluded(current => checked ? [...current, item.id] : current.filter(value => value !== item.id));
            }}/>
            {t("copilot.reference.exclude")}
          </label>
          <span className="ag-detail">{t("copilot.reference.discard")}</span>
          <ReviewReferences key={item.id} id={item.id}/>
        </>}
      </div>}

      {noteForId === item.id && <div className="cp-pending-note">
        <input type="text" value={revisionNote} onChange={(e) => setRevisionNote(e.target.value)}
          placeholder={t("copilot.pending.notePlaceholder")} aria-label={t("copilot.pending.noteLabel")} disabled={!!actions.pending}/>
        <Button variant="filled" {...actions.button("revise:" + item.id, !revisionNote.trim())} onClick={() => void requestChanges(item)}>
          {t("copilot.pending.sendChanges")}
        </Button>
        <Button variant="outlined" disabled={!!actions.pending} onClick={() => { setNoteForId(undefined); setRevisionNote(""); }}>
          {t("copilot.pending.cancel")}
        </Button>
      </div>}

      <div className="cp-pending-actions">
        {item.worktreeId && item.status === "pending" && item.targetKind === DRIVE_FILE_TARGET_KIND &&
          <Button variant="tonal" href={pendingComparisonHref(item.targetId, item.id)} target="_blank" rel="noopener noreferrer"
            onClick={() => { comparing.current = item.id; }}>
            {t("workspace.attention.defaultText.compareChanges")}
          </Button>}
        {canConfirmCard && <Button variant="filled" icon={Check} {...actions.button("confirm:" + item.id)}
          onClick={() => void confirmItem(item, !isExpanded && !item.detailOpenedAt)}>
          {t(settled ? "copilot.reminder.merge" : "copilot.pending.confirm")}
        </Button>}
        <Button variant="outlined" {...actions.button("details:" + item.id)} onClick={() => void openDetails(item)}>
          {isExpanded ? t("copilot.pending.hideDetails") : t("copilot.pending.viewDetails")}
        </Button>
        {!settled && item.worktreeId && <Button variant="outlined" disabled={!!actions.pending}
          onClick={() => setNoteForId((prev) => prev === item.id ? undefined : item.id)}>
          {t("copilot.pending.askForChanges")}
        </Button>}
        {!settled && <Button variant="outlined" {...actions.button("snooze:" + item.id)} onClick={() => void snoozeItem(item)}>
          {t("copilot.pending.later")}
        </Button>}
        <Button variant="outlined" icon={X} {...actions.button("discard:" + item.id)} onClick={() => void discardItem(item)}>
          {t("copilot.pending.discard")}
        </Button>
      </div>
    </li>;
  }

  if (compact && !allActiveItems.length && !undoableConfirmed.length && !directEdits.length && !statusMsg && !error) {
    return loaded && showClear ? <p className="ag-clear"><Check size={18} aria-hidden/>{t("copilot.work.clear")}</p> : null;
  }
  const onlyRecent = compact && !allActiveItems.length && (undoableConfirmed.length > 0 || directEdits.length > 0);
  return <section className="ag-section" aria-labelledby="ag-pending-changes">
    <h2 id="ag-pending-changes">
      {t(onlyRecent ? "copilot.pending.recentUndoHeading" : "copilot.pending.title")}
      {standalone.length > 0 && <span className="ag-count">{displayNumber(standalone.length)}</span>}
      {snoozedCount > 0 && <Button variant="outlined" onClick={() => setShowSnoozed((prev) => !prev)}>
        {showSnoozed ? t("copilot.pending.hideSnoozed") : t("copilot.pending.showSnoozed", { count: snoozedCount })}
      </Button>}
    </h2>
    {error && <p className="cp-error" role="alert">{error}</p>}
    {statusMsg && <p className="cp-bp-ok" role="status">{statusMsg}</p>}
    {activeItems.length === 0 && undoableConfirmed.length === 0 && directEdits.length === 0 && (
      <p className="ag-empty">{t("copilot.pending.empty")}</p>
    )}
    {standalone.length > 0 && <ul className="ag-list cp-pending-list">
      {standalone.map(renderItem)}
    </ul>}
    {related.length > 0 && <details className="cp-related-changes">
      <summary>{t("copilot.pending.relatedChanges", { count: related.length })}</summary>
      <ul className="ag-list cp-pending-list">{related.map(renderItem)}</ul>
    </details>}

    {(undoableConfirmed.length > 0 || directEdits.length > 0) && <div className={onlyRecent ? undefined : "cp-pending-recent"}>
      {!onlyRecent && <h3>{t("copilot.pending.recentUndoHeading")}</h3>}
      <ul className="ag-list">
        {directEdits.map((edit) => <li key={edit.id} className="ag-row" data-direct-edit-id={edit.id}>
          <div className="ag-text">
            <strong><UserText>{edit.fileName ?? edit.fileId}</UserText></strong>
            <span className="ag-detail">{t("copilot.pending.byYourSecretary", { capability: capabilityLabel(t, edit.capability) })}</span>
          </div>
          <CompareEdit edit={edit}/>
          <Button variant="outlined" {...actions.button("undoDirect:" + edit.id)} onClick={() => void undoDirect(edit)}>
            {t("copilot.pending.undo")}
          </Button>
        </li>)}
        {undoableConfirmed.map((item) => <li key={item.id} className="ag-row" data-confirmed-undo-id={item.id}>
          <div className="ag-text">
            <strong><UserText>{capabilityText(t, documentSummary(item.summary, item.targetLabel, item.provenance.sourceLabel))}</UserText></strong>
            <span className="ag-detail">{t("copilot.pending.confirmedCanUndo")}</span>
          </div>
          <Button variant="outlined" {...actions.button("undoPending:" + item.id)} onClick={() => void undoPending(item)}>
            {t("copilot.pending.undo")}
          </Button>
        </li>)}
      </ul>
    </div>}
  </section>;
}

function CompareEdit({ edit }: { edit: DirectSecretaryEditView }) {
  const t = useT();
  const [open, setOpen] = useState(false);
  const [provider, setProvider] = useState<FileRevisions>();
  const revisions = kindById(edit.fileKind)?.revisions;
  useEffect(() => {
    if (!revisions) return;
    let active = true;
    void revisions().then(result => { if (active) setProvider(result); }).catch(() => {
      // A file provider is optional. Undo remains available without it.
    });
    return () => { active = false; };
  }, [revisions]);
  const Comparison = provider?.Comparison;
  if (!Comparison || edit.beforeRevision < 1 || edit.afterRevision <= edit.beforeRevision) return null;
  return <>
    <Button variant="outlined" onClick={() => setOpen(true)}>{t("copilot.pending.compareEdit")}</Button>
    {open && <Suspense fallback={<LoadingBar placement="dialog" label={t("copilot.loading")}/>}>
      <Comparison fileId={edit.fileId} kind={edit.fileKind} left={edit.beforeRevision} right={edit.afterRevision}
        fixedLabels={{
          left: t("copilot.pending.beforeEdit", { revision: String(edit.beforeRevision) }),
          right: t("copilot.pending.afterEdit", { revision: String(edit.afterRevision) }),
        }} onClose={() => setOpen(false)}/>
    </Suspense>}
  </>;
}
