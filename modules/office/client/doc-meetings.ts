import type { DocLayout } from "./doc-layout";
import type { SmartDocTexts } from "./doc-texts";

export async function teamroom({ label, title, heading, paragraph, table, image }: DocLayout, text: SmartDocTexts["teamroom"]) {
  const green = "#125649", mint = "#ebf5ef";
  await image("atelier", text.studio, 172);
  title(text.title, { color: green, size: 35 });
  label(text.meeting, { color: green, after: 12 });
  paragraph(text.question, { bold: true, background: mint, inset: 12, spacing: 1.65 });
  heading(text.agenda, { color: green });
  table([
    [text.time, text.topic, text.lead],
    ["10:00", text.route, "Mina"],
    ["10:10", text.compare, "Jo"],
    ["10:25", text.assign, "Eli"],
  ], { widths: [16, 64, 20], header: green, stripe: mint, emphasizeFirst: true, size: 12 });
  heading(text.record, { color: green });
  paragraph(text.decision);
  heading(text.followUp, { color: green });
  paragraph(text.print, { checked: false });
  paragraph(text.invite, { checked: false });
  paragraph(text.reserve, { checked: true, color: green });
  heading(text.next, { color: green });
  paragraph(text.review);
}
