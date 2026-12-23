import assert from "node:assert/strict";
import { test } from "node:test";
import { interfaceLanguages } from "@open-workspace/core/localization";
import { productLocalization } from "@open-workspace/server-core/localization";
import { formatPollSummary, formatStandupDigest, formatSurveySummary, pollOpening, standupQuestions, surveyOpening } from "./space-async-messages.ts";
import { chatMessages, roomLocalization } from "./summary-messages.ts";

test("formatters produce concise summaries and never include identities for anonymous surveys", async () => {
  const pollText = await formatPollSummary({
    question: "Lunch?",
    options: [{ index: 0, text: "Pizza", count: 2 }, { index: 1, text: "Sushi", count: 1 }],
    totalVoters: 3,
    anonymous: true,
  }, productLocalization);
  assert.match(pollText, /Poll closed/);
  assert.match(pollText, /Pizza: 2 votes \(67%\) ★/);
  assert.match(pollText, /anonymous poll/);

  const surveyText = await formatSurveySummary({
    title: "Retro",
    anonymous: true,
    responseCount: 2,
    compiled: [
      { questionId: "q1", prompt: "Mood?", kind: "choice", responseCount: 2, choices: [{ index: 0, text: "Good", count: 2 }] },
      { questionId: "q2", prompt: "Improve?", kind: "text", responseCount: 2, textAnswers: ["Faster CI", "Clearer specs"] },
    ],
  }, productLocalization);
  assert.match(surveyText, /Survey results.*Retro/);
  assert.match(surveyText, /Good: 2 \(100%\)/);
  assert.match(surveyText, /Faster CI/);

  const standupText = await formatStandupDigest({
    date: "2026-12-07",
    entries: [{ name: "Ada", answers: [{ question: "Today", answer: "Ship CA7" }, { question: "Any blockers?", answer: "Waiting on review" }] }],
    missing: ["Bob"],
  }, productLocalization);
  assert.match(standupText, /Daily stand-up · Dec 7, 2026/);
  assert.match(standupText, /\*\*Blockers\*\*/);
  assert.match(standupText, /Ada: Waiting on review/);
  assert.match(standupText, /\*\*Not checked in\*\*: Bob/);
});

test("room updates preserve titles, keep anonymous answers private and localize seeded stand-up questions", async () => {
  const title = "匿名 Microsoft Teams · OW-204";
  for (const { tag } of interfaceLanguages) {
    const localization = roomLocalization({ uiLocale: tag, timeZone: "Asia/Tokyo" });
    const t = await chatMessages({ localization });
    const opening = await pollOpening(title, ["OpenAI", "Microsoft"], localization);
    assert.ok(opening.includes(title) && opening.includes("OpenAI"), tag);
    assert.equal(opening.includes("**Poll**"), tag === "en-US", tag);
    const tally = await formatPollSummary({
      question: title, options: [{ index: 0, text: "OpenAI", count: 0 }], totalVoters: 0, anonymous: true,
    }, localization);
    assert.ok(tally.includes(title) && !tally.includes("NaN") && !tally.includes("★"), tag);
    for (const anonymous of [true, false]) {
      const survey = await surveyOpening(title, 1, anonymous, localization);
      assert.ok(survey.includes(title), tag);
      const summary = await formatSurveySummary({
        title, anonymous, responseCount: 1,
        compiled: [{
          questionId: "q", kind: "text", prompt: title, responseCount: 1,
          textAnswers: ["OpenAI"], namedTextAnswers: [{ respondent: "PrivateName", text: "OpenAI" }],
        }],
      }, localization);
      assert.ok(summary.startsWith(t("chat.survey.results", { title })), tag);
      assert.equal(summary.includes("PrivateName"), !anonymous, tag);
      assert.ok(summary.includes("OpenAI"), tag);
    }
    const questions = await standupQuestions(localization);
    assert.equal(questions.length, 3);
    assert.equal(questions.includes("Any blockers?"), tag === "en-US", tag);
    const digest = await formatStandupDigest({
      date: "2026-12-07", entries: [{ name: "Ada", answers: [{ question: questions[2], answer: "OW-204" }] }],
      missing: ["Bob", "Carol"],
    }, localization);
    assert.ok(digest.includes(t("chat.standup.blockers")) && digest.includes("OW-204"), tag);
  }
});

test("a negative answer to the saved stand-up question is not reported as a blocker", async () => {
  const localization = roomLocalization({ uiLocale: "de-DE", timeZone: "Europe/Berlin" });
  const [, , question] = await standupQuestions(localization);
  const digest = await formatStandupDigest({
    date: "2026-12-07", entries: [{ name: "Ada", answers: [{ question, answer: "Keine." }] }], missing: [],
  }, localization);
  assert.ok(digest.includes("Keine."));
  assert.ok(!digest.includes("**Hindernisse**"));
});
