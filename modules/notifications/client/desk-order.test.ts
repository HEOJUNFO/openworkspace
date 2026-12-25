import assert from "node:assert/strict";
import { test } from "node:test";
import { inOrder } from "./desk-order.ts";

const named = (...ids: string[]) => ids.map(id => ({ id }));
const ids = (items: readonly { id: string }[]) => items.map(({ id }) => id).join("");

test("a held widget keeps its order, and what comes in waits behind it", () => {
  assert.equal(ids(inOrder(named("x", "a", "b"))), "xab");
  assert.equal(ids(inOrder(named("x", "a", "y", "b"), ["a", "b"])), "abxy");
  // What was decided meanwhile is gone, and the rest stays as it was.
  assert.equal(ids(inOrder(named("x", "b"), ["a", "b"])), "bx");
  assert.equal(ids(inOrder(named("x", "y"), ["a"])), "xy");
});
