import assert from "node:assert/strict";
import { test } from "node:test";
import { moduleMessages, productLocalization } from "./localization.ts";

test("GLB-020: module messages follow each caller, preserving the region on fallback", async () => {
  const messages = moduleMessages({ count: "Items {n, number}", other: "Other {n, number}" }, { "zh-CN": { count: "共 {n, number} 项" } });
  const forReader = (uiLocale: string) => messages({ localization: { ...productLocalization, uiLocale, formatLocale: "de-DE" } });
  const [simplified, traditional] = await Promise.all([forReader("zh-CN"), forReader("zh-TW")]);
  assert.equal(simplified("count", { n: 1234 }), "共 1.234 项");
  assert.equal(traditional("count", { n: 1234 }), "Items 1.234");
  assert.equal(simplified("other", { n: 1234 }), "Other 1.234");
});

test("lazy catalogs are shared by language, with per-reader formatting and retry after a missing chunk", async () => {
  const loaded: string[] = [];
  const messages = moduleMessages({ items: "Items {n, number}", action: "Retry" }, {}, async tag => {
    loaded.push(tag);
    if (loaded.length === 1) throw new Error("Unavailable");
    return { default: { items: "Éléments {n, number}" } };
  });
  const reader = (formatLocale: string) => messages({ localization: { ...productLocalization, uiLocale: "fr-FR", formatLocale } });
  assert.equal((await reader("en-US"))("items", { n: 1234 }), "Items 1,234");
  const [first, second] = await Promise.all([reader("de-DE"), reader("en-US")]);
  assert.equal(first("items", { n: 1234 }), "Éléments 1.234");
  assert.equal(second("items", { n: 1234 }), "Éléments 1,234");
  assert.equal(first("action"), "Retry");
  assert.deepEqual(loaded, ["fr-FR", "fr-FR"]);
});
