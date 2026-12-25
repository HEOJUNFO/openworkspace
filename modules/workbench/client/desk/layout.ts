import type { DeskWidget, WidgetSize } from "@open-workspace/core/desk";

/*
 * Where the widgets of a desk stand. The saved arrangement is only an order: each widget takes the first free place
 * that fits, so the same list fills six columns, four columns and a phone, and no saved coordinate can go stale.
 */

export type Columns = 4 | 6;
export interface Place { x: number; y: number; w: number; h: number }

const spans: Record<WidgetSize, readonly [number, number]> = { icon: [1, 1], small: [2, 2], medium: [4, 2], large: [4, 4], xlarge: [6, 4] };

/** Columns and rows of a size. The largest turns upright where there are only four columns. */
export function spanOf(size: WidgetSize, columns: Columns): readonly [number, number] {
  return size === "xlarge" && columns === 4 ? [4, 6] : spans[size];
}

export function place(widgets: readonly DeskWidget[], columns: Columns): { places: Map<string, Place>; rows: number } {
  const taken: boolean[][] = [];
  const places = new Map<string, Place>();
  let rows = 0;
  const free = (x: number, y: number, w: number, h: number) => {
    for (let row = y; row < y + h; row++) for (let column = x; column < x + w; column++) if (taken[row]?.[column]) return false;
    return true;
  };
  for (const { widget, size } of widgets) {
    const [w, h] = spanOf(size, columns);
    let x = 0;
    let y = 0;
    while (!free(x, y, w, h)) if (++x > columns - w) { x = 0; y++; }
    for (let row = y; row < y + h; row++) for (let column = x; column < x + w; column++) (taken[row] ??= [])[column] = true;
    places.set(widget, { x, y, w, h });
    rows = Math.max(rows, y + h);
  }
  return { places, rows };
}

export function moved(widgets: readonly DeskWidget[], id: string, index: number): DeskWidget[] {
  const item = widgets.find(({ widget }) => widget === id);
  if (!item) return [...widgets];
  const rest = widgets.filter(entry => entry !== item);
  rest.splice(Math.max(0, Math.min(index, rest.length)), 0, item);
  return rest;
}

export const resized = (widgets: readonly DeskWidget[], id: string, size: WidgetSize): DeskWidget[] =>
  widgets.map(entry => entry.widget === id ? { ...entry, size } : entry);

/**
 * The order in which a widget held at this place, in cells, would stand closest to it. The order it has already wins
 * over one that is only a little closer, so that the desk does not flicker between two while the pointer rests.
 */
export function orderAt(widgets: readonly DeskWidget[], id: string, x: number, y: number, columns: Columns): DeskWidget[] {
  const distance = (order: readonly DeskWidget[]) => {
    const at = place(order, columns).places.get(id);
    return at ? Math.hypot(at.x - x, at.y - y) : Infinity;
  };
  let best = [...widgets];
  let least = distance(widgets) - 0.25;
  for (let index = 0; index < widgets.length; index++) {
    const order = moved(widgets, id, index);
    const far = distance(order);
    if (far < least) { best = order; least = far; }
  }
  return best;
}

/** The offered size closest to a width and height in cells. */
export function sizeAt(sizes: readonly WidgetSize[], w: number, h: number, columns: Columns): WidgetSize {
  const far = (size: WidgetSize) => {
    const [columnsWide, rowsHigh] = spanOf(size, columns);
    return Math.abs(columnsWide - w) + Math.abs(rowsHigh - h);
  };
  return sizes.reduce((best, size) => far(size) < far(best) ? size : best);
}

/** The whole arrangement after the shown widgets changed: those of an app that is off keep their places among them. */
export function withHidden(all: readonly DeskWidget[], shown: readonly DeskWidget[], isShown: (id: string) => boolean): DeskWidget[] {
  const next = [...shown];
  const merged: DeskWidget[] = [];
  for (const entry of all) {
    if (!isShown(entry.widget)) merged.push(entry);
    else if (next.length) merged.push(next.shift()!);
  }
  return [...merged, ...next];
}
