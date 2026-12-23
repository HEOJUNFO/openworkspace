import { words } from "@open-workspace/server-core/agent-access";
import { sourceQuotes } from "./project-excerpts.ts";
import type { copilotMessages } from "./run-messages.ts";

type Messages = Awaited<ReturnType<typeof copilotMessages>>;
type Source = Record<string, unknown>;
type Input = { source: string; quote: string; role: string };

export type ProjectDecision = {
  mode: "none" | "all" | "any" | "missing";
  verdict: "none" | "ready" | "hold" | "unknown";
  checks: { condition: string; satisfiedBy: string }[];
  next: string;
};

export const decisionSchema = {
  type: "object", additionalProperties: false, required: ["mode", "verdict", "checks", "next"],
  properties: {
    mode: { type: "string", enum: ["none", "all", "any", "missing"] },
    checks: { type: "array", items: {
      type: "object", additionalProperties: false, required: ["condition", "satisfiedBy"],
      properties: {
        condition: { type: "string", description: "A literal phrase from the rule naming one applicable prerequisite." },
        satisfiedBy: { type: "string", description: "Source tag of the separate verified result, empty if pending or unknown." },
      },
    } },
    verdict: { type: "string", enum: ["none", "ready", "hold", "unknown"] },
    next: { type: "string", description: "First missing action or information to obtain, in the requested language." },
  },
};

export const decisionInstruction = [
  "For action decisions use mode all or any according to the applicable rule. List each required condition in order as a short verbatim phrase in a requirement input. For satisfiedBy give only the S# tag of an actual or evidence input quoting the observed result or of a matching live record. Leave it empty for pending or unknown conditions. A rule or plan cannot prove fulfillment.",
  "Use verdict ready only if the checks establish readiness, otherwise hold. For missing information use mode missing and verdict unknown. Use none for both when explaining a rule, extracting facts or doing calculations. A decision checks an actual object against a rule.",
  "In answer give the direct conclusion, decisive reason and requested facts in one short sentence. In next give a single instruction to resolve the first gap, empty if none. Never assign the date of a planned step to its outcome. Avoid hypothetical outcomes, repetition, system field names and new requirements.",
].join(" ");

function liveRecord(source: Source) {
  if (typeof source.recordedComplete === "boolean") return { met: source.recordedComplete, kind: "task" };
  if (typeof source.recordedApproved === "boolean") return { met: source.recordedApproved, kind: "approval" };
}

