import type { copilotMessages } from "./run-messages.ts";
import { measureUnit, sum, type Measurement } from "./lookup-calculation.ts";

type Cell = Pick<Measurement, "value" | "unit">;
type Value = Cell & { ids: Set<string> };
type Step = { left: Value; op: string; right: Value; value: Cell };
type Selection = { header: unknown[]; rows: unknown[][] };

function decimal(n: number) {
  const text = String(n);
  if (!/^-?\d+(?:\.\d+)?$/.test(text)) return;
  const scale = 10 ** (text.split(".")[1]?.length ?? 0);
  const integer = Number(text.replace(".", ""));
  if (Number.isSafeInteger(scale) && Number.isSafeInteger(integer) && integer / scale === n) {
    return { n: BigInt(integer), d: BigInt(scale) };
  }
}

// Do not round a non-terminating quotient or accept a near match.
function product(a: number, b: number, divide: boolean, rate: boolean) {
  const left = decimal(a), right = decimal(b);
  if (!left || !right) return;
  const top = left.n * (divide ? right.d : right.n) * (divide && rate ? 100n : 1n);
  const bottom = left.d * (divide ? right.n : right.d) * (!divide && rate ? 100n : 1n);
  if (!bottom) return;
  const result = Number(top) / Number(bottom);
  const checked = decimal(result);
  if (checked && checked.n * bottom === top * checked.d) return result;
}

function combine(left: Cell, op: string, right: Cell): Cell | undefined {
  const same = left.unit === right.unit;
  let unit = left.unit ?? right.unit;
  let value: number | undefined;
  if (op === "+" || op === "-") {
    if (!same) return;
    value = sum([left.value, op === "-" ? -right.value : right.value]);
  } else if (op === "*") {
    if (left.unit && right.unit && left.unit !== "%" && right.unit !== "%") return;
    if (left.unit === "%" && right.unit === "%") return;
    unit = left.unit === "%" ? right.unit : left.unit ?? (right.unit === "%" ? undefined : right.unit);
    value = product(left.value, right.value, false, left.unit === "%" || right.unit === "%");
  } else {
    if (right.unit && !same || op === "%" && !same) return;
    unit = op === "%" ? "%" : same ? undefined : left.unit;
    value = product(left.value, right.value, true, op === "%");
  }
  if (value !== undefined) return { value, unit };
}

// Each step consumes two disjoint observations or earlier steps. No
// constants, functions, forward references, detached work or repeated leaves.
function evaluate(formula: string, inputs: Map<string, Cell>) {
  const available = new Map<string, Value>();
  for (const [id, cell] of inputs) available.set(id, { ...cell, ids: new Set([id]) });
  const steps: Step[] = [];
  let root: Value | undefined;
  for (const part of formula.split(";")) {
    const parsed = /^([vcr]\d{1,2})\s*([-+*/%])\s*([vcr]\d{1,2})$/.exec(part.trim());
    if (!parsed || steps.length >= 16) return;
    const [, a, op, b] = parsed;
    const left = available.get(a), right = available.get(b);
    if (!left || !right || a === b) return;
    const cell = combine(left, op, right);
    if (!cell) return;
    available.delete(a);
    available.delete(b);
    root = { ...cell, ids: new Set([...left.ids, ...right.ids]) };
    steps.push({ left, op, right, value: cell });
    available.set("r" + steps.length, root);
  }
  if (!root || [...available.keys()].filter(id => id.startsWith("r")).length !== 1) return;
  return { root, steps };
}

// Keep the model-facing plan structural. Only the server assigns intermediate
// identities. The same evaluator checks every edge, unit and consumed leaf.
const operand = { type: "string", pattern: "^[vcr][1-9][0-9]?$", maxLength: 3 };
const schema = {
  type: "object", additionalProperties: false, required: ["steps"], properties: {
    steps: { type: "array", minItems: 1, maxItems: 16, items: {
      type: "object", additionalProperties: false, required: ["left", "op", "right"],
      properties: { left: operand, op: { type: "string", enum: ["+", "-", "*", "/", "%"] }, right: operand },
    } },
  },
};
const syntax = "Select binary steps. Operands are observation IDs or earlier step IDs (first r1, then r2, etc). Use each operand once. Use % for a ratio as a percentage. Multiplying by a percentage already scales by 100. ";

