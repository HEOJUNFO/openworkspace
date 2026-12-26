import { attentionDefaultText, attentionSource, attentionText, notifyAttentionChanged, openAttentionDetail, subscribeAttentionChanged } from "@open-workspace/client-core/attention";
import type { WidgetProps } from "@open-workspace/client-core/apps";
import { useMinute, useWidgetAction, useWidgetData, useWidgetReport, WidgetWaiting } from "@open-workspace/client-core/desk";
import { useLocale, useT } from "@open-workspace/client-core/i18n";
import { displayInputNumber, displayMoney, displayNumber } from "@open-workspace/client-core/localization";
import { displayDate } from "@open-workspace/client-core/model";
import { PersonChip } from "@open-workspace/client-core/people/PersonCard";
import { UserText } from "@open-workspace/client-core/text";
import { Button } from "@open-workspace/client-core/ui/Button";
import { Check, ChevronRight, Clock3 } from "@open-workspace/client-core/ui/icons";
import { Menu } from "@open-workspace/client-core/ui/Menu";
import { Figure, QuickField, Widget, WidgetEmpty } from "@open-workspace/client-core/widget-kit";
import { ATTENTION_LIVE_EVENTS, type AttentionAction, type AttentionFigure, type AttentionItemView } from "@open-workspace/core/attention";
import { readAmount } from "@open-workspace/core/pending-changes";
import { useCallback, useEffect, useMemo, useRef, useState, type CSSProperties, type KeyboardEvent, type ReactNode } from "react";
import { actAttention, listAttention, refresh, snoozeAttention, undoAttention } from "./data";
import { useFresh, useHold } from "./desk-order";
import "./decisions-widget.css";

const HOUR = 3600000;

/** One decision, in the words the widget shows. */
interface Ask {
  id: string;
  question: string;
  text: string;
  source: string;
  figure?: AttentionFigure;
  by?: { id: string; name: string; picture?: string };
  due?: number;
  actions: AttentionAction[];
  /** What was asked has to be read in full before it can be accepted (K.4). */
  review: boolean;
}

/**
 * An app that sends its own notice about a request also has one from the workspace's requests, for the phone. They are
 * one decision, and the app's own says more: the figure, the reason and its words for the buttons.
 */
const once = (items: AttentionItemView[]) => items.filter(item => !(item.facts?.capability && item.resource?.type === "workspace.request"
  && items.some(other => other !== item && other.actor?.id === item.actor?.id && other.actions.some(({ capability }) => capability === item.facts!.capability)
    && item.effect?.affected?.some(name => other.title.includes(name)))));

/** What an answer cannot wait for comes first. */
const urgent = (now: number) => (a: Ask, b: Ask) => Math.floor(((a.due ?? Infinity) - now) / (24 * HOUR)) - Math.floor(((b.due ?? Infinity) - now) / (24 * HOUR))

const example = (id: string, words: Pick<Ask, "question" | "text" | "source" | "figure" | "by">, yes: string, no: string): Ask => ({
  id, ...words, review: false,
  actions: [[yes, true], [no, false]].map(([label, primary], index) => ({ id: String(index), label: String(label), capability: "", fingerprint: "", primary: !!primary })),
});

