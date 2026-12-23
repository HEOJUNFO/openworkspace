import assert from "node:assert/strict";
import { test } from "node:test";
import { interfaceLanguages } from "@open-workspace/core/localization";
import { productLocalization } from "@open-workspace/server-core/localization";
import { highlightDraft } from "./chat-highlights.ts";
import { copilotMessages } from "./run-messages.ts";

test("a highlight localizes only the generated title, column names and source caption", async () => {
  const author = "OpenAI", text = "=A1 + Microsoft Teams", route = "/chat/OW-204";
  const sources = [{
    conversation: "room", message: "OW-204", root: "", thread: undefined, text, revision: 1,
    display: { author, excerpt: text, route, reason: "direct" as const },
  }];
  for (const { tag } of interfaceLanguages) {
    const t = await copilotMessages({ localization: { ...productLocalization, uiLocale: tag } });
    const sheet = highlightDraft("sheet", sources, t);
    const slide = highlightDraft("slide", sources, t);
    assert.ok(sheet.rows && slide.slides && sheet.name, tag);
    assert.ok(sheet.name.endsWith(author), tag);
    assert.equal(slide.name, sheet.name);
    assert.deepEqual(sheet.rows[0], [t("copilot.highlights.author"), t("copilot.highlights.message"), t("copilot.highlights.source")]);
    if (tag !== "en-US") assert.notEqual(sheet.name, "Chat highlights — " + author, tag);
    assert.deepEqual(sheet.rows[1], [author, "'" + text, "#" + route]);
    assert.deepEqual(slide.slides[0], { title: author, body: text, notes: sheet.rows[0][2] + " #" + route });
    assert.equal(highlightDraft("todo", sources, t).title, text);
    assert.equal(highlightDraft("doc", sources, t).text, author + "\n" + text + "\n#" + route);
  }
});
