import { intlTextProvider } from "@open-workspace/intl/text";
import type { ITimeService } from "@open-workspace/intl/time";
import type { Message, ToolDefinition } from "@open-workspace/server-core/models";
import type { copilotMessages } from "./run-messages.ts";
import type { AgentTool } from "./agent.ts";
import { requestsNewSite } from "./authoring.ts";
import { bindings, fileReader, joins, operations, recordDates, startDifference, wholeTerm, type Source } from "./lookup-bindings.ts";
import { comparisonProjection, missingProjection } from "./lookup-projections.ts";
import { reconcile } from "./lookup-formula.ts";
import { intersection } from "./lookup-interval.ts";
import { historicalDifference, reviewCalculation, supportedClaims, tableFacts } from "./lookup-claims.ts";
import { pages as searchPages, unusablePage } from "./search-pages.ts";
import { evidenceLinks, incompleteEvidence } from "./search-evidence.ts";

type Call = { name: string; input: Record<string, unknown> };
type FileRead = { id: string; range?: string | Record<string, unknown>; sheet?: string; sheetId?: string; cell?: string };
export type PriorRead = { name: string; input: FileRead };
const record = (value: unknown): value is Record<string, unknown> => !!value && typeof value === "object" && !Array.isArray(value);
/** Only relax a failed literal lookup. Keep an original subject, never a translated or invented keyword. */
export function shorterQuery(query: string) {
  const clean = query.trim().replace(/^(?:the |my |our )/i, "");
  const head = clean.match(/^[\p{L}\p{N}_-]+/u)?.[0] ?? "";
  const term = head.replace(/(?:\u9879\u76ee\u7ec4|\u9879\u76ee|\u8ba1\u5212|\u5c0f\u7ec4|\u56e2\u961f|\u516c\u53f8|\u90e8\u95e8|\u5de5\u4f5c\u7ec4|\u91c7\u8d2d|\u5ba2\u6237|\u4ea7\u54c1|\u8ba2\u5355|\u5de5\u4f5c\u8868|\u5408\u540c|\u8868\u683c|\u62a5\u544a|\u901a\u77e5|\u4f1a\u8bae|\u5468\u62a5|\u8bd5\u70b9|\u670d\u52a1|\u8fd0\u8425|\u8d44\u6599|\u6587\u6863|\u8bb0\u5f55|\u6d3b\u52a8).*$/u, "");
  if (term.length >= 2 && term.length < query.length) return term;
  // Compound names need not have whitespace or a known suffix. Keep a
  // literal prefix ending at a word boundary, and only retry on a miss.
  if (/^\p{Script=Han}{4,}$/u.test(head)) {
    for (const { index } of intlTextProvider.segment(head, "zh-CN", "word")) {
      if (index >= head.length / 2) return head.slice(0, index);
    }
  }
}

// Discovery may split a phrase into several literal search keys. Each must
// still be present in order in the person's own message.
function literalTerms(query: string, prompt: string) {
  const parts = query.toLowerCase().split(/\s+/u);
  if (parts.length < 2 || parts.length > 6) return false;
  let offset = 0;
  for (const part of parts) {
    if (!/^[\p{L}\p{N}_-]{2,}$/u.test(part)) return false;
    const at = prompt.toLowerCase().indexOf(part, offset);
    if (at < 0) return false;
    offset = at + part.length;
  }
  return true;
}

function sourceLabel(link: string) {
  const url = URL.parse(link)!;
  return url.hostname + url.pathname;
}

// Some models echo a displayed path as prose. Its digits are not quantities.
// Only bind an exact, unambiguous label to an independently selected ID.
function bindLabels(text: string, references: Map<string, string>, cited: Set<string>) {
  const remaining = new Set(cited);
  let invalid = false;
  const body = text.replace(/(?:[\w-]+\.)+[a-z]+\/[^\s<>"'\x60\\()[\]\u3002\uff0c\uff08\uff09\uff1b\u3010\u3011]*/giu, (token, index: number) => {
    if (index && /[\w@/.+-]/.test(text[index - 1])) invalid = true;
    const label = token.replace(/[.,\u3002\uff0c]$/u, "");
    const matches = [...references.keys()].filter(url => sourceLabel(url) === label);
    if (matches.length !== 1 || !cited.has(matches[0])) {
      invalid = true;
      return token;
    }
    remaining.delete(matches[0]);
    return matches[0] + token.slice(label.length);
  });
  return invalid ? "" : [body, ...remaining].join("\n\n");
}

const readers = new Set(["office_doc_read", "office_sheet_read"]);
const collection: Record<string, string> = { drive_file_search: "files", chat_message_search: "results", mail_message_search: "messages", calendar_event_list: "occurrences", knowledge_search: "passages" };

// Check the envelope before paging can discard its status or expose a
// diagnostic. Only the server pager can supply a continuation, and only
// typed result rows (never arbitrary cells or document text) carry status.
function rejectedRow(row: unknown) {
  if (!record(row)) return false;
  return incompleteEvidence(row) || (Array.isArray(row.warnings) ? row.warnings.length > 0 : !!row.warnings);
}

export function rejectedLookup(name: string, value: unknown, internalPage = false) {
  if (!record(value)) return false;
  const page = internalPage && value.read === "read_workspace_context";
  if (rejectedRow(page ? { ...value, next: undefined } : value)) return true;
  if (!Object.hasOwn(collection, name)) return false;
  const rows = value[collection[name]];
  if (!page) return Array.isArray(rows) && rows.some(rejectedRow);
  if (typeof value.source !== "string" || !Array.isArray(value.items)) return true;
  return value.items.some(item => {
    if (typeof item !== "string") return true;
    try {
      const row = JSON.parse(item);
      return !record(row) || rejectedRow(row);
    } catch { return true; }
  });
}

/** Extract only the data returned by a successful search. Request parameters never count as evidence. */
export function publicResult(result: unknown) {
  if (!record(result) || result.outsideOrg !== true || unusablePage(result) || !result.data) return;
  if (record(result.data) && unusablePage(result.data)) return;
  const data = JSON.parse(JSON.stringify(result.data, (key, value) =>
    /^(?:sent_?arguments|arguments|query|request|input|metadata|_meta)$/i.test(key) ? undefined : value));
  // A malformed or failed search envelope is never a free-text fallback.
  const rows = searchPages(record(data) && typeof data.url === "string" && !("results" in data) ? [data] : data);
  if (!rows.length) return;
  return { outsideOrg: true, data: rows };
}

/** Page the collection itself, retaining the adapter identity separately from its returned text. */
export function lookupRows(name: string, result: unknown) {
  if (!record(result) || incompleteEvidence(result) || !Object.hasOwn(collection, name)) return;
  const rows = result[collection[name]];
  if (Array.isArray(rows)) return rows;
}

/** Absolute times keep a message timestamp distinct from the event discussed in its body. */
export function messageTimes(result: unknown) {
  if (!record(result) || !Array.isArray(result.results)) return result;
  const results = result.results.map(item => {
    if (!record(item) || typeof item.sentAt !== "number") return item;
    const date = new Date(item.sentAt);
    return Number.isFinite(date.getTime()) ? { ...item, sentAt: date.toISOString() } : item;
  });
  return { ...result, results };
}

/** Resolve clock changes from the actual occurrence, including DST, with the workspace time service. */
export function eventTimes(result: unknown, prompt: string, time: ITimeService, reference?: string) {
  if (!record(result) || !Array.isArray(result.occurrences)) return result;
  const words = prompt.toLowerCase();
  const zones = time.zones().filter(zone => {
    const city = zone.split("/").at(-1)!.replaceAll("_", " ").toLowerCase();
    return city.length >= 4 && words.includes(city);
  }).slice(0, 3);
  const occurrences = result.occurrences.map(event => {
    if (!record(event) || !record(event.time)) return event;
    const { start, end, timeZone } = event.time;
    if (typeof start !== "string" || typeof end !== "string" || typeof timeZone !== "string" || !time.isZone(timeZone)) return event;
    try {
      const convert = (local: string) => time.toInstant(local, timeZone, { skipped: "reject", repeated: "reject" }).instant;
      const from = convert(start), to = convert(end);
      if (!from || !to) return event;
      const clocks = [...new Set(["UTC", ...zones])].map(zone => ({ zone, start: time.toLocal(from, zone), end: time.toLocal(to, zone) }));
      // Comparing labels is not a zone conversion. Keep start equality distinct
      // from a point falling inside a longer time slot.
      const zone = reference?.slice(16);
      const point = reference && (!zone || zone === "[" + timeZone + "]") && [start, end].every(local =>
        /^\d{4}-\d\d-\d\dT\d\d:\d\d(?::00(?:\.0+)?)?$/.test(local)) &&
        (start.startsWith(reference.slice(0, 11)) || end.startsWith(reference.slice(0, 11))) ? convert(reference.slice(0, 16) + ":00") : undefined;
      const comparison = point && Date.parse(to) > Date.parse(from) ? {
        localClockComparison: {
          reference, sameStart: point === from,
          withinSlot: Date.parse(point) >= Date.parse(from) && Date.parse(point) < Date.parse(to),
          minutesFromStart: (Date.parse(point) - Date.parse(from)) / 60000,
          minutesToEnd: (Date.parse(to) - Date.parse(point)) / 60000,
        },
      } : {};
      return { ...event, clocks, durationMinutes: (Date.parse(to) - Date.parse(from)) / 60000, ...comparison };
    } catch {
      // An ambiguous, floating or all-day event must keep its original semantics.
      return event;
    }
  });
  return { ...result, occurrences };
}