function expression(data: unknown) {
  if (!data || typeof data !== "object" || Object.keys(data).length !== 1) return;
  if ("expression" in data && typeof data.expression === "string" && data.expression.length <= 320) return data.expression;
  if (!("steps" in data) || !Array.isArray(data.steps) || !data.steps.length || data.steps.length > 16) return;
  const parts: string[] = [];
  for (const step of data.steps) {
    if (!step || typeof step !== "object" || Object.keys(step).length !== 3 ||
        typeof step.left !== "string" || typeof step.right !== "string" || typeof step.op !== "string" ||
        !/^[vcr][1-9]\d?$/.test(step.left) || !/^[vcr][1-9]\d?$/.test(step.right) ||
        !/^[+*/%-]$/.test(step.op)) return;
    parts.push(step.left + step.op + step.right);
  }
  return parts.join(";");
}

const symbol = (op: string) => op === "*" ? "×" : op === "/" ? "÷" : op === "-" ? "−" : op;
function display(cell: Cell) {
  return String(cell.value) + (cell.unit === "%" ? "%" : cell.unit ? " " + cell.unit.toUpperCase() : "");
}

function numericColumns(header: unknown[], rows: unknown[][]) {
  return header.flatMap((name, i) => {
    if (typeof name !== "string" || !rows.every(row => typeof row[i] === "number")) return [];
    const tokens = name.split(/[\s()/\uff08\uff09]+/u).filter(Boolean);
    const units = new Set(tokens.map(word => measureUnit(word, word)).filter(Boolean));
    const unrecognized = tokens.some(word => /^[A-Z]{3}$/.test(word) && !measureUnit(word, word));
    const suffix = /[(\uff08]([^()\uff08\uff09]*)[)\uff09]\s*$/u.exec(name)?.[1]?.trim();
    const unknown = unrecognized || units.size > 1 || !!suffix && !measureUnit(suffix, suffix);
    return [{ i, name, id: "c" + i, unit: [...units][0], unknown }];
  });
}

/** A balanced total does not imply equality of its members. Select the
 * direction by column ID and compute both predicates over the same rows. */
export function reconcile(table: Selection) {
  const { header, rows } = table;
  if (rows.length < 2 || rows.length > 12 || header.length !== 3) return;
  const columns = numericColumns(header, rows);
  const labels = rows.map(row => row[0]);
  const label = (s: unknown): s is string => typeof s === "string" && /^[\p{L}\p{N} ._-]{1,80}$/u.test(s);
  if (columns.length !== 2 || !labels.every(label) || new Set(labels).size !== labels.length ||
      columns.some(c => c.unknown || !label(c.name) || c.unit !== columns[0].unit || c.unit === "%")) return;
  return {
    schema: {
      type: "object", additionalProperties: false, required: ["baseline"],
      properties: { baseline: { type: "string", enum: columns.map(c => c.name),
        description: "Reference column. The other column is measured against this baseline." } },
    },
    render(value: unknown, t: Awaited<ReturnType<typeof copilotMessages>>) {
      if (!value || typeof value !== "object" || !("baseline" in value)) return;
      const base = columns.find(c => c.name === value.baseline);
      if (!base) return;
      const actual = columns.find(c => c !== base)!;
      const lines = [actual.name + " − " + base.name];
      const changes: number[] = [];
      for (const [i, row] of rows.entries()) {
        const a = row[actual.i] as number, b = row[base.i] as number;
        const delta = sum([a, -b]);
        if (delta === undefined) return;
        changes.push(delta);
        lines.push(labels[i] + "  " + a + " − " + b + " = " + (delta > 0 ? "+" : "") + delta);
      }
      const left = sum(rows.map(row => row[actual.i] as number));
      const right = sum(rows.map(row => row[base.i] as number));
      const net = sum(changes);
      if (left === undefined || right === undefined || net === undefined || sum([left, -right]) !== net) return;
      lines.push(t("copilot.lookup.netChange", { left: String(left), right: String(right), net: String(net) }));
      lines.push(t(changes.every(n => n === 0) ? "copilot.lookup.matchingRows" : "copilot.lookup.differentRows"));
      return lines.join("\n\n");
    },
  };
}

/** Apply one formula to the entire selected table. The server renders all
 * rows and their range. A model cannot supply a value or pick a winner. */
