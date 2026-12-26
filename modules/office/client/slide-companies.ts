import type { SlideTexts } from "./slide-texts";
import { ShapeTypeEnum } from "@univerjs-pro/engine-shape";
import { presentation } from "./slide-pages";

export async function sprout({ sprout: t }: SlideTexts) {
  const deck = presentation({
    name: t.series, paper: "#0e2519", ink: "#f5f5df", accent: "#ffca55", tint: "#234230", face: "Arial",
  });
  const cover = deck.start(t.name, "#0d2115", t.notes);
  const lemon = "#f9cf58", cyan = "#91dfec", green = "#27bc75", forest = "#215134";
  cover.dot(44, 52, 98, forest);
  cover.dot(153, 52, 98, cyan);
  await cover.photo("desk", 262, 52, 207, 98, ShapeTypeEnum.RoundRect);
  await cover.photo("summit", 44, 165, 315, 98, ShapeTypeEnum.RoundRect);
  cover.dot(371, 165, 98, lemon);
  cover.dot(44, 278, 98, green);
  cover.dot(153, 278, 98, "#418c40");
  await cover.photo("maker", 262, 278, 98, 98, ShapeTypeEnum.Ellipse);
  cover.dot(371, 278, 98, forest);
  cover.dot(44, 391, 98, cyan);
  cover.dot(153, 391, 98, lemon);
  await cover.photo("trail", 262, 391, 207, 98, ShapeTypeEnum.RoundRect);
  cover.text(t.title[0], 522, 132, 397, 53, { color: "#ffffff", bold: true });
  cover.text(t.title[1], 522, 209, 397, 53, { color: "#ffffff", bold: true });
  cover.text(t.subtitle, 526, 346, 404, 14, { color: "#ffffff" });

  await deck.metrics(t.growth, "trail", ["+6", "480", "80%"], [t.clubs, t.members, t.renewals], t.growthNotes);
  deck.grid(t.plan, [
    [t.recruit, t.outreach, t.invite],
    [t.start, t.gear, t.buddy],
    [t.retain, t.dates, t.call],
    [t.friend, t.pass, t.track],
  ], t.planNotes);
  deck.bars(t.budget, t.amount, [
    [t.training, 40, "40%"],
    [t.events, 30, "30%"],
    [t.equipment, 20, "20%"],
    [t.passes, 10, "10%"],
  ], t.finding, t.chartNotes);
  await deck.feature(t.action, "summit", t.next, [t.confirm, t.review, t.expand], t.closeNotes, true);
  return deck.pages;
}

export async function tailwind({ tailwind: t }: SlideTexts) {
  const deck = presentation({
    name: t.series, paper: "#e2f4e9", ink: "#152e29", accent: "#4c9877", tint: "#c8e9df", face: "Georgia",
  });
  const cover = deck.start(t.name, "#231d19", t.notes);
  await cover.photo("wind", 0, 0, 960, 540);
  const milk = { color: "#fffbf1", face: "Georgia" };
  cover.text(t.kicker, 44, 222, 484, 13, { color: milk.color, bold: true });
  cover.text(t.title[0], 38, 262, 725, 56, milk);
  cover.text(t.title[1], 38, 343, 770, 56, { ...milk, italic: true });
  cover.shape(45, 470, 210, 4, "#baf3da");

  await deck.feature(t.route, "wind", t.issue, t.problem, t.routeNotes);
  await deck.metrics(t.pilot, "summit", ["3", "48", t.weeks], [t.sites, t.turbines, t.duration], t.pilotNotes);
  deck.list(t.phases, [t.phase, t.offer, t.fee], [
    [t.trial, t.weekly, t.included],
    [t.site, t.daily, t.perSite],
    [t.network, t.scheduling, t.perHub],
  ], t.tableNotes);
  deck.close(t.action, t.visit, t.team, t.closeNotes);
  return deck.pages;
}

export async function medialab({ medialab: t }: SlideTexts) {
  const deck = presentation({
    name: t.series, paper: "#fff3ae", ink: "#241c31", accent: "#ed6060", tint: "#f5cebd", face: "Arial Black",
  });
  const cover = deck.start(t.name, "#fff0ae", t.notes);
  await cover.photo("fashion", 0, 0, 391, 540);
  await cover.photo("sofa", 391, 320, 569, 220);
  const poster = { face: "Impact", bold: true, color: "#201d29" };
  cover.text("ROOM EDIT", 415, 16, 514, 68, poster);
  cover.text(t.title, 415, 106, 514, 68, poster);
  cover.text(t.subtitle, 423, 252, 482, 13, { bold: true, color: poster.color });

  await deck.metrics(t.reach, "sofa", [t.readership, "62%", "14"], [t.subscribers, t.opens, t.cities], t.reachNotes);
  deck.bars(t.saved, t.topics, [
    [t.interiors, 1820, "1,820"],
    [t.style, 1410, "1,410"],
    [t.shops, 960, "960"],
  ], t.finding, t.chartNotes);
  deck.list(t.formats, [t.format, t.delivery, t.fee], [
    [t.room, t.photo, "$900"],
    [t.visit, t.story, "$2,400"],
    [t.seriesOffer, t.sponsorship, "$5,800"],
  ], t.tableNotes);
  await deck.feature(t.action, "fashion", t.next, [t.materials[0], t.materials[1], "hello@roomedit.example"], t.closeNotes, true);
  return deck.pages;
}

export async function introduce({ introduce: t }: SlideTexts) {
  const deck = presentation({
    name: t.series, paper: "#fffdf3", ink: "#202322", accent: "#2383ee", tint: "#fce4a4", face: "Arial",
  });
  const cover = deck.start(t.name, "#fffdf3", t.notes);
  const green = "#69a238", orange = "#ff9e1a";
  await cover.photo("maker", 47, 43, 147, 147, ShapeTypeEnum.Ellipse);
  cover.shape(203, 43, 147, 147, orange, ShapeTypeEnum.Round2SameRect);
  cover.shape(47, 199, 147, 147, "#2283fc");
  cover.dot(203, 199, 147, "#44cdeb");
  cover.shape(47, 355, 147, 147, green, ShapeTypeEnum.Round2SameRect);
  await cover.photo("graduate", 203, 355, 147, 147, ShapeTypeEnum.RoundRect);
  cover.text(t.greeting, 427, 123, 461, 52, { bold: true });
  cover.text("Patchwork", 427, 197, 495, 52, { bold: true });
  cover.text(t.subtitle, 432, 337, 450, 16);

  await deck.metrics(t.reach, "atelier", ["12", "24", "6"], [t.team, t.rooms, t.schools], t.reachNotes);
  await deck.strip(t.projects, [
    ["reading", t.read, t.library],
    ["garden", t.grow, t.classroom],
    ["wheel", t.make, t.ceramics],
  ], t.projectNotes);
  deck.grid(t.process, [
    [t.listen, t.watch, t.map],
    [t.draw, t.plans, t.corner],
    [t.build, t.materials, t.colors],
    [t.revisit, t.first, t.adjust],
  ], t.gridNotes);
  deck.close(t.action, t.floorPlan, t.visits, t.closeNotes);
  return deck.pages;
}
