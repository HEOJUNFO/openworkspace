import type { DocLayout } from "./doc-layout";
import type { DocTexts } from "./doc-texts";

export async function annualreport({ label, title, heading, paragraph, table, image, serif }: DocLayout, text: DocTexts["annualreport"]) {
  const ink = "#17191c", ochre = "#ffad00";
  label(text.masthead, { rule: ochre, after: 22 });
  await image("facade", text.tower, 405);
  title(text.title, { size: 55, color: ink, before: 11, after: 0 });
  paragraph("2026", { size: 46, bold: true, color: ink, rule: ochre, after: 22 });
  paragraph(text.subtitle, { size: 22, face: serif });
  paragraph(text.summary, { size: 14, color: "#55585d" });
  paragraph(text.highlights, { before: 26, bold: true, background: "#ffcd54", color: ink, inset: 12, spacing: 2 });
  label(text.resultsLabel, { nextPage: true, rule: ochre, after: 24 });
  heading(text.resultsTitle, { size: 32, color: ink });
  paragraph(text.results, { size: 14, face: serif, after: 18 });
  table([
    [text.portfolio, "2025", "2026", text.change],
    [text.buildings, "12", "18", "+6"],
    [text.area, "26,000", "34,800", "+34%"],
    [text.occupancy, "81%", "89%", text.points],
    [text.revenue, text.previousRevenue, text.currentRevenue, "+19%"],
  ], { widths: [39, 19, 19, 23], header: ink, stripe: "#fff3d5", right: [1, 2, 3] });
  heading(text.changes);
  paragraph(text.design);
  paragraph(text.savings, { size: 16, face: serif, background: "#fff3d5", spacing: 1.5, inset: 12 });
  heading(text.investment);
  paragraph(text.plan, { after: 16 });
  label(text.source, { rule: ochre });
}
