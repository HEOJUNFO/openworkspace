import { intlTextProvider } from "@open-workspace/intl/text";
import { incompleteEvidence } from "./search-evidence.ts";

export const operations = {
  files: "drive_file_search", chat: "chat_message_search", mail: "mail_message_search",
  calendar: "calendar_event_list", knowledge: "knowledge_search",
};
export type Source = keyof typeof operations;

const fields = new Map<string, string>([[operations.mail, "preview"], [operations.chat, "text"]]);

/** Match complete words even in scripts that do not separate them with spaces. */
export function wholeTerm(source: string, term: string) {
  const start = source.indexOf(term);
  if (start < 0) return false;
  const end = start + term.length;
  for (const part of intlTextProvider.segment(source, "und", "word")) {
    const until = part.index + part.segment.length;
    if (part.index < start && until > start || part.index < end && until > end) return false;
    if (part.index >= end) break;
  }
  return true;
}

/** A search hit conveys a resource kind, never a callable operation. The
 * caller must intersect the result with its current read-only catalog. */
export function fileReader(kind: unknown) {
  if (kind === "sheet") return "office_sheet_read";
  if (kind === "doc" || kind === "smartdoc") return "office_doc_read";
}

/** The catalog may narrow after ranking. A successful Drive result can
 * surface its native reader again without copying arguments or executing it. */
export function resultReaders(capability: string, text: string) {
  const readers = new Set<string>();
  if (capability !== "drive.file.search" && capability !== "drive.file.lookup") return readers;
  let result: unknown;
  try { result = JSON.parse(text); } catch { return readers; }
  if (!result || typeof result !== "object" || !("files" in result) || incompleteEvidence(result) || !Array.isArray(result.files)) return readers;
  for (const row of result.files) {
    if (!row || typeof row !== "object" || incompleteEvidence(row) || typeof row.id !== "string" || !row.id) continue;
    const reader = fileReader(row.kind);
    if (reader) readers.add(reader);
  }
  return readers;
}

/** Only payload fields from successful internal reads are eligible. No file
 * names, message metadata, model prose or public search snippets. */
export function payloads(name: string, rows: unknown[]) {
  const field = fields.get(name);
  const values: string[] = [];
  for (const row of rows) {
    if (name === "office_doc_read" && typeof row === "string") values.push(row);
    if (!field || !row || typeof row !== "object" || Array.isArray(row) || incompleteEvidence(row as Record<string, unknown>)) continue;
    const text = (row as Record<string, unknown>)[field];
    if (typeof text === "string") values.push(text);
  }
  return values;
}

export function recordDates(text: string, dates: Set<string>) {
  for (const match of text.matchAll(/(?<!\d)(\d{4})(?:-(\d\d)-(\d\d)(?!\d)|\s*\u5e74\s*(\d{1,2})\s*\u6708\s*(\d{1,2})\s*\u65e5)/gu)) {
    dates.add([match[1], (match[2] ?? match[4]).padStart(2, "0"), (match[3] ?? match[5]).padStart(2, "0")].join("-"));
    if (dates.size > 1) break;
  }
}

/** The planner selects a pair, never an argument path. Bind only a search
 * term between two explicitly requested and admitted internal sources. */
export function joins(requested: Set<Source>, available: Source[]) {
  const sources = available.filter(s => requested.has(s) && (s === "mail" || s === "chat" || s === "files"));
  return sources.flatMap(from => sources.filter(s => s !== from).map(to => ({ from, to, id: from + "->" + to })));
}

