import type { DocLayout } from "./doc-layout";
import type { SmartDocTexts } from "./doc-texts";

export async function responsibility({ label, title, heading, paragraph, table, banner }: DocLayout, text: SmartDocTexts["responsibility"]) {
  const sky = "#e1f3fc", indigo = "#27367a", dusk = "#fcebdc";
  banner("prism", text.prism, 110);
  title(text.title, { size: 40, color: indigo });
  label(text.masthead, { color: indigo, rule: indigo });
  table([
    [text.responsible, text.accountable, text.consulted, text.informed],
    [text.work, text.decide, text.advise, text.update],
  ], { widths: [1, 1, 1, 1], header: sky, headerInk: indigo, rowColors: [sky, dusk], size: 12 });
  heading(text.release, { color: indigo });
  table([
    [text.activity, text.lead, text.engineer, text.support, text.qa, text.data],
    [text.list, "A", "C", "R", "I", "C"],
    [text.fields, "I", "R", "C", "C", "A"],
    [text.test, "I", "R", "C", "A", "C"],
    [text.notify, "A", "I", "R", "I", "C"],
    [text.approve, "A", "C", "C", "R", "C"],
    [text.tickets, "I", "C", "A", "R", "I"],
  ], { widths: [32, 10, 15, 14, 10, 19], header: indigo, stripe: sky, emphasizeFirst: true, size: 12 });
  paragraph(text.example, { inset: 12, spacing: 1.55, background: dusk, before: 8 });
  heading(text.signoff, { color: indigo });
  paragraph(text.roles, { checked: true });
  paragraph(text.cover, { checked: false });
  label(text.review, { color: indigo, rule: indigo, before: 10 });
}

export async function validate({ label, title, heading, paragraph, table, serif }: DocLayout, text: SmartDocTexts["validate"]) {
  const ink = "#182943", lemon = "#ffed98", ice = "#eaf2fb";
  label(text.masthead, { color: ink, rule: ink });
  title(text.title, { size: 42, face: serif, color: ink });
  paragraph(text.quote, { size: 17, spacing: 2, background: lemon, color: ink, inset: 16, bold: true });
  heading(text.tests, { color: ink });
  table([
    [text.idea, text.assumption, text.evidence, text.owner, text.next],
    [text.repairs, text.booking, text.requests, "Ada", text.pilot],
    [text.box, text.key, text.interviews, "Ren", text.ask],
    [text.lending, text.returns, text.none, "Kim", text.hold],
    [text.photos, text.visit, text.cases, "Sol", text.repeat],
  ], { widths: [22, 34, 18, 11, 15], header: ink, stripe: ice, size: 12, emphasizeFirst: true });
  heading(text.test, { color: ink });
  table([
    [text.offer, text.measure, text.decide],
    [text.slots, text.count, text.threshold],
  ], { widths: [1, 1, 1], header: ice, headerInk: ink, rowColors: [ice, "#fff8d6"], size: 12 });
  heading(text.after, { color: ink });
  paragraph(text.cancellations, { checked: false });
  paragraph(text.feedback, { checked: false });
  paragraph(text.log, { background: ice, color: ink, bold: true, spacing: 1.85, before: 11, inset: 12 });
}

export async function balance({ label, title, heading, paragraph, table, photo, serif }: DocLayout, text: SmartDocTexts["balance"]) {
  const olive = "#344f30", tea = "#e7efdf", cream = "#fcf7e7";
  const park = await photo("garden", text.daisies, 143, 250);
  const cup = await photo("matcha", text.tea, 143, 250);
  const sun = await photo("river", text.river, 143, 250);
  table([
    [park, cup, sun],
  ], { widths: [1, 1, 1] });
  title(text.title, { color: olive, size: 38, face: serif });
  paragraph(text.question, { color: olive, inset: 12, spacing: 1.6, background: tea });
  heading(text.week, { color: olive });
  table([
    [text.area, text.satisfaction, text.observation, text.change],
    [text.rest, "6", text.late, text.read],
    [text.friendship, "8", text.walks, text.saturday],
    [text.learning, "5", text.classes, text.session],
    [text.home, "7", text.cooking, text.meals],
    [text.creativity, "4", text.drawing, text.pad],
  ], { widths: [16, 22, 32, 30], header: olive, stripe: tea, size: 12 });
  heading(text.promise, { color: olive });
  paragraph(text.sketch, { face: serif, italic: true, size: 15, color: olive, background: cream, spacing: 1.65, inset: 10 });
  paragraph(text.pack, { checked: true });
  paragraph(text.reflect, { checked: false });
  label(text.return, { color: olive, rule: olive, before: 12 });
}
