import type { WidgetDeclaration, WidgetSize } from "@open-workspace/core/desk";
import { Component, createContext, useCallback, useContext, useEffect, useMemo, useRef, useState, type ReactNode } from "react";
import { apps, messagesOf } from "./apps";
import { CapabilityRefusal } from "./capabilities";
import { translateText, useT, type Locale } from "./i18n";
import { useLiveEvents } from "./live";
import { Button } from "./ui/Button";
import { LoadingBar } from "./ui/LoadingBar";
import "./desk.css";

/*
 * What the widgets of the Workbench desk are built from (decision 0141). A module declares its widgets on the server
 * and draws them here, through `AppManifest.widgets`; the desk owns the frame around each: its place, size, surface,
 * menu and handles. A widget reads its own data as its person and shows its own waiting, empty and failed states.
 */

export const widgetSource = (id: string) => apps().find(app => app.widgets?.[id]);

/** A widget's name or description: English from its declaration, translated in its app's messages. */
export function widgetText({ id, label, description }: WidgetDeclaration, field: "label" | "description", locale: Locale) {
  const app = widgetSource(id);
  const name = id.slice(id.indexOf(".") + 1);
  return translateText(`${app ? messagesOf(app) : id.split(".")[0]}.widget.${name}.${field}`, field === "label" ? label : description, locale);
}

/** The time, on the minute: what a widget says about now stays true while the page is left open. */
export function useMinute() {
  const [now, setNow] = useState(Date.now);
  useEffect(() => {
    const next = window.setTimeout(() => setNow(Date.now()), 60000 - Date.now() % 60000 + 20);
    const shown = () => { if (!document.hidden) setNow(Date.now()); };
    document.addEventListener("visibilitychange", shown);
    return () => { window.clearTimeout(next); document.removeEventListener("visibilitychange", shown); };
  }, [now]);
  return now;
}

/** What a widget tells the desk around it. */
export interface WidgetReport {
  /** Nothing to show, and nothing to do here either: the next widget takes the place, except while the desk is arranged. */
  empty?: boolean;
  /** One short sentence for the top of the page. The first widget that has one says it. */
  headline?: string;
}
export interface WidgetNote { text: string; undo?: () => Promise<unknown> }
export interface WidgetHost {
  /** Says at the foot of the page what was done, with a way back where there is one. */
  say(note: WidgetNote): void;
  report(report: WidgetReport): void;
}
const nobody: WidgetHost = { say() {}, report() {} };
export const WidgetHostContext = createContext<WidgetHost>(nobody);

export function useWidgetReport({ empty, headline }: WidgetReport) {
  const host = useContext(WidgetHostContext);
  useEffect(() => host.report({ empty, headline }), [host, empty, headline]);
}

/**
 * Does something in place. While it runs, `busy` names it and nothing else starts; when it fails, the desk says so and
 * the widget stays as it was. Answers whether it was done.
 */
export function useWidgetAction() {
  const t = useT();
  const { say } = useContext(WidgetHostContext);
  const [busy, setBusy] = useState<string>();
  const running = useRef(false);
  const run = useCallback(async (name: string, work: () => Promise<unknown>, done?: WidgetNote | (() => WidgetNote)) => {
    if (running.current) return false;
    running.current = true;
    setBusy(name);
    try {
      await work();
      if (done) say(typeof done === "function" ? done() : done);
      return true;
    } catch (error) {
      say({ text: error instanceof CapabilityRefusal && error.message ? error.message : t("workspace.widget.undone") });
      return false;
    } finally {
      running.current = false;
      setBusy(undefined);
    }
  }, [say, t]);
  return useMemo(() => ({ busy, run }), [busy, run]);
}

const none: readonly string[] = [];
const OLD = 120000;
/** A desk asks for at most this many first answers at once, so that a full one does not hold up the page around it. */
const AT_ONCE = 4;
let asking = 0;
const line: (() => void)[] = [];
async function inTurn<T>(work: () => Promise<T>, signal: AbortSignal): Promise<T> {
  if (asking >= AT_ONCE) await new Promise<void>(go => line.push(go));
  else asking++;
  try {
    signal.throwIfAborted();
    return await work();
  } finally {
    const next = line.shift();
    if (next) next(); else asking--;
  }
}

/**
 * What a widget shows, read again when `load` changes, when one of the events comes, and when the person returns to a
 * page left for two minutes. The last answer stays while a newer one is on its way, and when it does not come.
 * With `sample`, as in the dialog for adding, nothing is asked.
 */
export function useWidgetData<T>(load: (signal: AbortSignal) => Promise<T>, { events = none, sample }: { events?: readonly string[]; sample?: T } = {}) {
  const [state, setState] = useState<{ data?: T; failed?: boolean }>({});
  const [turn, setTurn] = useState(0);
  const read = useRef(0);
  const known = useRef(false);
  const again = useCallback(() => setTurn(value => value + 1), []);
  /** Shows at once what an action will have done; the next answer replaces it. */
  const change = useCallback((next: (data: T) => T) => setState(current => current.data === undefined ? current : { data: next(current.data) }), []);
  const still = sample !== undefined;
  useEffect(() => {
    if (still) return;
    const controller = new AbortController();
    read.current = Date.now();
    const answer = known.current ? load(controller.signal) : inTurn(() => load(controller.signal), controller.signal);
    answer.then(data => {
      known.current = true;
      if (!controller.signal.aborted) setState({ data });
    }, () => {
      if (!controller.signal.aborted) setState(current => ({ ...current, failed: true }));
    });
    return () => controller.abort();
  }, [load, turn, still]);
  const soon = useRef<number>(undefined);
  useLiveEvents(still ? none : events, () => {
    window.clearTimeout(soon.current);
    soon.current = window.setTimeout(again, 200);
  }, again);
  useEffect(() => {
    const shown = () => { if (!document.hidden && Date.now() - read.current >= OLD) again(); };
    if (!still) document.addEventListener("visibilitychange", shown);
    return () => { window.clearTimeout(soon.current); document.removeEventListener("visibilitychange", shown); };
  }, [again, still]);
  return {
    data: still ? sample : state.data,
    failed: !still && state.data === undefined && !!state.failed,
    retry: () => { setState({}); again(); },
    again, change,
  };
}

/** In place of a widget's drawing while its first answer is on its way, or when it did not come. */
export function WidgetWaiting({ failed, retry }: { failed: boolean; retry(): void }) {
  const t = useT();
  if (!failed) return <LoadingBar/>;
  return <div className="ow-widget-problem" role="status">
    <p>{t("workspace.widget.failed")}</p>
    <Button size="sm" onClick={retry}>{t("workspace.tryAgain")}</Button>
  </div>;
}

/** Keeps a widget that breaks from taking the desk with it. */
export class WidgetBoundary extends Component<{ size: WidgetSize; children: ReactNode }, { broken: boolean }> {
  state = { broken: false };
  static getDerivedStateFromError() { return { broken: true }; }
  componentDidUpdate(previous: { size: WidgetSize }) {
    if (this.state.broken && previous.size !== this.props.size) this.setState({ broken: false });
  }
  render() {
    return this.state.broken ? <WidgetWaiting failed retry={() => this.setState({ broken: false })}/> : this.props.children;
  }
}
