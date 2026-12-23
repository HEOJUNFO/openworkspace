import type {
  SecurityAlertAuditFilter, SecurityAlertKind, SecurityAlertSeverity, SecurityAlertStatus,
} from "@open-workspace/core/admin-reports";
import type { StoredSecurityAlert } from "@open-workspace/server-core/security-alerts";
import type { Migration } from "./migration.ts";

/*
 * Organization security alerts (Alert Center; BP16), migration 435.
 * Each alert belongs strictly to one workspace and is deduplicated per (workspace_id, dedupe_key)
 * so repeated evaluations or redelivered events refresh counts and timestamps without duplicating rows.
 */
const table = (time: string) => `
  CREATE TABLE admin_security_alerts (
    workspace_id TEXT NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
    id TEXT NOT NULL,
    kind TEXT NOT NULL,
    severity TEXT NOT NULL,
    status TEXT NOT NULL,
    title TEXT NOT NULL,
    summary TEXT NOT NULL,
    dedupe_key TEXT NOT NULL,
    actor_id TEXT,
    actor_name TEXT,
    resource_type TEXT,
    resource_id TEXT,
    event_count INTEGER NOT NULL,
    first_seen_at ${time} NOT NULL,
    last_seen_at ${time} NOT NULL,
    assignee TEXT,
    resolution_note TEXT,
    updated_by TEXT,
    updated_at ${time} NOT NULL,
    audit_filter TEXT NOT NULL,
    PRIMARY KEY (workspace_id, id)
  );
  CREATE UNIQUE INDEX idx_admin_security_alerts_dedupe ON admin_security_alerts (workspace_id, dedupe_key);
  CREATE INDEX idx_admin_security_alerts_workspace_status ON admin_security_alerts (workspace_id, status, last_seen_at DESC, id ASC);
`;

export const securityAlertsMigration: Migration = {
  id: 435,
  name: "admin security alerts",
  sqlite: table("INTEGER"),
  postgres: table("BIGINT"),
};

export const securityAlertsTables = ["admin_security_alerts"] as const;

export interface SecurityAlertRow {
  workspace_id: string;
  id: string;
  kind: string;
  severity: string;
  status: string;
  title: string;
  summary: string;
  dedupe_key: string;
  actor_id: string | null;
  actor_name: string | null;
  resource_type: string | null;
  resource_id: string | null;
  event_count: number;
  first_seen_at: number | string;
  last_seen_at: number | string;
  assignee: string | null;
  resolution_note: string | null;
  updated_by: string | null;
  updated_at: number | string;
  audit_filter: string;
}

// Earlier records contain plain text. Keep the fallback and its arguments together on a deduplicating update.
export function securityAlertSummary({ summary, display }: StoredSecurityAlert): string {
  return display ? JSON.stringify({ alertText: 1, summary, display }) : summary;
}

function readSummary(summary: string): Pick<StoredSecurityAlert, "summary" | "display"> {
  if (summary.startsWith('{"alertText":1,')) {
    try {
      const value = JSON.parse(summary);
      const display = value.display;
      if (typeof value.summary === "string" && typeof display?.variant === "string"
        && display.parameters && typeof display.parameters === "object" && !Array.isArray(display.parameters)
        && Object.values(display.parameters).every((v) => typeof v === "string" || typeof v === "number")) {
        return { summary: value.summary, display };
      }
    } catch {
      // A legacy summary may itself start with punctuation.
    }
  }
  return { summary };
}

export function securityAlertOf(row: SecurityAlertRow): StoredSecurityAlert {
  return {
    id: row.id,
    workspace: row.workspace_id,
    kind: row.kind as SecurityAlertKind,
    severity: row.severity as SecurityAlertSeverity,
    status: row.status as SecurityAlertStatus,
    title: row.title,
    ...readSummary(row.summary),
    dedupeKey: row.dedupe_key,
    ...(row.actor_id ? { actorId: row.actor_id } : {}),
    ...(row.actor_name ? { actorName: row.actor_name } : {}),
    ...(row.resource_type ? { resourceType: row.resource_type } : {}),
    ...(row.resource_id ? { resourceId: row.resource_id } : {}),
    eventCount: Number(row.event_count),
    firstSeenAt: Number(row.first_seen_at),
    lastSeenAt: Number(row.last_seen_at),
    ...(row.assignee ? { assignee: row.assignee } : {}),
    ...(row.resolution_note ? { resolutionNote: row.resolution_note } : {}),
    ...(row.updated_by ? { updatedBy: row.updated_by } : {}),
    updatedAt: Number(row.updated_at),
    auditFilter: JSON.parse(row.audit_filter) as SecurityAlertAuditFilter,
  };
}

export const securityAlertColumns = `
  workspace_id, id, kind, severity, status, title, summary, dedupe_key,
  actor_id, actor_name, resource_type, resource_id, event_count,
  first_seen_at, last_seen_at, assignee, resolution_note, updated_by, updated_at, audit_filter
`.trim().replaceAll(/\s+/g, " ");

export function securityAlertValues(alert: StoredSecurityAlert) {
  return [
    alert.workspace, alert.id, alert.kind, alert.severity, alert.status,
    alert.title, securityAlertSummary(alert), alert.dedupeKey,
    alert.actorId ?? null, alert.actorName ?? null,
    alert.resourceType ?? null, alert.resourceId ?? null,
    alert.eventCount, alert.firstSeenAt, alert.lastSeenAt,
    alert.assignee ?? null, alert.resolutionNote ?? null,
    alert.updatedBy ?? null, alert.updatedAt,
    JSON.stringify(alert.auditFilter),
  ];
}
