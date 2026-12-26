import { useSession } from "@open-workspace/client-core/account";
import type { WidgetProps } from "@open-workspace/client-core/apps";
import { useMinute, useWidgetAction, useWidgetData, useWidgetReport, WidgetWaiting } from "@open-workspace/client-core/desk";
import { useLocale, useT } from "@open-workspace/client-core/i18n";
import { displayNumber, displayTimeZone } from "@open-workspace/client-core/localization";
import { displayDate } from "@open-workspace/client-core/model";
import { PersonChip } from "@open-workspace/client-core/people/PersonCard";
import { UserText } from "@open-workspace/client-core/text";
import { Button } from "@open-workspace/client-core/ui/Button";
import { Check } from "@open-workspace/client-core/ui/icons";
import { Popover } from "@open-workspace/client-core/ui/Popover";
import { LocalDateField } from "@open-workspace/client-core/ui/TextField";
import { CheckButton, hue, Rings, Widget } from "@open-workspace/client-core/widget-kit";
import type { ProjectMilestone, ProjectRecord } from "@open-workspace/core/projects";
import { addDays, addMonths, calendarDays, daysBetween, isPlainDate } from "@open-workspace/intl/time";
import { useCallback, useMemo, useRef, useState, type CSSProperties, type ReactNode } from "react";
import { projectApi } from "./project-api";
import "./progress-widget.css";

const events = ["projects.project.*", "todos.item.*"];
const SHOWN = 4;

type Project = Pick<ProjectRecord, "id" | "title" | "plan" | "deadlineAt" | "createdAt" | "canEdit" | "version" | "ownerId"> & {
  owner?: string;
  /** Counted only where there are no milestones: the project page measures in the same order. */
  tasks?: { done: number; total: number; next?: string };
};

const milestones = ({ plan }: Project) => [...plan?.milestones ?? []].sort((a, b) => a.date.localeCompare(b.date));
const nextOf = (project: Project) => milestones(project).find(({ done }) => !done);
const link = (id: string, section = "") => "#/projects/p/" + encodeURIComponent(id) + section;

/** How far a project is, only where that can be counted. */
function shareOf(project: Project) {
  const marks = project.plan?.milestones ?? [];
  if (marks.length) return marks.filter(({ done }) => done).length / marks.length;
  return project.tasks?.total ? project.tasks.done / project.tasks.total : undefined;
}

function useSample(preview?: true): Project[] | undefined {
  const t = useT();
  return useMemo(() => {
    if (!preview) return;
    const today = calendarDays(displayTimeZone()).today;
    const make = (id: string, title: string, owner: string, marks: [string, number, boolean][]): Project => ({
      id, title, owner, ownerId: "sample-" + owner, version: 1, canEdit: true, createdAt: "",
      plan: { dependencies: [], milestones: marks.map(([name, days, done], index) => ({ id: id + index, title: name, date: addDays(today, days), done, taskIds: [] })) },
    });
    const name = (key: string) => t(`projects.desk.sample.${key}`);
    return [
      make("sample-a", name("launch"), name("mei"), [[name("scope"), -20, true], [name("build"), -9, true], [name("test"), -3, true], [name("candidate"), 4, false], [name("live"), 18, false]]),
      make("sample-b", name("portal"), name("jon"), [[name("prototype"), -14, true], [name("trial"), 9, false], [name("open"), 34, false]]),
      make("sample-c", name("move"), name("ada"), [[name("count"), -10, true], [name("rehearsal"), 0, false], [name("second"), 16, false], [name("switch"), 32, false], [name("wrap"), 48, false]]),
    ];
  }, [preview, t]);
}

