import { HorizontalAlign } from "@univerjs/core";
import type { DocLayout } from "./doc-layout";
import type { DocTexts } from "./doc-texts";

export async function formal({ label, heading, paragraph, serif }: DocLayout, text: DocTexts["formal"]) {
  const pine = "#144f53", brass = "#966e3f";
  paragraph("F  /  P                    Finch & Park", { size: 29, bold: true, face: serif, color: pine, rule: brass });
  label(text.reference, { color: brass, before: 4, after: 32 });
  paragraph(text.date, { align: HorizontalAlign.RIGHT, color: pine });
  paragraph(text.recipient, { bold: true });
  paragraph(text.position, { after: 3 });
  paragraph("72 Orchard Lane, Eastbank", { after: 22 });
  heading(text.subject, { color: pine, size: 19, face: serif });
  paragraph(text.greeting, { before: 12 });
  paragraph(text.visit, { size: 13, face: serif, spacing: 1.4 });
  paragraph(text.survey, { size: 13, face: serif, spacing: 1.4 });
  paragraph(text.followUp, { size: 13, face: serif, spacing: 1.4, after: 23 });
  paragraph(text.closing, { face: serif });
  paragraph("Iris Finch", { face: serif, italic: true, color: pine, size: 23, after: 2 });
  paragraph(text.role, { color: pine });
  label("FINCH & PARK     /     16 WATER STREET                        studio@fp.example", { rule: brass, before: 28, color: pine });
}

export async function decision({ label, title, heading, paragraph, table }: DocLayout, text: DocTexts["decision"]) {
  const lemon = "#ffed9d", ink = "#272414";
  label(text.masthead, { rule: ink });
  title(text.title, { size: 35, color: ink });
  paragraph(text.request, { size: 15, bold: true, background: lemon, spacing: 1.55, inset: 12 });
  heading(text.known, { size: 17, before: 19 });
  paragraph(text.visitors);
  heading(text.options, { size: 17 });
  table([
    [text.option, text.cost, text.tradeoff],
    [text.current, "$0", text.noAccess],
    [text.thursdays, "$1,280", text.shift],
    [text.weekdays, "$6,400", text.vendors],
  ], { widths: [32, 22, 46], header: ink, stripe: "#fff5cc", emphasizeFirst: true });
  heading(text.recommendation, { size: 17 });
  paragraph(text.trial);
  paragraph(text.criteria, { bold: true, color: ink });
  paragraph(text.decision, { background: lemon, inset: 12, bold: true, spacing: 1.8, before: 14 });
}

export async function forest({ label, title, heading, paragraph, table, image, serif }: DocLayout, text: DocTexts["forest"]) {
  const deep = "#0b3e33", mint = "#b8f2da";
  paragraph(text.masthead, { bold: true, size: 11, color: mint, background: deep, inset: 13, spacing: 1.6, after: 0 });
  await image("river", text.river, 418);
  title(text.title, { color: deep, size: 43, face: serif, bold: false });
  paragraph(text.subtitle, { size: 21, color: deep, rule: "#56af90", after: 19 });
  paragraph(text.summary, { size: 15, face: serif });
  label(text.survey, { color: deep, before: 18 });
  label(text.resultsLabel, { nextPage: true, rule: deep });
  heading(text.resultsTitle, { color: deep, size: 27, face: serif });
  paragraph(text.rate, { color: deep, size: 19, bold: true, spacing: 1.7, background: mint, inset: 12 });
  paragraph(text.mix, { size: 14 });
  table([
    [text.section, text.planted, text.alive, text.survival],
    [text.shaded, "500", "450", "90%"],
    [text.farm, "400", "348", "87%"],
    [text.bend, "300", "210", "70%"],
    [text.all, "1,200", "1,008", "84%"],
  ], { widths: [37, 21, 21, 21], header: deep, stripe: "#e2f4eb", right: [1, 2, 3], size: 12 });
  heading(text.season, { color: deep });
  paragraph(text.replace);
  heading(text.method, { color: deep });
  paragraph(text.count);
  label(text.source, { before: 16, color: deep, rule: deep });
}

export async function yearbook({ label, title, heading, paragraph, table, image, serif }: DocLayout, text: DocTexts["yearbook"]) {
  const yellow = "#ffdc00", black = "#20201d";
  paragraph("●        ◒", { color: black, background: yellow, size: 68, bold: false, spacing: 1.7, align: HorizontalAlign.CENTER, after: 0 });
  paragraph("◐             ○", { color: yellow, background: black, size: 59, spacing: 1.6, align: HorizontalAlign.CENTER });
  title(text.title, { size: 38, color: black, before: 28 });
  paragraph(text.masthead, { bold: true, color: black, rule: black, size: 14, after: 23 });
  paragraph(text.summary, { size: 17, face: serif });
  table([
    ["12", "24", "6"],
    [text.commissions, text.collaborators, text.exhibitions],
  ], { widths: [1, 1, 1], header: yellow, headerInk: black, color: black, size: 16 });
  label(text.selection, { rule: black, nextPage: true });
  heading(text.sound, { size: 29 });
  await image("swatch", text.samples, 220);
  paragraph(text.programme, { bold: true, background: yellow, spacing: 1.6, inset: 12 });
  paragraph(text.score);
  paragraph(text.installation, { bold: true, background: yellow, spacing: 1.6, inset: 12 });
  paragraph(text.dance);
  heading(text.lessons);
  paragraph(text.exchange);
}
