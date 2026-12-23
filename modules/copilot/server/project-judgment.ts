import type { OntologyDescription } from "@open-workspace/core/knowledge";
import type { TimeFrame } from "@open-workspace/copilot-contracts";
import { daysBetween, type ITimeService } from "@open-workspace/intl/time";
import { readTimes } from "./time.ts";
import { decisionInstruction, decisionSchema, projectAction, type ProjectDecision } from "./project-actions.ts";
import { sum } from "./lookup-calculation.ts";
import type { copilotMessages } from "./run-messages.ts";

type Row = Record<string, unknown>;
type Messages = Awaited<ReturnType<typeof copilotMessages>>;

function passages(source: Row) {
  if (typeof source.excerpt === "string") return [source.excerpt];
  if (Array.isArray(source.messages)) return source.messages.flatMap(row => typeof row.text === "string" ? [row.text] : []);
  return [];
}

/** Vocabulary is a hint about a resource, never a claim that it belongs to
 * an organization type. Do not disclose other types or look up neighbours. */
export function projectVocabulary(catalog: OntologyDescription, resources: Map<string, string>, sources: Record<string, Row>) {
  const vocabulary = [];
  for (const [tag, resource] of resources) {
    const source = sources[tag];
    const body = passages(source);
    if (!body.length) continue;
    const types = catalog.types.filter(type => type.resources.includes(resource) && !type.outside);
    const kinds = types.filter(type => type.module !== "organization").map(type => type.id).sort();
    const terms = [];
    for (const type of types) {
      if (type.module !== "organization" || !type.kindOf || !kinds.includes(type.kindOf)) continue;
      const alias = [type.id, ...type.aliases ?? []].find(word => word && [source.title, ...body].some(text =>
        typeof text === "string" && text.includes(word)));
      if (!alias) continue;
      const present = (word: string) => !!word && body.some(text => text.includes(word));
      terms.push({ kind: type.kindOf, alias, states: type.states?.filter(present), watch: type.watchStates?.filter(present) });
      if (terms.length === 8) break;
    }
    if (kinds.length) vocabulary.push({ tag, kinds, terms });
  }
  return vocabulary;
}

type Operand = {
  source: string;
  quote: string;
  role: "evidence" | "actual" | "requirement" | "forecast" | "gap" | "conversion";
  subject: string;
  period: string;
  unit: string;
};
type Proposal = { decision?: ProjectDecision; purpose: "extract" | "answer" | "comparison" | "projection" | "missing_input"; answer: string; period: string; inputs: Operand[] };

const literal = { type: "string", description: "Exact substring of this quote, or an empty string." };
const fields = {
  source: { type: "string", description: "Source tag without brackets." },
  quote: { type: "string", description: "Contiguous verbatim source passage. Use a separate input per operand." },
  role: { type: "string", enum: ["evidence", "actual", "requirement", "forecast", "gap", "conversion"],
    description: "evidence for ordinary answers and background. For comparisons classify each deciding operand. Use gap for explicit missing data and conversion for an agreed equivalence." },
  subject: literal,
  period: { ...literal, description: "Literal reporting period of this measure, empty for event dates and deadlines." },
  unit: literal,
};
const schema = {
  type: "object", additionalProperties: false, required: ["purpose", "inputs", "period", "decision", "answer"],
  properties: {
    purpose: { type: "string", enum: ["extract", "answer", "comparison", "projection", "missing_input"] },
    inputs: { type: "array", items: { type: "object", additionalProperties: false, properties: fields, required: Object.keys(fields) } },
    period: { type: "string", description: "Reporting period requested, copied literally from the question, otherwise empty." },
    decision: decisionSchema,
    answer: { type: "string", description: "Concise answer in the requested language, with bracketed source tags." },
  },
};

const compact = (text: string) => text.replace(/\s+/gu, "");
function literalSpan(text: string, candidate: string) {
  const value = candidate.trim();
  if (!value) return "";
  if (text.includes(value)) return value;
  // Preserve the original spacing even when the model reformatted a table.
  const chars = [...text.matchAll(/\S/gu)];
  const needle = compact(value);
  const offset = compact(text).indexOf(needle);
  if (offset < 0) return "";
  const start = [...compact(text).slice(0, offset)].length;
  const last = chars[start + [...needle].length - 1];
  if (!last) return "";
  return text.slice(chars[start].index, last.index + last[0].length);
}

/** For two same-unit scalar operands the existing exact decimal ledger can
 * give a conditional difference without trusting a proposed result. */
