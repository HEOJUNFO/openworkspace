import type { PdfTexts } from "./pdf-texts";
import { serif, white, type Publication } from "./pdf-layout";

export function archive({ page }: Publication, { archive: t }: PdfTexts) {
  const blue = "#0a1525", gold = "#f0bf73";
  const a = page();
  a.rect(0, 0, 595, 842, blue);
  a.text(t.title, 31, 35, 541, 72, gold, true);
  a.text(t.subtitle, 35, 132, 536, 21, white);
  a.photo("bird", 0, 207, 595, 399);
  a.text(t.bird, 36, 662, 526, 32, gold, false, serif);
  a.text(t.gallery, 36, 726, 496, 14, white);
  a.text(t.dates, 36, 786, 506, 11, gold, true);
  const b = page();
  b.text(t.study, 37, 36, 516, 12, blue, true);
  b.text(t.grain, 34, 87, 531, 42, blue, true);
  b.photo("bird", 37, 173, 520, 230);
  b.text(t.caption, 37, 424, 520, 13, blue, true);
  b.paragraph(t.description, 37, 486, 520, 16, blue, 126);
  b.rect(37, 623, 520, 2, blue);
  b.text(t.again, 37, 653, 509, 22, blue, true);
  b.paragraph(t.observe, 37, 705, 510, 15, blue);
}

export function postmark({ page }: Publication, { postmark: t }: PdfTexts) {
  const ink = "#211c51", pink = "#ffbabe";
  const a = page();
  a.rect(0, 0, 595, 842, "#f4ecda");
  a.text(t.series, 34, 36, 368, 11, ink, true);
  a.text(t.title, 30, 75, 542, 74, ink, true);
  a.photo("palm", 34, 201, 329, 271);
  a.photo("loft", 374, 201, 187, 179);
  a.rect(374, 391, 187, 81, pink);
  a.text(t.hours, 397, 410, 148, 29, ink, true);
  a.photo("nightbus", 235, 483, 326, 230);
  a.photo("garden", 34, 483, 190, 230);
  a.text(t.route, 34, 756, 535, 24, ink, true);
  const b = page();
  b.rect(0, 0, 595, 842, pink);
  b.text(t.day, 35, 44, 523, 44, ink, true);
  const stops = [
    ["08.30", "Market Hall", t.market],
    ["10.00", "Palm Arcade", t.arcade],
    ["12.30", "Mill Lane", t.lane],
    ["15.00", t.river, t.bank],
    ["18.30", t.lights, t.sunset],
  ];
  stops.forEach(([time, name, detail], i) => {
    const y = 151 + i * 120;
    b.rect(35, y - 16, 526, 1, ink);
    b.text(time, 35, y, 111, 20, ink, true);
    b.text(name, 165, y, 394, 20, ink, true);
    b.paragraph(detail, 165, y + 35, 393, 13, ink, 63);
  });
  b.text(t.distance, 35, 777, 516, 12, ink, true);
}

export function orchard({ page }: Publication, { orchard: t }: PdfTexts) {
  const green = "#1b4938", blush = "#ffd7ca";
  const a = page();
  a.rect(0, 0, 595, 842, green);
  a.rect(16, 16, 563, 810, blush);
  a.text(t.venue, 44, 55, 501, 14, green, true);
  a.text("Poppy", 36, 113, 526, 96, green, false, serif);
  a.photo("poppies", 40, 280, 515, 381);
  a.text(t.title, 41, 696, 517, 28, green, false, serif);
  a.text(t.hours, 43, 767, 500, 12, green, true);
  const b = page();
  b.rect(0, 0, 595, 842, blush);
  b.text(t.menu, 35, 37, 525, 46, green, false, serif);
  const menu = [
    [t.soup, t.mint, "$9"],
    [t.tomatoes, t.basil, "$14"],
    [t.squash, t.sage, "$19"],
    [t.trout, t.fennel, "$24"],
    [t.tart, t.cream, "$11"],
    [t.soda, t.citrus, "$6"],
  ];
  menu.forEach(([name, note, price], i) => {
    const y = 154 + 101 * i;
    b.rect(38, y - 14, 514, 1, green);
    b.text(name, 38, y, 398, 21, green, true);
    b.text(price, 490, y, 63, 21, green, true);
    b.text(note, 38, y + 39, 484, 14, green);
  });
  b.text(t.allergies, 38, 783, 523, 13, green);
}

