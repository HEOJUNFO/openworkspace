import { memberPicture, memberPortraitIds } from "./member-portraits.ts";
import { SIMULATED_COMPANY } from "./simulated-company.ts";
import { starterLanguage, type StarterPackLanguage } from "./starter-pack-text.ts";
import { starterTeams, teamMessages } from "./starter-team-catalog.ts";
import type { StarterPackDefinition, StarterPackId } from "./starter-packs.ts";

export function starterTeamSize(packId: StarterPackId) {
  if (packId === "blank") return 0;
  const team = starterTeams[packId];
  return (team.leads ?? SIMULATED_COMPANY.people).length + team.colleagues.length;
}

/** The portrait of an id. From 101 on, the men and the women of each set of fifteen are one drawing in several skin tones: beside each other they look like one person. */
function faceOf(id?: string) {
  const portrait = Number(/(\d+)\.webp$/.exec(memberPicture(id, undefined) ?? "")?.[1]);
  if (portrait < 101) return portrait;
  const at = (portrait - 101) % 15;
  return portrait - at + (at < 10 ? 0 : 10);
}

// Project the same fixture into the exercise and team. Model evaluation data stays untouched.
export function starterCompany(language: StarterPackLanguage) {
  const { tag, text: t } = language;
  const company = SIMULATED_COMPANY;
  const names = tag === "zh-CN" ? "zh-CN" : tag === "ja-JP" ? "ja" : "en";
  return {
    people: company.people.map(person => ({ ...person, name: person.name[names], title: t(person.title) })),
    documents: company.documents.map(doc => ({ id: doc.id, title: t(doc.title), summary: t(doc.summary) })),
    replayCases: company.replayCases.map(item => ({
      id: item.id, taskKind: item.taskKind, snapshot: { prompt: t(item.snapshot.prompt) }, expected: item.expected,
    })),
    knowledgeConflicts: company.knowledgeConflicts,
    bitemporalFacts: company.bitemporalFacts,
  };
}

// Colors of the calendar, one for each kind of meeting.
const green = "#0b8043", orange = "#f09300", purple = "#8e24aa", pink = "#d81b60", teal = "#009688";

/** Something a colleague asks the administrator for, on the first of these forms that the pack brings. */
export interface StarterTeamRequest {
  speaker: number;
  title: string;
  reason: string;
  forms: ("business-trip" | "contract-review" | "expense-claim" | "leave-request" | "purchase-request")[];
  /** What it is for, where the form asks. */
  kind?: string;
  vendor?: string;
  quantity?: number;
  /** In US dollars. */
  amount?: number;
}

export interface StarterTeamMessage {
  speaker: number;
  text: string;
  /** The files of the case it shows. */
  files?: ("doc" | "sheet" | "slide")[];
}

export type StarterTeamScenario = ReturnType<typeof starterTeamScenario>;

