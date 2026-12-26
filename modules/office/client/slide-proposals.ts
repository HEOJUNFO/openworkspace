import type { SlideTexts } from "./slide-texts";
import { ShapeTypeEnum } from "@univerjs-pro/engine-shape";
import { presentation } from "./slide-pages";

export async function glow({ glow: t }: SlideTexts) {
  const deck = presentation({
    name: t.series, paper: "#fcf3e9", ink: "#492218", accent: "#af321e", tint: "#f7dfd4", face: "Arial",
  });
  const cover = deck.start(t.name, "#451e15", t.notes);
  await cover.photo("lamp", 0, 0, 960, 540);
  const ivory = { color: "#fff9ec", bold: true };
  cover.text(t.kicker, 48, 32, 410, 13, ivory);
  t.title.forEach((line, i) => cover.text(line, 43, 104 + i * 83, 551, 62, ivory));
  cover.shape(50, 443, 380, 2, "#fec9a9");
  cover.text(t.subtitle, 46, 456, 460, 14, { color: ivory.color });

  await deck.metrics(t.sales, "sofa", [t.amount, "3,200", "$150"], [t.revenue, t.units, t.average], t.salesNotes);
  deck.bars(t.breakdown, t.currency, [
    [t.desk, 240, t.desks],
    [t.travel, 144, t.portable],
    [t.bedside, 96, t.beds],
  ], t.finding, t.chartNotes);
  deck.list(t.funnel, [t.stage, t.total, t.share], [
    [t.product, t.visits, "100%"],
    [t.added, t.carts, "15%"],
    [t.checkout, t.checkouts, "8%"],
    [t.purchase, t.buyers, "4%"],
  ], t.tableNotes);
  await deck.feature(t.action, "lamp", t.next, [t.photos, t.compare, t.review], t.closeNotes, true);
  return deck.pages;
}

export async function boldstudio({ boldstudio: t }: SlideTexts) {
  const deck = presentation({
    name: t.series, paper: "#ffe7ee", ink: "#431131", accent: "#ff623b", tint: "#f6bfdc", face: "Arial Black",
  });
  const cover = deck.start(t.name, "#e7b1e1", t.notes);
  await cover.photo("maker", 0, 0, 453, 540);
  const type = { face: "Arial Black", color: "#410827", bold: true };
  cover.dot(416, 364, 76, "#98bbff");
  cover.dot(699, 44, 38, "#fc5632");
  cover.text("TURN STUDIO", 508, 43, 188, 13, type);
  t.title.forEach((line, i) => cover.text(line, 506, 132 + i * 63, 427, 42, type));
  cover.text(t.subtitle, 510, 414, 398, 15, { color: type.color, bold: true });

  await deck.feature(t.goal, "swatch", t.brief, [t.open, t.test[0], t.test[1]], t.goalNotes);
  await deck.strip(t.work, [
    ["swatch", t.branding, t.colors],
    ["desk", t.print, t.sizes],
    ["baristas", t.guide, t.handover],
  ], t.workNotes);
  deck.list(t.estimate, [t.task, t.delivery, t.fee], [
    [t.identity, t.files, "$2,400"],
    [t.menu, t.layouts, "$950"],
    [t.team, t.handbook, "$650"],
    [t.total, t.exclusions, "$4,000"],
  ], t.tableNotes);
  deck.close(t.action, t.bring, t.meeting, t.closeNotes);
  return deck.pages;
}

export async function swot({ swot: t }: SlideTexts) {
  const deck = presentation({
    name: t.series, paper: "#111526", ink: "#eff4fe", accent: "#8da6ff", tint: "#242d48", face: "Arial",
  });
  const cover = deck.start(t.name, "#060a14", t.notes);
  await cover.photo("panels", 0, 0, 960, 540);
  const blue = { color: "#93b6ff", face: "Arial Black", bold: true };
  cover.text("SWOT", 37, 165, 517, 73, blue);
  cover.text(t.title, 37, 257, 627, 73, blue);
  cover.text(t.subtitle, 42, 399, 605, 17, { color: "#ffffff", bold: true });
  cover.text(t.kicker, 42, 459, 605, 11, { color: "#ffffff" });

  deck.grid(t.factors, [
    [t.strength, t.coverage[0], t.coverage[1]],
    [t.weakness, t.approval[0], t.approval[1]],
    [t.opportunity, t.demand[0], t.demand[1]],
    [t.threat, t.delay[0], t.delay[1]],
  ], t.matrixNotes);
  deck.bars(t.readiness, t.surveyed, [
    [t.shops, 6, t.retail],
    [t.workshops, 4, t.industrial],
    [t.offices, 2, t.business],
  ], t.finding, t.chartNotes);
  deck.list(t.changes, [t.constraint, t.response, t.owner], [
    [t.signoff, t.train, "Rae"],
    [t.leadTime, t.reserve, "Jan"],
    [t.customers, t.clinic, "Cam"],
  ], t.tableNotes);
  deck.close(t.action, t.deposits, t.council, t.closeNotes);
  return deck.pages;
}

export async function perspective({ perspective: t }: SlideTexts) {
  const deck = presentation({
    name: t.series, paper: "#fff5df", ink: "#39251f", accent: "#ea8237", tint: "#f7dfac", face: "Georgia",
  });
  const cover = deck.start(t.name, "#f1c465", t.notes);
  const ink = "#362218";
  cover.text(t.kicker, 40, 43, 474, 12, { color: ink, bold: true });
  cover.text(t.title[0], 37, 178, 505, 49, { face: "Georgia", color: ink });
  cover.text(t.title[1], 37, 247, 505, 49, { face: "Georgia", color: ink, italic: true });
  cover.text(t.subtitle, 41, 386, 501, 17, { color: ink });
  cover.shape(630, 76, 240, 356, "#fff0d2");
  cover.dot(586, 108, 111, "#ed7243");
  cover.shape(569, 229, 337, 195, ink, ShapeTypeEnum.RoundRect);
  for (const x of [577, 741]) {
    cover.shape(x, 212, 157, 197, ink, ShapeTypeEnum.RoundRect);
    cover.shape(x + 5, 217, 147, 187, "#fff9e8", ShapeTypeEnum.RoundRect);
    [0, 1, 2, 3].forEach(i => cover.shape(x + 24, 270 + i * 23, i === 3 ? 65 : 101, 4, ink));
  }

  await deck.feature(t.passage, "reading", t.reading, t.story, t.readingNotes);
  deck.grid(t.facts, [
    [t.observation, t.observed[0], t.observed[1]],
    [t.assumption, t.assumed[0], t.assumed[1]],
    [t.missing, t.questions[0], t.questions[1]],
    [t.voice, t.rewrite[0], t.rewrite[1]],
  ], t.gridNotes);
  deck.list(t.scene, [t.time, t.task, t.partner], [
    [t.chooseTime, t.choose, t.together],
    [t.writeTime, t.write, t.alone],
    [t.compareTime, t.compare, t.together],
  ], t.tableNotes);
  await deck.feature(t.action, "desk", t.exit, [t.underline, t.explain, t.bring], t.closeNotes, true);
  return deck.pages;
}