const compact = (text: string) => text.replace(/\s+/gu, "");
const matches = (text: string, value: string) => !!value.trim() && compact(text).includes(compact(value));
const withoutTags = (text: string) => text.replace(/\[\s*S\d+\s*\]/gu, "").replace(/ +(?!\[)(\p{P})/gu, "$1").trim();

function overlaps(text: string, evidence: string) {
  const terms = words(evidence);
  return [...words(text)].some(word => terms.has(word));
}

function grounded(text: string, evidence: string) {
  if (!text || /[{}<>]|:\/\//u.test(text)) return false;
  const numbers = new Set(evidence.match(/\d+(?:\.\d+)?/gu));
  return (withoutTags(text).match(/\d+(?:\.\d+)?/gu) ?? []).every(value => numbers.has(value));
}

/** Reconcile the proposed decision with the caller's authorized records.
 * This is a read-only answer, never permission to take the suggested action. */
export function projectAction(decision: ProjectDecision | undefined, answer: string, context: {
  inputs: Input[];
  sources: Record<string, Source>;
  question: string;
  messages: Messages;
  projects: string[][];
  retry?: (reason: string) => void;
  future: (quote: string) => boolean;
  calculation: boolean;
}) {
  const { inputs, sources, question, messages, projects, retry, future, calculation } = context;
  if (!inputs.length) return;
  const tags = new Set(inputs.map(input => input.source));
  const cite = (text: string) => {
    const missing = [...tags].map(tag => "[" + tag + "]").filter(label => !text.includes(label));
    return missing.length ? text.trim() + " " + missing.join("") : text.trim();
  };
  const rules = inputs.filter(input => input.role === "requirement");
  const scopes = projects.filter(items => [...tags].every(tag => items.includes(tag)));
  if (projects.length && scopes.length !== 1) {
    if (decision && decision.verdict !== "none") return cite(messages("copilot.source.scope"));
    return;
  }
  const records = Object.entries(sources).flatMap(([tag, source]) => {
    const live = liveRecord(source);
    if (!live || (scopes.length && !scopes[0].includes(tag)) || typeof source.title !== "string" || !source.title.trim()) return [];
    const title = source.title;
    if (!rules.some(input => input.quote.includes(title)) && !(tags.has(tag) && question.includes(title))) return [];
    return [{ ...live, title, tag }];
  });
  for (const record of records) {
    tags.add(record.tag);
    if (records.some(other => other !== record && other.title === record.title)) return cite(messages("copilot.source.ambiguous"));
  }
  const open = records.find(record => !record.met);
  const blocked = () => open && cite(messages(open.kind === "task" ? "copilot.source.taskOpen" : "copilot.source.approvalOpen", { title: open.title }));
  if (!records.length && calculation) return;
  // A report without a rule can establish a current state. Do not turn
  // an ordinary status lookup into a missing authorization.
  if (!records.length && !rules.length && inputs.every(input => Array.isArray(sources[input.source].messages)) &&
    decision?.verdict === "ready" && decision.checks.every(check => tags.has(check.satisfiedBy))) return;
  if (!records.length && decision?.mode === "none" && (!rules.length || !decision.checks.length)) return;
  if (!decision || (decision.mode === "none" && decision.verdict === "none")) return blocked();
  if (open && decision.mode !== "any") return blocked();
  const evidence = [question, ...inputs.map(input => input.quote)].join("\n");
  // An inline source reference is not a measured quantity. Only restore
  // unbracketed tags already bound to these premises.
  const lead = answer.replace(/\[\s*(S\d+)\s*\]|\bS\d+\b/gu, (raw, label: string | undefined, offset: number) => {
    const tag = label ?? raw;
    if (!tags.has(tag)) return label ? "" : raw;
    if (label && !/^\p{L}/u.test(answer.slice(offset + raw.length))) return "";
    return "[" + tag + "]";
  }).replace(/ +(?!\[)(\p{P})/gu, "$1").trim();
  const respond = () => {
    // Explaining a policy alone should not start a request for personal data.
    if (rules.length === inputs.length) return cite(lead);
    if (decision.mode !== "missing" && !rules.length && !records.length &&
        !decision.checks.some(check => inputs.some(input => matches(input.quote, check.condition)))) return cite(lead);
    const next = withoutTags(decision.next);
    if (next.length > 160 || /[\r\n\[\]]/u.test(decision.next) || !grounded(next, evidence) || !overlaps(next, evidence)) return cite(lead);
    const seen = words(lead);
    const tokens = [...words(next)];
    if (lead.includes(next) || tokens.filter(word => seen.has(word)).length >= tokens.length * 0.8) return cite(lead);
    return cite(lead + "\n" + next);
  };
  if (decision.mode === "missing") {
    if (decision.verdict !== "unknown" || /[=≈]\s*\d/u.test(lead) || !grounded(lead, evidence)) {
      return cite(messages("copilot.source.gap"));
    }
    return respond();
  }
  // A date on a future step belongs to that step alone. Keep the original
  // wording when the only status is a schedule. Do not promise its outcome.
  const observed = inputs.filter(input => input.role === "actual" || input.role === "evidence");
  const scheduled = observed.filter(input => future(input.quote));
  if (!records.length && rules.length === 1 && observed.length === 1 && scheduled.length === 1 &&
      decision.mode === "all" && scheduled[0].quote.length <= 160 && rules[0].quote.length <= 160) {
    return cite(messages("copilot.source.scheduled", { plan: scheduled[0].quote, rule: rules[0].quote }));
  }
  const checks = decision.checks.map(({ condition, satisfiedBy }) => {
    const premise = rules.find(rule => matches(rule.quote, condition));
    if (!premise || condition.length > 140) return { met: false, condition: "" };
    const live = records.filter(record => condition.includes(record.title));
    if (live.length) return { met: live.every(record => record.met), condition };
    // A source tag alone is insufficient. Reuse a separately bound passage
    // that names the condition and is independent of the quoted rule.
    const met = observed.some(input => input.source === satisfiedBy && !scheduled.includes(input) &&
      !liveRecord(sources[input.source]) && !matches(premise.quote, input.quote) && overlaps(condition, input.quote));
    return { met, condition };
  });
  const ready = checks.length && (decision.mode === "any" ? checks.some(check => check.met) : checks.every(check => check.met));
  if (decision.verdict === "ready") {
    if (records.length === 1 && records[0].met && decision.checks.length === 1 && rules.length === 1) {
      const [record] = records;
      if (decision.checks[0].condition.includes(record.title) || decision.checks[0].satisfiedBy === record.tag) {
        return cite(messages(record.kind === "task" ? "copilot.source.taskDone" : "copilot.source.approved", { title: record.title }));
      }
    }
    if (ready && grounded(lead, evidence) && !/recordedComplete|recordedApproved/u.test(lead)) return cite(lead);
    const proofTags = [...new Set(observed.filter(input => !scheduled.includes(input)).map(input => input.source))];
    const guidance = proofTags.length ? "Possible result tags from the previous read: " + proofTags.join(", ") + "." : "";
    retry?.("The proposed positive decision lacks matching evidence. Copy each applicable condition literally from a requirement. " +
      "Do not list observations as conditions. Set satisfiedBy to the tag of a separate result input. " + guidance +
      " If a step lacks proof, state what is known and what must happen next.");
    if (rules.length === inputs.length) {
      // Retain adjacent qualifications from the same short paragraph.
      // Never extend into a different passage, message or hidden preview.
      const quoted = rules.map(rule => {
        const source = sources[rule.source];
        if (typeof source.excerpt !== "string") return rule.quote;
        const [preview] = sourceQuotes(source, words(question));
        if (!preview || preview.before || preview.after || /[\r\n]/u.test(preview.text)) return rule.quote;
        return preview.text;
      });
      return cite([...new Set(quoted)].map(text => "“" + text + "”").join("\n"));
    }
    if (decision.mode === "any") return cite(messages("copilot.source.alternative"));
    const first = checks.find(check => !check.met);
    if (first?.condition) return cite(messages("copilot.source.verify", { condition: first.condition }));
    return cite(messages("copilot.source.pending"));
  }
  if (decision.verdict === "hold" || decision.verdict === "unknown") {
    if (ready || !grounded(lead, evidence)) {
      retry?.("The decision conflicts with the proposed evidence. Keep only established facts in the answer. Leave satisfiedBy empty for every outstanding condition.");
      return cite(messages("copilot.source.pending"));
    }
    return respond();
  }
}
