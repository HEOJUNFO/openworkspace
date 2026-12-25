import { useSession } from "@open-workspace/client-core/account";
import type { WidgetProps } from "@open-workspace/client-core/apps";
import { useMinute, useWidgetAction, useWidgetData, useWidgetReport, WidgetWaiting } from "@open-workspace/client-core/desk";
import { useLocale, useT } from "@open-workspace/client-core/i18n";
import { displayNumber, displayTimeZone, useFormatLocale } from "@open-workspace/client-core/localization";
import { UserText } from "@open-workspace/client-core/text";
import { Button } from "@open-workspace/client-core/ui/Button";
import { CalendarDays, Plus } from "@open-workspace/client-core/ui/icons";
import { IconButton } from "@open-workspace/client-core/ui/IconButton";
import { Menu, type MenuEntry } from "@open-workspace/client-core/ui/Menu";
import { CheckButton, Figure, QuickField, Rings, Widget, WidgetEmpty } from "@open-workspace/client-core/widget-kit";
import type { PlainDate } from "@open-workspace/core/localization";
import { addDays, calendarDays, daysBetween, instant, weekDayOf } from "@open-workspace/intl/time";
import { useCallback, useMemo, useState, type CSSProperties, type ReactNode } from "react";
import { dateText } from "./format";
import { dueInput, todosApi, type Todo } from "./todos";
import "./tasks-widget.css";

/** What the widget needs of a to-do, so that the examples in the gallery need no more either. */
type Task = Pick<Todo, "id" | "title" | "state" | "due" | "starred" | "position" | "access" | "canDelegate" | "version"> & { steps?: Todo["steps"]; readOnly?: boolean };
interface Tasks { open: Task[]; done: Task[] }

const href = (id: string) => "#/tasks/item/" + encodeURIComponent(id);
const DAYS = 7;

const byDate = (a: Task, b: Task) => (a.due ? 0 : 1) - (b.due ? 0 : 1)
  || (a.due && b.due ? daysBetween(b.due.date, a.due.date) || (a.due.time ?? "24").localeCompare(b.due.time ?? "24") : 0)
  || Number(b.starred) - Number(a.starred) || a.position - b.position;

