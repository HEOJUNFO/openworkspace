import type { Text } from "./texts.ts";
import type {
  DiagnosisCheckResult,
  Incident,
  IncidentSeverity,
  IncidentSignalInput,
  OpsRunbookSkillId,
  RemediationStepProposal,
} from "@open-workspace/core/aiops";
import { CREDENTIAL_ISSUE_KINDS } from "@open-workspace/core/outside-health-telemetry";
import type { MonitoringHealthSnapshot } from "@open-workspace/server-core/monitoring";

/*
 * Signal classification, correlation mapping, and diagnostic/remediation descriptors for all 10
 * operations runbook skills (Part O.2–O.4, BP63).
 */

export interface SignalClassification {
  component: string;
  runbookSkill: OpsRunbookSkillId;
  requiredPrivilege: string;
  fallbackPrivileges: readonly string[];
  defaultSeverity: IncidentSeverity;
  correlationKey: string;
}

export interface RunbookDescriptor {
  skillId: OpsRunbookSkillId;
  component: string;
  requiredPrivilege: string;
  fallbackPrivileges: readonly string[];
  diagnose: (t: Text, incident: Incident, snapshot?: MonitoringHealthSnapshot) => {
    readOnlyChecks: DiagnosisCheckResult[];
    likelyCauses: string[];
    proposedPlan: RemediationStepProposal[];
  };
}

const MAIL_TEXT_RE = /\b(mail|smtp|imap|dkim|spf|dmarc|mx|bounce|bounces|deferral|blocklist|deliverability)\b/i;

/**
 * Classifies an incoming operational signal into its component, runbook skill, required privilege,
 * and correlation key. When `batchHasMailSignal` is true, related certificate/DNS signals in the
 * same burst correlate into the unified `mail.delivery` incident (`ops-mail-delivery`).
 */
