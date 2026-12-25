import assert from "node:assert/strict";
import { test } from "node:test";
import { widgetSizes, type DeskWidget, type WidgetSize } from "@open-workspace/core/desk";
import { moved, orderAt, place, resized, sizeAt, spanOf, withHidden, type Columns } from "./layout.ts";

const desk = (...entries: [string, WidgetSize][]): DeskWidget[] => entries.map(([widget, size]) => ({ widget: "app." + widget, size }));
const at = (widgets: DeskWidget[], columns: Columns) => Object.fromEntries([...place(widgets, columns).places].map(([id, { x, y }]) => [id.slice(4), [x, y]]));
const ids = (widgets: DeskWidget[]) => widgets.map(({ widget }) => widget.slice(4)).join("");

test("each widget takes the first free place that fits, on six columns and on four", () => {
  const widgets = desk(["a", "medium"], ["b", "small"], ["c", "icon"], ["d", "large"], ["e", "icon"]);
  assert.deepEqual(at(widgets, 6), { a: [0, 0], b: [4, 0], c: [0, 2], d: [1, 2], e: [5, 2] });
  assert.deepEqual(at(widgets, 4), { a: [0, 0], b: [0, 2], c: [2, 2], d: [0, 4], e: [3, 2] });
  assert.equal(place(widgets, 6).rows, 6);
  assert.equal(place([], 6).rows, 0);
});

test("no two widgets overlap and none leaves the grid, whatever the order and sizes", () => {
  for (const columns of [4, 6] as const) {
    for (let seed = 0; seed < 60; seed++) {
      const widgets = Array.from({ length: 1 + seed % 12 }, (_, i) => ({ widget: "app.w" + i, size: widgetSizes[(seed * 7 + i * i * 3 + i) % 5] }));
      const { places, rows } = place(widgets, columns);
      const cells = new Set<string>();
      for (const { x, y, w, h } of places.values()) {
        assert.ok(x >= 0 && x + w <= columns && y + h <= rows);
        for (let i = 0; i < w * h; i++) {
          const cell = [x + i % w, y + Math.floor(i / w)].join();
          assert.ok(!cells.has(cell), `${columns} columns, seed ${seed}: ${cell}`);
          cells.add(cell);
        }
      }
      assert.equal(places.size, widgets.length);
    }
  }
});

test("the largest size turns upright on four columns", () => {
  assert.deepEqual([spanOf("xlarge", 6), spanOf("xlarge", 4)], [[6, 4], [4, 6]]);
});

test("a held widget goes where it stands closest, and stays while the pointer rests", () => {
  const widgets = desk(["a", "small"], ["b", "small"], ["c", "small"]);
  assert.equal(ids(orderAt(widgets, "app.a", 4, 0, 6)), "bca");
  assert.equal(ids(orderAt(widgets, "app.c", 0, 0, 6)), "cab");
  assert.equal(ids(orderAt(widgets, "app.a", 1, 0, 6)), "abc");
  assert.equal(ids(orderAt(widgets, "app.b", 2.1, 0.3, 6)), "abc");
  assert.equal(ids(orderAt([], "app.a", 0, 0, 6)), "");
});

test("a corner snaps to the closest offered size", () => {
  assert.equal(sizeAt(["small", "medium"], 5.6, 4, 6), "medium");
  assert.equal(sizeAt(["icon", "small", "medium"], 1.2, 1.1, 6), "icon");
  assert.equal(sizeAt(["large", "xlarge"], 4, 5.6, 4), "xlarge");
  assert.equal(sizeAt(["small"], 6, 6, 6), "small");
});

test("moving and resizing leave the other widgets as they are", () => {
  const widgets = desk(["a", "small"], ["b", "medium"], ["c", "icon"]);
  assert.equal(ids(moved(widgets, "app.a", 99)), "bca");
  assert.equal(ids(moved(widgets, "app.c", -1)), "cab");
  assert.deepEqual(moved(widgets, "app.x", 0), widgets);
  assert.deepEqual(resized(widgets, "app.b", "small").map(({ size }) => size), ["small", "small", "icon"]);
});

test("widgets of an app that is off keep their places when the others change", () => {
  const all = desk(["a", "small"], ["x", "small"], ["b", "small"], ["y", "small"]);
  const isShown = (id: string) => !["app.x", "app.y"].includes(id);
  const shown = all.filter(({ widget }) => isShown(widget));
  assert.equal(ids(withHidden(all, [shown[1], shown[0]], isShown)), "bxay");
  assert.equal(ids(withHidden(all, [shown[1]], isShown)), "bxy");
  assert.equal(ids(withHidden(all, [...shown, ...desk(["c", "icon"])], isShown)), "axbyc");
});
