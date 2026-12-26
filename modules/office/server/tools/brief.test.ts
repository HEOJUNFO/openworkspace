import assert from "node:assert/strict";
import { test } from "node:test";
import { DocumentFlavor, NamedStyleType, type IDocumentData, type IWorkbookData } from "@univerjs/core";
import { readConfig } from "@open-workspace/server-core/config";
import { interfaceLanguages } from "@open-workspace/core/localization";
import { loadStarterPackLanguage, STARTER_PACKS } from "@open-workspace/core/starter-packs";
import { withUniver } from "./headless.ts";
import { kinds } from "./define.ts";
import { compileMarkdown, documentFromMarkdown, documentStructure, replaceContent, textOf } from "./docs.ts";
import { initialContent } from "./initial-content.ts";

const license = readConfig({ WORKSPACE_DATA: "/tmp/workspace-unused" }).browserLicense;

test("both Markdown layouts keep native tables, list semantics, runs and links across creation and collaboration", async () => {
  const text = "# Update\n\n- **12** tasks\n- [link](https://example.com)\n\n| A | B |\n| --- | --- |\n| 1 | 2 |\n\n## Next";
  for (const modern of [true, false]) {
    const id = modern ? "modern" : "paged";
    await withUniver(license, { id, type: kinds.doc }, async api => {
      const doc = await documentFromMarkdown(api, id, "Report", "Old content", modern);
      const draft = await documentFromMarkdown(api, id + "-scratch", "Report", text, modern, doc.save());
      const expected = draft.save();
      await replaceContent(api, doc, expected);
      for (const snapshot of [expected, doc.save()]) {
        const style = snapshot.documentStyle!;
        assert.equal(style.documentFlavor, modern ? DocumentFlavor.MODERN : DocumentFlavor.TRADITIONAL);
        const width = style.pageSize!.width! - style.marginLeft! - style.marginRight!;
        assert.equal(snapshot.body?.tables?.length, 1);
        const table = snapshot.tableSource![snapshot.body!.tables![0].tableId];
        assert.equal(table.tableRows.length, 2);
        assert.ok(table.size.width.v <= width);
        assert.equal(table.tableColumns.reduce((sum, col) => sum + col.size.width.v, 0), table.size.width.v);
        assert.equal(snapshot.body!.paragraphs?.filter(p => p.bullet).length, 2);
        assert.ok(snapshot.body?.textRuns?.some(r => r.ts?.bl));
        assert.ok(snapshot.body?.customRanges?.some(r => r.properties?.url === "https://example.com"));
        assert.match(textOf(snapshot), /## Next$/);
      }
    });
  }
});

test("both document layouts preserve times, revisions and source labels without rewriting links or code", async () => {
  for (const modern of [true, false]) {
    const id = modern ? "modern" : "paged";
    await withUniver(license, { id, type: kinds.doc }, async api => {
      const text = "Source (crm:Acme) at 14:30, v2:3, in Persian \u06f1\u06f6:\u06f0\u06f0. [Details](https://example.org/id:3) and `key:Value`. Args {\"limit\":5}.";
      const doc = await documentFromMarkdown(api, id, "Report", text, modern);
      const snapshot = doc.save();
      assert.match(textOf(snapshot), /Source \(crm:Acme\) at 14:30, v2:3, in Persian \u06f1\u06f6:\u06f0\u06f0/);
      assert.ok(snapshot.body?.customRanges?.some(r => r.properties?.url === "https://example.org/id:3"));
      assert.match(textOf(snapshot), /key:Value/);
    });
  }
});

test("native columns stay editable in a smart doc and cannot silently change a paged layout", async () => {
  const text = "# Tasks\n\n::::columns{#work}\n\n:::column{#left}\n\nPlan\n\n:::\n\n:::column{#right}\n\nDeliver\n\n:::\n\n::::";
  const file = { id: "columns", name: "Tasks" };
  const { snapshot } = await initialContent(license, { ...file, kind: "smartdoc" }, { text });
  assert.equal((snapshot as IDocumentData).body?.columnGroups?.length, 1);
  await assert.rejects(initialContent(license, { ...file, kind: "doc" }, { text }), /Column groups require/);
});

test("the structure readback distinguishes checked tasks from pending tasks and ordinary lists", async () => {
  const file = { id: "tasks", kind: "smartdoc" as const, name: "Task list" };
  const { snapshot } = await initialContent(license, file, { text: "# Tasks\n\n- [x] Approved\n- [ ] Draft\n- Note" });
  const { checked, unchecked, listItems } = documentStructure(snapshot as IDocumentData, 3, file.kind);
  assert.deepEqual({ checked, unchecked, listItems }, { checked: 1, unchecked: 1, listItems: 3 });
});

test("a smart document keeps literal schedule times in headings and tasks", async () => {
  const file = { id: "schedule", name: "Opening", kind: "smartdoc" as const };
  const { snapshot } = await initialContent(license, file, { text: "# Opening 09:30\n\n- [ ] 10:45 Welcome\n- [ ] 11:00 Review" });
  const actual = textOf(snapshot);
  assert.match(actual, /Opening 09:30/);
  assert.match(actual, /10:45 Welcome/);
  assert.match(actual, /11:00 Review/);
});

test("only a brief starting with the file title promotes that line", async () => {
  const file = { id: "report", name: "Report", kind: "doc" as const };
  for (const brief of [true, false]) {
    const { snapshot } = await initialContent(license, file, { text: "Report\nSummary", brief });
    const first = (snapshot as IDocumentData).body!.paragraphs![0];
    assert.equal(first.paragraphStyle?.namedStyleType === NamedStyleType.HEADING_1, brief);
  }
});

test("sheet precision preserves the original numbers, formula and total styling", async () => {
  const file = { id: "budget", name: "Budget", kind: "sheet" as const };
  const rows = [["Item", "Amount"], ["Cost", 1.245], ["Total", "=SUM(B2:B2)"]];
  const { snapshot } = await initialContent(license, file, { rows, brief: true, decimalPlaces: 2 });
  const book = snapshot as IWorkbookData;
  const cells = book.sheets[book.sheetOrder[0]]!.cellData!;
  assert.equal(cells[1][1]?.v, 1.245);
  assert.equal(cells[2][1]?.f, "=SUM(B2:B2)");
  assert.equal(cells[0][0]?.s, "brief-header");
  assert.deepEqual(cells[2][1]?.s, { ...book.styles["brief-total"], n: { pattern: "#,##0.00" } });
});

test("a dashboard styles its header and total without moving formulas or hiding data", async () => {
  const file = { id: "stores", name: "Launch", kind: "sheet" as const };
  const build = async (rows: unknown[][], brief = true) => {
    const { snapshot } = await initialContent(license, file, { rows, brief });
    const book = snapshot as IWorkbookData;
    return book.sheets[book.sheetOrder[0]]!;
  };
  const rows = [["Launch"], ["City", "Open"], ["London", 3], ["Total", "=SUM(B3:B3)"]];
  const dashboard = await build(rows);
  assert.deepEqual(dashboard.mergeData, [{ startRow: 0, endRow: 0, startColumn: 0, endColumn: 1 }]);
  assert.ok(dashboard.cellData);
  assert.equal(dashboard.cellData[1][0]?.s, "brief-header");
  assert.equal(dashboard.cellData[3][1]?.s, "brief-total");
  assert.equal(dashboard.cellData[3][1]?.f, "=SUM(B3:B3)");
  assert.equal((await build(rows, false)).mergeData?.length ?? 0, 0);
  const offset = await build([["", "Value"], ...rows.slice(1)]);
  assert.equal(offset.mergeData?.length ?? 0, 0);
  assert.equal(offset.cellData?.[0][1]?.v, "Value");
});

test("a document brief keeps its heading levels and a smart brief keeps the native checklist and table", async () => {
  const file = { id: "report", name: "Report" };
  const text = "# Launch\nSummary\n## Actions\nReview the estimate";
  const doc = (await initialContent(license, { ...file, kind: "doc" }, { text, brief: true })).snapshot as IDocumentData;
  const paragraphs = doc.body!.paragraphs!;
  assert.equal(paragraphs[0].paragraphStyle?.namedStyleType, NamedStyleType.HEADING_1);
  assert.equal(paragraphs[2].paragraphStyle?.namedStyleType, NamedStyleType.HEADING_2);
  assert.ok(paragraphs[0].paragraphStyle?.borderBottom);
  const markdown = "# Launch\n\n| Day | Owner |\n| --- | --- |\n| Friday | Ali |\n\n- [ ] Review the estimate";
  const smart = (await initialContent(license, { ...file, kind: "smartdoc" }, { text: markdown, brief: true })).snapshot as IDocumentData;
  assert.equal(smart.body?.tables?.length, 1);
  assert.ok(smart.body?.paragraphs?.some(p => p.bullet?.listType === "CHECK_LIST"));
  assert.ok(smart.body?.dataStream.includes("Review the estimate"));
});

test("every document of every sample can be made in each interface language", async () => {
  for (const { tag } of interfaceLanguages) {
    const language = await loadStarterPackLanguage(tag);
    for (const pack of STARTER_PACKS) {
      const documents = [...pack.policiesDrive?.documents ?? [], ...pack.samples.filter(({ kind }) => kind === "doc")];
      for (const { key, body } of documents) {
        await assert.doesNotReject(compileMarkdown(key, key, language.text(body)), `${key} in ${tag}`);
      }
    }
  }
});
