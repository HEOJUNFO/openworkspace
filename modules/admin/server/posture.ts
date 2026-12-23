import { workspacePage } from "@open-workspace/server-core/address";
import { passwordPolicyKeys, signInRequirementKeys } from "@open-workspace/core/accounts";
import type { ConfigValue } from "@open-workspace/core/configuration";
import type { ExecutionContext } from "@open-workspace/core/context";
import { WorkspaceError } from "@open-workspace/core/errors";
import { administers } from "@open-workspace/core/organization";
import {
  gradeForPostureScore, securityPostureCapability, type PostureCategory, type PostureSeverity,
  type SecurityPostureCheck, type SecurityPostureReport,
} from "@open-workspace/core/security-posture";
import { sessionSettingKeys } from "@open-workspace/core/session-control";
import { transportSettingKeys } from "@open-workspace/core/transport";
import { trustedDomainSettingKeys } from "@open-workspace/core/trusted-domains";
import { grantedAdminPrivilege } from "@open-workspace/server-core/admin-roles";
import type { Capability } from "@open-workspace/server-core/capabilities";
import type { Config } from "@open-workspace/server-core/config";
import type { ConfigurationService } from "@open-workspace/server-core/config/service";
import type { RetentionPort } from "@open-workspace/server-core/retention";
import type { PostureSignals } from "@open-workspace/server-core/security-posture";
import { texts } from "./texts.ts";

/*
 * Security posture recommendations (BP31):
 * evaluates live deployment & organization security controls via `CONFIGURATION`, `POSTURE_SIGNALS`,
 * and `RETENTION_PORT`, producing a weighted 0-100 posture score, grade, and prioritized remediation links.
 */

const SEVERITY_ORDER: Record<PostureSeverity, number> = { high: 0, medium: 1, low: 2 };
const STATUS_ORDER: Record<SecurityPostureCheck["status"], number> = { action_needed: 0, pass: 1, not_applicable: 2 };

export interface SecurityPostureOptions {
  configuration: ConfigurationService;
  config: Config;
  signals?: PostureSignals;
  retention?: RetentionPort;
  now?: () => number;
}

