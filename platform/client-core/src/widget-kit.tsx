import { useId, useRef, useState, type CSSProperties, type HTMLAttributes, type ReactNode } from "react";
import { useT } from "./i18n";
import { composing } from "./text";
import { ArrowUp, Check, ProgressActivity } from "./ui/icons";
import type { IconComponent } from "./ui/symbol";
import "./widget-kit.css";

/*
 * What the widgets of the Workbench desk are drawn with (decision 0141), so that those of eleven apps read as one
 * page: one scale of type, one way to act, one set of hues. The hue of a widget is its app's color, which the desk
 * hands down as `--wk-app`; the kit derives an ink from it that keeps 4.5:1 on both themes.
 */

export interface WidgetFrameProps extends Omit<HTMLAttributes<HTMLDivElement>, "title"> {
  /** The card, or for the one thing that waits or is under way, the app's color itself. */
  surface?: "plain" | "solid";
  /** Draws to the edge of the card. */
  flush?: boolean;
  compact?: boolean;
}

export function Widget({ surface = "plain", flush, compact, className = "", children, ...rest }: WidgetFrameProps) {
  return <div {...rest} className={`wk ${className}`.trim()} data-surface={surface} data-flush={flush || undefined} data-compact={compact || undefined}>{children}</div>;
}

/** Roughly how wide a text is in ems: digits and Latin letters share a width closely enough to fill a line. */
function ems(text: string) {
  let width = 0;
  for (const letter of text) width += /[.,:;'’ \u00a0\u202f|]/.test(letter) ? 0.29 : /[\u1100-\u11ff\u2e80-\u9fff\uac00-\ud7af\uf900-\ufaff\uff00-\uff60]/.test(letter) ? 1.02 : /[1Iijl]/.test(letter) ? 0.5 : /[MW%€¥£$]/.test(letter) ? 0.86 : 0.635;
  return Math.max(0.6, width);
}

/** The one figure of a widget. All are of one height, and a long one shrinks to its place. */
export function Figure({ children, className = "" }: { children: string; className?: string }) {
  return <span className={`wk-figure ${className}`.trim()} style={{ "--wk-em": ems(children).toFixed(2) } as CSSProperties}><b>{children}</b></span>;
}

/** Shares of a whole as rings, the outermost first. */
export function Rings({ shares, size, width = 11, gap = 3, label, children }: {
  shares: readonly { share: number; hue?: string }[]; size: number | string; width?: number; gap?: number; label: string; children?: ReactNode;
}) {
  return <span className="wk-rings" style={{ "--wk-size": typeof size === "number" ? size + "px" : size } as CSSProperties} role="img" aria-label={label}>
    <svg viewBox="0 0 100 100" aria-hidden>
      {shares.map(({ share, hue }, index) => {
        const radius = 50 - width / 2 - index * (width + gap);
        const length = 2 * Math.PI * radius;
        const part = Math.max(0, Math.min(1, share));
        return <g key={index} style={{ color: hue }} strokeWidth={width}>
          <circle className="wk-track" cx="50" cy="50" r={radius}/>
          {part > 0 && <circle className="wk-part" cx="50" cy="50" r={radius} strokeDasharray={`${Math.max(0.01, part * length)} ${length}`}/>}
        </g>;
      })}
    </svg>
    {children && <span>{children}</span>}
  </span>;
}

/** The six hues of a widget's several things, always in this order. */
export const hue = (index: number) => `var(--wk-hue-${index % 6})`;

/** The large round check of a to-do. It fills under the pointer and says what it did. */
export function CheckButton({ label, done, size = 22, busy, onClick }: { label: string; done?: boolean; size?: number; busy?: boolean; onClick(): void }) {
  return <button type="button" className="wk-check" role="checkbox" aria-checked={!!done} aria-label={label} title={label} disabled={busy}
    style={{ "--wk-size": size + "px" } as CSSProperties} onClick={event => { event.stopPropagation(); onClick(); }}>
    <i><Check size={Math.round(size * 0.62)} aria-hidden/></i>
  </button>;
}

/** One line to write in place: a reply, a new to-do, a better title. Enter sends, Escape gives up. */
export function QuickField({ label, placeholder = label, value = "", icon: Icon = ArrowUp, action, focus, send, cancel, max = 2000 }: {
  label: string; placeholder?: string; value?: string; icon?: IconComponent; action: string; focus?: boolean; max?: number;
  /** Returns whether it was taken; the text stays when it was not. */
  send(text: string): Promise<boolean>;
  cancel?(): void;
}) {
  const [text, setText] = useState(value);
  const [busy, setBusy] = useState(false);
  const field = useRef<HTMLInputElement>(null);
  const id = useId();
  async function go() {
    const said = text.trim();
    if (!said || busy) return;
    setBusy(true);
    const taken = await send(said);
    setBusy(false);
    if (taken) { setText(""); if (!cancel) field.current?.focus(); }
  }
  return <form className="wk-field" onSubmit={event => { event.preventDefault(); void go(); }}>
    <label className="sr-only" htmlFor={id}>{label}</label>
    <input id={id} ref={field} value={text} placeholder={placeholder} maxLength={max} autoFocus={focus} autoComplete="off" readOnly={busy}
      onChange={event => setText(event.target.value)}
      onKeyDown={event => {
        if (composing(event)) { if (event.key === "Enter") event.preventDefault(); return; }
        if (event.key === "Escape" && cancel) { event.preventDefault(); event.stopPropagation(); cancel(); }
      }}/>
    <button type="submit" aria-label={action} title={action} disabled={!text.trim() || busy}><i>{busy ? <ProgressActivity size={18} className="wk-spin" aria-hidden/> : <Icon size={18} aria-hidden/>}</i></button>
  </form>;
}

/** A title that can be put right where it stands. */
export function EditableText({ value, label, editing, onEdit, save, children }: {
  value: string; label: string; editing: boolean; onEdit(editing: boolean): void; save(text: string): Promise<boolean>; children: ReactNode;
}) {
  const t = useT();
  if (!editing) return children;
  return <QuickField label={label} value={value} action={t("workspace.widget.save")} icon={Check} focus cancel={() => onEdit(false)}
    send={async text => {
      if (text === value || await save(text)) { onEdit(false); return true; }
      return false;
    }}/>;
}

/** Nothing here, said calmly, with one thing to do about it. */
export function WidgetEmpty({ title, text, action }: { title: string; text?: string; action?: ReactNode }) {
  return <div className="wk-empty"><p className="wk-title">{title}</p>{text && <p className="wk-text">{text}</p>}{action && <div className="wk-do">{action}</div>}</div>;
}
