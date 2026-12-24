import type { PdfTexts } from "./pdf-texts";
import { dark, white, type Publication } from "./pdf-layout";

export function designweek({ page }: Publication, { designweek: t }: PdfTexts) {
  const lime = "#ddec55", ink = "#182d21", salmon = "#ff723e";
  const a = page(true);
  a.rect(0, 0, 842, 595, "#f3eee7");
  a.photo("arches", 25, 26, 411, 478);
  a.rect(461, 26, 82, 82, lime);
  a.rect(553, 26, 82, 82, salmon);
  a.rect(645, 26, 169, 82, ink);
  a.text(t.dates, 663, 56, 143, 19, white, true);
  ["FORM", "& FIELD"].forEach((line, i) => a.text(line, 459, 161 + i * 74, 359, 76, ink, true));
  a.text(t.title, 462, 350, 349, 32, ink, true);
  a.text(t.program, 462, 418, 343, 17, ink);
  a.text("Foundry Hall   /   Riverside", 462, 461, 339, 17, ink);
  a.rect(25, 526, 789, 3, ink);
  a.text(t.weekend, 25, 551, 390, 12, ink, true);
  a.text(t.opening, 480, 551, 334, 12, ink, true);
  const b = page(true);
  [t.saturday, t.sunday].forEach((day, i) => {
    const x = 27 + i * 402;
    b.rect(x, 30, 383, 75, i ? salmon : lime);
    b.text(day, x + 17, 49, 350, 28, ink, true);
    const events = i ? [t.type, t.print, t.light, t.critiques]
      : [t.remarks, t.public, t.materials, t.archive];
    events.forEach((title, j) => {
      const y = 144 + j * 94;
      b.text(["09.30", "11.00", "14.00", "16.30"][j], x, y + 4, 72, 14, ink, true);
      b.text(title, x + 84, y, 287, 20, ink, true);
      b.text([t.stage, t.gallery, t.studio, t.courtyard][j], x + 84, y + 34, 256, 13, ink);
      b.rect(x, y + 71, 382, 1, ink);
    });
  });
  b.text(t.workshops, 27, 539, 780, 15, ink);
}

export function identity({ page }: Publication, { identity: t }: PdfTexts) {
  const navy = "#0f2544", yellow = "#ffcf24";
  const a = page();
  a.rect(0, 0, 595, 842, yellow);
  a.rect(0, 741, 595, 101, navy);
  a.rect(44, 52, 105, 105, navy);
  a.text("F.", 59, 60, 84, 65, yellow, true);
  a.text("Foundry", 35, 289, 532, 105, navy, true);
  a.text(t.title, 40, 435, 515, 34, navy, true);
  a.text(t.subtitle, 41, 499, 517, 18, navy);
  a.text(t.edition, 42, 782, 500, 13, white, true);
  const b = page();
  b.text(t.essentials, 37, 46, 525, 43, navy, true);
  b.text(t.space, 38, 140, 498, 18, navy, true);
  b.rect(40, 195, 93, 93, navy);
  b.text("F.", 54, 202, 69, 58, yellow, true);
  b.paragraph(t.margin, 185, 196, 363, 15, navy, 140);
  b.text(t.color, 38, 347, 503, 18, navy, true);
  b.rect(40, 395, 254, 96, navy);
  b.rect(294, 395, 261, 96, yellow);
  b.text("#0F2544", 59, 430, 173, 16, white, true);
  b.text("#FFCF24", 314, 430, 173, 16, navy, true);
  b.text(t.type, 38, 554, 500, 18, navy, true);
  b.text("Aa  012", 35, 609, 520, 72, navy, true);
  b.paragraph(t.fonts, 39, 720, 514, 14, navy);
}

