import type { LocalizationContext } from "@open-workspace/core/localization";
import type { ChatPollView, ChatSurveyView, StandupAnswerEntry } from "@open-workspace/core/space-async";
import { formatters, type Formatters } from "@open-workspace/intl/format";
import { isPlainDate } from "@open-workspace/intl/time";
import { chatMessages } from "./summary-messages.ts";

function percent(display: Formatters, count: number, total: number) {
  return display.number(total ? count / total : 0, { style: "percent", maximumFractionDigits: 0 });
}

export async function pollOpening(question: string, options: readonly string[], localization: LocalizationContext) {
  const t = await chatMessages({ localization });
  const display = formatters(localization);
  return [
    t("chat.poll.open", { question }),
    ...options.map((option, index) => `${display.number(index + 1)}. ${option}`),
  ].join("\n");
}

/** Anonymous and named polls share a public tally without voter names. */
export async function formatPollSummary(
  poll: Pick<ChatPollView, "question" | "options" | "totalVoters" | "anonymous">,
  localization: LocalizationContext,
) {
  const t = await chatMessages({ localization });
  const display = formatters(localization);
  const lines = [t("chat.poll.closed", { question: poll.question })];
  const top = Math.max(0, ...poll.options.map(option => option.count));
  for (const { text, count } of poll.options) {
    const option = t("chat.poll.option", { option: text, count, share: percent(display, count, poll.totalVoters) });
    lines.push(`- ${option}${top && count === top ? " ★" : ""}`);
  }
  lines.push(t(poll.anonymous ? "chat.poll.anonymousTotal" : "chat.poll.total", { count: poll.totalVoters }));
  return lines.join("\n");
}

export async function surveyOpening(title: string, count: number, anonymous: boolean, localization: LocalizationContext) {
  const t = await chatMessages({ localization });
  return [
    t(anonymous ? "chat.survey.anonymous" : "chat.survey.open", { title }),
    t("chat.survey.private", { count }),
  ].join("\n");
}

export async function formatSurveySummary(
  survey: Pick<ChatSurveyView, "title" | "anonymous" | "responseCount" | "compiled" | "overview">,
  localization: LocalizationContext,
) {
  const t = await chatMessages({ localization });
  const display = formatters(localization);
  const lines = [
    t("chat.survey.results", { title: survey.title }),
    t(survey.anonymous ? "chat.survey.anonymousCount" : "chat.survey.count", { count: survey.responseCount }),
  ];
  if (survey.overview?.trim()) lines.push("", survey.overview.trim());
  for (const item of survey.compiled ?? []) {
    lines.push("", `**${item.prompt}**`);
    if (item.kind === "choice") {
      for (const { text, count } of item.choices ?? []) {
        const choice = t("chat.survey.choice", { option: text, count, share: percent(display, count, item.responseCount) });
        lines.push(`- ${choice}`);
      }
      continue;
    }
    if (item.summary?.trim()) lines.push(item.summary.trim());
    // An anonymous survey must never use the named answers, even when the input contains both sets.
    const answers = !survey.anonymous && item.namedTextAnswers?.length
      ? item.namedTextAnswers.map(entry => t("chat.report.answer", { name: entry.respondent, answer: entry.text }))
      : item.textAnswers ?? [];
    for (const answer of answers) lines.push(`- ${answer}`);
    if (!item.summary?.trim() && !answers.length) lines.push(`- ${t("chat.survey.noText")}`);
  }
  return lines.join("\n");
}

export async function standupQuestions(localization: LocalizationContext) {
  const t = await chatMessages({ localization });
  return [t("chat.standup.yesterday"), t("chat.standup.today"), t("chat.standup.blockerQuestion")];
}

// Match whole negative replies only. A sentence describing an obstacle must stay in the report.
const noBlocker = /^(?:none|no|n\/a|nothing|无|没有|暂无|無|沒有|暫無|なし|ありません|없음|없습니다|aucun|aucune|non|rien|nein|keine|ninguno|ninguna|cap|nessuno|não|nenhum|нет|нет препятствий|brak|nie|žiadne|tidak|tidak ada|không|không có|لا|لا يوجد|لا توجد|خیر|ندارم|نیست)[.!。！]?$/iu;

export async function formatStandupDigest(
  input: {
    date: string;
    entries: readonly { name: string; answers: readonly StandupAnswerEntry[]; blockers?: string }[];
    missing: readonly string[];
    overview?: string;
  },
  localization: LocalizationContext,
) {
  const t = await chatMessages({ localization });
  const display = formatters(localization);
  const date = isPlainDate(input.date) ? display.plainDate(input.date, { dateStyle: "medium" }) : input.date;
  const lines = [t("chat.standup.title", { date })];
  if (input.overview?.trim()) lines.push("", input.overview.trim());
  if (!input.entries.length) lines.push("", t("chat.standup.empty"));

  const blockers: string[] = [];
  const question = t("chat.standup.blockerQuestion");
  for (const entry of input.entries) {
    lines.push("", `**${entry.name}**`);
    for (const item of entry.answers) {
      if (item.answer.trim()) lines.push(`- ${t("chat.report.answer", { name: item.question, answer: item.answer.trim() })}`);
    }
    const explicit = entry.blockers?.trim();
    const answer = explicit && !noBlocker.test(explicit) ? explicit : entry.answers.find(item =>
      item.question === question || /\bblockers?\b|阻塞|卡点|卡點/iu.test(item.question))?.answer.trim();
    if (answer && !noBlocker.test(answer)) {
      blockers.push(t("chat.report.answer", { name: entry.name, answer }));
    }
  }
  if (blockers.length) {
    lines.push("", t("chat.standup.blockers"), ...blockers.map(blocker => `- ${blocker}`));
  }
  if (input.missing.length) {
    lines.push("", t("chat.standup.missing", { names: display.list([...input.missing]) }));
  }
  return lines.join("\n");
}
