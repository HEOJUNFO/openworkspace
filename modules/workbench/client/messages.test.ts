import assert from "node:assert/strict";
import { test } from "node:test";
import { interfaceLanguages } from "@open-workspace/core/localization";
import { argumentsOf, compareCatalogs } from "@open-workspace/intl/messages";
import { categories } from "./activity.ts";
import english from "./messages.ts";
import chinese from "./messages.zh-CN.ts";

test("Workbench's Chinese catalog has every message, with its English source's arguments (GLB-021)", async () => {
  const own = Object.fromEntries(Object.entries(chinese).filter(([id]) => id in english));
  assert.deepEqual(await compareCatalogs(english, own), []);
  // The others translate texts whose English is kept in code: the app's name and what it does.
  for (const [id, text] of Object.entries(chinese).filter(([id]) => !(id in english))) {
    assert.match(id, /^workbench\.(app|kind|template|menu)\./);
    assert.equal((await argumentsOf(text)).size, 0, id);
  }
});

test("every Workbench metric has its labels, explanation and destination in all languages", async () => {
  const ids = categories.flatMap((kind) => {
    const fields = ["stat", "feed", "tab", "noActivity", "counts", "open"];
    if (kind === "tasks" || kind === "chat" || kind === "calendar") fields.push("now");
    return fields.map(field => `workbench.${field}.${kind}`);
  });
  for (const { tag } of interfaceLanguages) {
    const catalog: Record<string, string> = tag === "en-US" ? english : tag === "zh-CN" ? chinese : (await import(`./locales/${tag}.ts`)).default;
    for (const id of ids) assert.ok(catalog[id]?.trim(), tag + " " + id);
  }
});
