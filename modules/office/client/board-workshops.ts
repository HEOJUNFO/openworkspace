import { ink, notes, paper, type Surface } from "./board-surface.ts";
import type { BoardTexts } from "./board-texts.ts";

export async function sailboat(s: Surface, { sailboat: t }: BoardTexts) {
  const { box, photo, label, note } = s;
  const navy = "#103565";
  label(t.title, 34, 16, 760, 42, navy, true);
  label(t.intro, 793, 55, 330, 11, navy, true);
  await photo("sails", 371, 128, 418, 394);
  box(371, 522, 418, 120, navy);
  label(t.destination, 391, 537, 360, 11, "#9de7d6", true);
  label(t.invite, 391, 568, 390, 20, paper, true);
  const topics = [
    [t.wind, t.momentum, t.demos, t.reviews],
    [t.sun, t.highlight, t.signup, t.thanks],
    [t.anchor, t.obstacle, t.trackers, t.briefs],
    [t.rocks, t.risk, t.holiday, t.imports],
  ];
  topics.forEach(([name, prompt, a, b], i) => {
    const x = i % 2 ? 830 : 36, y = i < 2 ? 131 : 405;
    label(name, x, y, 280, 23, navy, true);
    label(prompt, x, y + 50, 292, 14, navy);
    note(a, x + 4, y + 99, notes[i], 129, 108);
    note(b, x + 150, y + 117, notes[i], 129, 108);
  });
}

export function blackbox(s: Surface, { blackbox: t }: BoardTexts) {
  const { box, label, rule, note } = s;
  const amber = "#ff9342";
  label(t.title, 30, 8, 695, 58, paper, true);
  label(t.incident, 748, 37, 390, 13, amber, true);
  label(t.prompt, 748, 74, 385, 12, paper);
  const times = [
    ["09.12", t.trigger, t.cache, t.changes, t.peak],
    ["09.15", t.signal, t.errors, t.orders, t.alert],
    ["09.24", t.impact, t.retries, t.chats, t.notice],
    ["09.31", t.response, t.undo, t.ops, t.rollback],
    ["09.48", t.recovery, t.cart, t.queue, t.refunds],
  ];
  const points = [218, 187, 133, 162, 225];
  times.forEach(([time, title, fact, source, action], i) => {
    const x = 40 + i * 218;
    if (i) rule(x - 213, points[i - 1], x + 5, points[i], amber, 3);
    box(x, points[i] - 5, 10, 10, amber, "", 12, ink, "ellipse");
    label(time, x - 4, 240, 190, 12, amber, true);
    label(title, x - 5, 271, 200, 21, paper, true);
    note(fact, x, 339, "#f6f5f1", 195, 74);
    note(source, x, 424, "#e0dfda", 195, 74);
    note(action, x, 509, i === 3 ? amber : "#ffde91", 195, 88);
  });
  label(t.followup, 34, 621, 1060, 15, paper);
}

export async function climb(s: Surface, { climb: t }: BoardTexts) {
  const { box, photo, label, note } = s;
  const pine = "#074d3f";
  label(t.title, 30, 20, 480, 41, pine, true);
  label(t.intro, 34, 106, 470, 15, pine);
  await photo("ascent", 526, 36, 594, 399);
  const plan = [
    ["01", t.camp, t.hikers, t.july],
    ["02", t.ridge, t.trail, t.august],
    ["03", t.summit, t.locals, t.september],
  ];
  plan.forEach(([n, title, aim, date], i) => {
    const y = 178 + i * 89;
    box(40, y, 57, 57, pine, n, 15, paper, "ellipse");
    label(title, 113, y - 3, 240, 17, pine, true);
    label(aim, 113, y + 32, 240, 13);
    label(date, 360, y + 10, 157, 12, pine, true);
  });
  [t.help, t.obstacles, t.success].forEach((q, i) => {
    const x = 38 + i * 366;
    label(q, x - 4, 470, 340, 17, pine, true);
    note([t.partners, t.permits, t.visits][i], x, 523, notes[i], 157, 109);
    note([t.trials, t.signal, t.walks][i], x + 170, 523, notes[i], 157, 109);
  });
}

export function interviews(s: Surface, { interviews: t }: BoardTexts) {
  const { box, label, note } = s;
  label(t.title, 34, 25, 750, 36, ink, true);
  label(t.intro, 837, 55, 330, 12, ink, true);
  box(38, 114, 1084, 64, ink, t.purpose, 18, paper);
  const columns = [
    [t.before, t.break, t.receipts, t.busy, t.totals, t.deadline],
    [t.quotes, t.wording, t.late, t.guess, t.scan, t.minute],
    [t.criteria, t.outcome, t.setup, t.offline, t.log, t.trust],
  ];
  columns.forEach(([name, question, ...cards], i) => {
    const x = 38 + i * 366;
    box(x, 194, 352, 373, paper);
    label(name, x + 16, 209, 320, 20, ink, true);
    label(question, x + 16, 252, 322, 13);
    cards.forEach((text, j) => note(text, x + 20 + j % 2 * 162, 301 + Math.floor(j / 2) * 122, notes[[5, 2, 1][i]], 149, 104));
  });
  box(38, 585, 1084, 64, "#b4ebde", t.test, 16);
}

export async function festival(s: Surface, { festival: t }: BoardTexts) {
  const { box, label, note, photo } = s;
  const blue = "#193775";
  box(398, 31, 364, 602, blue);
  label(t.title, 420, 60, 328, 30, paper, true);
  label(t.intro, 425, 127, 312, 11, "#ffcf58", true);
  await photo("circus", 398, 182, 364, 268);
  label(t.vote, 423, 478, 306, 20, paper, true);
  for (let i = 0; i < 8; i++) box(427 + i * 39, 547, 24, 24, i < 4 ? "#ffce3a" : "#f56ca0", "", 12, ink, "ellipse");
  const acts = [
    [t.encore, t.keep, t.sunset, t.vendors],
    [t.break, t.delay, t.bags, t.merch],
    [t.cut, t.drop, t.tickets, t.bands],
    [t.next, t.experiment, t.silent, t.kids],
  ];
  acts.forEach(([title, hint, a, b], i) => {
    const x = i % 2 ? 800 : 36, y = i < 2 ? 31 : 342;
    box(x, y, 325, 58, ["#d62f67", "#f9bf2d", "#7149b1", "#ef6335"][i], title, 18, i === 1 ? ink : paper);
    label(hint, x, y + 76, 321, 14);
    note(a, x, y + 132, notes[i + 1], 151, 129);
    note(b, x + 171, y + 145, notes[i + 1], 151, 129);
  });
}
