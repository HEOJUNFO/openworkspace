import { randomUUID } from "node:crypto";
import {
  approvalsEvents, defaultApprovalCategories, type ApprovalCategory,
  type ApprovalCategoryEdit, type ApprovalClassification, type ApprovalReportFilter, type ApprovalReportPreset,
} from "@open-workspace/core/approvals";
import type { ExecutionContext } from "@open-workspace/core/context";
import { WorkspaceError } from "@open-workspace/core/errors";
import { isUnrestrictedOrgAdmin } from "@open-workspace/server-core/admin-roles";
import { moduleMessages } from "@open-workspace/server-core/localization";
import type { ApprovalsServiceOptions } from "./service.ts";
import type { ApprovalSettings } from "./repository.ts";
import { aggregateApprovals } from "./report.ts";
import english from "./messages.ts";
import chinese from "./messages.zh-CN.ts";

const messages = moduleMessages(english, { "zh-CN": chinese },
  locale => import(`./locales/${locale}.ts`));
const builtIns = Object.entries(defaultApprovalCategories);
const normalize = (name: string) => name.trim().normalize("NFKC").toLowerCase();
export interface ReportChange {
  revision: number;
  name?: string;
  remove?: string;
  filter?: ApprovalReportFilter;
  frequency?: ApprovalReportPreset["frequency"];
}

