import { useId, useMemo, useState } from "react";
import { Avatar } from "@open-workspace/client-core/AccountMenu";
import { describe } from "@open-workspace/client-core/apps";
import { localeNames, translate, useT } from "@open-workspace/client-core/i18n";
import { displayMoney, displayNumber } from "@open-workspace/client-core/localization";
import { useDirectoryEntries } from "@open-workspace/client-core/people/PeoplePicker";
import { Button } from "@open-workspace/client-core/ui/Button";
import { Select } from "@open-workspace/client-core/ui/Select";
import { ArrowRight, Check, FileSpreadsheet, FileText, Play, Presentation, RefreshCw } from "@open-workspace/client-core/ui/icons";
import { parseCsvTable } from "@open-workspace/core/csv-import";
import {
  localizeStarterPackText, starterCompany, starterPackById, starterTeamScenario,
  type AppliedStarterPack, type StarterPackId, type StarterPackLanguage, type StarterPackSample, type StarterPackTeam,
} from "@open-workspace/core/starter-packs";
import "./starter-pack-demo.css";

type Company = ReturnType<typeof starterCompany>;
type Translate = ReturnType<typeof useT>;

// The people, evidence and expected routes come from the same fixtures as the model evaluations.
// Choices stay in this component. A simulated reviewer must never become a directory principal.
function decisions(company: Company, t: Translate) {
  const routes = {
    manager_approve: t("organization.demo.manager"),
    finance_audit: t("organization.demo.audit"),
    finance_partner: t("organization.demo.finance"),
    legal_and_finance: t("organization.demo.joint"),
    sales_ops: t("organization.demo.sales"),
    engineering_oncall_p0: t("organization.demo.page"),
    support: t("organization.demo.queue"),
    expense_line_items: t("organization.demo.both"),
    train: t("organization.demo.train"),
    invoice: t("organization.demo.invoice"),
    reconcile: t("organization.demo.reconcile"),
  };
  type Choice = keyof typeof routes;
  const person = (id: string) => company.people.find(item => item.id === id)!;
  const document = (id: string) => company.documents.find(item => item.id === id)!;
  const expenses: Choice[] = ["manager_approve", "finance_audit", "finance_partner"];
  const contracts: Choice[] = ["sales_ops", "legal_and_finance"];
  const replay = (id: string, author: string, title: string, choices: Choice[], reason: string) => {
    const item = company.replayCases.find(entry => entry.id === id)!;
    const source = item.taskKind === "expense_pre_review" ? document("sim-doc-travel-policy")
      : item.taskKind === "contract_routing" ? document("sim-doc-msa-playbook") : undefined;
    return {
      id, title, author: person(author), prompt: item.snapshot.prompt, choices, reason,
      expected: item.expected.route, sources: source ? [source] : [],
    };
  };
  const conflict = company.knowledgeConflicts.find(item => item.id === "sim-conflict-globex-renewal")!;
  const cases = [
    {
      id: conflict.id, title: t("organization.demo.renewal"), author: person(conflict.ownerId),
      prompt: t("organization.demo.renewalPrompt"), choices: ["invoice", "reconcile"] as Choice[],
      expected: "reconcile", reason: t("organization.demo.renewalReason", { amount: displayMoney(250 * 55, "USD") }),
      sources: conflict.competingFactIds.map(id => document(company.bitemporalFacts.find(fact => fact.id === id)!.sourceDocumentId)),
    },
    replay("sim-case-triage-1", "sim-u-eng-head", t("organization.demo.outage"), ["support", "engineering_oncall_p0"], t("organization.demo.outageReason")),
    replay("sim-case-contract-1", "sim-u-sales-head", t("organization.demo.contract"), contracts, t("organization.demo.contractReason")),
    replay("sim-case-expense-2", "sim-u-sales-rep", t("organization.demo.hotel"), expenses, t("organization.demo.hotelReason")),
    replay("sim-case-receipt-1", "sim-u-fin-head", t("organization.demo.transit"), ["expense_line_items", "train"], t("organization.demo.transitReason")),
    replay("sim-case-contract-2", "sim-u-sales-rep", t("organization.demo.nda"), contracts, t("organization.demo.ndaReason")),
    replay("sim-case-expense-3", "sim-u-eng-head", t("organization.demo.booth"), expenses, t("organization.demo.boothReason")),
    replay("sim-case-expense-1", "sim-u-sales-head", t("organization.demo.dinner"), expenses, t("organization.demo.dinnerReason")),
  ];
  return { cases, routes };
}

