import { HorizontalAlign } from "@univerjs/core";
import type { DocLayout } from "./doc-layout";
import type { DocTexts } from "./doc-texts";

export async function operating({ label, title, heading, paragraph, table }: DocLayout, text: DocTexts["operating"]) {
  const cobalt = "#1437b6", ice = "#eaf2ff", white = "#ffffff";
  paragraph(text.masthead, { background: cobalt, color: white, bold: true, inset: 16, spacing: 2, after: 0 });
  title(text.title, { color: white, size: 35, inset: 16, spacing: 1.7, background: cobalt, after: 0 });
  paragraph(text.subtitle, { color: white, background: cobalt, inset: 16, spacing: 1.8, after: 21 });
  table([
    ["4,860", "94%", text.response],
    [text.closed, text.resolved, text.reply],
  ], { widths: [1, 1, 1], header: ice, headerInk: cobalt, color: cobalt, size: 14 });
  heading(text.trend, { color: cobalt, size: 21 });
  paragraph(text.coverage, { size: 13 });
  table([
    [text.centre, text.cases, text.sameDay, text.reply],
    ["North Quay", "1,800", "96%", text.quayTime],
    ["South Park", "1,560", "94%", text.parkTime],
    ["Hill Street", "1,500", "92%", text.hillTime],
  ], { widths: [32, 18, 25, 25], header: cobalt, stripe: ice, right: [1, 2, 3], size: 11 });
  heading(text.capacity, { color: cobalt });
  paragraph(text.plan);
  paragraph(text.goal, { background: ice, color: cobalt, inset: 13, bold: true, spacing: 1.7 });
  label(text.review, { color: cobalt, rule: cobalt });
}

export async function invitation({ title, paragraph, image, serif }: DocLayout, text: DocTexts["invitation"]) {
  const ink = "#3e315b", lavender = "#eae3f7", middle = HorizontalAlign.CENTER;
  paragraph(text.masthead, { color: ink, background: lavender, spacing: 2, inset: 11, bold: true });
  await image("sea", text.desk, 204);
  title(text.title, { size: 36, face: serif, color: ink, align: middle, bold: false, before: 9 });
  paragraph(text.date, { align: middle, bold: true, color: ink, rule: ink, after: 22 });
  paragraph(text.greeting, { size: 13, face: serif });
  paragraph(text.invitation, { size: 14, face: serif, spacing: 1.35 });
  paragraph(text.programme, { size: 14, face: serif, spacing: 1.35 });
  paragraph(text.closing, { italic: true, face: serif, size: 14, before: 5, color: ink });
  paragraph(text.rsvp, { align: middle, color: ink, background: lavender, bold: true, spacing: 1.8, before: 16 });
}

export async function graduatecv({ label, title, heading, paragraph, table, photo }: DocLayout, text: DocTexts["graduatecv"]) {
  const denim = "#23468b", mist = "#e6efff";
  const portrait = await photo("graduate", text.portrait, 162, 147, { after: 0 });
  table([[() => {
    title("Lin Yu", { color: denim, size: 38, after: 7 });
    label(text.discipline, { color: denim, rule: denim });
    paragraph(text.contact, { size: 11 });
  }, portrait]], { widths: [73, 27] });
  paragraph(text.profile, { size: 14, spacing: 1.4 });
  heading(text.projects, { color: denim, rule: denim, size: 17 });
  table([
    [text.project, text.work],
    ["Tilt   /   2026", text.handle],
    ["Carry   /   2025", text.tray],
  ], { widths: [27, 73], header: mist, headerInk: denim, emphasizeFirst: true, size: 12 });
  heading(text.experience, { color: denim, size: 17 });
  paragraph(text.internship, { bold: true });
  paragraph(text.models);
  heading(text.education, { color: denim, size: 17 });
  paragraph(text.degree);
  paragraph(text.skills, { size: 11, bold: true, color: denim, rule: denim });
}

export async function finance({ label, title, heading, paragraph, table }: DocLayout, text: DocTexts["finance"]) {
  const navy = "#183651", teal = "#086a6a", light = "#e3f3f0";
  label(text.masthead, { color: navy, rule: navy });
  title(text.title, { color: navy, size: 35 });
  paragraph(text.margin, { color: teal, size: 18, bold: true });
  table([
    [text.salesValue, text.grossValue, text.operatingValue],
    [text.revenue, text.gross, text.operating],
  ], { widths: [1, 1, 1], header: teal, rowColors: [teal, light], color: navy, size: 13 });
  heading(text.statement, { color: navy });
  table([
    [text.currency, text.previous, text.current, text.change],
    [text.revenue, "1,200", "1,500", "+300"],
    [text.goods, "732", "870", "+138"],
    [text.gross, "468", "630", "+162"],
    [text.costs, "316", "355", "+39"],
    [text.operating, "152", "275", "+123"],
  ], { widths: [40, 20, 20, 20], header: navy, stripe: "#eff4f9", right: [1, 2, 3], emphasizeFirst: true });
  heading(text.drivers, { color: navy, size: 17 });
  paragraph(text.orders);
  heading(text.cash, { color: navy, size: 17 });
  paragraph(text.balance);
  paragraph(text.review, { color: teal, bold: true, inset: 10, background: light, spacing: 1.65 });
}
