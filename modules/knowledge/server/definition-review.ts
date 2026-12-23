import { createHash } from "node:crypto";
import { isDeepStrictEqual } from "node:util";
import type { ExecutionContext } from "@open-workspace/core/context";
import { WorkspaceError } from "@open-workspace/core/errors";
import {
  definitionSubmission, knowledgeMappingCapabilities, type BusinessDefinition, type DefinitionReview, type DefinitionSubmission, type OntologyMapping,
} from "@open-workspace/core/knowledge";
import { APPLY_ON_APPROVAL } from "@open-workspace/core/request";
import { administers } from "@open-workspace/core/organization";
import type { Capability } from "@open-workspace/server-core/capabilities";
import type { Events } from "@open-workspace/server-core/events";
import { moduleMessages } from "@open-workspace/server-core/localization";
import type { Memberships } from "@open-workspace/server-core/memberships";
import type { Requests } from "@open-workspace/server-core/requests";
import english from "./messages.ts";
import chinese from "./messages.zh-CN.ts";
import type { KnowledgeRepository } from "./repository.ts";

const messages = moduleMessages(english, { "zh-CN": chinese },
  locale => import(`./locales/${locale}.ts`));
function editable({ description, aliases = [], states = [], watchStates = [] }: OntologyMapping): BusinessDefinition {
  return { description, aliases, states, watchStates };
}
function revised(term: OntologyMapping, change: BusinessDefinition): OntologyMapping {
  const next = { ...term, description: change.description };
  for (const key of ["aliases", "states", "watchStates"] as const) {
    if (change[key].length) next[key] = change[key];
    else delete next[key];
  }
  return next;
}
function personal(context: ExecutionContext) {
  return context.actor.kind === "person" && !context.actor.agent && !context.delegation && !context.taskId;
}

export function definitionReview(options: {
  store: KnowledgeRepository; memberships?: Memberships; requests?: Requests; events: Events;
  enabled: (workspace: string) => Promise<boolean>;
  validate: (context: ExecutionContext, mappings: OntologyMapping[]) => Promise<void>;
}): Capability[] {
  const { store, memberships, requests, events } = options;
  const role = async (workspace: string, user: string) =>
    (await memberships?.of(user))?.find(place => place.id === workspace)?.role;
  async function member(workspace: string, user: string) {
    const current = await role(workspace, user);
    return current && current !== "guest";
  }

  requests?.registerApplication?.(definitionSubmission, async (request, context, input, finish) => {
    const { workspace, asker } = request;
    const t = await messages(context);
    if (!await options.enabled(workspace)) throw new WorkspaceError("not_enabled", t("knowledge.definition.unavailable"));
    const review = input as unknown as DefinitionReview;
    const state = await store.mappingState(workspace);
    if (state.revision !== state.published) throw new WorkspaceError("conflict", t("knowledge.definition.draft"));
    // Other types may have advanced. Only rebase if the entire reviewed type (including its source and owner) still matches.
    const base = await store.publishedMappings(workspace, review.version);
    const original = base?.mappings.find(term => term.kind === "type" && term.id === review.id);
    const current = state.mappings.find(term => term.id === review.id);
    if (!original || !current || current.ownerId !== asker.id || !isDeepStrictEqual(original, current) || !isDeepStrictEqual(editable(current), review.before)) {
      throw new WorkspaceError("conflict", t("knowledge.definition.stale"));
    }
    const mappings = state.mappings.map(term => term === current ? revised(term, review.after) : term);
    await options.validate(context, mappings);
    await store.writeMappings(workspace, state.revision, mappings, true, async revision => {
      if (!administers(await role(workspace, context.actor.id)) || context.actor.id === asker.id) {
        throw new WorkspaceError("forbidden", t("knowledge.definition.admin"));
      }
      if (!await member(workspace, asker.id)) throw new WorkspaceError("conflict", t("knowledge.definition.stale"));
      await finish();
      await events.publish(context, "knowledge.ontology.changed", { revision, action: "publish", published: revision });
    });
  });

  return [{
    definition: knowledgeMappingCapabilities.owned,
    async run(_, context) {
      const { workspace, actor } = context;
      const empty = { workspace, version: 0, types: [] };
      if (!personal(context) || !requests?.registerApplication || !await member(workspace, actor.id)) return empty;
      const published = await store.publishedMappings(workspace);
      if (!published) return empty;
      const types = published.mappings.filter(term => term.kind === "type" && term.ownerId === actor.id);
      if (!types.length || !(await memberships?.administrators?.(workspace))?.some(id => id !== actor.id)) return empty;
      return { workspace, version: published.version, types: types.map(term => ({ id: term.id, ...editable(term) })) };
    },
  }, {
    definition: knowledgeMappingCapabilities.submit,
    async run(raw, context) {
      const { workspace, actor } = context;
      const t = await messages(context);
      const { expectedWorkspace, id, version, definition, reason } = raw as unknown as DefinitionSubmission;
      const published = await store.publishedMappings(workspace);
      const term = published?.mappings.find(item => item.id === id && item.kind === "type");
      if (!personal(context) || !term || term.ownerId !== actor.id || !await member(workspace, actor.id)) {
        throw new WorkspaceError("forbidden", t("knowledge.definition.forbidden"));
      }
      if (expectedWorkspace !== workspace || version !== published?.version) throw new WorkspaceError("conflict", t("knowledge.definition.refresh"));
      if (!requests?.registerApplication || !(await memberships?.administrators?.(workspace))?.some(user => user !== actor.id)) {
        throw new WorkspaceError("precondition_failed", t("knowledge.definition.admin"));
      }
      const before = editable(term);
      const next = revised(term, definition);
      const after = editable(next);
      if (isDeepStrictEqual(before, after)) throw new WorkspaceError("invalid_input", t("knowledge.definition.same"));
      await options.validate(context, [next]);
      const review = { id, version, before, after } satisfies DefinitionReview;
      const message = reason?.trim() || undefined;
      const key = createHash("sha256").update(JSON.stringify([actor.id, review, message])).digest("hex");
      const request = await requests.ask(context, {
        kind: "confirmation", action: APPLY_ON_APPROVAL, capability: definitionSubmission, key: definitionSubmission + ":" + key,
        route: [[{ kind: "administrators" }]], resource: { type: "knowledge.ontology", id, name: before.aliases[0] ?? id },
        description: t("knowledge.definition.title", { name: before.aliases[0] ?? id }),
        requiresReviewInput: true, reviewInput: review, message, payload: { skipPendingBridge: true },
      });
      return { id: request.id };
    },
  }];
}