export function classifySignal(
  signal: IncidentSignalInput,
  options?: { batchHasMailSignal?: boolean; activeMailIncident?: boolean },
): SignalClassification {
  const kind = signal.kind.trim().toLowerCase();
  const comp = (signal.component ?? "").trim().toLowerCase();
  const text = `${signal.title} ${signal.summary ?? ""} ${JSON.stringify(signal.details ?? {})}`;
  const mentionsMail = comp.includes("mail") || kind.startsWith("mail.") || MAIL_TEXT_RE.test(text);

  // 1. Mail delivery (`ops-mail-delivery`): rising bounces + expiring TLS/mail cert + changed DNS/DKIM record -> 1 unified incident!
  if (
    mentionsMail
    || ((kind.startsWith("certificate.") || kind.startsWith("tls.") || kind.startsWith("dns.") || kind.startsWith("dkim."))
      && (options?.batchHasMailSignal || options?.activeMailIncident))
  ) {
    return {
      component: "mail.delivery",
      runbookSkill: "ops-mail-delivery",
      requiredPrivilege: signal.requiredPrivilege ?? "mail.policy.manage",
      fallbackPrivileges: ["outbound.mail.manage", "admin.security.manage"],
      defaultSeverity: kind.includes("bounce") || kind.includes("tls") || kind.includes("cert") ? "p0" : "p1",
      correlationKey: signal.correlationKey ?? "mail.delivery",
    };
  }

  // 2. Certificates (`ops-certificates`)
  if (kind.startsWith("certificate.") || kind.startsWith("tls.") || kind.startsWith("https.") || comp === "certificates" || comp === "tls") {
    return {
      component: "certificates",
      runbookSkill: "ops-certificates",
      requiredPrivilege: signal.requiredPrivilege ?? "admin.security.manage",
      fallbackPrivileges: ["identity.transport.read", "admin.settings.manage"],
      defaultSeverity: "p1",
      correlationKey: signal.correlationKey ?? "certificates",
    };
  }

  // 3. Backups (`ops-backups`)
  if (kind.startsWith("backup.") || kind.startsWith("restore.") || comp === "backups") {
    return {
      component: "backups",
      runbookSkill: "ops-backups",
      requiredPrivilege: signal.requiredPrivilege ?? "admin.retention.manage",
      fallbackPrivileges: ["admin.security.manage", "admin.export.manage"],
      defaultSeverity: "p1",
      correlationKey: signal.correlationKey ?? "backups",
    };
  }

  // 4. Disk & storage (`ops-disk-and-storage`)
  if (kind.startsWith("disk.") || kind.startsWith("storage.") || kind.startsWith("quota.") || comp === "storage" || comp === "disk") {
    return {
      component: "storage",
      runbookSkill: "ops-disk-and-storage",
      requiredPrivilege: signal.requiredPrivilege ?? "admin.storage.manage",
      fallbackPrivileges: ["admin.settings.manage"],
      defaultSeverity: "p1",
      correlationKey: signal.correlationKey ?? "storage",
    };
  }

  // 5. Queues & workers (`ops-queues-and-workers`)
  if (kind.startsWith("queue.") || kind.startsWith("worker.") || kind.startsWith("outbox.") || kind.startsWith("task.") || comp === "queues") {
    return {
      component: "queues",
      runbookSkill: "ops-queues-and-workers",
      requiredPrivilege: signal.requiredPrivilege ?? "admin.tasks.manage",
      fallbackPrivileges: ["admin.events.read", "admin.security.manage"],
      defaultSeverity: "p1",
      correlationKey: signal.correlationKey ?? "queues",
    };
  }

  // 5b. Outside connections health, circuit breakers & stewards (`ops-outside-connections`, Y.6, BP79)
  if (
    kind.startsWith("outside_connection.")
    || kind.startsWith("outside.breaker")
    || kind.startsWith("outside.connection.")
    || kind.startsWith("connection.breaker")
    || kind.startsWith("connection.health.")
    || comp === "outside.connection"
    || comp.startsWith("outside.connection:")
  ) {
    const connId = typeof signal.details?.connectionId === "string" && signal.details.connectionId.trim()
      ? signal.details.connectionId.trim()
      : undefined;
    return {
      component: "outside.connection",
      runbookSkill: "ops-outside-connections",
      requiredPrivilege: signal.requiredPrivilege ?? "automation.connections.manage",
      fallbackPrivileges: ["automation.flows.manage", "admin.incidents.manage"],
      defaultSeverity: "p1",
      correlationKey: signal.correlationKey ?? (connId ? `outside.connection:${connId}` : "outside.connection"),
    };
  }

  // 6. Data sync, outside connections & imports (`ops-data-sync`)
  if (
    kind.startsWith("data_sync.") || kind.startsWith("datasync.") || kind.startsWith("sync.")
    || kind.startsWith("import.") || kind.startsWith("flow.") || kind === "outside_error"
    || kind.startsWith("outside.") || kind.startsWith("connection.")
    || comp === "data.sync" || comp === "outside.connection"
  ) {
    return {
      component: comp === "outside.connection" ? "outside.connection" : "data.sync",
      runbookSkill: "ops-data-sync",
      requiredPrivilege: signal.requiredPrivilege ?? "automation.connections.manage",
      fallbackPrivileges: ["automation.flows.manage", "admin.tasks.manage"],
      defaultSeverity: "p1",
      correlationKey: signal.correlationKey ?? (comp === "outside.connection" ? "outside.connection" : "data.sync"),
    };
  }

  // 7. Model providers (`ops-model-providers`)
  if (kind.startsWith("model.") || kind.startsWith("models.") || kind.startsWith("provider.") || kind.startsWith("budget.") || comp === "models") {
    return {
      component: "models",
      runbookSkill: "ops-model-providers",
      requiredPrivilege: signal.requiredPrivilege ?? "models.connections.manage",
      fallbackPrivileges: ["models.budget.manage", "admin.settings.manage"],
      defaultSeverity: "p1",
      correlationKey: signal.correlationKey ?? "models",
    };
  }

  // 8. Sign-in anomalies (`ops-sign-in-anomalies`)
  if (
    kind.startsWith("signin.") || kind.startsWith("sign_in.") || kind.startsWith("auth.")
    || kind.startsWith("saml.") || kind.startsWith("sso.") || kind.startsWith("brute_force")
    || kind.startsWith("security.") || kind.startsWith("admin_privilege")
    || comp === "identity.signin" || comp === "security"
  ) {
    return {
      component: "identity.signin",
      runbookSkill: "ops-sign-in-anomalies",
      requiredPrivilege: signal.requiredPrivilege ?? "admin.security.manage",
      fallbackPrivileges: ["identity.sessions.manage"],
      defaultSeverity: "p0",
      correlationKey: signal.correlationKey ?? "identity.signin",
    };
  }

  // 9. Collaboration (`ops-collaboration`)
  if (kind.startsWith("collaboration.") || kind.startsWith("collab.") || kind.startsWith("websocket.") || kind.startsWith("office.") || comp === "collaboration") {
    return {
      component: "collaboration",
      runbookSkill: "ops-collaboration",
      requiredPrivilege: signal.requiredPrivilege ?? "workspace.services.manage",
      fallbackPrivileges: ["admin.tasks.manage", "admin.settings.manage"],
      defaultSeverity: "p1",
      correlationKey: signal.correlationKey ?? "collaboration",
    };
  }

  // 10. Upgrades (`ops-upgrades`)
  if (kind.startsWith("upgrade.") || kind.startsWith("migration.") || kind.startsWith("rollback.") || kind.startsWith("release.") || comp === "upgrades") {
    return {
      component: "upgrades",
      runbookSkill: "ops-upgrades",
      requiredPrivilege: signal.requiredPrivilege ?? "admin.setup.manage",
      fallbackPrivileges: ["workspace.services.manage", "admin.settings.manage"],
      defaultSeverity: "p1",
      correlationKey: signal.correlationKey ?? "upgrades",
    };
  }

  // Default fallback: queues/operations
  return {
    component: comp || "operations",
    runbookSkill: "ops-queues-and-workers",
    requiredPrivilege: signal.requiredPrivilege ?? "admin.tasks.manage",
    fallbackPrivileges: ["admin.security.manage", "admin.settings.manage"],
    defaultSeverity: "p2",
    correlationKey: signal.correlationKey ?? (comp || "operations"),
  };
}