export function approvalManagement(options: ApprovalsServiceOptions) {
  const { repository, events, memberships, notifications } = options;
  const now = options.now ?? Date.now;

  async function scope(context: ExecutionContext, id: string) {
    if (context.role === "guest" || context.actor.kind === "service") return;
    if (isUnrestrictedOrgAdmin(context)) return { mode: "organization" as const };
    return options.adminPrivileges?.()?.scopeForPrivileges(context, [id]);
  }

  async function catalog(context: ExecutionContext, access = true, usage = repository.categoryUsage(context.workspace)) {
    const t = await messages(context);
    const [row, templates, manage, analyze] = await Promise.all([
      repository.settings(context.workspace, ""), usage,
      access ? scope(context, "approvals.categories.manage") : undefined,
      access ? scope(context, "approvals.analytics.read") : undefined,
    ]);
    const canManage = manage?.mode === "organization";
    const categories: ApprovalCategory[] = row?.categories ?? [];
    for (const [id, icon] of builtIns) {
      if (!categories.some(c => c.id === id)) categories.push({ id, icon, name: "", enabled: true });
    }
    for (const c of categories) {
      if (!c.name && Object.hasOwn(defaultApprovalCategories, c.id)) {
        c.name = t(`approvals.category.${c.id as keyof typeof defaultApprovalCategories}`);
      }
      if (canManage) c.templateCount = 0;
    }
    // Preserve existing free-text keys. Never infer a past submission's category from a mutable template.
    for (const template of templates) {
      // A draft may have moved while its last published version still accepts requests.
      const used = new Set<string>();
      for (const id of [template.category, template.published]) {
        if (!id) continue;
        let category = categories.find(c => c.id === id);
        if (!category) {
          category = { id, name: id, icon: "tag", enabled: true };
          categories.push(category);
        }
        if (!canManage) continue;
        const target = categories.find(c => c.id === category?.mergedInto) ?? category;
        if (!used.has(target.id)) target.templateCount = (target.templateCount ?? 0) + 1;
        used.add(target.id);
      }
    }
    const departments = access ? await memberships?.listDepartments?.(context.workspace) ?? [] : [];
    const byId = new Map(departments.map(d => [d.id, d]));
    const allowed = departments.filter(dept => {
      if (analyze?.mode !== "department") return true;
      return analyze.targets.some(target => {
        let current: typeof dept | undefined = dept;
        const seen = new Set<string>();
        while (current && !seen.has(current.id)) {
          if (target.departmentId === current.id) return true;
          if (!target.includeDescendants) break;
          seen.add(current.id);
          current = current.parentId ? byId.get(current.parentId) : undefined;
        }
        return false;
      });
    });
    return { revision: row?.revision ?? 0, categories, canManage, canAnalyze: Boolean(analyze),
      departmentLimited: analyze?.mode === "department",
      departments: allowed.map(d => ({ id: d.id, name: d.displayPath || d.name })) };
  }

  async function resolve(context: ExecutionContext, id: string): Promise<ApprovalClassification> {
    const { categories } = await catalog(context, false);
    const original = categories.find(c => c.id === id);
    const category = original?.mergedInto ? categories.find(c => c.id === original.mergedInto) : original;
    if (!category?.enabled) throw new WorkspaceError("invalid_input", (await messages(context))("approvals.error.inactiveCategory"));
    return { id: category.id, name: category.name };
  }

  async function persist(context: ExecutionContext, row: ApprovalSettings, id: string, action: string) {
    const t = await messages(context);
    await repository.atomically(async store => {
      if (!await store.saveSettings(row)) throw new WorkspaceError("conflict", t("approvals.error.catalogConflict"));
      const event = row.ownerId ? approvalsEvents.reportChanged : approvalsEvents.categoryChanged;
      await events.publish(context, event.type, { id, action }, { subject: id });
    });
  }

  async function change(context: ExecutionContext, input: ApprovalCategoryEdit) {
    const t = await messages(context);
    const { canManage, revision, categories } = await catalog(context);
    if (!canManage) throw new WorkspaceError("forbidden", t("approvals.error.catalogAccess"));
    if (input.revision !== revision) throw new WorkspaceError("conflict", t("approvals.error.catalogConflict"));
    const { action, icon } = input;
    const name = input.name?.trim();
    const invalid = () => new WorkspaceError("invalid_input", t("approvals.error.categoryChange"));
    const row = action === "create" ? { id: randomUUID(), name: "", enabled: true, icon: icon ?? "tag" } as ApprovalCategory
      : categories.find(c => c.id === input.id);
    if (!row || row.mergedInto) throw invalid();
    const index = categories.indexOf(row);
    const saved = await repository.settings(context.workspace, "");
    const custom = new Set(saved?.categories?.filter(c => c.name).map(c => c.id));
    if (action === "edit" || action === "create") {
      if (!name || categories.some(c => c !== row && normalize(c.name) === normalize(name))) {
        throw new WorkspaceError("invalid_input", t("approvals.error.categoryName"));
      }
      if (row.name !== name) custom.add(row.id);
      row.name = name;
      if (icon) row.icon = icon;
      if (action === "create") categories.push(row);
    } else if (action === "up" || action === "down") {
      const next = index + (action === "up" ? -1 : 1);
      if (!categories[next]) throw invalid();
      [categories[index], categories[next]] = [categories[next], categories[index]];
    } else if (action === "merge") {
      const target = categories.find(c => c.id === input.target && c.enabled);
      if (!target || target === row) throw invalid();
      for (const c of categories) if (c.mergedInto === row.id || c === row) c.mergedInto = target.id;
      row.enabled = false;
    } else {
      if (action === "disable" && row.templateCount) throw new WorkspaceError("conflict", t("approvals.error.categoryUsed"));
      row.enabled = action === "enable";
    }
    if (!categories.some(c => c.enabled)) throw invalid();
    for (const c of categories) {
      delete c.templateCount;
      if (Object.hasOwn(defaultApprovalCategories, c.id) && !custom.has(c.id)) c.name = "";
    }
    await persist(context, { workspaceId: context.workspace, ownerId: "", revision: revision + 1, categories }, row.id, action);
    return catalog(context);
  }

  async function report(context: ExecutionContext, filter: ApprovalReportFilter) {
    const t = await messages(context);
    const info = await catalog(context);
    if (!info.canAnalyze) throw new WorkspaceError("forbidden", t("approvals.error.analyticsAccess"));
    const restricted = info.departmentLimited;
    if (restricted && filter.departmentId !== undefined && !info.departments.some(d => d.id === filter.departmentId)) {
      throw new WorkspaceError("forbidden", t("approvals.error.analyticsAccess"));
    }
    if (filter.dateFrom != null && filter.dateTo != null && filter.dateFrom > filter.dateTo) {
      throw new WorkspaceError("invalid_input", t("approvals.error.reportDates"));
    }
    const target = info.categories.find(c => c.id === filter.categoryId)?.mergedInto;
    const selection = target && !filter.original ? { ...filter, categoryId: target } : filter;
    return aggregateApprovals(options, context, selection, info, restricted,
      (template, step) => t("approvals.report.stage", { template, step }));
  }

  function schedule(row: ApprovalSettings, reports: ApprovalReportPreset[]) {
    const dates = reports.flatMap(r => r.nextAt ? [r.nextAt] : []);
    return { ...row, revision: row.revision + 1, reports, dueAt: dates.length ? Math.min(...dates) : undefined };
  }

  async function saveReport(context: ExecutionContext, input: ReportChange) {
    const t = await messages(context);
    if (!await scope(context, "approvals.analytics.read") || context.actor.kind !== "person") {
      throw new WorkspaceError("forbidden", t("approvals.error.analyticsAccess"));
    }
    const ownerId = context.actor.id;
    const row: ApprovalSettings = await repository.settings(context.workspace, ownerId) ??
      { workspaceId: context.workspace, ownerId, revision: 0 };
    if (input.revision !== row.revision) throw new WorkspaceError("conflict", t("approvals.error.catalogConflict"));
    const id = input.remove ?? randomUUID();
    const reports = row.reports ?? [];
    if (input.remove) {
      if (!reports.some(r => r.id === id)) throw new WorkspaceError("not_found", t("approvals.error.catalogConflict"));
      await persist(context, schedule(row, reports.filter(r => r.id !== id)), id, "remove");
    } else {
      const name = input.name?.trim();
      if (!name || reports.some(r => normalize(r.name) === normalize(name))) throw new WorkspaceError("invalid_input", t("approvals.error.reportName"));
      const frequency = input.frequency ?? "off";
      const filter = input.filter ?? {};
      await report(context, filter);
      const nextAt = nextDelivery(now(), frequency);
      if (nextAt && !notifications) throw new WorkspaceError("not_configured", t("approvals.error.reportingNotifications"));
      reports.push({ id, name, filter, frequency, nextAt });
      await persist(context, schedule(row, reports), id, "save");
    }
    return { id };
  }

  async function deliverReports() {
    if (!notifications) return;
    const at = now();
    for (const row of await repository.dueReports(at)) {
      const { workspaceId: workspace, ownerId: user } = row;
      const member = await memberships?.membership?.(workspace, user);
      const context: ExecutionContext = {
        localization: await options.localization?.resolve({ workspace, user }).catch(() => undefined),
        workspace, role: member?.role, actor: { kind: "person", id: user, name: user },
        scopes: ["read"], channel: "automation", requestId: randomUUID(),
      };
      const reports = row.reports ?? [];
      for (const r of reports) {
        if (!r.nextAt || r.nextAt > at) continue;
        if (member?.state === "active" && member.role !== "guest") {
          try {
            const { total } = await report(context, r.filter);
            if ((await repository.settings(workspace, user))?.revision !== row.revision) break;
            await notifications.notify(context, {
              recipients: [user], includeActor: true, app: "approvals", category: "approval",
              key: `approvals.report:${r.id}:${r.nextAt}`,
              title: { id: "approvals.notify.report", params: { name: r.name, total: total.total, pending: total.pending, overdue: total.overdue } },
              link: `/#/approvals/analytics?report=${r.id}`,
            });
          } catch (error) {
            if (!(error instanceof WorkspaceError) || error.code !== "forbidden") continue;
          }
        }
        r.nextAt = nextDelivery(at, r.frequency);
      }
      await repository.saveSettings(schedule(row, reports));
    }
  }

  return { catalog, resolve, change, report, saveReport, deliverReports };
}

function nextDelivery(at: number, frequency: ApprovalReportPreset["frequency"]) {
  if (frequency === "off") return;
  if (frequency === "weekly") return at + 7 * 86_400_000;
  const date = new Date(at);
  const day = date.getUTCDate();
  date.setUTCMonth(date.getUTCMonth() + 2, 0);
  date.setUTCDate(Math.min(day, date.getUTCDate()));
  return date.getTime();
}
