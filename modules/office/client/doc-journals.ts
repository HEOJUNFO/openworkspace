import { HorizontalAlign } from "@univerjs/core";
import type { DocLayout } from "./doc-layout";
import type { SmartDocTexts } from "./doc-texts";

export async function reflection({ label, title, heading, paragraph, table, serif }: DocLayout, text: SmartDocTexts["reflection"]) {
  const nut = "#73442b", gilt = "#a57234", oat = "#f9f1e4", centre = HorizontalAlign.CENTER;
  label(text.months, { align: centre, color: nut, rule: gilt });
  title(text.title, { color: nut, size: 38, face: serif, align: centre, before: 16 });
  paragraph(text.subtitle, { color: nut, italic: true, align: centre, face: serif, size: 16, rule: gilt, after: 23 });
  paragraph(text.quote, { color: nut, background: oat, size: 15, spacing: 2, align: centre, face: serif });
  heading(text.moments, { color: nut, face: serif, size: 22 });
  table([
    [text.season, text.moment, text.reason],
    [text.spring, text.table, text.tools],
    [text.summer, text.train, text.conversation],
    [text.autumn, text.soup, text.group],
    [text.winter, text.story, text.singing],
  ], { widths: [17, 38, 45], header: nut, stripe: oat, size: 12 });
  heading(text.lesson, { color: nut, face: serif, size: 22 });
  paragraph(text.invitation, { face: serif, size: 15 });
  heading(text.year, { color: nut, face: serif, size: 22 });
  paragraph(text.thanks, { checked: true });
  paragraph(text.invite, { checked: false });
  label(text.word, { color: nut, align: centre, before: 15, rule: gilt });
}

export async function intentions({ label, title, heading, paragraph, table, banner, serif }: DocLayout, text: SmartDocTexts["intentions"]) {
  const russet = "#8f4229", sand = "#fbefe0";
  banner("dunes", text.sunrise, 155);
  title(text.title, { size: 38, face: serif, color: russet });
  label(text.masthead, { color: russet, rule: russet });
  table([
    [text.mornings, text.sketches, text.trails],
    [text.walks, text.drawing, text.route],
  ], { widths: [1, 1, 1], header: sand, headerInk: russet, color: russet, size: 13 });
  heading(text.seasons, { color: russet, face: serif, size: 22 });
  table([
    [text.quarter, text.start, text.habit],
    [text.winter, text.canal, text.gloves],
    [text.spring, text.orchard, text.friend],
    [text.summer, text.lake, text.jetty],
    [text.autumn, text.hill, text.date],
  ], { widths: [19, 40, 41], header: russet, stripe: sand, size: 12 });
  heading(text.january, { color: russet, face: serif, size: 21 });
  paragraph(text.bridge, { checked: true });
  paragraph(text.bank, { checked: false });
  paragraph(text.revisit, { checked: false });
  paragraph(text.review, { color: russet, inset: 12, before: 10, spacing: 1.65, background: sand });
}

export async function outline({ label, title, heading, paragraph, table, serif }: DocLayout, text: SmartDocTexts["outline"]) {
  const ink = "#282522", stone = "#f2efe9", red = "#993727";
  label(text.masthead, { rule: ink });
  title(text.title, { size: 44, face: serif, color: ink });
  paragraph(text.premise, { size: 17, face: serif, italic: true, background: stone, inset: 12, spacing: 1.45 });
  heading(text.cast, { face: serif, size: 22 });
  table([
    [text.name, text.want, text.hide],
    [text.clerk, text.find, text.address],
    [text.pilot, text.leave, text.picture],
  ], { widths: [22, 37, 41], header: ink, stripe: stone, size: 12 });
  heading(text.turns, { face: serif, size: 22 });
  table([
    [text.envelope, text.crossing, text.darkroom],
    [text.coat, text.printed, text.negative],
  ], { widths: [1, 1, 1], header: stone, headerInk: red, size: 12 });
  heading(text.scene, { face: serif, size: 22 });
  paragraph(text.engine);
  paragraph(text.plant, { checked: true });
  paragraph(text.decide, { checked: false });
  label(text.question, { color: red, before: 14, rule: red });
}

export async function timetable({ title, heading, paragraph, table }: DocLayout, text: SmartDocTexts["timetable"]) {
  const plum = "#523a60", peach = "#ffeddf", mint = "#e6f5ee", blue = "#e9f2ff", lilac = "#f3ecf9";
  paragraph(text.masthead, { color: plum, background: peach, inset: 12, spacing: 2, bold: true });
  title(text.title, { size: 36, color: plum });
  paragraph(text.start, { size: 14 });
  table([
    [text.time, text.mon, text.tue, text.wed, text.thu, text.fri],
    ["09:00", text.drawing, text.type, text.drawing, text.research, text.type],
    ["10:30", text.critique, text.reading, text.workshop, text.library, text.seminar],
    ["12:00", text.lunch, text.lunch, text.lunch, text.lunch, text.lunch],
    ["13:00", text.studio, text.research, text.studio, text.typeLab, text.workshop],
    ["15:00", text.tutorial, text.sketching, text.library, text.critique, text.open],
  ], { widths: [13, 17, 17, 19, 17, 17], header: plum, rowColors: [plum, lilac, blue, peach, mint, lilac], emphasizeFirst: true, size: 12 });
  heading(text.rooms, { color: plum });
  table([
    [text.place, text.classes, text.bring],
    [text.hall, text.drawingClass, text.sketchbook],
    [text.print, text.typeClass, text.apron],
    [text.workshopRoom, text.studioClass, text.pass],
  ], { widths: [25, 33, 42], header: blue, headerInk: plum, stripe: lilac, size: 12 });
  heading(text.deadlines, { color: plum });
  paragraph(text.book, { checked: true });
  paragraph(text.submit, { checked: false });
  paragraph(text.leave, { checked: false });
  paragraph(text.assessment, { color: plum, background: peach, bold: true, before: 8, inset: 11, spacing: 2 });
}