// Only link a complete set created for this reader. A name collision can skip any sample,
// and a prior version of the pack may have created a different set of documents.
export function reviewFiles(pack: AppliedStarterPack, readerId?: string) {
  if (pack.packId === "blank" || pack.appliedBy !== readerId) return;
  const files = pack.resources.sampleFileIds;
  const samples = starterPackById(pack.packId)?.samples;
  if (!samples?.length || files.length !== samples.length) return;
  return samples.map(({ kind }, index) => ({ kind, id: files[index] }));
}

const reviewIcons = { doc: FileText, sheet: FileSpreadsheet, slide: Presentation };

export function CaseReview({ packId, files, locale }: { packId: StarterPackId; files?: ReturnType<typeof reviewFiles>; locale: StarterPackLanguage }) {
  const t = useT();
  const content: Translate = (id, params) => translate(id, locale.tag, params);
  const id = useId();
  const [trial, setTrial] = useState(false);
  const review = starterPackById(packId)?.review;
  const monthly = (trial ? 300 : 250) * 55;
  const money = (amount: number) => displayMoney(amount, "USD", { maximumFractionDigits: 0 });
  const choices = review
    ? [localizeStarterPackText(review.original, locale), localizeStarterPackText(review.proposed, locale)]
    : [250, 300].map(count => content("organization.demo.seats", { count }));
  const bars = review ? [
    { label: content("organization.demo.current"), value: review.before },
    { label: content("organization.demo.proposed"), value: review.after },
  ] : [
    { label: content("organization.demo.october"), value: monthly * 3 },
    { label: content("organization.demo.november"), value: monthly * 2 },
  ];
  const maximum = review ? Math.max(review.before, review.after, 1) : 300 * 55 * 3;

  return <section className="og-demo og-review" aria-labelledby={id}>
    <div className="og-review-stage">
      <div>
        <strong>{review
          ? `${localizeStarterPackText(review.title, locale)} · ${localizeStarterPackText(review.focus, locale)}`
          : content("organization.demo.quarter")}</strong>
        <h2 id={id}>{review ? localizeStarterPackText(review.question, locale) : content("organization.demo.question")}</h2>
        <p className="og-review-facts">{review ? localizeStarterPackText(review.evidence, locale) : content("organization.demo.evidence")}</p>
        <div className="og-demo-actions">
          {choices.map((choice, i) => <Button key={choice} aria-pressed={trial === (i === 1)}
            variant={trial === (i === 1) ? "filled" : "outlined"} onClick={() => setTrial(i === 1)}>
            {choice}
          </Button>)}
        </div>
        <p>{t("organization.demo.try")}</p>
      </div>
      <div className="og-review-chart" aria-live="polite" aria-atomic>
        <span>{review ? localizeStarterPackText(review.metric, locale) : content("organization.demo.impact")}</span>
        <strong key={String(trial)}>{review ? displayNumber(trial ? review.after : review.before) : money(monthly)}</strong>
        {bars.map(({ label, value }, i) => <div className="og-review-amount" key={label} data-muted={review && trial !== (i === 1)}>
          <span>{review && trial === (i === 1) && <Check size={16} aria-hidden/>}{label}</span>
          <b>{review ? displayNumber(value) : money(value)}</b>
          <div aria-hidden><div style={{ transform: `scaleX(${value / maximum})` }}/></div>
        </div>)}
      </div>
    </div>
    {review && <details className="og-review-answer">
      <summary>{t("organization.demo.recommendation")}</summary>
      <p>{localizeStarterPackText(review.decision, locale)} {localizeStarterPackText(review.check, locale)}</p>
    </details>}
    {files && <ReviewFiles packId={packId} files={files}/>}
  </section>;
}

