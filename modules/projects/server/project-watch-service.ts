import { moduleMessages } from "@open-workspace/server-core/localization";
import english from "./messages.ts";
import chinese from "./messages.zh-CN.ts";
import type { LocalizationService } from "@open-workspace/server-core/localization";
import { randomUUID } from "node:crypto";
import { SYSTEM_ACTOR, type ExecutionContext } from "@open-workspace/core/context";
import {
  PROJECT_EVENTS,
  GOAL_WATCH_KINDS,
  GOAL_WATCH_STATUSES,
  type GoalWatch,
  type GoalWatchKind,
  type GoalWatchStatus,
  type ProjectRecord,
  PROJECT_RESOURCE_TYPE,
} from "@open-workspace/core/projects";
import { WorkspaceError } from "@open-workspace/core/errors";
import type { ResourceRef } from "@open-workspace/core/resource";
import type { Events } from "@open-workspace/server-core/events";
import type { Tasks } from "@open-workspace/server-core/tasks";
import type { Notifications } from "@open-workspace/server-core/notifications";
import {
  materializeGoalWatch,
  type ProjectsRepository,
  type StoredGoalWatch,
} from "./project-repository.ts";
import type { GoalAdvisorService } from "./project-advisor-service.ts";
import type { ProjectsService } from "./project-service.ts";

const watchMessages = moduleMessages(english, { "zh-CN": chinese },
  locale => import(`./locales/${locale}.ts`));

export interface GoalWatchServiceOptions {
  localization?: LocalizationService;
  goalsRepository: ProjectsRepository;
  goalsService: ProjectsService;
  advisorService: GoalAdvisorService;
  events: Events;
  tasks?: Tasks;
  notifications?: Notifications;
  enabled?(workspace: string): Promise<boolean>;
  now?: () => number;
}

export interface CreateGoalWatchInput {
  projectId: string;
  kind: GoalWatchKind;
  target: Record<string, unknown>;
  conditionSummary: string;
}

function normalizeResourceType(raw: string): string {
  const trimmed = raw.trim();
  return trimmed === "file" ? "drive.file" : trimmed;
}

function reminderTime(target: Record<string, unknown>) {
  const at = target.triggerAt ?? target.dueAt;
  if (typeof at === "string") return Date.parse(at);
  return typeof target.triggerAtMs === "number" ? new Date(target.triggerAtMs).getTime() : NaN;
}

function visibleTo(project: ProjectRecord, watch: Pick<GoalWatch, "kind" | "target">) {
  if (watch.kind === "date" || watch.kind === "review_due") return true;
  const type = normalizeResourceType(String(watch.target.resourceType ?? "drive.file"));
  if (watch.kind !== "outside_record_field" && type !== "drive.file") return false;
  const id = watch.target.resourceId ?? watch.target.fileId;
  return project.bindings.some(binding => binding.resource.type === type && binding.resource.id === id);
}

function systemContext(workspace: string): ExecutionContext {
  return {
    workspace,
    actor: SYSTEM_ACTOR,
    scopes: ["read", "write"],
    channel: "automation",
    requestId: randomUUID(),
  };
}

