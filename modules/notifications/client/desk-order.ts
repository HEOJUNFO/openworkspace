import { useEffect, useRef, useState, type FocusEvent } from "react";

/* What a decision on the Workbench desk is safe from: that another one takes its place under the hand. */

/** While a hand is on the widget, what it shows keeps its order, and what comes in waits behind it. */
export function inOrder<T extends { id: string }>(items: readonly T[], held?: readonly string[]): readonly T[] {
  if (!held) return items;
  const place = ({ id }: T) => held.includes(id) ? held.indexOf(id) : held.length;
  return [...items].sort((a, b) => place(a) - place(b));
}

/** Holds the order while the pointer or the keyboard is inside. A button only clicked keeps the focus long after the hand has left. The handlers go on the widget itself. */
export function useHold<T extends { id: string }>(items: readonly T[] | undefined) {
  const [held, setHeld] = useState<string[]>();
  const inside = useRef<{ pointer?: boolean; focus?: Element }>({});
  const shown = items && inOrder(items, held);
  const now = (what: typeof inside.current) => {
    const { pointer, focus } = Object.assign(inside.current, what);
    setHeld(order => pointer || focus ? order ?? shown?.map(({ id }) => id) : undefined);
  };
  // A control that goes away or is turned off gives up the focus without a word.
  useEffect(() => { if (inside.current.focus && document.activeElement !== inside.current.focus) now({ focus: undefined }); });
  return {
    shown,
    hold: {
      onPointerEnter: () => now({ pointer: true }), onPointerLeave: () => now({ pointer: false }), onFocus: ({ target }: FocusEvent) => { if (target.matches(":focus-visible")) now({ focus: target }); },
      onBlur: ({ currentTarget, relatedTarget }: FocusEvent) => { if (!currentTarget.contains(relatedTarget)) now({ focus: undefined }); },
    },
  };
}

/** Longer than a double click takes. */
const SETTLE = 700;
/**
 * Whether what is shown has only just come. The press that was meant for the one before it must not reach it, whether
 * that one was decided here or a more urgent one took its place. What the person turned to themselves is `known` at once.
 */
export function useFresh(shown: string) {
  const [settled, setSettled] = useState("");
  useEffect(() => {
    if (settled === shown) return;
    const timer = window.setTimeout(() => setSettled(shown), settled ? SETTLE : 0);
    return () => window.clearTimeout(timer);
  }, [settled, shown]);
  return { fresh: !!settled && settled !== shown, known: setSettled };
}
