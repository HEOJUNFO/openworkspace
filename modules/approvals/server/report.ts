import type {
  ApprovalCatalog, ApprovalClassification, ApprovalMeasure, ApprovalReport, ApprovalReportFilter, ApprovalRequestStatus,
} from "@open-workspace/core/approvals";
import type { ExecutionContext } from "@open-workspace/core/context";
import { calendarDays } from "@open-workspace/intl/time";
import type { ApprovalsServiceOptions } from "./service.ts";
import type { StoredApprovalStep } from "./repository.ts";
import { classificationOf, categoryMatches } from "./classification.ts";
import { requestsWithSteps } from "./reading.ts";

type Groups = Map<string, ApprovalMeasure>;
function measure(id = "", name = ""): ApprovalMeasure {
  return { id, name, total: 0, pending: 0, overdue: 0, completed: 0, returned: 0, duration: 0 };
}
function group(map: Groups, id: string, name: string) {
  let row = map.get(id);
  if (!row) {
    row = measure(id, name);
    map.set(id, row);
  }
  return row;
}
function ordered(groups: Groups) {
  return [...groups.values()].sort((a, b) => b.total - a.total);
}

export async function aggregateApprovals(
  options: ApprovalsServiceOptions, context: ExecutionContext, filter: ApprovalReportFilter, catalog: ApprovalCatalog, restricted: boolean,
  formatStage: (template: string, step: string) => string,
): Promise<ApprovalReport> {
  const { repository } = options;
  const workspace = context.workspace;
  const at = (options.now ?? Date.now)();
  const calendar = calendarDays(context.localization?.timeZone ?? "UTC", at);
  const dateTo = filter.dateTo ?? at;
  const dateFrom = filter.dateFrom ?? calendarDays(context.localization?.timeZone ?? "UTC", dateTo).daysAgo(29);
  const total = measure();
  const categories: Groups = new Map(), departments: Groups = new Map(), templates: Groups = new Map();
  const stages: Groups = new Map(), trend: Groups = new Map();
  const names = new Map(catalog.departments.map(d => [d.id, d.name]));
  const directory = new Map(catalog.categories.map(c => [c.id, c]));
  const definitions = [];
  for (const template of await repository.listTemplates(workspace)) {
    if (!template.activeVersion) continue;
    const published = await repository.getTemplateVersion(workspace, template.id, template.activeVersion);
    if (published) definitions.push({ ...template, category: published.category ?? template.category, name: published.name });
  }
  const labels = new Map(definitions.map(t => [t.id, t.name]));
  if (!restricted && filter.kind !== "file") {
    for (const template of definitions) {
      if (filter.templateId && filter.templateId !== template.id) continue;
      if (filter.categoryId !== undefined && !categoryMatches(catalog.categories, filter, { id: template.category, name: "" })) continue;
      group(templates, template.id, template.name);
    }
  }

  function record(classification: ApprovalClassification | undefined, department: string | null | undefined,
    status: ApprovalRequestStatus, created: number, end: number | null | undefined, due: number | null | undefined,
    templateId?: string, steps: StoredApprovalStep[] = []) {
    const dept = department ?? "";
    if (restricted && !names.has(dept)) return;
    if (filter.departmentId !== undefined && filter.departmentId !== dept) return;
    if (filter.state && filter.state !== status) return;
    if (created < dateFrom || created > dateTo || !categoryMatches(catalog.categories, filter, classification)) return;
    const key = classification?.id ?? "";
    const category = filter.original ? key : directory.get(key)?.mergedInto ?? key;
    const display = filter.original ? classification?.name : directory.get(category)?.name;
    const day = calendar.day(created);
    const rows = [total, group(categories, category, display ?? classification?.name ?? ""),
      group(departments, dept, names.get(dept) ?? ""), group(trend, day, day)];
    if (templateId) rows.push(group(templates, templateId, labels.get(templateId) ?? ""));
    const returned = status === "returned" || steps.some(step => step.status === "returned");
    for (const row of rows) {
      row.total++;
      if (returned) row.returned++;
      if (status === "pending") {
        row.pending++;
        if (due != null && due < at) row.overdue++;
      } else if (end != null && status !== "returned") {
        row.completed++;
        row.duration += Math.max(0, end - created);
      }
    }
    for (const step of steps) {
      if (step.activeAt == null || step.status === "skipped" || step.status === "waiting") continue;
      if (step.status === "active" && status !== "pending") continue;
      const template = templateId && labels.get(templateId);
      const row = group(stages, JSON.stringify([templateId, step.label]),
        template ? formatStage(template, step.label) : step.label);
      row.total++;
      if (step.status === "active") {
        row.pending++;
        if (step.dueAt != null && step.dueAt < at) row.overdue++;
      } else if (step.decisions.length) {
        row.completed++;
        row.duration += Math.max(...step.decisions.map(d => d.decidedAt), step.activeAt) - step.activeAt;
        if (step.status === "returned") row.returned++;
      }
    }
  }

  if (filter.kind !== "file") {
    let after: { createdAt: number; id: string } | undefined;
    for (;;) {
      const page = await repository.listRequests(workspace, {
        dateFrom, dateTo, templateId: filter.templateId, status: filter.state, after, limit: 200,
      });
      if (!page.length) break;
      for (const { request: r, steps: chain } of await requestsWithSteps(repository, workspace, page)) {
        record(classificationOf(r), r.requesterDepartmentId, r.status, r.createdAt, r.completedAt,
          chain.find(s => s.status === "active")?.dueAt, r.templateId ?? undefined, chain);
      }
      if (page.length < 200) break;
      const last = page[page.length - 1];
      after = { createdAt: last.createdAt, id: last.id };
    }
  }
  if (filter.kind !== "template" && !filter.templateId) {
    for (const file of await options.driveApprovals?.()?.metrics?.(workspace) ?? []) {
      record(file.classification, file.requesterDepartmentId, file.status === "cancelled" ? "withdrawn" : file.status,
        file.createdAt, file.completedAt, file.dueAt);
    }
  }
  const saved = await repository.settings(workspace, context.actor.id);
  const slowest = ordered(stages).sort((a, b) => b.duration / (b.completed || 1) - a.duration / (a.completed || 1));
  const templateOptions = definitions.filter(t => !restricted || templates.has(t.id) || names.has(t.scopeDepartmentId ?? ""))
    .map(({ id, name }) => ({ id, name }));
  return { templateOptions, total, dateFrom, dateTo, categories: ordered(categories), departments: ordered(departments),
    templates: ordered(templates), stages: slowest, trend: [...trend.values()].sort((a, b) => a.id.localeCompare(b.id)),
    presets: saved?.reports ?? [], revision: saved?.revision ?? 0 };
}
