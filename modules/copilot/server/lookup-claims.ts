import { aggregate, calculationReview, ledgerDisplay, matrix, measureUnit, scalarPlan, subset, sum, tablePlan, type Filter, type Measurement } from "./lookup-calculation.ts";
import { recordDates } from "./lookup-bindings.ts";
import { rateReview, rowReview } from "./lookup-formula.ts";
import { evidenceLinks } from "./search-evidence.ts";

const urlPattern = /https?:\/\/[^\s<>"'\x60\\()[\]\u3002\uff0c\uff08\uff09\uff1b\u3010\u3011]+/giu;
const identifier = /\b[A-Z][A-Z0-9]{0,15}[-_/]\d[\w-]*\b/g;
const currency = /\b(?:USD|GBP|CNY|JPY|EUR|AUD|INR|CAD|RMB)\b|\u4eba\u6c11\u5e01|\u7f8e\u5143|\u6b27\u5143|\u82f1\u9551|\u65e5\u5143|[$¥£€]|(?<=\d)\s*\u5143/giu;

function normalizeNumbers(text: string) {
  return text.replaceAll(urlPattern, " ").replaceAll(identifier, " ")
    .replace(/#\/file\/[\w-]+|[\da-f]{8}-(?:[\da-f]{4}-){3}[\da-f]{12}/gi, " ")
    .replace(/^\s*\d+[.)]\s+/gm, "").replace(/(\d{4})-(\d\d)-(\d\d)T?/g, "$1 $2 $3 ")
    .replace(/\b(\d\d):(\d\d)(?::\d\d(?:\.\d+)?)?Z?\b/g, "$1 $2")
    .replace(/(\d+(?:\.\d+)?)\s*\u4e07/g, (_, number) => String(Number(number) * 10_000))
    .replace(/(\d),(?=\d{3}(?:\D|$))/g, "$1");
}

function amounts(text: string) {
  return [...normalizeNumbers(text).matchAll(/(?<![\w.])[-\u2212]?\d+(?:\.\d+)?(?!\w)/g)]
    .map(match => Number(match[0].replace("\u2212", "-"))).filter(Number.isFinite);
}

/** Count commitments against a gross balance only. An available/net field may
 * already exclude them, and an explicit request for gross capacity must not double-charge them. */
function capacityCommitments(head: unknown[], prompt: string) {
  const headers = head.map(cell => typeof cell === "string" ? cell.trim().toLowerCase().replace(/[-_]+/g, " ") : "");
  const available = /\b(?:available|availability|remaining|uncommitted|spare|free|surplus|shortfall|shortage|left over)\b|\u53ef\u7528|\u7a7a\u4f59|\u5269\u4f59|\u7f3a\u53e3|\u7ed3\u4f59/iu;
  if (!available.test(prompt) || headers.some(title => available.test(title) || /^net\b/.test(title))) return new Set<number>();
  const gross = /^(?:on hand|gross|capacity|total capacity|total|balance|stock|supply|\u603b\u91cf|\u603b\u5bb9\u91cf|\u5e93\u5b58|\u5728\u5e93|\u4f59\u989d)$/u;
  const commitments = new Set<number>();
  if (headers.filter(title => gross.test(title)).length !== 1) return commitments;
  const occupied = /^(?:(?:already )?(?:pre ?allocated|allocated|reserved|committed|earmarked|booked|encumbered)(?: (?:amount|units|capacity|quantity))?|\u5df2?(?:\u9884\u5206\u914d|\u5206\u914d|\u5360\u7528|\u9884\u8ba2|\u9501\u5b9a|\u9884\u7559|\u627f\u8bfa)(?:\u91cf|\u6570)?)$/u;
  for (const [index, title] of headers.entries()) {
    if (occupied.test(title)) commitments.add(index);
  }
  return commitments;
}

// A short categorical code must not match the middle of an unrelated word.
function mention(words: string, value: string) {
  const term = value.toLowerCase();
  const word = /[\p{Script=Latin}\p{N}_]/u;
  for (let at = words.indexOf(term); at !== -1; at = words.indexOf(term, at + 1)) {
    if (word.test(term[0]) && word.test(words[at - 1] ?? "")) continue;
    if (word.test(term.at(-1)!) && word.test(words[at + term.length] ?? "")) continue;
    return at;
  }
  return -1;
}

function excluded(words: string, value: string) {
  const at = mention(words, value);
  if (at < 0) return false;
  const before = words.slice(0, at);
  // A negated operator cannot authorize dropping a group.
  if (/(?:\b(?:not|never|don['\u2019]t|cannot)\b[^.,;:\n]{0,30}|[\u4e0d\u522b\u52ff\u672a][^\uff0c\u3002\uff1b\n]{0,12})(?:exclude|excluding|without|leave out|omit|except|\u6392\u9664|\u4e0d\u542b|\u4e0d\u8ba1)\s*(?:the\s+)?$/iu.test(before)) return false;
  return /(?:\b(?:not|except|exclude|excluding|without|leave out|omit)\s+(?:the )?|\u6392\u9664|\u4e0d\u542b|\u4e0d\u8ba1)\s*$/u.test(words.slice(0, at)) ||
    /^\s*(?:\u4e0d\u7b97|\u4e0d\u8ba1|\u9664\u5916|\u6392\u9664)/u.test(words.slice(at + value.length));
}

// In a labelled text series apply the same literal exclusions as for a
// table. A malformed or repeated heading cannot narrow the population.
function population(bodies: string[], prompt: string) {
  const original = [...new Set(bodies)];
  const groups = new Map<string, string>();
  for (const body of original) {
    for (const item of body.split(/(?:[.!?;]\s+|[\u3002\uff1b\n]+)/u)) {
      if (!item.trim()) continue;
      const match = /^\s*([\p{L}][\p{L} _-]{0,63})[:\uff1a]\s*(.+)$/u.exec(item);
      const name = match?.[1].trim().toLowerCase();
      if (!name || groups.has(name) || groups.size >= 32) return original;
      groups.set(name, item);
    }
  }
  if (groups.size < 2) return original;
  const words = prompt.toLowerCase();
  return [...groups].filter(([name]) => !excluded(words, name)).map(([, body]) => body);
}

/** A table can establish counts without containing any numeric cells. Only use complete rows,
 * and keep computed frequencies separate from the original quantities. */
export function tableFacts(values: unknown[], prompt: string) {
  const derived = new Set<number>();
  const deductions: number[][] = [];
  const data = matrix(values);
  if (!data) return { derived, deductions };
  const { header: head, rows } = data;
  const commitments = capacityCommitments(head, prompt);
  const words = prompt.toLowerCase();
  const distinct = /\b(?:unique|distinct|deduplicate|only once)\b|\u53bb\u91cd|\u4e0d\u91cd\u590d|\u53ea[\u8ba1\u7b97]\u4e00\u6b21/iu.test(prompt);
  const shares: { part: number; total: number; binary?: { numerator: string; other: string } }[] = [];
  const keys: number[] = [];
  const qualified: number[] = [];
  const filters: Filter[] = [];
  let ambiguous = false;
  for (const [index, title] of head.entries()) {
    if (typeof title !== "string" || !title.trim()) continue;
    const cells = rows.map(row => row[index]);
    if (cells.every((cell): cell is string => typeof cell === "string" && !!cell.trim())) {
      const counts = new Map<string, number>();
      for (const cell of cells) counts.set(cell, (counts.get(cell) ?? 0) + 1);
      const named = [...counts.keys()].filter(value => mention(words, value) >= 0);
      const column = words.includes(title.toLowerCase());
      if (distinct && column && !named.length) {
        keys.push(index);
        const location = words.indexOf(title.toLowerCase());
        const before = words.slice(0, location).trimEnd();
        const after = words.slice(location + title.length).trimStart();
        if (/(?:\b(?:unique|distinct|deduplicate(?: by)?)|\u53bb\u91cd|\u4e0d\u91cd\u590d)$/u.test(before) ||
            /^(?:\u53bb\u91cd|\u4e0d\u91cd\u590d)/u.test(after)) qualified.push(index);
      }
      const included = named.filter(value => !excluded(words, value));
      if (included.length === 1) filters.push({ column: index, value: included[0], exclude: false });
      else if (named.length === 1) filters.push({ column: index, value: named[0], exclude: true });
      else if (named.length > 1) {
        ambiguous = true;
        if (!distinct) for (const value of included) {
          const part = counts.get(value)!;
          const other = counts.size === 2 ? included.find(item => item !== value) : undefined;
          shares.push({ part, total: rows.length, binary: other ? { numerator: value, other } : undefined });
        }
      }
      if (!distinct && !named.length && column) {
        for (const count of counts.values()) derived.add(count);
      }
    }
    // Require arithmetic support for explicit deductions, including when the model quotes
    // the column verbatim but then silently drops it from its own calculation.
    const label = title.trim().toLowerCase();
    const at = words.indexOf(label);
    if (label.length < 2 || !cells.every((cell): cell is number => typeof cell === "number" && Number.isSafeInteger(cell) && cell >= 0)) continue;
    if (commitments.has(index) || at >= 0 && /(?:\b(?:deduct(?:ing)?|subtract(?:ing)?|minus|less|without (?:using|spending|drawing on|touching))\s+(?:the\s+)?|\u6263\u9664|\u6263\u51cf|\u51cf\u53bb|\u4e0d\u52a8\u7528|\u4e0d\u4f7f\u7528)\s*$/u.test(words.slice(0, at))) {
      const positive = cells.filter(n => n > 0);
      if (positive.length) deductions.push(positive);
    }
  }
  // All predicates apply to the same row set. A marginal frequency cannot
  // establish a joint count or a count of distinct keys.
  const key = qualified.length === 1 ? qualified[0] : keys.length === 1 ? keys[0] : undefined;
  if (!ambiguous && (distinct ? key !== undefined : filters.length)) {
    derived.clear();
    const count = aggregate(data, filters, "count", -1, key)?.result;
    if (count !== undefined) {
      derived.add(count);
      if (!distinct && filters.length === 1) {
        shares.push({ part: count, total: rows.length });
      }
    }
  }
  const plan = !ambiguous && !deductions.length && (!distinct || key !== undefined) ? tablePlan(data, filters, key) : undefined;
  // Mixed-source arithmetic cannot use a value outside the requested rows.
  // Distinct keys require a table aggregate with duplicate consistency checks.
  const quantities = plan && !distinct
    ? subset(data, filters).flat().filter((x): x is number => typeof x === "number" && Number.isFinite(x))
    : [];
  const labels = head.flatMap((title, column) => {
    if (typeof title !== "string" || !rows.every(row => typeof row[column] === "number")) return [];
    const label = /[(\uff08]\s*([^()\uff08\uff09]+?)\s*[)\uff09]$/u.exec(title.trim());
    return label ? [{ title, unit: label[1], values: new Set(rows.map(row => row[column])) }] : [];
  });
  return { derived, deductions, plan, quantities, labels, selected: plan && !distinct ? { header: head, rows: subset(data, filters) } : undefined, shares: filters.length && ambiguous ? [] : shares };
}

function provesDeductions(text: string, columns: number[][], inputs: Set<number>, derived: Set<number>) {
  const terms: number[] = [];
  // No expression evaluation. Accept additive ledgers with an explicit result, by row or by column.
  const plain = text.replaceAll("*", "").replaceAll("\u2212", "-").replace(/(\d),(?=\d{3}\b)/g, "$1");
  for (const line of plain.split(/\r?\n/)) {
    if (line.length > 1000) return false;
    const equation = /(?:^|[^\d.+*/%-])(\d+(?:\s*[+-]\s*\d+)+)\s*=\s*(-?\d+)(?![\d.]\d)/g;
    for (const match of line.matchAll(equation)) {
      const operands = match[1].replaceAll(/\s/g, "").match(/[+-]?\d+/g)!.map(Number);
      if (!operands.every(Number.isSafeInteger) || operands.reduce((a, b) => a + b, 0) !== Number(match[2])) return false;
      if (operands.some(n => !inputs.has(Math.abs(n)) && !derived.has(Math.abs(n)))) return false;
      derived.add(Number(match[2]));
      terms.push(...operands.filter(n => n < 0).map(n => -n));
    }
  }
  const consume = (n: number) => {
    const i = terms.indexOf(n);
    if (i < 0) return false;
    terms.splice(i, 1);
    return true;
  };
  return columns.every(column => consume(column.reduce((a, b) => a + b, 0)) || column.every(consume));
}

function address(link: string) {
  const parsed = URL.parse(link.replace(/[.,]$/, ""));
  if (!parsed || parsed.username || parsed.password) return;
  // A trailing slash on a path is meaningful. Never accept an arbitrary subdomain or a prefix.
  return parsed.href;
}

/** A leading affirmative cannot be published if a later sentence negates the same claim.
 * Only compare repeated terms, not distinct subjects on opposite sides of a comparison. */
function reversedVerdict(text: string, prompt: string) {
  // Different nouns can express the same reconciliation verdict. Normalize the
  // conclusion only, leaving the source text and quantities untouched.
  const normalize = (s: string) => s.toLowerCase().replace(/\b(?:errors?|mistakes?|mismatches|mismatch|discrepanc(?:y|ies))\b/g, "discrepancy");
  const [lead, ...rest] = normalize(text).replaceAll("*", "").split(/[\u3002\uff01\uff1f.!?\n]/u);
  if (!/^\s*(?:yes\b|\u662f\u7684|\u5bf9\u7684|\u6ca1\u9519)/u.test(lead)) return false;
  const asked = /\b(?:is|was|would) (?:this|it|that) (?:an? )?([a-z]{4,})\s*\?/i.exec(normalize(prompt))?.[1];
  if (asked && rest.some(line => line.trim().startsWith("no " + asked) || asked === "discrepancy" && /^\s*no (?:\w+ ){1,2}discrepancy\b/.test(line))) return true;
  // Compare explicit conclusions, not every adjective in the evidence. A leading answer can
  // reverse itself through a negative prefix as well as a separate "not".
  const predicate = /\b([a-z]+)\s+(?:is|are|was|were|seem|seems)\s+(?:both\s+)?([a-z]{5,})\b/gu;
  const initial = [...lead.matchAll(predicate)];
  for (const line of rest) {
    for (const [, subject, word] of line.matchAll(predicate)) {
      for (const [, firstSubject, first] of initial) {
        if (subject !== firstSubject && !/^\s*(?:so|therefore|thus|hence|in conclusion)\b/u.test(line)) continue;
        const [longer, shorter] = first.length > word.length ? [first, word] : [word, first];
        if (longer.endsWith(shorter) && /^(?:in|un|non|dis)$/u.test(longer.slice(0, -shorter.length))) return true;
      }
    }
  }
  const claims = lead.match(/\b[a-z]{5,}\b|[\u4e00-\u9fff]{2,}/gu) ?? [];
  return rest.some(line => claims.some(term => {
    const at = line.indexOf(term);
    return at > 0 && /(?:\b(?:no|not|never|without)\s+(?:\w+\s+){0,2}|\u4e0d|\u65e0|\u6ca1\u6709|\u5e76\u975e)$/u.test(line.slice(0, at));
  }));
}

/** A business record can support the decision it records without establishing a
 * legal obligation or an organization-wide rule. Keep those authorities separate. */
function unsupportedAuthority(answer: string, source: string) {
  const legal = /\b(?:by law|legally (?:binding|required|valid|effective|enforceable)|statutory|legal (?:basis|force|effect|authority)|under (?:the )?(?:law|regulations?))\b|\u6cd5\u5b9a|\u4f9d\u6cd5|\u6cd5\u5f8b(?:\u6548\u529b|\u4f9d\u636e|\u89c4\u5b9a|\u8981\u6c42|\u7ea6\u675f\u529b)/iu;
  const policy = /\b(?:company|corporate|internal|organization(?:al)?) (?:polic(?:y|ies)|rules?|procedures?)\b|(?:\u516c\u53f8|\u4f01\u4e1a|\u7ec4\u7ec7|\u5185\u90e8)(?:\u89c4\u5b9a|\u5236\u5ea6|\u653f\u7b56|\u6d41\u7a0b|\u89c4\u7ae0)/iu;
  const unsupported = [legal, policy].filter(pattern => !pattern.test(source));
  const uncertain = /\b(?:cannot|can't|unable to|insufficient evidence|could not) (?:confirm|determine|verify|establish|infer)\b|\u65e0\u6cd5(?:\u786e\u8ba4|\u8bc1\u660e|\u6838\u5b9e|\u5224\u65ad|\u65ad\u5b9a)/iu;
  const clauses = answer.split(/[.!?,;\uff0c\uff1b\n\u3002\uff01\uff1f]|\b(?:and|but|yet|whereas|however|although|while)\b|\u4f46|\u5374|\u7136\u800c|\u800c\u4e14/iu);
  for (const clause of clauses) {
    for (const pattern of unsupported) {
      const claim = pattern.exec(clause);
      if (claim && !uncertain.test(clause.slice(0, claim.index))) return true;
    }
  }
  return false;
}

/** The earlier value describes history only. The current measurement must
 * come from the new authorized read and both operands must be displayed. */
export function historicalDifference(answer: string, previous: string, records: string[]) {
  const prior = amounts(previous);
  if (prior.length !== 1) return;
  const reported = amounts(answer);
  if (!reported.includes(prior[0])) return;
  const current = new Set(amounts(records.join("\n")).filter(n => reported.includes(n) && n !== prior[0]));
  if (current.size === 1) return Math.abs([...current][0] - prior[0]);
}

/** Compare the actual answer to successful results, never to model-proposed queries or tool errors. */
export function supportedClaims(answer: string, prompt: string, records: string[], external: boolean, tables: ReturnType<typeof tableFacts>[] = [], proof: { result?: number; column?: string; supplied?: number[]; subtotals?: number[]; calendar?: boolean; duration?: number; gap?: number; titles?: string[]; bodies?: string[]; sentTimes?: Set<string> } = {}) {
  const { result: computed, column: computedColumn } = proof;
  // A provider may serialize an attempted call as text. It is neither a tool decision
  // nor a user-facing answer. Never execute it or publish it, even after a successful read.
  if (/<\/?(?:tool_call|function_call)\b/i.test(answer) ||
      /"\s*(?:name|function)\s*"\s*:/i.test(answer) && /"(?:arguments|parameters|input)"\s*:/i.test(answer)) return false;
  if (reversedVerdict(answer, prompt)) return false;
  const source = records.join("\n");
  const links = answer.match(urlPattern) ?? [];
  if (external && !links.length) return false;
  if (links.length) {
    const urls = new Set(evidenceLinks({ outsideOrg: true, data: records }).map(address).filter(Boolean));
    if (links.some(link => !address(link) || !urls.has(address(link)))) return false;
  }
  let unmatched = false;
  const text = answer.replaceAll(urlPattern, " ").replace(/\b\d{4}-\d\d-\d\dT\d\d:\d\d:\d\d(?:\.\d{3})?Z\b/gu, stamp => {
    const instant = stamp.includes(".") ? stamp : stamp.slice(0, -1) + ".000Z";
    if (proof.sentTimes?.has(instant)) return " ";
    if (proof.sentTimes?.size && !proof.calendar && !source.includes(stamp)) unmatched = true;
    return stamp;
  });
  if (unmatched) return false;
  if (unsupportedAuthority(text, source.replaceAll(urlPattern, " "))) return false;
  if (external) {
    // API identifiers are exact names. A real citation does not support a made-up method.
    const method = /\b[A-Za-z_][\w-]*(?:\.[A-Za-z_][\w-]*)+\b/g;
    const known = new Set(source.replaceAll(urlPattern, " ").match(method));
    for (const match of text.matchAll(method)) {
      // Dotted initials in prose have a trailing full stop. Names in
      // code, qualified paths and calls always need exact support.
      const after = text.slice(match.index + match[0].length);
      if (/^[A-Za-z](?:\.[A-Za-z])+$/.test(match[0]) && /^\.(?:\s|,|$)/.test(after) &&
          !text.slice(0, match.index).includes("\x60")) continue;
      if (!known.has(match[0])) return false;
    }
  }
  const ids = new Set(source.match(identifier));
  if (text.match(identifier)?.some(id => !ids.has(id))) return false;
  const units = (s: string) => s.replace(/(\d)\s*\*+\s*/g, "$1").match(currency)?.map(t => t.trim().toLowerCase()) ?? [];
  const known = new Set(units(source));
  if (known.has("gbp")) known.add("£");
  if (known.has("eur")) known.add("€");
  if (known.has("usd")) { known.add("$"); known.add("\u7f8e\u5143"); }
  if (known.has("cny") || known.has("rmb")) { known.add("\u5143"); known.add("\u4eba\u6c11\u5e01"); }
  // A currency in parentheses in a numeric header annotates only that
  // column. It cannot turn an unrelated count into an amount of money.
  const labels = tables.flatMap(table => table.labels ?? []);
  const money = labels.length ? normalizeNumbers(text.replaceAll("*", "")).replace(
    /(?<![\w.])(-?\d+(?:\.\d+)?)\s*(\u5143)/gu, (match, raw, unit) => {
      const value = Number(raw);
      const bound = labels.some(label => label.unit === unit &&
        (value === computed ? label.title === computedColumn : label.values.has(value)));
      return bound ? raw : match;
    }) : text;
  if (units(money).some(unit => !known.has(unit))) return false;
  const observed = amounts(source);
  const inputs = new Set(observed);
  // The percentage scale is syntax local to a displayed ratio. It must
  // never become evidence for the same number in an unrelated claim.
  const scaledRatio = /(\d+(?:\.\d+)?)\s*[/\u00f7]\s*(\d+(?:\.\d+)?)\s*\)?\s*[\u00d7*]\s*100\s*=\s*(\d+(?:\.\d+)?)\s*%/gu;
  // A person may supply a dated premise. Mask only an intact, identical
  // date in the answer. Its components never become general operands.
  const stated = new Set<string>();
  if (!external && records.length && !proof.calendar) recordDates(prompt, stated);
  const quantities = stated.size ? text.replace(/(?<!\d)(?:\d{4}-\d\d-\d\d|\d{4}\s*\u5e74\s*\d{1,2}\s*\u6708\s*\d{1,2}\s*\u65e5)(?!\d)/gu, date => {
    const parsed = new Set<string>();
    recordDates(date, parsed);
    return parsed.size === 1 && stated.has([...parsed][0]) ? " " : date;
  }) : text;
  const reported = amounts(quantities.replaceAll("**", "").replace(scaledRatio, "$1 / $2 = $3%"));
  const derived = new Set(tables.flatMap(table => [...table.derived]));
  if (computed !== undefined && Number.isFinite(computed)) {
    derived.add(computed);
    for (const value of proof.supplied ?? []) derived.add(value);
    for (const value of proof.subtotals ?? []) derived.add(value);
  }
  // Bind a percentage to its numerator and denominator. An observed
  // denominator is not itself an alternative answer to a count.
  const shares = tables.flatMap(table => table.shares ?? []);
  const rates = (line: string) => [...line.replaceAll("*", "").matchAll(/(?<![\w.])(\d+(?:\.\d+)?)\s*%/g)].map(match => Number(match[1]));
  const percentages = rates(text);
  for (const match of text.replaceAll("**", "").matchAll(scaledRatio)) {
    const [, part, total, result] = match.map(Number);
    if (!total || part * 100 !== total * result || ![part, total, result].every(n => inputs.has(n) || derived.has(n))) return false;
  }
  for (const { part, total, binary } of shares) {
    const percent = 100 * part / total;
    if (percentages.includes(percent)) {
      if (binary) {
        // When both categories are requested, require the percentage and
        // the other count to be attributed in separate, unambiguous clauses.
        let detail = text;
        // A document title may contain a category name. Only mask a
        // verified heading, preserving every number and percentage.
        for (const title of proof.titles ?? []) {
          if (title.length >= 3 && !/[\d%]/u.test(title)) detail = detail.replaceAll(title, " ");
        }
        const clauses = detail.toLowerCase().split(/[\n;\uff1b\uff0c\u3002]|,\s+|\.\s+/u);
        const named = (name: string) => clauses.filter(line => line.includes(name.toLowerCase()));
        const main = named(binary.numerator), other = named(binary.other);
        const rateLines = main.filter(line => line.includes("%"));
        if (rateLines.length !== 1 || other.length !== 1 || main.includes(other[0]) || other[0].includes("%")) continue;
        const line = rateLines[0];
        if (rates(line).length !== 1 || rates(line)[0] !== percent ||
            amounts(line).some(n => ![part, total, percent].includes(n))) continue;
        // A separate detail line for the numerator can repeat its count,
        // but cannot introduce a different count or a second percentage.
        const details = main.filter(item => item !== line);
        if (details.some(item => {
          const values = amounts(item);
          return values.length !== 1 || values[0] !== part;
        })) continue;
        const count = amounts(other[0]);
        if (count.length !== 1 || count[0] !== total - part) continue;
        derived.add(total - part);
      }
      derived.add(part);
      derived.add(total);
      derived.add(percent);
    }
  }
  for (const match of text.replaceAll("*", "").matchAll(/(\d+(?:\.\d+)?)\s*[/\u00f7]\s*(\d+(?:\.\d+)?)\s*=\s*(\d+(?:\.\d+)?)\s*%/gu)) {
    const [, part, total, percent] = match.map(Number);
    if (!total || 100 * part / total !== percent) return false;
    if (inputs.has(part) && inputs.has(total)) {
      // A two-number shortcut is only a proof of one observation. More
      // than one pair requires a checked population, even on the first pass.
      if (proof.bodies?.length && computed === undefined && !tables.length) {
        const data = population(proof.bodies, prompt).flatMap(body => amounts(body.replace(/\d+(?:\.\d+)?\s*%/g, "")));
        if (data.length !== 2 || part > total || !data.includes(part) || !data.includes(total) ||
            part === total && data[0] !== data[1]) return false;
      }
      derived.add(percent);
    }
  }
  // A written percentage supports its fractional form. Check the exact
  // multiplication against the stated base instead of enumerating products.
  const factors = new Set<number>();
  for (const rate of normalizeNumbers(source).matchAll(/(?<![\w.+\u2212-])(\d{1,8}(?:\.\d{1,4})?)\s*%/gu)) {
    const unit = 100 * 10 ** (rate[1].split(".")[1]?.length ?? 0);
    const n = Number(rate[1].replace(".", ""));
    factors.add(n / unit);
    factors.add((unit + n) / unit);
    factors.add((unit - n) / unit);
  }
  for (const match of normalizeNumbers(text).matchAll(/(?<![\w.+\u2212-])(\d+(?:\.\d+)?)\s*[\u00d7*]\s*(\d+(?:\.\d+)?)\s*=\s*(?:[$¥£€]|[A-Z]{3})?\s*(\d+(?:\.\d+)?)/gu)) {
    const [, base, factor, result] = match.map(Number);
    if (!inputs.has(base) || !factors.has(factor)) continue;
    // Compare base-ten integer products, including fractional rates.
    const scale = 10 ** (match[2].split(".")[1]?.length ?? 0);
    const multiplier = Number(match[2].replace(".", ""));
    if (!Number.isSafeInteger(base * multiplier) || base * multiplier !== result * scale) return false;
    derived.add(factor);
    derived.add(result);
  }
  const deductions = tables.flatMap(table => table.deductions);
  if (deductions.length && reported.length && !provesDeductions(text, deductions, inputs, derived)) return false;
  // A duration requires two clocks. A timestamp component is not a duration.
  const clocks = new Set<number>();
  const offsets = new Set<string>();
  for (const m of source.matchAll(/(?<![+\-])(?:\b|T)([01]?\d|2[0-3]):([0-5]\d)(?::\d\d(?:\.\d+)?)?(Z|[+-]\d\d:\d\d)?\b/g)) {
    offsets.add(m[3] === "Z" ? "+00:00" : m[3] ?? "");
    clocks.add(Number(m[1]) * 60 + Number(m[2]));
    if (clocks.size > 2) break;
  }
  // The question can supply the unit. A bare duration must not be
  // established by a matching minute component or an unverified field.
  const bare = /^\s*(-?\d+(?:\.\d+)?)\s*[.\u3002]?\s*$/u.exec(text.replaceAll("*", ""));
  if (bare && /\bminutes?\b|\u5206\u949f/iu.test(prompt)) {
    if (proof.duration !== undefined) return proof.duration === Number(bare[1]);
    if (proof.calendar || clocks.size > 2 || offsets.size > 1) return false;
    if (clocks.size === 2) return Math.max(...clocks) - Math.min(...clocks) === Number(bare[1]);
  }
  const timed = text.replaceAll("*", "").replaceAll("\u2212", "-").replace(/([+-]?)\s*(\d+(?:\.\d+)?)\s*(?:minutes?\b|\u5206\u949f)/giu, (full, sign, n) => {
    if (proof.gap !== undefined && (sign ? Number(sign + n) === proof.gap : Number(n) === Math.abs(proof.gap))) {
      derived.add(Number(sign + n));
      derived.add(Number(n));
      return "";
    }
    return proof.gap === undefined && Number(sign + n) === proof.duration ? "" : full;
  });
  if ((proof.calendar || offsets.size > 1) && /\d\s*(?:minutes?\b|\u5206\u949f)/iu.test(timed)) return false;
  if (clocks.size === 2 && offsets.size === 1) {
    const interval = Math.max(...clocks) - Math.min(...clocks);
    for (const m of timed.matchAll(/(\d+)\s*(?:minutes?\b|\u5206\u949f)/giu)) {
      if (interval !== Number(m[1]) && !source.includes(m[0])) return false;
    }
    if (/\bminutes?\b|\u5206\u949f/iu.test(prompt + " " + text)) derived.add(interval);
  }
  if (reported.every(n => inputs.has(n) || derived.has(n))) return true;
  // Only a single unambiguous difference can be checked without a plan.
  // A target supplied by the person is not itself a measurement.
  const target = amounts(prompt);
  if (external && target.length === 1 && reported.includes(target[0])) {
    const quoted = [...inputs].filter(n => reported.includes(n) && n !== target[0]);
    if (quoted.length === 1) {
      derived.add(target[0]);
      derived.add(Math.abs(target[0] - quoted[0]));
    }
  } else if (observed.length === 1 && target.length === 1 && reported.includes(observed[0])) {
    derived.add(target[0]);
    derived.add(Math.abs(target[0] - observed[0]));
  } else if (observed.length === 2 && !target.length && /\bdifference\b|\u5dee\u503c/iu.test(prompt)) {
    derived.add(Math.abs(observed[0] - observed[1]));
  }
  return reported.every(n => inputs.has(n) || derived.has(n));
}

/** A draft that shows its work must display the same signed inputs. A
 * correct total elsewhere in the prose cannot validate a false equation. */
function agreesWithLedger(text: string, entries: number[], result: number, units: Set<string>) {
  // Keep the sign attached to its value even when a currency symbol
  // intervenes. Only remove a repeated unit shared by the chosen inputs.
  const plain = text.replaceAll("\u2212", "-").replaceAll("**", "")
    .replace(/(\d)\s*[(\uff08][\p{L} ]{1,32}[)\uff09](?=\s*[+\-=])/gu, "$1")
    .replace(/([+-])(?:[A-Z]{3}|[$¥£€])\s*(?=\d)/gu, (whole, sign, offset: number, line: string) => {
      const n = Number(/^\d+(?:\.\d+)?/u.exec(line.slice(offset + whole.length))?.[0]);
      return entries.includes(sign === "-" ? -n : n) ? sign : whole;
    }).replaceAll(currency, "")
    .replace(/(\d)\s*([\p{L}]+)(?=\s*[+\-=])/gu, (all, digit, label) => {
      const unit = measureUnit("", label);
      return unit && units.has(unit) ? digit : all;
    });
  if (result > 0 && amounts(plain).includes(-result)) return false;
  if (/\d\s*[*\u00d7/\u00f7^]\s*\d/u.test(plain)) return false;
  const sequence = /(?<![\w.])-?\d+(?:\.\d+)?(?:\s*[+-]\s*\d+(?:\.\d+)?)+(?!\w)/g;
  const pending = new Map<number, number[]>();
  const subtotals: number[] = [];
  let equations = 0;
  for (const match of plain.matchAll(sequence)) {
    if (++equations >= entries.length) return;
    const formula = match[0];
    const terms = formula.replaceAll(/\s/g, "").match(/[+-]?\d+(?:\.\d+)?/g)!.map(Number);
    const tail = plain.slice(match.index + formula.length);
    const shown = /^\s*=\s*[^\d\n+\-=]*?(-?\d+(?:\.\d+)?)/u.exec(tail);
    const value = sum(terms);
    if (value === undefined || (shown ? value !== Number(shown[1]) : /^\s*=/.test(tail))) return;

    // Each intermediate must be defined before use and consumed exactly
    // once. Substitute its original signed observations, never just its value.
    const expanded: number[] = [];
    for (const term of terms) {
      const subtotal = pending.get(Math.abs(term));
      if (subtotal) {
        pending.delete(Math.abs(term));
        for (const input of subtotal) expanded.push(term < 0 ? -input : input);
      } else expanded.push(term);
    }
    if (expanded.length > entries.length) return;
    if (value === result) {
      const unused = entries.slice();
      for (const term of expanded) {
        const i = unused.indexOf(term);
        if (i < 0) return;
        unused.splice(i, 1);
      }
      if (unused.length || pending.size) return;
    } else {
      if (!shown || value <= 0 || subtotals.includes(value) || entries.some(term => Math.abs(term) === value)) return;
      pending.set(value, expanded);
      subtotals.push(value);
    }
  }
  const remaining = plain.replace(sequence, " ");
  if (pending.size || /\d\s*[+-]\s*\d|[+-]\s+\d|\d\s*[+-]\s*\(|\)\s*[+-]\s*\d/u.test(remaining)) return;
  return subtotals;
}

export function reviewCalculation(draft: string, bodies: string[], prompt: string, tables: ReturnType<typeof tableFacts>[]) {
  if (!amounts(draft).length || reversedVerdict(draft, prompt) || tables.length === 0 && !bodies.length) return;
  if (tables.length && bodies.length && tables.some(t => !t.quantities?.length)) return;
  if (draft.length > 4000) return;
  if (tables.length && !bodies.length) {
    if (tables.length !== 1) return;
    const table = tables[0];
    // A single aggregate cannot attest to a product or quotient per row.
    if (/\d\s*(?:[*/\u00d7\u00f7])\s*[$£€¥\d]/u.test(draft.replaceAll("**", ""))) {
      return table.selected && rowReview(table.selected, amounts(prompt), draft, amounts(draft));
    }
    return calculationReview(table.plan, draft);
  }
  const observed: Measurement[] = [];
  // A message can occur in several folders or in overlapping search results.
  // Treat identical bodies as a single witness to an amount.
  const unique = draft.includes("%") ? population(bodies, prompt) : [...new Set(bodies)];
  for (const [source, body] of [prompt, ...unique].entries()) {
    // Neither transport metadata nor clocks, dates, IDs or hyperlinks are measures.
    const plain = normalizeNumbers(body.replace(/\d{4}-\d{2}-\d{2}|\d{1,2}:\d{2}(?::\d{2})?|\d{4}\s*\u5e74\s*\d{1,2}\s*\u6708\s*\d{1,2}\s*\u65e5/g, " "));
    const currencyCode = plain.match(/\bcurrency\s*:?\s*([a-z]{3})\b/iu)?.[1];
    for (const match of plain.matchAll(/(?<![\w.])[-\u2212]?\d+(?:\.\d+)?(?!\w)/gu)) {
      const offset = match.index;
      const prefix = plain.slice(Math.max(0, offset - 8), offset);
      const suffix = plain.slice(offset + match[0].length, offset + match[0].length + 16).trim();
      const unit = measureUnit(prefix, suffix) ?? measureUnit(currencyCode ?? "", "");
      observed.push({ source, value: Number(match[0].replace("\u2212", "-")), unit });
      if (observed.length > 64) return;
    }
  }
  for (const [index, table] of tables.entries()) {
    const source = unique.length + index + 1;
    for (const value of table.quantities ?? []) {
      observed.push({ source, value });
      if (observed.length > 64) return;
    }
  }
  const plan = scalarPlan(observed);
  if (!plan) return;
  if (!tables.length && /\d\s*%/u.test(draft)) {
    return rateReview(observed, draft, amounts(draft));
  }
  return {
    instruction: plan.instruction, schema: plan.schema,
    resolve(output: unknown) {
      // Neither pass sees the other answer. The second chooses only the
      // inputs. Keep the first answer subject to the full claim checks.
      const proof = plan.evaluate(output);
      if (!proof || observed.some(term => term.value === proof.result)) return;
      const display = ledgerDisplay(normalizeNumbers(draft), proof.units, proof.entries, proof.result);
      if (!display) return;
      const subtotals = agreesWithLedger(display.normalized, proof.entries, proof.result, proof.units);
      if (!subtotals) return;
      const plain = display.normalized.replaceAll("*", "");
      let matched = false;
      for (const match of plain.matchAll(/(?<![\w.])[-\u2212]?\d+(?:\.\d+)?(?!\w)/gu)) {
        const value = Number(match[0].replace("\u2212", "-"));
        if (value !== proof.result && !subtotals.includes(Math.abs(value))) continue;
        const unit = measureUnit(plain.slice(0, match.index), plain.slice(match.index + match[0].length));
        if (unit && !proof.units.has(unit) && !display.converted.length || unit === "%") return;
        if (value === proof.result) matched = true;
      }
      if (matched) return { text: draft, result: proof.result, supplied: proof.supplied, subtotals: [...subtotals, ...display.converted] };
    },
  };
}
