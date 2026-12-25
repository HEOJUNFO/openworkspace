import assert from "node:assert/strict";
import { test } from "node:test";
import { starterInCurrency } from "./approval-starters.ts";
import {
  answersInCurrency, approvalStarterTemplates, changedFormInCurrency, currencyChoice, formInCurrency, limitCurrency, startCurrency, validateAndComputeFormValues,
  type ApprovalChainSpec, type ApprovalFormSchema,
} from "./approvals.ts";
import { questionInCurrency, type FormQuestion } from "./forms.ts";
import { STARTER_PACKS } from "./starter-packs.ts";

/* Where an organization's own currency enters something new, and that it never enters what is saved (GLB-039). */

const expense = (options: string[], more: Partial<ApprovalFormSchema> = {}): ApprovalFormSchema => ({
  amountFieldId: "amount", currencyFieldId: "currency",
  fields: [
    { id: "currency", label: "Currency", type: "single_select", required: true, options },
    { id: "amount", label: "Amount", type: "currency", required: true },
  ],
  ...more,
});
const fixed = (more: Partial<ApprovalFormSchema> = {}): ApprovalFormSchema =>
  ({ amountFieldId: "amount", fields: [{ id: "amount", label: "Amount", type: "currency", required: true }], ...more });

test("a request left without a currency takes the organization's when the form offers it", () => {
  const form = expense(["USD", "CNY", "EUR"]);
  assert.deepEqual(answersInCurrency(form, { amount: 8600 }, "CNY"), { amount: 8600, currency: "CNY" });
  assert.deepEqual(answersInCurrency(form, { amount: 8600, currency: "EUR" }, "CNY"), { amount: 8600, currency: "EUR" });
  // The answer is the option as the form writes it, since routes compare it.
  assert.deepEqual(answersInCurrency(expense(["usd", "cny"]), {}, "CNY"), { currency: "cny" });
  // An empty answer was given: the form still refuses it rather than filling in what nobody chose.
  assert.deepEqual(answersInCurrency(form, { currency: "" }, "CNY"), { currency: "" });
});

test("a form that does not offer the organization's currency decides itself", () => {
  const form = expense(["USD", "EUR"], { defaultCurrency: "EUR" });
  assert.equal(currencyChoice(form, "CNY"), undefined);
  const answers = { amount: 10 };
  assert.equal(answersInCurrency(form, answers, "CNY"), answers);
  assert.equal(limitCurrency(form, "CNY"), "USD");
  assert.equal(answersInCurrency(fixed(), answers, "CNY"), answers);
});

test("a request starts in the template's own currency, then in the organization's, and where its route can be compared", () => {
  const options = ["USD", "CNY", "EUR"];
  assert.equal(startCurrency(expense(options, { defaultCurrency: "EUR" }), "CNY"), "EUR");
  // Every template had USD before one could start in the organization's currency, so it is nobody's choice.
  assert.equal(startCurrency(expense(options, { defaultCurrency: "USD" }), "CNY"), "CNY");
  assert.equal(startCurrency(expense(["USD", "CNY"], { defaultCurrency: "EUR" }), "CNY"), "CNY", "not a currency people can choose there");

  const route = (stop: object = {}): ApprovalChainSpec => ({ nodes: [{
    kind: "branch", id: "b", branches: [{ id: "large", label: "Large", condition: { field: "amount", operator: "gt", value: 1 }, steps: [{
      id: "s", kind: "step", label: "Sign", mode: "any_one", target: { kind: "manager_chain", stopRule: { kind: "until_approval_limit", source: "manager_chain", ...stop } },
    }] }], defaultSteps: [],
  }] } as unknown as ApprovalChainSpec);
  const starts = (chainSpec: ApprovalChainSpec, currencies: string[]) => startCurrency(expense(options), "CNY", { chainSpec, currencies });
  // Limits still in dollars keep requests in dollars, as before the organization had a currency.
  assert.equal(starts(route(), ["USD"]), "USD");
  assert.equal(starts(route(), ["CNY"]), "CNY");
  // Nor does one limit rewritten before the others change that.
  assert.equal(starts(route(), ["CNY", "USD"]), "USD");
  assert.equal(starts(route({ exchangeRates: { USD: 1, CNY: 0.14 } }), ["CNY", "USD"]), "CNY");
  // The currency a new template was given is no better than the organization's, and one chosen for it comes first where it can.
  for (const [own, currencies, expected] of [["CNY", ["USD"], "USD"], ["EUR", ["USD"], "USD"], ["EUR", ["EUR"], "EUR"]] as [string, string[], string][]) {
    assert.equal(startCurrency(expense(options, { defaultCurrency: own }), "CNY", { chainSpec: route(), currencies }), expected);
  }
  assert.equal(starts(route({ exchangeRates: { USD: 1, CNY: 0.14 } }), ["USD"]), "CNY");
  assert.equal(starts(route({ currency: "EUR" }), ["EUR"]), "EUR");
  // Nothing to compare with, or nothing the form offers that could be: the organization's.
  for (const [chain, currencies] of [[{ nodes: [] }, ["USD"]], [route(), []], [route(), ["GBP"]]] as [ApprovalChainSpec, string[]][]) assert.equal(starts(chain, currencies), "CNY");
});

