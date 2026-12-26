import assert from "node:assert/strict";
import { test } from "node:test";
import { approvalStarterTemplates, validateApprovalFormStructure } from "./approvals.ts";
import { actConditionProblems, actTargetProblems, CAPABILITY_ID } from "./capability.ts";
import { EVENT_TYPE } from "./event.ts";
import { grantVocabularyProblems } from "./grant.ts";
import { interfaceLanguages } from "./localization.ts";
import { memberPicture } from "./member-portraits.ts";
import { consumesSeat } from "./organization.ts";
import { SIMULATED_COMPANY } from "./simulated-company.ts";
import { skillProblem } from "./skills.ts";
import { starterPackFields } from "./starter-pack-fields.ts";
import {
  loadStarterPackLanguage,
  localizeStarterPackText,
  previewStarterPack,
  STARTER_PACKS,
  starterPackById,
  starterPackCapabilities,
  starterPackComponents,
  starterPackEvents,
  starterPackIds,
  starterCompany,
  starterTeamScenario,
  starterTeamSize,
  type StarterPackLocalizedText,
} from "./starter-packs.ts";

const BUILTIN_APPROVAL_SLUGS = new Set(approvalStarterTemplates.map((template) => template.slug));
const APPROVAL_SLUG_RE = /^[a-z0-9][a-z0-9_-]{1,79}$/;
const EXISTING_10_IDS = [
  "blank",
  "small-team",
  "finance",
  "manufacturing",
  "engineering",
  "sales-support",
  "hr-admin",
  "legal-procurement",
  "retail-ops",
  "simulated-company",
] as const;
const NEW_INDUSTRY_6_IDS = [
  "consulting-agency",
  "marketing-brand",
  "logistics-supply",
  "construction-engineering",
  "healthcare-clinic",
  "education-training",
] as const;

function assertBilingual(text: StarterPackLocalizedText, label: string) {
  assert.ok(text.en.trim().length > 0, `${label}: missing English text`);
  assert.ok(text["zh-CN"].trim().length > 0, `${label}: missing zh-CN text`);
}

