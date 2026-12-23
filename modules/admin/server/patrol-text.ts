import type { PatrolCheckResult, PatrolPrediction } from "@open-workspace/core/aiops";
import type { Text } from "./texts.ts";

// A scheduled patrol and the person reading its history can have different languages.
export function displayCheck(t: Text, check: Omit<PatrolCheckResult, "title" | "summary">): PatrolCheckResult {
  const d = check.detail ?? {};
  const result = (title: string, summary: string) => ({ ...check, title, summary });
  switch (check.id) {
    case "patrol.backups": {
      const title = t("admin.patrol.backups");
      if (d.held) return result(title, t("admin.patrol.backupHeld"));
      if (typeof d.backupAgeHours !== "number") return result(title, t("admin.patrol.backupMissing"));
      return result(title, t(check.status === "ok" ? "admin.patrol.backupRecent" : "admin.patrol.backupStale", { hours: d.backupAgeHours }));
    }
    case "patrol.certificates": {
      const title = t("admin.patrol.certificates");
      if (typeof d.daysRemaining !== "number") return result(title, t("admin.patrol.noCert"));
      return result(title, t(check.status === "ok" ? "admin.patrol.nearest" : "admin.patrol.short", { days: d.daysRemaining }));
    }
    case "patrol.disk": {
      const percent = Math.round(Number(d.usageRatio) * 100);
      return result(t("admin.patrol.disk"), typeof d.daysRemaining === "number"
        ? t("admin.patrol.growth", { percent, days: d.daysRemaining })
        : t("admin.patrol.usage", { percent }));
    }
    case "patrol.queues":
      return result(t("admin.patrol.queues"), t("admin.patrol.queueSummary", { queued: Number(d.queuedTasks), failed: Number(d.failedTasks) }));
    case "patrol.flows":
      return result(t("admin.patrol.flows"), d.failedFlows ? t("admin.patrol.flowsFailed", { count: Number(d.failedFlows) }) : t("admin.patrol.flowsOk"));
    case "patrol.data_sync":
      return result(t("admin.patrol.sync"), d.syncErrors ? t("admin.patrol.syncFailed", { count: Number(d.syncErrors) }) : t("admin.patrol.syncOk"));
    case "patrol.models_budget": {
      const title = t("admin.patrol.models");
      const count = Number(d.degradedProviders ?? 0);
      if (typeof d.budgetUsageRatio === "number") {
        const percent = Math.round(d.budgetUsageRatio * 100);
        return result(title, count ? t("admin.patrol.budgetDegraded", { percent, count }) : t("admin.patrol.budget", { percent }));
      }
      const amount = Number(d.spentMicros ?? 0) / 1_000_000;
      return result(title, count ? t("admin.patrol.degraded", { count, amount }) : t("admin.patrol.uncapped", { amount }));
    }
    default:
      return result("title" in check ? String(check.title) : check.id, "summary" in check ? String(check.summary) : "");
  }
}

export function displayPrediction(t: Text, prediction: PatrolPrediction, checks: PatrolCheckResult[]): PatrolPrediction {
  const days = prediction.daysRemaining;
  const date = Date.parse(prediction.projectedAt);
  switch (prediction.kind) {
    case "certificate_expiry":
      return { ...prediction, title: t("admin.patrol.approaching"), summary: t("admin.patrol.prediction", { days, date }) };
    case "disk_full":
      return { ...prediction, title: t("admin.patrol.days", { days }), summary: t("admin.patrol.full", { days, date }) };
    case "budget_exhaustion": {
      const ratio = checks.find(check => check.id === "patrol.models_budget")?.detail?.budgetUsageRatio;
      if (typeof ratio !== "number") return prediction;
      return { ...prediction, title: t("admin.patrol.budgetLow"), summary: t("admin.patrol.budgetWarning", { percent: Math.round(ratio * 100), days }) };
    }
    default:
      return prediction;
  }
}
