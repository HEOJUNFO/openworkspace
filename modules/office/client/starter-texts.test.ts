import assert from "node:assert/strict";
import { test } from "node:test";
import { interfaceLanguages } from "@open-workspace/core/localization";
import { loadBaseTexts } from "./base-texts.ts";
import { loadBoardTexts } from "./board-texts.ts";
import { loadDocTexts, loadSmartDocTexts } from "./doc-texts.ts";
import { officeKinds, type OfficeKind } from "./kinds.ts";
import { loadPdfTexts } from "./pdf-texts.ts";
import { loadSheetTexts } from "./sheet-texts.ts";
import { loadSlideTexts } from "./slide-texts.ts";
import { officeStarters } from "./templates.ts";

type Catalog = Record<string, Record<string, string | string[]>>;

const loaders: Record<OfficeKind, (locale: string) => Promise<Catalog>> = {
  doc: loadDocTexts, smartdoc: loadSmartDocTexts, sheet: loadSheetTexts, slide: loadSlideTexts,
  base: loadBaseTexts, board: loadBoardTexts, pdf: loadPdfTexts,
};

function parameters(text: string) {
  return text.match(/\{\w+\}/g)?.sort() ?? [];
}

for (const kind of officeKinds) {
  test(`each registered ${kind} starter has complete, typed content in every interface language`, async () => {
    const ids = officeStarters.filter(template => template.kind === kind).map(template => template.id);
    assert.equal(ids.length, 20);
    const english = await loaders[kind]("en-US");
    const shared = kind === "sheet" ? ["inventory"] : kind === "base" ? ["views"] : [];
    const keys = [...ids, ...shared].sort();
    for (const { tag } of interfaceLanguages) {
      const texts = await loaders[kind](tag);
      assert.deepEqual(Object.keys(texts).sort(), keys, tag);
      for (const id of keys) {
        const label = `${tag}/${kind}/${id}`;
        const source = english[id];
        const entry = texts[id];
        assert.deepEqual(Object.keys(entry).sort(), Object.keys(source).sort(), label);
        if (tag !== "en-US") assert.notDeepEqual(entry, source, label);
        for (const [field, original] of Object.entries(source)) {
          const key = label + "." + field;
          const value = entry[field];
          assert.equal(Array.isArray(value), Array.isArray(original), key);
          assert.equal([value].flat().length, [original].flat().length, key);
          for (const line of [value].flat()) assert.ok(line.trim(), key);
          assert.deepEqual(parameters(String(value)), parameters(String(original)), key);
        }
      }
    }
  });
}
