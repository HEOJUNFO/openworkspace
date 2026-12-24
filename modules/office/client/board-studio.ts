import { ink, notes, paper, type Surface } from "./board-surface.ts";
import type { BoardTexts } from "./board-texts.ts";

export function journey(s: Surface, { journey: t }: BoardTexts) {
  const { label, box, rule } = s;
  label(t.title, 32, 12, 875, 36, paper, true);
  label(t.intro, 895, 43, 251, 13, "#f1ff57", true);
  const stages = [
    [t.notice, t.share, t.fit],
    [t.compare, t.browse, t.level],
    [t.book, t.pay, t.cancel],
    [t.arrive, t.meet, t.time],
    [t.join, t.try, t.skill],
    [t.return, t.ask, t.teacher],
  ];
  const colors = ["#fa907e", "#38e293", "#48e8e1", "#bf9bff", "#ffbb54", "#f1ff57"];
  for (let i = 1; i < stages.length; i++) {
    const x = 36 + i * 184;
    rule(x - 108, i % 2 ? 320 : 424, x + 76, i % 2 ? 424 : 320, colors[i], 9);
  }
  stages.forEach(([name, detail, ask], i) => {
    const [line1, line2] = detail.split("\n");
    const x = 36 + i * 184, y = i % 2 ? 369 : 265;
    const color = colors[i];
    box(x + 20, y, 112, 112, color, "0" + (i + 1), 25, ink, "ellipse");
    const t = i % 2 ? 503 : 101;
    label(name, x, t, 169, 18, color, true);
    label(line1, x, t + 47, 172, 13, paper);
    label(line2, x, t + 73, 172, 13, paper);
    label(ask, x, t + 109, 176, 12, color, true);
  });
}

export async function moodboard(s: Surface, { moodboard: t }: BoardTexts) {
  const { label, box, photo } = s;
  label(t.title, 34, 24, 800, 40, "#254238", false, "Georgia");
  label(t.intro, 848, 51, 290, 12, "#254238", true);
  await photo("sofa", 40, 120, 495, 384);
  await photo("lamp", 550, 120, 264, 180);
  await photo("villa", 550, 315, 264, 189);
  await photo("moss", 830, 120, 288, 384);
  ["#37463a", "#a9b799", "#dc983d", "#a44022", "#593525"].forEach((color, i) => {
    box(40 + i * 218, 529, 206, 56, color);
    label([t.forest, t.sage, t.ochre, t.clay, t.walnut][i], 37 + i * 218, 590, 200, 16, ink, true);
    label(color.toUpperCase(), 37 + i * 218, 627, 200, 12);
  });
}

export function wireframes(s: Surface, { wireframes: t }: BoardTexts) {
  const { box, label, group } = s;
  const blue = "#2452df";
  label(t.title, 36, 14, 585, 35, ink, true);
  label(t.intro, 637, 54, 510, 12, ink, true);
  const flow = [
    [t.discover, t.find, t.ceramics, t.painting, t.pottery],
    [t.details, t.basics, t.saturday, t.price, t.dates],
    [t.reserve, t.time, t.morning, t.afternoon, t.spot],
    [t.review, t.seat, t.studio, t.total, t.confirm],
    [t.success, t.booked, t.date, t.studio, t.calendar],
  ];
  flow.forEach(([step, title, a, b, action], i) => {
    const x = 37 + i * 219;
    group("0" + (i + 1) + "   " + step, x, 139, 204, 428, paper, () => {
      box(x + 16, 200, 172, 42, paper, title, 16);
      if (i < 2) {
        box(x + 17, 255, 170, 91, "#e7ecf7");
        box(x + 56, 283, 51, 40, "#98b3e0", "", 12, ink, "triangle");
        box(x + 85, 272, 69, 51, "#6b8abe", "", 12, ink, "triangle");
        box(x + 57, 270, 16, 16, "#e7ab41", "", 12, ink, "ellipse");
      } else {
        box(x + 64, 263, 76, 76, i === 4 ? notes[1] : notes[5], ["", "", "10", "1", t.ok][i], 18, ink, "ellipse");
      }
      box(x + 17, 362, 170, 44, i === 2 ? "#d1e3ff" : "#f1f3f8", a, 13);
      box(x + 17, 412, 170, 44, "#f1f3f8", b, 13);
      box(x + 17, 491, 170, 51, blue, action, 12, paper, "roundRect");
    });
  });
  label(t.test, 34, 606, 1105, 15, ink, true);
}

export async function monsters(s: Surface, { monsters: t }: BoardTexts) {
  const { label, box, photo } = s;
  const violet = "#5b3294";
  label(t.title, 33, 17, 742, 35, violet, true);
  label(t.intro, 902, 53, 242, 12, violet, true);
  box(39, 120, 381, 508, paper, "", 16, ink, "roundRect");
  label(t.parts, 68, 145, 327, 18, violet, true);
  const shapes = ["ellipse", "triangle", "star5", "heart", "hexagon", "cloud", "diamond", "moon", "roundRect"];
  shapes.forEach((type, i) => {
    box(75 + i % 3 * 107, 211 + Math.floor(i / 3) * 102, 74, 76, ["#ff6756", "#ffbd23", "#87c8ee", "#b583de"][i % 4], "", 14, ink, type);
  });
  for (let i = 0; i < 6; i++) box(82 + i * 52, 543, 31, 31, i % 2 ? violet : ink, "", 14, ink, "ellipse");
  box(440, 120, 332, 508, "#fff5d5", "", 16, ink, "roundRect");
  label(t.face, 471, 145, 291, 18, violet, true);
  box(481, 247, 244, 258, "#53c7ad", "", 14, ink, "ellipse");
  [536, 610].forEach(x => {
    box(x, 310, 64, 67, paper, "", 12, ink, "ellipse");
    box(x + 19, 327, 30, 30, ink, "", 12, ink, "ellipse");
  });
  box(571, 410, 69, 32, violet, "", 12, ink, "ellipse");
  label(t.drag, 470, 551, 298, 14);
  await photo("monster", 793, 121, 331, 333);
  label(t.story, 795, 480, 306, 19, violet, true);
  const [first, last] = t.prompt.split("\n");
  label(first, 795, 533, 311, 15);
  label(last, 795, 568, 311, 15);
}

export function chapters(s: Surface, { chapters: t }: BoardTexts) {
  const { box, label, note } = s;
  label(t.title, 32, 14, 725, 40, ink, true, "Georgia");
  label(t.intro, 662, 51, 482, 12, ink, true);
  const beats = [
    [t.hook, t.voice, t.lives],
    [t.call, t.key, t.enter],
    [t.turn, t.door, t.tune],
    [t.climb, t.records, t.spins],
    [t.midpoint, t.own, t.future],
    [t.cost, t.floor, t.trapped],
    [t.choice, t.save, t.player],
    [t.climax, t.sing, t.shift],
    [t.return, t.sunlight, t.empty],
    [t.last, t.child, t.same],
  ];
  beats.forEach(([title, scene, cue], i) => {
    const x = 37 + i % 5 * 219, y = i < 5 ? 122 : 388;
    const fill = ["#f6acc3", "#fcd968", "#94dbd5", "#c4b6eb", "#afdb86"][i % 5];
    box(x, y, 206, 227, fill);
    label((i + 1) + "   " + title, x + 10, y + 9, 190, 15, ink, true);
    note(scene, x + 14, y + 53, paper, 178, 77);
    note(cue, x + 14, y + 140, paper, 178, 70, 12);
  });
}
