import type { DocLayout } from "./doc-layout";
import type { SmartDocTexts } from "./doc-texts";

export async function clientroom({ label, title, heading, paragraph, table, image, serif }: DocLayout, text: SmartDocTexts["clientroom"]) {
  const ink = "#292438", sand = "#fbecda", blue = "#e4effb";
  await image("swatch", text.paper, 128);
  label(text.masthead, { color: ink, rule: ink });
  title("North Pier Coffee", { size: 36, face: serif, color: ink });
  paragraph(text.identity, { italic: true, size: 15 });
  table([
    [text.brief, text.review],
    [text.design, text.choice],
  ], { widths: [1, 1], header: blue, headerInk: ink, rowColors: [blue, sand], size: 13 });
  heading(text.approvals, { color: ink });
  table([
    [text.work, text.stage, text.reviewer, text.due],
    [text.wordmark, text.options, "Lin", text.wordmarkDue],
    [text.cup, text.proof, "Mo", text.cupDue],
    [text.sign, text.measure, "Remy", text.signDue],
  ], { widths: [21, 43, 18, 18], header: ink, stripe: blue, size: 12 });
  heading(text.delivery, { color: ink });
  paragraph(text.tests, { checked: true });
  paragraph(text.artwork, { checked: false });
  paragraph(text.licences, { checked: false });
  label(text.contact, { rule: ink, before: 14 });
}

export async function oneonone({ label, title, heading, paragraph, table, banner, serif }: DocLayout, text: SmartDocTexts["oneonone"]) {
  const ink = "#222222", smoke = "#f1f0ed", poppy = "#a52c25";
  banner("ridge", text.sun, 153);
  title(text.title, { color: ink, size: 32 });
  label(text.meeting, { color: poppy, rule: ink });
  table([
    [text.before, text.questions],
    [text.preparation, text.prompts],
  ], { widths: [42, 58], header: ink, rowColors: [ink, smoke], size: 13 });
  heading(text.success, { color: ink });
  paragraph(text.workshop);
  heading(text.practice, { color: ink });
  paragraph(text.quote, { size: 17, face: serif, italic: true, color: poppy });
  paragraph(text.review);
  heading(text.next, { color: ink });
  paragraph(text.agenda, { checked: false });
  paragraph(text.feedback, { checked: false });
  label(text.followUp, { rule: ink, before: 13 });
}

export async function bookshelf({ label, title, heading, paragraph, table, image, serif }: DocLayout, text: SmartDocTexts["bookshelf"]) {
  const cocoa = "#503922", earth = "#8a5227", straw = "#f9f1dc";
  await image("reading", text.library, 178);
  title(text.title, { face: serif, bold: false, size: 39, color: cocoa });
  label(text.season, { color: earth, rule: earth });
  table([
    [text.current, text.next, text.finished],
    [text.ferry, text.winter, text.orchard],
    [text.progress, text.essays, text.rating],
  ], { widths: [1, 1, 1], header: straw, headerInk: earth, color: cocoa, stripe: straw, size: 12 });
  heading(text.ferry, { face: serif, size: 24, color: cocoa });
  paragraph(text.quote, { face: serif, size: 17, italic: true, inset: 18, spacing: 1.9, background: straw, color: cocoa });
  paragraph(text.source, { color: earth, bold: true, size: 11 });
  paragraph(text.notes, { face: serif, size: 15, spacing: 1.35 });
  heading(text.club, { face: serif, color: cocoa, size: 21 });
  paragraph(text.question, { checked: false });
  paragraph(text.sketch, { checked: false });
  label(text.meeting, { color: earth, before: 15, rule: earth });
}

export async function weekplan({ label, title, heading, paragraph, table, banner }: DocLayout, text: SmartDocTexts["weekplan"]) {
  const purple = "#533978", teal = "#08625e", mist = "#e7f5f2";
  banner("tide", text.banner, 100);
  title(text.title, { size: 34, color: teal });
  label(text.priority, { color: purple, rule: purple });
  table([
    [text.mon, text.tue, text.wed, text.thu, text.fri],
    [text.edit, text.photograph, text.assemble, text.proof, text.publish],
    [text.copy, text.covers, text.captions, text.test, text.release],
    [text.prices, text.files, text.layout, text.colour, text.notify],
  ], { widths: [1, 1, 1, 1, 1], header: teal, rowColors: [teal, mist, "#f6f0fc", mist], size: 12 });
  heading(text.goals, { color: purple });
  paragraph(text.permission, { checked: true });
  paragraph(text.approval, { checked: false });
  paragraph(text.mobile, { checked: false });
  heading(text.reserved, { color: teal });
  table([
    [text.block, text.when, text.partner],
    [text.studio, text.shoot, "Imani"],
    [text.pickup, text.collect, "West Print"],
    [text.review, text.check, "Kit"],
  ], { widths: [32, 35, 33], header: purple, stripe: "#f6f0fc", size: 12 });
  heading(text.friday, { color: purple });
  paragraph(text.reflection, { italic: true, color: teal, background: mist, inset: 12, spacing: 1.8 });
}