/** An open editor is background unless the person refers to this item or its selection. */
export function currentItem(prompt: string, name?: string) {
  if (/\b(?:both|several|two|multiple|other) (?:documents?|files?|reports?|sheets?)\b|\u4e24\u4efd|\u591a\u4e2a|\u53e6\u5916|\u53e6\u4e00\u4e2a/iu.test(prompt)) return false;
  if (/\b(?:this|open|current|active|selected) (?:document|file|sheet|passage|selection|range|cell|text)\b|\u9009\u4e2d|\u9009\u533a|\u5f53\u524d\u6587\u6863|\u5f53\u524d\u8868\u683c|\u8fd9\u4efd|\u8fd9\u4e2a\u6587\u4ef6/iu.test(prompt)) return true;
  const first = name?.split(/\s+/)[0];
  return !!first && first.length >= 2 && prompt.toLowerCase().includes(first.toLowerCase());
}

export function readReference(name: string, input: unknown): PriorRead | undefined {
  if (!/^office_[a-z0-9_]+_(?:read|get|list|search|inspect)$/.test(name) || !record(input) || typeof input.id !== "string") return;
  const { id, sheet, range, sheetId, cell } = input;
  return { name, input: { id, ...(typeof sheetId === "string" && { sheetId }), ...(typeof cell === "string" && { cell }), ...(typeof sheet === "string" && { sheet }), ...((typeof range === "string" || record(range)) && { range: structuredClone(range) }) } };
}

