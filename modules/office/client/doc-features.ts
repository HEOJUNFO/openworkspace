import { HorizontalAlign } from "@univerjs/core";
import type { DocLayout } from "./doc-layout";
import type { DocTexts } from "./doc-texts";

export async function encore({ label, title, heading, paragraph, table, image, serif }: DocLayout, text: DocTexts["encore"]) {
  const copper = "#8a4726", middle = HorizontalAlign.CENTER;
  label(text.series, { color: copper, align: middle, rule: copper });
  title(text.title, { face: serif, size: 42, bold: false, align: middle });
  await image("concert", text.stage, 280);
  heading(text.venues, { size: 23, face: serif, color: copper, align: middle });
  paragraph(text.introduction, { face: serif, size: 14, spacing: 1.3 });
  table([
    [text.courtyard, text.boiler, text.hall],
    [text.prelude, text.songs, text.meet],
  ], { widths: [32, 36, 32], header: "#f7efe1", headerInk: copper, size: 11 });
  paragraph(text.arrival, { before: 11 });
  label("THE MILL    /    24 Canal Walk                         music@mill.example", { color: copper, rule: copper });
}

export async function credits({ label, title, heading, paragraph, table, photo, serif }: DocLayout, text: DocTexts["credits"]) {
  const ink = "#202123";
  const portrait = await photo("cast", text.portrait, 192, 160, { after: 0 });
  table([[portrait, () => {
    title("Jun Ito", { size: 36, color: ink, after: 6 });
    label(text.disciplines, { color: ink, rule: ink });
    paragraph(text.location, { size: 12 });
    paragraph("jun@cast.example", { size: 12 });
  }]], { widths: [29, 71] });
  heading(text.theatre, { rule: ink, before: 9 });
  table([
    [text.production, text.role, text.venue, text.year],
    [text.station, text.conductor, "West Hall", "2026"],
    [text.snow, "Ken", "Harbour Stage", "2025"],
    [text.orchard, text.doctor, "Studio Nine", "2024"],
  ], { widths: [34, 24, 28, 14], header: ink, stripe: "#eeeeee", size: 11, emphasizeFirst: true });
  heading(text.screen, { rule: ink });
  paragraph(text.film);
  paragraph(text.documentary);
  heading(text.training, { rule: ink });
  paragraph(text.diploma);
  paragraph(text.movement);
  heading(text.skills, { rule: ink });
  paragraph(text.availability, { face: serif, size: 14 });
  label(text.agent, { before: 16 });
}

export async function neighbours({ label, title, heading, paragraph, table, image, serif }: DocLayout, text: DocTexts["neighbours"]) {
  const grass = "#28603c", lime = "#e1efb9";
  title(text.title, { face: serif, color: grass, align: HorizontalAlign.CENTER, size: 41 });
  label(text.issue, { color: grass, align: HorizontalAlign.CENTER });
  await image("garden", text.daisies, 235);
  paragraph(text.date, { color: grass, background: lime, size: 17, bold: true, spacing: 1.6, align: HorizontalAlign.CENTER });
  paragraph(text.invitation);
  table([
    [text.when, text.what, text.where],
    ["09:00", text.tools, text.gate],
    ["09:30", text.planting, text.path],
    ["11:30", text.swap, text.courtyard],
  ], { widths: [18, 56, 26], header: grass, stripe: "#edf4df", emphasizeFirst: true });
  heading(text.help, { color: grass, face: serif });
  paragraph(text.volunteers);
  label(text.rain, { color: grass, rule: grass });
}

export async function dispatch({ label, title, heading, paragraph, table, image, serif }: DocLayout, text: DocTexts["dispatch"]) {
  const honey = "#ffcb35", espresso = "#372319";
  label(text.issue, { rule: espresso, color: espresso });
  title(text.title, { size: 42, color: espresso });
  await image("baristas", text.baristas, 306);
  paragraph(text.opening, { color: espresso, background: honey, inset: 14, size: 16, bold: true, spacing: 1.7 });
  paragraph(text.tasting, { face: serif, size: 14 });
  table([
    [text.shop, text.home, text.next],
    [text.blend, text.card, text.workshop],
  ], { widths: [1, 1, 1], header: espresso, rowColors: [espresso,"#fff3d6"], size: 11 });
  heading(text.reserve, { size: 18, color: espresso });
  paragraph(text.booking, { rule: honey });
}
