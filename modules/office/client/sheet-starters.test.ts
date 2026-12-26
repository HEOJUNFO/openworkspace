import assert from "node:assert/strict";
import { test } from "node:test";
import { interfaceLanguages } from "@open-workspace/core/localization";
import { deriveContext } from "@open-workspace/intl/context";
import { formatters } from "@open-workspace/intl/format";
import { officeStarters } from "./templates.ts";
import { sheetStarter } from "./sheet-starters.ts";
import { loadSheetTexts, type SheetTexts } from "./sheet-texts.ts";
import { starterTexts } from "./starter-texts.ts";

const sheets = officeStarters.filter(template => template.kind === "sheet");

function build(id: string, texts: SheetTexts, formatLocale: string) {
  const { context } = deriveContext({ uiLocale: formatLocale, formatLocale, timeZone: "America/Los_Angeles", calendar: "gregory" });
  const starter = sheetStarter(id, texts, formatters(context));
  assert.ok(starter, id);
  const sheet = starter.initial.sheets!.overview!;
  const rows = sheet.cellData!;
  const structure = Object.entries(rows).map(([row, cells]) => [row, Object.keys(cells).map(key => {
    const cell = rows[Number(row)][Number(key)]!;
    return [key, cell.f ?? (typeof cell.v === "number" ? cell.v : typeof cell.v)];
  })]);
  return { rows, structure, rules: starter.rules, charts: starter.charts, merges: sheet.mergeData };
}

test("every sheet starter keeps its formulas, source ranges and editable data in each language", async () => {
  const english = await loadSheetTexts("en-US");
  const originals = sheets.map(({ id }) => build(id, english, "en-US"));
  assert.equal(sheets.length, 20);
  for (const { tag } of interfaceLanguages) {
    const texts = await loadSheetTexts(tag);
    assert.deepEqual(Object.keys(texts).sort(), Object.keys(english).sort(), tag);
    for (const id of Object.keys(english) as (keyof SheetTexts)[]) {
      assert.deepEqual(Object.keys(texts[id]).sort(), Object.keys(english[id]).sort(), tag + "/" + id);
      for (const value of Object.values(texts[id])) assert.ok(value.trim() && !value.startsWith("="), tag + "/" + id);
      if (tag !== "en-US") assert.notDeepEqual(texts[id], english[id], tag + "/" + id);
    }
    for (const [index, { id }] of sheets.entries()) {
      const { rows, ...built } = build(id, texts, tag);
      const { rows: original, ...reference } = originals[index];
      assert.deepEqual(built, reference, tag + "/" + id);
      if (tag !== "en-US") assert.notDeepEqual(rows, original, tag + "/" + id);
    }
  }
});

test("sales and editorial labels use the creator language and the chosen region for plain calendar dates", async () => {
  const texts = await loadSheetTexts("ja-JP");
  const sales = build("target", texts, "ja-JP").rows;
  assert.equal(sales[1][1]?.v, "売上実績");
  assert.equal(sales[1][6]?.v, "2026    /    USD");
  assert.deepEqual([1, 2, 3, 7, 8].map(column => sales[15][column]?.v), ["月", "目標", "実績", "差異", "達成率"]);
  assert.equal(sales[16][1]?.v, "1月");
  assert.equal(sales[16][3]?.f, "=SUM(E17:G17)");
  const calendar = build("editorial", texts, "en-US").rows;
  assert.equal(calendar[1][1]?.v, "編集カレンダー");
  assert.equal(calendar[3][1]?.v, "Mon");
  assert.equal(calendar[3][7]?.v, "Sun");
  assert.equal(calendar[19][2]?.v, calendar[3][8]?.v);
});

test("event budgets keep signage, security and printing on separate cost lines", async () => {
  for (const { tag } of interfaceLanguages) {
    const { rows } = build("event", await loadSheetTexts(tag), tag);
    const costs = [15, 16, 17, 18, 19, 20, 21].map(row => rows[row][1]?.v);
    assert.ok(costs.every((cost, index) => cost && costs.indexOf(cost) === index), tag);
    if (tag === "zh-HK") assert.deepEqual(costs.slice(3, 6), ["指示牌", "保安", "印刷"]);
  }
});

test("a failed starter download is retryable, and simultaneous loads share one request per language", async () => {
  const calls: string[] = [];
  const load = starterTexts(async tag => {
    calls.push(tag);
    if (calls.length === 1) throw Error("offline");
    return { default: tag };
  });
  const first = load("ja-JP");
  assert.equal(load("ja"), first);
  await assert.rejects(first, /offline/);
  assert.deepEqual(await Promise.all([load("ja-JP"), load("zh-Hant-HK"), load("ja-JP")]), ["ja-JP", "zh-HK", "ja-JP"]);
  assert.equal(await load("ja-JP"), "ja-JP");
  assert.deepEqual(calls, ["ja-JP", "ja-JP", "zh-HK"]);
});
