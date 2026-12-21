import { intlTextProvider } from "@open-workspace/intl/text";
import type { copilotMessages } from "./run-messages.ts";

type Translator = Awaited<ReturnType<typeof copilotMessages>>;
type Row = Record<string, unknown>;
const record = (value: unknown): value is Row => !!value && typeof value === "object" && !Array.isArray(value);

// Project only short, complete statements. Neither a substring chosen by
// the model nor markdown from a record may become a standalone conclusion.
function statements(body: string) {
  return body.split(/(?<=[\u3002\uff01\uff1f])|(?<=[.!?])\s+|\n/u).map(s => s.trim())
    .filter(s => s.length > 1 && s.length <= 200 && !/[\p{C}<>{}\[\]*_`#@|\\]|:\/\//u.test(s));
}

const text = { type: "string", maxLength: 200 };

export function comparisonProjection(bodies: string[]) {
  const records = [...new Set(bodies)];
  if (records.length !== 2) return;
  const clauses = records.map(statements);
  if (clauses.some(parts => !parts.length)) return;
  return {
    schema: {
      type: "object", additionalProperties: false, required: ["first", "second"],
      properties: {
        first: { ...text, description: "For a comparison, copy one complete supporting sentence verbatim, including punctuation." },
        second: { ...text, description: "One complete sentence from the other record." },
      },
    },
    render(value: unknown, t: Translator) {
      if (!record(value) ||
          typeof value.first !== "string" || typeof value.second !== "string") return;
      const { first, second } = value;
      if (!clauses.some((parts, i) => parts.includes(first) && clauses[1 - i].includes(second))) return;
      // Literal equality is decidable. Different sentences, including
      // ones about distinct scopes, are not proof of a contradiction.
      const heading = t(first === second ? "copilot.lookup.sameText" : "copilot.lookup.compareText");
      return [heading, first, second].join("\n\n");
    },
  };
}

/** The only recoverable absence is a successful empty internal search.
 * A field selection can project a sentence or identify one adjacent value
 * shared by a named field in the question and the authorized record. */
export function missingProjection(prompt: string, body: string) {
  return {
    schema: {
      type: "object", additionalProperties: false, required: ["operation", "field", "value", "excerpt"],
      properties: {
        operation: { type: "string", enum: ["reference", "excerpt", "unknown"],
          description: "Use reference if an explicitly requested lookup needs a value from the document. Use excerpt only for an independently requested visible fact." },
        field: { ...text, description: "For a reference, the same field label in the request and document." },
        value: { ...text, description: "Copy the single value immediately following this label, without punctuation." },
        excerpt: { ...text, description: "For excerpt, copy one complete sentence of the visible document verbatim, including punctuation." },
      },
    },
    term(output: unknown) {
      if (!record(output) || output.operation !== "reference") return;
      const { field, value } = output;
      if (typeof field !== "string" || typeof value !== "string" || !prompt.includes(field) ||
          !/^[\p{L}][\p{L} ]{1,39}$/u.test(field) || !/^\p{L}[\p{L}' -]{1,47}$/u.test(value) ||
          field !== field.trim() || value !== value.trim()) return;
      const parts = body.split(field);
      const asked = prompt.split(field);
      if (parts.length !== 2 || asked.length !== 2) return;
      // A field must be a complete word in both places. Boundaries for
      // unspaced scripts come from the runtime's word segmenter.
      function whole(source: string, before: string, length: number) {
        const start = before.length, end = start + length;
        for (const part of intlTextProvider.segment(source, "und", "word")) {
          const until = part.index + part.segment.length;
          if (part.index < start && until > start || part.index < end && until > end) return false;
          if (part.index >= end) break;
        }
        return true;
      }
      if (!whole(prompt, asked[0], field.length) || !whole(body, parts[0], field.length)) return;
      const suffix = parts[1].replace(/^[ \t:\uff1a]+/u, "");
      if (!suffix.startsWith(value) || !/^(?:$|[.;\u3002\uff1b]|\r?\n)/u.test(suffix.slice(value.length))) return;
      if (body.split(value).length === 2) return value;
    },
    excerpt(output: unknown, t: Translator) {
      if (!record(output) || output.operation !== "excerpt" || typeof output.excerpt !== "string") return;
      if (!statements(body).includes(output.excerpt)) return;
      return t("copilot.lookup.excerpt", { excerpt: output.excerpt });
    },
  };
}
