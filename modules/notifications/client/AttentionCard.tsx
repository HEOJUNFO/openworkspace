import { pendingButton } from "@open-workspace/client-core/ui/usePendingAction";
import { useCallback, useEffect, useRef, useState } from "react";
import { createPortal } from "react-dom";
import { useSession } from "@open-workspace/client-core/account";
import { AgentAvatar } from "@open-workspace/client-core/AgentAvatar";
import { attentionComparison, attentionFacts, attentionDefaultText, attentionSource, attentionText, notifyAttentionChanged, openAttentionDetail, showAttentionSnackbar, useAttentionCardHost, useInlineAttention } from "@open-workspace/client-core/attention";
import { ProductIcon } from "@open-workspace/client-core/shell";
import { Button } from "@open-workspace/client-core/ui/Button";
import { IconButton } from "@open-workspace/client-core/ui/IconButton";
import { useLiveEvents } from "@open-workspace/client-core/live";
import { useT } from "@open-workspace/client-core/i18n";
import { composing, UserText } from "@open-workspace/client-core/text";
import { Bell, BellOff, ChevronRight, Clock3, Moon, TriangleAlert, X } from "@open-workspace/client-core/ui/icons";
import type { AgentOwnerBadge } from "@open-workspace/core/agent-face";
import type { AttentionAction, AttentionItemView, AttentionNextCardResponse, NotificationPause } from "@open-workspace/core/attention";
import {
  actAttention,
  collapseAttention,
  dismissAttention,
  getAttentionPreferences,
  liveTypes,
  mark,
  muteAttentionKind,
  nextAttentionCard,
  presentAttention,
  readCount,
  readPage,
  refresh,
  setPauseDialog,
  setUnread,
  usePauseDialog,
  showOnDesktop,
  snoozeAttention,
  undoAttention,
  useVersion,
} from "./data";
import { resumedCard, SHORT_SNOOZE_MINUTES, type ResumeWindow } from "./resume";
import { WorkspacePause } from "./WorkspacePause";
import { NoticeReview, reviewFor, useNoticeReview } from "./NoticeReview";
import "./notifications.css";

/*
 * Part K.4: Bottom-right Single Attention Card.
 * - Strictly ONE card at a time — NEVER stacked!
 * - P0 shows immediately with desktop notification (when granted) and NEVER auto-collapses (`role="alert"`, `aria-live="assertive"`).
 * - P1/P2 shows only when the person is free (`nextcard` checks Calendar meetings/focus/working hours/OOO) and auto-collapses
 *   back into the Bell without marking seen after `cardCollapseSeconds` (default 30s), pausing while hovered or focused.
 * - Primary action button is OMITTED whenever `requiresDetailReview && !openedAt` (K.4 / N.4).
 */

