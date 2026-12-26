import { useSession } from "@open-workspace/client-core/account";
import { widgetSource, widgetText, WidgetHostContext, type WidgetHost, type WidgetReport } from "@open-workspace/client-core/desk";
import { translateText, useLocale, useT } from "@open-workspace/client-core/i18n";
import { displayDate } from "@open-workspace/client-core/model";
import { Button } from "@open-workspace/client-core/ui/Button";
import { ArrowDown, ArrowUp, Check, Ellipsis, LayoutGrid, LayoutTemplate, Pencil, Plus, X } from "@open-workspace/client-core/ui/icons";
import { LoadingBar } from "@open-workspace/client-core/ui/LoadingBar";
import { Menu, type MenuEntry } from "@open-workspace/client-core/ui/Menu";
import { Snackbar } from "@open-workspace/client-core/ui/Snackbar";
import type { Desk as DeskState, DeskTemplate, DeskWidget, WidgetDeclaration, WidgetSize } from "@open-workspace/core/desk";
import { useCallback, useEffect, useLayoutEffect, useMemo, useRef, useState, type CSSProperties, type KeyboardEvent, type RefObject } from "react";
import { ManagementEntry, useWaitingForMe } from "../Entry";
import { areaOffered } from "../offered";
import { AddWidget } from "./AddWidget";
import { Backdrop, builtIn, Glass, useGlass } from "./Backdrop";
import { moved, place, resized, withHidden } from "./layout";
import { Looks, same } from "./Looks";
import { dropPicture } from "./own-store";
import { appColor, Shape, spanStyle, WidgetBody } from "./Tile";
import { useDesk, type DeskLook } from "./useDesk";
import { useDrag, type Grid } from "./useDrag";
import { useOwn } from "./useOwn";
import "./desk.css";

/** Six columns, four where the page is narrow, and on a phone smaller square cells. */
function useGrid(board: RefObject<HTMLElement | null>): Grid & { compact: boolean } | undefined {
  const [width, setWidth] = useState(0);
  useLayoutEffect(() => {
    const element = board.current!;
    const measure = () => setWidth(element.clientWidth);
    measure();
    const observer = new ResizeObserver(measure);
    observer.observe(element);
    return () => observer.disconnect();
  }, [board]);
  return useMemo(() => {
    if (!width) return undefined;
    const columns = width >= 940 ? 6 : 4;
    const compact = width < 560;
    const gap = compact ? 10 : 14;
    const cell = (width - gap * (columns - 1)) / columns;
    return { columns, compact, gap, cell, row: compact ? cell : 92 };
  }, [width]);
}

