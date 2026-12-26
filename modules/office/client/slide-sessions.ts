import type { SlideTexts } from "./slide-texts";
import { presentation } from "./slide-pages";

export async function incident({ incident: t }: SlideTexts) {
  const deck = presentation({
    name: t.series, paper: "#fff9f5", ink: "#201f22", accent: "#d62517", tint: "#ffe0da", face: "Arial",
  });
  const cover = deck.start(t.name, "#d52216", t.notes);
  await cover.photo("desk", 416, 0, 544, 540);
  cover.shape(415, 0, 126, 107, "#d52216");
  cover.shape(415, 429, 202, 111, "#d52216");
  cover.shape(812, 339, 148, 201, "#d52216");
  const white = { color: "#ffffff", bold: true };
  cover.text(t.kicker, 29, 37, 363, 12, white);
  cover.text(t.title[0], 25, 238, 386, 51, white);
  cover.text(t.title[1], 25, 311, 386, 51, white);
  cover.text(t.subtitle, 30, 446, 371, 19, white);

  await deck.metrics(t.impact, "desk", [t.minutes, "614", "0"], [t.window, t.delayed, t.lost], t.impactNotes);
  deck.list(t.timeline, [t.time, t.change, t.lead], [
    ["09:08", t.queue, t.operations],
    ["09:14", t.report, t.support],
    ["09:26", t.pool, t.platform],
    ["09:45", t.sent, t.operations],
  ], t.tableNotes);
  deck.grid(t.analysis, [
    [t.trigger, t.capacity[0], t.capacity[1]],
    [t.blindSpot, t.errors, t.backlog],
    [t.recovery, t.restore, t.drain],
    [t.prevention, t.alert, t.test],
  ], t.gridNotes);
  deck.close(t.action, t.notice, t.owner, t.closeNotes);
  return deck.pages;
}

export async function offsite({ offsite: t }: SlideTexts) {
  const deck = presentation({
    name: t.series, paper: "#20232a", ink: "#f9f8ed", accent: "#93de77", tint: "#303c59", face: "Arial",
  });
  const cover = deck.start(t.name, "#1e2229", t.notes);
  await cover.photo("council", 402, 0, 558, 540);
  cover.shape(0, 369, 602, 171, "#1e2229");
  cover.dot(41, 35, 99, "#fffdf2");
  cover.dot(151, 35, 99, "#4a86f4");
  cover.dot(41, 145, 99, "#ade982");
  const chalk = { color: "#f9f8ed", bold: true };
  cover.text(t.kicker, 40, 298, 358, 12, chalk);
  cover.text(t.title[0], 36, 359, 542, 47, chalk);
  cover.text(t.title[1], 36, 424, 542, 47, chalk);
  cover.shape(886, 465, 74, 75, "#367dff");

  await deck.feature(t.goal, "council", t.opening, [t.question[0], t.question[1], t.write], t.goalNotes);
  deck.list(t.agenda, [t.start, t.session, t.facilitator], [
    ["09:00", t.listen, "Jules"],
    ["09:40", t.sketch, "Noor"],
    ["10:25", t.challenge, "Pat"],
    ["11:15", t.choose, "Jules"],
  ], t.tableNotes);
  deck.grid(t.criteria, [
    [t.value, t.step, t.frequency],
    [t.cost, t.build, t.time],
    [t.evidence, t.call, t.learn],
    [t.risk, t.access, t.undo],
  ], t.gridNotes);
  deck.close(t.action, t.exercise, t.report, t.closeNotes);
  return deck.pages;
}

export async function watergarden({ watergarden: t }: SlideTexts) {
  const deck = presentation({
    name: t.series, paper: "#f6f4f1", ink: "#23302d", accent: "#d54133", tint: "#dfe8da", face: "Georgia",
  });
  const cover = deck.start(t.name, "#f6f4f1", t.notes);
  await cover.photo("lilies", 438, 61, 443, 422);
  cover.dot(392, 21, 85, "#d24134");
  cover.dot(348, 421, 54, "#efbe3f");
  cover.dot(894, 144, 52, "#4b6438");
  cover.shape(28, 37, 4, 435, "#cf4b3b");
  cover.text(t.title[0], 61, 104, 373, 49, { face: "Georgia" });
  cover.text(t.title[1], 61, 174, 369, 49, { face: "Georgia", italic: true });
  cover.text("Ana Vale", 64, 364, 320, 19, { bold: true });
  cover.text(t.subtitle, 64, 408, 352, 14);

  await deck.strip(t.colors, [
    ["river", t.shadow, t.shadeStudy],
    ["garden", t.sun, t.lightStudy],
    ["sea", t.distance, t.depthStudy],
  ], t.colorNotes);
  await deck.feature(t.painting, "lilies", t.medium, ["80 × 100 cm    /    2025", t.water[0], t.water[1]], t.paintingNotes, true);
  await deck.strip(t.detail, [
    ["lilies", t.petal, t.stroke],
    ["swatch", t.palette, t.pigments],
  ], t.detailNotes);
  await deck.feature(t.visit, "atelier", t.room, [t.hours, "East Garden Studios", "ana@watergarden.example"], t.closeNotes);
  return deck.pages;
}

export async function prototype({ prototype: t }: SlideTexts) {
  const deck = presentation({
    name: t.series, paper: "#0b0b0e", ink: "#eaeafe", accent: "#b08aff", tint: "#262337", face: "Arial",
  });
  const cover = deck.start(t.name, "#000000", t.notes);
  await cover.photo("prism", 485, 0, 475, 540);
  const white = { color: "#faf8ff", bold: true };
  cover.text("FACET    /    04", 43, 54, 380, 14, { color: "#b79cff", bold: true });
  cover.text(t.title[0], 38, 184, 475, 49, white);
  cover.text(t.title[1], 38, 254, 475, 49, white);
  cover.text(t.subtitle, 43, 393, 407, 18, { color: "#e3dffc" });

  await deck.feature(t.question, "desk", t.need, [t.calendar, t.empty, t.trust], t.questionNotes);
  await deck.strip(t.steps, [
    ["atrium", t.approach, t.light],
    ["prism", t.check, t.symbol],
    ["council", t.enter, t.arrival],
  ], t.stepNotes);
  deck.bars(t.results, t.participants, [
    [t.find, 12, t.found],
    [t.read, 10, t.understood],
    [t.confirm, 7, t.checkedIn],
  ], t.finding, t.chartNotes);
  await deck.feature(t.action, "prism", t.next, [t.tactile, t.keep, t.repeat], t.closeNotes, true);
  return deck.pages;
}
