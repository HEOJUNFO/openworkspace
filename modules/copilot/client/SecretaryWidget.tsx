import { useSession } from "@open-workspace/client-core/account";
import type { WidgetProps } from "@open-workspace/client-core/apps";
import { subscribeAttentionChanged } from "@open-workspace/client-core/attention";
import { callCapability, capabilityLabel } from "@open-workspace/client-core/capabilities";
import { useMinute, useWidgetAction, useWidgetData, useWidgetReport, WidgetWaiting } from "@open-workspace/client-core/desk";
import { useLocale, useT } from "@open-workspace/client-core/i18n";
import { displayTimeZone } from "@open-workspace/client-core/localization";
import { displayDate } from "@open-workspace/client-core/model";
import { UserText } from "@open-workspace/client-core/text";
import { Button } from "@open-workspace/client-core/ui/Button";
import { Check, ChevronRight, Pencil, StopCircle, Undo2 } from "@open-workspace/client-core/ui/icons";
import { QuickField, Widget } from "@open-workspace/client-core/widget-kit";
import { ATTENTION_LIVE_EVENTS } from "@open-workspace/core/attention";
import { calendarDays } from "@open-workspace/intl/time";
import { useCallback, useEffect, useMemo, useState, type CSSProperties, type ReactNode } from "react";
import { useAgent } from "./agent-store";
import type { AgentFace } from "@open-workspace/copilot-contracts";
import { AgentFaceView } from "./face";
import { accept, deedsOf, firstLine, goBack, readExcerpt, readInFull, readSecretary, readWork, refuse, sendBack, stopRun, waitingOf, wake, type Deed, type Excerpt, type Secretary, type Waiting, type Work } from "./secretary-data";
import { workEvents } from "./work-store";
import "./secretary-widget.css";

const MINUTE = 60000;
/** How often a running task is looked at for its next step; its end comes by itself. */
const STEP = 4000;
/** A draft read in the panel can be accepted here from then on. */
const EVENTS = [...workEvents, ...ATTENTION_LIVE_EVENTS];
const NONE: Work = { turns: [], tasks: [] };

interface Running { id?: string; title: string; step?: string; more: number }
interface View { open: boolean; stopped: boolean; empty: boolean; waiting: Waiting[]; deeds: Deed[]; running?: Running }

function useSample(preview?: true) {
  const t = useT();
  return useMemo((): { view: View; excerpt: Excerpt } | undefined => {
    if (!preview) return;
    const at = (hour: number, minute: number) => new Date().setHours(hour, minute, 0, 0);
    const deed = (id: string, when: number, ways = 1): Deed => ({
      id, at: when, text: t(`copilot.desk.sample.${id}`), asked: t(`copilot.desk.sample.${id}Asked`), state: "done", ways: ways ? [{ operation: id }] : [],
    });
    return {
      view: {
        open: true, stopped: false, empty: false,
        waiting: [
          { id: "a", kind: "draft", title: t("copilot.desk.sample.draft"), name: t("copilot.desk.sample.draftName"), href: "", facts: [t("copilot.desk.sample.draftFacts")], at: 0, legible: true, canUndo: true, review: false },
          { id: "b", kind: "wish", title: t("copilot.desk.sample.wish"), href: "", facts: [], at: 0, legible: false, canUndo: false, review: false },
        ],
        deeds: [deed("todos", at(9, 12)), deed("reply", at(10, 40), 0), deed("notes", at(11, 25))],
        running: { title: t("copilot.desk.sample.running"), step: t("copilot.desk.sample.step"), more: 0 },
      },
      excerpt: { rows: [], lines: ["draftName", "draftOne", "draftTwo", "draftThree"].map(key => ({ text: t(`copilot.desk.sample.${key}`), fresh: key === "draftOne" })) },
    };
  }, [preview, t]);
}