export function facilitate({ page }: Publication, { facilitate: t }: PdfTexts) {
  const red = "#e34b2c";
  const a = page(true);
  a.rect(0, 0, 842, 595, red);
  a.photo("cutouts", 427, 0, 415, 595);
  a.text(t.series, 30, 31, 365, 13, white, true);
  a.text(t.title[0], 27, 141, 380, 91, white, true);
  a.text(t.title[1], 27, 236, 380, 91, white, true);
  a.text(t.subtitle, 31, 387, 354, 21, white);
  a.text(t.teams, 32, 537, 372, 13, white, true);
  const b = page(true);
  b.text(t.test, 30, 23, 772, 40, red, true);
  b.paragraph(t.prototype, 32, 96, 778, 15, dark, 60);
  [t.sketch, t.observe].forEach((title, i) => {
    const x = 32 + 396 * i;
    b.rect(x, 165, 377, 49, red);
    b.text(title, x + 13, 178, 352, 16, white, true);
    b.paragraph(i ? t.watch : t.draw, x, 239, 364, 14, dark, 90);
    for (let j = 0; j < 5; j++) b.rect(x, 341 + j * 39, 375, 1, "#c6b8ae");
  });
  b.text(t.close, 32, 539, 764, 15, red, true);
}

export function summer({ page }: Publication, { summer: t }: PdfTexts) {
  const blue = "#102e51", gold = "#ffcf30";
  const a = page();
  a.rect(0, 0, 595, 842, blue);
  a.rect(423, 0, 172, 422, gold);
  a.photo("cutouts", 0, 422, 595, 420);
  a.text(t.series, 32, 36, 348, 14, white, true);
  a.text(t.title[0], 28, 137, 376, 78, gold, true);
  a.text(t.title[1], 28, 215, 374, 78, gold, true);
  a.text(t.subtitle, 32, 354, 375, 20, white);
  a.text("01", 453, 41, 122, 64, blue, true);
  a.text(t.month, 451, 322, 124, 41, blue, true);
  const b = page();
  b.text(t.choose, 33, 33, 537, 42, blue, true);
  b.paragraph(t.hours, 35, 114, 521, 15, dark, 88);
  const courses = [
    [t.paperDate, t.paper, t.print],
    [t.lightDate, t.light, t.portraits],
    [t.bookDate, t.books, t.bind],
  ];
  courses.forEach(([when, title, detail], i) => {
    const y = 213 + i * 141;
    b.rect(35, y, 102, 90, gold);
    b.text(when, 48, y + 33, 81, 17, blue, true);
    b.text(title, 172, y, 382, 23, blue, true);
    b.paragraph(detail, 172, y + 43, 364, 14, blue, 84);
  });
  b.rect(0, 652, 595, 190, blue);
  b.text(t.deadline, 35, 687, 526, 23, gold, true);
  b.paragraph(t.apply, 35, 744, 519, 15, white);
}

export function seasons({ page }: Publication, { seasons: t }: PdfTexts) {
  const violet = "#2b2366", lilac = "#d2c7ff";
  const a = page(true);
  a.rect(0, 0, 842, 595, violet);
  a.text(t.series, 32, 32, 456, 14, lilac, true);
  a.text(t.title, 28, 74, 616, 60, white, true);
  a.text("2027", 663, 82, 151, 51, lilac);
  const quarters = [
    [t.winter, t.winterMonths, t.listen, t.interview, t.returns, t.wait, "#f2ed79"],
    [t.spring, t.springMonths, t.try, t.layouts, t.pickup, t.train, "#ffb481"],
    [t.summer, t.summerMonths, t.expand, t.stores, t.labels, t.reorder, lilac],
    [t.autumn, t.autumnMonths, t.review, t.sales, t.survey, t.targets, "#8ce1cb"],
  ];
  a.rect(33, 231, 775, 3, white);
  quarters.forEach(([q, months, title, first, second, third, color], i) => {
    const x = 33 + 199 * i;
    a.rect(x, 200, 68, 66, color);
    a.text(q, x + 13, 217, 52, 26, violet, true);
    a.text(months, x, 300, 166, 13, color, true);
    a.text(title, x, 342, 167, 28, white, true);
    [first, second, third].forEach((detail, j) => {
      const y = 415 + 45 * j;
      a.rect(x, y + 4, 8, 8, color);
      a.text(detail, x + 17, y, 156, 14, white);
    });
  });
}
