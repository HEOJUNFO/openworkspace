/** A calculation is local to one completed read plan. The model can name
 * observations and select an operation, never provide code or its result. */
type Row = Record<string, unknown>;
const object = (value: unknown): value is Row => !!value && typeof value === "object" && !Array.isArray(value);
const exact = (row: Row, keys: string[]) => Object.keys(row).length === keys.length && keys.every(k => Object.hasOwn(row, k));

export function matrix(values: unknown[]) {
  const [header, ...rows] = values;
  if (!Array.isArray(header) || !header.length || header.length > 128 || !rows.length || rows.length > 1000 ||
      !rows.every((row): row is unknown[] => Array.isArray(row) && row.length === header.length)) return;
  return { header, rows };
}

type Table = NonNullable<ReturnType<typeof matrix>>;
export type Filter = { column: number; value: string; exclude: boolean };

export function subset(table: Table, filters: Filter[]) {
  return table.rows.filter(row => filters.every(f => (row[f.column] === f.value) !== f.exclude));
}

// Decimal quantities share one integer scale. Never round a result to make a claim pass.
export function sum(values: number[]) {
  if (!values.length || values.some(n => !Number.isFinite(n) || /e/i.test(String(n)))) return;
  const scale = 10 ** Math.max(...values.map(n => String(n).split(".")[1]?.length ?? 0));
  if (!Number.isSafeInteger(scale)) return;
  let total = 0;
  for (const n of values) {
    const units = Math.round(n * scale);
    if (!Number.isSafeInteger(units) || units / scale !== n) return;
    total += units;
    if (!Number.isSafeInteger(total)) return;
  }
  return total / scale;
}

export function aggregate(table: Table, filters: Filter[], operation: string, column: number, distinct = -1) {
  let rows = subset(table, filters);
  if (distinct >= 0) {
    const groups = new Map<unknown, unknown[]>();
    for (const row of rows) {
      const key = row[distinct];
      if (!(typeof key === "string" && key.trim()) && !Number.isSafeInteger(key)) return;
      const previous = groups.get(key);
      if (previous && operation !== "count" && previous[column] !== row[column]) return;
      groups.set(key, row);
    }
    rows = [...groups.values()];
  }
  if (operation === "count") return { result: rows.length };
  const cells = rows.map(row => row[column]);
  if (!cells.length || !cells.every((n): n is number => typeof n === "number" && Number.isFinite(n))) return;
  if (operation === "sum") return { result: sum(cells), terms: cells };
  if (operation === "min") return { result: Math.min(...cells) };
  if (operation === "max") return { result: Math.max(...cells) };
}

const field = { type: "string", maxLength: 128 };
const filters = { type: "array", maxItems: 12, items: {
  type: "object", additionalProperties: false, required: ["field", "value", "exclude"],
  properties: { field, value: field, exclude: { type: "boolean" } },
} };

export function tablePlan(table: Table, required: Filter[], key?: number) {
  const { header, rows } = table;
  if (!header.every((x): x is string => typeof x === "string" && !!x.trim() && x.length <= 128) ||
      new Set(header).size !== header.length) return;
  // Large or verbose headers stay in the original evidence, not repeated
  // in the schema. Exact membership is enforced again on execution.
  const names = JSON.stringify(header).length <= 1024 ? header : undefined;
  return {
    instruction: "Choose count, sum, min or max. Give exact column names and every filter as field, value, exclude. For count leave column empty. Leave distinct empty unless the person asked to deduplicate.",
    schema: {
      operation: { type: "string", enum: ["count", "sum", "min", "max"] },
      column: { ...field, ...(names && { enum: ["", ...names] }), description: "Numeric column, empty for row count." },
      distinct: { ...field, enum: [key === undefined ? "" : header[key]], description: "Exact deduplication column or empty." },
      filters: { ...filters, items: { ...filters.items, properties: { ...filters.items.properties, field: names ? { ...field, enum: names } : field } }, description: "All requested conditions, AND together. Use exact column names and cell strings." },
    },
    evaluate(plan: Row) {
      if (!exact(plan, ["operation", "column", "distinct", "filters", "answer"]) ||
          typeof plan.operation !== "string" || typeof plan.column !== "string" || typeof plan.distinct !== "string" ||
          !Array.isArray(plan.filters) || plan.filters.length > 12) return;
      const column = header.indexOf(plan.column), distinct = header.indexOf(plan.distinct);
      if (plan.operation === "count" ? plan.column !== "" : column < 0) return;
      if (plan.distinct !== (key === undefined ? "" : header[key])) return;
      const predicates: Filter[] = [];
      for (const f of plan.filters) {
        if (!object(f) || !exact(f, ["field", "value", "exclude"]) || typeof f.field !== "string" ||
            typeof f.value !== "string" || !f.value.trim() || f.value.length > 128 || typeof f.exclude !== "boolean") return;
        const column = header.indexOf(f.field);
        if (column < 0 || predicates.some(p => p.column === column) ||
            !rows.some(row => row[column] === f.value) || rows.some(row => typeof row[column] !== "string")) return;
        predicates.push({ column, value: f.value, exclude: f.exclude });
      }
      if (predicates.length !== required.length || required.some(f => !predicates.some(p => p.column === f.column && p.value === f.value && p.exclude === f.exclude))) return;
      return aggregate(table, predicates, plan.operation, column, distinct);
    },
  };
}