function difference(operands: Operand[]) {
  if (operands.length !== 2 || !operands[0].unit || operands[0].unit !== operands[1].unit) return;
  const values = [];
  for (const { quote, unit } of operands) {
    const numbers = [...quote.matchAll(/[+-]?\d+(?:\.\d+)?/gu)];
    if (numbers.length !== 1 || !literalSpan(quote, numbers[0][0] + unit)) return;
    values.push(Number(numbers[0][0]));
  }
  const result = sum([values[0], -values[1]]);
  if (result !== undefined) return String(Math.abs(result)) + " " + operands[0].unit;
}

/** Recognize an explicit equivalence even when both values and the ratio
 * appear together in a single, unclassified passage. */
function hasConversion(inputs: Operand[], units: string[]) {
  return inputs.some(({ quote, role }) => {
    if (role === "conversion" && units.every(unit => literalSpan(quote, unit)) && (quote.match(/\d+(?:\.\d+)?/gu) ?? []).length >= 2) return true;
    for (const match of quote.matchAll(/(\d+(?:\.\d+)?)\s*([\p{L}\p{Sc}%]+)\s*=\s*(\d+(?:\.\d+)?)\s*([\p{L}\p{Sc}%]+)/gu)) {
      if (Number(match[1]) > 0 && Number(match[3]) > 0 && units.every(unit => unit === match[2] || unit === match[4])) return true;
    }
    return false;
  });
}

/** A label of "extract" can hide a calculation. Verify the written
 * equation against quoted quantities before keeping a derived answer. */
function checkedEquation(answer: string, inputs: Operand[], question: string) {
  const text = answer.replace(/\[\s*S\d+\s*\]/gu, "").replaceAll("**", "");
  const sources = inputs.map(input => input.quote);
  // Allow units between the operands. Every unit component must itself
  // occur in the evidence. The arithmetic still uses the numeric ledger.
  const expression = text.replace(/(\d)\s*([\p{L}\p{Sc}]+(?:\/[\p{L}\p{Sc}]+)?)\s*(?=[+\-\u2212\u00d7*=])/gu,
    (match, digit: string, unit: string) => unit.split("/").every(word => sources.some(source => source.includes(word))) ? digit : match);
  const equation = /(?<![\d.+\-])(\d+(?:\.\d+)?)\s*([+\-\u2212\u00d7*])\s*(\d+(?:\.\d+)?)\s*=\s*(\d+(?:\.\d+)?)(?![\d.])/gu;
  const amounts = (body: string) => [...body.matchAll(/(?<![\d.\-])\d+(?:\.\d+)?/gu)].map(m => Number(m[0]));
  const records = sources.flatMap(amounts);
  const values = [...records, ...amounts(question)];
  const results: number[] = [];
  for (const [, a, op, b, c] of expression.matchAll(equation)) {
    const left = Number(a), right = Number(b);
    if (!values.includes(left) || !values.includes(right)) return false;
    if (![left, right].some(value => records.includes(value) || results.includes(value))) return false;
    const result = op === "*" || op === "\u00d7" ? left * right : sum([left, op === "+" ? right : -right]);
    if (result === undefined || !Number.isSafeInteger(result) || result !== Number(c)) return false;
    results.push(result);
    values.push(result);
  }
  if (results.length) return amounts(text).every(value => values.includes(value));
  // Two observed counts can support a difference. A rate can be applied
  // to a count supplied by the person. Do not search for fitting subsets.
  if (values.length !== 2 || !values.every(Number.isSafeInteger)) return;
  const derived = amounts(text).filter(value => !values.includes(value));
  if (!derived.length) return;
  const result = records.length === 2 ? sum([values[0], -values[1]]) : values[0] * values[1];
  if (result !== undefined && Number.isSafeInteger(result) && derived.every(value => value === Math.abs(result))) return true;
}

/** A named ratio can be checked when both operands are in one quoted
 * row. Derive only the specified rates and their pairwise difference. */
