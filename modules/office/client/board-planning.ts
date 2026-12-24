import { ink, notes, paper, type Surface } from "./board-surface.ts";
import type { BoardTexts } from "./board-texts.ts";

export function businessmodel(s: Surface, { businessmodel: t }: BoardTexts) {
  const { label, group, note } = s;
  label(t.title, 28, 13, 700, 36, ink, true);
  label(t.intro, 692, 43, 456, 12, ink, true);
  const blocks = [
    [t.partners, 34, 106, 207, 352, "#ffd2cb", t.shops, t.libraries],
    [t.activities, 254, 106, 207, 169, "#ffe5c3", t.repairs],
    [t.resources, 254, 287, 207, 171, "#ffef9e", t.tools],
    [t.value, 474, 106, 207, 352, "#b6efcf", t.help, t.waste],
    [t.relationships, 694, 106, 207, 169, "#c5e5fb", t.evenings],
    [t.channels, 694, 287, 207, 171, "#c8d1ff", t.bulletin],
    [t.customers, 914, 106, 207, 352, "#e2cef7", t.commuters, t.cyclists],
    [t.costs, 34, 472, 537, 170, "#e2e8ea", t.room, t.parts, t.insurance],
    [t.revenue, 584, 472, 537, 170, "#d9f0eb", t.annual, t.day, t.donations],
  ] as const;
  blocks.forEach(([title, x, y, w, h, color, ...items]) => {
    group(title, x, y, w, h, color, () => {
      items.forEach((text, j) => {
        const left = w > 300 ? x + 18 + j * 171 : x + 27;
        note(text, left, y + (h > 300 ? 65 + j * 138 : 52), paper, 153, h > 300 ? 116 : 94, 13);
      });
    });
  });
}

export function quadrant(s: Surface, { quadrant: t }: BoardTexts) {
  const { label, group, note, box } = s;
  label(t.title, 36, 20, 760, 36, ink, true);
  label(t.intro, 751, 48, 384, 12, "#633aa6", true);
  const quadrants = [
    [t.now, "#ffbf66", t.form, t.search, t.filters],
    [t.plan, "#d79eff", t.billing, t.offline, t.boards],
    [t.gap, "#b5a0ff", t.icons, t.help, t.preview],
    [t.postpone, "#72dfcf", t.themes, t.editor, t.video],
  ];
  quadrants.forEach(([name, color, ...cards], i) => {
    const x = 141 + i % 2 * 481, y = 119 + Math.floor(i / 2) * 238;
    group(name, x, y, 464, 222, color, () => {
      cards.forEach((text, j) => note(text, x + 23 + j * 143, y + 60 + (j % 2 ? 24 : 0), paper, 128, 110));
    });
  });
  box(27, 205, 101, 55, ink, t.high, 15, paper);
  box(27, 441, 101, 55, ink, t.low, 15, paper);
  label(t.impact, 33, 330, 100, 13, ink, true);
  label(t.lower, 136, 609, 345, 16, ink, true);
  label(t.higher, 962, 609, 177, 16, ink, true);
}

export function outcomes(s: Surface, { outcomes: t }: BoardTexts) {
  const { label, box, note, connect } = s;
  const red = "#bd432e";
  label(t.title, 34, 20, 1110, 38, ink, true, "Georgia");
  label(t.subtitle, 34, 92, 800, 38, red, true, "Georgia");
  const steps = [
    [t.output, t.units, t.count, t.ledger],
    [t.reach, t.people, t.check, t.receipts],
    [t.outcome, t.users, t.observe, t.survey],
    [t.impact, t.trips, t.test, t.routes],
  ];
  let last = "";
  steps.forEach(([title, metric, hint, proof], i) => {
    const x = 36 + 281 * i;
    label(title, x, 228, 230, 12, ink, true);
    const current = box(x, 270, 235, 94, [ink, "#177473", "#d59a2a", red][i], metric, 16, i === 2 ? ink : paper, "roundRect");
    if (last) connect(last, current);
    last = current;
    label(hint, x, 382, 236, 14, ink, true);
    note(proof, x, 441, paper, 225, 104);
  });
  label(t.next, 34, 600, 1070, 18, red, true);
}

export function usecases(s: Surface, { usecases: t }: BoardTexts) {
  const { label, box, note } = s;
  label(t.title, 35, 15, 670, 36, ink, true);
  label(t.prompt, 661, 53, 469, 14, ink);
  const names = [t.opportunity, t.time, t.evidence, t.risk, t.next];
  const cases = [
    [t.tickets, t.ticketTime, t.labels, t.queue, t.pilot],
    [t.replies, t.replyTime, t.examples, t.tone, t.draft],
    [t.duplicates, t.duplicateTime, t.baseline, t.orders, t.sample],
  ];
  names.forEach((name, col) => {
    const x = 36 + 219 * col;
    box(x, 130, 203, 66, ink, name, 15, paper);
    cases.forEach((row, i) => {
      const y = 217 + i * 124;
      if (col === 0) box(x, y, 203, 106, notes[5], row[col], 15);
      else note(row[col], x + 5, y, col === 4 ? notes[[1, 0, 2][i]] : paper, 193, 106, 14);
    });
  });
  label(t.decision, 34, 607, 1110, 16, ink, true);
}

export function delivery(s: Surface, { delivery: t }: BoardTexts) {
  const { label, box, rule } = s;
  const green = "#195d44";
  label(t.title, 32, 16, 825, 33, green, true);
  box(902, 32, 217, 51, green, t.duration, 13, paper);
  box(38, 117, 1080, 446, paper);
  for (let i = 0; i < 8; i++) {
    const x = 286 + 104 * i;
    box(x, 117, 101, 50, i % 2 ? "#c9e8d4" : "#b3deca", s.week(t.week, i + 1), 14);
    rule(x, 169, x, 561, "#d9e7df", 1);
  }
  const tasks = [
    [t.brief, "Jo", 0, 2, t.scope], [t.concept, "Mel", 1, 2, t.layout],
    [t.loans, "Ada", 1, 4, t.agreements], [t.fabrication, "Ted", 3, 3, t.displays],
    [t.promotion, "Ari", 4, 3, t.campaign], [t.installation, "Mel", 5, 2, t.hang],
    [t.opening, "Jo", 7, 1, t.launch],
  ] as const;
  tasks.forEach(([task, person, start, length, title], i) => {
    const y = 178 + i * 55;
    label(task, 49, y, 155, 14, green, true);
    label(person, 217, y, 65, 13);
    box(289 + 104 * start, y, 104 * length - 7, 39, notes[i % 6], title, 12, ink, "roundRect");
  });
  label(t.shipping, 35, 597, 529, 15, green, true);
  label(t.lighting, 597, 597, 531, 15, green, true);
}
