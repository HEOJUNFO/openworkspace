import { documentCount, type PendingChangeComputedFacts } from "@open-workspace/core/pending-changes";
import type { MessageParams } from "@open-workspace/intl/messages";

type Translate = (id: string, params?: MessageParams) => string;

// The signed audit snapshot includes the original reasons. Render known gate output without rewriting it.
export function reviewReason(t: Translate, facts: PendingChangeComputedFacts, reason: string): string {
  if (reason === "Reaches outside the organization") return t("workspace.attention.factExternal");
  if (reason === "Suggested by content from outside the organization") return t("copilot.pending.externalSuggestion");
  if (reason === "Sensitivity label status could not be verified; review details before confirming") {
    return t("copilot.pending.unknownSensitivity");
  }
  const labels = /^Document carries a sensitivity label \((.*)\)$/s.exec(reason);
  if (labels) return t("copilot.pending.sensitive", { labels: labels[1] });
  if (reason.startsWith("Deletes ")) {
    const metric = documentCount(facts, reason.slice("Deletes ".length) + " removed");
    if (metric) return t(`workspace.attention.document.${metric.key}`, { count: metric.count });
  }
  const removal = /^Removes (\d+) (cells|paragraphs) \(threshold: (\d+)\)$/.exec(reason);
  if (removal) {
    const key = removal[2] === "cells" ? "cellsRemoved" : "paragraphsRemoved";
    const count = facts[key];
    if (count && count === Number(removal[1])) {
      const change = t(`workspace.attention.document.${key}`, { count });
      return t("copilot.pending.threshold", { change, limit: Number(removal[3]) });
    }
  }
  return reason;
}
