import { randomUUID } from "node:crypto";
import { anchorQuoteOf, passageAnchorHref } from "@open-workspace/core/anchors";
import type { ExecutionContext } from "@open-workspace/core/context";
import { WorkspaceError } from "@open-workspace/core/errors";
import { PROJECT_CAPABILITIES, type GoalBinding, type ProjectIdentitySnapshot, type ProjectRecord } from "@open-workspace/core/projects";
import type { ReviewReferenceChoice, ReviewReferencesView } from "@open-workspace/copilot-contracts";
import { readForConfirmation, type CapabilityRegistry } from "@open-workspace/server-core/capabilities";
import type { PendingChangeRecord, PendingChangesRepository, ReviewReference } from "@open-workspace/server-core/pending-changes";

export type ReviewReferenceReader = (context: ExecutionContext, projectId: string) => Promise<ReviewReference[]>;
export type ReferenceInput = { id: string; projectId: string; documentBinding: string; sourceBinding: string };

const missing = () => new WorkspaceError("not_found", "The document or review source is unavailable.");

type Source = Pick<ReviewReferenceChoice, "kind" | "title" | "href">;

/** The review card and the project answer must resolve the same excerpt, revision and destination. */
export async function reviewSource(binding: GoalBinding, read: (id: string, input: object) => Promise<Record<string, unknown>>) {
  const { communication, resource } = binding;
  if (communication) {
    const text = anchorQuoteOf(communication.anchor)?.exact;
    const href = passageAnchorHref(communication.resource, communication.anchor,
      communication.revision ? { revision: communication.revision } : undefined);
    if (text) return {
      title: binding.title || text.slice(0, 64), excerpt: text.slice(0, 1200),
      href: href?.startsWith("#/") ? href : "#/projects/p/" + encodeURIComponent(binding.projectId) + "?section=communication",
    };
  }
  if (resource.type === "approvals.request") {
    const request = await read("approvals.request.get", { id: resource.id });
    if (request.id === resource.id && typeof request.title === "string" && request.title) {
      return { title: request.title, status: request.status, completed: request.completedAt, href: "#/approvals/" + encodeURIComponent(resource.id) };
    }
  }
}

export function reviewReferences(
  registry: CapabilityRegistry,
  store: () => PendingChangesRepository,
  owned: (context: ExecutionContext, id: string) => Promise<PendingChangeRecord>,
  memory: (context: ExecutionContext) => Promise<boolean>,
) {
  async function sourceOf(context: ExecutionContext, binding: GoalBinding): Promise<Source | undefined> {
    const item = await reviewSource(binding, async (id, input) =>
      await readForConfirmation(registry, id, input, context) as Record<string, unknown>).catch(() => undefined);
    if (!item) return;
    return item.excerpt
      ? { kind: "communication", title: item.excerpt.slice(0, 240), href: item.href }
      : { kind: "approval", title: item.title, href: item.href };
  }

  async function documentId(context: ExecutionContext, id: string) {
    const record = await owned(context, id);
    if (record.targetKind !== "drive.file" || !record.worktreeId) throw missing();
    return record.targetId;
  }

  async function projectOf(context: ExecutionContext, projectId: string) {
    const project = await readForConfirmation(registry, PROJECT_CAPABILITIES.goalGet, { projectId }, context) as ProjectRecord;
    if (project.workspaceId !== context.workspace || project.id !== projectId || project.state !== "active") throw missing();
    return project;
  }

  async function list(context: ExecutionContext, input: { id?: string; projectId?: string }): Promise<ReviewReferencesView> {
    const file = input.id ? await documentId(context, input.id) : undefined;
    const enabled = await memory(context);
    const view: ReviewReferencesView = { projects: [], choices: [], unavailable: [], enabled };
    if (!enabled && file) return view;
    // Settings need all saved projects for the picker. A review only needs links for the selected project.
    const saved = file ? [] : await store().reviewReferences(context.workspace, context.actor.id);
    if (!file && !saved.length) return view;
    const available = registry.definitions().some(entry => entry.id === PROJECT_CAPABILITIES.identityMe);
    if (!available || !enabled) {
      if (!file) view.unavailable = saved.map(ref => ref.id);
      return view;
    }
    const identity = await readForConfirmation(registry, PROJECT_CAPABILITIES.identityMe, {
      bindingTargets: file ? [{ type: "drive.file", id: file }] : [],
    }, context) as ProjectIdentitySnapshot;
    const savedProjects = new Set(saved.map(ref => ref.projectId));
    view.projects = identity.activeGoals.filter(goal => file
      ? goal.boundResources.some(resource => resource.type === "drive.file" && resource.id === file)
      : savedProjects.has(goal.id)).map(({ id, title }) => ({ id, title }));
    if (!file) view.unavailable = saved.filter(ref => !view.projects.some(p => p.id === ref.projectId)).map(ref => ref.id);
    const projectId = input.projectId ?? (view.projects.length === 1 ? view.projects[0].id : undefined);
    if (!projectId) return view;
    if (!view.projects.some(p => p.id === projectId)) throw missing();
    view.projectId = projectId;
    const project = await projectOf(context, projectId);
    const refs = file ? await store().reviewReferences(context.workspace, context.actor.id, projectId)
      : saved.filter(ref => ref.projectId === projectId);
    const documents = new Map(project.bindings.filter(b => b.resource.type === "drive.file" && !b.communication &&
      (!file || b.resource.id === file)).map(b => [b.id, b]));
    const requested = new Set(refs.map(ref => ref.sourceBinding));
    const sources = new Map<string, Source>();
    for (const binding of project.bindings) {
      if (!file && !requested.has(binding.id)) continue;
      const source = await sourceOf(context, binding);
      if (source) sources.set(binding.id, source);
    }
    const append = (doc: GoalBinding, sourceBinding: string, source: Source, savedId?: string) => {
      view.choices.push({
        documentBinding: doc.id, sourceBinding, document: doc.title ?? "",
        version: doc.pinnedNativeRevision?.toString() ?? doc.pinnedRevision, ...source,
        ...(savedId && { savedId }),
      });
    };
    if (file) {
      for (const doc of documents.values()) {
        const links = new Map(refs.filter(ref => ref.documentBinding === doc.id).map(ref => [ref.sourceBinding, ref.id]));
        for (const [key, source] of sources) append(doc, key, source, links.get(key));
      }
    } else for (const ref of refs) {
      const doc = documents.get(ref.documentBinding);
      const source = sources.get(ref.sourceBinding);
      if (doc && source) append(doc, ref.sourceBinding, source, ref.id);
      else view.unavailable.push(ref.id);
    }
    return view;
  }

  async function add(context: ExecutionContext, input: ReferenceInput) {
    if (!await memory(context)) throw new WorkspaceError("forbidden", "Agent memory is disabled.");
    const file = await documentId(context, input.id);
    // Reopen the project as its reader. Only the project can resolve each binding under live grants.
    const project = await projectOf(context, input.projectId);
    const document = project.bindings.find(b => b.id === input.documentBinding);
    const source = project.bindings.find(b => b.id === input.sourceBinding);
    if (!document || document.communication || document.resource.type !== "drive.file" || document.resource.id !== file) throw missing();
    if (!source || !await sourceOf(context, source)) throw missing();
    return store().addReviewReference(context.workspace, context.actor.id, {
      id: randomUUID(), projectId: project.id, documentBinding: document.id, sourceBinding: source.id,
    });
  }

  const read: ReviewReferenceReader = async (context, projectId) =>
    await memory(context) ? store().reviewReferences(context.workspace, context.actor.id, projectId) : [];
  return { list, add, read };
}
