import type { DocLayout } from "./doc-layout";
import type { SmartDocTexts } from "./doc-texts";

export async function handbook({ label, title, heading, paragraph, table, photo }: DocLayout, text: SmartDocTexts["handbook"]) {
  const red = "#932f25", peach = "#fceae1", ink = "#2b2726";
  label(text.masthead, { color: red, rule: red });
  title(text.title, { color: ink, size: 42 });
  paragraph(text.intro, { size: 15 });
  const office = await photo("atelier", text.designers, 127, 245);
  const library = await photo("reading", text.library, 127, 245);
  const park = await photo("garden", text.flowers, 127, 245);
  table([
    [text.team, text.work, text.life],
    [office, library, park],
    [text.responsibilities, text.expenses, text.clubs],
    [text.teamOwner, text.workOwner, text.lifeOwner],
  ], { widths: [1, 1, 1], header: ink, stripe: peach, size: 12 });
  heading(text.help, { color: red });
  table([
    [text.need, text.step, text.contact],
    [text.join, text.folder, "studio@corner.example"],
    [text.claim, text.receipt, "pay@corner.example"],
    [text.reserve, text.calendar, "space@corner.example"],
  ], { widths: [25, 44, 31], header: peach, headerInk: red, stripe: "#faf6f3", size: 12 });
  heading(text.week, { color: red });
  paragraph(text.buddy, { checked: true });
  paragraph(text.example, { checked: false });
  paragraph(text.corrections, { background: peach, color: ink, spacing: 1.75, inset: 10, before: 9 });
}

export async function teatime({ label, title, heading, paragraph, table, image, serif }: DocLayout, text: SmartDocTexts["teatime"]) {
  const pine = "#173e35", aqua = "#e3f3ef", custard = "#fff2cf";
  await image("matcha", text.bowl, 185);
  title(text.title, { color: pine, face: serif, size: 38 });
  label(text.issue, { color: pine, rule: pine });
  paragraph(text.question, { background: custard, bold: true, inset: 14, spacing: 1.9 });
  heading(text.production, { color: pine });
  table([
    [text.story, text.format, text.owner, text.status, text.due],
    [text.leaves, text.essay, "Nat", text.review, text.essayDue],
    [text.market, text.interview, "Ari", text.drafting, text.interviewDue],
    [text.cold, text.recipe, "Lu", text.ready, text.recipeDue],
  ], { widths: [36, 19, 12, 19, 14], header: pine, stripe: aqua, size: 12 });
  heading(text.checklist, { color: pine });
  paragraph(text.times, { checked: true });
  paragraph(text.approval, { checked: false });
  paragraph(text.links, { checked: false });
  heading(text.monday, { color: pine });
  table([
    [text.response, text.next],
    [text.replies, text.ice],
  ], { widths: [1, 1], header: aqua, headerInk: pine, rowColors: [aqua, custard], size: 12 });
}

export async function studyroom({ label, title, heading, paragraph, table, image, serif }: DocLayout, text: SmartDocTexts["studyroom"]) {
  const blue = "#24547c", wave = "#e2f2fc";
  await image("sea", text.desk, 165);
  title(text.title, { color: blue, face: serif, size: 35 });
  label(text.term, { color: blue, rule: blue });
  heading(text.deadlines, { color: blue });
  table([
    [text.date, text.course, text.submission, text.status],
    [text.mon, text.ecology, text.notes, text.submitted],
    [text.wed, text.statistics, text.plot, text.review],
    [text.fri, text.writing, text.shoreline, text.drafting],
  ], { widths: [16, 23, 40, 21], header: blue, stripe: wave, size: 12 });
  heading(text.reading, { color: blue });
  table([
    [text.ecology, text.statistics, text.writing],
    [text.pools, text.sampling, text.voices],
    [text.depth, text.samples, text.speaker],
  ], { widths: [1, 1, 1], header: wave, headerInk: blue, stripe: wave, size: 12 });
  heading(text.trip, { color: blue });
  paragraph(text.bus, { checked: true });
  paragraph(text.maps, { checked: false });
  paragraph(text.photos, { checked: false });
  paragraph(text.hours, { color: blue, background: wave, bold: true, before: 10, inset: 13, spacing: 1.8 });
}

export async function palette({ label, title, heading, paragraph, table, photo, serif }: DocLayout, text: SmartDocTexts["palette"]) {
  const ink = "#43384b", berry = "#77365c";
  label(text.masthead, { rule: ink, color: berry });
  title(text.title, { face: serif, color: ink, size: 34 });
  paragraph(text.brief, { size: 14 });
  const warm = await photo("soda", text.bottle, 172, 182);
  const sky = await photo("sea", text.water, 172, 182);
  const clay = await photo("wheel", text.wheel, 172, 182);
  const green = await photo("matcha", text.tea, 172, 182);
  table([
    [text.rose, text.tide, text.clay, text.moss],
    [warm, sky, clay, green],
    [text.shoot, text.window, text.pottery, text.kitchen],
    [text.shadows, text.horizon, text.paper, text.contrast],
  ], { widths: [1, 1, 1, 1], header: "#fae7ee", headerInk: berry, rowColors: ["#fae7ee", "#ffffff", "#e7f2ff", "#eef4de"], color: ink, size: 11 });
  heading(text.shortlist, { color: berry, size: 20 });
  paragraph(text.fabric, { checked: false });
  paragraph(text.plate, { checked: false });
  paragraph(text.sample, { checked: true });
  heading(text.critique, { color: berry });
  paragraph(text.notes, { background: "#fff1d6", color: ink, inset: 12, spacing: 1.45 });
  label(text.review, { color: ink, rule: ink, before: 14 });
}
