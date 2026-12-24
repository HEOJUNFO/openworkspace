import type { DocLayout } from "./doc-layout";
import type { DocTexts } from "./doc-texts";

export async function inside({ label, title, heading, paragraph, table, image, serif }: DocLayout, text: DocTexts["inside"]) {
  const plum = "#57213f", grey = "#f3eff1";
  label(text.issue, { rule: plum });
  title(text.title, { size: 43, italic: true, color: plum });
  await image("atelier", text.desks, 242);
  heading(text.lunch, { size: 22 });
  paragraph(text.move);
  paragraph(text.quote, { size: 15, face: serif, italic: true, color: plum });
  table([
    [text.people, text.call],
    [text.welcome, text.sketch],
  ], { widths: [1, 1], header: plum, rowColors: [plum, grey], size: 12 });
  label(text.next, { color: plum, rule: plum, before: 12 });
}

export async function casebook({ label, title, heading, paragraph, table, image, serif }: DocLayout, text: DocTexts["casebook"]) {
  const gold = "#996000", charcoal = "#242525";
  label(text.masthead, { color: gold, rule: "#e8ac14" });
  title(text.title, { size: 37, face: serif, color: charcoal });
  await image("pour", text.pot, 380);
  paragraph(text.savings, { color: gold, size: 31, bold: true, after: 3 });
  paragraph(text.summary, { size: 15, face: serif });
  heading(text.problem, { color: gold });
  paragraph(text.queue, { size: 13 });
  label(text.client, { rule: "#e8ac14", before: 11 });
  label(text.results, { nextPage: true, rule: "#e8ac14", color: gold });
  heading(text.solution, { size: 26, face: serif });
  paragraph(text.shelves);
  await image("baristas", text.team, 248);
  heading(text.morning, { color: gold });
  table([
    [text.metric, text.before, text.after],
    [text.pickup, text.originalTime, text.newTime],
    [text.orders, "68", "83"],
    [text.remakes, "3.1", "2.2"],
  ], { widths: [50, 25, 25], header: charcoal, stripe: "#fff3cd", right: [1, 2] });
  paragraph(text.quote, { face: serif, size: 16, color: gold, before: 14 });
  label(text.speaker);
  paragraph(text.next);
}

export async function progress({ label, title, heading, paragraph, table }: DocLayout, text: DocTexts["progress"]) {
  const teal = "#006a70", sky = "#ddf4f1";
  label(text.masthead, { rule: teal, color: teal });
  title(text.title, { size: 44 });
  paragraph(text.statusLine, { size: 16, bold: true, color: teal, background: sky, inset: 12, spacing: 1.6 });
  paragraph(text.summary, { size: 14 });
  heading(text.milestones, { color: teal });
  table([
    [text.area, text.installed, text.owner, text.status],
    [text.west, "24 / 24", "Iris", text.complete],
    [text.hall, "12 / 16", "Ken", text.underway],
    [text.east, "6 / 20", "Jo", text.waiting],
  ], { widths: [32, 19, 18, 31], header: teal, stripe: sky, emphasizeFirst: true, size: 12 });
  heading(text.risks, { color: teal });
  paragraph(text.delay);
  heading(text.actions, { color: teal });
  paragraph(text.permit, { checked: false });
  paragraph(text.map, { checked: false });
  paragraph(text.fixings, { checked: true });
  label(text.review, { color: teal, before: 12, rule: teal });
}

export async function friday({ label, title, heading, paragraph, table, image, serif }: DocLayout, text: DocTexts["friday"]) {
  const sand = "#eee4d6", brown = "#614435";
  label(text.masthead, { color: brown, rule: brown });
  title(text.title, { color: brown, face: serif, size: 41, bold: false });
  await image("swatch", text.swatches, 204);
  paragraph(text.proof, { size: 15, face: serif, before: 5 });
  table([
    ["12 / 14", "3", "1"],
    [text.pages, text.readers, text.question],
  ], { widths: [1, 1, 1], header: sand, headerInk: brown, size: 13, color: brown });
  heading(text.lesson, { size: 19, face: serif, color: brown });
  paragraph(text.map);
  heading(text.next, { size: 19, face: serif, color: brown });
  paragraph(text.plan);
  paragraph(text.approval, { color: brown, background: sand, spacing: 1.6, inset: 12, bold: true });
}
