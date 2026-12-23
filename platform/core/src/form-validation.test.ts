import assert from "node:assert/strict";
import { test } from "node:test";
import { validateAndComputeFormValues } from "./approvals.ts";
import { validationMessages } from "./form-validation.ts";
import { validateQuestionAnswer, type FormQuestion } from "./forms.ts";
import { interfaceLanguages } from "./localization.ts";

test("Forms and Approvals validate in the reader's language without translating user labels, errors or data", () => {
  const title = "OpenAI / Microsoft Teams (OW-204)";
  const question: FormQuestion = { id: "email", sectionId: "one", order: 0, type: "email", title, required: true };
  for (const { tag } of interfaceLanguages) {
    const t = validationMessages(tag);
    assert.deepEqual(Object.keys(t).sort(), Object.keys(validationMessages()).sort());
    if (tag !== "en-US") assert.notEqual(t.email(title), validationMessages().email(title), tag);
    const invalid = validateQuestionAnswer(question, "invalid", tag);
    assert.deepEqual(invalid.issues, [{ questionId: question.id, message: t.email(title) }], tag);
    assert.ok(invalid.issues[0].message.includes(title));
    const approval = validateAndComputeFormValues({ fields: [{ id: "email", type: "email", label: title, required: true }] }, { email: "invalid" }, tag);
    assert.deepEqual(approval.fieldErrors, [{ fieldId: "email", message: t.email(title) }], tag);
    const validation = { pattern: "@example.com$", patternMessage: "Use OpenAI SSO" };
    assert.equal(validateQuestionAnswer({ ...question, validation }, "a@example.org", tag).issues[0].message, validation.patternMessage);
    assert.equal(validateQuestionAnswer(question, "a@example.com", tag).value, "a@example.com");
    assert.ok(t.date(title).includes("YYYY-MM-DD"));
    assert.ok(t.time(title).includes("HH:MM"));
    assert.ok(t.currencyCode(title, "USD").includes("USD"));
    assert.ok(t.unknownColumn(title, "OW-1", "OW-2").includes("OW-2"));
  }
  assert.equal(validationMessages("zh-Hant-HK"), validationMessages("zh-HK"));
  assert.equal(validationMessages("ja"), validationMessages("ja-JP"));
  assert.equal(validationMessages("xx"), validationMessages());
});