// Match unit tokens only at the boundary of the value. The rest of the
// sentence can refer to unrelated quantities.
export function measureUnit(left: string, right: string) {
  const prefix = left.trimEnd().match(/(?:\b(?:USD|GBP|CNY|JPY|EUR|AUD|INR|CAD|RMB)|[$¥£€])$/iu);
  const suffix = right.trimStart().match(/^(?:%|(?:USD|GBP|CNY|JPY|EUR|AUD|INR|CAD|RMB|t|tonnes?|kilograms?|milligrams?|grams?|kilometers?|meters?|kilometres?|metres?|kg|g|km|m|lb|ml|l|mg|cm|mm|ft|oz|hours?|minutes?)\b|\u4ef6|\u4eba|\u5143|\u5428|\u7c73|\u516c\u65a4)/iu);
  const unit = (prefix ?? suffix)?.[0].toLowerCase();
  if (unit === "£") return "gbp";
  if (unit === "€") return "eur";
  if (unit === "\u5428" || unit?.startsWith("tonne")) return "t";
  if (unit === "\u516c\u65a4" || unit?.startsWith("kilogram")) return "kg";
  if (unit?.startsWith("milligram")) return "mg";
  if (unit?.startsWith("gram")) return "g";
  if (unit?.startsWith("kilomet")) return "km";
  if (unit === "\u7c73" || unit?.startsWith("met")) return "m";
  if (unit === "$") return "usd";
  if (unit === "rmb" || unit === "\u5143") return "cny";
  return unit;
}

// Convert explicit display units back to the single ledger unit before
// comparing equations. Moving the decimal point must round-trip exactly.
const scales = [
  new Map([["mg", -3], ["g", 0], ["kg", 3], ["t", 6]]),
  new Map([["mm", -3], ["cm", -2], ["m", 0], ["km", 3]]),
];

export function ledgerDisplay(text: string, units: Set<string>, entries: number[], result: number) {
  const [unit] = units;
  const scale = scales.find(group => group.has(unit));
  const converted: number[] = [];
  let valid = true;
  const normalized = !scale ? text : text.replace(/(?<![\w.])\d+(?:\.\d+)?(?!\w)/gu, (literal, at: number) => {
    const shown = measureUnit(text.slice(0, at), text.slice(at + literal.length));
    if (!shown || shown === unit) return literal;
    const value = scale.get(shown);
    if (value === undefined) { valid = false; return literal; }
    const exponent = value - scale.get(unit)!;
    const equivalent = Number(literal + "e" + exponent);
    if (Number(equivalent + "e" + -exponent) !== Number(literal) ||
        ![result, ...entries].some(n => Math.abs(n) === equivalent)) valid = false;
    converted.push(Number(literal));
    return String(equivalent);
  });
  if (!valid) return;
  // A verified conversion licenses only explicitly unit-labelled values.
  if (converted.length) {
    for (const m of text.matchAll(/(?<![\w.])\d+(?:\.\d+)?(?!\w)/gu)) {
      if (!converted.includes(Number(m[0]))) continue;
      const shown = measureUnit(text.slice(0, m.index), text.slice(m.index + m[0].length));
      if (!shown || shown === unit) return;
    }
  }
  return { normalized, converted };
}