export default function AttentionCard() {
  const t = useT();
  const session = useSession();
  const host = useAttentionCardHost();
  const version = useVersion();
  const [card, setCard] = useState<AttentionNextCardResponse>();
  const [busy, setBusy] = useState("");
  const [showSnooze, setShowSnooze] = useState(false);
  const [hovered, setHovered] = useState(false);
  const [focused, setFocused] = useState(false);
  const review = useNoticeReview();
  const choosingPause = usePauseDialog();
  const paused = hovered || focused || !!review || choosingPause;
  const presentedRef = useRef<Set<string>>(new Set());
  const resume = useRef<ResumeWindow>(undefined);
  const request = useRef(0);
  const active = useRef(false);

  // The session owns delivery even when a page replaces its header or has no bell.
  useEffect(() => {
    active.current = true;
    void readCount().then(({ unread }) => { if (active.current) setUnread(unread); }, () => undefined);
    return () => {
      active.current = false;
      setUnread(undefined);
    };
  }, []);
  useLiveEvents(liveTypes, (event) => {
    void refresh();
    if (!event.type.endsWith(".created")) return;
    const id = (event.data as { notification?: string }).notification;
    if (!id) return;
    void Promise.all([
      readPage({ limit: 5, unread: true }),
      getAttentionPreferences().catch(() => undefined),
    ]).then(([page, prefs]) => {
      if (!active.current || !prefs || prefs.pausedUntil || prefs.focusUntil) return;
      const told = page.notifications.find((entry) => entry.id === id);
      if (!told) return;
      const isUrgentP0 = told.level === "P0" && !told.popupSuppressed;
      const isChosenKind = Boolean(told.kind && prefs?.desktopKinds?.includes(told.kind));
      if (isUrgentP0 || isChosenKind) void showOnDesktop(told);
    }, () => undefined);
  }, () => void refresh());

  const load = useCallback(async () => {
    const current = ++request.current;
    try {
      const previous = resume.current;
      const next = await nextAttentionCard(previous === "quiet" ? undefined : previous);
      if (!active.current || current !== request.current) return;
      resume.current = resumedCard(previous, next);
      setCard(next);
      if (next.item) {
        if ((next.item.state === "new" || next.item.state === "snoozed") && !presentedRef.current.has(next.item.id)) {
          presentedRef.current.add(next.item.id);
          const id = next.item.id;
          void presentAttention(id).catch(() => presentedRef.current.delete(id));
        }
        if (next.item.level === "P0" && !next.item.popupSuppressed) {
          void showOnDesktop(next.item);
        }
      }
    } catch {
      if (active.current && current === request.current) setCard(undefined);
    }
  }, []);

  const saved = (value: NotificationPause) => {
    if (!active.current) return;
    ++request.current;
    if (value.pausedUntil || value.focusUntil) resume.current = "quiet";
    setShowSnooze(false);
    setCard(previous => previous && { ...previous, item: undefined, pausedUntil: value.pausedUntil, focusUntil: value.focusUntil });
    void load();
  };
  const controls = <WorkspacePause pause={card} reload={load} saved={saved}/>;

  useEffect(() => { void load(); }, [load, version]);

  // Gently poll every 30s so a waiting P1/P2 surfaces once a meeting ends or a snooze expires.
  useEffect(() => {
    const timer = window.setInterval(() => { void load(); }, 30_000);
    return () => window.clearInterval(timer);
  }, [load]);

  const item = card?.item;
  const inline = useInlineAttention(item);
  const id = item?.id;
  const skipEmpty = useCallback(() => {
    if (!id) return;
    // A superseded review should neither take the first slot after focus nor mark the notice as read.
    if (resume.current && resume.current !== "quiet" && resume.current.lastId === id) resume.current = "quiet";
    void collapseAttention(id, true).then(load, () => undefined);
  }, [id, load]);
  const collapseSeconds = card?.cardCollapseSeconds ?? 30;
  // Relocating the card unmounts its old element without a blur or pointer-leave event.
  useEffect(() => { setHovered(false); setFocused(false); }, [host, Boolean(item)]);
  useEffect(() => { setShowSnooze(false); }, [item?.id]);

  // Auto-collapse untouched P1/P2 card into Bell WITHOUT marking seen (P0 NEVER auto-collapses).
  useEffect(() => {
    if (!item || item.level === "P0" || paused || showSnooze || busy !== "") return;
    const timer = window.setTimeout(() => {
      void collapseAttention(item.id, inline || !host).then(() => {
        notifyAttentionChanged();
        void load();
      }, () => undefined);
    }, Math.max(5, collapseSeconds) * 1000);
    return () => window.clearTimeout(timer);
  }, [item?.id, item?.level, collapseSeconds, paused, showSnooze, busy, load, inline, host]);

  // Escape collapses non-P0 card (ignoring IME composition).
  useEffect(() => {
    if (review || choosingPause || !item || inline || (item.level === "P0" && !showSnooze)) return;
    const onKey = (event: KeyboardEvent) => {
      if (event.key === "Escape" && !composing(event)) {
        if (showSnooze) {
          setShowSnooze(false);
          return;
        }
        void collapseAttention(item.id).then(() => {
          notifyAttentionChanged();
          void load();
        }, () => undefined);
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [item, inline, load, showSnooze, review, choosingPause]);

  if (!item || !host || inline || (review && item.level !== "P0")) return <>{controls}{review}</>;

  const primaryAction: AttentionAction | undefined = item.actions.find((a) => a.primary) ?? item.actions[0];
  // Strictly omit primary action on card when mandatory detail review hasn't been opened yet (K.4 / N.4).
  const needsReview = item.requiresDetailReview && !item.openedAt;
  const inPlace = reviewFor(item);
  const personalUpdate = item.personalAgent && item.link === "/#/chat/agent" && !item.decision && !item.requiresDetailReview && !item.actions.length;
  const comparison = attentionComparison(item);
  const canConfirmFromCard = Boolean(primaryAction) && !needsReview && !comparison;
  const warnings = [
    needsReview && t("notifications.attention.reviewRequired"),
    item.decision && !item.canUndo && t("notifications.attention.cannotUndo"),
  ].filter(Boolean).join(" ");
  const sessionUser = session?.principal?.user;
  const personalOwner: AgentOwnerBadge | undefined = item.personalAgent?.owner
    ?? (sessionUser ? { kind: "person", id: sessionUser.id, name: sessionUser.name, ...(sessionUser.picture ? { picture: sessionUser.picture } : {}) } : undefined);

  async function onPrimary(action: AttentionAction) {
    if (!item) return;
    setBusy(action.id);
    try {
      const res = await actAttention({ id: item.id, actionId: action.id, via: "card" });
      notifyAttentionChanged();
      void refresh();
      const undo = undoAttention(res.item, action);
      showAttentionSnackbar({
        text: t("notifications.attention.actionDone", { action: attentionDefaultText(t, action.label) }),
        ...(undo && { undoLabel: t("notifications.attention.undo"), onUndo: undo }),
      });
      await load();
    } finally {
      setBusy("");
    }
  }

  async function onSnooze(minutes: number) {
    if (!item) return;
    setBusy("snooze");
    try {
      await snoozeAttention(item.id, Date.now() + minutes * 60_000);
      presentedRef.current.delete(item.id);
      notifyAttentionChanged();
      void refresh();
      showAttentionSnackbar({ text: t("notifications.attention.snoozed") });
      await load();
    } finally {
      setBusy("");
    }
  }

  async function onMuteKind() {
    if (!item) return;
    setBusy("mute");
    try {
      await muteAttentionKind(item.kind, item.id);
      notifyAttentionChanged();
      void refresh();
      showAttentionSnackbar({ text: t("notifications.attention.mutedKind") });
      await load();
    } finally {
      setBusy("");
    }
  }

  async function onDismiss() {
    if (!item) return;
    setBusy("dismiss");
    try {
      if (inPlace) await collapseAttention(item.id);
      else await dismissAttention(item.id);
      notifyAttentionChanged();
      void refresh();
      await load();
    } finally {
      setBusy("");
    }
  }

  const isP0 = item.level === "P0";
  const title = attentionText(t, item, item.title);
  // Tasks already puts the due date and urgency in the localized title.
  const detail = item.body || (item.kind === "todos.task.due" && !isP0 ? undefined : item.levelReason);
  const draft = comparison && item.facts?.summaryLines?.length ? attentionFacts(t, item.facts) : undefined;
  const body = !draft && detail && attentionText(t, item, detail);
  const factsText = !draft && formatFacts(item, t);

  const later = <Button
        icon={Clock3}
        expanded={showSnooze}
        data-testid="attention-card-later"
        disabled={busy !== ""}
        onClick={() => setShowSnooze((v) => !v)}
      >
        {t("notifications.attention.later")}
      </Button>;
  const content = <section
    className={`nt-at-card nt-at-card-${item.level.toLowerCase()}`}
    role={isP0 ? "alert" : "region"}
    aria-live={isP0 ? "assertive" : "polite"}
    aria-label={title}
    data-testid="attention-card"
    data-inline={host.inline ? "" : undefined}
    data-level={item.level}
    data-item-id={item.id}
    onMouseEnter={() => setHovered(true)}
    onMouseLeave={() => setHovered(false)}
    onFocus={() => setFocused(true)}
    onBlur={event => { if (!event.currentTarget.contains(event.relatedTarget)) setFocused(false); }}
  >
    <div className="nt-at-card-head">
      {item.personalAgent ? <AgentAvatar
        agentId={item.personalAgent.id}
        agentName={item.personalAgent.name}
        face={item.personalAgent.face}
        state={item.personalAgent.state}
        size={32}
        owner={personalOwner}
      /> : <span className="nt-at-card-symbol"><Bell size={18} aria-hidden/></span>}
      <div className="nt-at-card-badges">
        {item.personalAgent && <strong><UserText>{item.personalAgent.name}</UserText></strong>}
        <span className="nt-at-card-kind">{attentionSource(t, item)}</span>
        {(isP0 || item.level === "P1") && <span className={`nt-level nt-level-${item.level.toLowerCase()}`}>
          {isP0 ? t("notifications.attention.urgent") : t("notifications.attention.important")}
        </span>}
        {item.onBehalfOfUserName && <span className="nt-state-pill">{t("notifications.attention.onBehalfOf", { name: item.onBehalfOfUserName })}</span>}
        {item.provenance?.outsideOrg && (
          <span className="nt-state-pill nt-state-warn">
            <TriangleAlert size={14}/> {t("notifications.attention.externalContent")}
            {item.provenance.sourceLabel ? ` · ${item.provenance.sourceLabel}` : ""}
          </span>
        )}
        {!item.provenance?.outsideOrg && item.provenance?.triggerKind === "content" && (
          <span className="nt-state-pill" data-testid="attention-card-content-badge">
            {t("notifications.attention.contentTriggered")}
            {item.provenance.sourceLabel ? ` · ${item.provenance.sourceLabel}` : ""}
          </span>
        )}
      </div>
      <IconButton icon={X} className="nt-at-card-close" label={t(inPlace ? "notifications.review.hide" : "notifications.attention.dismiss")} disabled={busy !== ""} onClick={() => void onDismiss()}/>
    </div>

    {inPlace ? <NoticeReview key={item.id} entry={item} placement="card" later={later} onEmpty={skipEmpty}/> : <>
    {draft ? <Button className="nt-at-draft" data-testid="attention-card-details"
      title={t("notifications.attention.viewDetails")} disabled={busy !== ""} onClick={() => openAttentionDetail(item.id)}>
      <ProductIcon kind={item.facts?.documentKind ?? item.app} size={36}/>
      <span className="nt-at-draft-text">
        <strong className="nt-at-card-title"><UserText>{title}</UserText></strong>
        <span className="nt-at-card-body">
          <UserText>{draft.slice(0, 2).join(" · ")}</UserText>
          {draft.length > 2 && <span>{t("notifications.attention.moreFacts", { count: draft.length - 2 })}</span>}
        </span>
      </span>
      <ChevronRight size={18} aria-hidden/>
    </Button> : <div className="nt-at-card-title">{title}</div>}
    {body && body !== title && <div className="nt-at-card-body">{body}</div>}
    {factsText && factsText !== title && factsText !== body && <div className="nt-at-card-facts">{factsText}</div>}
    {primaryAction && warnings && <div className="nt-at-card-warn"><TriangleAlert size={16}/> {warnings}</div>}

    <div className="nt-at-card-actions">
      <IconButton icon={BellOff} className="nt-at-card-mute" label={t("notifications.attention.stopSuggesting")}
        data-testid="attention-card-mute" {...pendingButton(busy === "mute", busy !== "")} onClick={() => void onMuteKind()}/>
      {later}
      {personalUpdate ? <Button variant="tonal" href={item.link} data-testid="attention-card-details"
        onClick={() => void mark({ ids: [item.id] }).then(refresh, refresh)}>
        {t(item.personalAgent?.state === "done" ? "notifications.attention.viewResult" : "notifications.attention.openConversation")}
      </Button> : !draft && <Button
        variant={canConfirmFromCard ? "text" : "tonal"}
        data-testid="attention-card-details"
        disabled={busy !== ""}
        onClick={() => openAttentionDetail(item.id)}
      >
        {t("notifications.attention.viewDetails")}
      </Button>}
      {comparison && <Button variant="tonal" href={comparison} target="_blank" rel="noopener noreferrer" disabled={busy !== ""}>
        {t("workspace.attention.defaultText.compareChanges")}
      </Button>}
      {canConfirmFromCard && primaryAction && <Button
        variant="filled"
        data-testid="attention-card-primary"
        {...pendingButton(busy === primaryAction.id, busy !== "")}
        onClick={() => void onPrimary(primaryAction)}
      >
        {attentionDefaultText(t, primaryAction.label)}
      </Button>}
    </div>

    </>}
    {showSnooze && <div className="nt-at-card-snooze">
      <Button variant="outlined" disabled={busy !== ""} onClick={() => void onSnooze(SHORT_SNOOZE_MINUTES)}>{t("notifications.attention.snooze15m")}</Button>
      <Button variant="outlined" disabled={busy !== ""} onClick={() => void onSnooze(60)}>{t("notifications.attention.snooze1h")}</Button>
      <Button variant="outlined" disabled={busy !== ""} onClick={() => void onSnooze(24 * 60)}>{t("notifications.attention.snoozeTomorrow")}</Button>
      <Button icon={Moon} className="nt-pause-all" aria-haspopup="dialog" onClick={() => setPauseDialog(true)}>{t("workspace.doNotDisturb")}</Button>
    </div>}
  </section>;
  return <>{controls}{review}{createPortal(content, host.element)}</>;
}

function formatFacts(item: AttentionItemView, t: ReturnType<typeof useT>): string {
  const parts: string[] = [];
  if (item.facts?.summaryLines?.length) parts.push(...attentionFacts(t, item.facts));
  if (item.facts?.kind === "document" && parts.length) return parts.join(" · ");
  if (typeof item.facts?.cellsRemoved === "number" && item.facts.cellsRemoved > 0) {
    parts.push(t("notifications.attention.factsCellsDeleted", { count: item.facts.cellsRemoved }));
  }
  if (typeof item.facts?.paragraphsRemoved === "number" && item.facts.paragraphsRemoved > 0) {
    parts.push(t("notifications.attention.factsParagraphsDeleted", { count: item.facts.paragraphsRemoved }));
  }
  if (item.facts?.reachesExternal) parts.push(t("notifications.attention.factsExternal"));
  return parts.join(" · ");
}