export function createGoalWatchService(options: GoalWatchServiceOptions) {
  const now = options.now ?? Date.now;
  const {
    goalsRepository,
    goalsService,
    advisorService,
    events,
  } = options;

  const delivery = "projects.reminder.send";
  if (options.tasks) {
    options.tasks.defineQueue({ name: "projects.reminders", concurrency: 2, timeoutMs: 30_000,
      maxWaiting: 100_000, maxWaitingPerOrganization: 20_000, organizationShare: 2 });
    options.tasks.define({
      kind: delivery, queue: "projects.reminders", description: "Check a project reminder at its scheduled time.",
      async run(input: { watchId: string }, { context }) {
        if (options.enabled && !await options.enabled(context.workspace)) return;
        const row = await goalsRepository.getWatch(context.workspace, input.watchId);
        if (!row || row.status === "dismissed" || row.createdBy !== context.actor.id) return;
        const project = await goalsService.getGoal(context, row.projectId).catch(() => undefined);
        if (row.decisionId || !project || project.state !== "active" || !visibleTo(project, materializeGoalWatch(row))) return;
        if (row.status === "watching" && !await checkDate(context, row)) return;
        await options.notifications?.notify(context, {
          recipients: [row.createdBy], includeActor: true, app: "projects", category: "reminder", key: delivery + "." + row.id,
          title: { id: "projects.notify.reminder", params: { title: project.title } },
          link: "/#/projects/p/" + encodeURIComponent(project.id),
          resource: { type: PROJECT_RESOURCE_TYPE, id: project.id },
        });
      },
    });
  }

  async function createWatch(
    context: ExecutionContext,
    input: CreateGoalWatchInput,
  ): Promise<GoalWatch> {
    await goalsService.requireGoalAccess(context, input.projectId, "collect");
    if (!GOAL_WATCH_KINDS.includes(input.kind)) {
      throw new WorkspaceError("invalid_input", `Unsupported watch kind: ${String(input.kind)}`);
    }
    const conditionSummary = input.conditionSummary?.trim();
    if (!conditionSummary) {
      throw new WorkspaceError("invalid_input", "Watch conditionSummary is required.");
    }
    const project = await goalsService.getGoal(context, input.projectId);
    if (!visibleTo(project, input)) {
      throw new WorkspaceError("not_found", "Select a readable resource or record linked to this project.");
    }
    const scheduled = input.kind === "date" || input.kind === "review_due";
    const due = reminderTime(input.target);
    if (scheduled && !Number.isFinite(due)) {
      throw new WorkspaceError("invalid_input", "A valid reminder time is required.");
    }
    const at = now();
    const stored: StoredGoalWatch = {
      id: randomUUID(),
      workspaceId: context.workspace,
      projectId: input.projectId,
      decisionId: null,
      kind: input.kind,
      targetJson: JSON.stringify(scheduled ? { triggerAt: new Date(due).toISOString() } : input.target),
      conditionSummary,
      status: "watching",
      triggeredAt: null,
      triggerDetailJson: null,
      linkedReviewId: null,
      createdBy: context.actor.id,
      createdAt: at,
      updatedAt: at,
    };
    await goalsRepository.insertWatch(stored);
    if (scheduled && options.tasks) {
      try {
        await options.tasks.enqueue(delivery, { watchId: stored.id }, context,
          { idempotencyKey: delivery + "." + stored.id, runAfter: due, priority: "batch" });
      } catch (error) {
        await goalsRepository.updateWatch({ ...stored, status: "dismissed", updatedAt: now() });
        throw error;
      }
    }
    return materializeGoalWatch(stored);
  }

  async function listWatches(
    context: ExecutionContext,
    projectId: string,
    status?: GoalWatchStatus,
  ): Promise<GoalWatch[]> {
    const project = await goalsService.getGoal(context, projectId);
    if (status && !GOAL_WATCH_STATUSES.includes(status)) {
      throw new WorkspaceError("invalid_input", `Unsupported watch status: ${String(status)}`);
    }
    const rows = await goalsRepository.listWatches(context.workspace, {
      projectId,
      ...(status ? { status } : {}),
    });
    return rows.filter(row => !row.decisionId).map(materializeGoalWatch).filter(row => visibleTo(project, row));
  }

  async function dismissWatch(
    context: ExecutionContext,
    projectId: string,
    watchId: string,
  ): Promise<GoalWatch> {
    await goalsService.requireGoalAccess(context, projectId, "collect");
    const existing = await goalsRepository.getWatch(context.workspace, watchId);
    if (!existing || existing.decisionId || existing.projectId !== projectId ||
        !visibleTo(await goalsService.getGoal(context, projectId), materializeGoalWatch(existing))) {
      throw new WorkspaceError("not_found", `Watch "${watchId}" was not found on this goal.`);
    }
    const next: StoredGoalWatch = {
      ...existing,
      status: "dismissed",
      updatedAt: now(),
    };
    await goalsRepository.updateWatch(next);
    return materializeGoalWatch(next);
  }

  async function triggerWatch(
    context: ExecutionContext,
    watch: StoredGoalWatch,
    detail: Record<string, unknown>,
  ): Promise<GoalWatch> {
    const at = now();
    const project = await goalsRepository.getGoal(watch.workspaceId, watch.projectId);
    if (project?.state !== "active") return materializeGoalWatch(watch);
    const updated: StoredGoalWatch = {
      ...watch,
      status: "triggered",
      triggeredAt: at,
      triggerDetailJson: JSON.stringify(detail),
      updatedAt: at,
    };
    await goalsRepository.updateWatch(updated);

    const localization = await options.localization?.resolve({ workspace: watch.workspaceId, user: watch.createdBy }).catch(() => undefined);
    const t = await watchMessages({ localization });
    await advisorService
      .recordAdvisorFinding(systemContext(watch.workspaceId), {
        projectId: watch.projectId,
        kind: "watch_triggered",
        severity: "high",
        title: t("projects.watch.due"),
        summary: t("projects.watch.summary"),
        sourcePath: "rule",
      })
      .catch(() => undefined);

    await events.publish(context, PROJECT_EVENTS.watchTriggered, {
      projectId: watch.projectId,
      watchId: updated.id,
      kind: updated.kind,
      reason: "Project follow-up due",
    }, { subject: watch.projectId });

    return materializeGoalWatch(updated);
  }

  async function checkDate(context: ExecutionContext, row: StoredGoalWatch): Promise<GoalWatch | undefined> {
    if (row.kind !== "date" && row.kind !== "review_due") return;
    const due = reminderTime(materializeGoalWatch(row).target);
    const at = now();
    if (!Number.isFinite(due) || due > at) return;
    return triggerWatch(context, row, {
      evaluatedAt: new Date(at).toISOString(), triggerAt: new Date(due).toISOString(),
    });
  }

  async function evaluateWatches(context: ExecutionContext, projectId: string) {
    if (!projectId) throw new WorkspaceError("invalid_input", "A project is required.");
    await goalsService.requireGoalAccess(context, projectId, "collect");
    const project = await goalsService.getGoal(context, projectId);
    const rows = await goalsRepository.listWatches(context.workspace, { projectId, status: "watching" });
    const watches = rows.filter(row => !row.decisionId && visibleTo(project, materializeGoalWatch(row)));
    const triggered: GoalWatch[] = [];
    for (const watch of watches) {
      const result = await checkDate(context, watch);
      if (result) triggered.push(result);
    }
    return { evaluated: watches.length, triggered };
  }

  async function onResourceChanged(
    workspaceId: string,
    resource: ResourceRef,
    detail: {
      revision?: string;
      nativeRevision?: number;
      versionNumber?: number;
      actorId?: string;
      eventType: string;
      summary?: string;
    },
  ): Promise<void> {
    const normType = normalizeResourceType(resource.type);
    const sysCtx = systemContext(workspaceId);
    const activeWatches = await goalsRepository.listWatches(workspaceId, { status: "watching" });
    const bindings = await goalsRepository.findBindingsByResource(workspaceId, normType, resource.id);

    for (const w of activeWatches) {
      if (w.decisionId) continue;
      if (w.kind !== "file_change" && w.kind !== "smart_table_field") continue;
      let target: Record<string, unknown> = {};
      try {
        target = JSON.parse(w.targetJson) as Record<string, unknown>;
      } catch {
        target = {};
      }
      const targetType = typeof target.resourceType === "string"
        ? normalizeResourceType(target.resourceType)
        : "drive.file";
      const targetId = typeof target.resourceId === "string"
        ? target.resourceId
        : typeof target.fileId === "string"
          ? target.fileId
          : "";
      if (targetType !== normType || targetId !== resource.id || !bindings.some(b => b.projectId === w.projectId)) continue;

      await triggerWatch(sysCtx, w, {
        resourceType: normType,
        resourceId: resource.id,
        ...detail,
      });
    }
  }

  return {
    createWatch,
    listWatches,
    dismissWatch,
    evaluateWatches,
    onResourceChanged,
  };
}

export type GoalWatchService = ReturnType<typeof createGoalWatchService>;