export default function Desk({ requests, groups }: { requests: boolean; groups: boolean }) {
  const t = useT();
  const session = useSession();
  const waiting = useWaitingForMe(requests, groups);
  const locale = useLocale();
  const [editing, setEditing] = useState(false);
  const [adding, setAdding] = useState(false);
  const [looking, setLooking] = useState(false);
  /** `back`: undoing puts back the whole desk as it was before. */
  const [note, setNote] = useState<{ text: string; undo?: () => void; back?: boolean }>();
  const [spoken, setSpoken] = useState("");
  const board = useRef<HTMLDivElement>(null);
  const editButton = useRef<HTMLButtonElement>(null);
  const focusNext = useRef<string>(undefined);
  const { desk, set, reset, hold, retry } = useDesk(news => setNote(now => news !== "followed" ? { text: t(news === "changed" ? "workbench.desk.changed" : "workbench.desk.unsaved") }
    // Going back would also take away what was changed elsewhere since.
    : now?.back ? { text: now.text } : now));
  const grid = useGrid(board);

  /* What the widgets say about themselves: that they have nothing to show, or the line for the top of the page. */
  const [reports, setReports] = useState<ReadonlyMap<string, WidgetReport>>(new Map());
  const hosts = useRef(new Map<string, WidgetHost>());
  const hostOf = useCallback((id: string) => {
    let host = hosts.current.get(id);
    if (!host) {
      hosts.current.set(id, host = {
        say: ({ text, undo }) => setNote({
          text, undo: undo && (() => void undo().catch(() => setNote({ text: t("workspace.widget.undone") }))),
        }),
        report: next => setReports(now => {
          const before = now.get(id);
          return before?.empty === next.empty && before?.headline === next.headline ? now : new Map(now).set(id, next);
        }),
      });
    }
    return host;
  }, [t]);

  const known = useMemo(() => new Map((desk?.available ?? []).filter(({ id }) => { const app = widgetSource(id); return app && areaOffered(session, app.id); }).map(widget => [widget.id, widget])), [desk?.available, session]);
  const isShown = (id: string) => known.has(id);
  const shown = useMemo(() => (desk?.widgets ?? []).filter(({ widget }) => known.has(widget)), [desk?.widgets, known]);
  const name = (id: string) => widgetText(known.get(id)!, "label", locale);
  // An older offer to undo would take this change back too, so it goes.
  const change = (widgets: DeskWidget[]) => { setNote(undefined); set({ ...desk!, widgets: withHidden(desk!.widgets, widgets, isShown) }); };

  const { held, start } = useDrag({ board, editing, grid, widgets: shown, hold, drop: change, sizesOf: id => known.get(id)!.sizes });
  const current = held?.widgets ?? shown;
  const plus = { widget: "+", size: "small" as const };
  const columns = grid?.columns ?? 6;
  const resting = editing ? [...current, plus] : current.filter(({ widget }) => !reports.get(widget)?.empty);
  const { places, rows } = place(resting, columns);
  const headline = shown.map(({ widget }) => reports.get(widget)?.headline).find(Boolean);

  useEffect(() => {
    if (!note) return;
    const timer = window.setTimeout(() => setNote(undefined), note.undo ? 9000 : 6000);
    return () => window.clearTimeout(timer);
  }, [note]);
  useEffect(() => {
    const id = focusNext.current;
    if (id === undefined) return;
    focusNext.current = undefined;
    (board.current?.querySelector<HTMLElement>(`[data-widget="${id}"]`) ?? editButton.current)?.focus();
  });

  const backTo = (before: DeskState) => () => {
    set(before);
    editButton.current?.focus();
  };
  function moveTo(id: string, index: number) {
    if (index < 0 || index >= shown.length) return;
    change(moved(shown, id, index));
    setSpoken(t("workbench.desk.moved", { widget: name(id), position: index + 1, count: shown.length }));
  }
  function size(id: string, next: WidgetSize) {
    change(resized(shown, id, next));
    setSpoken(t("workbench.desk.sized", { widget: name(id), size: t(`workbench.desk.size.${next}`) }));
  }
  function remove(id: string) {
    const index = shown.findIndex(({ widget }) => widget === id);
    const before = desk!;
    change(shown.filter(({ widget }) => widget !== id));
    focusNext.current = editing ? (shown[index + 1] ?? shown[index - 1])?.widget ?? "" : "";
    setNote({ text: t("workbench.desk.removed", { widget: name(id) }), undo: backTo(before), back: true });
  }
  /**
   * A template takes the place of the whole arrangement; the first, on the quiet backdrop, is what everyone starts with. A desk that only looks like it
   * now may be without a widget the person removed, which its template leaves out while the app is off.
   */
  function look({ template, backdrop, picture, pictureVersion, glass }: Omit<DeskLook, "widgets"> & { template?: DeskTemplate }) {
    const before = desk!;
    const widgets = template?.widgets ?? before.widgets;
    if (template && same(widgets, before.templates[0]?.widgets ?? []) && backdrop === "calm" && !picture && glass) reset();
    else set({ widgets, backdrop, picture, pictureVersion, glass });
    setLooking(false);
    setEditing(false);
    setNote({ text: t(template ? "workbench.desk.taken" : "workbench.desk.painted", { template: template ? translateText(`workbench.template.${template.id}.label`, template.label, locale) : "" }), undo: backTo(before), back: true });
  }
  function keys(event: KeyboardEvent, { widget, size: now }: DeskWidget) {
    if (!editing || event.target !== event.currentTarget || event.metaKey || event.ctrlKey || event.altKey) return;
    const index = shown.findIndex(entry => entry.widget === widget);
    const ahead = getComputedStyle(event.currentTarget).direction === "rtl" ? "ArrowLeft" : "ArrowRight";
    const back = ahead === "ArrowLeft" ? "ArrowRight" : "ArrowLeft";
    const { sizes } = known.get(widget)!;
    const step = (by: number) => { const next = sizes[sizes.indexOf(now) + by]; if (next) size(widget, next); };
    if (event.key === ahead || event.key === "ArrowDown") moveTo(widget, index + 1);
    else if (event.key === back || event.key === "ArrowUp") moveTo(widget, index - 1);
    else if (event.key === "+" || event.key === "=") step(1);
    else if (event.key === "-") step(-1);
    else if (event.key === "Delete" || event.key === "Backspace") remove(widget);
    else return;
    event.preventDefault();
  }
  function entries({ widget, size: now }: DeskWidget, declaration: WidgetDeclaration): MenuEntry[] {
    const index = shown.findIndex(entry => entry.widget === widget);
    return [
      ...declaration.sizes.map(each => ({
        id: each, checked: each === now, onSelect: () => size(widget, each),
        label: <span className="wd-size"><Shape size={each} columns={columns}/>{t(`workbench.desk.size.${each}`)}</span>,
      })),
      { id: "sizes", separator: true as const },
      { id: "earlier", label: t("workbench.desk.earlier"), icon: ArrowUp, disabled: index === 0, onSelect: () => moveTo(widget, index - 1) },
      { id: "later", label: t("workbench.desk.later"), icon: ArrowDown, disabled: index === shown.length - 1, onSelect: () => moveTo(widget, index + 1) },
      { id: "order", separator: true as const },
      ...(editing ? [] : [{ id: "edit", label: t("workbench.desk.edit"), icon: Pencil, onSelect: () => setEditing(true) }]),
      { id: "remove", label: t("workbench.desk.remove"), icon: X, danger: true, onSelect: () => remove(widget) },
    ];
  }

  const mine = desk?.backdrop === "own";
  const own = useOwn(mine ? desk.picture : undefined, desk?.pictureVersion, true);
  const scene = mine ? own.scene : desk ? builtIn(desk.backdrop) : undefined;
  const painted = scene ? "" : undefined;
  const frosted = !!scene && desk!.glass;
  // The device keeps no picture the desk has given up or the person may not see any more.
  const given = !!desk && desk.pictureVersion === undefined;
  useEffect(() => { if (given) void dropPicture(); }, [given]);
  useGlass(board, frosted);
  return <main className="wd" data-picture={painted} data-own={mine || undefined} style={scene?.style} aria-label={t("workbench.desk.title")} onKeyDown={event => {
    if (event.key === "Escape" && editing && !event.defaultPrevented && event.currentTarget.contains(event.target as Node)) {
      setEditing(false);
      editButton.current?.focus();
    }
  }}>
    <Backdrop scene={scene}/>
    <header className="wd-head">
      <h1>{t("workbench.desk.title")}</h1>
      <time>{displayDate(Date.now(), locale, { month: "long", day: "numeric", weekday: "long" })}</time>
      {!editing && headline && <p className="wd-now">{headline}</p>}
      <div className="wd-actions">
        {!editing && <ManagementEntry waiting={waiting}/>}
        {desk && editing && <>
          <Button icon={LayoutTemplate} variant="tonal" onClick={() => setLooking(true)}>{t("workbench.desk.looks")}</Button>
          <Button icon={Plus} variant="tonal" className="wd-add" onClick={() => setAdding(true)}>{t("workbench.desk.add")}</Button>
        </>}
        {desk && <Button ref={editButton} icon={editing ? Check : LayoutGrid} variant={editing ? "filled" : "tonal"}
          aria-pressed={editing} onClick={() => setEditing(value => !value)}>{t(editing ? "workbench.desk.done" : "workbench.desk.edit")}</Button>}
      </div>
    </header>
    {desk === undefined && <LoadingBar label={t("workbench.loading")}/>}
    {desk === null && <div className="wd-empty" role="alert">
      <p>{t("workbench.desk.unread")}</p>
      <Button variant="tonal" onClick={retry}>{t("workspace.tryAgain")}</Button>
    </div>}
    <p id="wd-help" hidden>{t("workbench.desk.help")}</p>
    <div ref={board} className="wd-board" data-picture={painted} data-compact={grid?.compact || undefined} data-editing={editing || undefined} data-holding={held?.mode}
      style={{ "--columns": columns, "--rows": rows, "--gap": (grid?.gap ?? 14) + "px" } as CSSProperties}>
      {grid && desk && <>
        {editing && <div className="wd-lanes" aria-hidden>{Array.from({ length: columns }, (_, index) => <i key={index}/>)}</div>}
        {shown.map(entry => {
          const { widget } = entry;
          const at = current.find(item => item.widget === widget)!;
          const mine = held?.id === widget;
          const label = name(widget);
          const spot = places.get(widget);
          return <article key={widget} className="wd-tile" data-widget={widget} data-size={at.size} hidden={!spot} data-held={mine ? held.mode : undefined}
            aria-label={label} aria-describedby={editing ? "wd-help" : undefined} tabIndex={editing ? 0 : undefined}
            style={{ ...appColor(widget), ...(spot && spanStyle(spot)), ...(mine && held.at && { "--px": held.at.x + "px", "--py": held.at.y + "px" }) } as CSSProperties}
            onKeyDown={event => keys(event, entry)}
            onPointerDown={event => { if (editing && !(event.target as Element).closest("button")) start(event, widget, "move"); }}
            onContextMenu={event => { if (editing) event.preventDefault(); }}>
            <div className="wd-body" inert={editing}>
              {frosted && <Glass scene={scene}/>}
              <WidgetHostContext value={hostOf(widget)}><WidgetBody id={widget} size={at.size} columns={columns} compact={grid.compact}/></WidgetHostContext>
            </div>
            {editing && <button type="button" className="wd-remove" onClick={() => remove(widget)}
              aria-label={t("workbench.desk.removeOne", { widget: label })} title={t("workbench.desk.remove")}><i><X size={16} aria-hidden/></i></button>}
            <Menu trigger={<i><Ellipsis size={20} aria-hidden/></i>} triggerLabel={t("workbench.desk.options", { widget: label })}
              triggerClassName="wd-more" entries={entries(entry, known.get(widget)!)}/>
            {editing && known.get(widget)!.sizes.length > 1 &&
              <span className="wd-corner" aria-hidden onPointerDown={event => { event.stopPropagation(); start(event, widget, "size"); }}/>}
            {mine && held.mode === "size" && <span className="wd-badge" aria-hidden>{t(`workbench.desk.size.${at.size}`)}</span>}
          </article>;
        })}
        {editing && <button type="button" className="wd-tile wd-plus" style={spanStyle(places.get(plus.widget)!)} onClick={() => setAdding(true)}>
          <Plus size={24} aria-hidden/>{t("workbench.desk.add")}
        </button>}
        {!editing && !shown.length && <div className="wd-empty">
          <p>{t("workbench.desk.empty")}</p>
          <Button variant="filled" icon={LayoutTemplate} onClick={() => setLooking(true)}>{t("workbench.desk.looks")}</Button>
          <Button variant="tonal" icon={Plus} onClick={() => setAdding(true)}>{t("workbench.desk.add")}</Button>
        </div>}
        {!editing && shown.length > 0 && !resting.length && <div className="wd-empty"><p>{t("workbench.desk.quiet")}</p></div>}
      </>}
    </div>
    {desk && grid && adding && <AddWidget desk={shown} widgets={[...known.values()]} grid={grid} close={() => setAdding(false)} choose={(id, next) => {
      const already = shown.some(({ widget }) => widget === id);
      change(already ? resized(shown, id, next) : [...shown, { widget: id, size: next }]);
      setAdding(false);
      focusNext.current = editing ? id : undefined;
      setNote({ text: t(already ? "workbench.desk.sized" : "workbench.desk.added", { widget: name(id), size: t(`workbench.desk.size.${next}`) }) });
      requestAnimationFrame(() => board.current?.querySelector(`[data-widget="${id}"]`)?.scrollIntoView({ block: "nearest" }));
    }}/>}
    {desk && grid && looking && <Looks now={{ ...desk, widgets: shown }} templates={desk.templates} known={known} grid={grid} close={() => setLooking(false)} choose={look}/>}
    <span className="sr-only" role="status" aria-live="polite">{spoken}</span>
    {note && <Snackbar className="wd-note" message={note.text} actionLabel={note.undo && t("workbench.desk.undo")} onAction={note.undo && (() => {
      setNote(undefined);
      note.undo!();
    })}/>}
  </main>;
}
