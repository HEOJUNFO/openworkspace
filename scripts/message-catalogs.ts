import { compareCatalogs } from "../platform/intl/src/messages.ts";

type Catalog = Record<string, string>;

// These labels have an English source beside the declaration or in the capability registry.
const derived = /^[\w-]+\.(app|admin|kind|template|menu|widget|watermark|sample)\.|^admin\.section\.|^flows\.(actionDescription|actionInput)\./;

export async function catalogProblems(english: Catalog, chinese: Catalog): Promise<string[]> {
  const problems: string[] = [];
  for (const id of Object.keys(english)) {
    if (!/^[\w-]+(?:\.[\w-]+)+$/.test(id)) problems.push(`${id}: expected a namespaced message id`);
  }
  for (const [locale, catalog] of [["en-US", english], ["zh-CN", chinese]] as const) {
    for (const [id, text] of Object.entries(catalog)) {
      if (typeof text !== "string" || !text.trim()) problems.push(`${id}: empty ${locale} message`);
    }
  }
  const paired = Object.fromEntries(Object.entries(chinese).filter(([id]) => Object.hasOwn(english, id) || !derived.test(id)));
  return [...problems, ...await compareCatalogs(english, paired)];
}

/** Partial packs may omit a message. Entries they do ship must keep the source arguments.
 * Inline labels have no English dictionary entry, so use the paired catalog for their signature. */
export async function packProblems(reference: Catalog, pack: Catalog, state: "partial" | "complete" = "partial"): Promise<string[]> {
  const problems: string[] = [];
  const used: Catalog = {};
  for (const [id, text] of Object.entries(pack)) {
    if (Object.hasOwn(reference, id)) used[id] = reference[id];
    if (typeof text !== "string" || !text.trim()) problems.push(`${id}: empty translation`);
  }
  if (!Object.keys(pack).length) problems.push("empty catalog");
  return [...problems, ...await compareCatalogs(state === "complete" ? reference : used, pack)];
}
