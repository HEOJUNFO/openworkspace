import assert from "node:assert/strict";
import { test } from "node:test";
import { computeRequestFacts, readAmount, requestFact, type PendingChangeComputedFacts } from "./pending-changes.ts";

const money = (amount: number, currency: string) => `${currency}=${amount}`;

test("request lines keep the English that is signed and stored, and each one names its message (GLB-021)", () => {
  const people = Array.from({ length: 7 }, (_, index) => `p${index + 1}@example.com`);
  const facts = computeRequestFacts({
    capability: "mail.message.send", effect: "external", organizationDomains: ["example.com"],
    shown: { to: [...people, "vendor@outside.example"], text: "Pay USD 12500 and eur 1,234.50 today, or $40." },
  });
  assert.deepEqual(facts.summaryLines, [
    `Recipients: ${people.slice(0, 5).join(", ")} (+3 more)`,
    "Reaches outside organization (vendor@outside.example)",
    "Amounts: USD 12500, eur 1,234.50, $40",
    "Affects 8 people",
    "Cannot be undone once confirmed",
  ]);
  assert.deepEqual(facts.summaryLines.map(line => requestFact(facts, line, money)), [
    { key: "recipients", params: { names: people.slice(0, 5).join(", "), more: 3 } },
    { key: "externalNames", params: { names: "vendor@outside.example" } },
    // A symbol does not say which currency it is, so that amount stays as it was written.
    { key: "amounts", params: { amounts: "USD=12500, EUR=1234.5, $40" } },
    { key: "people", params: { count: 8 } },
    { key: "irreversible", params: {} },
  ]);
});

/** What a text's amounts are, as taken from it and as a reader sees them. */
const read = (text: string) => {
  const { amounts = [] } = computeRequestFacts({ capability: "mail.message.send", shown: { text } });
  return amounts.map(amount => [amount, readAmount(amount, money)]);
};

test("an amount is read whole, in whichever country it was written", () => {
  for (const [written, amount] of [
    ["EUR 1.500,00", 1500], ["EUR 1,500.00", 1500], ["EUR 1.234.567,8", 1234567.8], ["EUR 1.234.567", 1234567], ["USD 12,500", 12500],
    ["EUR 1 500,00", 1500], ["EUR 1\u202f500,00", 1500], ["EUR 1\u00a0500", 1500], ["EUR 1'500.50", 1500.5], ["EUR 1\u2019500", 1500],
    ["EUR 1,50", 1.5], ["USD 0.0005", 0.0005], ["USD 0,459", 0.459], ["USD 1,234.567", 1234.567], ["JPY 1000", 1000],
  ] as const) assert.deepEqual(read(`Pay ${written}, please.`), [[written, `${written.slice(0, 3)}=${amount}`]], written);
});

test("an amount with more than one reading, a scale or only a symbol stays as written, and whole", () => {
  for (const written of [
    // Fifteen hundred in one country, one and a half or two numbers in another.
    "EUR 1.500", "EUR 1 500",
    "USD 1,50,000", "EUR 1.500.00", "USD 12345678901234567",
    "USD 1.5 million", "USD 2M", "EUR 3 Mio", "CNY 3\u4e07", "CNY 1.2 \u4ebf", "USD 100-200",
    // Several units, or a range with them, are one amount.
    "CNY 3\u4e075\u5343", "CNY 3\u4e075", "\u00a51\u4ebf2000\u4e07", "CNY 3\u4e07-5\u4e07", "CNY 3\u4e07\u52305\u4e07", "USD 500k-1M", "USD 3 to 5 million", "USD 1 million 500 thousand", "USD 1.2e6",
    "$40", "\u00a53\u4e07", "\u20ac1.500,00", "R$ 1.500,00", "HK$500",
  ]) assert.deepEqual(read(`Pay ${written}, please.`), [[written, written]], written);
});

test("an amount ends where the sentence goes on", () => {
  assert.deepEqual(read("USD 500 by mail, EUR 20.Then JPY 1000, 2000 pieces and USD 7 2026-12-25").map(([taken]) => taken), ["USD 500", "EUR 20", "JPY 1000", "USD 7"]);
  assert.deepEqual(read("\u4ed8USD 500\u767e\u8d27\uff0c\u8fd0CNY 3\u5343\u514b").map(([taken]) => taken), ["USD 500", "CNY 3"]);
  assert.deepEqual(read("Give USD 3 to 5 people. RMB 8600"), [["USD 3", "USD=3"], ["RMB 8600", "CNY=8600"]]);
  // A unit stays with its number whatever follows, and what is counted after it does not join the sum.
  for (const [text, taken] of [
    ["\u652f\u4ed8 \u00a55\u4e07\u8d27\u6b3e", "\u00a55\u4e07"],
    ["\u9884\u4ed8 CNY 20\u4e07\u8d27\u6b3e", "CNY 20\u4e07"],
    ["\u00a55\u4e073\u53f0\u8bbe\u5907", "\u00a55\u4e07"],
    ["CNY 3\u4e072\u4e2a\u4eba\u5206", "CNY 3\u4e07"],
    ["CNY 3\u4e075\u5143", "CNY 3\u4e075"],
    ["\u8f6c CNY 8600 \u5230 6222021234567890", "CNY 8600"],
    ["CNY 8600 \u5230 2026-12-31 \u524d\u4ed8\u6e05", "CNY 8600"],
    ["USD 12500 - 30 days net", "USD 12500"],
    ["EUR 1500 \u2013 14 Tage", "EUR 1500"],
    ["USD 500 to 3 m wide", "USD 500"],
    ["CNY 8600 \u5230 3\u4e07\u4eba\u53c2\u52a0", "CNY 8600"],
  ]) assert.deepEqual(read(text).map(([each]) => each), [taken], text);
  assert.deepEqual(read("\u4ed8\u6b3eUSD 8600\u7ed9\u4f9b\u5e94\u5546"), [["USD 8600", "USD=8600"]]);
});

test("only a line backed by the computed fields is matched", () => {
  const internal = computeRequestFacts({ capability: "calendar.event.create", effect: "write" });
  assert.deepEqual(internal.summaryLines, ["Action: calendar.event.create"]);
  assert.equal(requestFact(internal, internal.summaryLines[0], money), undefined);
  const custom: PendingChangeComputedFacts = {
    kind: "request", reachesExternal: true, amounts: ["USD 5"], summaryLines: ["Amounts: USD 500", "Affects mail relay"],
  };
  for (const line of custom.summaryLines) assert.equal(requestFact(custom, line, money), undefined, line);
  assert.equal(requestFact({ ...custom, kind: "document" }, "Amounts: USD 5", money), undefined);
});
