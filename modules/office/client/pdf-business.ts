import type { PdfTexts } from "./pdf-texts";
import { dark, serif, white, type Publication } from "./pdf-layout";

export function specimen({ page }: Publication, { specimen: t }: PdfTexts) {
  const teal = "#106366";
  const a = page();
  a.text(t.series, 35, 35, 535, 12, teal, true);
  a.text(t.title, 33, 81, 524, 52, dark, true);
  a.photo("lamp", 36, 178, 523, 266);
  a.text(t.subtitle, 35, 481, 520, 24, teal, true);
  a.paragraph(t.description, 36, 537, 235, 14, dark, 190);
  [[t.finish, t.red], [t.height, "32 cm"], [t.diameter, "24 cm"], [t.cable, "1.8 m"]].forEach(([key, value], i) => {
    const y = 538 + i * 41;
    a.rect(309, y - 9, 248, 1, teal);
    a.text(key, 309, y, 104, 14, teal, true);
    a.text(value, 441, y, 114, 14);
  });
  a.rect(0, 743, 595, 99, teal);
  a.text("$185    /    L-305", 35, 773, 273, 19, white, true);
  a.text(t.orders, 314, 780, 245, 13, white);
}

export function ratecard({ page }: Publication, { ratecard: t }: PdfTexts) {
  const rust = "#9c482c";
  const a = page();
  a.text("TABLE   /   04", 35, 37, 302, 14, rust, true);
  a.text(t.kit, 444, 37, 112, 14, rust, true);
  a.text("Gather", 31, 73, 547, 92, rust, false, serif);
  a.text(t.subtitle, 36, 202, 518, 15);
  a.photo("baristas", 36, 258, 298, 267);
  a.photo("ginger", 342, 258, 217, 267);
  a.photo("matcha", 36, 533, 193, 172);
  a.photo("pour", 237, 533, 322, 172);
  a.text(t.audience, 35, 754, 328, 17, dark, true);
  a.text(t.season, 401, 756, 158, 14, rust, true);
  const b = page();
  b.rect(0, 0, 595, 842, "#fcf3e8");
  b.text(t.partnership, 34, 44, 525, 44, rust, true);
  b.paragraph(t.readers, 36, 132, 503, 17, dark, 90);
  const slots = [
    [t.newsletter, "$650", t.placement],
    [t.visit, "$1,800", t.interview],
    [t.sponsor, "$4,200", t.offer],
  ];
  slots.forEach(([title, price, detail], i) => {
    const y = 250 + i * 141;
    b.rect(35, y - 18, 525, 1, rust);
    b.text(title, 35, y, 332, 24, dark, true);
    b.text(price, 433, y, 122, 24, rust, true);
    b.paragraph(detail, 35, y + 47, 429, 14, dark, 69);
  });
  b.text(t.booking, 35, 722, 528, 20, rust, true);
  b.text(t.rates, 35, 772, 528, 13);
}

export function furnish({ page }: Publication, { furnish: t }: PdfTexts) {
  const ochre = "#864b28", linen = "#f2eee5";
  const a = page();
  a.rect(0, 0, 595, 842, linen);
  a.text(t.series, 38, 32, 300, 12, ochre, true);
  a.text(t.collection, 449, 32, 126, 12, ochre, true);
  a.photo("sofa", 38, 82, 519, 567);
  a.text(t.title, 33, 683, 533, 54, dark, false, serif);
  a.text(t.subtitle, 40, 780, 482, 15, ochre);
  const b = page();
  b.text(t.selection, 35, 29, 524, 36, dark, false, serif);
  const pieces = [
    ["sofa", "Dune", t.sofa, "192 x 89 x 73 cm", t.velvet, "$1,860"],
    ["lamp", "Arc", t.lamp, "24 x 24 x 32 cm", t.red, "$185"],
    ["swatch", "Palette", t.samples, "15 x 20 cm", t.set, "$72"],
  ] as const;
  pieces.forEach(([image, title, type, size, finish, price], i) => {
    const y = 115 + i * 211;
    b.photo(image, 35, y, 254, 184);
    b.text(title, 316, y + 7, 230, 26, ochre, true);
    [type, size, finish, price].forEach((item, j) => b.text(item, 317, y + 62 + j * 29, 228, 14, dark, j === 3));
  });
  b.rect(35, 752, 527, 1, ochre);
  b.text(t.orders, 35, 779, 528, 12, ochre);
}

export function nocturne({ page }: Publication, { nocturne: t }: PdfTexts) {
  const night = "#231338", pink = "#ff9ad9";
  const a = page();
  a.rect(0, 0, 595, 842, night);
  a.photo("opera", 0, 283, 595, 474);
  a.text(t.venue, 34, 34, 521, 15, pink, true);
  a.text("Nocturne", 28, 98, 540, 109, white, true);
  a.text(t.subtitle, 35, 231, 514, 21, pink);
  a.text(t.prospectus, 36, 788, 324, 13, white, true);
  a.text(t.edition, 455, 788, 116, 13, pink, true);
  const b = page();
  b.rect(0, 0, 595, 842, night);
  b.text(t.join, 33, 34, 529, 48, white, true);
  b.paragraph(t.funding, 36, 122, 491, 17, pink, 110);
  const levels = [
    [t.lead, "$8,000", t.score],
    [t.screen, "$3,000", t.screening],
    [t.access, "$1,000", t.tickets],
  ];
  levels.forEach(([name, fee, value], i) => {
    const y = 243 + 131 * i;
    b.rect(35, y, 522, 1, pink);
    b.text(name, 36, y + 22, 175, 23, white, true);
    b.text(fee, 36, y + 65, 175, 17, pink);
    b.paragraph(value, 233, y + 24, 320, 15, white, 96);
  });
  b.rect(0, 678, 595, 164, pink);
  b.text(t.deadline, 35, 712, 512, 25, night, true);
  b.text(t.contact, 36, 767, 510, 16, night);
}

export function foresee({ page }: Publication, { foresee: t }: PdfTexts) {
  const blue = "#18347c", lemon = "#ffd13c";
  const a = page();
  a.rect(0, 0, 595, 842, lemon);
  a.text(t.series, 33, 29, 507, 14, blue, true);
  a.text(t.title, 24, 69, 548, 96, blue, true);
  a.photo("monster", 0, 201, 595, 335);
  a.rect(0, 536, 595, 306, blue);
  a.text(t.subtitle, 31, 565, 538, 29, white, true);
  const signals = [
    ["01", t.edges, t.cut],
    ["02", t.characters, t.mascot],
    ["03", t.inks, t.overlap],
  ];
  signals.forEach(([n, label, body], i) => {
    const y = 638 + i * 63;
    a.text(n, 33, y, 42, 15, lemon, true);
    a.text(label, 79, y, 159, 15, white, true);
    a.paragraph(body, 243, y, 318, 13, white, 56);
  });
}