export function ReviewFiles({ packId, files }: { packId: StarterPackId; files: NonNullable<ReturnType<typeof reviewFiles>> }) {
  const t = useT();
  const review = starterPackById(packId)?.review;
  return <div className="og-review-files" role="group" aria-label={t("organization.demo.ready")}>
      {files.map(({ kind, id }) => {
        const Icon = reviewIcons[kind];
        return <a key={id} href={`#/file/${encodeURIComponent(id)}`} target="_blank" rel="noopener noreferrer">
          <Icon size={24} aria-hidden/>
          <span><strong>{t(`organization.demo.${kind}`)}</strong><small>{review && kind === "sheet" ? t("organization.demo.modelHint")
            : review && kind === "doc" ? t("organization.demo.decisionHint") : t(`organization.demo.${kind}Hint`)}</small></span>
          <ArrowRight size={18} aria-hidden/>
        </a>;
      })}
    </div>;
}

function TeamMessages({ story }: { story: ReturnType<typeof starterTeamScenario> }) {
  return <>{[story.question, story.evidence].map((text, i) => {
    const person = story.people[i];
    return <div className="og-team-message" key={person.id}>
      <Avatar user={person} size={32}/>
      <div>
        <strong>{person.name}</strong> <small>{person.title}</small>
        <p>{text}</p>
      </div>
    </div>;
  })}</>;
}

