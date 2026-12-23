import type { ProjectCitationItem } from "@open-workspace/copilot-contracts";
import { words } from "@open-workspace/server-core/agent-access";

export const materialLimit = 1500;
const previewLimit = 320;
const scanLimit = 64 * 1024;

/** Rank contiguous passages within an already authorized document. Preserve the leading
 * excerpt on a tie or a miss. Don't assemble an apparent quote out of unrelated lines. */
export function excerptStart(text: string, terms: Set<string>, limit: number) {
  if (text.length <= limit || !terms.size) return 0;
  let score = 0;
  let focus = 0;
  for (const match of text.slice(0, scanLimit).matchAll(/[^\r\n]{1,160}/gu)) {
    let shared = 0;
    for (const term of words(match[0])) if (terms.has(term)) shared++;
    if (shared > score) {
      score = shared;
      focus = match.index;
    }
  }
  if (focus + 160 <= limit) return 0;
  // Keep the heading and surrounding conditions when possible. Prefer a complete paragraph.
  const start = focus - Math.floor(limit / 3);
  const boundary = text.slice(start, focus).search(/[\r\n]/);
  if (boundary >= 0) return start + boundary + 1;
  return start + (/[\uDC00-\uDFFF]/.test(text[start]) ? 1 : 0);
}

type Quote = NonNullable<ProjectCitationItem["quotes"]>[number];

function preview(text: string, terms: Set<string>, limit: number, offset = 0): Quote {
  const start = excerptStart(text, terms, previewLimit);
  let end = Math.min(start + previewLimit, text.length);
  if (end < text.length) {
    const lastBreak = Math.max(text.lastIndexOf("\r", end), text.lastIndexOf("\n", end));
    if (lastBreak > start + previewLimit * 0.85) end = lastBreak;
    if (/[\uD800-\uDBFF]/.test(text[end - 1])) end--;
  }
  return {
    text: text.slice(start, end).trim(),
    ...(start + offset > 0 && { before: true }),
    ...(end < text.length || text.length >= limit ? { after: true } : {}),
  };
}

/** Run only on the read projection. Model prose cannot introduce a quote, an author or a link. */
export function sourceQuotes(source: Record<string, unknown>, terms: Set<string>, offset = 0): Quote[] {
  if (typeof source.excerpt === "string" && source.excerpt.trim()) {
    return [preview(source.excerpt, terms, "version" in source ? materialLimit : 1200, offset)];
  }
  if (!Array.isArray(source.messages)) return [];
  return source.messages.flatMap(({ text, author, href }) =>
    typeof text === "string" && text.trim() && typeof href === "string" && href.startsWith("#/")
      ? [{ ...preview(text, terms, 480), href, ...(typeof author === "string" && { author }) }] : []);
}
