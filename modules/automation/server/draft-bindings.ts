import type { FlowPlan, FlowPlanStep } from "@open-workspace/automation-contracts/ai";
import { valueOf } from "@open-workspace/automation-contracts/expression";
import { calendarOccurrenceDue } from "@open-workspace/core/calendar-occurrence";
import { allMeetings, calendarDays, chineseMeetingOffset, chineseSchedule, dayRange, primaryCalendar, threadSubject } from "./starter-words.zh-CN.ts";

/** Only a single whole day can supply both bounds. Keep ranges and partial days for the planner. */
export function calendarDay(description: string) {
  if (dayRange.test(description) || /\b(from .+ to|between|morning|afternoon|evening|next \d+|last \d+)\b/i.test(description)) return;
  const words: string[] = description.toLowerCase().match(/[a-z]+/g) ?? [];
  const days = (Object.keys(calendarDays) as (keyof typeof calendarDays)[]).filter(day =>
    calendarDays[day].test(description) || words.includes(day));
  return days.length === 1 ? days[0] : undefined;
}

export function dayInputs(day: keyof typeof calendarDays) {
  const bound = (edge: string) => valueOf([{ variable: "workflow", path: ["input", "schedule", day, edge] }]);
  return { from: bound("start"), to: bound("end") };
}

/** Read only the trigger clause. Numbers in later actions must never change the deadline. */
export function meetingRequest(description: string) {
  const clause = description.split(/[,，。;；\n]/, 1)[0];
  const match = /\b(\d+)\s+(minutes?|hours?)\s+(before|after)\b[^,]{0,40}\b(?:meetings?|events?)\s+(starts?|ends?)\b/i.exec(clause);
  const offset = match ? {
    anchor: /^end/i.test(match[4]) ? "end" as const : "start" as const,
    minutes: Number(match[1]) * (/hour/i.test(match[2]) ? 60 : 1) * (/before/i.test(match[3]) ? -1 : 1),
  } : chineseMeetingOffset(clause);
  return {
    offset,
    primary: primaryCalendar.test(clause) || /\b(?:primary|my default) calendar\b/i.test(clause),
    every: allMeetings.test(clause) || /\b(?:each|every|all) (?:meetings?|events?)\b/i.test(clause),
  };
}

/** A thread may include replies with a different subject. Bind only reads of the current message in its own loop. */
function bindMessage(steps: FlowPlanStep[], threads: ReadonlySet<string>) {
  const visible = new Set(threads);
  function bind(value: string) {
    return value.replace(/^(\s*(?:\$\{\s*)?)\$context\.(\w+)\.(?:messages\[0\]\.)?subject(?=\s*(?:\}|\||==|!=|$))/, (original, prefix, name) =>
      visible.has(name) ? prefix + "($context." + name + ".messages | map(select(.id == $item)) | .[0].subject)" : original);
  }
  for (const step of steps) {
    if (step.kind === "checkIf") {
      step.when = bind(step.when);
      bindMessage(step.yes.steps, visible);
      bindMessage(step.otherwise.steps, visible);
    } else if (step.kind === "step") {
      const input = step.input;
      if (!input) continue;
      for (const [field, value] of Object.entries(input)) {
        if (typeof value === "string" && value.trim().startsWith("${")) input[field] = bind(value);
      }
      if (step.function.split(":")[0] === "mail.thread.get" && typeof input.message === "string" && /^\$\{\s*\$item\s*\}$/.test(input.message)) {
        visible.add(step.name);
      }
    }
  }
}

/** A single unescaped string in a model-written comparison may use SQL-style quotes. */
export function conditionText(source: string) {
  if (source.includes('"') || source.includes("\\")) return source;
  return source.replace(/^(.*(?:==|!=|\bcontains\()\s*)'([^']*)'(\s*\)?\s*\}?\s*)$/, (_match, before, text, after) =>
    before + JSON.stringify(text) + after);
}

export function bindDraft(plan: FlowPlan, description: string, flat: FlowPlanStep[]) {
  const { starter } = plan;
  if (starter.kind === "schedule") {
    starter.cron = chineseSchedule(description) ?? starter.cron;
    if (starter.timeZone === "UTC" && !/\b(?:UTC|GMT)\b/i.test(description)) delete starter.timeZone;
    const day = calendarDay(description);
    const lists = flat.filter((step): step is Extract<FlowPlanStep, { kind: "step" }> => step.kind === "step" && step.function.split(":")[0] === "calendar.event.list");
    if (day && lists.length === 1) lists[0].input = { ...lists[0].input, ...dayInputs(day) };
  }
  if (starter.kind !== "event") return;
  if (starter.event === "mail.message.arrived" && !threadSubject.test(description) && !/\b(?:thread|conversation)(?:'s)? subject\b/i.test(description)) {
    for (const step of flat) {
      if (step.kind === "forEach" && /^(?:\$\{\s*)?\$workflow\.input\[0\]\.data\.messages(?:\s*\})?$/.test(step.in)) bindMessage(step.steps, new Set());
    }
  }
  if (starter.event === calendarOccurrenceDue.type) {
    const request = meetingRequest(description);
    if (request.offset) starter.calendarOffset = { ...starter.calendarOffset, ...request.offset };
    // A primary-calendar alias is redundant here. Never remove filters on a particular event or its data.
    if (request.primary && starter.where && Object.keys(starter.where).length === 1 && starter.where.calendar === "primary") {
      delete starter.where;
    }
    if (request.every && starter.calendarOffset && starter.calendarOffset.event === undefined) starter.calendarOffset.event = null;
  }
}