/** What the person's secretary is doing, brought and did, with the task they last gave it here. */
function useSecretary({ size, preview }: WidgetProps) {
  const t = useT();
  const now = useMinute();
  const sample = useSample(preview);
  const person = useSession()?.principal?.user.id;
  const whole = size === "large";
  const [asked, setAsked] = useState<{ text: string; at: number }>();
  const main = useWidgetData<Secretary>(useCallback(() => readSecretary(whole), [whole]), { events: EVENTS, sample: preview && { items: [], wishes: [], edits: [] } });
  const follow = size !== "small" || asked !== undefined || Boolean(main.data?.status?.current.length);
  const agent = main.data?.status?.agent.id;
  const work = useWidgetData<Work>(useCallback(() => follow && person && agent ? readWork(person, agent, whole) : Promise.resolve(NONE), [follow, person, agent, whole]), { events: workEvents, sample: preview && NONE });
  const { data } = main;
  const view = useMemo((): View | undefined => {
    if (sample) return sample.view;
    if (!data) return;
    const { status } = data;
    const { turns } = work.data ?? NONE;
    const stopped = status?.state === "stopped" && status.stopSource === "work";
    const closed = !status || ["notConfigured", "suspended", "off"].includes(status.state) || (status.state === "stopped" && !stopped);
    const waiting = waitingOf(t, data);
    // A task just given is shown from the moment it is given: the run takes a few seconds to begin.
    const given = asked && turns.find(turn => turn.prompt === asked.text && turn.startedAt >= asked.at - 5000);
    const current = status?.current[0];
    const id = current?.run ?? (given && given.endedAt === undefined ? given.id : undefined);
    const step = turns.find(turn => turn.id === id)?.steps.at(-1);
    const running: Running | undefined = id ? {
      id, title: firstLine(current?.prompt ?? given?.prompt ?? ""), more: Math.max(0, (status?.current.length ?? 1) - 1),
      step: step && capabilityLabel(t, step.capability, { description: step.title }),
    } : asked && !given && now - asked.at < 3 * MINUTE ? { title: firstLine(asked.text), more: 0 } : undefined;
    const days = calendarDays(displayTimeZone(), now);
    const deeds = deedsOf(t, work.data ?? NONE, data, days.start(days.today));
    return { open: !closed && !stopped, stopped, empty: closed && !waiting.length, waiting, running, deeds: whole || size === "medium" ? deeds : deeds.filter(({ at }) => asked && at >= asked.at) };
  }, [sample, data, work.data, asked, now, t, whole, size]);
  const busy = Boolean(!preview && view?.running);
  const againMain = main.again, againWork = work.again;
  useEffect(() => preview ? undefined : subscribeAttentionChanged(againMain), [preview, againMain]);
  useEffect(() => {
    if (!busy) return;
    // From the last answer on, so that a slow one is not given up for the next; the second timer is for one that never came.
    const look = () => { if (!document.hidden) { againMain(); againWork(); } };
    const soon = window.setTimeout(look, STEP), late = window.setInterval(look, 5 * STEP);
    return () => { window.clearTimeout(soon); window.clearInterval(late); };
  }, [busy, data, work.data, againMain, againWork]);
  return { view, sample, main, work, setAsked, again: useCallback(() => { againMain(); againWork(); }, [againMain, againWork]) };
}

/** Shown in the gallery, where nothing is read. */
const SAMPLE_FACE: AgentFace = { shape: "mug", color: "#1f7cf2", eyes: "#202124" };
/** The secretary itself, by the face its person gave it. It moves only while it is on something. */
function Me({ size, busy }: { size: number; busy?: boolean }) {
  const { agent } = useAgent();
  return <span className="sy-me" aria-hidden>{agent && <AgentFaceView face={agent.face} seed={agent.id} size={size} state={busy ? "working" : "idle"} still={!busy} label=""/>}</span>;
}
const SampleMe = ({ size }: { size: number }) => <span className="sy-me" aria-hidden><AgentFaceView face={SAMPLE_FACE} seed="sample" size={size} still label=""/></span>;

/** What the draft says, as a page of it. */
function Page({ item, sample }: { item: Waiting; sample?: Excerpt }) {
  const { data } = useWidgetData<Excerpt>(useCallback(() => item.legible ? readExcerpt(item.id) : Promise.resolve({ lines: [], rows: [] }), [item.id, item.at, item.legible]), { sample });
  const lines = data?.lines ?? [];
  const words = (text: string, fresh?: boolean) => fresh ? <mark>{text}</mark> : text;
  return <a className="sy-page" href={sample ? undefined : item.href} tabIndex={-1} aria-hidden>
    {data?.rows.length ? <table><tbody>{data.rows.map(({ cells, fresh }, row) => <tr key={row} data-fresh={fresh || undefined}>{cells.map((cell, column) => <td key={column}>{cell}</td>)}</tr>)}</tbody></table>
      : <UserText>{lines[0]?.text !== item.name && item.name && <b>{item.name}</b>}{lines.map(({ text, fresh }, index) => index || text !== item.name ? <p key={index}>{words(text, fresh)}</p> : <b key={index}>{text}</b>)}</UserText>}
    {data && !lines.length && !data.rows.length && item.facts.map(fact => <p key={fact}>{fact}</p>)}
  </a>;
}