function useAsks(preview?: true) {
  const t = useT();
  const load = useCallback(async () => {
    const { items } = await listAttention({ status: "todo", limit: 40 });
    // A reminder of one's own to-do waits for work, not for a decision: Tasks shows it, with its date.
    return items.filter(({ decision, state, actions, resource }) => decision && state !== "snoozed" && actions.length > 0 && resource?.type !== "todos.item");
  }, []);
  const sample = useMemo<Ask[] | undefined>(() => preview && [
    example("a", { question: t("notifications.desk.sample.quote"), text: t("notifications.desk.sample.quoteText"), source: t("notifications.desk.sample.sales"),
      figure: { value: displayNumber(186000), label: t("notifications.desk.sample.quoteLabel") } }, t("notifications.desk.sample.send"), t("notifications.desk.sample.hold")),
    example("b", { question: t("notifications.desk.sample.budget"), text: t("notifications.desk.sample.budgetText"), source: t("notifications.desk.sample.finance"),
      figure: { value: displayMoney(48000, "USD", { maximumFractionDigits: 0 }), label: t("notifications.desk.sample.budgetLabel") } }, t("workspace.attention.defaultText.approve"), t("workspace.attention.defaultText.decline")),
    example("c", { question: t("notifications.desk.sample.home"), text: t("notifications.desk.sample.homeText"), source: t("notifications.desk.sample.design"),
      by: { id: "sample-home", name: t("notifications.desk.sample.person") } }, t("notifications.desk.sample.use"), t("notifications.desk.sample.change")),
    example("d", { question: t("notifications.desk.sample.move"), text: t("notifications.desk.sample.moveText"), source: t("notifications.desk.sample.calendar"),
      figure: { value: "14:00", label: t("notifications.desk.sample.moveLabel") } }, t("notifications.desk.sample.agree"), t("notifications.desk.sample.keep")),
  ], [preview, t]);
  const read = useWidgetData<AttentionItemView[]>(load, { events: ATTENTION_LIVE_EVENTS, sample: preview && [] });
  const { again } = read;
  useEffect(() => preview ? undefined : subscribeAttentionChanged(again), [preview, again]);
  const asks = useMemo(() => sample ?? (read.data && once(read.data).map((item): Ask => {
    const source = attentionSource(t, item);
    const figure = item.effect?.figure ?? (item.facts?.amounts?.length ? { value: readAmount(item.facts.amounts[0], displayInputNumber), label: source } : undefined);
    const told = item.effect?.because ?? item.body ?? item.account ?? item.effect?.summary;
    return {
      id: item.id, source, figure, actions: item.actions, due: item.deadlineAt,
      question: item.effect?.question ?? attentionText(t, item, item.title),
      text: told ? attentionText(t, item, told) : "",
      by: item.personalAgent ? undefined : item.actor,
      review: item.requiresDetailReview && !item.openedAt,
    };
  }).sort(urgent(Date.now()))), [sample, read.data, t]);
  return { ...read, asks };
}

