import type { SlideTexts } from "./slide-texts";
import { presentation } from "./slide-pages";

export async function ridgeview({ ridgeview: t }: SlideTexts) {
  const deck = presentation({
    name: t.series, paper: "#f5f2e9", ink: "#132634", accent: "#dd7043", tint: "#f3ddc7", face: "Arial Black",
  });
  const cover = deck.start(t.name, "#152130", t.notes);
  await cover.photo("summit", 0, 0, 960, 540);
  const white = { color: "#ffffff" };
  cover.text(t.kicker, 45, 132, 760, 12, { ...white, bold: true });
  t.title.forEach((line, i) => {
    cover.text(line, 41, 162 + i * 72, 760, 54, { ...white, face: "Arial Black", bold: true });
  });
  cover.text(t.subtitle, 45, 422, 670, 16, white);

  await deck.metrics(t.metrics, "trail", ["24,810", "4,962", "20%"], [t.visits, t.bookings, t.rate], t.metricsNotes);
  deck.bars(t.demand, t.period, [
    [t.ridge, 2382, "2,382"],
    [t.river, 1588, "1,588"],
    [t.forest, 992, "992"],
  ], t.finding, t.chartNotes);
  deck.list(t.losses, [t.centre, t.issue, t.places], [
    [t.ridge, t.guides, "72"],
    [t.river, t.shuttle, "48"],
    [t.forest, t.repairs, "32"],
  ], t.tableNotes);
  deck.close(t.action, t.trial, t.review, t.closeNotes);
  return deck.pages;
}

export async function courtyard({ courtyard: t }: SlideTexts) {
  const deck = presentation({
    name: t.series, paper: "#f5f2e8", ink: "#293228", accent: "#aa643b", tint: "#e6e4d6", face: "Georgia",
  });
  const cover = deck.start(t.name, "#282e23", t.notes);
  await cover.photo("atrium", 0, 0, 475, 540);
  const cream = { color: "#f9f3e6", face: "Georgia" };
  cover.text(t.kicker, 516, 55, 401, 11, { color: cream.color, bold: true });
  cover.shape(520, 101, 382, 1, cream.color);
  cover.text("The Olive", 512, 175, 420, 54, cream);
  cover.text("Courtyard", 512, 253, 420, 54, cream);
  cover.text(t.study, 516, 407, 386, 16, { ...cream, italic: true });

  await deck.feature(t.proposal, "sofa", t.section, [t.courtyard, t.street, t.model], t.proposalNotes);
  deck.list(t.comparison, [t.property, t.rent, t.occupied], [
    ["Lime House", "$1,180", t.lime],
    ["Market Court", "$1,260", t.market],
    ["Canal Rooms", "$1,220", t.canal],
  ], t.tableNotes);
  deck.bars(t.demand, t.choices, [
    [t.garden, 21, "21"],
    [t.road, 12, "12"],
    [t.upper, 7, "7"],
  ], t.finding, t.chartNotes);
  await deck.feature(t.decision, "atrium", t.next, [t.budget, t.test, t.quote], t.decisionNotes, true);
  return deck.pages;
}

export async function fieldwork({ fieldwork: t }: SlideTexts) {
  const deck = presentation({
    name: t.series, paper: "#e8edbe", ink: "#183930", accent: "#739627", tint: "#d2dfa2", face: "Georgia",
  });
  const cover = deck.start(t.name, "#ccdf7d", t.notes);
  const heading = { face: "Georgia", color: "#152b21" };
  cover.text(t.kicker, 32, 18, 592, 11, { ...heading, bold: true });
  cover.dot(856, 31, 29, "#254e33");
  cover.dot(891, 31, 29, "#839c3d");
  cover.text(t.title[0], 28, 60, 869, 53, heading);
  cover.text(t.title[1], 28, 130, 869, 53, { ...heading, italic: true });
  cover.text(t.question, 32, 227, 842, 15, heading);
  await cover.photo("trail", 31, 287, 898, 253);

  deck.list(t.methods, [t.method, t.place, t.sample], [
    [t.survey, t.entrances, t.visitors],
    [t.ride, t.bus, t.journeys],
    [t.interview, t.station, t.guests],
  ], t.tableNotes);
  deck.bars(t.concerns, t.responses, [
    [t.last, 86, "86"],
    [t.cost, 48, "48"],
    [t.gear, 29, "29"],
    [t.other, 17, "17"],
  ], t.finding, t.chartNotes);
  await deck.feature(t.quote, "river", t.section, t.anecdote, t.interviewNotes, true);
  deck.close(t.action, t.signs, t.pilot, t.closeNotes);
  return deck.pages;
}

export async function nightshift({ nightshift: t }: SlideTexts) {
  const deck = presentation({
    name: t.series, paper: "#111419", ink: "#f6ede0", accent: "#fc503f", tint: "#29222a", face: "Courier New",
  });
  const cover = deck.start(t.name, "#13121c", t.notes);
  await cover.photo("nightbus", 0, 0, 960, 540);
  const type = { color: "#fff6ef", face: "Courier New", bold: true };
  cover.shape(45, 51, 73, 7, "#f33623");
  cover.text(t.title[0], 39, 90, 556, 72, type);
  cover.text(t.title[1], 39, 176, 556, 72, type);
  cover.shape(44, 318, 365, 44, "#13121c");
  cover.text(t.credit, 51, 322, 355, 17, type);
  cover.text(t.duration, 43, 458, 470, 13, type);

  await deck.feature(t.premise, "nightbus", t.section, t.story, t.premiseNotes);
  await deck.strip(t.scenes, [
    ["facade", t.office, t.light],
    ["nightbus", t.window, t.reflection],
    ["desk", t.morning, t.letter],
  ], t.sceneNotes);
  deck.list(t.shoot, [t.time, t.setup, t.lead], [
    ["18:00", t.reflections, t.camera],
    ["20:30", t.closeups, t.director],
    ["22:00", t.bus, t.sound],
    ["05:30", t.desk, t.art],
  ], t.tableNotes);
  deck.close(t.action, t.screening, t.review, t.closeNotes);
  return deck.pages;
}
