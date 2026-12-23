// Writes as_the_page.json: what the page's own editor makes of a definition, for the client's tests to make the same.
// `node --experimental-strip-types apps/desktop/apps/flows/tests/as_the_page.ts` after a change of the page's model.
import { writeFileSync } from "node:fs";
import * as tree from "../../../../../modules/automation/contracts/tree.ts";
import { readCondition, readRules, writeCondition } from "../../../../../modules/automation/client/conditions.ts";

const labels = { yes: "Yes", no: "Otherwise" };
let document: any = { document: { dsl: "1.0.0", namespace: "default", name: "flow", version: "1.0.0", title: "A flow" }, input: { schema: { format: "json", document: { type: "object", properties: { amount: { type: "number" }, list: { type: "array", items: { type: "object", properties: { name: { type: "string" } } } } }, required: ["amount"] } } }, do: [] };
const steps: { does: unknown[]; makes: unknown }[] = [];
const put = (does: unknown[], makes: any) => { document = makes; steps.push({ does, makes: structuredClone(makes) }); };
const insert = (what: unknown[], sequence: string, index: number, made: { name: string; task: any }) => put(["insert", sequence, index, ...what], tree.insertTask(document, sequence, index, made.name, made.task).document);
const call = (name: string, id: string) => ({ name: tree.uniqueName(document, id.split(".").slice(1).join(" ")), task: { call: name, with: {}, export: tree.exportAs(tree.uniqueName(document, id.split(".").slice(1).join(" "))) } });

insert(["call", "office.sheet.read:1@default"], "/do", 0, call("office.sheet.read:1@default", "office.sheet.read"));
insert(["call", "office.sheet.read:1@default"], "/do", 1, call("office.sheet.read:1@default", "office.sheet.read"));
insert(["choice"], "/do", 2, tree.checkIfTask(document, labels));
const block = "/do/2/checkIf";
put(["path", block, "Third"], tree.addPath(document, block, "Third"));
put(["condition", block, "checkIfYes", "${ $workflow.input.amount > 5 }"], tree.setPathCondition(document, block, "checkIfYes", "${ $workflow.input.amount > 5 }"));
insert(["loop", "${ $workflow.input.list }"], `${block}/do/1/checkIfYes/do`, 0, tree.loopTask(document, "${ $workflow.input.list }"));
insert(["call", "chat.message.send:1@default"], `${block}/do/1/checkIfYes/do/0/forEach/do`, 0, call("chat.message.send:1@default", "chat.message.send"));
insert(["filter", "${ $workflow.input.list }"], "/do", 1, tree.listFilterTask(document, "${ $workflow.input.list }"));
insert(["wait"], "/do", 9, tree.waitTask(document));
insert(["listen"], "/do", 5, tree.listenTask(document, ""));
insert(["try"], "/do", 6, tree.tryTask(document));
insert(["call", "todos.item.create:1@default"], "/do/6/tryThis/catch/do", 0, call("todos.item.create:1@default", "todos.item.create"));
put(["move", "/do/0/sheetRead", "/do/3/checkIf/do/1/checkIfYes/do", 1], tree.moveTask(document, "/do/0/sheetRead", "/do/3/checkIf/do/1/checkIfYes/do", 1).document);
put(["move", "/do/0/filter", "/do", 3], tree.moveTask(document, "/do/0/filter", "/do", 3).document);
const where = [...tree.walk(tree.readFlow(document))].find((node) => node.kind === "branch")!.pointer;
put(["unpath", where, "checkIfNo"], tree.removePath(document, where, "checkIfNo"));
put(["remove", "/do/0/sheetRead2"], tree.removeTask(document, "/do/0/sheetRead2"));

const functions = (name: string) => ({ name, input: {}, output: { type: "object", properties: { rows: { type: "array", items: { type: "object", properties: { id: { type: "string" } } } }, file: { type: "object", properties: { id: { type: "string" }, owner: { type: "object", properties: { id: { type: "string" } } } } } } } });
const variables = [...tree.walk(tree.readFlow(document))].flatMap((node) => [node.pointer]).map((pointer) => ({
  at: pointer, reads: tree.variablesAt(document, tree.slotOf(pointer), functions).map(({ reference, schema }) => ({ variable: reference.variable, path: reference.path, schema })),
}));

const conditions = [
  "${ $workflow.input.amount > 5 }", "${ $workflow.input.name == \"5\" }", "${ $context.read.text == \"a > b\" }", "${ ($context.read.text | tostring | contains(\"x\")) }",
  "${ $context.read.tags | contains(\"x\") }", "${ ($context.read.text == null or $context.read.text == \"\") }", "${ $context.read.ok != true }", "${ () }", "${ true }",
  "${ $context.a.b <= () }", "${ $context.a + 1 > 2 }", "${ $context.a[0].b >= 3 }",
].map((when) => { const read = readCondition(when); return { when, writes: read ? writeCondition(read, false, read.quoted) : null }; });
const items = ["${ .name == \"x\" }", "${ .[\"a b\"] > 3 }", "${ (.tags | tostring | contains(\"x\")) }"].map((when) => { const read = readCondition(when, true); return { when, writes: read ? writeCondition(read, true, read.quoted) : null }; });
const shape = (group: any): unknown => group && { join: group.join, always: group.always, parts: group.parts, rows: group.rows.map((row: any) => "rows" in row ? shape(row) : null) };
const rules = [
  "${ $a.b > 1 and $a.c == \"x and y\" }", "${ $a.b > 1 or ($a.c == 2 and ($a.d == 3 or ())) }", "${ $a.b > 1 and $a.c == 2 or $a.d == 3 }", "${ ($a.b | contains(\"x\")) and $a.c == 1 }",
  "${ $a.b | contains(\"x\") }", "${ true }", "${ (() and ()) }", "${ $a | length > 3 }",
].map((when) => ({ when, reads: shape(readRules(when)) ?? null }));
writeFileSync(new URL("as_the_page.json", import.meta.url), JSON.stringify({ steps, variables, conditions, items, rules }, null, 1) + "\n");
