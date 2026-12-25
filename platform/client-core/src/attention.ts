import { useSyncExternalStore, type ReactNode } from "react";
import { isAttentionTodo, safeAttentionHref, type AttentionItemView } from "@open-workspace/core/attention";
import { documentCount, PENDING_CHANGE_RESOURCE, pendingComparisonHref, requestFact, type PendingChangeComputedFacts } from "@open-workspace/core/pending-changes";
import type { MessageParams } from "@open-workspace/intl/messages";
import { capabilityLabel, capabilityText } from "./capabilities";
import { displayInputNumber } from "./localization";

/*
 * Part K (K.4, K.5, K.8): Shared Attention Detail Panel store, snackbar with Undo,
 * and contribution point allowing app modules to render app-specific content inside
 * the shared Detail Panel without leaving the current page.
 */

export interface AttentionSnackbarNotice {
  id: number;
  text: string;
  undoLabel?: string;
  onUndo?: () => Promise<void> | void;
}

export type AttentionDetailRenderer = (item: AttentionItemView) => ReactNode;

// Only the workspace owns the card's destination. Changing pages must preserve the same portal.
const hostListeners = new Set<() => void>();
let workspaceHost: { element: HTMLElement; inline: boolean } | undefined;
export function workspaceAttentionHost(node: HTMLElement | null) {
  if (!node) return;
  const inline = node.hasAttribute("data-inline");
  workspaceHost = { element: node, inline };
  for (const listener of hostListeners) listener();
  const shell = node.parentElement!;
  function clearNoticeSpace() {
    shell.style.removeProperty("--ow-notice-height");
    shell.style.removeProperty("--ow-frame-height");
  }
  const observer = inline ? new ResizeObserver(() => {
    const height = node.offsetHeight;
    if (!height) return clearNoticeSpace();
    shell.style.setProperty("--ow-notice-height", `${height}px`);
    shell.style.setProperty("--ow-frame-height", "calc(100dvh - var(--ow-frame-top, 0px) - var(--ow-notice-height))");
  }) : undefined;
  observer?.observe(node);
  return () => {
    observer?.disconnect();
    if (inline) clearNoticeSpace();
    if (workspaceHost?.element !== node) return;
    workspaceHost = undefined;
    for (const listener of hostListeners) listener();
  };
}

export function useAttentionCardHost() {
  return useSyncExternalStore(
    listener => { hostListeners.add(listener); return () => { hostListeners.delete(listener); }; },
    () => workspaceHost,
  );
}

// An open app can already be showing the exact destination of a non-urgent card. Keep its unread
// delivery in the bell. Removing the view immediately releases its destinations.
const inlineLinks = new Set<ReadonlySet<string>>();
const inlineListeners = new Set<() => void>();
export function showAttentionInline(links: ReadonlySet<string>) {
  inlineLinks.add(links);
  for (const listener of inlineListeners) listener();
  return () => {
    inlineLinks.delete(links);
    for (const listener of inlineListeners) listener();
  };
}

export function useInlineAttention(item?: AttentionItemView) {
  return useSyncExternalStore(
    listener => { inlineListeners.add(listener); return () => { inlineListeners.delete(listener); }; },
    () => {
      if (!item?.link || item.level === "P0" || item.requiresDetailReview) return false;
      const link = item.link;
      return [...inlineLinks].some(links => links.has(link));
    },
  );
}

let openDetailId: string | undefined;
const detailListeners = new Set<() => void>();

/** Opens the shared Attention Detail Panel on the right without navigating away from the current page. */
export function openAttentionDetail(id: string): void {
  openDetailId = id;
  for (const listener of detailListeners) listener();
}

/** Closes the shared Attention Detail Panel. */
export function closeAttentionDetail(): void {
  if (openDetailId === undefined) return;
  openDetailId = undefined;
  for (const listener of detailListeners) listener();
}

export function useOpenAttentionDetailId(): string | undefined {
  return useSyncExternalStore(
    (listener) => {
      detailListeners.add(listener);
      return () => { detailListeners.delete(listener); };
    },
    () => openDetailId,
  );
}

/* ---- Local cross-surface sync (Bell <-> Card <-> Detail Panel) ---- */

const changeListeners = new Set<() => void>();

export function notifyAttentionChanged(): void {
  for (const listener of changeListeners) listener();
}

