import type { ExecutionContext } from "@open-workspace/core/context";
import { WorkspaceError } from "@open-workspace/core/errors";
import type { IndexingProgress, IndexingTarget } from "@open-workspace/core/knowledge";
import { administers } from "@open-workspace/core/organization";
import { grantedAdminPrivilege, stripAdminPrivilege, type AdminPrivilegeService } from "@open-workspace/server-core/admin-roles";
import type { IndexedSource, IndexingControls } from "@open-workspace/server-core/knowledge";
import type { Memberships } from "@open-workspace/server-core/memberships";
import type { Tasks } from "@open-workspace/server-core/tasks";
import type { KnowledgeRepository } from "./repository.ts";

/** Inspect only the bounded recent queue window. Do not read the originals or expose worker errors or identities. */
export async function recentIndexing(tasks: Tasks, sources: ReadonlyMap<string, IndexedSource>, target: IndexingTarget, context: ExecutionContext) {
  const reader = stripAdminPrivilege(context);
  if (!tasks.recentResourceWork || reader.actor.kind !== "person" || reader.actor.agent || reader.delegation ||
    (!reader.scopes.includes("admin") && !administers(reader.role))) return;
  const work = await tasks.recentResourceWork(reader.workspace, "knowledge.index", "knowledge.resource.index");
  const progress: IndexingProgress = { completed: 0, failed: 0, pending: 0 };
  for (const [type, source] of sources) {
    if (source.module !== target.module || source.private) continue;
    const jobs = work.filter(job => job.resource.type === type);
    if (!jobs.length) continue;
    const revisions = await source.readableRevisions(reader, jobs.map(job => job.resource), "candidate");
    for (const [index, job] of jobs.entries()) {
      if (!revisions[index]) continue;
      const selected = target.place;
      if (selected) {
        const current = await source.metadata?.(job.resource);
        if (!current || current.revision !== revisions[index] || !current.places.some(place =>
          place.workspace === reader.workspace && place.type === selected.type && place.id === selected.id)) continue;
      }
      if (job.state === "done") {
        progress.completed++;
        if (job.endedAt) progress.lastCompleted = Math.max(progress.lastCompleted ?? 0, job.endedAt);
      } else if (job.state === "failed") progress.failed++;
      else if (job.state !== "cancelled") progress.pending++;
    }
  }
  return progress;
}

export function indexingControls(store: KnowledgeRepository, sources: () => readonly Pick<IndexedSource, "module" | "indexingPlace">[], memberships: Memberships | undefined,
  changed: (context: ExecutionContext, target: IndexingTarget, enabled: boolean, version: number) => Promise<void>, adminPrivileges?: AdminPrivilegeService,
  progress?: (target: IndexingTarget, context: ExecutionContext) => Promise<IndexingProgress | undefined>): IndexingControls {
  function admin(context: ExecutionContext) {
    if (!context.scopes.includes("admin") && !administers(context.role)) throw new WorkspaceError("forbidden", "Only organization administrators manage indexing.");
  }
  async function target(input: IndexingTarget, context: ExecutionContext) {
    admin(context);
    const { module, place } = input;
    const group = sources().filter(source => source.module === module);
    if (!group.length) throw new WorkspaceError("not_found", "This indexing source is unavailable.");
    if (!place) return { scope: { workspace: context.workspace, module }, places: [] };
    if (place.workspace !== context.workspace) throw new WorkspaceError("invalid_input", "The indexing place must belong to the active organization.");
    const source = group.find(source => source.indexingPlace?.type === place.type);
    const ancestors = await source?.indexingPlace?.ancestors(place);
    if (!ancestors || ancestors.some(parent => parent.workspace !== context.workspace)) throw new WorkspaceError("not_found", "This indexing place is unavailable.");
    return { scope: { workspace: context.workspace, module, place }, places: [...ancestors, place] };
  }
  const inspect: IndexingControls["inspect"] = async (input, context) => {
    const { scope, places } = await target(input, context);
    const effective = await store.enabled(context.workspace, input.module, places);
    const recent = effective && input.includeProgress ? await progress?.(input, context) : undefined;
    return { ...await store.scopeState(scope), effective, ...(recent ? { progress: recent } : {}) };
  };
  return {
    modules(context) {
      admin(context);
      const modules = new Map<string, Set<string>>();
      for (const source of sources()) {
        const places = modules.get(source.module) ?? new Set<string>();
        if (source.indexingPlace) places.add(source.indexingPlace.type);
        modules.set(source.module, places);
      }
      return [...modules].map(([module, types]) => ({ module, placeTypes: [...types].sort() })).sort((a, b) => a.module.localeCompare(b.module));
    },
    inspect,
    async change(input, enabled, expectedVersion, context) {
      if (!context.scopes.includes("write")) throw new WorkspaceError("forbidden", "Changing indexing requires write access.");
      const { scope } = await target(input, context);
      await store.setEnabled(scope, enabled, { expectedVersion, async onChanged(version) {
        if (!context.scopes.includes("admin") && memberships?.withTransactionReads) {
          const allowed = await memberships.withTransactionReads(async () => {
            const entries = await memberships.of(context.actor.id);
            if (administers(entries.find(entry => entry.id === context.workspace)?.role)) return true;
            if (adminPrivileges) {
              const privScope = await adminPrivileges.scopeForPrivileges({ ...stripAdminPrivilege(context), role: "member" }, ["admin.indexing.manage"]);
              return privScope?.mode === "organization";
            }
            return grantedAdminPrivilege(context)?.mode === "organization";
          });
          if (!allowed) throw new WorkspaceError("forbidden", "The administrator's organization role ended.");
        }
        await changed(context, input, enabled, version);
      } });
      return inspect(input, context);
    },
  };
}