export function bindings() {
  const dates = new Set<string>();
  const clocks = new Set<string>();
  const instants = new Set<string>();
  const identifiers = new Map<Source, Set<string>>();
  const bodies: string[] = [];
  return {
    bodies,
    collect(name: string, rows: unknown[]) {
      const source = name === "office_doc_read" ? "files" : name === operations.mail ? "mail" : "chat";
      for (const body of payloads(name, rows)) {
        bodies.push(body);
        recordDates(body, dates);
        for (const match of body.matchAll(/(?<![\d:])(?:[01]\d|2[0-3]):[0-5]\d(?![:\d]|\s*(?:am|pm)\b)/giu)) {
          clocks.add(match[0]);
          const local = new Set<string>();
          recordDates(body, local);
          if (local.size === 1) {
            // A time and date must be co-located. Keep explicit zones
            // attached so another calendar cannot reinterpret the point.
            const zones = new Set(body.match(/\b[A-Za-z_]+\/[A-Za-z_]+(?:\/[A-Za-z_]+)?\b/g) ?? []);
            if (/\b(?:UTC|GMT)\b|\dZ\b/i.test(body)) zones.add("UTC");
            if (/\u5317\u4eac\u65f6\u95f4/u.test(body)) zones.add("Asia/Shanghai");
            if (/\b(?:UTC|GMT)?[+-]\d{1,2}(?::?\d\d)?\b/i.test(body.replace(/\d{4}-\d\d-\d\d/g, "")) ||
                /:\d\d[\s(\[\uff08]*(?!UTC\b|GMT\b)[A-Z]{2,5}\b/u.test(body)) zones.add("unknown");
            const zone = zones.size === 1 ? [...zones][0] : zones.size ? "unknown" : "";
            instants.add([...local][0] + "T" + match[0] + (zone ? "[" + zone + "]" : ""));
          }
          if (clocks.size > 1) break;
        }
        const values = identifiers.get(source) ?? new Set<string>();
        for (const match of body.matchAll(/\b[A-Z][A-Z0-9]{1,11}-\d{2,10}\b/g)) {
          values.add(match[0]);
          if (values.size > 1) break;
        }
        identifiers.set(source, values);
      }
    },
    day: () => dates.size === 1 ? [...dates][0] : undefined,
    instant: () => dates.size === 1 && clocks.size === 1 && instants.size === 1 ? [...instants][0] : undefined,
    identifier(source: Source) {
      const values = identifiers.get(source);
      return values?.size === 1 ? [...values][0] : undefined;
    },
  };
}

/** A message can describe an instant different from its transport timestamp.
 * Only bind an explicit UTC point and the one calendar start shown next to it.
 * Local date-only comparisons and event durations have separate proofs. */
export function startDifference(answer: string, starts: string[], bodies: string[]) {
  if (!starts.length) return;
  const records = [...new Set(bodies)];
  if (records.length !== 1) return;
  const body = records[0];
  const times = [...body.matchAll(/(?<![\d:])(?:[01]\d|2[0-3]):[0-5]\d(?::\d\d)?/g)];
  const dates = [...body.matchAll(/\b(?:\d{4}-\d\d-\d\d|\d{1,2} (?:January|February|March|April|May|June|July|August|September|October|November|December) \d{4})(?=T|\b)/giu)];
  if (times.length !== 1 || dates.length !== 1) return;
  const date = dates[0][0];
  const rest = body.slice(dates[0].index + date.length);
  const stamp = /^(?:T|\s+(?:at\s+)?)(\d\d:\d\d)(?::00(?:\.000)?)?(?:Z|\s+UTC)\b(?!\s*[+\u2212-])/i.exec(rest);
  if (!stamp) return;
  // The calendar range spans adjacent days to accommodate local time
  // zones. An explicit UTC date narrows it before checking uniqueness.
  const time = Date.parse(date + (/^\d{4}-/.test(date) ? "T00:00:00Z" : " 00:00 UTC"));
  if (!Number.isFinite(time)) return;
  const day = new Date(time).toISOString().slice(0, 10);
  if (/^\d{4}-/.test(date) ? day !== date : Number(date.split(" ")[0]) !== Number(day.slice(8))) return;
  const candidates = starts.filter(start => start.startsWith(day + "T"));
  if (candidates.length !== 1 || !/T\d\d:\d\d:00(?:\.000)?Z$/.test(candidates[0])) return;
  const start = candidates[0];
  const point = day + "T" + stamp[1] + ":00Z";
  const canonical = start.replace(".000Z", "Z");
  const text = answer.replaceAll(".000Z", "Z");
  if (!text.includes(point) || !text.includes(canonical)) return;
  // The sign belongs to calendar start minus the source instant. A
  // magnitude can be unsigned, but a signed delta cannot be reversed.
  const gap = (Date.parse(canonical) - Date.parse(point)) / 60000;
  if (Number.isSafeInteger(gap) && gap !== 0) return gap;
}