/** The secretary: what it finished for its person to accept or return, what it is on, and a line to give it more. */
export default function SecretaryWidget(props: WidgetProps) {
  const { size, compact, preview } = props;
  const t = useT();
  const locale = useLocale();
  const { view, sample, main, work, setAsked, again } = useSecretary(props);
  const { busy, run } = useWidgetAction();
  const [front, setFront] = useState<string>();
  const [noting, setNoting] = useState<string>();
  const [draft, setDraft] = useState<{ text: string; turn: number }>({ text: "", turn: 0 });
  const count = view?.waiting.length ?? 0;
  useWidgetReport({ empty: view?.empty, headline: count ? t("copilot.desk.headline", { count }) : undefined });
  if (!view) return <Widget compact={compact}><WidgetWaiting failed={main.failed} retry={main.retry}/></Widget>;

  const { waiting, running, deeds, open, stopped } = view;
  const item = waiting.find(({ id }) => id === front) ?? waiting[0];
  const small = size === "small" || compact;
  const gone = (id: string) => main.change(data => ({ ...data, items: data.items.filter(each => each.id !== id) }));

  async function give(text: string) {
    if (preview) return false;
    const at = Date.now();
    const taken = await run("ask", async () => { setAsked({ text, at }); await wake(text); });
    if (!taken) setAsked(undefined);
    again();
    return taken;
  }
  const take = (each: Waiting) => run("yes" + each.id, async () => { await accept(each.id, t("copilot.pending.conflict")); gone(each.id); again(); }, {
    text: t(each.kind === "wish" ? "copilot.desk.allowed" : "copilot.desk.accepted", { title: each.title }),
    ...(each.kind === "draft" && each.canUndo && { undo: async () => { await goBack([{ change: each.id, kind: "pending_change" }]); again(); } }),
  });
  const drop = (each: Waiting) => run("no" + each.id, async () => { await refuse(each.id); gone(each.id); again(); }, { text: t("copilot.desk.refused", { title: each.title }) });
  async function back(each: Waiting, note: string) {
    if (preview) return false;
    let started = false;
    const task = t("copilot.desk.redo", { name: each.name ?? each.title, note });
    return run("back" + each.id, async () => {
      const at = Date.now();
      started = await sendBack(each.id, note, task);
      setNoting(undefined);
      gone(each.id);
      if (started) setAsked({ text: task, at });
      again();
    }, () => ({ text: t(started ? "copilot.desk.returned" : "copilot.desk.returnedLater", { title: each.title }) }));
  }
  const stop = ({ id, title }: Running) => id && run("stop", async () => { await stopRun(id); setAsked(undefined); again(); }, {
    text: t("copilot.desk.stopped", { title }), undo: async () => { const at = Date.now(); await wake(title); setAsked({ text: title, at }); again(); },
  });
  const undo = (deed: Deed) => run("undo" + deed.id, async () => {
    await goBack(deed.ways);
    again();
  }, { text: t("copilot.desk.undone", { title: deed.text }) });

  const title = (each: Waiting, lines: number, className = "wk-title") => <a className={className} data-lines={lines} href={preview ? undefined : each.href} title={each.title}><UserText>{each.title}</UserText></a>;
  const me = (large: number) => preview ? <SampleMe size={large}/> : <Me size={large} busy={!!running}/>;
  const others = waiting.length > 1 && <Button variant="text" size="sm" className="sy-more" onClick={() => { setNoting(undefined); setFront(waiting[(waiting.indexOf(item) + 1) % waiting.length].id); }}>
    {t("copilot.desk.more", { count: waiting.length - 1 })}<ChevronRight size={18} className="ow-mirror" aria-hidden/></Button>;
  const verdict = (each: Waiting, more?: ReactNode) => {
    if (noting === each.id) return <div className="wk-do sy-note"><QuickField label={t("copilot.desk.change")} action={t("copilot.desk.sendBack")} focus max={2000} cancel={() => setNoting(undefined)} send={text => back(each, text)}/></div>;
    const same = { size: small || size === "medium" ? "sm" : "md", disabled: !!busy } as const;
    const no = each.kind === "wish" ? { label: t("copilot.desk.no"), act: () => void drop(each) } : { label: t("copilot.desk.back"), act: () => setNoting(each.id) };
    return <div className="wk-do">
      {each.review ? <Button {...same} variant="filled" onClick={() => void run("read", () => readInFull(each.id))}>{t("copilot.desk.read")}</Button>
        : <Button {...same} variant="filled" aria-busy={busy === "yes" + each.id} onClick={() => void take(each)}>{t(each.kind === "wish" ? "copilot.desk.yes" : "copilot.desk.accept")}</Button>}
      {compact && size === "small" ? <button type="button" className="sy-round" aria-label={no.label} title={no.label} disabled={!!busy} onClick={no.act}><Pencil size={18} aria-hidden/></button>
        : <Button {...same} variant="tonal" aria-busy={busy === "no" + each.id} onClick={no.act}>{no.label}</Button>}
      {more}
    </div>;
  };
  const field = open && <QuickField key={draft.turn} label={t("copilot.desk.ask")} placeholder={t(running || waiting.length ? "copilot.desk.another" : compact && size === "small" ? "copilot.desk.ask" : "copilot.desk.example")} value={draft.text} focus={draft.turn > 0}
    action={t("copilot.desk.give")} max={4000} send={give}/>;
  /** Starting points that only fill the line: what is sent stays the person's own word. */
  const ideas = open && <p className="sy-ideas">{["week", "replies", "meeting"].map(idea => <button type="button" key={idea} onClick={() => setDraft(({ turn }) => ({ text: t(`copilot.desk.idea.${idea}`), turn: turn + 1 }))}>{t(`copilot.desk.idea.${idea}`)}</button>)}</p>;
  const resume = stopped && <div className="wk-do"><Button size="sm" variant="filled" disabled={!!busy} onClick={() => void run("resume", async () => { await callCapability("copilot.agent.resume"); again(); })}>{t("copilot.desk.resume")}</Button></div>;
  const halt = running?.id && <button type="button" className="sy-stop" disabled={!!busy} onClick={() => void stop(running)}><StopCircle size={18} aria-hidden/>{t("copilot.desk.stop")}</button>;
  // What it finished last, unless that is the very thing it brings beside it.
  const last = deeds.at(-1)?.waits && item ? undefined : deeds.at(-1);
  /** What it is on; with nothing on, what it last did; else that it is free. */
  const doing = (lines: number, soft = true) => running ? <>
    <p className="wk-kicker"><span>{t("copilot.desk.running")}</span>{halt}</p>
    <a className="wk-title" data-lines={lines} href={preview ? undefined : "#/copilot/tasks"}><UserText>{running.title}</UserText></a>
    {soft && <p className="wk-text" data-lines="1" role="status">{running.more ? t("copilot.desk.alsoRunning", { count: running.more }) : running.step ?? t("copilot.desk.starting")}</p>}
  </> : last ? <>
    {last.state === "failed" && <p className="wk-kicker sy-failed"><span>{t("copilot.desk.failed")}</span></p>}
    <a className="wk-title" data-lines={lines} href={preview ? undefined : last.href ?? "#/copilot/tasks"}><UserText>{last.text}</UserText></a>
    {soft && last.asked && last.asked !== last.text && <p className="wk-text" data-lines="1"><UserText>{last.asked}</UserText></p>}
  </> : <>
    <p className="wk-title" data-lines={lines}>{t(stopped ? "copilot.desk.paused" : "copilot.desk.free")}</p>
    {soft && <p className="wk-text" data-lines="2">{t(stopped ? "copilot.desk.pausedText" : "copilot.desk.freeText")}</p>}
  </>;

  if (size === "small") return <Widget compact={compact} className="sy sy-s">
    <div className="sy-lead">{me(compact ? 28 : 40)}{item ? <div className="sy-say">{title(item, 2)}{!compact && item.facts.length > 0 && noting !== item.id && <p className="wk-text" data-lines="1"><Facts of={item.facts}/></p>}</div> : <div className="sy-say">{doing(2, !compact)}</div>}</div>
    {item ? verdict(item, !compact && others) : resume || field && !running && <div className="wk-do sy-note">{field}</div>}
  </Widget>;

  if (size === "medium") return <Widget compact={compact} className="sy sy-m">
    {compact ? <><div className="sy-lead">{me(28)}<div className="sy-say">{item ? title(item, 1) : doing(2)}</div></div>{item && verdict(item, others)}{resume || field}</> : <>
      <div className="sy-side"><div className="sy-lead">{me(40)}<div className="sy-say">{doing(2)}</div></div>{resume || <div className="wk-do sy-note">{field}</div>}</div>
      {item ? <section className="sy-side" aria-label={item.title}>{title(item, 2)}{item.facts.length > 0 && noting !== item.id && <p className="wk-text" data-lines="1"><Facts of={item.facts}/></p>}{verdict(item, others)}</section>
        : !running && ideas && <div className="sy-side sy-middle">{ideas}</div>}
    </>}
  </Widget>;

  const shown = deeds.slice(-Math.max(1, (compact && item ? 3 : 4) - (running ? 1 : 0)));
  const list = (shown.length > 0 || running) && <ol className="sy-day" data-few={shown.length + (running ? 1 : 0) < 3 || undefined}>
    {shown.map(deed => <li key={deed.id} data-undone={deed.undone || undefined}>
      <time dateTime={new Date(deed.at).toISOString()}>{displayDate(deed.at, locale, { hour: "numeric", minute: "2-digit" })}</time>
      <div><a className="wk-head" data-lines="1" href={preview ? undefined : deed.href ?? "#/copilot/tasks"} title={deed.text}><UserText>{deed.text}</UserText></a>
        <span className="wk-note">{deed.undone ? t("copilot.desk.wasUndone") : deed.waits ? <em>{t(deed.waits === "wish" ? "copilot.desk.asks" : "copilot.desk.brought")}</em> : deed.state === "failed" ? t("copilot.desk.failed") : <UserText>{deed.asked ?? ""}</UserText>}</span></div>
      {deed.ways.length > 0 && <button type="button" className="sy-undo" disabled={!!busy} aria-label={t("copilot.desk.undoThis", { title: deed.text })} onClick={() => preview || void undo(deed)}><Undo2 size={18} aria-hidden/><span>{t("copilot.desk.undo")}</span></button>}
    </li>)}
    {running && <li data-now>
      <time>{t("copilot.desk.now")}</time>
      <div><a className="wk-head" data-lines="1" href={preview ? undefined : "#/copilot/tasks"}><UserText>{running.title}</UserText></a><span className="wk-note" role="status">{running.step ?? t("copilot.desk.starting")}</span></div>{halt}
    </li>}
  </ol>;
  const side = item ? <section className="sy-give" aria-label={item.title}>
    {!compact && item.legible && <Page key={item.id} item={item} sample={sample?.excerpt}/>}
    {title(item, item.legible ? 1 : 3)}
    {item.facts.length > 0 && noting !== item.id && <p className="wk-text" data-lines="1"><Facts of={item.facts}/></p>}
    {verdict(item, others)}
  </section> : null;
  return <Widget compact={compact} className="sy sy-l" data-alone={!side || undefined}>
    <div className="sy-today">
      <header className="sy-lead">{me(compact ? 28 : 40)}
        <div className="sy-say"><p className="wk-title">{deeds.length ? t("copilot.desk.today", { count: deeds.length }) : t(stopped ? "copilot.desk.paused" : "copilot.desk.free")}</p>
          <p className="wk-text" data-lines="2">{waiting.length ? t("copilot.desk.toCheck", { count: waiting.length }) : t(stopped ? "copilot.desk.pausedText" : deeds.length ? "copilot.desk.nothingWaits" : "copilot.desk.freeText")}</p></div>
      </header>
      {compact && side}
      {list}
      {!item && ideas}
      {resume || field && <div className="sy-foot">{field}</div>}
    </div>
    {!compact && side}
  </Widget>;
}

const Facts = ({ of }: { of: string[] }) => <>{of.map((fact, index) => <span key={fact}>{index > 0 && " · "}{fact}</span>)}</>;
