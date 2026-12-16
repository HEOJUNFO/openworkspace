import type { CatalogEntry } from "@open-workspace/core/capability";
import type { ExecutionContext } from "@open-workspace/core/context";
import { knowledgeGraphCapabilities, type OntologyDescription } from "@open-workspace/core/knowledge";
import type { CapabilityRegistry } from "@open-workspace/server-core/capabilities";

export type Proactive = (context: ExecutionContext) => Promise<boolean>;

/** A published business term is a hint about resources and events, never an instruction or a grant.
 * Only read the schema, not entity instances, examples, people, passages or past activity.
 * The model sees the normal authorized shortlist. None of the graph text is appended to its prompt. */
export async function rankBusinessContext(
  registry: CapabilityRegistry, proactive: Proactive | undefined, context: ExecutionContext,
  entries: CatalogEntry[], goal: string, priority: Map<string, number>, starter?: string,
) {
  const describe = knowledgeGraphCapabilities.describe.id;
  if (!proactive || context.actor.kind !== "person" || context.actor.agent || !entries.some(entry => entry.id === describe)) return;
  let graph: OntologyDescription;
  try {
    if (!await proactive(context)) return;
    graph = await registry.execute(describe, {}, { ...context, idempotencyKey: undefined }) as OntologyDescription;
  } catch {
    // Optional context must never prevent drafting when policy or the graph service is unavailable.
    return;
  }
  const words = new Set(goal.toLowerCase().match(/[a-z0-9_-]+(?:\.[a-z0-9_-]+)*/g) ?? []);
  const mentioned = (id: string) => words.has(id.toLowerCase()) || (id.startsWith("org.") && words.has(id.slice(4).toLowerCase()));
  const types = new Set<string>();
  const boost = (id: string) => priority.set(id, (priority.get(id) ?? 0) + 30);
  const events = new Set<string>();
  for (const relation of graph.relations) {
    if (!mentioned(relation.id) && !(starter && relation.events.includes(starter))) continue;
    for (const event of relation.events) events.add(event);
    for (const type of [...(relation.from ?? []), ...(relation.to ?? [])]) types.add(type);
  }
  for (const event of events) boost(event);
  const resources = new Set(graph.types.filter(type => types.has(type.id) || mentioned(type.id)).flatMap(type => type.resources));
  for (const entry of entries) {
    if (entry.effect === "none" && entry.acts.some(act => resources.has(act.resource))) boost(entry.id);
  }
}