test("a changed form keeps the currency it was in when the change names none", () => {
  assert.equal(changedFormInCurrency(fixed(), fixed({ defaultCurrency: "CNY" }), "EUR").defaultCurrency, "CNY");
  assert.equal(changedFormInCurrency(fixed({ defaultCurrency: "GBP" }), fixed({ defaultCurrency: "CNY" }), "EUR").defaultCurrency, "GBP");
  assert.equal(changedFormInCurrency(fixed(), fixed(), "EUR").defaultCurrency, undefined, "it was in USD all along");
  const words: ApprovalFormSchema = { fields: [{ id: "why", label: "Why", type: "paragraph" }] };
  assert.equal(changedFormInCurrency(fixed(), words, "EUR").defaultCurrency, "EUR", "its first amount is new");
  const lines = (lineItemCurrency?: string): ApprovalFormSchema => ({ amountFieldId: "items", fields: [{ id: "items", label: "Items", type: "line_items", ...(lineItemCurrency ? { lineItemCurrency } : {}) }] });
  assert.equal(changedFormInCurrency(lines(), lines("JPY"), "EUR").fields[0].lineItemCurrency, "JPY");
  assert.equal(changedFormInCurrency(lines("KRW"), lines("JPY"), "EUR").fields[0].lineItemCurrency, "KRW");
});

test("a currency question on a skipped section is not answered for the requester", () => {
  const form = expense(["USD", "CNY"], {
    sections: [
      { id: "start", title: "Start", order: 0, nextAction: { kind: "submit" } },
      { id: "cost", title: "Cost", order: 1, nextAction: { kind: "submit" } },
    ],
  });
  form.fields = [
    { id: "paid", label: "Paid?", type: "multiple_choice", sectionId: "start", order: 0, options: [
      { id: "yes", label: "Yes", branch: { kind: "goto", sectionId: "cost" } }, { id: "no", label: "No", branch: { kind: "submit" } },
    ] },
    ...form.fields.map((field, index) => ({ ...field, sectionId: "cost", order: index + 1 })),
  ];
  assert.deepEqual(answersInCurrency(form, { paid: "No" }, "CNY"), { paid: "No" });
  assert.deepEqual(answersInCurrency(form, { paid: "Yes" }, "CNY"), { paid: "Yes", currency: "CNY" });
});

test("a new form that asks for money starts in the organization's currency, and one saved without a currency stays in USD", () => {
  assert.equal(formInCurrency(fixed(), "CNY").defaultCurrency, "CNY");
  assert.equal(formInCurrency(fixed({ defaultCurrency: "EUR" }), "CNY").defaultCurrency, "EUR");
  const words: ApprovalFormSchema = { fields: [{ id: "why", label: "Why", type: "paragraph" }] };
  assert.equal(formInCurrency(words, "CNY"), words);
  // What is saved goes through none of that: its amounts are read in USD, and so is a limit on them.
  assert.equal(validateAndComputeFormValues(fixed(), { amount: 8600 }).currency, "USD");
  assert.equal(limitCurrency(fixed(), "CNY"), "USD");
  assert.equal(limitCurrency(fixed({ defaultCurrency: "EUR" }), "CNY"), "EUR");
  assert.equal(limitCurrency(expense(["USD", "CNY"]), "CNY"), "CNY");
  const lines: ApprovalFormSchema = { amountFieldId: "items", defaultCurrency: "EUR",
    fields: [{ id: "items", label: "Items", type: "line_items", lineItemCurrency: "JPY" }] };
  assert.equal(limitCurrency(lines, "CNY"), "JPY");
});

test("every starter with money starts in the organization's currency and offers it", () => {
  const starters = [...approvalStarterTemplates, ...STARTER_PACKS.flatMap((pack) => pack.customApprovals ?? [])];
  const before = structuredClone(starters);
  let asking = 0;
  for (const { slug, formSchema } of starters) {
    assert.equal(formSchema.defaultCurrency, undefined, `${slug} leaves the currency to the organization`);
    for (const currency of ["USD", "CNY", "SEK"]) {
      const form = starterInCurrency(formSchema, currency);
      if (!formSchema.currencyFieldId) continue;
      asking++;
      assert.equal(form.defaultCurrency, currency, slug);
      assert.equal(currencyChoice(form, currency)?.label, currency, slug);
      const options = form.fields.find(({ id }) => id === form.currencyFieldId)!.options!;
      assert.equal(new Set(options).size, options.length, slug);
    }
  }
  assert.ok(asking >= 12);
  assert.deepEqual(starters, before);
});

test("a new question about money starts in the organization's currency, and keeps one it names", () => {
  const question = (more: Partial<FormQuestion>): FormQuestion =>
    ({ id: "q", sectionId: "s", order: 0, type: "currency", title: "Cost", required: true, ...more });
  assert.equal(questionInCurrency(question({}), "CNY").currencyCode, "CNY");
  assert.equal(questionInCurrency(question({ currencyCode: "EUR" }), "CNY").currencyCode, "EUR");
  assert.equal(questionInCurrency(question({ type: "line_items" }), "CNY").lineItemCurrency, "CNY");
  const counted = question({ type: "line_items", lineItemColumns: [{ id: "n", label: "Boxes", type: "number" }] });
  assert.equal(questionInCurrency(counted, "CNY"), counted);
  const text = question({ type: "short_answer" });
  assert.equal(questionInCurrency(text, "CNY"), text);
});