export function subscribeAttentionChanged(listener: () => void): () => void {
  changeListeners.add(listener);
  return () => { changeListeners.delete(listener); };
}

/* ---- Bottom-centre confirmation snackbar with optional Undo ---- */

let snackbarSeq = 0;
let currentSnackbar: AttentionSnackbarNotice | undefined;
let snackbarTimer: number | undefined;
const snackbarListeners = new Set<() => void>();

function emitSnackbar(): void {
  for (const listener of snackbarListeners) listener();
}

export function dismissAttentionSnackbar(): void {
  if (snackbarTimer !== undefined) {
    window.clearTimeout(snackbarTimer);
    snackbarTimer = undefined;
  }
  if (!currentSnackbar) return;
  currentSnackbar = undefined;
  emitSnackbar();
}

export function showAttentionSnackbar(notice: Omit<AttentionSnackbarNotice, "id">, durationMs = 8000): void {
  if (snackbarTimer !== undefined) {
    window.clearTimeout(snackbarTimer);
    snackbarTimer = undefined;
  }
  currentSnackbar = { ...notice, id: ++snackbarSeq };
  emitSnackbar();
  if (typeof window !== "undefined") {
    snackbarTimer = window.setTimeout(() => {
      snackbarTimer = undefined;
      currentSnackbar = undefined;
      emitSnackbar();
    }, durationMs);
  }
}

export function useAttentionSnackbar(): AttentionSnackbarNotice | undefined {
  return useSyncExternalStore(
    (listener) => {
      snackbarListeners.add(listener);
      return () => { snackbarListeners.delete(listener); };
    },
    () => currentSnackbar,
  );
}

/* ---- Contribution point for app-specific Detail Panel content (K.5, K.8) ---- */

const detailRenderers = new Map<string, AttentionDetailRenderer>();

/** Registers an app-specific renderer for an exact attention kind id or prefix (e.g. `"copilot."`). */
export function registerAttentionDetailRenderer(kindOrPrefix: string, renderer: AttentionDetailRenderer): () => void {
  detailRenderers.set(kindOrPrefix, renderer);
  return () => {
    if (detailRenderers.get(kindOrPrefix) === renderer) detailRenderers.delete(kindOrPrefix);
  };
}

/** Finds the most specific registered renderer for an attention item, if any. */
export function findAttentionDetailRenderer(item: AttentionItemView): AttentionDetailRenderer | undefined {
  const exact = detailRenderers.get(item.kind);
  if (exact) return exact;
  for (const [prefix, renderer] of detailRenderers) {
    if (prefix.endsWith(".") && item.kind.startsWith(prefix)) return renderer;
  }
  return undefined;
}

/** Modules can declare additional kinds with a description before a translation is installed. */
export function attentionKindName(t: (id: string) => string, id: string, description?: string): string {
  const key = `workspace.attention.kindName.${id}`;
  const label = t(key);
  if (label !== key) return label;
  return description && description !== id ? description : t("workspace.attention.notification");
}

/** Private agent messages use the general notice delivery policy, including on older servers. */
export function attentionSource(t: (id: string) => string, item: AttentionItemView) {
  if (item.personalAgent && item.app === "copilot" && item.category === "message") return t("workspace.attention.privateAgent");
  return attentionKindName(t, item.kind);
}

type Translate = (id: string, params?: MessageParams) => string;

/** Older worktree alerts linked both actions to the original. Only repair that exact local route. */
export function attentionComparison(item: AttentionItemView) {
  if (!isAttentionTodo(item.state) || item.kind !== PENDING_CHANGE_RESOURCE || item.facts?.kind !== "document" || item.resource?.type !== item.kind) return;
  const diff = item.secondLevelLinks.find(link => link.kind === "diff");
  const href = safeAttentionHref(diff?.href);
  if (!href) return;
  if (href !== item.secondLevelLinks.find(link => link.kind === "document")?.href) return href;
  const original = /^\/#\/file\/([^/?#]+)$/.exec(href);
  if (!original) return;
  try {
    return pendingComparisonHref(decodeURIComponent(original[1]), item.resource.id);
  } catch {
    return;
  }
}

/** The agent directory stores a generated attribution alongside the personal agent's name. */
export function agentAttribution(t: Translate, label: string) {
  const generated = /^(.+) · (.+)'s agent$/.exec(label);
  return generated ? t("workspace.attention.agentAttribution", { name: generated[1], owner: generated[2] }) : label;
}

