import type { DocLayout } from "./doc-layout";
import type { SmartDocTexts } from "./doc-texts";

export async function storyboard({ label, title, heading, paragraph, table, photo }: DocLayout, text: SmartDocTexts["storyboard"]) {
  const rose = "#842f4e", petal = "#ffe9ed";
  paragraph(text.masthead, { background: petal, color: rose, bold: true, spacing: 2.4, inset: 12 });
  title(text.title, { size: 39, color: rose });
  paragraph(text.problem, { size: 15, before: 2 });
  const counter = await photo("baristas", text.counter, 166, 247);
  const brew = await photo("pour", text.brew, 166, 247);
  const cup = await photo("matcha", text.cup, 166, 247);
  table([
    [text.arrival, text.waiting, text.collection],
    [counter, brew, cup],
    [text.line, text.order, text.mine],
    [text.sign, text.noise, text.names],
  ], { widths: [1, 1, 1], header: rose, stripe: petal, size: 12 });
  heading(text.scene, { color: rose });
  paragraph(text.screen, { inset: 12, background: petal, spacing: 1.5 });
  heading(text.test, { color: rose });
  paragraph(text.states, { checked: true });
  paragraph(text.travellers, { checked: false });
  paragraph(text.help, { checked: false });
  label(text.criterion, { color: rose, rule: rose, before: 10 });
}

export async function focusday({ label, title, heading, paragraph, table, serif }: DocLayout, text: SmartDocTexts["focusday"]) {
  const pine = "#114e41", mint = "#d9f3e5", leaf = "#eff9f3";
  label(text.date, { color: pine, rule: pine });
  title(text.title, { face: serif, size: 39, color: pine });
  paragraph(text.goal, { color: pine, background: mint, inset: 16, spacing: 2, size: 15, italic: true });
  const priorities = () => {
    heading(text.priorities, { color: pine, before: 3 });
    paragraph(text.size, { checked: true });
    paragraph(text.cover, { checked: false });
    paragraph(text.send, { checked: false });
    heading(text.optional, { color: pine });
    paragraph(text.paper, { checked: false });
    paragraph(text.boxes, { checked: false });
  };
  const hours = () => {
    heading(text.schedule, { before: 3, color: pine });
    for (const block of [text.walk, text.artwork, text.proofread, text.lunch, text.focus, text.print, text.close]) {
      paragraph(block, { after: 6, color: pine });
    }
  };
  table([
    [priorities, hours],
  ], { widths: [1, 1], rowColors: [leaf] });
  heading(text.thoughts, { color: pine, rule: pine });
  paragraph(text.ink, { before: 6 });
  heading(text.evening, { color: pine });
  table([
    [text.progress, text.tomorrow],
    [text.spine, text.archive],
  ], { widths: [1, 1], header: mint, headerInk: pine, rowColors: [mint, leaf], size: 12 });
}

export async function petcare({ label, title, heading, paragraph, table, image }: DocLayout, text: SmartDocTexts["petcare"]) {
  const dark = "#35291c", sun = "#ffc749", cream = "#fff4d9";
  await image("ginger", text.cat, 210);
  title(text.title, { color: dark, size: 36 });
  label(text.dates, { color: dark, rule: dark });
  paragraph(text.warning, { background: sun, color: dark, bold: true, inset: 12, spacing: 1.85 });
  heading(text.routine, { color: dark });
  table([
    [text.time, text.action, text.location],
    ["07:30", text.breakfast, text.fridge],
    ["13:00", text.play, text.drawer],
    ["18:00", text.dinner, text.kitchen],
    ["21:30", text.windows, text.sofa],
  ], { widths: [15, 55, 30], header: dark, stripe: cream, size: 12 });
  heading(text.notes, { color: dark });
  paragraph(text.morning, { checked: true });
  paragraph(text.evening, { checked: false });
  paragraph(text.sunday, { checked: false });
  heading(text.contacts, { color: dark });
  paragraph(text.backup, { background: cream, inset: 11, spacing: 1.5 });
}

export async function folioindex({ label, title, heading, paragraph, table, photo, banner, serif }: DocLayout, text: SmartDocTexts["folioindex"]) {
  const rust = "#8f3926", sand = "#f8ede3", ink = "#252522";
  banner("linen", text.linen, 68);
  const headshot = await photo("graduate", text.portrait, 161, 161);
  const intro = () => {
    title("Lin Yu", { color: ink, size: 34, face: serif });
    label(text.masthead, { color: rust });
    paragraph(text.profile, { size: 14 });
  };
  table([
    [headshot, intro],
  ], { widths: [24, 76] });
  heading(text.commissions, { color: rust, rule: rust });
  const craft = await photo("wheel", text.jug, 162, 368);
  const brand = await photo("soda", text.drink, 162, 368);
  table([
    [text.everyday, "02    Pulp & Peel"],
    [craft, brand],
    [text.design, text.direction],
    [text.prototypes, text.cards],
  ], { widths: [1, 1], header: ink, stripe: sand, size: 12 });
  heading(text.available, { color: rust });
  paragraph(text.contact, { size: 13 });
  paragraph(text.samples, { checked: false });
}