test("starter packs define all 16 unique enterprise packs with bilingual content", () => {
  assert.equal(STARTER_PACKS.length, 16);
  assert.deepEqual(
    STARTER_PACKS.map((pack) => pack.id),
    [...starterPackIds],
  );
  for (const id of [...EXISTING_10_IDS, ...NEW_INDUSTRY_6_IDS]) {
    assert.ok(starterPackById(id), `expected starter pack ${id}`);
  }

  for (const pack of STARTER_PACKS) {
    assert.equal(starterPackById(pack.id), pack);
    assertBilingual(pack.name, `${pack.id}.name`);
    assertBilingual(pack.tagline, `${pack.id}.tagline`);
    assertBilingual(pack.description, `${pack.id}.description`);
    assertBilingual(pack.audience, `${pack.id}.audience`);

    if (pack.id === "blank") {
      assert.deepEqual(pack.defaultComponents, []);
      assert.equal(pack.departments.length, 0);
      assert.equal(pack.orgRoles.length, 0);
      assert.equal(pack.policiesDrive, undefined);
      assert.equal(pack.skills.length, 0);
      assert.equal(pack.approvals.length, 0);
      assert.equal(pack.samples.length, 0);
      continue;
    }

    assert.deepEqual([...pack.defaultComponents], [...starterPackComponents]);
    assert.ok(pack.departments.length >= 3, `${pack.id}: expected at least 3 departments`);
    assert.ok(pack.orgRoles.length >= 2, `${pack.id}: expected at least 2 functional org roles`);

    const deptKeys = new Set<string>();
    const deptCodes = new Set<string>();
    for (const dept of pack.departments) {
      assert.ok(!deptKeys.has(dept.key), `${pack.id}: duplicate department key ${dept.key}`);
      assert.ok(!deptCodes.has(dept.code), `${pack.id}: duplicate department code ${dept.code}`);
      deptKeys.add(dept.key);
      deptCodes.add(dept.code);
      assertBilingual(dept.name, `${pack.id}.departments.${dept.key}`);
    }
    for (const dept of pack.departments) {
      if (dept.parentKey) {
        assert.ok(deptKeys.has(dept.parentKey), `${pack.id}: parentKey ${dept.parentKey} missing`);
      }
    }

    for (const role of pack.orgRoles) {
      assertBilingual(role.name, `${pack.id}.orgRoles.${role.key}.name`);
      assertBilingual(role.description, `${pack.id}.orgRoles.${role.key}.description`);
      if (role.approvalLimit) {
        assert.ok(role.approvalLimit.amount > 0);
        assert.equal(role.approvalLimit.currency.length, 3);
      }
    }

    assert.ok(pack.policiesDrive, `${pack.id}: policiesDrive must be defined`);
    assert.equal(pack.policiesDrive.memberRole, "viewer");
    assertBilingual(pack.policiesDrive.driveName, `${pack.id}.policiesDrive.driveName`);
    assert.match(pack.description.en, /Policies.*Organization Shared Drive/i, `${pack.id}: en description must describe governed Policies Organization Shared Drive`);
    assert.match(pack.description.en, /controlled publishing/i, `${pack.id}: en description must mention controlled publishing`);
    assert.match(pack.description["zh-CN"], /公司制度.*组织共享盘/, `${pack.id}: zh-CN description must describe governed 公司制度 组织共享盘`);
    assert.match(pack.description["zh-CN"], /受控发布/, `${pack.id}: zh-CN description must mention 受控发布`);
    assert.ok(
      pack.policiesDrive.documents.length >= 2 && pack.policiesDrive.documents.length <= 4,
      `${pack.id}: expected 2-4 mature handbook policy docs`,
    );
    for (const doc of pack.policiesDrive.documents) {
      assertBilingual(doc.title, `${pack.id}.policy.${doc.key}.title`);
      assertBilingual(doc.summary, `${pack.id}.policy.${doc.key}.summary`);
      assertBilingual(doc.body, `${pack.id}.policy.${doc.key}.body`);
      assert.ok(doc.body.en.length >= 160, `${pack.id}.policy.${doc.key}.body.en should be handbook-grade`);
      assert.ok(doc.body["zh-CN"].length >= 80, `${pack.id}.policy.${doc.key}.body.zh-CN should be handbook-grade`);
    }

    assert.ok(
      pack.skills.length >= 2 && pack.skills.length <= 3,
      `${pack.id}: expected 2-3 pack-specific skills`,
    );
    for (const skill of pack.skills) {
      assertBilingual(skill.name, `${pack.id}.skill.${skill.key}.name`);
      assertBilingual(skill.description, `${pack.id}.skill.${skill.key}.description`);
      assertBilingual(skill.instructions, `${pack.id}.skill.${skill.key}.instructions`);
      assert.equal(
        skillProblem({ name: skill.name.en, description: skill.description.en, instructions: skill.instructions.en }),
        undefined,
        `${pack.id}.skill.${skill.key} (en) failed skillProblem`,
      );
      assert.equal(
        skillProblem({ name: skill.name["zh-CN"], description: skill.description["zh-CN"], instructions: skill.instructions["zh-CN"] }),
        undefined,
        `${pack.id}.skill.${skill.key} (zh-CN) failed skillProblem`,
      );
    }

    assert.ok(pack.approvals.length >= 1, `${pack.id}: expected at least 1 starter approval slug`);
    for (const slug of pack.approvals) {
      assert.ok(BUILTIN_APPROVAL_SLUGS.has(slug), `${pack.id}: unknown approval slug ${slug}`);
    }

    const customSlugs = new Set<string>();
    for (const custom of pack.customApprovals ?? []) {
      assert.match(custom.slug, APPROVAL_SLUG_RE, `${pack.id}: invalid custom approval slug ${custom.slug}`);
      assert.ok(!BUILTIN_APPROVAL_SLUGS.has(custom.slug), `${pack.id}: custom approval slug collides with built-in ${custom.slug}`);
      assert.ok(!customSlugs.has(custom.slug), `${pack.id}: duplicate custom approval slug ${custom.slug}`);
      customSlugs.add(custom.slug);
      assertBilingual(custom.name, `${pack.id}.customApproval.${custom.slug}.name`);
      assertBilingual(custom.description, `${pack.id}.customApproval.${custom.slug}.description`);
      assert.ok(custom.formSchema.fields.length >= 1, `${pack.id}.customApproval.${custom.slug}: needs fields`);
      assert.deepEqual(
        validateApprovalFormStructure(custom.formSchema),
        [],
        `${pack.id}.customApproval.${custom.slug}: invalid form structure`,
      );
      assert.ok(custom.chainSpec.nodes.length >= 1, `${pack.id}.customApproval.${custom.slug}: needs approval nodes`);
    }

    assert.deepEqual(pack.samples.map(sample => sample.kind).sort(), ["doc", "sheet", "slide"], pack.id);
    if (!pack.simulatedCompanyId) {
      assert.ok(pack.review);
      assertBilingual(pack.review.question, pack.id);
      assertBilingual(pack.review.metric, pack.id);
      assertBilingual(pack.review.owner, pack.id);
      assertBilingual(pack.review.handoff, pack.id);
      assert.equal(pack.review.roles.length, 5);
      for (const role of pack.review.roles) {
        assert.ok(deptCodes.has(role.department), pack.id + " has an unknown department " + role.department);
        assertBilingual(role.title, pack.id);
      }
      assert.notEqual(pack.review.before, pack.review.after);
    }
    for (const sample of pack.samples) {
      assertBilingual(sample.title, `${pack.id}.sample.${sample.key}.title`);
      assertBilingual(sample.summary, `${pack.id}.sample.${sample.key}.summary`);
      assertBilingual(sample.body, `${pack.id}.sample.${sample.key}.body`);
      if (sample.kind === "slide") {
        assert.equal(sample.additionalSlides?.length, 5);
        for (const slide of sample.additionalSlides!) {
          for (const part of [slide.title, slide.body, slide.notes]) assertBilingual(part, sample.key);
        }
      }
    }

    if ((NEW_INDUSTRY_6_IDS as readonly string[]).includes(pack.id)) {
      assert.ok(pack.departments.length >= 4, `${pack.id}: industry pack expects >= 4 departments`);
      assert.ok((pack.customApprovals?.length ?? 0) >= 1, `${pack.id}: industry pack expects >= 1 custom approval`);
      assert.ok(pack.samples.some((s) => s.kind === "sheet"), `${pack.id}: industry pack expects a structured sheet sample`);
      assert.ok(pack.samples.some((s) => s.kind === "doc"), `${pack.id}: industry pack expects a template doc sample`);
    }
  }
});

