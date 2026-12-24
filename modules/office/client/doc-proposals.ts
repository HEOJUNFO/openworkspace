import { HorizontalAlign } from "@univerjs/core";
import type { DocLayout } from "./doc-layout";
import type { DocTexts } from "./doc-texts";

export async function ceramics({ label, title, heading, paragraph, table, image, serif }: DocLayout, text: DocTexts["ceramics"]) {
  const rust = "#922914", cream = "#fcebdd";
  label(text.masthead, { color: rust, rule: rust });
  await image("wheel", text.maker, 412);
  label(text.series, { color: rust, before: 7 });
  title(text.title, { size: 50, color: rust, face: serif });
  paragraph(text.subtitle, { size: 21, face: serif });
  paragraph(text.summary, { color: "#582d24", size: 14, background: cream, spacing: 1.44, inset: 10 });
  label(text.recipient, { before: 20, color: rust });
  label(text.scopeLabel, { nextPage: true, color: rust, rule: rust });
  heading(text.scopeTitle, { face: serif, color: rust, size: 31 });
  paragraph(text.shoot, { size: 14 });
  heading(text.estimate, { color: rust });
  table([
    [text.work, text.delivery, text.fee],
    [text.planning, text.shotList, "$450"],
    [text.photography, text.location, "$2,400"],
    [text.retouching, text.photos, "$960"],
    [text.total, text.beforeTax, "$3,810"],
  ], { widths: [30, 48, 22], header: rust, stripe: cream, emphasizeFirst: true, right: [2] });
  heading(text.schedule, { color: rust });
  paragraph(text.approval);
  paragraph(text.selection);
  paragraph(text.transfer);
  heading(text.book, { color: rust });
  paragraph(text.booking);
  label(text.contact, { color: rust, rule: rust, before: 15 });
}

export async function campaign({ label, title, heading, paragraph, table, image, serif }: DocLayout, text: DocTexts["campaign"]) {
  const red = "#be3918", ink = "#222026";
  label(text.masthead, { color: red, rule: red });
  title(text.title, { size: 42, color: ink });
  await image("soda", text.soda, 286);
  paragraph(text.orders, { size: 26, color: "#ffffff", bold: true, background: red, inset: 16, spacing: 1.45 });
  paragraph(text.summary, { size: 15, color: ink, before: 5 });
  heading(text.discovery, { color: red });
  table([
    [text.channel, text.spend, text.newOrders, text.cost],
    [text.cart, "$4,500", "960", "$4.69"],
    [text.video, "$7,200", "840", "$8.57"],
    [text.search, "$6,300", "630", "$10.00"],
    [text.all, "$18,000", "2,430", "$7.41"],
  ], { widths: [32, 20, 22, 26], header: ink, stripe: "#ffe8df", right: [1, 2, 3] });
  label(text.attribution, { color: red, before: 10 });
  label(text.repeatLabel, { nextPage: true, color: red, rule: red });
  heading(text.repeatTitle, { size: 35 });
  paragraph("31%", { size: 54, color: red, bold: true });
  paragraph(text.repeat, { size: 16, face: serif });
  heading(text.experiment, { color: red });
  paragraph(text.budget);
  table([
    [text.owner, text.action, text.due],
    ["Aya", text.times, text.timesDue],
    ["Luis", text.codes, text.codesDue],
    ["Tao", text.count, text.countDue],
  ], { widths: [21, 57, 22], header: red, stripe: "#ffe8df", emphasizeFirst: true });
  heading(text.rule);
  paragraph(text.criteria, { bold: true, background: "#ffe8df", spacing: 1.55, inset: 12 });
}

export async function consult({ label, title, heading, paragraph, table, serif }: DocLayout, text: DocTexts["consult"]) {
  const teal = "#005660", salmon = "#b64133", peach = "#ffe4d8";
  paragraph("01    /    02", { size: 18, bold: true, color: salmon, align: HorizontalAlign.RIGHT, rule: teal, after: 46 });
  paragraph("■ ● ◢", { size: 48, color: teal, spacing: 1, after: 4 });
  paragraph("◥ ◒ ■", { size: 48, color: salmon, spacing: 1, after: 28 });
  title(text.title, { size: 50, color: teal });
  paragraph(text.subtitle, { size: 20, color: teal, face: serif, after: 36 });
  paragraph(text.summary, { size: 16, spacing: 1.36, after: 30 });
  table([
    [text.duration, text.sites, text.fee],
    [text.weeks, text.clinics, "$24,000"],
  ], { widths: [32, 36, 32], header: teal, stripe: peach, size: 14 });
  label(text.date, { before: 40, color: teal });
  paragraph("02    /    02", { size: 18, bold: true, color: salmon, align: HorizontalAlign.RIGHT, rule: teal, nextPage: true });
  heading(text.scope, { color: teal, size: 35 });
  paragraph(text.comparison, { size: 15, face: serif });
  heading(text.observe, { color: salmon });
  paragraph(text.shifts);
  heading(text.test, { color: salmon });
  paragraph(text.host);
  heading(text.handover, { color: salmon });
  paragraph(text.report);
  table([
    [text.payment, text.kickoff, text.delivery],
    [text.team, "$9,600", "$14,400"],
  ], { widths: [36, 32, 32], header: teal, size: 12 });
  paragraph(text.start, { background: peach, inset: 12, spacing: 1.7, bold: true });
}