function checkedRates(answer: string, inputs: Operand[], decision?: ProjectDecision) {
  if (!decision || !answer.includes("%")) return;
  const rates: number[] = [];
  for (const { condition, satisfiedBy } of decision.checks) {
    const fraction = /(?<![.\d-])(\d+)\s*[\u00f7/]\s*(\d+)(?![.\d])/u.exec(condition);
    if (!fraction || !satisfiedBy) continue;
    const total = Number(fraction[2]), scaled = Number(fraction[1]) * 100;
    if (!total || !Number.isSafeInteger(total) || !Number.isSafeInteger(scaled) || scaled % total) return;
    const found = inputs.some(input => input.source === satisfiedBy && input.quote.split(/[\r\n]/u).some(row => {
      const values: string[] = row.match(/[+\-]?\d+(?:\.\d+)?/gu) ?? [];
      return values.includes(fraction[1]) && values.includes(fraction[2]);
    }));
    if (!found) return false;
    rates.push(scaled / total);
  }
  if (rates.length !== 2) return;
  const values = [...rates, Math.abs(rates[0] - rates[1])];
  const claims = answer.replace(/\[\s*S\d+\s*\]/gu, "").matchAll(/(\d+(?:\.\d+)?)\s*(%?)/gu);
  for (const [, claim, percent] of claims) {
    if (percent && !rates.includes(Number(claim))) return false;
    if (!values.includes(Number(claim)) && !inputs.some(input => input.quote.match(/\d+(?:\.\d+)?/gu)?.includes(claim))) return false;
  }
  return true;
}

type Timing = { frame: TimeFrame; time: ITimeService };

function dates(quote: string, { frame, time }: Timing) {
  const text = quote.replace(/(\d)\s+(?=[\u5e74\u6708\u65e5])/gu, "$1").replace(/([\u5e74\u6708])\s+(?=\d)/gu, "$1");
  return { text, mentions: readTimes(text, frame, time) };
}

/** Compare one dated window with a single dated event or forecast.
 * Never substitute today's year. An abbreviated end must belong to the same
 * explicit range. Reuse the workspace date reader for the calendar itself. */
function windowDeviation(operands: Operand[], timing: Timing) {
  if (operands.length !== 2) return;
  const parts = operands.map(input => ({ ...dates(input.quote, timing), role: input.role }));
  const range = parts.find(part => part.mentions.length === 2);
  const point = parts.find(part => part.mentions.length === 1);
  if (!range || !point || range.role === "forecast") return;
  const { text, mentions } = range;
  const [first, last] = mentions;
  if (!/^(?:to|through|[-–—~\u81f3\u5230])$/iu.test(text.slice(first.end, last.start).trim())) return;
  const explicit = (mention: typeof first) => mention.state === "resolved" && mention.value?.kind === "date" &&
    mention.text.includes(mention.value.date.slice(0, 4)) ? mention.value.date : undefined;
  const start = explicit(first), estimate = explicit(point.mentions[0]);
  if (!start || !estimate) return;
  let end = explicit(last);
  if (!end && /^\d{1,2}\u6708\d{1,2}\u65e5$/u.test(last.text)) {
    const [expanded] = dates(start.slice(0, 4) + "\u5e74" + last.text, timing).mentions;
    if (expanded) end = explicit(expanded);
  }
  if (!end || end < start || estimate <= end) return;
  return { estimate, end, days: daysBetween(end, estimate) };
}

function quotes(inputs: Operand[]) {
  const distinct = inputs.filter(input => !inputs.some(other => other.source === input.source &&
    other.quote.length > input.quote.length && other.quote.includes(input.quote)));
  return [...new Set(distinct.map(input => "“" + input.quote + "” [" + input.source + "]"))].join("\n");
}

/** The provider validates the shape. Bind every premise to the reopened
 * source independently. A blocked comparison never includes the draft. */
