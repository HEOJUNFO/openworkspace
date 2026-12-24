import type { PdfTexts } from "./pdf-texts";
import { dark, serif, white, type Publication } from "./pdf-layout";

export function uplands({ page }: Publication, { uplands: t }: PdfTexts) {
  const green = "#104538", lime = "#d7ef35";
  const a = page();
  a.rect(0, 0, 595, 253, green);
  a.rect(0, 253, 595, 12, lime);
  a.photo("ascent", 0, 265, 595, 577);
  a.text(t.series, 35, 31, 432, 12, lime, true);
  a.text(t.title, 31, 77, 535, 69, white, true);
  a.text(t.subtitle, 35, 178, 523, 19, white);
  const b = page();
  b.text(t.notes, 35, 35, 525, 44, green, false, serif);
  b.rect(35, 145, 520, 32, green);
  b.text(t.outcomes, 48, 155, 476, 10, white, true);
  b.photo("trail", 34, 210, 528, 249);
  b.text("14 km", 35, 492, 250, 39, green, true);
  b.text(t.paths, 35, 548, 250, 15);
  b.text("620", 305, 492, 242, 39, green, true);
  b.text(t.shrubs, 305, 548, 242, 15);
  b.rect(35, 612, 520, 1, green);
  b.text(t.budget, 35, 640, 520, 24, green, true);
  b.rect(35, 700, 338, 20, green);
  b.rect(373, 700, 130, 20, "#57a26e");
  b.rect(503, 700, 52, 20, lime);
  b.text(t.trails, 35, 745, 190, 13, green, true);
  b.text(t.habitat, 237, 745, 160, 13, green, true);
  b.text(t.support, 410, 745, 143, 13, green, true);
}

export function bluewater({ page }: Publication, { bluewater: t }: PdfTexts) {
  const ink = "#06364b", mist = "#beece7";
  const a = page(true);
  a.rect(0, 0, 842, 595, ink);
  a.photo("reef", 293, 0, 549, 595);
  a.text(t.series, 28, 28, 247, 12, mist, true);
  a.text(t.title[0], 24, 183, 257, 68, white, true);
  a.text(t.title[1], 24, 248, 253, 68, white, true);
  a.text(t.subtitle, 28, 355, 237, 16, mist);
  a.text(t.season, 28, 540, 226, 11, white, true);
  const b = page(true);
  b.rect(0, 0, 842, 595, mist);
  b.text(t.metrics, 32, 31, 782, 42, ink, true);
  const metrics = [
    ["16", t.sites, t.surveys],
    ["68%", t.coral, t.growth],
    ["2,400", t.photos, t.tagging],
  ];
  metrics.forEach(([value, label, copy], i) => {
    const x = 35 + i * 262;
    b.rect(x, 138, 244, 282, white);
    b.text(value, x + 15, 154, 212, 53, ink, true);
    b.text(label, x + 16, 239, 210, 19, ink, true);
    b.paragraph(copy, x + 16, 286, 207, 14, ink, 125);
  });
  b.rect(0, 455, 842, 140, ink);
  b.text(t.next, 34, 480, 185, 24, white, true);
  b.paragraph(t.plan, 252, 481, 545, 16, white);
}

export function hirebrief({ page }: Publication, { hirebrief: t }: PdfTexts) {
  const ink = "#162745", sea = "#067c75", amber = "#ffba45";
  const a = page();
  a.rect(0, 0, 595, 157, ink);
  a.text(t.series, 36, 29, 332, 13, white, true);
  a.text(t.quarter, 478, 29, 91, 13, white, true);
  a.text(t.title, 33, 68, 529, 46, white, true);
  const kpis = [["6", t.open], [t.days, t.time], ["80%", t.acceptance]];
  kpis.forEach(([value, label], i) => {
    const x = 35 + i * 179;
    a.rect(x, 180, 166, 101, "#def4ee");
    a.text(value, x + 14, 194, 144, 29, sea, true);
    a.text(label, x + 14, 244, 144, 13, ink);
  });
  a.text(t.funnel, 35, 319, 379, 23, ink, true);
  a.text(t.counts, 426, 329, 141, 11, ink, true);
  const stages = [[t.applied, 160], [t.screened, 84], [t.interviews, 40], [t.offered, 10], [t.hired, 8]] as const;
  stages.forEach(([label, n], i) => {
    const y = 383 + 49 * i;
    a.text(label, 35, y, 110, 14, ink);
    a.rect(156, y, 256, 20, "#eef1f3");
    a.rect(156, y, n * 1.6, 20, i === 4 ? amber : sea);
    a.text(String(n), 435, y, 48, 14, ink, true);
    a.text(`${Math.round(n / 160 * 1000) / 10}%`, 501, y, 69, 14, ink);
  });
  a.rect(35, 645, 526, 2, ink);
  a.text(t.action, 35, 681, 521, 19, sea, true);
  a.paragraph(t.plan, 35, 731, 521, 15, ink);
}

export function quarterly({ page }: Publication, { quarterly: t }: PdfTexts) {
  const lake = "#1153b2", sky = "#dff2fb";
  const a = page(true);
  a.rect(0, 0, 842, 595, sky);
  a.photo("wind", 441, 0, 401, 595);
  a.text(t.series, 37, 36, 382, 15, lake, true);
  a.text(t.quarter, 26, 118, 380, 142, lake, true);
  a.text(t.title, 32, 278, 383, 81, dark, true);
  a.text(t.period, 37, 510, 384, 21, lake);
  const b = page(true);
  b.text(t.margin, 33, 31, 779, 39, lake, true);
  b.paragraph(t.results, 35, 111, 763, 17, dark, 79);
  const rows = [
    [t.units, t.previous, t.quarter, t.change],
    [t.revenue, "800", "860", "+60"],
    [t.field, "390", "420", "+30"],
    [t.overhead, "170", "182", "+12"],
    [t.profit, "240", "258", "+18"],
  ];
  rows.forEach((row, i) => {
    const y = 201 + i * 48;
    b.rect(35, y, 771, 47, i === 0 ? lake : i === 4 ? sky : "#f4f7fa");
    row.forEach((value, j) => b.text(value, [49, 389, 531, 680][j], y + 13, j ? 116 : 314, 16, i ? dark : white, i === 4 || !i));
  });
  b.text(t.outlook, 35, 491, 215, 21, lake, true);
  b.paragraph(t.plan, 264, 489, 527, 16);
}

export function milestones({ page }: Publication, { milestones: t }: PdfTexts) {
  const midnight = "#0f3858", coral = "#b6432f";
  const a = page();
  a.rect(0, 0, 595, 842, "#fff7e9");
  a.text(t.series, 32, 32, 526, 13, coral, true);
  a.text(t.title, 28, 74, 539, 61, midnight, true);
  a.photo("circus", 0, 176, 595, 244);
  a.rect(0, 420, 595, 422, midnight);
  a.rect(129, 482, 2, 267, white);
  const history = [
    ["2016", t.first, t.print],
    ["2019", t.studio, t.evenings],
    ["2022", t.tour, t.schools],
    ["2026", t.future, t.readers],
  ];
  history.forEach(([year, title, detail], i) => {
    const y = 470 + 89 * i;
    a.text(year, 32, y, 86, 22, white, true);
    a.rect(122, y + 4, 16, 16, "#ff9c77");
    a.text(title, 163, y, 397, 19, "#ffb39a", true);
    a.paragraph(detail, 163, y + 30, 390, 13, white, 54);
  });
}
