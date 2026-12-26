import assert from "node:assert/strict";
import { test } from "node:test";
import { interfaceLanguages } from "@open-workspace/core/localization";
import { officeStarters } from "./templates.ts";
import { loadSlideTexts } from "./slide-texts.ts";
import { loadPdfTexts } from "./pdf-texts.ts";

type Catalog = Record<string, Record<string, string | string[]>>;

for (const [kind, load] of [["slide", loadSlideTexts], ["pdf", loadPdfTexts]] as const) {
  test(`every ${kind} starter has localized fields, matching lines and intact contact details`, async () => {
    const ids = officeStarters.filter(item => item.kind === kind).map(item => item.id).sort();
    const english: Catalog = await load("en-US");
    assert.equal(ids.length, 20);
    for (const { tag } of interfaceLanguages) {
      const texts: Catalog = await load(tag);
      assert.deepEqual(Object.keys(texts).sort(), ids, tag);
      for (const id of ids) {
        const label = `${tag}/${kind}/${id}`;
        assert.deepEqual(Object.keys(texts[id]).sort(), Object.keys(english[id]).sort(), label);
        if (tag !== "en-US") assert.notDeepEqual(texts[id], english[id], label);
        for (const [field, original] of Object.entries(english[id])) {
          const value = texts[id][field];
          const key = `${label}.${field}`;
          assert.equal(Array.isArray(value), Array.isArray(original), key);
          assert.equal([value].flat().length, [original].flat().length, key);
          for (const line of [value].flat()) assert.ok(line.trim() && !/[{}\r\n]/.test(line), key);
          for (const address of String(original).match(/[\w.-]+@[\w.-]*\w/g) ?? []) assert.ok(String(value).includes(address), key);
          if (kind === "slide" && tag !== "en-US" && /notes$/i.test(field)) assert.notEqual(value, original, key);
        }
      }
    }
  });
}

test("slide headings, exclusions and speaker notes retain their meaning in context", async () => {
  const german = await loadSlideTexts("de-DE");
  assert.equal(german.boldstudio.title.join(" "), "Heller in den Tag starten");
  assert.equal(german.boldstudio.exclusions, "Ohne Druckkosten");
  const arabic = await loadSlideTexts("ar-SA");
  assert.equal(arabic.incident.minutes, "37 دقيقة");
  assert.match(arabic.incident.impactNotes, /التأخير اقتصر على التأكيد/);
});

test("PDF copy preserves local wording, amounts, units and font names", async () => {
  const taiwan = await loadPdfTexts("zh-TW");
  const hongKong = await loadPdfTexts("zh-HK");
  assert.match(taiwan.summer.hours, /週一至週五/);
  assert.match(hongKong.summer.hours, /星期一至五/);
  for (const text of [taiwan, hongKong]) assert.match(text.summer.apply, /12人.*180美元/);
  const persian = await loadPdfTexts("fa-IR");
  assert.match(persian.quarterly.margin, /۳۰٪/);
  assert.equal(persian.quarterly.units, "هزار دلار آمریکا");
  const korean = await loadPdfTexts("ko-KR");
  assert.match(korean.identity.fonts, /Arial Bold.*Arial Regular/);
});