// Covers need saved file IDs. Before installation, show excerpts of the same source material.
function SamplePage({ sample, locale }: { sample: StarterPackSample; locale: StarterPackLanguage }) {
  const body = localizeStarterPackText(sample.body, locale);
  const title = localizeStarterPackText(sample.title, locale);
  if (sample.kind === "sheet") {
    // The title occupies row one. Only show the column labels and original inputs, never formulas.
    const sheet = parseCsvTable(body);
    if ("error" in sheet) return <strong>{title}</strong>;
    return <table><tbody>
      {sheet.rows.slice(0, 4).map((row, i) => <tr key={i}>
        {row.slice(0, 3).map((cell, j) => <td key={j}>{cell}</td>)}
      </tr>)}
    </tbody></table>;
  }
  if (sample.kind === "slide") return <div><strong>{title}</strong><span>{body}</span></div>;
  const [heading, ...paragraphs] = body.split(/\n+/);
  return <div>
    <strong>{heading.replace(/^#\s+/, "")}</strong>
    <span>{paragraphs.slice(0, 2).join(" ").replaceAll("**", "")}</span>
  </div>;
}

type ExampleProps = { packId: StarterPackId; locale: StarterPackLanguage; withTeam: boolean };

const visibleFaces = 5;
type Face = { id: string; name: string; picture?: string };

function TeamFaces({ people, total = people.length, compact }: { people: Face[]; total?: number; compact?: boolean }) {
  const limit = compact ? 3 : visibleFaces;
  return <span className="og-demo-faces" aria-hidden>
    {people.slice(0, limit).map(person => <Avatar key={person.id} user={person} size={compact ? 20 : 32}/>)}
    {total > limit && <span className="og-demo-more">{displayNumber(total - limit, { signDisplay: "always" })}</span>}
  </span>;
}

export function StarterPackMarks({ packId, locale, withTeam }: ExampleProps) {
  const pack = starterPackById(packId);
  if (!pack) return null;
  if (withTeam) return <TeamFaces people={starterTeamScenario(pack, locale).people} compact/>;
  return <span className="og-sp-marks" aria-hidden>
    {pack.samples.map(sample => {
      const Icon = reviewIcons[sample.kind];
      return <Icon key={sample.key} data-kind={sample.kind} size={18}/>;
    })}
  </span>;
}

/** Draw the opening conversation and attachments from the same case the administrator can install. */
export function StarterPackExample({ packId, locale, withTeam, custom = false }: ExampleProps & { custom?: boolean }) {
  const t = useT();
  const pack = starterPackById(packId)!;
  const story = starterTeamScenario(pack, locale);
  const id = useId();
  return <section className="og-demo og-sp-example" aria-labelledby={id}>
    {(!custom || withTeam) && <div className="og-demo-intro">
      {withTeam && <TeamFaces people={story.people}/>}
      <div className="og-demo-copy">
        <h2 id={id}>{story.title}</h2>
        <p>{withTeam ? story.brief : story.question}</p>
      </div>
    </div>}
    {withTeam && <div className="og-team-preview"><TeamMessages story={story}/></div>}
    {custom && !withTeam && <h3 id={id}>{t("organization.starterPack.filePreviews")}</h3>}
    <ul className="og-sp-attachments">
      {pack.samples.map(sample => {
        const Icon = reviewIcons[sample.kind];
        return <li key={sample.key} data-kind={sample.kind}>
          <div className="og-sp-page" key={locale.tag} aria-hidden><SamplePage sample={sample} locale={locale}/></div>
          <div className="og-sp-caption">
            <Icon size={18} aria-hidden/>
            <span>{localizeStarterPackText(sample.title, locale)}</span>
            <small>{describe(sample.kind).label}</small>
          </div>
        </li>;
      })}
    </ul>
  </section>;
}

interface TeamPanelProps {
  packId: StarterPackId;
  locale: StarterPackLanguage;
  organization?: string;
  busy?: boolean;
  onStart?: () => void;
  progress?: string;
  onContinue?: () => void;
  team?: StarterPackTeam;
  files?: ReturnType<typeof reviewFiles>;
}

export function StarterTeamPanel({ packId, locale, organization, busy, onStart, progress, onContinue, team, files }: TeamPanelProps) {
  const t = useT();
  const pack = starterPackById(packId)!;
  const story = starterTeamScenario(pack, locale);
  // An older installation can have a different roster from the current catalog.
  const directory = useDirectoryEntries(team?.memberIds.slice(0, visibleFaces) ?? []);
  const faces = team ? team.memberIds.slice(0, visibleFaces).flatMap(id => directory.filter(entry => entry.id === id)) : story.people;
  const count = team?.memberIds.length ?? story.people.length;
  const id = useId();
  const chat = (room: string) => "#/chat/c/" + encodeURIComponent(room);
  return <section className="og-demo" aria-labelledby={id}>
    <div className="og-demo-intro">
      {faces.length > 0 && <TeamFaces people={faces} total={count}/>}
      <div className="og-demo-copy">
        <h2 id={id}>{story.title}</h2>
        <p>{t("organization.starterPack.people", { count })} · {story.brief}</p>
      </div>
    </div>
    {onStart && <div className="og-team-preview">
      <TeamMessages story={story}/>
      <small>{t("organization.demo.teamLead", { count })}</small>
      <div className="og-demo-actions">
        <Button variant="filled" icon={ArrowRight} disabled={busy} onClick={onStart}>
          {progress || t(busy ? "organization.starterPack.applying" : "organization.demo.teamStart")}
        </Button>
        {progress && <Button variant="text" onClick={onContinue}>{t("organization.starterPack.continueNow")}</Button>}
        <small>{t("organization.starterPack.target", { name: organization ?? "", language: localeNames[locale.tag] })}</small>
      </div>
    </div>}
    {team && <div className="og-demo-actions og-team-links">
      {team.spaceId && <Button variant="filled" href={chat(team.spaceId)}>{t("organization.demo.teamSpace")}</Button>}
      <Button href="#/admin/p/organization.users">{t("organization.demo.teamMembers")}</Button>
      {team.groupId && <Button href={chat(team.groupId)}>{t("organization.demo.teamGroup")}</Button>}
      {team.directIds.map((room, i) => {
        const person = directory.find(entry => entry.id === team.memberIds[i + 1]);
        return <Button key={room} href={chat(room)}>
          {person ? t("organization.demo.teamDirect", { name: person.name }) : t("organization.demo.directChat", { number: i + 1 })}
        </Button>;
      })}
      {team.eventIds.length > 0 && <Button href="#/calendar">{t("organization.demo.teamMeetings")}</Button>}
      {team.projectId && <Button href={"#/projects/p/" + encodeURIComponent(team.projectId)}>{t("organization.demo.teamProject")}</Button>}
      {team.flowId && <Button href={"#/flows/f/" + encodeURIComponent(team.flowId)}>{t("organization.demo.teamFlow")}</Button>}
    </div>}
    {files && <ReviewFiles packId={packId} files={files}/>}
  </section>;
}

export function StarterPackDemo({ onPreview, disabled, canStartTeam, locale }: {
  onPreview: () => void; disabled: boolean; canStartTeam: boolean; locale: StarterPackLanguage;
}) {
  const t = useT();
  const id = useId();
  const company = useMemo(() => starterCompany(locale), [locale]);
  const { cases, routes } = decisions(company, (key, params) => translate(key, locale.tag, params));
  const [open, setOpen] = useState(false);
  const [index, setIndex] = useState(0);
  const [answers, setAnswers] = useState<Record<string, string>>({});
  const current = cases[index];
  const answer = answers[current.id];
  const completed = Object.keys(answers).length;
  const next = cases.findIndex((item, i) => i > index && !answers[item.id]);
  const expected = current.choices.find(choice => choice === current.expected)!;
  const progress = t("organization.demo.progress", { done: completed, total: cases.length });

  return <section className="og-demo" aria-labelledby={id}>
    <div className="og-demo-intro">
      <div className="og-demo-faces" aria-hidden>
        {company.people.map(user => <Avatar key={user.id} user={user} size={32}/>)}
      </div>
      <div className="og-demo-copy">
        <h2 id={id}>{t(canStartTeam ? "organization.demo.teamHeading" : "organization.demo.heading")}</h2>
        <p>{canStartTeam ? t("organization.demo.teamIntro") : t("organization.demo.lead", { people: company.people.length, cases: cases.length })}</p>
      </div>
      <div className="og-demo-actions">
        <Button variant={canStartTeam ? "outlined" : "filled"} icon={open ? undefined : Play} expanded={open} disabled={disabled} onClick={() => setOpen(!open)}>
          {t(open ? "organization.demo.hide" : "organization.demo.start")}
        </Button>
        <Button variant={canStartTeam ? "filled" : "outlined"} disabled={disabled} onClick={onPreview}>{t("organization.demo.preview")}</Button>
      </div>
    </div>
    {open && <div className="og-demo-work">
      <div className="og-demo-list" role="group" aria-label={t("organization.demo.inbox")}>
        <strong>{progress}</strong>
        {cases.map((item, i) => <button key={item.id} type="button" aria-pressed={i === index} onClick={() => setIndex(i)}>
          <Avatar user={item.author} size={28}/><span>{item.title}</span>
          {answers[item.id] && <Check size={16} aria-label={t("organization.demo.reviewed")}/>}
        </button>)}
      </div>
      <div className="og-demo-case">
        <Select className="og-demo-picker" aria-label={t("organization.demo.inbox")} value={index}
          onChange={event => setIndex(Number(event.target.value))}
          options={cases.map((item, i) => ({ value: String(i), label: item.title }))}/>
        <div className="og-demo-byline">
          <Avatar user={current.author} size={40}/>
          <div><strong>{current.author.name}</strong><small>{current.author.title}</small></div>
        </div>
        <h3>{current.prompt}</h3>
        {current.sources.map(source => <div className="og-demo-source" key={source.id}>
          <strong>{source.title}</strong>
          <p>{source.summary}</p>
        </div>)}
        <div className="og-demo-actions" role="group" aria-label={t("organization.demo.choose")}>
          {current.choices.map(choice => <Button key={choice} variant={answer === choice ? "tonal" : "outlined"}
            aria-pressed={answer === choice} onClick={() => setAnswers({ ...answers, [current.id]: choice })}>
            {routes[choice]}
          </Button>)}
        </div>
        <div aria-live="polite">
          {answer && <div className="og-demo-result">
            <strong>{answer === expected ? t("organization.demo.match") : t("organization.demo.suggest", { action: routes[expected] })}</strong>
            <p>{current.reason}</p>
          </div>}
        </div>
        <div className="og-demo-actions">
          <Button size="sm" icon={RefreshCw} onClick={() => { setAnswers({}); setIndex(0); }}>{t("organization.demo.restart")}</Button>
          <small>{progress}</small>
          {answer && completed < cases.length && <Button size="sm" variant="filled"
            onClick={() => setIndex(next >= 0 ? next : cases.findIndex(item => !answers[item.id]))}>{t("organization.demo.next")}</Button>}
        </div>
      </div>
    </div>}
  </section>;
}