export function farmfold({ page }: Publication, { farmfold: t }: PdfTexts) {
  const fern = "#18483a", wheat = "#ffd46c", paper = "#fff5df";
  const a = page(true);
  a.rect(0, 0, 842, 595, paper);
  a.rect(280, 0, 281, 595, fern);
  a.photo("garden", 0, 307, 280, 288);
  a.photo("farm", 561, 0, 281, 310);
  a.text(t.share, 23, 42, 233, 30, fern, true);
  a.paragraph(t.pickup, 24, 109, 226, 15, fern, 190);
  a.text(t.visit, 304, 42, 233, 30, wheat, true);
  a.text(t.barn, 305, 135, 223, 13, wheat, true);
  a.paragraph(t.address, 305, 165, 224, 15, white, 132);
  a.text(t.hours, 305, 308, 223, 13, wheat, true);
  a.paragraph(t.open, 305, 343, 225, 15, white, 164);
  a.text("farm@example.com", 305, 528, 226, 17, white, true);
  a.rect(561, 310, 281, 285, wheat);
  a.text("East Vale", 583, 348, 239, 46, fern, true);
  a.text(t.farm, 583, 398, 239, 46, fern, true);
  a.text(t.subtitle, 585, 529, 233, 17, fern);
  const b = page(true);
  b.rect(0, 0, 842, 595, paper);
  const panels = [
    ["01", t.spring, t.sow, t.seed, t.swap, t.swapDate],
    ["02", t.summer, t.pick, t.harvest, t.tour, t.tourDate],
    ["03", t.autumn, t.save, t.store, t.packet, t.packetDate],
  ];
  panels.forEach(([n, title, action, body, event, date], i) => {
    const x = [24, 304, 585][i];
    b.rect(x, 40, 230, 6, fern);
    b.text(n, x, 69, 69, 22, fern, true);
    b.text(title, x + 61, 69, 165, 22, fern);
    b.text(action, x - 2, 155, 230, 56, fern, true);
    b.paragraph(body, x, 258, 224, 15, fern, 176);
    b.rect(x, 443, 230, 106, wheat);
    b.text(event, x + 12, 465, 206, 17, fern, true);
    b.text(date, x + 12, 505, 206, 14, fern);
  });
}

export function imprint({ page }: Publication, { imprint: t }: PdfTexts) {
  const black = "#191715", cream = "#f5f1ea";
  const a = page();
  a.rect(0, 0, 595, 842, black);
  a.photo("veil", 0, 162, 595, 595);
  a.text("IMPRINT", 22, 3, 556, 127, cream, true, serif);
  a.text(t.issue, 27, 788, 125, 14, cream, true);
  a.text(t.title, 322, 779, 249, 25, cream, false, serif);
  const b = page();
  b.rect(0, 0, 595, 842, cream);
  b.text(t.visit, 28, 28, 388, 12, black, true);
  b.text("02", 534, 28, 44, 12, black);
  b.photo("milliner", 28, 82, 298, 324);
  b.photo("fashion", 336, 82, 231, 324);
  b.text(t.subtitle, 26, 447, 542, 59, black, false, serif);
  b.paragraph(t.brim, 29, 550, 246, 15, black, 190);
  b.paragraph(t.fabric, 314, 550, 249, 15, black, 190);
  b.rect(29, 750, 537, 1, black);
  b.text(t.credits, 29, 781, 530, 13, black);
}
