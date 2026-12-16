import type { CatalogEntry } from "@open-workspace/core/capability";
import type { EventDefinition } from "@open-workspace/core/event";
import { clauseBreak, createObject, draftKeywords, eventClause, negativeAction, quotedMaterial, readOnlyRequest } from "./starter-words.zh-CN.ts";

export const draftFunctionLimit = 12;

const words = (text: string) => text.replace(/([a-z])([A-Z])/g, "$1 $2").toLowerCase().match(/[a-z0-9]+/g) ?? [];
const canonical = (word: string) => word.replace(/ies$/, "y").replace(/([^s])s$/, "$1");
const aliases: Record<string, string> = {
  task: "todo", email: "mail", lookup: "get", fetch: "get", read: "get", detail: "get", find: "search",
  new: "created", notify: "notification", summary: "summarize",
  tell: "send", inform: "send", post: "send", chat: "message", compose: "write", approval: "decision", approve: "decision", translate: "translation",
};

function concepts(text: string) {
  const terms = new Set(words(text.replace(/\bto[- ]dos?\b/gi, "todo")).map(canonical));
  for (const [keyword, value] of Object.entries(draftKeywords)) {
    if (text.includes(keyword)) for (const word of words(value)) terms.add(canonical(word));
  }
  for (const term of [...terms]) {
    if (Object.hasOwn(aliases, term)) terms.add(aliases[term]);
  }
  return terms;
}

const negative = (part: string) => negativeAction.test(part) || /^(?:please )?(?:do not|don't|never|without|no)\b/i.test(part);
const creation = (text: string) => text.split(createObject).at(-1)!.split(/\b(?:create|make)\b/i).at(-1)!;
const ignored = /^(?:the|my|for|with|from|to|in|on|an|it|of|and|when|each|this|then|me|is|be|as|by|at|if|that|a|or|do|not|flow)$/;

/** Score a resource separately from its operation. A common verb alone must not crowd out a different clause. */
function candidate(id: string, detail: string, fields: string[] = []) {
  const parts = words(id).map(canonical);
  const verb = parts.pop()!;
  const resource = [...new Set(parts)];
  const hints = new Set(words(detail.slice(0, 240)).map(canonical));
  const properties = [...new Set(fields.flatMap(words).map(canonical))];
  const score = (terms: Set<string>) => {
    const target = resource.filter(word => terms.has(word)).length;
    const action = terms.has(verb);
    const filters = properties.filter(word => terms.has(word)).length;
    let description = 0;
    for (const word of hints) if (terms.has(word) && !ignored.test(word)) description++;
    return target * 12 + (action ? (target ? 15 : 3) : 0) + Math.min(filters, 4) * (target ? 4 : 1) + Math.min(description, 6);
  };
  return { id, score, verb };
}

export function draftIntent(description: string, entries: CatalogEntry[], events: EventDefinition[], automatic: boolean) {
  // Quoted data can contain an imperative. It is never evidence of permission to change another resource.
  const text = description.replace(quotedMaterial, " ");
  const clauses = text.split(clauseBreak).flatMap(part => part.split(/[,;\n]|\.\s+|\b(?:and then|then)\b/i)).map(part => part.trim()).filter(Boolean);
  const lead = clauses[0] ?? "";
  const triggered = automatic || eventClause.test(lead) || /^(?:whenever|each time|once)\b(?! (?:I|we) (?:run|start|trigger)\b)/i.test(lead);
  const triggers = concepts(lead);
  const priority = new Map<string, number>();
  const prefer = (id: string, weight: number) => priority.set(id, Math.max(priority.get(id) ?? 0, weight));
  if (triggered) {
    for (const event of events) prefer(event.type, candidate(event.type, event.description).score(triggers) * 4);
  }
  const actions = clauses.filter(part => !negative(part));
  const all = concepts(actions.join(" "));
  const functions = entries.map(entry => {
    const fn = candidate(entry.id, entry.description, Object.keys(entry.input.properties ?? {}));
    return { ...fn, overall: fn.score(all) };
  });
  const forbidden = new Set<string>();
  const excluded = concepts(clauses.filter(negative).join(" "));
  for (const fn of functions) {
    if (excluded.has(fn.verb) && !all.has(fn.verb)) forbidden.add(fn.id);
    if (fn.overall > 0) prefer(fn.id, fn.overall);
  }
  const required = new Set<string>();
  const writes = entries.filter(entry => entry.effect !== "none" && entry.id.endsWith(".create"));
  // Further clauses still contribute to overall relevance, but cannot each reserve a schema slot.
  for (const part of actions.slice(0, draftFunctionLimit)) {
    const terms = concepts(part);
    let best = 0;
    let matches: string[] = [];
    for (const fn of functions) {
      const score = fn.score(terms);
      if (score > 0) prefer(fn.id, score + fn.overall);
      if (score > best) { best = score; matches = []; }
      if (score === best && score > 0) matches.push(fn.id);
    }
    // Reserve room for the highest scoring operation of each clause before expanding any schemas.
    if (matches.length === 1) prefer(matches[0], 120 + best);
    if (part === lead && triggered) continue;
    const object = creation(part);
    if (object === part) continue;
    const target = concepts(object);
    const choices = writes.filter(entry => {
      const parts = entry.id.split(".").slice(0, -1).map(canonical);
      return parts.every(word => target.has(word) || (word === "item" && parts.length > 1));
    });
    if (choices.length === 1) required.add(choices[0].id);
  }
  for (const id of required) prefer(id, 400);
  const readOnly = readOnlyRequest.test(text) || /\bread[- ]only\b/i.test(text);
  return { priority, required, forbidden, readOnly, triggered };
}
