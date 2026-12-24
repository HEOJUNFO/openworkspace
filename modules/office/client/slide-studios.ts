import type { SlideTexts } from "./slide-texts";
import { ShapeTypeEnum } from "@univerjs-pro/engine-shape";
import { presentation } from "./slide-pages";

export async function evergreen({ evergreen: t }: SlideTexts) {
  const deck = presentation({
    name: t.series, paper: "#eff2e6", ink: "#263b29", accent: "#ec8036", tint: "#d4e1c4", face: "Arial",
  });
  const cover = deck.start(t.name, "#bac6a1", t.notes);
  await cover.photo("moss", 0, 0, 960, 540);
  cover.shape(0, 0, 431, 185, "#203726");
  cover.text(t.title[0], 26, 12, 371, 47, { bold: true, color: "#fffaf5" });
  cover.text(t.title[1], 26, 80, 377, 47, { bold: true, color: "#fffaf5" });
  cover.shape(555, 440, 405, 100, "#f0f1df");
  cover.text(t.subtitle, 585, 470, 344, 16, { color: "#203726", bold: true });

  deck.grid(t.risks, [
    [t.access, t.survey, t.wet],
    [t.plants, t.transit, t.substitute],
    [t.people, t.shifts, t.recruit],
    [t.signs, t.deadline, t.local],
  ], t.riskNotes);
  deck.bars(t.delays, t.lost, [
    [t.paths, 8, t.eight],
    [t.order, 4, t.four],
    [t.map, 2, t.two],
    [t.roster, 1, t.one],
  ], t.finding, t.chartNotes);
  deck.list(t.responses, [t.trigger, t.action, t.owner], [
    [t.rain, t.backup, "Tao"],
    [t.late, t.alternatives, "Ana"],
    [t.vacancies, t.call, "Ravi"],
    [t.missing, t.guide, "Nora"],
  ], t.tableNotes);
  await deck.feature(t.walk, "garden", t.decision, [t.check, t.record, t.agree], t.closeNotes, true);
  return deck.pages;
}

export async function silverprint({ silverprint: t }: SlideTexts) {
  const deck = presentation({
    name: t.series, paper: "#f5f4f2", ink: "#171717", accent: "#827b70", tint: "#e2dfda", face: "Georgia",
  });
  const cover = deck.start(t.name, "#faf9f5", t.notes);
  cover.shape(44, 72, 870, 1, "#242424");
  cover.text("East Bank", 42, 25, 325, 15, { face: "Georgia", italic: true });
  cover.text(t.kicker, 645, 30, 281, 11, { bold: true });
  await cover.photo("cast", 582, 101, 329, 392);
  cover.text(t.title[0], 37, 155, 512, 63, { face: "Georgia", bold: true });
  cover.text(t.title[1], 37, 240, 511, 63, { face: "Georgia", italic: true });
  cover.text(t.subtitle, 42, 444, 492, 16);

  await deck.feature(t.corner, "facade", t.exterior, [t.frame[0], t.frame[1], t.dusk], t.exteriorNotes, true);
  await deck.strip(t.building, [
    ["council", t.table, t.window],
    ["cast", t.portrait, t.available],
  ], t.portraitNotes);
  await deck.feature(t.conversation, "council", t.interior, [t.quiet, t.forward, t.hand], t.interiorNotes);
  deck.close(t.action, t.prints, t.contact, t.closeNotes);
  return deck.pages;
}

export async function millinery({ millinery: t }: SlideTexts) {
  const deck = presentation({
    name: t.series, paper: "#231716", ink: "#fff1e8", accent: "#ef8955", tint: "#532d24", face: "Georgia",
  });
  const cover = deck.start(t.name, "#a85439", t.notes);
  await cover.photo("milliner", 0, 0, 960, 540);
  const white = { color: "#fff9ec", bold: true };
  cover.text(t.kicker, 41, 220, 466, 13, white);
  cover.text("NOA ELLIS", 35, 259, 549, 58, white);
  cover.text(t.subtitle, 40, 373, 523, 19, { color: white.color, face: "Georgia", italic: true });

  await deck.feature(t.silhouette, "swatch", t.practice, [t.outline, t.paper[0], t.paper[1]], t.practiceNotes);
  await deck.strip(t.collaborations, [
    ["concert", t.suite, t.costume],
    ["fashion", t.rose, t.styling],
    ["milliner", t.afterglow, t.felt],
  ], t.portfolioNotes);
  deck.list(t.commission, [t.stage, t.decision, t.when], [
    [t.talk, t.setting, t.start],
    [t.fitting, t.materials, t.middle],
    [t.delivery, t.piece, t.end],
  ], t.tableNotes);
  await deck.feature(t.action, "milliner", t.visit, [t.request[0], t.request[1], "noa@millinery.example"], t.closeNotes, true);
  return deck.pages;
}

export async function plotline({ plotline: t }: SlideTexts) {
  const deck = presentation({
    name: t.series, paper: "#fff1e6", ink: "#401a22", accent: "#e16844", tint: "#f4d1c7", face: "Georgia",
  });
  const cover = deck.start(t.name, "#fff1e6", t.notes);
  const ink = "#401a22", coral = "#de775a";
  cover.dot(8, 11, 76, "#f8d6c4");
  cover.dot(554, 93, 393, "#f9d8c4");
  cover.text(t.title[0], 39, 150, 524, 49, { face: "Georgia", bold: true, color: ink });
  cover.text(t.title[1], 39, 222, 514, 49, { face: "Georgia", bold: true, color: ink });
  cover.text(t.subtitle, 43, 362, 488, 16, { color: ink });
  cover.shape(646, 111, 210, 153, ink);
  cover.shape(651, 116, 200, 145, "#fffdf4");
  [0, 1, 2].forEach(i => cover.shape(678, 148 + i * 19, i === 2 ? 70 : 135, 4, ink));
  cover.shape(596, 221, 311, 158, ink, ShapeTypeEnum.RoundRect);
  cover.shape(604, 230, 295, 140, "#75909a", ShapeTypeEnum.RoundRect);
  cover.shape(610, 216, 283, 20, ink);
  cover.dot(727, 214, 41, coral);
  [0, 1].forEach(row => {
    for (let col = 0; col < 8; col++) cover.dot(628 + col * 33, 271 + row * 32, 22, "#fffdf4");
  });
  cover.shape(672, 339, 161, 16, ink, ShapeTypeEnum.RoundRect);

  await deck.feature(t.key, "reading", t.read, t.passage, t.readingNotes);
  deck.grid(t.clue, [
    [t.first, t.home, t.enter],
    [t.hint, t.hiding[0], t.hiding[1]],
    [t.second, t.leave, t.returnKey],
    [t.test, t.again, t.details],
  ], t.gridNotes);
  deck.list(t.exercise, [t.time, t.task, t.format], [
    [t.five, t.choose, t.solo],
    [t.eight, t.write, t.solo],
    [t.seven, t.ask, t.pairs],
    [t.five, t.revise, t.solo],
  ], t.tableNotes);
  deck.close(t.action, t.lines, t.next, t.closeNotes);
  return deck.pages;
}