export type Measurement = { value: number; unit?: string; source: number };
export function scalarPlan(observed: Measurement[]) {
  if (observed.length < 2 || observed.length > 64 || !observed.some(x => x.source > 0)) return;
  const ids = observed.map((_, i) => "v" + (i + 1));
  const catalog = observed.map(({ source, value }, i) => ids[i] + "=" + value + " (record " + source + ")");
  const properties = { expression: { type: "string", maxLength: 512, description: "Observation IDs separated by + or -." } };
  return {
    instruction: "Independently derive the requested quantity. Return only an expression using observation IDs joined by + and -. Each ID can be used once. No literals, units, equality sign, result or other syntax. Return an empty expression if unsupported. Record 0 is the person's question. " + catalog.join(", "),
    schema: { type: "object", additionalProperties: false, properties, required: ["expression"] },
    evaluate(plan: unknown) {
      if (!object(plan) || !exact(plan, ["expression"]) || typeof plan.expression !== "string" || plan.expression.length > 512) return;
      // A flat ledger has no literals, functions, precedence rules or executable syntax.
      const expression = plan.expression.trim().replaceAll("\u2212", "-");
      if (!/^v[1-9]\d?(?:\s*[+-]\s*v[1-9]\d?)+$/.test(expression)) return;
      const entries: number[] = [];
      const used = new Set<number>();
      const supplied: number[] = [];
      const units = new Set<string>();
      for (const [, sign, id] of expression.matchAll(/([+-]?)\s*v(\d+)/g)) {
        const index = Number(id) - 1;
        const term = observed[index];
        if (!term || used.has(index)) return;
        used.add(index);
        if (term.unit) units.add(term.unit);
        if (!term.source) supplied.push(term.value);
        entries.push(sign === "-" ? -term.value : term.value);
      }
      if (entries.length === supplied.length || units.size > 1) return;
      const result = sum(entries);
      if (result === undefined) return;
      return { result, supplied, units, entries };
    },
  };
}

// Two independent witnesses: the selected cells in row order and a full
// addition in the first answer. Render the equation from the cells alone.
// No untrusted prose, extra operands or model-supplied row counts survive.
function checkedSum(draft: string, terms: number[], result: number) {
  if (terms.length < 2 || terms.length > 64 || draft.length > 4000) return;
  const expression = terms.map((n, i) => i === 0 ? String(n) : n < 0 ? " + (" + n + ")" : " + " + n).join("") + " = " + result;
  const compact = (value: string) => value.replace(/[ \t]+/g, "").replace(/\+\((-\d+(?:\.\d+)?)\)/g, "$1");
  const lines = draft.replaceAll("**", "").replaceAll("\u2212", "-").split(/[\n:\uff1a]/u);
  const expected = compact(expression);
  const agrees = lines.some(line => !/\d\s+\d/u.test(line) && compact(line.trim().replace(/[.\u3002]$/u, "")) === expected);
  if (agrees) return expression;
}

/** Table operations can replace a draft only after validating the complete
 * column selection and predicates against the current rows. */
export function calculationReview(plan: ReturnType<typeof tablePlan>, draft: string) {
  if (!plan) return;
  const properties = { ...plan.schema, answer: { type: "string",
    description: "Answer in the user's language. Use [[result]] exactly once for the computed value. Include requested explanations using only quoted inputs." } };
  return {
    instruction: plan.instruction + " Write a complete answer in the original language including any requested inputs, working and sources. The server computes the value. In answer use exactly the literal [[result]] once instead of the number, and omit intermediate results. If unsupported, leave answer empty.",
    schema: { type: "object", additionalProperties: false, properties, required: Object.keys(properties) },
    resolve(data: unknown) {
      if (!object(data) || typeof data.answer !== "string" || data.answer.length > 4000 ||
          !data.answer.includes("[[result]]") ||
          /(?:\w|[.+%\u2212-]\s*)\[\[result\]\]|\[\[result\]\](?:[\w%]|\.\d|,\d|\s*[\u4e07\u4ebf])/u.test(data.answer.replaceAll("*", ""))) return;
      const calculation = plan.evaluate(data);
      const result = calculation?.result;
      if (result === undefined || !Number.isFinite(result)) return;
      const column = typeof data.column === "string" && data.operation !== "count" ? data.column : undefined;
      // The single insertion rule applies to generated prose. An independently
      // verified equation replaces the entire template without substituting into it.
      const equation = calculation?.terms && checkedSum(draft, calculation.terms, result);
      if (equation) return { text: equation, result, column };
      if (data.answer.split("[[result]]").length !== 2) return;
      return { text: data.answer.replace("[[result]]", String(result)).trim(), result, column };
    },
  };
}
