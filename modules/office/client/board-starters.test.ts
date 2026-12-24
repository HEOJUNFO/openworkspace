import assert from "node:assert/strict";
import { test } from "node:test";
import { interfaceLanguages } from "@open-workspace/core/localization";
import { formatMessage, loadMessageRuntime } from "@open-workspace/intl/messages";
import { populateBoard } from "./board-starters.ts";
import { loadBoardTexts } from "./board-texts.ts";

// Draw into a recording surface so tests can compare geometry and endpoints without a browser or SDK canvas.
async function draw(id: string, locale: string) {
  const text = await loadBoardTexts(locale);
  const layout: unknown[] = [];
  const captions: string[] = [];
  const node = (kind: string, args: unknown[], caption?: string) => {
    if (caption !== undefined) {
      assert.ok(caption.trim() && !caption.includes("\n"), locale + " " + id);
      captions.push(caption);
    }
    return String(layout.push([kind, ...args]));
  };
  await populateBoard(id, text, (name, color) => {
    node("page", [color], name);
    return {
      week: (pattern, week) => formatMessage(locale, pattern, { week }),
      box: (x, y, w, h, fill, caption, ...style) => node("box", [x, y, w, h, fill, ...style], caption || undefined),
      note: (caption, ...args) => node("note", args, caption),
      label: (caption, ...args) => node("label", args, caption),
      photo: async (...args) => node("photo", args),
      rule: (...args) => node("rule", args),
      connect: (from, to, ...args) => {
        assert.ok(from && to && from !== to);
        return node("connector", [from, to, ...args]);
      },
      group: (title, x, y, w, h, fill, draw) => {
        node("group", [x, y, w, h, fill], title);
        draw();
      },
    };
  });
  assert.ok(captions.length > 1);
  return { layout, captions };
}

test("localized boards keep their editable objects, containers and connector sites", async () => {
  await loadMessageRuntime();
  const english = await loadBoardTexts("en-US");
  for (const id of Object.keys(english)) {
    const sample = await draw(id, "en-US");
    for (const { tag } of interfaceLanguages) {
      const { layout, captions } = await draw(id, tag);
      assert.deepEqual(layout, sample.layout, tag + " " + id);
      assert.equal(captions.length, sample.captions.length, tag + " " + id);
      if (tag !== "en-US") assert.notDeepEqual(captions, sample.captions, tag + " " + id);
    }
  }
});