export function rowReview(table: Selection, targets: number[], draft: string, shown: number[]) {
  const { header, rows } = table;
  if (rows.length < 2 || rows.length > 12 || targets.length > 4 || header.length > 32 || header.some(name => typeof name !== "string")) return;
  const labels = rows.map(row => row[0]);
  if (!labels.every((x): x is string => typeof x === "string" && /^[\p{L}\p{N} ._-]{1,80}$/u.test(x) && draft.includes(x)) ||
      new Set(labels).size !== rows.length) return;
  const columns = numericColumns(header, rows);
  if (columns.length < 2 || columns.some(c => c.unknown)) return;
  const catalog = [...targets.map((n, i) => "v" + (i + 1) + "=" + n), ...columns.map(c => c.id + "=" + JSON.stringify(c.name))];
  return {
    schema, instruction: syntax + "Give one formula for the requested total per row using column IDs. The server compares all rows. " + catalog.join(", "),
    resolve(data: unknown) {
      const formula = expression(data);
      if (!formula || formula.includes("%") || !/[*\/]/.test(formula)) return;
      const totals: Cell[] = [];
      const lines: string[] = [];
      const values = new Set<number>();
      for (const [index, row] of rows.entries()) {
        const inputs = new Map<string, Cell>();
        targets.forEach((value, i) => inputs.set("v" + (i + 1), { value }));
        for (const c of columns) inputs.set(c.id, { value: row[c.i] as number, unit: c.unit });
        const result = evaluate(formula, inputs);
        if (!result || result.root.ids.size !== inputs.size || !shown.includes(result.root.value)) return;
        totals.push(result.root);
        const working = result.steps.map(({ left, right, op, value }) => {
          values.add(value.value);
          return display(left) + " " + symbol(op) + " " + display(right) + " = " + display(value);
        });
        lines.push(labels[index] + "  " + working.join(" · "));
      }
      const sorted = totals.map((cell, i) => ({ cell, label: labels[i] })).sort((a, b) => a.cell.value - b.cell.value);
      const low = sorted[0], high = sorted.at(-1)!;
      const gap = combine(high.cell, "-", low.cell);
      if (!gap || gap.value <= 0 || !shown.includes(gap.value) || low.cell.unit === "%") return;
      lines.push(low.label + " (" + display(low.cell) + ") < " + high.label + " (" + display(high.cell) + ")");
      lines.push(display(high.cell) + " − " + display(low.cell) + " = " + display(gap));
      return { text: lines.join("\n\n"), result: gap.value, supplied: targets, subtotals: [...values] };
    },
  };
}

// One record may describe a population after a deduction. The draft
// and the independent plan must agree on both equations. A grouped
// rate still needs the complete set of pairs from every record.
function adjustedRate(steps: Step[], observed: Measurement[], draft: string) {
  if (steps.length !== 2 || observed.length !== steps[1].left.ids.size + steps[1].right.ids.size || !observed[0]?.source ||
      observed.some(cell => cell.source !== observed[0].source || cell.unit || cell.value < 0) ||
      new Set(observed.map(cell => cell.value)).size !== observed.length) return;
  const [difference, ratio] = steps;
  if (difference.op !== "-" || ratio.op !== "%" || ratio.right.ids.size !== 2 ||
      difference.value.value <= 0 || ratio.value.value > 100 || ratio.value.value < 0) return;
  const compact = draft.replaceAll("**", "").replaceAll("\u2212", "-").replaceAll("\u00f7", "/");
  const eq = (step: Step, op: string) => display(step.left) + op + display(step.right) + "=" + display(step.value);
  const wanted = [eq(difference, "-"), eq(ratio, "/")];
  const found = compact.match(/(?<![\d.])\d+(?:\.\d+)?\s*[-/]\s*\d+(?:\.\d+)?\s*=\s*\d+(?:\.\d+)?%?(?!\d)/g)?.map(s => s.replace(/\s+/g, ""));
  if (found?.length === 2 && wanted.every(s => found.includes(s))) return {
    text: [difference, ratio].map(s => display(s.left) + (s.op === "-" ? " − " : " ÷ ") + display(s.right) + " = " + display(s.value)).join("\n\n"),
    result: ratio.value.value, supplied: [], subtotals: [difference.value.value],
  };
}

/** A multi-step percentage needs both sets of original operands and a
 * matching draft. A percentage from an unrelated scalar cannot stand in. */