// A verb in reported speech, an API identifier or a question about a change is not an instruction to act.
const mutation = /(?:^|[,.!?]\s*|\b(?:please|then|and|also|could you|can you|would you|help me|want you to)\s+)(?:give (?:me|us|them) (?:an? )?(?:(?:edit|admin|write) )?(?:access|permissions?|ownership|raise|bonus|refund|discount|promotion)|create|make(?!\s+(?:sure|certain|sense)\b)|produce|prepare|design|delete|set|change|update|edit|write|replace|schedule|send|move|forward|submit|run|execute|save|rename|add|share|post|assign|invite|publish|remove|copy|book|turn on|enable|disable|upload|export|draft|generate|insert|apply|mark|append|cancel|revoke|grant|transfer|install|configure|build)\b|(?:^|[\uff0c\u3002\uff01\uff1b]|\u8bf7|\u5e2e\u6211|\u7136\u540e|\u5e76\u4e14|\u5e76|\u518d)(?:\u628a[^\uff0c\u3002\uff01\uff1f]{1,50})?(?:\u5236\u4f5c|\u8bbe\u8ba1|\u505a\u4e00|\u505a\u6210|\u642d\u5efa|\u5199\u4e00|\u521b\u5efa|\u5efa\u4e00|\u65b0\u5efa|\u5220\u9664|\u66f4\u6539|\u4fee\u6539|\u6539\u6210|\u5199\u5165|\u8bbe\u7f6e|\u8bbe\u4e3a|\u66ff\u6362|\u53d1\u9001|\u53d1\u7ed9|\u8f6c\u53d1|\u63d0\u4ea4|\u6267\u884c|\u8fd0\u884c|\u4fdd\u5b58|\u5206\u4eab|\u53d1\u5e03|\u9080\u8bf7|\u6dfb\u52a0|\u65b0\u589e|\u5bfc\u51fa|\u751f\u6210|\u63d2\u5165|\u53d6\u6d88|\u6388\u6743|\u914d\u7f6e|\u5b89\u6392)/iu;
const constraint = /\b(?:do not|don't|never|without|leave .{0,24}unchanged|read[- ]only|no changes)\b|\u4e0d\u8981|\u522b\u52a8|\u4e0d\u8981\u52a8|\u4e0d\u4fee\u6539|\u53ea\u8bfb|\u5148\u522b/iu;
const question = /[?\uff1f]|\b(?:what|which|who|how|where|when|why|make\s+(?:sure|certain)|give me|tell me|show me|find|check|look up|compare|reconcile|verify|calculate|confirm|list|explain|review|summarize|read)\b|\u67e5|\u6838|\u786e\u8ba4|\u544a\u8bc9|\u8ba1\u7b97|\u7b97\u51fa|\u5bf9\u6bd4|\u5bf9\u7167|\u6bd4\u8f83|\u5bf9\u4e00\u4e0b|\u54ea\u4e9b|\u4ec0\u4e48|\u591a\u5c11|\u54ea[\u4e2a\u5bb6\u5929\u6761\u4e00]|\u8bf4\u660e|\u5217\u51fa|\u6c47\u603b|\u6574\u7406|\u603b\u7ed3|\u5206\u6790|\u63d0\u9192|\u53ea\u80fd|\u53ea\u5217|\u80fd\u5426|\u6709\u6ca1\u6709|\u8c01/iu;
const web = /\b(?:official|original|primary|public)\s+(?:sources?|announcements?|documentation|docs?|links?|pages?|urls?|website)\b|\b(?:source|official)\s+url|\blink to the (?:official|public|recommendation|standard|specification)\b|\b(?:on the web|online sources?)\b|\u5b98\u65b9(?:\u6587\u6863|\u8bf4\u660e|\u94fe\u63a5|\u516c\u544a|\u7f51\u7ad9|\u8d44\u6599)|\u5b98\u7f51|\u539f\u59cb\u8bf4\u660e|\u8054\u7f51\u67e5/iu;
const topic = /\b(?:review|pilot)\b|\u9879\u76ee|\u8bd5\u70b9/iu;
const business = /\b(?:orders?|quotes?|invoices?|polic(?:y|ies)|contracts?|amendment|register|documents?|records?|handbook|memo|notes?|brief|signed|notices?|survey|report|spreadsheet|sheets?|bookings?|handoff|returns?|budget|supplier|customer|dispatch|shipment|receipts?|supervisor|agreement|tickets?|reservations?|deadline)\b|\u8ba2\u5355|\u91c7\u8d2d|\u8868\u683c|\u53f0\u8d26|\u8d26\u8868|\u8bb0\u5f55|\u62a5\u8868|\u51ed\u636e|\u51ed\u8bc1|\u901a\u77e5|\u5ba1\u6279|\u62a5\u544a|[\u5468\u5e74\u6708\u65e5]\u62a5|\u5408\u540c|\u534f\u8bae|\u6392\u671f|\u73ed\u7ec4|\u5ba2\u6237|\u4ed3\u5e93|\u6587\u4ef6|\u6587\u6863|\u7b7e\u6536|\u786e\u8ba4\u51fd|\u6392\u73ed|\u51fa\u52e4|\u627f\u8bfa|\u62a5\u9500|\u9000\u6b3e|\u6d3b\u52a8|\u53d8\u66f4\u8868|\u5728\u5e93|\u6279\u6b21|\u68c0[\u6d4b\u9a8c]\u5355/iu;
const calendarSource = /\bcalendar\b|\u65e5\u5386|\u65e5\u7a0b/iu;
const channels: [Source, RegExp][] = [
  ["mail", /\b(?:e-?mails?|emailed|inbox|mail|mailbox)\b|\u90ae\u4ef6|\u90ae\u7bb1|\u6536\u4ef6\u7bb1/iu],
  ["chat", /\b(?:chats?|thread|team conversation|team channel|group messages?)\b|\u5de5\u4f5c\u7fa4|\u7fa4[\u804a\u91cc\u4e2d]|\u7fa4\u6d88\u606f|\u804a\u5929|\u79c1\u804a|\u7fa4\u7ec4|\u73ed\u7ec4\u7fa4/iu],
  ["calendar", /\b(?:booking|scheduled|appointment|handoff|time slot|meeting|slot)\b|\u6392\u671f|\u5f69\u6392|\u4f1a\u8bae\u65f6\u95f4/iu],
];
const fresh = /\b(?:again|latest|recheck|refresh|updated|current|now|re-verify)\b|\u521a|\u91cd\u65b0|\u518d\u6b21|\u6700\u65b0|\u73b0\u5728|\u91cd\u67e5|\u590d\u6838|\u53d8\u52a8|\u64a4\u9500|\u6743\u9650\u6709\u53d8/iu;
// Compound record names need not contain a standalone word for "file".
const namedRecord = /\b(?:reports?|rosters?|ledgers?|worksheets?|checklists?|catalogues?)\b|\p{Script=Han}{2,}(?:\u8868|\u5355|\u4e66|\u51fd|\u540d\u518c|\u767b\u8bb0\u7c3f)(?=$|[\s\p{P}\u91cc\u4e2d\u7684\u4e0a])/iu;
const ownFile = /\b(?:documents?|contracts?|agreements?|sign-off|amendment|spreadsheet|handbook|register|invoice|quote|brief|files?)\b|\u91c7\u8d2d\u5355|\u9a8c\u6536\u8bb0\u5f55|\u786e\u8ba4\u51fd|\u5408\u540c|\u534f\u8bae|\u53f0\u8d26|\u8868\u683c|\u6587\u4ef6|\u6587\u6863/iu;

const proposalRequest = /^(?:(?:please\s+)?propose\b|(?:\u8bf7)?\u63d0\u8bae)/iu;

/** A concrete proposed scalar is eligible for an isolated draft, never a direct edit. */
export function proposedScalar(prompt: string) {
  if (constraint.test(prompt) || /[?\uff1f:\n\uff1a]/u.test(prompt)) return;
  if (!proposalRequest.test(prompt.trim())) return;
  if (!/(?:\b(?:of|at|to)\s+|=|[\u4e3a\u81f3])\s*[-+]?\d+(?:\.\d+)?[.\u3002]?\s*$/iu.test(prompt)) return;
  const values = prompt.match(/[-+]?\d+(?:\.\d+)?/gu);
  if (values?.length !== 1 || values[0].length > 32) return;
  const value = Number(values[0]);
  const literal = values[0].replace(/^\+/u, "").replace(/(\.\d*?)0+$/u, "$1").replace(/\.$/u, "");
  if (Math.abs(value) <= Number.MAX_SAFE_INTEGER && String(value) === literal) return value;
}

export function matchesProposal(input: unknown, proposal: { file: string; value: number }) {
  if (!record(input) || input.id !== proposal.file || typeof input.cell !== "string" || !/^[A-Z]{1,3}[1-9][0-9]{0,6}$/u.test(input.cell)) return false;
  // A previously unknown sheet name would create another tab.
  if (Object.keys(input).some(key => !["id", "cell", "rows"].includes(key))) return false;
  const rows = input.rows;
  return Array.isArray(rows) && rows.length === 1 && Array.isArray(rows[0]) && rows[0].length === 1 && rows[0][0] === proposal.value;
}

const approvalSubject = /\bapproval\s+(?:workflow|flow|process|template|chain)s?\b|\u5ba1\u6279(?:\u6d41|\u6a21\u677f|\u7f16\u6392|\u94fe)/iu;
// In "invoice approval workflow", invoice describes the template. A second
// mention such as "use the attached invoice" still requires file evidence.
const fileOutsideApprovalName = new RegExp(`(?:${ownFile.source})(?!\\s*(?:${approvalSubject.source}))`, "iu");

function referencesFile(prompt: string) {
  // A signature describes authority, not a storage location. A signed
  // message may itself be the requested record.
  const independent = prompt.replace(/\bsigned\s+(?:(?:\w+[- ]+){0,3}in\s+(?:the\s+)?(?:\w+\s+){0,2})?(?:e-?mail|chat|message|thread)\b/giu, "");
  return (approvalAuthoring(prompt) ? fileOutsideApprovalName : ownFile).test(prompt) || /\bsigned\b/iu.test(independent);
}

/** Drafting routing rules is a template operation. A request for evidence about an existing approval still uses lookup. */
export function approvalAuthoring(prompt: string) {
  return approvalSubject.test(prompt)
    && /\b(?:design|create|generate|draft|configure|build|revise|modify|edit|simulate|validate)\b|\u8bbe\u8ba1|\u65b0\u5efa|\u521b\u5efa|\u7f16\u6392|\u4fee\u6539|\u751f\u6210|\u6a21\u62df|\u6821\u9a8c/iu.test(prompt);
}

export function lookupIntent(prompt: string, prior?: PriorRead, calendarFollowUp = false, relatedSubject?: string, pendingDate = false) {
  const supplied = /\b(?:following|below|this|pasted)\b[^:\n]{0,35}[:\n]|(?:\u4ee5\u4e0b|\u5982\u4e0b|\u8fd9\u6bb5|\u8fd9\u5c01)[^\uff1a\n]{0,22}[\uff1a\n]/iu.test(prompt);
  const internal = /\b(?:private|our internal|confidential|my files?|our files?|in drive)\b|\u5185\u90e8|\u79c1\u5bc6|\u673a\u5bc6|\u79c1\u6709|\u7f51\u76d8/iu.test(prompt);
  const change = mutation.test(prompt.replace(/\b(?:do not|don't|never|without)\s+(?:\w+ing|\w+)|\u4e0d\u8981(?:\u53d1\u9001|\u4fee\u6539|\u6539\u52a8|\u8f6c\u53d1)|\u5148\u522b\u53d1\u9001/giu, ""));
  const sources = channels.filter(([, pattern]) => pattern.test(prompt)).map(([source]) => source);
  if (!sources.includes("calendar") && calendarSource.test(prompt)) sources.push("calendar");
  // A public search has no internal evidence port. Never forward a mixed
  // request naming a mailbox or conversation to an external provider.
  const publicSources = web.test(prompt) && !sources.some(s => s === "mail" || s === "chat") &&
    !internal && !supplied && !(change && requestsNewSite(prompt));
  if (calendarFollowUp && !sources.length && /\b(?:time|zone|date|hour|minutes?)\b|\u65f6\u533a|\u65f6\u95f4|\u51e0\u70b9/iu.test(prompt)) sources.push("calendar");
  // Published nodes and connections have caller-specific schemas and their own discovery path.
  const outside = /\b(?:nodes?|connectors?|data (?:connections?|sources?)|mcp)\b|\u6570\u636e\u8282\u70b9|\u6570\u636e\u8fde\u63a5|\u8fde\u63a5\u5668|\u6570\u636e\u6e90/iu.test(prompt);
  const refresh = !!prior && !change && !outside && !publicSources && !supplied && !sources.length && (fresh.test(prompt) ||
    /\b(?:same|that|its|their|her|his|remaining)\b|\u540c\u4e00|\u521a\u624d|\u4e4b\u524d|\u5b83\u7684/iu.test(prompt));
  const draftingApproval = approvalAuthoring(prompt);
  const previewOnly = approvalSubject.test(prompt) && /\b(?:do not|don't|never|without)\s+sav(?:e|ing)\b|(?:\u4e0d\u8981|\u5148\u522b)\u4fdd\u5b58/iu.test(prompt);
  const proposal = proposalRequest.test(prompt.trim());
  const advice = proposal || /\b(?:suggest|recommend|propose|brainstorm)\b|\u5efa\u8bae|\u63a8\u8350|\u51fa\u4e3b\u610f/iu.test(prompt);
  const constrained = constraint.test(prompt) || advice;
  const lookup = question.test(prompt) || publicSources || refresh || constrained || /\u63d0\u4f9b|\u62a5\u7ed9/iu.test(prompt);
  const guarded = /\bif\b[^.?!]{0,45}\bread[- ]only\b|(?:\u82e5|\u5982\u679c)[^\uff0c\u3002]{0,18}\u53ea\u8bfb/iu.test(prompt);
  const readOnly = previewOnly || proposal || lookup && (!change || /^(?:read[- ]only|\u53ea\u8bfb)|\u4e0d\u8981(?:\u4fee\u6539|\u5199\u5165|\u53d1\u9001)|\b(?:leave [^.]{0,32} unchanged|no changes|(?:do not|don't|never) (?:edit|modify|change|write|update|delete) anything)\b/iu.test(prompt) || publicSources);
  const stopIfReadOnly = guarded && change && !readOnly && /\b(?:stop|do nothing|leave .{1,40}(?:unchanged|alone|as is)|skip (?:it|the edit))\b|\u505c\u6b62|\u4e0d\u8981\u6539|\u4fdd\u6301\u539f\u6837|\u8df3\u8fc7/iu.test(prompt);
  const refersBack = /\b(?:previous|same|that|earlier|its|their)\b|\u521a\u624d|\u524d\u9762|\u540c\u4e00|\u4e0a\u6b21|\u90a3\u4e2a/iu.test(prompt);
  const related = !!prior && sources.length > 0 && refersBack;
  // Locating an item and recalling the person's notes use the existing discovery and memory paths.
  const locate = /^(?:where (?:is|are)|locate|find the location of) [^?]+\??$/iu.test(prompt.trim()) && !/\b(?:in|on|from|according to)\b/iu.test(prompt);
  const recall = /\b(?:read back|repeat|recall|remember) (?:my|our|the previous)\b/iu.test(prompt);
  // Advice about a broad topic need not cite a record. Concrete sources and
  // separate factual requests still require evidence, even in the same turn.
  const openAdvice = advice && !question.test(prompt.replace(/\breview\b|\u5206\u6790/giu, ""));
  const namedSource = internal || referencesFile(prompt) || /\b(?:according to|based on|results?|data)\b|\u6839\u636e|\u6570\u636e|\u653f\u7b56|\u5236\u5ea6|\.(?:docx?|xlsx?|pptx?|pdf|csv|md|txt)\b/iu.test(prompt);
  // Resolve ambiguous dates before inferring a record from a broad topic. An explicit source still needs evidence.
  const authoring = !namedSource && draftingApproval;
  // A source cited by name can have an unfamiliar kind. Recognize an
  // attribution with a proper name without maintaining a list of industries.
  const attribution = /\b(?:[Ii]n|[Ff]rom|[Aa]ccording to|[Bb]ased on) (?:the )?\p{Lu}[\p{L}-]{2,}(?: [\p{L}-]+){1,5}[,:]/u.test(prompt);
  const factual = namedRecord.test(prompt) || attribution || !authoring && (business.test(prompt) || advice && namedSource ||
    !openAdvice && (!pendingDate || namedSource) && topic.test(prompt));
  // Delegation can offer a proposal, never permission to run it. Only use the person's own request.
  const service = readOnly && !supplied && !internal && !publicSources && !constrained && !refresh && !sources.length &&
    /\b(?:with|using|via|through)\s+(?:(?:a|the|our|my)\s+)?(?:[\w-]+\s+){0,3}(?:service|provider|integration)\b|(?:\u4f7f\u7528|\u901a\u8fc7|\u7528)[^\u3002\uff0c\n]{0,16}(?:\u670d\u52a1|\u96c6\u6210)/iu.test(prompt);
  const specific = !supplied && !service && (publicSources || refresh || !outside && (sources.length > 0 || !locate && !recall && factual));
  return { readOnly, constrained, service, stopIfReadOnly, related, followsMessage: readOnly && refersBack && !prior && !sources.length && !supplied && !service && !outside && !locate && !recall && !advice && !publicSources, subject: related && !publicSources ? relatedSubject : undefined, guarded, publicSources, sources, refresh, specific: readOnly && specific };
}

/** Search ranking alone cannot establish which file a conditional edit concerns. */
export function conditionalFile(prompt: string, result: unknown, input?: unknown) {
  if (record(input) && input.cursor) return;
  if (!record(result) || !Array.isArray(result.files) || result.files.length !== 1 || result.nextCursor) return;
  const file = result.files[0];
  if (!record(file) || typeof file.id !== "string" || typeof file.name !== "string" || !file.name.trim()) return;
  if (prompt.toLowerCase().includes(file.name.toLowerCase())) return file.id;
}

export type LookupIntent = ReturnType<typeof lookupIntent>;
export type Lookup = ReturnType<typeof lookupSession>;

function calendarDay(date?: string): date is string {
  return !!date && /^\d{4}-\d\d-\d\d$/.test(date) && Number.isFinite(Date.parse(date)) && new Date(date).toISOString().slice(0, 10) === date;
}

/** Match the full configured name, including spaces. A Latin word may
 * abut Chinese text but may not be part of a different Latin word. */
function namedSearches(prompt: string, searches: AgentTool[]) {
  const normalize = (text: string) => text.normalize("NFKC").toLowerCase().trim().replace(/\s+/gu, " ");
  const text = normalize(prompt);
  const word = /[\p{Script=Latin}\p{N}_]/u;
  const matches = searches.flatMap(tool => {
    const name = normalize(tool.searchProvider ?? "");
    if (!name) return [];
    const found = [];
    for (let start = text.indexOf(name); start >= 0; start = text.indexOf(name, start + name.length)) {
      const end = start + name.length;
      if (word.test(name[0]) && word.test(text[start - 1] ?? "")) continue;
      if (word.test(name.at(-1)!) && word.test(text[end] ?? "")) continue;
      found.push({ tool, start, end });
    }
    return found;
  });
  // An exact longer name takes precedence over its shorter alias.
  const pinned = new Set<AgentTool>();
  let until = -1;
  let previous = -1;
  for (const match of matches.sort((a, b) => a.start - b.start || b.end - a.end)) {
    if (match.end < until || match.end === until && match.start !== previous) continue;
    pinned.add(match.tool);
    previous = match.start;
    until = match.end;
  }
  return searches.filter(tool => pinned.has(tool));
}

/** A date crossing two unrelated words cannot supply a dependent read.
 * The separate confirmation policy for writes still sees all mentions. */
export function lookupDate(prompt: string, dates: { start: number; end: number; date: string }[]) {
  if (dates.length !== 1) return;
  const { start, end, date } = dates[0];
  if (/^\p{Script=Han}+$/u.test(prompt.slice(start, end))) {
    for (const part of intlTextProvider.segment(prompt, "zh-CN", "word")) {
      const until = part.index + part.segment.length;
      if (part.index < start && until > start || part.index < end && until > end) return;
      if (part.index >= end) break;
    }
  }
  return date;
}

export type MessageOrigin = { source: "mail" | "chat"; request: string };

/** A previous read can establish a search scope, never a value or grant.
 * The first query has to be a literal from the earlier user request. */
export function messageOrigin(steps: readonly { outcome: string; effect: string; capability: string }[], request: string): MessageOrigin | undefined {
  const channels = new Set(steps.filter(s => s.effect === "none" && s.outcome === "done").map(s => s.capability));
  if (channels.size !== 1) return;
  if (channels.has("mail.message.search")) return { source: "mail", request };
  if (channels.has("chat.message.search")) return { source: "chat", request };
}

/** A plan only expands to read tools already admitted for this person. It has no execution port. */
export function lookupSession(intent: LookupIntent, tools: AgentTool[], prompt: string, prior?: PriorRead, previous?: string, dateHint?: string, active?: PriorRead, origin?: MessageOrigin) {
  const admitted = new Set(tools.filter(t => t.effect === "none" && t.name === t.capability.replaceAll(".", "_")).map(t => t.name));
  const searches = tools.filter(t => intent.publicSources && t.effect === "none" && t.searchProvider && t.searchOperation?.includes("search"));
  const pinned = namedSearches(prompt, searches);
  const providers = (pinned.length ? pinned : searches).filter(t => !t.searchCoolingDown).map(t => t.name);
  const options = (Object.keys(operations) as Source[]).filter(k => admitted.has(operations[k]));
  const requested = new Set(intent.sources);
  const replay = intent.followsMessage && !intent.publicSources && origin;
  if (replay) requested.add(replay.source);
  // Topic words can name data inside a document. A calendar becomes a
  // dependency when explicitly named, dated or selected in the read plan.
  const stated = new Set<string>();
  recordDates(prompt, stated);
  const calendarTopic = requested.has("calendar") && !dateHint && !stated.size &&
    !calendarSource.test(prompt) && namedRecord.test(prompt);
  if (calendarTopic) requested.delete("calendar");
  const empty = new Set<string>();
  if (!intent.publicSources && (referencesFile(prompt) || namedRecord.test(prompt))) requested.add("files");
  const coordinates = /\b(?:sheets?|spreadsheets?|cells?|worksheet)\b|\u5355\u5143\u683c|\u8868\u683c|\u5de5\u4f5c\u8868|\u8868\u4e2d|\u8868\u91cc|\u8868\u7684|\u6570\u503c/iu.test(prompt) && !intent.publicSources && admitted.has("office_sheet_read")
    ? prompt.match(/\b[A-Z]{1,3}[1-9]\d{0,5}\b/g) : undefined;
  const cell = coordinates?.length === 1 ? coordinates[0] : undefined;
  if (cell) requested.add("files");
  const links = joins(requested, options);
  const facts = bindings();
  let link: typeof links[number] | undefined;
  let retriedLink = false;
  const mayJoin = () => !!link || requested.size === 2 && (links.length > 0 || classify || !!replay);
  const callKey = (name: string, input: Record<string, unknown>) =>
    name + JSON.stringify(Object.keys(input).sort().map(k => [k, input[k]]));
  // A related file is still read through Pi. Issue it alongside the new
  // selection so that the prior result cannot preempt tool discovery.
  const repeat = intent.related && prior && !intent.publicSources && readers.has(prior.name) && admitted.has(prior.name) ? prior : undefined;
  let repeated = !repeat;
  function confirmRead(name: string, input: unknown) {
    if (repeat && name === repeat.name && record(input) && input.id === repeat.input.id &&
        Object.entries(repeat.input).every(([key, value]) => JSON.stringify(value) === JSON.stringify(input[key]))) repeated = true;
  }
  let review: ReturnType<typeof reviewCalculation>;
  let calculation: { text: string; result: number; column?: string; supplied?: number[]; subtotals?: number[] } | undefined;
  const durations: (number | undefined)[] = [];
  const starts: string[] = [];
  const sentTimes = new Set<string>();
  // A projection describes the output, never an extra source requirement.
  // Keep the general directory small and offer only operations compatible
  // with the required sources and the caller's actual readers.
  type Deliverable = "answer" | "draft" | "identifier" | "verbatim" | "reconcile" | "intersection";
  let deliverable: Deliverable = "answer";
  const deliverables: Deliverable[] = ["answer", "draft", "identifier"];
  let description = "Choose draft if asked to compose an unsent text, identifier for a single code without commentary, otherwise answer.";
  const available = [...requested].every(source => options.includes(source));
  if (available && requested.size === 1 && requested.has("calendar")) {
    deliverables.push("intersection");
    description += " Use intersection to check whether two calendar bookings overlap.";
  } else if (available && requested.size === 1 && requested.has("files") && admitted.has("office_sheet_read") && !cell) {
    deliverables.push("reconcile");
    description += " Use reconcile for row-by-row differences between two columns.";
  } else if (available && requested.size === 2 && !requested.has("calendar") && (!requested.has("files") || admitted.has("office_doc_read"))) {
    deliverables.push("verbatim");
    description += " Use verbatim only to quote two passages without interpretation.";
  }
  // Ask the planner to account for record mentions that do not map to
  // a known file type. It may add read requirements but cannot remove any
  // or create new reference edges between sources.
  const classify = !replay && !intent.publicSources && !requested.has("files") && options.includes("files") &&
    (requested.has("mail") || requested.has("chat")) && requested.size === 1;
  const plan: ToolDefinition = {
    name: "search_workspace_sources",
    description: (requested.size ? "Requested sources: " + [...requested].join(", ") + ". " : "") +
      (replay ? "Follow-up. Re-read the preceding " + replay.source + " using a short literal name from the preceding USER question as query. Select files too if another record is needed. The server can bind a unique code to that search. " : "") +
      (cell ? "Locate the named spreadsheet in Drive even when closed. You can request the cell directly by address. " : "") +
      "Search accessible workspace records by one distinctive original project or client name. Select all relevant sources together. Files includes reading the matching documents and spreadsheets. For calendar include the local date if provided, otherwise select the record containing it too. Mail searches the personal inbox. Use a short fallback term if the first phrase is too specific.",
    input: { type: "object", additionalProperties: false, required: ["query", "sources", "deliverable", ...(classify ? ["documents"] : [])], properties: {
      ...(classify && { documents: { type: "array", maxItems: 4, items: { type: "string", maxLength: 96 },
        description: "Verbatim phrases from the user naming independent documents needed in addition to messages. Empty if all evidence is in the messages." } }),
      deliverable: { type: "string", enum: deliverables, description },
      query: { type: "string", minLength: 1, maxLength: 200 },
      fallback: { type: "string", minLength: 1, maxLength: 200 },
      sources: { type: "array", uniqueItems: true, minItems: 1, maxItems: options.length, items: { type: "string", enum: options } },
      ...(cell && { cell: { type: "string", enum: [cell] } }),
      ...(links.length && { reference: { type: "string", enum: links.map(pair => pair.id),
        description: "Only if one requested record supplies a unique reference code needed to search the other. Otherwise omit." } }),
      date: { type: "string", description: "YYYY-MM-DD of the event" },
    } },
  };
  // On a prose-only stop, ask for one typed decision, including abstention.
  // No free-form completion can be parsed as a call or supply a capability id.
  const choices = options.filter(s => requested.size ? requested.has(s) : s !== "calendar");
  const discovery = choices.length && !intent.publicSources && !cell && !choices.includes("calendar") ? {
    type: "object", additionalProperties: false, required: ["source", "query"],
    properties: { source: { type: "string", enum: ["none", ...choices] }, query: { type: "string", maxLength: 200 } },
  } : undefined;
  function selection(value: unknown) {
    if (!discovery || !record(value) || Object.keys(value).length !== 2 || typeof value.query !== "string" ||
        !choices.some(s => s === value.source)) return;
    const query = value.query.trim();
    if (!query || query.length > 200) return;
    const term = query.toLowerCase();
    if (intent.subject && term.includes(intent.subject.toLowerCase())) return { query: intent.subject, sources: [value.source] };
    if (!prompt.toLowerCase().includes(term) && !literalTerms(query, prompt)) return;
    return { query, sources: [value.source] };
  }
  const dependent = () => requested.has("calendar") && requested.size > 1 && !dateHint && !stated.size && options.includes("calendar");
  let reference: string | undefined;
  let waiting = false;
  let slot: { startDate: string; endDate: string; minutes?: number; date: string; point: string; start: string; end: string; zone: string; sameStart: boolean; withinSlot: boolean } | undefined;
  let interval: number | undefined;
  let calendarDate: string | undefined;
  let calendarSubject = "";
  let comparison: ReturnType<typeof intersection>;
  let rendered: string | undefined;
  let differences: ReturnType<typeof reconcile>;
  let relation: ReturnType<typeof comparisonProjection>;
  let recovery: { target: "mail" | "chat"; projection: ReturnType<typeof missingProjection> } | undefined;
  let partialAnswer: string | undefined;
  let attemptedRecovery = false;
  let failedRead = false;
  let ambiguousFiles = false;
  const originals = new Set<string>();
  let boundValue: string | undefined;
  let boundRow = false;
  let resolved: string | undefined;
  let occurrences = 0;
  const pages = new Map<string, string>();
  let partial = false;
  const queue: Call[] = [];
  const seen = new Set<string>();
  const attempted = new Set<string>();
  const hits = new Set<string>();
  const terms = new Map<string, string>();
  const opened = new Set<string>();
  const titles = new Map<string, string>();
  const evidence: string[] = [];
  const references = new Map<string, string>();
  const documents = new Map<string, string>();
  let continuation: { name: string; source: string; read: () => Promise<string[]> } | undefined;
  const tables: ReturnType<typeof tableFacts>[] = [];
  let range: string | undefined;
  let retries = 0;
  let planned = false;
  let observed = false;
  const search = (s: Source, query: string, date?: string): Call => {
    const name = operations[s];
    if (s === "mail") return { name, input: { text: query, folder: "all" } };
    if (s === "calendar") {
      if (!calendarDay(date)) throw new Error("Choose a calendar date.");
      calendarDate = date;
      calendarSubject = query;
      const day = Date.parse(date);
      // Cover the same local day across all UTC offsets. The person may name a different zone than their calendar.
      return { name, input: { from: new Date(day - 14 * 3600000).toISOString(), to: new Date(day + 36 * 3600000).toISOString(), timeZone: "UTC" } };
    }
    return { name, input: { query } };
  };
  const complete = () => {
    if (intent.publicSources) return hits.has("web");
    if (partial || pages.size || link || !repeated) return false;
    if (deliverable === "intersection" && (!comparison || hits.size !== 1 || failedRead)) return false;
    if (boundValue && !boundRow) return false;
    if (!evidence.length || (intent.refresh && !hits.has("files"))) return false;
    return [...requested].every(source => hits.has(source));
  };
  function expand(input: unknown) {
    if (!record(input) || typeof input.query !== "string" || !input.query.trim() || input.query.length > 200 ||
      !Array.isArray(input.sources) || !input.sources.length || input.sources.length > options.length ||
      input.sources.some(s => !options.includes(s)) || new Set(input.sources).size !== input.sources.length) {
      throw new Error("Invalid workspace search selection.");
    }
    if (input.cell !== undefined && (!cell || input.cell !== cell)) throw new Error("Invalid spreadsheet coordinate.");
    if (cell && input.cell === cell) range = cell + ":" + cell;
    if (classify && Array.isArray(input.documents) && input.documents.length <= 4 &&
        input.documents.some(span => typeof span === "string" && span.trim().length >= 2 && span.length <= 96 && prompt.includes(span))) {
      requested.add("files");
    }
    if (!planned) deliverable = deliverables.find(d => d === input.deliverable) ?? "answer";
    planned = true;
    const query = input.query.trim();
    if (replay && (observed || input.sources.some(s => s !== replay.source && s !== "files") || !options.includes(replay.source) || query.length < 2 ||
        !replay.request.toLowerCase().includes(query.toLowerCase()))) throw new Error("Invalid prior search scope.");
    const fallback = typeof input.fallback === "string" ? input.fallback.trim() : "";
    // A partial plan cannot remove one side of a comparison explicitly requested by the person.
    const selection = new Set<Source>(input.sources);
    if (calendarTopic && selection.has("calendar")) requested.add("calendar");
    for (const source of requested) if (options.includes(source) && !hits.has(source)) selection.add(source);
    if (replay && selection.has("files") && !observed) {
      requested.add("files");
      link = { from: replay.source, to: "files", id: replay.source + "->files" };
      selection.delete("files");
      retriedLink = true;
    }
    if (selection.has("calendar") && stated.size > 1) throw new Error("Choose one event date.");
    if (input.reference !== undefined) {
      const chosen = links.find(pair => pair.id === input.reference);
      if (!chosen || link || observed || !selection.has(chosen.from) || !selection.delete(chosen.to)) {
        throw new Error("Invalid internal reference.");
      }
      link = chosen;
      retriedLink = true;
    }
    const date = [...stated][0] ?? dateHint ?? (typeof input.date === "string" ? input.date.trim() : undefined);
    if (dependent() && selection.delete("calendar")) {
      waiting = !hits.has("calendar");
      if (!selection.size) throw new Error("Choose a record with an unambiguous event date.");
    } else if (!date && selection.size > 1) selection.delete("calendar");
    const calls = [...selection].map(s => {
      const subject = s === "mail" || s === "chat" ? intent.subject : undefined;
      // A title can include a module or project suffix that is absent from the other source.
      const topic = subject && (shorterQuery(subject) ?? subject);
      const literal = fallback.length >= 2 && fallback !== query && prompt.includes(fallback) ? fallback : undefined;
      const retry = replay ? undefined : topic && topic !== query ? topic : shorterQuery(query) ?? literal;
      if (retry && retry !== query && retry.length <= 200 && s !== "calendar") terms.set(operations[s], retry);
      return search(s, query, date);
    });
    if (repeat && !opened.has(repeat.input.id)) calls.push(repeat);
    return calls;
  }
  function take() {
    // A partial or conflicting result must not generate a dependent call.
    if (partial) return [];
    if (failedRead) return queue.splice(0);
    if (!queue.length && !pages.size && link && hits.has(link.from)) {
      const term = facts.identifier(link.from);
      if (term) {
        queue.push(search(link.to, term));
        link = undefined;
      }
    }
    // On a literal miss both sides must already have been requested.
    // Reuse the same unique-body rule as an explicit dependency, at most
    // once. Never infer a join through metadata or across a partial page.
    if (!link && !queue.length && !pages.size && !retriedLink && requested.size === 2) {
      const pair = links.find(p => hits.has(p.from) && empty.has(p.to) && !hits.has(p.to));
      const term = pair && facts.identifier(pair.from);
      if (pair && term) {
        retriedLink = true;
        const next = search(pair.to, term);
        if (!seen.has(callKey(next.name, next.input))) queue.push(next);
      }
    }
    const date = facts.day();
    if (!queue.length && !pages.size && waiting && calendarDay(date) &&
        [...requested].every(s => s === "calendar" || hits.has(s))) {
      waiting = false;
      reference = facts.instant();
      queue.push(search("calendar", "", date));
    }
    return queue.splice(0);
  }
  function observeSheet(result: unknown) {
    if (record(result) && !result.note && !incompleteEvidence(result) && Array.isArray(result.values)) {
      tables.push(tableFacts(result.values, prompt));
    }
  }
  // A malformed or split row could hide a second, conflicting value.
  function decodePage(items: string[]) {
    const rows: Record<string, unknown>[] = [];
    for (const item of items) {
      let row: unknown;
      try { row = JSON.parse(item); } catch { partial = true; return []; }
      if (!record(row) || rejectedRow(row)) { partial = true; return []; }
      rows.push(row);
    }
    return rows;
  }
  // The reference identifies one record, not the whole search page.
  // Reject competing hits instead of pooling their fields as evidence.
  function acceptsBinding(name: string, rows: unknown[]) {
    if (!boundValue) return true;
    const [row] = rows;
    const text = record(row) && (name === operations.mail ? row.preview : name === operations.chat ? row.text : undefined);
    if (boundRow || rows.length !== 1 || typeof text !== "string" || !wholeTerm(text, boundValue)) {
      partial = true;
      return false;
    }
    boundRow = true;
    return true;
  }
  function mailEvidence(rows: unknown[]) {
    // Only transport instants may be quoted as such. Neither the raw
    // epoch nor the envelope counters are evidence of business quantities.
    for (const row of rows) {
      if (!record(row)) continue;
      for (const at of [record(row.sent) && row.sent.at, row.receivedAt]) {
        if (typeof at !== "number" || !Number.isSafeInteger(at)) continue;
        const sent = new Date(at);
        if (Number.isFinite(sent.getTime())) sentTimes.add(sent.toISOString());
      }
      for (const value of [row.subject, row.preview]) if (typeof value === "string" && value.trim()) evidence.push(value);
    }
  }
  function observe(name: string, text: string, input?: unknown) {
    observed = true;
    let result: unknown;
    try { result = JSON.parse(text); } catch { result = text; }
    if (!result) { failedRead = true; return; }
    if (providers.includes(name)) {
      if (record(result) && (result.error || result.failed || result.isError || result.injectionFlagged || result.requiresDetailReview)) return;
      // The server pages independently wrapped search records. A fragment of
      // a record cannot support a claim, even when it contains a valid link.
      const parts = record(result) && result.read === "read_workspace_context" && Array.isArray(result.items)
        ? result.items.flatMap(item => {
          try { return [JSON.parse(item)]; } catch { return []; }
        }) : [result];
      for (const part of parts) {
        for (const item of publicResult(part)?.data ?? []) {
          if (!evidenceLinks({ outsideOrg: true, data: item.url }).includes(item.url)) continue;
          const page = JSON.stringify(item);
          documents.set(item.url, page);
          hits.add("web");
          evidence.push(page);
        }
      }
      return;
    }
    const paged = record(result) && result.read === "read_workspace_context";
    if (paged && rejectedLookup(name, result, true)) { partial = true; return; }
    if ((name === operations.mail || name === operations.chat || waiting || mayJoin()) && record(result) && result.read === "read_workspace_context" && typeof result.source === "string" && result.next !== undefined) {
      pages.set(result.source, name);
    }
    if (record(result) && result.read === "read_workspace_context" && Array.isArray(result.items) && Object.hasOwn(collection, name)) {
      const rows = decodePage(result.items);
      if (!rows.length) return;
      result = { [collection[name]]: rows };
    }
    if (record(result) && Array.isArray(result.items) && readers.has(name) && result.read === "read_workspace_context") {
      if (result.items.length) {
        // Split document text can divide a date, identifier or quantity.
        const split = name === "office_doc_read" && (result.next !== undefined || result.items.length !== 1);
        if (split && (waiting || mayJoin())) partial = true;
        if (!split && !partial) facts.collect(name, result.items);
        if (!split) confirmRead(name, input);
        hits.add("files");
        evidence.push(...result.items.map(String));
      }
      return;
    }
    if (rejectedRow(result)) { failedRead = true; return; }
    if (name === operations.files && record(result) && Array.isArray(result.files)) {
      if (result.files.length > 1) ambiguousFiles = true;
      if (planned) {
        for (const file of result.files) {
          if (!record(file) || typeof file.id !== "string" || opened.has(file.id) || opened.size >= 4) continue;
          const reader = fileReader(file.kind);
          if (!reader || !admitted.has(reader)) continue;
          opened.add(file.id);
          if (typeof file.name === "string") titles.set(file.id, file.name);
          const match = active?.name === reader && active.input.id === file.id;
          queue.push(match ? active : { name: reader, input: { id: file.id, ...(reader === "office_sheet_read" && range && { range }) } });
        }
      }
      if (result.files.length) return;
      empty.add("files");
    } else if (readers.has(name) && (typeof result === "string" && result.trim() || record(result) && Array.isArray(result.values) && result.values.length)) {
      confirmRead(name, input);
      hits.add("files");
      const title = record(input) && typeof input.id === "string" ? titles.get(input.id) : undefined;
      if (title) evidence.push(title);
      if (name === "office_doc_read" && typeof result === "string") originals.add(result);
      facts.collect(name, [result]);
      if (name === "office_sheet_read") observeSheet(result);
      evidence.push(typeof result === "string" ? result : JSON.stringify(result.values, null, 1));
      return;
    } else {
      const source = options.find(s => operations[s] === name);
      if (!source || source === "files" || !record(result)) { failedRead = true; return; }
      const rows = result[collection[name]];
      if (!Array.isArray(rows)) { failedRead = true; return; }
      if (!rows.length) empty.add(source);
      if (rows.some(rejectedRow)) { partial = true; return; }
      if (rows.length) {
        if (!acceptsBinding(name, rows)) return;
        if (source === "calendar" && reference) {
          // When the two predicates disagree, a single yes/no can misrepresent
          // either of them. Never choose between multiple events on the user's behalf.
          occurrences += rows.length;
          const event = rows[0];
          slot = undefined;
          if (!paged && occurrences === 1 && record(event) && record(event.time) && record(event.localClockComparison)) {
            const { start, end, timeZone } = event.time;
            const comparison = event.localClockComparison;
            if (comparison.reference === reference && typeof comparison.sameStart === "boolean" && typeof comparison.withinSlot === "boolean" &&
                typeof start === "string" && typeof end === "string" && typeof timeZone === "string") {
              slot = {
                date: reference.slice(0, 10), zone: timeZone,
                startDate: start.slice(0, 10), endDate: end.slice(0, 10),
                minutes: typeof comparison.minutesToEnd === "number" && Number.isSafeInteger(comparison.minutesToEnd) ? comparison.minutesToEnd : undefined,
                point: reference.slice(11, 16), start: start.slice(11, 16), end: end.slice(11, 16),
                sameStart: comparison.sameStart, withinSlot: comparison.withinSlot,
              };
            }
          }
        }
        if (source === "calendar") {
          comparison = !paged && !durations.length && !reference && requested.size === 1
            ? intersection(rows, calendarDate, prompt, calendarSubject, deliverable === "intersection") : undefined;
          for (const event of rows) {
            // Calendar adapters render the same instant in multiple zones.
            // Verify elapsed time from absolute endpoints, never their clock labels.
            const instant = (s: unknown) => typeof s === "string" && /^\d{4}-\d\d-\d\dT.*Z$/.test(s) ? Date.parse(s) : NaN;
            const minutes = record(event) ? (instant(event.end) - instant(event.start)) / 60000 : NaN;
            const valid = record(event) && minutes >= 0 && minutes === event.durationMinutes;
            durations.push(valid ? minutes : undefined);
            if (valid && !paged && typeof event.start === "string") starts.push(event.start);
          }
        }
        facts.collect(name, rows);
        hits.add(source);
        if (source === "mail") mailEvidence(rows);
        else evidence.push(JSON.stringify(rows, null, 1));
        return;
      }
    }
    const retry = terms.get(name);
    const source = options.find(s => operations[s] === name);
    if (retry && source && seen.has(callKey(name, search(source, retry).input))) {
      terms.delete(name);
      return;
    }
    if (retry && source) {
      terms.delete(name);
      queue.push(search(source, retry));
    }
  }
  return {
    failed: () => { failedRead = true; partial = true; },
    // An empty search is different from a failed, incomplete or unread
    // source. Only the former permits a separately verified excerpt.
    recovery() {
      if (attemptedRecovery || failedRead || ambiguousFiles || !requested.has("files") || requested.size !== 2 || replay || repeat || intent.publicSources || !planned || partial || pages.size ||
          queue.length || link || originals.size !== 1 || opened.size !== 1 || hits.size !== 1 || !hits.has("files")) return;
      const [source] = intent.sources;
      if (intent.sources.length !== 1 || source !== "mail" && source !== "chat" || !empty.has(source) || !options.includes(source)) return;
      attemptedRecovery = true;
      recovery = { target: source, projection: missingProjection(prompt, [...originals][0]) };
      return recovery.projection.schema;
    },
    recover(output: unknown, t: Awaited<ReturnType<typeof copilotMessages>>) {
      const candidate = recovery;
      recovery = undefined;
      if (!candidate || failedRead || partial || pages.size) return;
      const term = candidate.projection.term(output);
      if (term) {
        const next = search(candidate.target, term);
        if (!seen.has(callKey(next.name, next.input))) {
          boundValue = term;
          return next;
        }
      }
      const excerpt = candidate.projection.excerpt(output, t);
      if (excerpt && supportedClaims(excerpt, prompt, [...originals], false)) partialAnswer = excerpt;
    },
    requiresPages: (name: string) => name === operations.mail || name === operations.chat || (waiting || mayJoin()) && name === "office_doc_read",
    plan: options.length && !intent.publicSources ? plan : undefined, providers, expand, observe, observeSheet,
    take, selection, discovery, subject: previous ? intent.subject : undefined,
    referenceTime: () => reference,
    reuseCalendar: requested.size === 1 && requested.has("calendar") && !stated.size && !dateHint,
    complete,
    noMatches: () => !intent.publicSources && !evidence.length && (empty.size > 0 || !planned && !observed),
    observePage(items: string[], source = "", last = true) {
      const name = pages.get(source);
      if (last) pages.delete(source);
      if (name && name !== "office_doc_read") {
        const rows = decodePage(items);
        if (partial || !acceptsBinding(name, rows)) return false;
        facts.collect(name, rows);
        if (name === operations.mail) {
          mailEvidence(rows);
          return true;
        }
      }
      evidence.push(...items);
      return true;
    },
    prior: !repeat && !intent.publicSources && prior && readers.has(prior.name) && admitted.has(prior.name) ? prior : undefined,
    has: (name: string) => admitted.has(name) && (readers.has(name) || options.some(key => operations[key] === name)),
    untried: (name: string) => providers.includes(name) && !attempted.has(name),
    alternative: (name: string) => !pinned.length && providers.includes(name) && providers.some(other => other !== name && !attempted.has(other)),
    retry: () => !complete() && retries++ === 0,
    missing: () => [...requested].filter(s => !hits.has(s)),
    allow(name: string, input: Record<string, unknown>) {
      const key = callKey(name, input);
      if (seen.has(key)) return false;
      if (intent.publicSources && !providers.includes(name)) return false;
      if (readers.has(name) && typeof input.id === "string") opened.add(input.id);
      if (intent.publicSources) attempted.add(name);
      seen.add(key);
      return true;
    },
    calculationSchema(draft: string) {
      if (intent.publicSources || slot || comparison || !complete() || pages.size) return;
      review = reviewCalculation(draft, facts.bodies, prompt, tables);
      return review?.schema;
    },
    calculationInstruction: () => review?.instruction,
    needsLedger: () => tables.some(table => table.deductions.length),
    offerPage(name: string, source: string, read: () => Promise<string[]>) {
      if (providers.includes(name)) continuation = { name, source, read };
    },
    // The correction pass gets at most one additional budgeted page from an
    // existing, successful search. No new query and no new external action.
    async reviewPage(messages: Message[]) {
      const cursor = continuation;
      continuation = undefined;
      if (!cursor || !intent.publicSources || !complete()) return;
      for (const message of messages) {
        if (message.role !== "tool") continue;
        for (const part of message.content) {
          if (part.type !== "tool-result" || part.error || part.name !== cursor.name || typeof part.output !== "string") continue;
          let first: unknown;
          try { first = JSON.parse(part.output); } catch { continue; }
          if (!record(first) || first.source !== cursor.source || !Array.isArray(first.items)) continue;
          const known = new Set(documents.keys());
          const items = (await cursor.read()).filter(text => {
            // Oversized records split by the pager cannot supply evidence.
            try {
              const rows = publicResult(JSON.parse(text))?.data;
              if (rows?.length !== 1 || known.has(rows[0].url)) return false;
              known.add(rows[0].url);
              return true;
            } catch { return false; }
          });
          if (!items.length) return;
          const page = { ...part, output: JSON.stringify({ read: "read_workspace_context", items }) };
          observe(part.name, page.output);
          const schema = this.responseSchema([{ role: "tool", content: [page] }]);
          part.output = JSON.stringify({ ...first, items: [...first.items, ...JSON.parse(page.output).items], next: undefined });
          return schema;
        }
      }
    },
    responseSchema(messages: Message[]) {
      if (!complete()) return;
      if (deliverable === "reconcile" && !failedRead && !intent.publicSources && !pages.size && hits.size === 1 &&
          tables.length === 1 && tables[0].selected && opened.size === 1 && !ambiguousFiles && !facts.bodies.length) {
        differences = reconcile(tables[0].selected);
        if (differences) return differences.schema;
      }
      if (deliverable === "verbatim" && !failedRead && !intent.publicSources && !pages.size && !slot && !comparison && !tables.length) {
        relation = comparisonProjection(facts.bodies);
        if (relation) return relation.schema;
      }
      if (comparison && !failedRead && hits.size === 1 && !pages.size) return comparison.schema;
      if (slot) return {
        type: "object", additionalProperties: false, required: ["scope", "sameStart", "withinSlot", "answer"],
        properties: {
          scope: { type: "string", enum: ["localComparison", "other"],
            description: "Use localComparison to compare the source time with the calendar start and interval on the same clock. Use other for unrelated questions, conversions or different zones." },
          sameStart: { type: "boolean", description: "Do the displayed local readings have the same start?" },
          withinSlot: { type: "boolean", description: "Does the displayed point fall in the half-open slot?" },
          answer: { type: "string", description: "Empty for localComparison. Otherwise answer the question using the evidence." },
        },
      };
      if (!intent.publicSources) {
        if (deliverable !== "draft" && deliverable !== "identifier") return;
        return {
          type: "object", additionalProperties: false, required: [deliverable],
          properties: { [deliverable]: { type: "string", description: deliverable === "draft"
            ? "Only the finished text addressed to the intended recipient. No status report. Nothing has been sent."
            : "Just the requested identifier copied verbatim from a record, or empty if uncertain." } },
        };
      }
      // Only successful, visible public records can supply a citation ID.
      const links = new Set(evidenceLinks({ outsideOrg: true, data: evidence }));
      for (const message of messages) {
        if (message.role !== "tool") continue;
        for (const part of message.content) {
          if (part.type !== "tool-result" || part.error || !providers.includes(part.name) || typeof part.output !== "string") continue;
          part.output = part.output.replace(/\[\[S\d+\]\]/g, "").replace(/https?:\/\/[^\s<>"\x60\\()[\]]+/giu, link => {
            if (!links.has(link) || link.length > 320 || !documents.has(link)) return link;
            let id = references.get(link);
            if (!id) {
              if (references.size >= 16) return link;
              id = "[[S" + (references.size + 1) + "]]";
              references.set(link, id);
            }
            return id + " (" + sourceLabel(link) + ")";
          });
        }
      }
      if (references.size) return {
        type: "object", additionalProperties: false, required: ["answer", "sources"],
        properties: {
          answer: { type: "string", description: "Answer only. No URLs or citation labels." },
          sources: { type: "array", description: "Select the smallest set of primary sources supporting the answer. Omit duplicates and tangential records.", items: { type: "string", enum: [...references.values()] } },
        },
      };
    },
    resolve(answer: string, output?: unknown, t?: Awaited<ReturnType<typeof copilotMessages>>) {
      rendered = undefined;
      if (partialAnswer) return partialAnswer;
      if (differences && !review) {
        rendered = t && differences.render(output, t);
        return rendered ?? "";
      }
      if (relation && !review) {
        const result = t && relation.render(output, t);
        if (result && supportedClaims(result, prompt, evidence, false)) rendered = result;
        return rendered ?? "";
      }
      if (comparison && hits.size === 1 && !pages.size && complete()) {
        if (t) rendered = comparison.render(output, t);
        return rendered ?? "";
      }
      if (slot) {
        resolved = undefined;
        interval = undefined;
        if (!record(output) || output.sameStart !== slot.sameStart || output.withinSlot !== slot.withinSlot) return "";
        // The model selects the scope. Render both predicates from the verified
        // clocks so that generated prose cannot contradict the comparison.
        if (output.scope === "localComparison" && t) {
          const { startDate, endDate, minutes } = slot;
          if (slot.withinSlot) interval = minutes;
          resolved = slot.withinSlot && minutes !== undefined ? t("copilot.lookup.interval", {
            startDate, endDate, minutes, date: slot.date, point: slot.point, start: slot.start, end: slot.end, zone: slot.zone,
            same: String(slot.sameStart),
          }) : t("copilot.lookup.clockComparison", {
            date: slot.date, point: slot.point, zone: slot.zone,
            start: startDate === slot.date ? slot.start : startDate + " " + slot.start,
            end: endDate === slot.date ? slot.end : endDate + " " + slot.end,
            same: String(slot.sameStart), inside: String(slot.withinSlot),
          });
        } else if (output.scope === "other" && typeof output.answer === "string") {
          // A different question may need a conversion or a location. A prose
          // restatement of the same pair must go through the typed comparison.
          if (output.answer.includes(slot.point) && output.answer.includes(slot.start)) return "";
          resolved = output.answer.trim();
        }
        return resolved ?? "";
      }
      if (review) {
        calculation = review.resolve(output);
        return calculation?.text ?? "";
      }
      if (!intent.publicSources) {
        if (deliverable !== "draft" && deliverable !== "identifier" || !complete()) return answer;
        const field = record(output) && output[deliverable];
        if (typeof field !== "string") return "";
        const value = field.trim();
        if (deliverable === "identifier") {
          const found = facts.bodies.some(body => body.split(/[^\p{L}\p{N}._/-]+/u).some(token => token.replace(/\.$/u, "") === value));
          if (!found || !/^[\p{L}\p{N}._/-]{1,96}$/u.test(value)) return "";
        }
        return value;
      }
      if (!references.size) return "";
      if (!record(output) || typeof output.answer !== "string" || !output.answer.trim() ||
          !Array.isArray(output.sources) || !output.sources.length || output.sources.length > references.size) return "";
      const urls = new Map([...references].map(([url, id]) => [id, url]));
      const cited = new Set<string>();
      for (const id of output.sources) {
        const url = urls.get(id);
        if (!url || cited.has(url)) return "";
        cited.add(url);
      }
      // Drop only a redundant, standalone echo of a selected exact URL.
      // The server still supplies the citation. Embedded or edited links fail.
      const text = output.answer.split(/\r?\n/u).filter(line => !cited.has(line.trim())).join("\n").trim();
      if (!text) return "";
      if (/https?:\/\/|\[\[S/i.test(text)) return "";
      const full = bindLabels(text, references, cited);
      if (!supportedClaims(full, prompt, [...cited].map(url => documents.get(url)!), true)) return "";
      return full;
    },
    needsClockMessage: () => !!slot || !!comparison || !!differences || !!relation || !!recovery,
    verify(answer: string) {
      if (partialAnswer) return answer === partialAnswer && !failedRead && !partial && !pages.size;
      if (rendered) return answer === rendered && complete() && !failedRead && !pages.size;
      if (!answer.trim() || slot && answer !== resolved) return false;
      if (intent.publicSources && /\[\[S/i.test(answer)) return false;
      if (review && calculation?.text !== answer) return false;
      const compare = previous && intent.refresh && /compare|difference|change|\u6bd4|\u53d8\u52a8|\u53d8\u5316|\u5dee/iu.test(prompt);
      const result = calculation?.result ?? (compare ? historicalDifference(answer, previous, evidence) : undefined);
      return complete() && supportedClaims(answer, prompt, compare ? [...evidence, previous] : evidence, intent.publicSources, tables, {
        sentTimes, bodies: facts.bodies, titles: [...titles.values()], result, column: calculation?.column, supplied: calculation?.supplied, subtotals: calculation?.subtotals,
        // An event length is not proof of a cross-source start difference.
        calendar: durations.length > 0,
        duration: interval ?? (durations.length === 1 && hits.size === 1 && !facts.bodies.length ? durations[0] : undefined),
        gap: starts.length === durations.length && !pages.size ? startDifference(answer, starts, facts.bodies) : undefined,
      });
    },
  };
}
