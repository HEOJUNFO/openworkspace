import assert from "node:assert/strict";
import { globSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";
import { interfaceLanguages } from "@open-workspace/core/localization";
import { deskTemplates } from "@open-workspace/workbench-server/desk-templates";
import { installed } from "./modules.ts";

/** Every widget the modules declare for the Workbench desk (decision 0141), as this copy has them. */
const declared = installed.flatMap(({ manifest }) => (manifest.widgets ?? []).map(widget => ({ ...widget, module: manifest.id })));
/** To-dos have a server side of their own and are drawn by Calendar's client, which has the Tasks app. */
const drawnBy = (module: string) => module === "todos" ? "calendar" : module;
const client = (module: string, file: string) => join(import.meta.dirname, "../../../modules", drawnBy(module), "client", file);

test("the modules declare widgets, each drawn by the client of the module that declares it", () => {
  for (const id of ["calendar.agenda", "todos.tasks", "workbench.rhythm"]) assert.ok(declared.some(widget => widget.id === id), id);
  for (const { id, module } of declared) assert.match(readFileSync(client(module, "manifest.tsx"), "utf8"), new RegExp(`"${id.replace(".", "\\.")}": \\{ View: lazy\\(`), id);
});

test("every widget has its name and description in every language people can choose", async () => {
  for (const { tag } of interfaceLanguages) {
    if (tag === "en-US") continue;
    for (const { id, module } of declared) {
      const catalog: Record<string, string> = (await import(client(module, tag === "zh-CN" ? "messages.zh-CN.ts" : `locales/${tag}.ts`))).default;
      const name = id.slice(id.indexOf(".") + 1);
      for (const field of ["label", "description"]) assert.ok(catalog[`${drawnBy(module)}.widget.${name}.${field}`]?.trim(), `${tag} ${id} ${field}`);
    }
  }
});

test("the desks to start from hold widgets there are, in sizes they offer, and are named in every language", async () => {
  const known = new Map(declared.map(widget => [widget.id, widget]));
  for (const { id, widgets } of deskTemplates) for (const { widget, size } of widgets) assert.ok(known.get(widget)?.sizes.includes(size), `${id}: ${widget} ${size}`);
  for (const { tag } of interfaceLanguages) {
    if (tag === "en-US") continue;
    const catalog: Record<string, string> = (await import(client("workbench", tag === "zh-CN" ? "messages.zh-CN.ts" : `locales/${tag}.ts`))).default;
    for (const { id } of deskTemplates) for (const field of ["label", "description"]) assert.ok(catalog[`workbench.template.${id}.${field}`]?.trim(), `${tag} ${id} ${field}`);
  }
});

test("widgets keep to the four sizes of type and to flat colors", () => {
  const root = join(import.meta.dirname, "../../..");
  const styles = globSync(["modules/*/client/*-widget.css", "modules/workbench/client/desk/rhythm.css"], { cwd: root });
  assert.ok(styles.length >= 8, `${styles.length} style sheets`);
  for (const file of styles) {
    const css = readFileSync(join(root, file), "utf8").replace(/\/\*[\s\S]*?\*\//g, "");
    // Everything else is `--wk-small`, `--wk-body`, `--wk-title` or a `Figure`, which the kit sets for a desk and for a phone.
    const sizes = [...css.matchAll(/--ow-font-size-(\d+)|(?:font|font-size):[^;}]*?(\d+)px/g)].map(match => match[1] ?? `${match[2]}px`);
    assert.deepEqual(sizes.filter(size => !["13", "14", "20"].includes(size)), [], `${file}: a size of its own`);
    assert.doesNotMatch(css, /(radial|conic)-gradient|blur\(|drop-shadow/, `${file}: a glow`);
  }
});