export function rateReview(observed: Measurement[], draft: string, shown: number[]) {
  const inputs = new Map(observed.map((item, i) => ["v" + (i + 1), item]));
  const catalog = [...inputs].map(([id, cell]) => id + "=" + display(cell) + " (record " + cell.source + ")");
  return {
    schema, instruction: syntax + "Use the combined numerator and denominator when computing a combined rate. Record 0 is the question. " + catalog.join(", "),
    resolve(data: unknown) {
      const formula = expression(data);
      const evaluated = formula && evaluate(formula, inputs);
      if (!evaluated || ![...evaluated.root.ids].some(id => inputs.get(id)!.source)) return;
      const { steps, root } = evaluated;
      if (steps.length === 1 && steps[0].op === "-" && root.unit === "%") {
        // A difference of rates is measured in percentage points. Keep
        // the two levels separate from the magnitude of their change.
        const levels = [...draft.matchAll(/(?<![\d.])(\d+(?:\.\d+)?)\s*%/gu)].map(m => Number(m[1]));
        const points = [...draft.matchAll(/(?<![\d.])(\d+(?:\.\d+)?)(\s*(?:percentage points?\b|(?:\u4e2a)?\u767e\u5206\u70b9))/giu)];
        if (inputs.size !== 2 || !observed.every(v => v.source && levels.includes(v.value)) ||
            levels.length !== 2 || points.length !== 1 || Number(points[0][1]) !== Math.abs(root.value) ||
            /[=]/u.test(draft)) return;
        const [high, low] = [...levels].sort((a, b) => b - a);
        const text = high + "% − " + low + "% = " + Math.abs(root.value) + points[0][2];
        return { text, result: Math.abs(root.value), supplied: [], subtotals: [] };
      }

      if (!steps.some(s => s.op === "%" || s.op === "*" && (s.left.unit === "%" || s.right.unit === "%"))) return;
      if (!steps.every(step => shown.includes(step.value.value))) return;
      if (steps.some(s => s.op === "%")) {
        if (steps.some(s => s.op === "-")) return adjustedRate(steps, observed, draft);
        // A subset cannot stand for the population. Unsupported or
        // unrelated observations require clarification, not silent omission.
        if (steps.at(-1)?.op !== "%" || root.value > 100 || steps.slice(0, -1).some(s => s.op !== "+")) return;
        const groups = new Map<number, string[]>();
        for (const [id, input] of inputs) {
          if (input.source && input.unit !== "%" && !root.ids.has(id)) return;
          if (!root.ids.has(id)) continue;
          if (!input.source || input.unit === "%" || input.value < 0) return;
          const group = groups.get(input.source) ?? [];
          group.push(id);
          groups.set(input.source, group);
        }
        // In each record, consecutive pairs must straddle the fraction
        // in the same order. Adding the two fields of one observation
        // together cannot prove a ratio across records.
        const { left, right } = steps.at(-1)!;
        let orientation: boolean | undefined;
        for (const group of groups.values()) {
          if (group.length % 2) return;
          for (let i = 0; i < group.length; i += 2) {
            const first = left.ids.has(group[i]);
            if (first !== right.ids.has(group[i + 1]) || orientation !== undefined && orientation !== first) return;
            const numerator = inputs.get(group[i + Number(!first)])!.value;
            const denominator = inputs.get(group[i + Number(first)])!.value;
            if (denominator <= 0 || numerator > denominator) return;
            orientation = first;
          }
        }
      }
      const plain = draft.replaceAll("**", "").replace(/(\d),(?=\d{3}(?:\D|$))/g, "$1");
      if (root.unit === "%" && ![...plain.matchAll(/(?<![\w.])(\d+(?:\.\d+)?)\s*%/gu)].some(m => Number(m[1]) === root.value)) return;
      // A matching result elsewhere in the answer cannot endorse a false
      // equation or a change of unit, even when every number is observed.
      const equation = /(?<![\w.])(\d+(?:\.\d+)?)\s*([-+\u2212*/\u00d7\u00f7])\s*(\d+(?:\.\d+)?)\s*(%?)\s*(?:\)?\s*[\u00d7*]\s*100\s*)?=\s*(\d+(?:\.\d+)?)\s*(%?)/gu;
      const remaining = plain.replace(equation, (match, a, symbol, b, rate, result, percent) => {
        const operator = symbol.replace("\u2212", "-").replace("\u00d7", "*").replace("\u00f7", "/");
        const op = operator === "/" && percent ? "%" : operator;
        if (/[\u00d7*]\s*100\s*=/u.test(match) && op !== "%") return match;
        const verified = steps.some(step => step.op === op && step.left.value === Number(a) &&
          step.right.value === Number(b) && step.value.value === Number(result) &&
          (step.right.unit === "%") === !!rate && (step.value.unit === "%") === !!percent);
        return verified ? " " : match;
      });
      if (/=|\d\s*[-+\u2212*/\u00d7\u00f7]\s*\d/u.test(remaining)) return;
      for (const m of plain.matchAll(/(?<![\w.])[-\u2212]?\d+(?:\.\d+)?(?!\w)/gu)) {
        const n = Number(m[0].replace("\u2212", "-"));
        const unit = measureUnit(plain.slice(0, m.index), plain.slice(m.index + m[0].length));
        if (unit && ![...inputs.values(), ...steps.map(s => s.value)].some(v => v.value === n && v.unit === unit)) return;
      }
      const supplied = [...root.ids].map(id => inputs.get(id)!).filter(v => !v.source).map(v => v.value);
      return { text: draft, result: root.value, supplied, subtotals: steps.map(step => step.value.value) };
    },
  };
}
