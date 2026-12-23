import assert from "node:assert/strict";
import { test } from "node:test";
import type { ExecutionContext } from "@open-workspace/core/context";
import { interfaceLanguages } from "@open-workspace/core/localization";
import { spaceMeetingPlanner } from "./space-meetings.ts";

const ctx: ExecutionContext = {
  workspace: "default", role: "member", actor: { id: "ada", name: "Ada", kind: "person" }, scopes: ["read"], channel: "http", requestId: "r1",
};

test("spaceMeetingPlanner finds up to three common openings across time zones without reading event titles", async () => {
  const planner = spaceMeetingPlanner();
  const slots = await planner.proposeSlots(ctx, {
    from: Date.parse("2026-12-07T00:00:00Z"),
    to: Date.parse("2026-12-11T23:59:00Z"),
    durationMinutes: 30,
    people: [
      { person: "ada", timeZone: "America/New_York", busy: [] },
      { person: "carol", timeZone: "Europe/London", busy: [{ start: Date.parse("2026-12-07T14:00:00Z"), end: Date.parse("2026-12-07T14:30:00Z") }] },
    ],
  });
  assert.equal(slots.length, 3);
  assert.equal(slots[0].start, "2026-12-07T14:30:00.000Z");
});

test("spaceMeetingPlanner drafts agenda using model when ready and falls back cleanly otherwise", async () => {
  const fallback = spaceMeetingPlanner();
  const drafted = await fallback.draftAgenda(ctx, {
    title: "Launch review",
    messages: [{ author: "Ada", text: "Check rollout blockers before Friday." }],
  });
  assert.equal(drafted.title, "Launch review");
  assert.equal(drafted.agenda, "• Check rollout blockers before Friday.");

  const withModel = spaceMeetingPlanner({
    models: {
      available: async () => ({ state: "ready" }),
      generate: async () => ({
        text: "",
        output: { title: "Launch checklist sync", agenda: ["Confirm rollout blockers", "Assign owners"] },
        usage: { inputTokens: 10, outputTokens: 10 },
      }) as never,
    },
  });
  const modelDraft = await withModel.draftAgenda(ctx, {
    messages: [{ author: "Ada", text: "Check rollout blockers before Friday." }],
  });
  assert.equal(modelDraft.title, "Launch checklist sync");
  assert.equal(modelDraft.agenda, "• Confirm rollout blockers\n• Assign owners");
});

test("meeting agenda fallback uses the requested language and keeps a supplied title and thread text intact", async () => {
  const planner = spaceMeetingPlanner();
  const title = "OpenAI + Microsoft Teams (OW-204)";
  const english = await planner.draftAgenda(ctx, { messages: [], language: "en-US" });
  for (const { tag: language } of interfaceLanguages) {
    const draft = await planner.draftAgenda(ctx, { messages: [], language });
    if (language !== "en-US") {
      assert.notEqual(draft.title, english.title, language);
      assert.notEqual(draft.agenda, english.agenda, language);
    }
    const named = await planner.draftAgenda(ctx, { messages: [], title, language });
    assert.equal(named.title, title);
    assert.ok(named.agenda.includes(title), language);
    const original = await planner.draftAgenda(ctx, { messages: [{ author: "Ada", text: title }], language });
    assert.equal(original.agenda, "• " + title);
  }
});

test("meeting agenda generation sends the resolved language and formats separate items without rewriting names", async () => {
  const planner = spaceMeetingPlanner({
    models: {
      available: async () => ({ state: "ready" }),
      generate: async input => {
        const payload = JSON.parse(String(input.messages[1].content));
        assert.equal(payload.language, "fr-FR");
        assert.equal(payload.languageName, "Français");
        return {
          text: "", usage: { inputTokens: 10, outputTokens: 12 },
          output: { title: "Test", agenda: ["• Tester OpenAI", "Confirmer Microsoft Teams pour OW-204"] },
        } as never;
      },
    },
  });
  const draft = await planner.draftAgenda(ctx, {
    language: "fr", title: "Univer", messages: [{ author: "Ada", text: "QA" }],
  });
  assert.equal(draft.title, "Univer");
  assert.equal(draft.agenda, "• Tester OpenAI\n• Confirmer Microsoft Teams pour OW-204");
});