/** What waits for this person's decision, one at a time or side by side, decided where it stands. */
export default function DecisionsWidget({ size, columns, compact, preview }: WidgetProps) {
  const t = useT();
  const locale = useLocale();
  const now = useMinute();
  const { asks: found, failed, retry, change } = useAsks(preview);
  const { shown: asks, hold } = useHold(found);
  const { busy, run } = useWidgetAction();
  const [front, setFront] = useState<string>();
  const [noting, setNoting] = useState<{ ask: string; action: AttentionAction }>();
  // The last one was just decided here: say so for a moment before the place is given up.
  const [thanks, setThanks] = useState(false);
  const timer = useRef<number>(undefined);
  useEffect(() => () => window.clearTimeout(timer.current), []);
  const count = asks?.length;
  const many = size === "xlarge" && !!count && count > 1;
  const at = asks ? Math.max(0, asks.findIndex(({ id }) => id === front)) : 0;
  const { fresh, known } = useFresh(many ? asks!.slice(0, 4).map(({ id }) => id).join() : asks?.[at]?.id ?? "");
  useWidgetReport({ empty: count === 0 && !thanks, headline: count ? t("notifications.desk.waiting", { count }) : undefined });
  if (!asks) return <Widget compact={compact}><WidgetWaiting failed={failed} retry={retry}/></Widget>;

  async function decide(ask: Ask, action: AttentionAction, note?: string) {
    let undo: (() => Promise<unknown>) | undefined;
    return run(ask.id + action.id, async () => {
      const { item } = await actAttention({ id: ask.id, actionId: action.id, via: "app", ...(note && { note }) });
      undo = undoAttention(item, action);
      setNoting(undefined);
      setThanks(true);
      window.clearTimeout(timer.current);
      timer.current = window.setTimeout(() => setThanks(false), 2600);
      change(items => items.filter(({ id }) => id !== ask.id));
      notifyAttentionChanged();
      void refresh();
    }, () => ({ text: t("notifications.desk.decided", { action: attentionDefaultText(t, action.label), title: ask.question }), undo }));
  }
  const turnTo = ({ id }: Ask) => { setFront(id); known(id); };
  function later(ask: Ask, until: number) {
    void run(ask.id + "later", async () => {
      await snoozeAttention(ask.id, until);
      change(items => items.filter(({ id }) => id !== ask.id));
      notifyAttentionChanged();
    }, { text: t("notifications.desk.snoozed", { when: displayDate(until, locale, { weekday: "short", hour: "numeric", minute: "2-digit" }) }) });
  }

  const due = ({ due: at }: Ask) => at === undefined ? "" : at < now ? t("notifications.desk.overdue")
    : t("notifications.desk.due", { when: displayDate(at, locale, at - now < 20 * HOUR ? { hour: "numeric", minute: "2-digit" } : { month: "short", day: "numeric" }) });
  const buttons = (ask: Ask, small: boolean, extra?: ReactNode) => {
    if (noting?.ask === ask.id) return <div className="wk-do"><QuickField label={t("notifications.desk.note", { action: attentionDefaultText(t, noting.action.label) })}
      action={attentionDefaultText(t, noting.action.label)} icon={Check} focus max={2000} cancel={() => setNoting(undefined)} send={text => decide(ask, noting.action, text)}/></div>;
    const first = ask.actions.find(({ primary }) => primary) ?? ask.actions[0];
    const second = ask.actions.find(action => action !== first);
    const act = (action: AttentionAction) => action.requiresNote ? setNoting({ ask: ask.id, action }) : void decide(ask, action);
    return <div className="wk-do">
      {ask.review ? <Button variant="filled" size={small ? "sm" : "md"} onClick={() => openAttentionDetail(ask.id)}>{t("notifications.desk.read")}</Button>
        : <Button variant="filled" size={small ? "sm" : "md"} disabled={!!busy || fresh} aria-busy={busy === ask.id + first.id} onClick={() => act(first)}>{attentionDefaultText(t, first.label)}</Button>}
      {second && !(compact && size === "small") && <Button variant="tonal" size={small ? "sm" : "md"} disabled={!!busy || fresh} aria-busy={busy === ask.id + second.id} onClick={() => act(second)}>{attentionDefaultText(t, second.label)}</Button>}
      {extra}
    </div>;
  };
  const title = (ask: Ask, lines: number, className = "wk-title") =>
    <button type="button" className={"nd-title " + className} data-lines={lines} onClick={() => openAttentionDetail(ask.id)} title={t("notifications.desk.open")}><UserText>{ask.question}</UserText></button>;
  const said = (ask: Ask, lines: number) => ask.text ? <p className="wk-text" data-lines={lines}><UserText>{ask.text}</UserText></p> : null;
  /** Who asks and until when: the two things to know before reading on. */
  const by = (ask: Ask, face = 24) => {
    const when = due(ask);
    return <p className="nd-by">{ask.by && face > 0 && <PersonChip {...ask.by} size={face} avatarOnly/>}<span className="nd-line">{ask.by ? <UserText>{ask.by.name}</UserText> : ask.source}{when && <span>{" · "}{when}</span>}</span></p>;
  };

  const frame = {
    ...hold, compact,
    // Enter held down presses a button again and again.
    onKeyDown: (event: KeyboardEvent) => { if (event.repeat && event.target instanceof HTMLButtonElement) event.preventDefault(); },
  };
  if (!asks.length) return <Widget {...frame} className="nd">
    {size === "icon" ? <span className="nd-done"><Check size={24} aria-label={t("notifications.desk.none")}/></span>
      : <WidgetEmpty title={t("notifications.desk.none")} text={size === "small" && compact ? undefined : t("notifications.desk.noneText")}/>}
  </Widget>;
  const ask = asks[at];
  const rest = asks.filter(entry => entry !== ask);
  const next = rest.length > 0 && <Button variant="text" size={compact ? "sm" : "md"} className="nd-next" onClick={() => turnTo(asks[(at + 1) % asks.length])}>
    {t("notifications.desk.more", { count: rest.length })}<ChevronRight size={18} aria-hidden/></Button>;

  if (size === "icon") return <Widget surface="solid" compact={compact}>
    <button type="button" className="nd-icon" aria-label={t("notifications.desk.waiting", { count: asks.length })} onClick={() => openAttentionDetail(ask.id)}>
      <Figure>{displayNumber(asks.length)}</Figure><span>{t("notifications.desk.short")}</span>
    </button>
  </Widget>;
  if (size === "small") return <Widget {...frame} className="nd">
    {ask.figure ? <><p className="wk-note nd-line">{ask.figure.label}</p><Figure>{ask.figure.value}</Figure>{title(ask, compact ? 2 : 1, "wk-head")}</>
      : <>{by(ask, compact ? 0 : 24)}{title(ask, compact ? 3 : 2)}</>}
    {buttons(ask, true)}
  </Widget>;
  // On one side what it is about, a figure where there is one and else the person who asks; on the other the question and its answers.
  if (size === "medium") return <Widget {...frame} className="nd nd-hero">
    {ask.figure ? <div className="nd-big"><p className="wk-note nd-line">{ask.figure.label}</p><Figure>{ask.figure.value}</Figure>{!compact && by(ask, 24)}</div>
      : ask.by && !compact && <div className="nd-who"><PersonChip {...ask.by} size={72} avatarOnly/>{by(ask, 0)}</div>}
    <div className="nd-say">
      {!compact && !ask.figure && !ask.by && by(ask, 0)}
      {title(ask, compact && ask.figure ? 1 : 2)}
      {!(compact && ask.figure) && said(ask, compact ? 1 : 2)}
      {buttons(ask, compact, next)}
    </div>
  </Widget>;
  if (many) return <Widget {...frame} className="nd">
    <div className="nd-lanes" style={{ "--lanes": columns === 4 ? 2 : Math.min(4, asks.length) } as CSSProperties}>
      {asks.slice(0, 4).map(each => <section key={each.id} aria-label={each.question}>
        <p className="wk-note nd-line">{each.figure?.label ?? each.source}</p>
        {each.figure ? <Figure>{each.figure.value}</Figure> : each.by && <span className="nd-face"><PersonChip {...each.by} size={compact ? 34 : 48} avatarOnly/></span>}
        {title(each, compact ? 2 : 3)}
        {!compact && said(each, 4)}
        <div className="nd-foot">{by(each, each.figure ? 24 : 0)}{buttons(each, true)}</div>
      </section>)}
    </div>
  </Widget>;
  return <Widget {...frame} className="nd nd-full">
    <div className="nd-top">
      {ask.figure ? <><p className="wk-note nd-line">{ask.figure.label}</p><Figure>{ask.figure.value}</Figure></>
        : ask.by && !compact && <span className="nd-face"><PersonChip {...ask.by} size={72} avatarOnly/></span>}
      {by(ask, ask.figure || compact ? 24 : 0)}
      {title(ask, 2)}
      {said(ask, compact ? 2 : 3)}
      {buttons(ask, compact, !preview && <Menu align="start" triggerLabel={t("notifications.attention.later")} triggerClassName="nd-later" trigger={<Clock3 size={20} aria-hidden/>} entries={[
        { id: "hour", label: t("notifications.desk.inHour"), onSelect: () => later(ask, Date.now() + HOUR) },
        { id: "day", label: t("notifications.desk.inDay"), onSelect: () => later(ask, Date.now() + 24 * HOUR) },
      ]}/>)}
    </div>
    {rest.length > 0 && <ul className="nd-rest">{rest.slice(0, compact ? 2 : 3).map(each => <li key={each.id}>
      <button type="button" onClick={() => turnTo(each)} aria-label={t("notifications.desk.first", { title: each.question })}>
        <b>{each.figure?.value ?? each.source}</b><span><UserText>{each.question}</UserText></span>
      </button>
    </li>)}</ul>}
  </Widget>;
}
