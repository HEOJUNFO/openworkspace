import assert from "node:assert/strict";
import { test } from "node:test";
import { interfaceLanguages } from "@open-workspace/core/localization";
import type { DocLayout } from "./doc-layout.ts";
import { startDocument, startSmartDocument } from "./doc-starters.ts";
import { loadDocTexts, loadSmartDocTexts } from "./doc-texts.ts";
import { officeStarters } from "./templates.ts";

// Capture the native blocks requested by the designs without requiring a browser to decode photographs.
function recordingLayout(smart: boolean) {
  const lines: string[] = [];
  const blocks: unknown[] = [];
  function record(role: string): DocLayout["paragraph"] {
    return (text, options) => {
      assert.ok(text.trim() && !/[\r\n]/.test(text), text);
      lines.push(text);
      blocks.push([role, options?.checked, options?.nextPage]);
    };
  }
  const layout: DocLayout = {
    width: smart ? 824 : 666, serif: "Georgia", sans: "Arial",
    label: record("label"), title: record("title"), heading: record("heading"), paragraph: record("paragraph"),
    image: async (name, alt) => record(name)(alt),
    photo: async (name, alt) => () => record(name)(alt),
    banner: (name, alt) => record(name)(alt),
    table(rows, { widths }) {
      blocks.push(["table", rows.length, widths]);
      for (const row of rows) {
        assert.equal(row.length, widths.length);
        for (const cell of row) {
          if (typeof cell === "function") cell();
          else record("cell")(cell);
        }
      }
    },
    finish() { blocks.push("end"); },
  };
  return { layout, lines, blocks };
}

for (const kind of ["doc", "smartdoc"] as const) {
  test(`all ${kind} designs keep paragraphs, tables, pictures, page breaks and tasks across languages`, async () => {
    for (const { id } of officeStarters.filter(template => template.kind === kind)) {
      async function render(locale: string) {
        const { layout, lines, blocks } = recordingLayout(kind === "smartdoc");
        let text: Record<string, Record<string, string>>;
        if (kind === "smartdoc") {
          const catalog = await loadSmartDocTexts(locale);
          await startSmartDocument(layout, id, catalog);
          text = catalog;
        } else {
          const catalog = await loadDocTexts(locale);
          await startDocument(layout, id, catalog);
          text = catalog;
        }
        for (const [field, value] of Object.entries(text[id])) assert.ok(lines.includes(value), `${locale}/${id}.${field}`);
        return { lines, blocks };
      }
      const original = await render("en-US");
      for (const { tag } of interfaceLanguages) {
        if (tag === "en-US") continue;
        const { lines, blocks } = await render(tag);
        assert.deepEqual(blocks, original.blocks, `${tag}/${id}`);
        assert.notDeepEqual(lines, original.lines, `${tag}/${id}`);
        for (const address of original.lines.join(" ").match(/[\w.-]+@[\w.-]*\w/g) ?? []) {
          assert.ok(lines.some(line => line.includes(address)), `${tag}/${id} ${address}`);
        }
      }
    }
  });
}