/** The preview and the installed team tell the same story, regardless of the interface language. */
export function starterTeamScenario(pack: StarterPackDefinition, locale?: string | StarterPackLanguage, administrator?: string) {
  if (pack.id === "blank") throw new Error("Clean Slate has no sample team.");
  const team = starterTeams[pack.id];
  const language = starterLanguage(locale);
  const { text: t, number } = language;
  const department = (code: string) => {
    const entry = pack.departments.find(d => d.code === code || d.key === code);
    return entry && t(entry.name);
  };
  const review = pack.review;
  const marker = t(teamMessages.marker);
  const leads = team.leads && review ? team.leads.map((name, i) => ({
    id: pack.id + "-" + name.en, name: t(name), title: t(review.roles[i].title),
    department: department(review.roles[i].department),
  })) : starterCompany(language).people.map(person => ({
    id: person.id, name: person.name, title: person.title,
    department: department(person.departmentId),
  }));
  // Keep portrait keys stable across languages and avoid showing the same face twice in a room, the administrator's included.
  const faces = new Set([faceOf(administrator)]);
  const people = [...leads, ...team.colleagues.map(person => ({
    id: pack.id + "-" + person.name.en, name: t(person.name), title: t(person.title),
    department: department(person.department),
  }))].map(person => {
    for (let suffix = 0; suffix < memberPortraitIds.length; suffix++) {
      const id = suffix ? person.id + "-" + suffix : person.id;
      const face = faceOf(id);
      if (!face || faces.has(face)) continue;
      faces.add(face);
      return { ...person, id };
    }
    return person;
  });
  const brief = t(team.brief);
  const title = t(review?.title ?? teamMessages.title);
  const question = t(review?.question ?? teamMessages.question);
  const evidence = t(review?.evidence ?? teamMessages.evidence);
  const decision = t(review?.decision ?? teamMessages.decision);
  const check = t(review?.check ?? teamMessages.check);
  const owner = t(review?.owner ?? teamMessages.owner);
  const handoff = t(review?.handoff ?? teamMessages.handoff);
  const comparison = review ? t(teamMessages.compare, {
    metric: t(review.metric), before: number(review.before), after: number(review.after),
  }) : t(teamMessages.comparison);
  return {
    people, marker, title, question, evidence, brief,
    comments: team.comments.map(({ speaker, at, text }) => {
      const note = { speaker, text: t(text) };
      if (typeof at === "object") return { ...note, kind: "doc" as const, quote: t(at) };
      if (at === "question" || at === "decision" || at === "handoff") {
        return { ...note, kind: "doc" as const, quote: { question, decision, handoff }[at] };
      }
      return { ...note, kind: "sheet" as const, cell: at };
    }),
    greeting: t(teamMessages.greeting, { brief }),
    spreadsheet: review ? t(teamMessages.spreadsheet, { focus: t(review.focus) }) : t(teamMessages.forecast),
    slides: t(teamMessages.slides, { title: t(team.meetings[0]) }),
    group: [
      { speaker: 0, text: owner },
      { speaker: 2, text: handoff },
      { speaker: 1, text: t(teamMessages.assign, { task: t(team.tasks[2]) }) },
    ],
    discussion: [
      { speaker: 4, text: brief },
      { speaker: 0, text: question },
      { speaker: 1, text: evidence },
      ...team.colleagues.map((person, index) => ({ speaker: leads.length + index, text: t(person.line) })),
      { speaker: 2, text: comparison },
      { speaker: 3, text: decision },
      { speaker: 0, text: owner },
      { speaker: 4, text: check },
      {
        speaker: 0,
        text: t(team.share),
        files: ["doc", "sheet", "slide"],
      },
    ] as StarterTeamMessage[],
    meetings: [
      { title: t(team.meetings[0]), description: [question, owner, check].join("\n") },
      { title: t(team.meetings[1]), description: [decision, handoff, check].join("\n") },
    ],
    summary: [question, evidence, decision, check].join("\n"),
    steps: [
      { title: t(team.tasks[0]), notes: evidence, days: 0, done: true },
      { title: t(team.tasks[1]), notes: decision, days: 0 },
      { title: t(team.tasks[2]), notes: check, days: 1, assignee: 1 },
    ],
    /** The points the case passes, in days from today. */
    milestones: [
      { title: t(team.tasks[0]), days: -6, done: true },
      { title: t(team.meetings[1]), days: 1 },
      { title: t(team.workflow), days: 17 },
    ],
    // What every team has beside its case, so that a day in the sample looks like a day at work.
    /** More than are sent in, since not every pack brings every form: the first of these that it can carry. */
    requests: [
      { speaker: 3, title: t(teamMessages.request), forms: ["purchase-request", "expense-claim"], kind: t(teamMessages.requestKind), reason: t(teamMessages.requestReason), vendor: "Northwind", quantity: 2, amount: 4860 },
      { speaker: 4, title: t(teamMessages.trip), forms: ["business-trip", "expense-claim", "purchase-request"], kind: t(teamMessages.tripKind), reason: t(teamMessages.tripReason), vendor: "Fourth Coffee Travel", quantity: 4, amount: 412 },
      { speaker: 2, title: t(teamMessages.leave), forms: ["leave-request"], reason: t(teamMessages.leaveReason) },
      { speaker: 0, title: t(teamMessages.lunch), forms: ["expense-claim", "purchase-request"], kind: t(teamMessages.lunchKind), reason: t(teamMessages.lunchReason), vendor: "Fourth Coffee", quantity: 14, amount: 310 },
      { speaker: 1, title: t(teamMessages.translation), forms: ["contract-review", "purchase-request"], reason: t(teamMessages.translationReason), vendor: "Fabrikam", quantity: 19, amount: 2380 },
    ] satisfies StarterTeamRequest[] as StarterTeamRequest[],
    projects: [
      {
        title: t(teamMessages.website), owner: 3, people: [0, 1, 4],
        milestones: [
          { title: t(teamMessages.websiteOutline), days: -24, done: true },
          { title: t(teamMessages.websitePages), days: -11, done: true },
          { title: t(teamMessages.websiteTrial), days: -2, done: true },
          { title: t(teamMessages.websiteLive), days: 12 },
        ],
        steps: [{ title: t(teamMessages.sendNotes), days: 0, done: true }, { title: t(teamMessages.websiteRead), days: 0 }, { title: t(teamMessages.websiteNote), days: 5 }],
      },
      {
        title: t(teamMessages.newcomers), owner: 2, people: [4],
        milestones: [
          { title: t(teamMessages.newcomersList), days: -6, done: true },
          { title: t(teamMessages.newcomersAccounts), days: 4 },
          { title: t(teamMessages.newcomersStart), days: 16 },
          { title: t(teamMessages.newcomersReview), days: 47 },
        ],
        steps: [{ title: t(teamMessages.bookRoom), days: 0, done: true }, { title: t(teamMessages.newcomersGuide), days: 2 }, { title: t(teamMessages.newcomersLunch), days: 14 }],
      },
      {
        title: t(teamMessages.budget), owner: 0, people: [1, 2],
        milestones: [
          { title: t(teamMessages.budgetTeams), days: -16, done: true },
          { title: t(teamMessages.budgetDraft), days: -4, done: true },
          { title: t(teamMessages.budgetTalk), days: 6 },
          { title: t(teamMessages.budgetFinal), days: 28 },
        ],
        steps: [{ title: t(teamMessages.budgetRead), days: 0 }, { title: t(teamMessages.budgetSend), days: 29 }],
      },
    ],
    /** The rest of the week, in working days from the case's first meeting and hours of the day. */
    standUp: t(teamMessages.standUp),
    visit: { title: t(teamMessages.customerVisit), people: [3, 4], day: 2 },
    events: [
      { title: t(teamMessages.oneOnOne, { name: people[1].name }), people: [1], day: 0, hour: 11, hours: 0.5, color: green },
      { title: t(teamMessages.teamLunch), people: [2, 4], day: 0, hour: 12.5, hours: 1, color: orange },
      { title: t(teamMessages.planning), people: [0, 2, 3], day: 0, hour: 15, hours: 1, color: purple },
      { title: t(teamMessages.website), people: [0, 1, 3], day: 1, hour: 11, hours: 1, color: pink },
      { title: t(teamMessages.customerCall), people: [4], day: 1, hour: 14, hours: 1, color: teal },
      { title: t(teamMessages.budget), people: [0, 1, 2], day: 1, hour: 16, hours: 1, color: purple },
      { title: t(teamMessages.designReview), people: [0, 1], day: 2, hour: 10, hours: 1.5, color: pink },
      { title: t(teamMessages.oneOnOne, { name: people[2].name }), people: [2], day: 2, hour: 13, hours: 0.5, color: green },
      { title: t(teamMessages.interview), people: [2], day: 2, hour: 15, hours: 1, color: orange },
      { title: t(teamMessages.workshop), people: [0, 1, 2, 3, 4], day: 3, hour: 10, hours: 3, color: teal },
      { title: t(teamMessages.newcomers), people: [2, 4], day: 3, hour: 14.5, hours: 1, color: green },
      { title: t(teamMessages.openDemo), people: [0, 1, 2, 3, 4], day: 4, hour: 11, hours: 1, color: orange },
      { title: t(teamMessages.oneOnOne, { name: people[3].name }), people: [3], day: 4, hour: 14, hours: 0.5, color: green },
      { title: t(teamMessages.lookBack), people: [0, 1, 2, 3, 4], day: 4, hour: 16, hours: 1, color: purple },
    ],
    /** The room of the website, and what its people answer each other with. */
    room: {
      name: t(teamMessages.website),
      people: [0, 1, 3, 4],
      messages: [
        { speaker: 3, text: t(teamMessages.homeReady), reactions: [{ speaker: 0, emoji: "\u{1F44D}" }, { speaker: 4, emoji: "\u{1F389}" }] },
        { speaker: 1, text: t(teamMessages.homeFast) },
        { speaker: 4, text: t(teamMessages.homeFound), reactions: [{ speaker: 3, emoji: "\u{1F44F}" }] },
        { speaker: 4, text: t(teamMessages.homeMissed) },
        { speaker: 3, text: t(teamMessages.homeLinked), reactions: [{ speaker: 4, emoji: "\u2764\uFE0F" }] },
        { speaker: 1, text: t(teamMessages.homeGo) },
      ],
    },
    /** What those who asked for something add in words. */
    notes: [
      { speaker: 0, text: t(teamMessages.lunchNote) },
      { speaker: 3, text: t(teamMessages.requestNote) },
      { speaker: 4, text: t(teamMessages.tripNote) },
    ],
    workflow: t(team.workflow),
  };
}