export function projectJudgment(sources: Record<string, Row>, vocabulary: ReturnType<typeof projectVocabulary>,
  question: string, messages: Messages, timing?: Timing, projects: string[][] = []) {
  const records = new Map(Object.entries(sources).map(([tag, source]) => [tag, passages(source)]));
  if (![...records.values()].some(list => list.length)) return;
  for (const [tag, source] of Object.entries(sources)) {
    if (typeof source.recordedComplete === "boolean" || typeof source.recordedApproved === "boolean") {
      records.set(tag, [source.title, source.status].filter((field): field is string => typeof field === "string"));
    }
  }
  return {
    instruction: [
      "Return JSON. Use purpose=extract when the exact source wording answers the entire question in the requested language, answer for interpretation, comparison for a comparison of known values, projection when deciding an outcome depends on an estimate, missing_input for an unsupported comparison.",
      "Supply the deciding inputs. Set role to actual, requirement, forecast, gap (quote the explicit missing prerequisite), conversion (quote the agreed equivalence), or evidence for ordinary facts and background.",
      "Copy one contiguous quote per input. Copy subject, reporting period and unit from that quote only. Use empty strings for irrelevant fields. The top level period must be copied from the question.",
      "Vocabulary is terminology, never evidence. For a typed task or approval input use its exact title as the quote. Write only the user-facing response in answer, with source tags.",
      decisionInstruction,
    ].join(" "),
    schema,
    resolve(output: unknown, retry?: (reason: string) => void) {
      if (!output) return;
      const proposal = output as Proposal;
      const { purpose, answer } = proposal;
      if ((proposal.decision?.checks.length ?? 0) > 36 || !answer.trim() || proposal.inputs.length > 36) return;
      if (!proposal.inputs.length) {
        const decision = proposal.decision;
        if (purpose !== "answer" || decision?.mode !== "none" || decision.verdict !== "none" || decision.checks.length || decision.next.trim()) return;
      }

      for (const match of answer.matchAll(/\[\s*(S\d+)\s*\]/gu)) if (!records.has(match[1])) return;
      const inputs: Operand[] = [];
      for (const input of proposal.inputs) {
        const candidates = records.get(input.source);
        const source = sources[input.source];
        const typed = typeof source?.recordedApproved === "boolean" || typeof source?.recordedComplete === "boolean";
        const quote = typed && !input.quote.trim() ? candidates?.[0] : candidates?.map(text => literalSpan(text, input.quote)).find(Boolean);
        if (!quote) return;
        inputs.push({ source: input.source, quote, role: input.role, subject: literalSpan(quote, input.subject),
          period: literalSpan(quote, input.period), unit: literalSpan(quote, input.unit) });
      }
      const tags = new Set(inputs.map(input => input.source));
      const citations = [...tags].map(tag => "[" + tag + "]").join("");
      for (const input of inputs) {
        const terms = vocabulary.find(entry => entry.tag === input.source)?.terms ?? [];
        for (const term of terms) {
          const state = term.watch?.find(word => input.quote.includes(word));
          if (state) return messages("copilot.source.watch", { alias: term.alias, state }) + " [" + input.source + "]";
        }
      }
      const action = (calculation = false) => projectAction(proposal.decision, answer, {
        inputs, sources, question, messages, projects, retry, calculation,
        future: quote => !!timing && dates(quote, timing).mentions.some(({ value }) =>
          value?.kind === "date" ? value.date > timing.frame.today : value?.kind === "dateTime" && value.instant > timing.frame.now),
      });
      const operands = inputs.filter(input => input.role !== "gap" && input.role !== "conversion");
      const projected = operands.some(input => input.role === "forecast");
      const observed = operands.some(input => input.role === "actual");
      // A reported purpose may be wrong. The requested period can also be
      // recovered from the question and one of the independently bound inputs.
      // A deadline describes a requirement. Comparing it with an observation
      // is meaningful even though the dates are expected to differ.
      const comparison = purpose === "comparison" || purpose === "missing_input";
      if (timing && (projected || comparison || purpose === "projection" || proposal.decision?.mode === "all")) {
        const late = windowDeviation(operands, timing);
        if (late) return messages(projected ? "copilot.source.window" : "copilot.source.outside", late) + " " + citations;
      }
      // Extraction can list several independent procedural intervals. A
      // plain answer only implies a comparison for quantified observations.
      const measurements = operands.filter(input => {
        if (purpose === "extract") return false;
        if (comparison && !projected && !observed) return true;
        if (input.role === "requirement") return false;
        return comparison || (input.unit && input.subject && /\d/u.test(input.quote));
      });
      const mentioned = [...new Set(measurements.map(input => literalSpan(question, input.period)).filter(Boolean))];
      const period = mentioned.length === 1 ? mentioned[0] : literalSpan(question, proposal.period);
      const mismatch = measurements.find(input => period && input.period && compact(input.period) !== compact(period));
      if (mismatch?.subject) return messages("copilot.source.period", { subject: mismatch.subject, period }) + " " + citations;
      if (mismatch) {
        retry?.("The reporting periods conflict. Use one short literal input per subject and period, each with its own subject. Identify which requested value is missing. Do not substitute a derived value.");
        return messages("copilot.source.requestedPeriod", { period }) + " " + citations;
      }
      // Forecasts can be background alongside a recorded outcome. Retain
      // the observed result when answering about current progress.
      if (!observed && (purpose === "projection" || (projected && operands.length > 1))) {
        const delta = difference(operands);
        if (delta) return messages("copilot.source.forecast") + messages("copilot.source.delta", { delta }) + " " + citations;
        if (operands.some(input => input.role === "requirement")) return action() ?? messages("copilot.source.pending") + "\n" + quotes(operands);
        return messages("copilot.source.forecast") + " " + citations;
      }
      if (comparison) {
        const periods = new Set(measurements.map(input => compact(input.period)).filter(Boolean));
        if (periods.size > 1 && mentioned.length < 2) return messages("copilot.source.periods") + " " + citations;
        const gap = inputs.find(input => input.role === "gap");
        if (gap || purpose === "missing_input") {
          const evidence = gap ? [gap] : operands;
          return action() ?? messages("copilot.source.gap") + "\n" + quotes(evidence);
        }
      }
      const rates = purpose === "comparison" && !projected ? checkedRates(answer, operands, proposal.decision) : undefined;
      const equation = checkedEquation(answer, inputs, question);
      if (purpose === "comparison" || equation !== undefined) {
        const units = [...new Set(operands.map(input => input.unit).filter(Boolean))];
        if (units.length > 1 && !hasConversion(inputs, units)) return messages("copilot.source.units") + " " + citations;
      }
      if (equation === false || rates === false) {
        retry?.("A calculated quantity did not reconcile. Give one corrected result only, with each arithmetic step in the form number operator number = number. Use only quoted operands and verified intermediate results.");
        return;
      }
      // Independent records for different named objects cannot supply
      // each other's authorization. Require the subject in both the
      // admitted record title and its literal passage before separating them.
      if (purpose === "comparison" && proposal.decision?.verdict === "ready" && !equation &&
          operands.some(input => input.role === "requirement") && tags.size > 1 &&
          new Set(operands.map(input => input.subject)).size === operands.length && operands.length === tags.size &&
          operands.every(input => {
            const source = sources[input.source];
            return input.subject && typeof source.excerpt === "string" && typeof source.title === "string" &&
              source.title.includes(input.subject) && !operands.some(other => other !== input && input.quote.includes(other.subject));
          })) {
        return messages("copilot.source.separate") + "\n" + quotes(operands);
      }
      // An observation and a target copied from the same unsplit passage
      // cannot serve as independent operands. Request smaller inputs.
      if (observed && operands.some(rule => rule.role === "requirement" && /\d/u.test(rule.quote) &&
        operands.some(actual => actual.role === "actual" && actual.quote === rule.quote))) {
        retry?.("Separate each measured result and each target into its own short quote. Distinguish actuals from estimates. Calculate a requested difference from verified quantities only.");
      }
      // Comparing two measured quantities or dates is independent of
      // permission to act. Keep the calculation separate from suggestions.
      const quantified = operands.some(input => (input.quote.match(/\d+(?:\.\d+)?/gu) ?? []).length >= 2);
      const measured = purpose === "comparison" && (quantified && !operands.some(input => input.role === "requirement") ||
        observed && operands.length >= 2 && operands.every(input => /\d/u.test(input.quote) && (input.unit || input.period)));
      const disposition = action(equation || rates || measured);
      if (disposition) return disposition;
      // Preserve a quoted time condition rather than letting a paraphrase
      // move the start of an interval. Other answers already show the source
      // in a separate, independently rendered preview.
      if (purpose === "extract" && !equation && inputs.some(input => input.period || input.role === "forecast")) {
        if (timing && !/\d{4}/u.test(question) && !inputs.some(input => /\d{4}/u.test(input.quote))) {
          const unanchored = inputs.some(input => {
            if (!/\d/u.test(input.period)) return false;
            const { text, mentions } = dates(input.period, timing);
            return mentions.length === 1 && mentions[0].value?.kind === "date" && mentions[0].text === text;
          });
          if (unanchored) return messages("copilot.source.year") + "\n" + quotes(inputs);
        }
        const text = compact(answer);
        const preservesPeriods = inputs.every(input => !input.period || text.includes(compact(input.period)) ||
          compact(question).includes(compact(input.period)));
        const losesUnit = inputs.some(input => input.role === "requirement" && (!input.unit || !text.includes(compact(input.unit))));
        if (projected || inputs.length > 1 || !preservesPeriods || losesUnit) return quotes(inputs);
      }
      // Neither the report timestamp nor today's date supplies a missing
      // calendar year. Only compare years actually present in the evidence.
      if (timing && /\d{4}/u.test(answer)) {
        const extraYear = dates(answer, timing).mentions.some(({ text, value }) => {
          if (value?.kind !== "date") return false;
          const year = value.date.slice(0, 4);
          return text.includes(year) && !question.includes(year) && !inputs.some(input => input.quote.includes(year));
        });
        if (extraYear && inputs.some(input => dates(input.quote, timing).mentions.some(mention =>
          mention.value?.kind === "date" && /\d/u.test(mention.text) && !/\d{4}/u.test(mention.text)))) {
          return messages("copilot.source.year") + " " + citations;
        }
      }
      return /\[\s*S\d+\s*\]/u.test(answer) || !tags.size ? answer : answer + " " + citations;
    },
    unavailable: messages("copilot.source.unverified"),
  };
}
