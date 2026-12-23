import assert from "node:assert/strict";
import { test } from "node:test";
import { interfaceLanguages } from "@open-workspace/core/localization";
import { resolvedCardKinds } from "@open-workspace/core/resource-links";
import { cardKindFromFileKind, formatCardPreview } from "./resource-cards.ts";
import { chatTextsFor } from "./summary-messages.ts";

test("every card kind is localized for the reader without revealing an unavailable title (CHAT-138)", async () => {
  const ref = { workspace: "default", type: "drive.file", id: "file" };
  const name = "OpenAI {name}";
  for (const { tag } of interfaceLanguages) {
    const t = await chatTextsFor(tag);
    for (const kind of resolvedCardKinds) {
      const preview = formatCardPreview({
        state: "ok", ref, kind, name, owner: { id: "ada", name: "Ada", isCaller: false },
        activity: { savedAt: 1 }, reader: { role: "viewer", canShare: false, canManage: false }, summarize: false,
      }, t);
      assert.equal(preview.snippet, "[" + t(`chat.cardKind.${kind}`) + "] " + name);
      assert.equal(cardKindFromFileKind(kind), kind);
      if (kind === "pdf") assert.equal(preview.snippet, "[PDF] " + name);
    }
    const hidden = formatCardPreview({ state: "trashed", ref, name }, t);
    assert.deepEqual(hidden, formatCardPreview({ state: "restricted", ref }, t));
    assert.deepEqual(hidden.card, { state: "restricted" });
    assert.ok(!hidden.snippet.includes(name));
    if (tag === "ja-JP") assert.equal(hidden.snippet, "ファイルを共有しました");
  }
  assert.equal(cardKindFromFileKind("constructor"), "upload");
});
