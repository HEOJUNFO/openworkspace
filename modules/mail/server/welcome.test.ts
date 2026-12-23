import assert from "node:assert/strict";
import { test } from "node:test";
import { interfaceLanguages } from "@open-workspace/core/localization";
import { productLocalization } from "@open-workspace/server-core/localization";
import { welcomeMessage } from "./welcome.ts";

test("the welcome uses the recipient’s language, role and original workspace links (GLB-021)", async () => {
  const page = "https://example.test";
  const workspace = "team/a";
  const english = await welcomeMessage(page, workspace, false);
  for (const { tag } of interfaceLanguages) {
    const reader = { ...productLocalization, uiLocale: tag };
    const member = await welcomeMessage(page, workspace, false, reader);
    const admin = await welcomeMessage(page, workspace, true, reader);
    assert.equal(member.language, tag);
    assert.ok(member.subject.includes("Open Workspace"), tag);
    assert.equal(member.subject, admin.subject);
    assert.notEqual(member.text, admin.text);
    if (tag !== "en-US") {
      assert.notEqual(member.subject, english.subject);
      assert.ok(!member.text.includes("I'm your Workspace Agent."), tag);
    }
    for (const path of ["guide", "people", "home"]) {
      const url = page + "/#/first-day/team%2Fa/" + path;
      assert.ok(member.text.includes(url) && admin.text.includes(url), tag);
    }
    if (tag === "ja-JP") {
      assert.ok(admin.text.includes("同僚を招待"));
      assert.ok(member.text.includes("同僚を探す"));
    }
  }
});