/** Where a person's projects stand: how far, what comes next, and the next three months. */
export default function ProgressWidget({ size, columns, compact, preview }: WidgetProps) {
  const t = useT();
  const locale = useLocale();
  const now = useMinute();
  const zone = displayTimeZone();
  const { today, start, day } = useMemo(() => calendarDays(zone, now), [zone, now]);
  const me = useSession()?.principal?.user.id;
  const sample = useSample(preview);
  // The first order stays while the page is open, so that a project does not change its place and hue when a milestone is ticked.
  const order = useRef<string[]>([]);
  const load = useCallback(async (): Promise<Project[]> => {
    const { goals } = await projectApi.listGoals({ state: "active", limit: 24 });
    const place = ({ id }: ProjectRecord) => { const index = order.current.indexOf(id); return index < 0 ? SHOWN : index; };
    const mine = ({ ownerId, participants }: ProjectRecord) => ownerId === me || participants.some(({ userId }) => userId === me);
    const due = (goal: ProjectRecord) => nextOf(goal)?.date ?? goal.deadlineAt ?? "9";
    const shown = goals.sort((a, b) => place(a) - place(b) || Number(mine(b)) - Number(mine(a)) || due(a).localeCompare(due(b)) || b.updatedAt.localeCompare(a.updatedAt)).slice(0, SHOWN);
    if (me) order.current = shown.map(({ id }) => id);
    return Promise.all(shown.map(async goal => {
      const project: Project = { ...goal, owner: goal.participants.find(({ userId }) => userId === goal.ownerId)?.name };
      if (goal.plan?.milestones.length || !goal.bindings.some(({ resource }) => resource.type === "todos.item")) return project;
      const known = await projectApi.getGoal(goal.id, displayTimeZone()).catch(() => undefined);
      const tasks = known?.bindings.filter(({ resource, title, taskSchedule }) => resource.type === "todos.item" && title && taskSchedule && taskSchedule.state !== "dismissed") ?? [];
      const open = tasks.filter(({ taskSchedule }) => taskSchedule!.state !== "done");
      return { ...project, tasks: { total: tasks.length, done: tasks.length - open.length, next: open[0]?.title } };
    }));
  }, [me]);
  const { data, failed, retry, change } = useWidgetData(load, { events, sample });
  const { busy, run } = useWidgetAction();
  useWidgetReport({ empty: data?.length === 0 });
  if (!data) return <Widget compact={compact}><WidgetWaiting failed={failed} retry={retry}/></Widget>;
  if (!data.length) return <Widget compact={compact}>{null}</Widget>;

  const percent = (share: number) => displayNumber(share, { style: "percent", maximumFractionDigits: 0 });
  const shortDate = (date: string) => displayDate(start(date), locale, { month: "short", day: "numeric" });
  const when = (date: string) => {
    const days = daysBetween(today, date);
    return days < 0 ? t("projects.desk.late", { days: -days, date: shortDate(date) }) : t("projects.desk.due", { days, date: shortDate(date) });
  };
  const lastDay = ({ deadlineAt }: Project) => deadlineAt ? day(Date.parse(deadlineAt)) : undefined;

  /** The plan is written whole, against the version it was read at, as the project's own page does. */
  async function put(project: Project, id: string, patch: Partial<ProjectMilestone>): Promise<Project> {
    const plan = { ...project.plan!, milestones: project.plan!.milestones.map(mark => mark.id === id ? { ...mark, ...patch } : mark) };
    const saved = await projectApi.updateGoal({ projectId: project.id, plan, expectedVersion: project.version });
    const next = { ...project, plan: saved.plan, version: saved.version };
    change(projects => projects.map(other => other.id === project.id ? next : other));
    return next;
  }
  const alter = (project: Project, mark: ProjectMilestone, patch: Partial<ProjectMilestone>, text: string) => {
    let saved = project;
    return run(project.id + mark.id, async () => { saved = await put(project, mark.id, patch); },
      () => ({ text, undo: () => put(saved, mark.id, { done: mark.done, date: mark.date }) }));
  };
  const finish = (project: Project, mark: ProjectMilestone) => alter(project, mark, { done: true }, t("projects.desk.reached", { title: mark.title }));
  const move = (project: Project, mark: ProjectMilestone, date: string) => alter(project, mark, { date }, t("projects.desk.moved", { title: mark.title, date: shortDate(date) }));

  /** What comes next, and where there is nothing planned, what is missing. */
  const nextWords = (project: Project): { title: string; note: string; mark?: ProjectMilestone } => {
    const mark = nextOf(project);
    const last = lastDay(project);
    const note = last ? t("projects.desk.deadline", { date: shortDate(last) }) : "";
    if (mark) return { title: mark.title, note: when(mark.date), mark };
    if (project.plan?.milestones.length) return { title: t("projects.desk.allReached"), note };
    if (project.tasks?.total) return project.tasks.next ? { title: project.tasks.next, note: t("projects.desk.tasksLeft", { count: project.tasks.total - project.tasks.done }) } : { title: t("projects.desk.tasksDone"), note };
    return { title: t("projects.desk.noPlan"), note: note || t("projects.desk.noDate") };
  };
  const nextStep = (project: Project) => {
    const { title, note, mark } = nextWords(project);
    return <div className="pgw-next">
      {mark && project.canEdit && <CheckButton label={t("projects.desk.reach", { title: mark.title })} size={24} busy={!!busy} onClick={() => void finish(project, mark)}/>}
      <a href={link(project.id, "?section=progress")}><span className="wk-head"><UserText>{title}</UserText></span>{note && <span className="wk-note" data-late={mark && mark.date < today || undefined}>{note}</span>}</a>
    </div>;
  };
  const tone = (index: number) => ({ "--pgw-hue": hue(index) }) as CSSProperties;

  if (size === "icon") {
    const project = data.find(each => shareOf(each) !== undefined) ?? data[0];
    const share = shareOf(project);
    const { title, note, mark } = nextWords(project);
    const label = share === undefined ? t("projects.desk.openWith", { name: project.title, next: title }) : t("projects.desk.share", { name: project.title, share: percent(share) });
    return <Widget compact={compact}><a className="pgw-icon" href={link(project.id)} aria-label={label} title={project.title}>
      <Rings size={compact ? 58 : 60} width={12} shares={[{ share: share ?? 0, hue: hue(0) }]} label={label}><span className="wk-note">{share === undefined ? <Check size={18} aria-hidden/> : percent(share)}</span></Rings>
      {!compact && <span className="wk-words"><span className="wk-head"><UserText>{project.title}</UserText></span><span className="wk-note"><UserText>{mark ? mark.title : title}</UserText></span><span className="wk-note">{mark ? shortDate(mark.date) : note}</span></span>}
    </a></Widget>;
  }

  if (size === "small") {
    const three = data.slice(0, 3);
    const counted = three.filter(project => shareOf(project) !== undefined);
    return <Widget compact={compact}><div className="pgw-rings">
      {counted.length > 0 && <Rings size={compact ? 92 : 152} width={counted.length > 2 ? 11.5 : 14} gap={3.5} shares={counted.map(project => ({ share: shareOf(project)!, hue: hue(three.indexOf(project)) }))}
        label={counted.map(project => t("projects.desk.share", { name: project.title, share: percent(shareOf(project)!) })).join("\n")}/>}
      <ul>{three.map((project, index) => {
        const share = shareOf(project);
        const last = lastDay(project);
        return <li key={project.id} style={tone(index)}><a href={link(project.id)} title={project.title}>
          <b className={share === undefined ? "wk-head" : "wk-title"}>{share !== undefined ? percent(share) : last ? shortDate(last) : t("projects.desk.noPlan")}</b>
          <span className="wk-note"><UserText>{project.title}</UserText></span>
        </a></li>;
      })}</ul>
    </div></Widget>;
  }

  if (size === "medium") return <Widget compact={compact}><div className="pgw-lanes">{data.slice(0, compact ? 2 : 3).map((project, index) => {
    const share = shareOf(project);
    const marks = milestones(project).sort((a, b) => Number(b.done) - Number(a.done));
    const next = nextOf(project);
    const count = marks.length ? t("projects.desk.milestones", { done: displayNumber(marks.filter(({ done }) => done).length), total: marks.length })
      : project.tasks?.total ? t("projects.desk.tasks", { done: displayNumber(project.tasks.done), total: project.tasks.total }) : project.owner;
    return <section key={project.id} className="pgw-lane" style={tone(index)}>
      <a className="pgw-name" href={link(project.id)}><span className="wk-head"><UserText>{project.title}</UserText></span><span className="wk-note">{count}</span></a>
      <div className="pgw-track" data-none={share === undefined || undefined} style={{ "--pgw-share": share ?? 0 } as CSSProperties} role="img"
        aria-label={share === undefined ? t("projects.desk.noPlan") : t("projects.desk.share", { name: project.title, share: percent(share) })}>
        {share !== undefined && <span className="wk-note" data-fill={share > 0 || undefined}>{percent(share)}</span>}
        {marks.map((mark, at) => <i key={mark.id} style={{ "--pgw-at": (at + 1) / marks.length } as CSSProperties} data-state={mark.done ? "done" : mark === next ? "next" : undefined} title={mark.title}>{mark.done && <Check size={14} aria-hidden/>}</i>)}
      </div>
      {nextStep(project)}
    </section>;
  })}</div></Widget>;

  // Three months from the one that was going on two weeks ago, so that what was just reached stays in sight.
  const from = addDays(today, -14).slice(0, 8) + "01";
  const until = addMonths(from, 3);
  const total = daysBetween(from, until);
  const at = (date: string) => (daysBetween(from, date) + .5) / total;
  const months = [0, 1, 2].map(index => addMonths(from, index));
  const stacked = compact || columns === 4;
  return <Widget compact={compact}><div className="pgw-time" data-stacked={stacked || undefined} style={{ "--pgw-today": at(today) } as CSSProperties}>
    <div className="pgw-scale" aria-hidden>
      {months.map(month => <span key={month} className="wk-note" style={{ "--pgw-at": daysBetween(from, month) / total } as CSSProperties}>{displayDate(start(month), locale, { month: "short" })}</span>)}
      <b className="wk-note">{t("projects.desk.today")}</b>
    </div>
    {data.map((project, index) => {
      const marks = milestones(project);
      const share = shareOf(project);
      const last = lastDay(project);
      const days = [...marks.map(({ date }) => date), ...last ? [last] : []].sort();
      const begin = [...project.createdAt ? [day(Date.parse(project.createdAt))] : [], ...days].sort()[0];
      const end = days.at(-1);
      const reached = marks.filter(({ done }) => done).at(-1);
      const bar = begin && end && end >= from && begin < until ? { from: Math.max(0, at(begin)), to: Math.min(1, at(end)), early: begin < from, late: end >= until } : undefined;
      return <section key={project.id} className="pgw-lane" style={{ ...tone(index), gridRow: index + 2 }}>
        <div className="pgw-who">{project.owner && !stacked && <PersonChip id={project.ownerId} name={project.owner} size={32} avatarOnly/>}
          <a className="pgw-name" href={link(project.id)}><span><span className="wk-head"><UserText>{project.title}</UserText></span>{project.owner && <span className="wk-note"><UserText>{project.owner}</UserText></span>}</span>
          {share !== undefined && <b className="wk-title">{percent(share)}</b>}</a></div>
        <div className="pgw-line">
          {bar && <span className="pgw-bar" data-early={bar.early || undefined} data-late={bar.late || undefined} style={{ "--pgw-from": bar.from, "--pgw-to": bar.to } as CSSProperties}/>}
          {bar && reached && at(reached.date) > 0 && <span className="pgw-bar" data-reached data-early={bar.early || undefined} style={{ "--pgw-from": bar.from, "--pgw-to": Math.min(1, at(reached.date)) } as CSSProperties}/>}
          {marks.filter(({ date }) => date >= from && date < until).map(mark => {
            const place = { "--pgw-at": at(mark.date) } as CSSProperties;
            const said = t("projects.desk.mark", { title: mark.title, date: shortDate(mark.date) });
            return mark.done || !project.canEdit ? <span key={mark.id} className="pgw-mark" data-done={mark.done || undefined} style={place} role="img" aria-label={said} title={said}><i>{mark.done && <Check size={14} aria-hidden/>}</i></span>
              : <span key={mark.id} className="pgw-mark" style={place} title={said}><Plan project={project.title} mark={mark} when={when(mark.date)} busy={!!busy} label={said} href={link(project.id, "?section=progress")}
                finish={() => finish(project, mark)} move={date => move(project, mark, date)}/></span>;
          })}
        </div>
        {nextStep(project)}
      </section>;
    })}
  </div></Widget>;
}