/** Only replace the legacy Office default when both the attribution and the file name match. */
export function documentSummary(text: string, name?: string, author?: string) {
  return name && author && text === `${author} updated ${name}` ? name : text;
}

export function attentionFacts(t: Translate, facts: PendingChangeComputedFacts) {
  return facts.summaryLines.map(line => {
    if (facts.kind !== "document") {
      const fact = requestFact(facts, line, displayInputNumber);
      return fact ? t(`workspace.attention.request.${fact.key}`, fact.params) : attentionDefaultText(t, line);
    }
    const metric = documentCount(facts, line);
    if (metric) return t(`workspace.attention.document.${metric.key}`, { count: metric.count });
    if (facts.sheetsTouched?.length && line === `Sheets touched: ${facts.sheetsTouched.join(", ")}`) {
      return t("workspace.attention.document.sheets", { names: facts.sheetsTouched.join(", ") });
    }
    if (facts.documentKind === "base" && line.startsWith("Tables touched: ")) {
      return t("workspace.attention.document.tables", { names: line.slice("Tables touched: ".length) });
    }
    if (line === "Formatting or metadata updated") return t("workspace.attention.document.format");
    if (line === "Document formatting updated") return t("workspace.attention.document.docFormat");
    if (line === "Presentation updated") return t("workspace.attention.document.presentation");
    if (line === "Smart table updated") return t("workspace.attention.document.base");
    if (line === "No content changes detected") return t("workspace.attention.document.none");
    if (facts.documentKind && line === `${facts.documentKind} content updated`) return t("workspace.attention.document.content");
    return line;
  });
}

/** Older records sometimes carry the kind or the proposed action in place of a sentence. */
export function attentionText(t: Translate, item: Partial<Pick<AttentionItemView, "kind" | "facts" | "provenance" | "secondLevelLinks" | "account">>, text: string) {
  if (item.kind === PENDING_CHANGE_RESOURCE && item.facts?.kind === "document" && text === item.account) {
    const name = item.secondLevelLinks?.find(link => link.kind === "document")?.label;
    return documentSummary(text, name, item.provenance?.sourceLabel);
  }
  if (item.kind === text) return attentionKindName(t, text);
  if (item.facts?.capability === text) return capabilityLabel(t, text);
  const lines = item.facts?.summaryLines;
  if (item.facts && lines?.length && lines.join(" · ") === text) return attentionFacts(t, item.facts).join(" · ");
  if (text.startsWith("Action: ")) return attentionDefaultText(t, text);
  return capabilityText(t, text);
}

/** These exact defaults are also present in older stored notifications. Preserve custom labels and summaries. */
const attentionDefaults: Record<string, string> = {
  "Action: drive.file.update": "updateFile",
  "Action: approvals.request.decide": "decideApproval",
  Approve: "approve", Decline: "decline", Confirm: "confirm", Discard: "discard", "Open request": "openRequest",
  "Mark completed": "markCompleted",
  "Compare changes": "compareChanges",
  "Open document": "openDocument",
  "Open decision": "openDecision",
  "Pending changes": "pendingChanges",
  "Approve or decline this pending request.": "requestEffect",
  "Can be undone in one step after confirmation.": "undoConfirmed",
  "Use Undo if this confirmed change should be reverted.": "undoChange",
  "This action cannot be undone.": "noUndo",
  "Cannot be undone once approved.": "noUndoApproved",
  "Cannot be undone once confirmed.": "noUndoConfirmed",
  "Confirmed document changes can be undone in one step.": "undoDocument",
  "Decided decisions can be reopened if conditions change.": "reopenDecision",
  "Expired drafts cannot be restored; ask the agent to generate a fresh draft if needed.": "expiredDraft",
  "Cannot be undone once confirmed": "noUndoConfirmed",
};
export function attentionDefaultText(t: (id: string) => string, text: string): string {
  const key = Object.hasOwn(attentionDefaults, text) ? attentionDefaults[text] : undefined;
  if (key) return t(`workspace.attention.defaultText.${key}`);
  const action = /^Action: ([\w-]+(?:\.[\w-]+)+)$/.exec(text);
  return action ? capabilityLabel(t, action[1]) : capabilityText(t, text);
}