test("simulated-company starter pack links cleanly to SIMULATED_COMPANY", () => {
  const pack = starterPackById("simulated-company");
  assert.ok(pack);
  assert.equal(pack.simulatedCompanyId, SIMULATED_COMPANY.id);
  assert.deepEqual(
    pack.departments.map((d) => d.key),
    SIMULATED_COMPANY.departments.map((d) => d.id),
  );
  assert.deepEqual(
    pack.orgRoles.map((r) => r.key),
    SIMULATED_COMPANY.orgRoles.map((r) => r.id),
  );
  assert.deepEqual(
    pack.approvals,
    SIMULATED_COMPANY.approvals.map((a) => a.slug),
  );
});

test("previewStarterPack respects selected components and locale", () => {
  const finance = starterPackById("finance")!;
  const fullEn = previewStarterPack(finance, finance.defaultComponents, "en-US");
  assert.equal(fullEn.packId, "finance");
  assert.equal(fullEn.counts.departments, finance.departments.length);
  assert.equal(fullEn.counts.orgRoles, finance.orgRoles.length);
  assert.equal(fullEn.counts.policiesDrive, 1);
  assert.equal(fullEn.counts.policyDocs, 3);
  assert.equal(fullEn.items.policiesDriveName, "Policies");

  const subsetZh = previewStarterPack(finance, ["policiesDrive", "skills"], "zh-CN");
  assert.deepEqual(subsetZh.components, ["policiesDrive", "skills"]);
  assert.equal(subsetZh.counts.departments, 0);
  assert.equal(subsetZh.counts.orgRoles, 0);
  assert.equal(subsetZh.counts.policiesDrive, 1);
  assert.equal(subsetZh.items.policiesDriveName, "制度与规范");
  assert.equal(subsetZh.counts.skills, finance.skills.length);
  assert.equal(subsetZh.counts.approvals, 0);
  assert.equal(subsetZh.counts.samples, 0);
  assert.equal(localizeStarterPackText(finance.name, "zh-CN"), "财务、费用与内控合规");
  assert.equal(localizeStarterPackText(finance.name, "en-US"), "Finance, Expense & Compliance");

  const consulting = starterPackById("consulting-agency")!;
  const consultingZh = previewStarterPack(consulting, consulting.defaultComponents, "zh-CN");
  assert.equal(consultingZh.counts.departments, 4);
  assert.equal(consultingZh.counts.orgRoles, 3);
  assert.equal(consultingZh.counts.policyDocs, 3);
  assert.equal(consultingZh.counts.skills, 2);
  assert.equal(consultingZh.counts.approvals, consulting.approvals.length + (consulting.customApprovals?.length ?? 0));
  assert.equal(consultingZh.counts.samples, 3);
  assert.ok(consultingZh.items.approvals.includes("项目立项与折扣审批"));
});