/** A milestone on the line: reached, or on another day. */
function Plan({ project, mark, when, label, href, busy, finish, move }: {
  project: string; mark: ProjectMilestone; when: string; label: string; href: string; busy: boolean; finish(): Promise<boolean>; move(date: string): Promise<boolean>;
}): ReactNode {
  const t = useT();
  const [open, setOpen] = useState(false);
  const [date, setDate] = useState(mark.date);
  const close = (done: boolean) => { if (done) setOpen(false); };
  return <Popover open={open} onOpenChange={next => { setDate(mark.date); setOpen(next); }} align="center" trigger={<i/>} triggerLabel={label} triggerClassName="pgw-press" className="pgw-pop">
    <span className="pgw-soft"><UserText>{project}</UserText></span>
    <strong><UserText>{mark.title}</UserText></strong>
    <span className="pgw-soft">{when}</span>
    <label><span className="pgw-soft">{t("projects.desk.date")}</span><LocalDateField type="date" value={date} onChange={event => setDate(event.target.value)}/></label>
    <div><Button size="sm" variant={date === mark.date ? "tonal" : "filled"} disabled={busy || date === mark.date || !isPlainDate(date)} onClick={() => void move(date).then(close)}>{t("projects.desk.move")}</Button>
      <Button size="sm" variant={date === mark.date ? "filled" : "tonal"} disabled={busy} onClick={() => void finish().then(close)}>{t("projects.desk.done")}</Button>
      <Button size="sm" variant="text" href={href}>{t("projects.desk.open")}</Button></div>
  </Popover>;
}
