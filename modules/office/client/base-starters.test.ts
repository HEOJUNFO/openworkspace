import assert from "node:assert/strict";
import { test } from "node:test";
import { interfaceLanguages } from "@open-workspace/core/localization";
import { baseCollection } from "./base-collections.ts";
import { loadBaseTexts } from "./base-texts.ts";

test("localized smart tables keep record choices, filters, views and report bindings intact", async () => {
  const english = await loadBaseTexts("en-US");
  for (const { tag } of interfaceLanguages) {
    const text = await loadBaseTexts(tag);
    for (const id of Object.keys(english).filter(id => id !== "views")) {
      const label = tag + " " + id;
      const sample = baseCollection(id, english)!;
      const collection = baseCollection(id, text)!;
      const { columns, rows, primary, dates, focus, group, by, view, report } = collection;
      const labels = [primary, ...columns.map(([, name]) => name)];
      assert.equal(labels.filter((name, i) => name && labels.indexOf(name) === i).length, labels.length, label);
      assert.equal(rows.length, sample.rows.length, label);
      assert.equal(Boolean(by), ["kanban", "gallery", "grid"].includes(view), label);
      assert.equal(typeof columns.find(([key]) => key === group)?.[2], "object", label);
      for (const date of dates ?? []) assert.equal(columns.find(([key]) => key === date)?.[2], "date", label);
      const [, field, value] = focus;
      const fieldIndex = columns.findIndex(([key]) => key === field);
      assert.ok(fieldIndex >= 0 && rows.some(row => row[fieldIndex + 1] === value), label);
      for (const [i, [key, , type]] of columns.entries()) {
        assert.equal(key, sample.columns[i][0], label);
        if (typeof type === "object") {
          const options = Object.values(type);
          assert.ok(options.every((option, j) => option && options.indexOf(option) === j), label);
          for (const row of rows) assert.ok(Object.hasOwn(type, String(row[i + 1])), label);
        }
        if (type !== "text") assert.deepEqual(rows.map(row => row[i + 1]), sample.rows.map(row => row[i + 1]), label);
      }
      if (!report) continue;
      for (const [i, [, expression]] of report[2].entries()) {
        const canonical = expression.replace(/\[([^\]]+)\]/g, (_, name) => {
          const index = columns.findIndex(([, column]) => column === name);
          assert.ok(index >= 0, label + " " + expression);
          return "[" + sample.columns[index][1] + "]";
        });
        assert.equal(canonical, sample.report![2][i][1], label);
      }
      for (const [, category, metric] of [report[3], report[4]]) {
        assert.equal(typeof columns.find(([key]) => key === category)?.[2], "object", label);
        assert.ok(columns.some(([key, , type]) => key === metric && (type === "currency" || type === "number")), label);
      }
    }
  }
});