test("starter pack capabilities and events satisfy platform naming and grant rules", () => {
  for (const [key, def] of Object.entries(starterPackCapabilities)) {
    assert.match(def.id, CAPABILITY_ID, `${key} has invalid capability id ${def.id}`);
    assert.ok(def.description.length >= 80, `${def.id} description shorter than 80 chars`);
    assert.deepEqual(grantVocabularyProblems(def.acts), [], `${def.id} grant vocabulary`);
    assert.deepEqual(actConditionProblems(def.acts, def.input), [], `${def.id} act conditions`);
    assert.deepEqual(actTargetProblems(def.acts, def.input), [], `${def.id} act targets`);
  }
  for (const [key, ev] of Object.entries(starterPackEvents)) {
    assert.match(ev.type, EVENT_TYPE, `${key} has invalid event type ${ev.type}`);
    assert.ok(ev.description.length >= 30, `${ev.type} description shorter than 30 chars`);
  }
});

test("pack catalogs cover every shipped field and preserve arguments without matching authored text", async () => {
  const fields = starterPackFields(STARTER_PACKS);
  const args = (text: string) => [...text.matchAll(/\{\w+\}/g)].map(match => match[0]).sort();
  for (const { tag } of interfaceLanguages) {
    if (tag === "en-US" || tag === "zh-CN") continue;
    const language = await loadStarterPackLanguage(tag);
    assert.equal(language.tag, tag);
    const catalog = (await import(`./starter-pack-locales/${tag}.ts`)).default;
    assert.deepEqual(Object.keys(catalog).sort(), Object.keys(fields).sort(), tag);
    for (const [id, field] of Object.entries(fields)) {
      const text = language.text(field);
      assert.ok(text.trim(), tag + " " + id);
      assert.equal(text, catalog[id], tag + " " + id);
      assert.deepEqual(args(text), args(field.en), tag + " " + id);
    }
    const custom = { ...STARTER_PACKS[0].name };
    assert.equal(language.text(custom), custom.en);
    for (const pack of STARTER_PACKS) {
      const preview = previewStarterPack(pack, pack.defaultComponents, language);
      assert.deepEqual(preview.counts, previewStarterPack(pack).counts);
      assert.deepEqual(preview.items.samples, pack.samples.map(sample => language.text(sample.title)));
      for (const skill of pack.skills) {
        assert.equal(skillProblem({
          name: language.text(skill.name), description: language.text(skill.description), instructions: language.text(skill.instructions),
        }), undefined, tag + " " + skill.key);
      }
      for (const doc of pack.policiesDrive?.documents ?? []) {
        assert.match(language.text(doc.body), /^# .+\n/, tag + " " + doc.key);
      }
    }
    const company = starterCompany(language);
    assert.deepEqual(company.replayCases.map(item => item.expected), SIMULATED_COMPANY.replayCases.map(item => item.expected));
    assert.deepEqual(company.replayCases.map(item => item.snapshot.prompt), SIMULATED_COMPANY.replayCases.map(item => language.text(item.snapshot.prompt)));
  }
  assert.equal((await loadStarterPackLanguage("zh-Hant")).tag, "zh-TW");
  assert.equal((await loadStarterPackLanguage("zh-Hant-HK")).tag, "zh-HK");
  assert.equal((await loadStarterPackLanguage("fr-CA")).tag, "fr-FR");
  assert.equal((await loadStarterPackLanguage("../unknown")).tag, "en-US");
});

test("each non-empty starter pack previews the same people and opening messages it installs in every language", async () => {
  const sizes = {
    "small-team": 5, finance: 8, manufacturing: 12, engineering: 9, "sales-support": 8, "hr-admin": 7,
    "legal-procurement": 6, "retail-ops": 11, "consulting-agency": 8, "marketing-brand": 7, "logistics-supply": 10,
    "construction-engineering": 12, "healthcare-clinic": 9, "education-training": 8, "simulated-company": 20,
  };
  assert.equal(starterTeamSize("blank"), 0);
  for (const { tag } of interfaceLanguages) {
    const locale = await loadStarterPackLanguage(tag);
    const questions = new Set<string>();
    const names = new Set<string>();
    const copy = new Set<string>();
    for (const pack of STARTER_PACKS) {
      if (pack.id === "blank") continue;
      const story = starterTeamScenario(pack, locale);
      assert.equal(story.people.length, sizes[pack.id]);
      assert.equal(story.people.length, starterTeamSize(pack.id));
      assert.equal(new Set(story.people.map(person => memberPicture(person.id, undefined))).size, story.people.length);
      assert.deepEqual(story.people.map(person => person.id), starterTeamScenario(pack, "en-US").people.map(person => person.id));
      assert.equal(story.comments.length, Math.min(8, Math.ceil(story.people.length / 2)), pack.id);
      assert.equal(new Set(story.comments.map(note => note.speaker)).size, story.comments.length);
      assert.ok(story.comments.some(note => note.kind === "doc"));
      assert.ok(story.comments.some(note => note.kind === "sheet"));
      const memo = locale.text(pack.samples.find(sample => sample.kind === "doc")!.body);
      for (const note of story.comments) {
        assert.ok(story.people[note.speaker], pack.id);
        if (note.kind === "doc") assert.ok(memo.includes(note.quote), tag + " " + pack.id + " " + note.quote);
      }
      for (const line of [story.brief, ...story.comments.map(note => note.text), story.greeting, story.slides, story.workflow, story.discussion.at(-1)!.text,
        ...story.meetings.map(meeting => meeting.title), ...story.steps.map(step => step.title)]) {
        assert.equal(copy.has(line), false, line);
        if (tag !== "ja-JP") assert.equal(/\p{Script=Han}/u.test(line), tag.startsWith("zh-"), line);
        copy.add(line);
      }
      assert.equal(story.discussion[1].text, story.question);
      assert.equal(story.discussion[2].text, story.evidence);
      assert.deepEqual(story.discussion.at(-1)?.files, ["doc", "sheet", "slide"]);
      assert.ok(story.people.every(person => person.name && person.title && person.department));
      assert.ok(story.group.every(message => message.speaker < 3));
      for (const [index, person] of story.people.entries()) {
        assert.equal(names.has(person.name), false, person.name);
        names.add(person.name);
        assert.ok(story.discussion.some(message => message.speaker === index), person.name);
      }
      if (tag !== "ja-JP") assert.equal(/\p{Script=Han}/u.test(story.question), tag.startsWith("zh-"), pack.id);
      questions.add(story.question);
    }
    assert.equal(questions.size, 15);
  }
});

// The two languages the texts are written in; the others are translated from them.
for (const tag of ["en-US", "zh-CN"]) test(`${tag}: nothing a sample puts on a desk names a day of the week, for it is installed on any day`, () => {
  const days = (["long", "short"] as const).flatMap(weekday => Array.from({ length: 7 }, (_, day) =>
    new Intl.DateTimeFormat(tag, { weekday, timeZone: "UTC" }).format(Date.UTC(2026, 0, 4 + day)))).filter(name => tag === "zh-CN" || name.endsWith("day"));
  assert.equal(days.length, tag === "zh-CN" ? 14 : 7);
  for (const pack of STARTER_PACKS) {
    if (pack.id === "blank") continue;
    const { meetings, events, visit, requests, projects, steps, milestones, standUp } = starterTeamScenario(pack, tag);
    const titles = [...meetings, ...events, visit, ...requests, ...projects, ...projects.flatMap(project => [...project.milestones, ...project.steps]), ...steps, ...milestones].map(({ title }) => title);
    for (const title of [standUp, ...titles]) assert.ok(!days.some(name => title.includes(name)), `${pack.id}: ${title}`);
  }
});

test("template members count like other employees, independent of how they sign in", () => {
  const sample = { userId: "sample-example", source: "starter-team" };
  assert.equal(consumesSeat("member", "active", sample), true);
  assert.equal(consumesSeat("member", "suspended", sample), false);
  assert.equal(consumesSeat("guest", "active", sample), false);
  assert.equal(consumesSeat("member", "active", { ...sample, source: "invite" }), true);
  assert.equal(consumesSeat("member", "active", { ...sample, userId: "regular-user" }), true);
  assert.equal(consumesSeat("member", "active", { ...sample, email: "member@example.com" }), true);
  assert.equal(consumesSeat("member", "active"), true);
});