export function securityPostureCapabilities(options: SecurityPostureOptions): Capability[] {
  const { configuration, config, signals, retention } = options;
  const clock = options.now ?? (() => Date.now());

  const readSetting = async <T extends ConfigValue,>(key: string, workspace: string, fallback: T): Promise<T> => {
    try {
      const val = await configuration.value<T>(key, { organization: workspace });
      return val === undefined || val === null ? fallback : val;
    } catch {
      return fallback;
    }
  };

  return [{
    definition: securityPostureCapability,
    run: async (rawInput, context: ExecutionContext): Promise<SecurityPostureReport> => {
      if (!administers(context.role) && !context.scopes.includes("admin") && !grantedAdminPrivilege(context)) {
        throw new WorkspaceError("forbidden", "Only organization administrators can view security posture recommendations.");
      }
      const input = (rawInput ?? {}) as { category?: PostureCategory; severity?: PostureSeverity };
      const workspace = context.workspace;

      const [
        secondStep,
        securityKey,
        pwMinLength,
        pwStrong,
        pwReuse,
        requireEncrypted,
        webSessionHours,
        appSessionHours,
        trustedDomainsOnly,
        spamFilter,
        virusScan,
        blockExec,
        nativeMailMode,
        identitySignal,
        orgSignal,
        mailSignal,
        retentionRules,
        retentionHolds,
      ] = await Promise.all([
        readSetting<string>(signInRequirementKeys.secondStep, workspace, "optional"),
        readSetting<string>(signInRequirementKeys.securityKey, workspace, "optional"),
        readSetting<number>(passwordPolicyKeys.minLength, workspace, 8),
        readSetting<boolean>(passwordPolicyKeys.strong, workspace, true),
        readSetting<boolean>(passwordPolicyKeys.reuse, workspace, false),
        readSetting<boolean>(transportSettingKeys.requireEncrypted, workspace, false),
        readSetting<number>(sessionSettingKeys.web, workspace, 336),
        readSetting<number>(sessionSettingKeys.apps, workspace, 16),
        readSetting<boolean>(trustedDomainSettingKeys.only, workspace, false),
        readSetting<boolean>("mail.security.spamFilterEnabled", workspace, true),
        readSetting<boolean>("mail.security.virusScanEnabled", workspace, true),
        readSetting<boolean>("mail.security.blockExecutableAttachments", workspace, true),
        readSetting<string>("mail.native.mode", workspace, "off"),
        signals?.identity(workspace).catch(() => undefined),
        signals?.organization(workspace).catch(() => undefined),
        signals?.mail(workspace).catch(() => undefined),
        retention ? retention.listRules(context).catch(() => []) : Promise.resolve([]),
        retention ? retention.listHolds(context).catch(() => []) : Promise.resolve([]),
      ]);

      const deploymentHttps = Boolean(workspacePage(config)?.startsWith("https://"));
      const mfaEnforced = secondStep === "required" || securityKey === "required";
      const ssoEnabled = (identitySignal?.enabledSsoProviderCount ?? 0) > 0 || Boolean(config.oidc.issuer);
      const pwStrongEnough = pwMinLength >= 12 && pwStrong && !pwReuse;
      const sessionsTight = webSessionHours <= 168 && appSessionHours <= 24;
      const activeMembers = orgSignal?.activeMembers ?? 1;
      const activeAdmins = orgSignal?.activeAdmins ?? 1;
      const joinPolicy = orgSignal?.joinPolicy ?? "invitation";
      const excessiveAdmins = activeMembers >= 5 && (activeAdmins / activeMembers > 0.4 || activeAdmins > 10);
      const adminHygienePass = joinPolicy !== "anyone" && !excessiveAdmins;
      const scimActive = (identitySignal?.scimActiveTokenCount ?? 0) > 0;
      const hasRetention = retentionRules.length > 0 || retentionHolds.length > 0;

      const t = await texts(context);
      const toggle = (on: boolean) => on ? t("admin.posture.value.on") : t("admin.posture.value.off");
      const requirement = (value: string) => {
        if (value === "required") return t("admin.posture.value.required");
        if (value === "optional") return t("admin.posture.value.optional");
        if (value === "disabled") return t("admin.posture.value.disabled");
        return value;
      };
      const step = requirement(secondStep);
      const keys = requirement(securityKey);
      const policy = joinPolicy === "anyone" ? t("admin.posture.value.anyone")
        : joinPolicy === "domain" ? t("admin.posture.value.domain") : t("admin.posture.value.invitation");
      const checks: SecurityPostureCheck[] = [
        {
          id: "auth.mfa",
          category: "authentication",
          severity: "high",
          status: mfaEnforced ? "pass" : "action_needed",
          title: t("admin.posture.auth.mfa.title"),
          summary: mfaEnforced
            ? t("admin.posture.auth.mfa.pass", { step, keys })
            : t("admin.posture.auth.mfa.fail"),
          recommendation: t("admin.posture.auth.mfa.recommendation"),
          currentValue: t("admin.posture.auth.mfa.current", { step, keys }),
          remediationHref: "#/admin/p/identity.authentication",
          remediationCapability: "admin.setting.change",
          settingKey: signInRequirementKeys.secondStep,
          weight: 18,
        },
        {
          id: "transport.https",
          category: "transport",
          severity: "high",
          status: requireEncrypted && deploymentHttps ? "pass" : "action_needed",
          title: t("admin.posture.transport.https.title"),
          summary: requireEncrypted && deploymentHttps
            ? t("admin.posture.transport.https.pass")
            : !requireEncrypted ? t("admin.posture.transport.https.off") : t("admin.posture.transport.https.url"),
          recommendation: t("admin.posture.transport.https.recommendation"),
          currentValue: t("admin.posture.transport.https.current", { enabled: toggle(requireEncrypted), scheme: deploymentHttps ? "https" : "http" }),
          remediationHref: "#/admin/p/identity.transport",
          remediationCapability: "admin.setting.change",
          settingKey: transportSettingKeys.requireEncrypted,
          weight: 16,
        },
        {
          id: "auth.password_policy",
          category: "authentication",
          severity: "high",
          status: pwStrongEnough ? "pass" : "action_needed",
          title: t("admin.posture.auth.password_policy.title"),
          summary: pwStrongEnough
            ? t("admin.posture.auth.password_policy.pass", { length: pwMinLength })
            : t("admin.posture.auth.password_policy.fail", { length: pwMinLength, strong: toggle(pwStrong), reuse: toggle(pwReuse) }),
          recommendation: t("admin.posture.auth.password_policy.recommendation"),
          currentValue: t("admin.posture.auth.password_policy.current", { length: pwMinLength, strong: toggle(pwStrong), reuse: toggle(pwReuse) }),
          remediationHref: "#/admin/p/identity.passwords",
          remediationCapability: "admin.setting.change",
          settingKey: passwordPolicyKeys.minLength,
          weight: 14,
        },
        {
          id: "auth.sso",
          category: "authentication",
          severity: "medium",
          status: ssoEnabled ? "pass" : "action_needed",
          title: t("admin.posture.auth.sso.title"),
          summary: ssoEnabled
            ? t("admin.posture.auth.sso.pass", { count: identitySignal?.enabledSsoProviderCount ?? 0, deployment: config.oidc.issuer ? "yes" : "no" })
            : t("admin.posture.auth.sso.fail"),
          recommendation: t("admin.posture.auth.sso.recommendation"),
          currentValue: ssoEnabled ? t("admin.posture.value.configured") : t("admin.posture.value.notConfigured"),
          remediationHref: "#/admin/p/identity.sso",
          remediationCapability: "identity.sso.provider.create",
          weight: 10,
        },
        {
          id: "sharing.trusted_domains",
          category: "sharing",
          severity: "medium",
          status: trustedDomainsOnly ? "pass" : "action_needed",
          title: t("admin.posture.sharing.trusted_domains.title"),
          summary: trustedDomainsOnly
            ? t("admin.posture.sharing.trusted_domains.pass", { count: orgSignal?.trustedDomainsCount ?? 0 })
            : t("admin.posture.sharing.trusted_domains.fail"),
          recommendation: t("admin.posture.sharing.trusted_domains.recommendation"),
          currentValue: trustedDomainsOnly ? t("admin.posture.sharing.trusted_domains.current", { count: orgSignal?.trustedDomainsCount ?? 0 }) : t("admin.posture.sharing.trusted_domains.unrestricted"),
          remediationHref: "#/admin/p/organization.trustedDomains",
          remediationCapability: "admin.setting.change",
          settingKey: trustedDomainSettingKeys.only,
          weight: 10,
        },
        {
          id: "directory.admin_hygiene",
          category: "directory",
          severity: "high",
          status: adminHygienePass ? "pass" : "action_needed",
          title: t("admin.posture.directory.admin_hygiene.title"),
          summary: adminHygienePass
            ? t("admin.posture.directory.admin_hygiene.pass", { policy, admins: activeAdmins, members: activeMembers })
            : joinPolicy === "anyone" ? t("admin.posture.directory.admin_hygiene.open") : t("admin.posture.directory.admin_hygiene.excess", { admins: activeAdmins, members: activeMembers }),
          recommendation: t("admin.posture.directory.admin_hygiene.recommendation"),
          currentValue: t("admin.posture.directory.admin_hygiene.current", { policy, admins: activeAdmins, members: activeMembers }),
          remediationHref: "#/admin/p/organization.users",
          remediationCapability: "organization.member.update",
          weight: 10,
        },
        {
          id: "auth.session_lifetime",
          category: "authentication",
          severity: "medium",
          status: sessionsTight ? "pass" : "action_needed",
          title: t("admin.posture.auth.session_lifetime.title"),
          summary: sessionsTight
            ? t("admin.posture.auth.session_lifetime.pass", { web: webSessionHours, apps: appSessionHours })
            : t("admin.posture.auth.session_lifetime.fail", { web: webSessionHours, apps: appSessionHours }),
          recommendation: t("admin.posture.auth.session_lifetime.recommendation"),
          currentValue: t("admin.posture.auth.session_lifetime.current", { web: webSessionHours, apps: appSessionHours }),
          remediationHref: "#/admin/p/identity.sessions",
          remediationCapability: "admin.setting.change",
          settingKey: sessionSettingKeys.web,
          weight: 8,
        },
        {
          id: "mail.security",
          category: "mail",
          severity: "medium",
          status: (() => {
            const filtersGood = spamFilter && virusScan && blockExec;
            if (nativeMailMode === "off" && !mailSignal?.configuredDomains) {
              return filtersGood ? "pass" : "action_needed";
            }
            const dnsGood = !mailSignal || mailSignal.configuredDomains === 0
              || (mailSignal.dkimReadyDomains >= mailSignal.configuredDomains
                && mailSignal.spfReadyDomains >= mailSignal.configuredDomains
                && mailSignal.dmarcReadyDomains >= mailSignal.configuredDomains);
            return filtersGood && dnsGood ? "pass" : "action_needed";
          })(),
          title: t("admin.posture.mail.security.title"),
          summary: (spamFilter && virusScan && blockExec)
            ? t("admin.posture.mail.security.pass", {
              domains: mailSignal?.configuredDomains ?? 0,
              dkim: mailSignal?.dkimReadyDomains ?? 0,
              spf: mailSignal?.spfReadyDomains ?? 0,
              dmarc: mailSignal?.dmarcReadyDomains ?? 0,
            })
            : t("admin.posture.mail.security.fail", { spam: toggle(spamFilter), virus: toggle(virusScan), block: toggle(blockExec) }),
          recommendation: t("admin.posture.mail.security.recommendation"),
          currentValue: t("admin.posture.mail.security.current", { spam: toggle(spamFilter), virus: toggle(virusScan), block: toggle(blockExec) }),
          remediationHref: "#/admin/p/mail.settings",
          remediationCapability: "admin.setting.change",
          settingKey: "mail.security.spamFilterEnabled",
          weight: 8,
        },
        {
          id: "governance.retention",
          category: "governance",
          severity: "medium",
          status: hasRetention ? "pass" : "action_needed",
          title: t("admin.posture.governance.retention.title"),
          summary: hasRetention
            ? t("admin.posture.governance.retention.pass", { rules: retentionRules.length, holds: retentionHolds.length })
            : t("admin.posture.governance.retention.fail"),
          recommendation: t("admin.posture.governance.retention.recommendation"),
          currentValue: t("admin.posture.governance.retention.current", { rules: retentionRules.length, holds: retentionHolds.length }),
          remediationHref: "#/admin/p/console.retention",
          remediationCapability: "admin.retention.rule.create",
          weight: 6,
        },
        {
          id: "directory.scim",
          category: "directory",
          severity: "low",
          status: scimActive ? "pass" : "action_needed",
          title: t("admin.posture.directory.scim.title"),
          summary: scimActive
            ? t("admin.posture.directory.scim.pass", { count: identitySignal?.scimActiveTokenCount ?? 0 })
            : t("admin.posture.directory.scim.fail"),
          recommendation: t("admin.posture.directory.scim.recommendation"),
          currentValue: scimActive ? t("admin.posture.directory.scim.current", { count: identitySignal?.scimActiveTokenCount ?? 0 }) : t("admin.posture.value.notConfigured"),
          remediationHref: "#/admin/p/identity.scim",
          remediationCapability: "identity.scim.token.create",
          weight: 4,
        },
      ];

      // Compute weighted score across ALL applicable checks before applying optional view filters.
      const applicable = checks.filter((check) => check.status !== "not_applicable");
      const totalWeight = applicable.reduce((sum, check) => sum + check.weight, 0);
      const passedWeight = applicable.filter((check) => check.status === "pass").reduce((sum, check) => sum + check.weight, 0);
      const score = totalWeight > 0 ? Math.round((passedWeight / totalWeight) * 100) : 100;

      const filtered = checks
        .filter((check) => (!input.category || check.category === input.category) && (!input.severity || check.severity === input.severity))
        .sort((left, right) =>
          STATUS_ORDER[left.status] - STATUS_ORDER[right.status]
          || SEVERITY_ORDER[left.severity] - SEVERITY_ORDER[right.severity]
          || right.weight - left.weight);

      return {
        workspace,
        evaluatedAt: clock(),
        score,
        grade: gradeForPostureScore(score),
        summary: {
          total: checks.length,
          passed: checks.filter((c) => c.status === "pass").length,
          actionNeeded: checks.filter((c) => c.status === "action_needed").length,
          notApplicable: checks.filter((c) => c.status === "not_applicable").length,
          highRiskOpen: checks.filter((c) => c.status === "action_needed" && c.severity === "high").length,
          mediumRiskOpen: checks.filter((c) => c.status === "action_needed" && c.severity === "medium").length,
          lowRiskOpen: checks.filter((c) => c.status === "action_needed" && c.severity === "low").length,
        },
        checks: filtered,
      };
    },
  }];
}