/** A person's to-dos: finished, moved, worded better and added where they stand. */
export default function TasksWidget({ size, compact, preview }: WidgetProps) {
  const t = useT();
  const locale = useLocale();
  const format = useFormatLocale();
  const zone = displayTimeZone();
  const me = useSession()?.principal?.user.id;
  const { today } = calendarDays(zone, useMinute());
  const load = useCallback(async (): Promise<Tasks> => {
    const day = calendarDays(zone, Date.now());
    const [open, done] = await Promise.all([
      todosApi.items({ view: "open", timeZone: zone }),
      todosApi.items({ view: "done", from: instant(day.start(today)), to: instant(day.end(today)), timeZone: zone }),
    ]);
    // An approval's to-do is decided under Decisions, and a step is shown with the task it belongs to.
    const mine = (todo: Todo) => (!me || (todo.assignedTo?.id ?? todo.owner.id) === me) && !todo.parent && todo.source?.type !== "approvals.request";
    return { open: open.filter(mine), done: done.filter(mine) };
  }, [zone, me, today]);
  const sample = useMemo<Tasks | undefined>(() => {
    if (!preview) return undefined;
    const task = (id: string, due?: number, state: Task["state"] = "open"): Task =>
      ({ id, title: t(`calendar.todoDesk.sample.${id}`), state, starred: false, position: 0, access: "edit", version: 1, due: due === undefined ? undefined : { date: addDays(today, due) } });
    return { open: [task("scope", 0), task("reply", 0), task("review", 3), task("interviews", 4), task("roster")], done: [task("room", 0, "done"), task("notes", 0, "done")] };
  }, [preview, t, today]);
  const { data, failed, retry, change } = useWidgetData(load, { events: ["todos.*"], sample });
  const { busy, run } = useWidgetAction();
  const [editing, setEditing] = useState<string>();
  const [adding, setAdding] = useState<number>();
  // What was ticked here stays, struck through, until the page is left: a list that jumps under the pointer invites a second mistake.
  const [ticked, setTicked] = useState<Task[]>([]);
  const open = useMemo(() => (data?.open ?? []).filter(({ id }) => !ticked.some(task => task.id === id)).sort(byDate), [data, ticked]);
  const done = [...ticked, ...(data?.done ?? []).filter(({ id }) => !ticked.some(task => task.id === id))];
  const due = open.filter(task => task.due && task.due.date <= today).length;
  useWidgetReport({ headline: due ? t("calendar.todoDesk.today", { count: due }) : undefined });
  if (!data) return <Widget compact={compact}><WidgetWaiting failed={failed} retry={retry}/></Widget>;

  const day = (date: PlainDate, long?: boolean) => {
    const away = daysBetween(today, date);
    if (away >= -1 && away <= 1) return new Intl.RelativeTimeFormat(locale, { numeric: "auto" }).format(away, "day");
    return dateText(date, format, away > 1 && away < DAYS ? { weekday: long ? "long" : "short" } : { month: "short", day: "numeric" });
  };
  const put = (item: Task) => change(all => ({ ...all, open: all.open.map(task => task.id === item.id ? item : task) }));

  function finish(task: Task) {
    // Whether its open steps are finished too is for the person to say, on its page.
    if (task.steps && task.steps.done < task.steps.total) { location.hash = href(task.id); return; }
    void run(task.id, async () => {
      await todosApi.complete(task.id);
      setTicked(all => [{ ...task, state: "done" }, ...all]);
    }, { text: t("calendar.todoDesk.done", { title: task.title }), undo: () => reopen(task) });
  }
  async function reopen(task: Task) {
    const item = await todosApi.reopen(task.id);
    setTicked(all => all.filter(({ id }) => id !== task.id));
    change(all => ({ open: [...all.open.filter(({ id }) => id !== task.id), item], done: all.done.filter(({ id }) => id !== task.id) }));
  }
  const toggle = (task: Task) => task.state === "done" ? void run(task.id, () => reopen(task), { text: t("calendar.todoDesk.again", { title: task.title }) }) : finish(task);
  const setDue = async (task: Task, date: PlainDate | undefined, time = task.due?.time) => put(await todosApi.update(task.id, { due: date ? dueInput(date, time) : null, dueTimeZone: date && time ? task.due?.timeZone : undefined }));
  const move = (task: Task, date?: PlainDate) => void run(task.id, () => setDue(task, date), {
    text: date ? t("calendar.todoDesk.moved", { title: task.title, when: day(date, true) }) : t("calendar.todoDesk.undated", { title: task.title }),
    undo: () => setDue(task, task.due?.date, task.due?.time),
  });
  const rename = (task: Task, title: string) => run(task.id, async () => put(await todosApi.update(task.id, { title })), {
    text: t("calendar.todoDesk.renamed", { title }), undo: async () => put(await todosApi.update(task.id, { title: task.title })),
  });
  const add = (title: string, date?: PlainDate) => run("add", async () => {
    const item = await todosApi.create({ title, ...(date && { due: date }) });
    change(all => ({ ...all, open: [...all.open.filter(({ id }) => id !== item.id), item] }));
  });

  const monday = addDays(today, 8 - weekDayOf(today));
  const entries = (task: Task): MenuEntry[] => {
    const days = [...new Set([today, addDays(today, 1), monday])];
    return [
      ...days.map(date => ({ id: date, label: date === monday && daysBetween(today, date) > 1 ? t("calendar.todoDesk.nextMonday") : day(date), checked: task.due?.date === date, onSelect: () => move(task, date) })),
      { id: "none", label: t("calendar.todoDesk.noDate"), checked: !task.due, onSelect: () => move(task) },
      { id: "line", separator: true as const },
      { id: "name", label: t("calendar.todoDesk.rename"), onSelect: () => setEditing(task.id) },
      { id: "more", label: t("calendar.todoDesk.open"), onSelect: () => { location.hash = href(task.id); } },
    ];
  };
  const late = (task: Task) => task.state !== "done" && !!task.due && task.due.date < today;
  const when = (task: Task, bare?: boolean) => task.state === "done" || task.access === "read" ? null
    : <Menu trigger={bare ? <CalendarDays size={18} aria-hidden/> : task.due ? day(task.due.date) : <CalendarDays size={18} aria-hidden/>}
        triggerLabel={t("calendar.todoDesk.change", { title: task.title })} triggerClassName={"tw-when" + (late(task) ? " tw-late" : "")} entries={entries(task)}/>;
  const row = (task: Task, bare?: boolean) => <li key={task.id} className="tw-row" data-done={task.state === "done" || undefined}>
    {editing === task.id
      ? <QuickField label={t("calendar.todoDesk.title")} value={task.title} action={t("workspace.widget.save")} focus cancel={() => setEditing(undefined)}
          send={async title => { if (title !== task.title && !await rename(task, title)) return false; setEditing(undefined); return true; }}/>
      : <>
          <CheckButton size={22} done={task.state === "done"} busy={busy === task.id} label={t(task.state === "done" ? "calendar.todoDesk.reopen" : "calendar.todoDesk.finish", { title: task.title })} onClick={() => toggle(task)}/>
          <a className="wk-head" href={href(task.id)}><UserText>{task.title}</UserText></a>
          {when(task, bare)}
        </>}
  </li>;
  const field = (date?: PlainDate, close?: () => void): ReactNode => <QuickField label={t("calendar.todoDesk.add")} action={t("calendar.todoDesk.addNow")} icon={Plus} focus={!!close} cancel={close}
    max={1024} send={async title => { const taken = await add(title, date); if (taken) close?.(); return taken; }}/>;

  const total = open.length + done.length;
  if (size === "icon") return <Widget compact={compact}>
    <a className="tw-icon" href="#/tasks" aria-label={t("calendar.todoDesk.left", { count: open.length })}>
      <Rings size={compact ? 54 : 62} width={11} shares={[{ share: total ? done.length / total : 0 }]} label=""><b>{displayNumber(open.length)}</b></Rings>
      {!compact && <span><b>{t("calendar.todoDesk.word")}</b><small>{due ? t("calendar.todoDesk.dueToday", { count: due }) : t("calendar.todoDesk.noneToday")}</small></span>}
    </a>
  </Widget>;

  if (size === "small") {
    const task = open[0];
    if (!task) return <Widget compact={compact}><WidgetEmpty title={t(done.length ? "calendar.todoDesk.allDone" : "calendar.todoDesk.none")} action={field(today)}/></Widget>;
    const near = !!task.due && task.due.date <= today;
    const later = addDays(today, 1);
    // Today's work as a row of parts; without anything due today there is no end to count towards.
    const parts = near ? due + done.length : 0;
    return <Widget compact={compact} className="tw">
      {editing === task.id ? <ul className="tw-one">{row(task)}</ul> : <div className="tw-now">
        <CheckButton size={compact ? 32 : 40} busy={busy === task.id} label={t("calendar.todoDesk.finish", { title: task.title })} onClick={() => finish(task)}/>
        <div>
          <a className="wk-title" data-lines={2} href={href(task.id)}><UserText>{task.title}</UserText></a>
          {task.due && <p className={"wk-text" + (late(task) ? " tw-late" : "")}>{late(task) ? t("calendar.todoDesk.was", { when: day(task.due.date) }) : day(task.due.date, true)}</p>}
        </div>
      </div>}
      <div className="tw-foot">
        {parts > 1 && <span className="tw-parts" role="img" aria-label={t("calendar.todoDesk.place", { place: done.length + 1, total: parts })}>{Array.from({ length: Math.min(12, parts) }, (_, index) => <i key={index} data-state={index < done.length ? "done" : index === done.length ? "now" : undefined}/>)}</span>}
        {!compact && task.access !== "read" && <Button variant="tonal" size="sm" disabled={!!busy} onClick={() => move(task, near ? later : today)}>{t(near ? "calendar.todoDesk.tomorrow" : "calendar.todoDesk.doToday")}</Button>}
      </div>
    </Widget>;
  }

  if (size === "medium") {
    const week = addDays(today, DAYS);
    const lanes = [
      { name: t("calendar.todoDesk.lane.today"), date: today, tasks: open.filter(task => task.due && task.due.date <= today) },
      { name: t("calendar.todoDesk.lane.week"), date: monday, tasks: open.filter(task => task.due && task.due.date > today && task.due.date <= week) },
      { name: t("calendar.todoDesk.lane.later"), tasks: open.filter(task => !task.due || task.due.date > week) },
    ].slice(0, compact ? 2 : 3);
    return <Widget compact={compact} className="tw-lanes">{lanes.map(({ name, date, tasks }, index) => {
      // What was ticked today stays in its place until something else needs the room.
      const shown = [...tasks, ...index ? [] : ticked].slice(0, adding === index ? 1 : 2);
      return <section key={name}>
        <header>
          <h3>{name}</h3>
          {tasks.length > 0 && <span>{displayNumber(tasks.length)}</span>}
          <IconButton icon={Plus} label={t("calendar.todoDesk.addTo", { list: name })} size="sm" aria-expanded={adding === index} onClick={() => setAdding(adding === index ? undefined : index)}/>
        </header>
        {adding === index && <div className="tw-add">{field(date, () => setAdding(undefined))}</div>}
        {shown.length > 0 && <ul>{shown.map(task => row(task, true))}</ul>}
        {!tasks.length && !shown.length && adding !== index && <p className="wk-note">{t("calendar.todoDesk.free")}</p>}
      </section>;
    })}</Widget>;
  }

  return <Widget compact={compact} className="tw-full">
    {!compact && <aside>
      <Rings size={152} width={8} shares={[{ share: total ? done.length / total : 0 }]} label={t("calendar.todoDesk.left", { count: open.length })}>
        <Figure className="tw-count">{displayNumber(open.length)}</Figure><small className="wk-note">{t("calendar.todoDesk.unit", { count: open.length })}</small>
      </Rings>
    </aside>}
    <div className="tw-list">
      <ul>{[...open, ...done].slice(0, compact ? 5 : 7).map(task => row(task))}</ul>
      {!total && <p className="wk-title">{t("calendar.todoDesk.none")}</p>}
      {field(today)}
    </div>
  </Widget>;
}