export function severityRank(severity: IncidentSeverity): number {
  return severity === "p0" ? 0 : severity === "p1" ? 1 : 2;
}

export function higherSeverity(a: IncidentSeverity, b: IncidentSeverity): IncidentSeverity {
  return severityRank(a) <= severityRank(b) ? a : b;
}

const hasEvidence = (incident: Incident, pattern: RegExp) =>
  incident.evidence.some((e) => pattern.test(`${e.kind} ${e.title} ${e.summary}`));

export const runbookRegistry: Record<OpsRunbookSkillId, RunbookDescriptor> = {
  "ops-mail-delivery": {
    skillId: "ops-mail-delivery",
    component: "mail.delivery",
    requiredPrivilege: "mail.policy.manage",
    fallbackPrivileges: ["outbound.mail.manage", "admin.security.manage"],
    diagnose(t, incident, snapshot) {
      const hasBounce = hasEvidence(incident, /bounce|deferral|reject|5\d\d/i);
      const hasCert = hasEvidence(incident, /cert|tls|expir/i);
      const hasDns = hasEvidence(incident, /dns|dkim|spf|dmarc|mx/i);
      const expiringTls = (snapshot?.tls.certificates ?? []).filter((c) => c.expiresInSeconds <= 14 * 86_400);

      const readOnlyChecks: DiagnosisCheckResult[] = [
        {
          id: "mail.check.bounces",
          title: t("admin.runbook.mailDelivery"),
          status: hasBounce ? "fail" : "pass",
          summary: hasBounce
            ? t("admin.runbook.bounces")
            : t("admin.runbook.noBounces"),
        },
        {
          id: "mail.check.tls",
          title: t("admin.runbook.mailTls"),
          status: hasCert || expiringTls.length > 0 ? "fail" : "pass",
          summary: hasCert || expiringTls.length > 0
            ? t("admin.runbook.expiring")
            : t("admin.runbook.valid"),
          ...(expiringTls.length ? { detail: { certificates: expiringTls } } : {}),
        },
        {
          id: "mail.check.dns",
          title: t("admin.runbook.dns"),
          status: hasDns ? "fail" : "pass",
          summary: hasDns
            ? t("admin.runbook.drift")
            : t("admin.runbook.noDrift"),
        },
      ];

      const likelyCauses: string[] = [];
      if (hasDns) likelyCauses.push(t("admin.runbook.dnsCause"));
      if (hasCert || expiringTls.length > 0) likelyCauses.push(t("admin.runbook.tlsCause"));
      if (hasBounce) likelyCauses.push(t("admin.runbook.bounceCause"));
      if (!likelyCauses.length) likelyCauses.push(t("admin.runbook.mailCause"));

      const proposedPlan: RemediationStepProposal[] = [
        {
          stepId: "mail.restore-dns-dkim",
          title: t("admin.runbook.recheck"),
          effectPreview: t("admin.runbook.recheckInfo"),
          capability: "outbound.message.test",
          requiresConfirmation: true,
          verifyCheck: t("admin.runbook.recheckVerify"),
          fallbackNextStep: t("admin.runbook.recheckFallback"),
        },
        {
          stepId: "mail.renew-tls-cert",
          title: t("admin.runbook.rotate"),
          effectPreview: t("admin.runbook.rotateInfo"),
          requiresConfirmation: true,
          verifyCheck: t("admin.runbook.rotateVerify"),
          fallbackNextStep: t("admin.runbook.rotateFallback"),
        },
      ];
      return { readOnlyChecks, likelyCauses, proposedPlan };
    },
  },

  "ops-certificates": {
    skillId: "ops-certificates",
    component: "certificates",
    requiredPrivilege: "admin.security.manage",
    fallbackPrivileges: ["identity.transport.read"],
    diagnose(t, incident, snapshot) {
      const certs = snapshot?.tls.certificates ?? [];
      const expiring = certs.filter((c) => c.expiresInSeconds <= 14 * 86_400);
      const readOnlyChecks: DiagnosisCheckResult[] = [
        {
          id: "cert.check.expiry",
          title: t("admin.runbook.certificate"),
          status: expiring.length > 0 || hasEvidence(incident, /expir|cert|tls/i) ? "fail" : "pass",
          summary: expiring.length > 0
            ? t("admin.runbook.certCount", { count: expiring.length })
            : t("admin.runbook.certAlert"),
          detail: { certificates: certs },
        },
      ];
      return {
        readOnlyChecks,
        likelyCauses: [t("admin.runbook.certCause")],
        proposedPlan: [
          {
            stepId: "cert.renew",
            title: t("admin.runbook.renew"),
            effectPreview: t("admin.runbook.renewInfo"),
            requiresConfirmation: true,
            verifyCheck: t("admin.runbook.renewVerify"),
            fallbackNextStep: t("admin.runbook.renewFallback"),
          },
        ],
      };
    },
  },

  "ops-backups": {
    skillId: "ops-backups",
    component: "backups",
    requiredPrivilege: "admin.retention.manage",
    fallbackPrivileges: ["admin.security.manage"],
    diagnose(t, incident) {
      const readOnlyChecks: DiagnosisCheckResult[] = [
        {
          id: "backup.check.last_run",
          title: t("admin.runbook.backup"),
          status: hasEvidence(incident, /backup|stale|fail|restore/i) ? "fail" : "warn",
          summary: t("admin.runbook.backupState"),
        },
      ];
      return {
        readOnlyChecks,
        likelyCauses: [t("admin.runbook.backupCause")],
        proposedPlan: [
          {
            stepId: "backup.rerun-verify",
            title: t("admin.runbook.backupRun"),
            effectPreview: t("admin.runbook.backupInfo"),
            requiresConfirmation: true,
            verifyCheck: t("admin.runbook.backupVerify"),
            fallbackNextStep: t("admin.runbook.backupFallback"),
          },
        ],
      };
    },
  },

  "ops-disk-and-storage": {
    skillId: "ops-disk-and-storage",
    component: "storage",
    requiredPrivilege: "admin.storage.manage",
    fallbackPrivileges: ["admin.settings.manage"],
    diagnose(t, incident, snapshot) {
      const disk = snapshot?.storage.disk;
      const ratio = disk?.usageRatio ?? 0;
      const readOnlyChecks: DiagnosisCheckResult[] = [
        {
          id: "storage.check.disk",
          title: t("admin.runbook.disk"),
          status: ratio >= 0.85 || hasEvidence(incident, /disk|full|storage|quota/i) ? "fail" : "pass",
          summary: disk
            ? t("admin.runbook.usage", { percent: Math.round(ratio * 100), available: Math.round(disk.availableBytes / (1024 ** 3)) })
            : t("admin.runbook.diskState"),
          ...(disk ? { detail: { disk } } : {}),
        },
      ];
      return {
        readOnlyChecks,
        likelyCauses: [t("admin.runbook.diskCause")],
        proposedPlan: [
          {
            stepId: "storage.reclaim-and-adjust",
            title: t("admin.runbook.cleanup"),
            effectPreview: t("admin.runbook.cleanupInfo"),
            capability: "admin.storage.limits.set",
            requiresConfirmation: true,
            verifyCheck: t("admin.runbook.cleanupVerify"),
            fallbackNextStep: t("admin.runbook.cleanupFallback"),
          },
        ],
      };
    },
  },

  "ops-queues-and-workers": {
    skillId: "ops-queues-and-workers",
    component: "queues",
    requiredPrivilege: "admin.tasks.manage",
    fallbackPrivileges: ["admin.events.read", "admin.security.manage"],
    diagnose(t, incident, snapshot) {
      const queues = snapshot?.queues;
      const outbox = snapshot?.outbox;
      const hasBacklog = (queues?.totalFailed ?? 0) > 0 || (queues?.totalQueued ?? 0) > 100 || (outbox?.lagSeconds ?? 0) > 60;
      const readOnlyChecks: DiagnosisCheckResult[] = [
        {
          id: "queues.check.depth",
          title: t("admin.runbook.queues"),
          status: hasBacklog || hasEvidence(incident, /queue|worker|outbox|task|lag/i) ? "fail" : "pass",
          summary: queues
            ? t("admin.runbook.queueState", { queued: queues.totalQueued, retrying: queues.totalRetrying, failed: queues.totalFailed, lag: outbox?.lagSeconds ?? 0 })
            : t("admin.runbook.backlog"),
          ...(queues ? { detail: { queues, outbox } } : {}),
        },
      ];
      return {
        readOnlyChecks,
        likelyCauses: [t("admin.runbook.queueCause")],
        proposedPlan: [
          {
            stepId: "queues.retry-stalled",
            title: t("admin.runbook.retry"),
            effectPreview: t("admin.runbook.retryInfo"),
            capability: "admin.task.retry",
            requiresConfirmation: true,
            verifyCheck: t("admin.runbook.retryVerify"),
            fallbackNextStep: t("admin.runbook.retryFallback"),
          },
        ],
      };
    },
  },

  "ops-data-sync": {
    skillId: "ops-data-sync",
    component: "data.sync",
    requiredPrivilege: "automation.connections.manage",
    fallbackPrivileges: ["automation.flows.manage", "admin.tasks.manage"],
    diagnose(t, incident) {
      const readOnlyChecks: DiagnosisCheckResult[] = [
        {
          id: "datasync.check.errors",
          title: t("admin.runbook.sync"),
          status: hasEvidence(incident, /sync|flow|import|schema|drift/i) ? "fail" : "warn",
          summary: t("admin.runbook.syncState"),
        },
      ];
      return {
        readOnlyChecks,
        likelyCauses: [t("admin.runbook.syncCause")],
        proposedPlan: [
          {
            stepId: "datasync.pause-and-retest",
            title: t("admin.runbook.pause"),
            effectPreview: t("admin.runbook.pauseInfo"),
            capability: "automation.admin.flow.pause",
            requiresConfirmation: true,
            verifyCheck: t("admin.runbook.pauseVerify"),
            fallbackNextStep: t("admin.runbook.pauseFallback"),
          },
        ],
      };
    },
  },

  "ops-outside-connections": {
    skillId: "ops-outside-connections",
    component: "outside.connection",
    requiredPrivilege: "automation.connections.manage",
    fallbackPrivileges: ["automation.flows.manage", "admin.incidents.manage"],
    diagnose(t, incident) {
      const latestDetails = incident.evidence.at(-1)?.details ?? {};
      const connectionId = typeof latestDetails.connectionId === "string" ? latestDetails.connectionId : undefined;
      const connectionName = typeof latestDetails.connectionName === "string" ? latestDetails.connectionName : connectionId ?? t("admin.runbook.outside");
      const credentialIssue = typeof latestDetails.credentialIssueKind === "string" && latestDetails.credentialIssueKind !== "none"
        ? latestDetails.credentialIssueKind
        : undefined;
      const issue = CREDENTIAL_ISSUE_KINDS.find(kind => kind === credentialIssue);
      const issueLabel = issue && issue !== "none" ? t(`admin.runbook.credential.${issue}`) : credentialIssue;
      const outsideContact = latestDetails.outsideContact as { name?: string; email?: string; note?: string } | undefined;
      const heldRunsCount = typeof latestDetails.heldRunsCount === "number" ? latestDetails.heldRunsCount : undefined;

      const readOnlyChecks: DiagnosisCheckResult[] = [
        {
          id: "outside.check.breaker",
          title: t("admin.runbook.breaker", { name: connectionName }),
          status: hasEvidence(incident, /breaker|open|5\d\d|timeout|unreachable|error/i) ? "fail" : "warn",
          summary: heldRunsCount !== undefined
            ? t("admin.runbook.held", { name: connectionName, count: heldRunsCount })
            : t("admin.runbook.isolated", { name: connectionName }),
          detail: {
            ...(connectionId ? { connectionId } : {}),
            ...(heldRunsCount !== undefined ? { heldRunsCount } : {}),
            ...(outsideContact ? { outsideContact, autoEmailDisabled: true } : {}),
          },
        },
        {
          id: "outside.check.credentials",
          title: t("admin.runbook.credentials"),
          status: credentialIssue || hasEvidence(incident, /credential|refused_signin|oauth_refresh_error|aging_key|overdue|lag/i) ? "fail" : "pass",
          summary: issueLabel
            ? t("admin.runbook.credentialIssue", { issue: issueLabel })
            : t("admin.runbook.accepted"),
        },
      ];

      const likelyCauses: string[] = [];
      if (issueLabel) {
        likelyCauses.push(t("admin.runbook.credentialCause", { issue: issueLabel }));
      } else {
        likelyCauses.push(t("admin.runbook.outsideCause", { name: connectionName }));
      }
      if (outsideContact?.name || outsideContact?.email) {
        likelyCauses.push(
          t("admin.runbook.contact", { contact: [outsideContact.name, outsideContact.email].filter(Boolean).join(" · ") }),
        );
      }

      const proposedPlan: RemediationStepProposal[] = [
        {
          stepId: "outside-connections.probe-and-recover",
          title: t("admin.runbook.probe", { name: connectionName }),
          effectPreview: t("admin.runbook.probeInfo"),
          capability: "automation.health.probe",
          requiresConfirmation: true,
          verifyCheck: t("admin.runbook.probeVerify"),
          fallbackNextStep: t("admin.runbook.probeFallback"),
        },
      ];
      return { readOnlyChecks, likelyCauses, proposedPlan };
    },
  },

  "ops-model-providers": {
    skillId: "ops-model-providers",
    component: "models",
    requiredPrivilege: "models.connections.manage",
    fallbackPrivileges: ["models.budget.manage", "admin.settings.manage"],
    diagnose(t, incident) {
      const readOnlyChecks: DiagnosisCheckResult[] = [
        {
          id: "models.check.providers",
          title: t("admin.runbook.models"),
          status: hasEvidence(incident, /model|provider|budget|latency|rate_limit/i) ? "fail" : "warn",
          summary: t("admin.runbook.modelState"),
        },
      ];
      return {
        readOnlyChecks,
        likelyCauses: [t("admin.runbook.modelCause")],
        proposedPlan: [
          {
            stepId: "models.switch-fallback",
            title: t("admin.runbook.fallback"),
            effectPreview: t("admin.runbook.fallbackInfo"),
            capability: "models.connection.test",
            requiresConfirmation: true,
            verifyCheck: t("admin.runbook.fallbackVerify"),
            fallbackNextStep: t("admin.runbook.fallbackAction"),
          },
        ],
      };
    },
  },

  "ops-sign-in-anomalies": {
    skillId: "ops-sign-in-anomalies",
    component: "identity.signin",
    requiredPrivilege: "admin.security.manage",
    fallbackPrivileges: ["identity.sessions.manage"],
    diagnose(t, incident) {
      const readOnlyChecks: DiagnosisCheckResult[] = [
        {
          id: "signin.check.audit",
          title: t("admin.runbook.auth"),
          status: hasEvidence(incident, /signin|sign_in|brute|saml|sso|auth|privilege/i) ? "fail" : "warn",
          summary: t("admin.runbook.authState"),
        },
      ];
      return {
        readOnlyChecks,
        likelyCauses: [t("admin.runbook.authCause")],
        proposedPlan: [
          {
            stepId: "signin.revoke-sessions-enforce-mfa",
            title: t("admin.runbook.revoke"),
            effectPreview: t("admin.runbook.revokeInfo"),
            capability: "admin.setting.change",
            requiresConfirmation: true,
            verifyCheck: t("admin.runbook.revokeVerify"),
            fallbackNextStep: t("admin.runbook.revokeFallback"),
          },
        ],
      };
    },
  },

  "ops-collaboration": {
    skillId: "ops-collaboration",
    component: "collaboration",
    requiredPrivilege: "workspace.services.manage",
    fallbackPrivileges: ["admin.tasks.manage", "admin.settings.manage"],
    diagnose(t, incident, snapshot) {
      const sessions = snapshot?.sessions;
      const readOnlyChecks: DiagnosisCheckResult[] = [
        {
          id: "collab.check.sessions",
          title: t("admin.runbook.collab"),
          status: snapshot?.database.state === "down" || hasEvidence(incident, /collab|websocket|room|disconnect/i) ? "fail" : "pass",
          summary: sessions
            ? t("admin.runbook.rooms", { rooms: sessions.collaborationRooms, people: sessions.collaborationParticipants, sockets: sessions.websockets.live })
            : t("admin.runbook.collabState"),
          ...(sessions ? { detail: { sessions } } : {}),
        },
      ];
      return {
        readOnlyChecks,
        likelyCauses: [t("admin.runbook.collabCause")],
        proposedPlan: [
          {
            stepId: "collab.verify-and-drain",
            title: t("admin.runbook.save"),
            effectPreview: t("admin.runbook.saveInfo"),
            requiresConfirmation: true,
            verifyCheck: t("admin.runbook.saveVerify"),
            fallbackNextStep: t("admin.runbook.saveFallback"),
          },
        ],
      };
    },
  },

  "ops-upgrades": {
    skillId: "ops-upgrades",
    component: "upgrades",
    requiredPrivilege: "admin.setup.manage",
    fallbackPrivileges: ["workspace.services.manage", "admin.settings.manage"],
    diagnose(t, incident, snapshot) {
      const readOnlyChecks: DiagnosisCheckResult[] = [
        {
          id: "upgrades.check.health",
          title: t("admin.runbook.upgrade"),
          status: snapshot && !snapshot.ready || hasEvidence(incident, /upgrade|migration|rollback|hold/i) ? "fail" : "warn",
          summary: snapshot
            ? t("admin.runbook.version", {
              version: snapshot.version,
              status: t(`admin.runbook.state.${snapshot.status}`),
              worker: t(`admin.runbook.state.${snapshot.worker.state}`),
            })
            : t("admin.runbook.upgradeState"),
        },
      ];
      return {
        readOnlyChecks,
        likelyCauses: [t("admin.runbook.upgradeCause")],
        proposedPlan: [
          {
            stepId: "upgrades.verify-or-rollback",
            title: t("admin.runbook.release"),
            effectPreview: t("admin.runbook.releaseInfo"),
            requiresConfirmation: true,
            verifyCheck: t("admin.runbook.releaseVerify"),
            fallbackNextStep: t("admin.runbook.releaseFallback"),
          },
        ],
      };
    },
  },
};
