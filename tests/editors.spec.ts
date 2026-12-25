import { expect, test } from "@playwright/test";
import { readFile } from "node:fs/promises";
import { navigation, row, saved, openProduct, menu, editorMenu, resource, downloadSnapshot, madeSheet, startEmpty, tool } from "./support/workspace";
import { resetPreferences } from "./support/localization";

// The editors in the editor shell: what a person does in a file, and what the shell does around it.
test.beforeEach(startEmpty);

test("a slow spreadsheet opens with a bar at the canvas edge without moving the canvas", async ({ page }) => {
  await page.goto("/#/sheet");
  const resume = Promise.withResolvers<void>();
  await page.route("**/sheet-*.js", async route => {
    await resume.promise;
    await route.continue();
  });
  const bar = page.getByRole("progressbar", { name: "Opening spreadsheet…" });
  try {
    await page.getByRole("button", { name: /Blank spreadsheet/ }).click();
    await expect(bar).toBeVisible();
    await expect(bar).toBeEmpty();
    await expect(page.getByRole("progressbar", { name: "Loading page…" })).toBeHidden();
    const canvas = await page.locator(".univer-host").boundingBox();
    expect(await bar.boundingBox()).toEqual({ ...canvas, height: 3 });
    await expect(bar).toHaveCSS("animation-delay", "0.18s");
    await page.evaluate(() => { document.documentElement.dir = "rtl"; });
    await expect(bar).toHaveCSS("transform", "matrix(-1, 0, 0, 1, 0, 0)");
    await page.evaluate(() => { document.documentElement.dir = "ltr"; });
  } finally { resume.resolve(); }
  await saved(page, 30_000);
  await expect(bar).toBeHidden();
});

test("Office Help explains phone feature availability for the current file", async ({ page }, info) => {
  await openProduct(page, "Sheets");
  await page.getByRole("button", { name: /^Sales targets/ }).click();
  await saved(page);
  await menu(page, "Help", "Feature availability on phones");
  const dialog = page.getByRole("dialog", { name: "Feature availability on phones" });
  await expect(dialog.getByRole("list")).toHaveAccessibleDescription("The current phone editor does not provide controls for these features.");
  const limits = dialog.getByRole("listitem");
  await expect(limits).toHaveText(["Cell notes", "Pivot charts", "Slicers"]);
  await expect(limits.first()).toHaveAttribute("aria-disabled", "true");
  const close = dialog.getByRole("button", { name: "Close" });
  await expect(close).toHaveCSS("height", "40px");
  await info.attach("sheet-feature-availability", { body: await dialog.screenshot(), contentType: "image/png" });
  await close.click();
  await expect(dialog).toHaveCount(0);

  await openProduct(page, "Docs");
  await page.getByRole("button", { name: /Blank document/ }).click();
  await saved(page);
  await menu(page, "Help", "Feature availability on phones");
  await expect(limits).toHaveText(["References", "Table of contents", "Structured fields", "Version history"]);
  await page.keyboard.press("Escape");
  await expect(dialog).toHaveCount(0);
});

test("edits and restores a spreadsheet with a live formula and custom formatting", async ({ page }) => {
  await openProduct(page, "Sheets");
  await page.getByRole("button", { name: /^Sales targets/ }).click();
  await saved(page);
  const grid = page.locator('.univer-host canvas[id^="univer-sheet-main-canvas_"]');
  // Edit the title in B2, then format the first metric label in B4.
  await grid.click({ position: { x: 100, y: 58 } });
  await page.keyboard.type("Revised sales");
  await page.keyboard.press("Enter");
  await grid.click({ position: { x: 100, y: 110 } });
  // Underline is not on the Sheets toolbar, as in Google Sheets.
  await menu(page, "Format", "Text", "Underline");
  const size = page.getByLabel("Font size", { exact: true });
  await size.fill("16");
  await size.press("Enter");
  const exported = await downloadSnapshot(page);
  expect(exported.sdk).toBe("1.7.0-alpha.2");
  const sheet = exported.data.sheets[exported.data.sheetOrder[0]];
  expect(sheet.cellData[1][1].v).toBe("Revised sales");
  expect(sheet.cellData[4][1]).toMatchObject({ f: "=SUM(D17:D28)", v: 1336900 });
  expect(exported.data.styles[sheet.cellData[3][1].s].ul.s).toBe(1);
  expect(exported.data.styles[sheet.cellData[3][1].s].fs).toBe(16);
  await page.reload();
  await saved(page);
  const restored = await downloadSnapshot(page);
  expect(restored.data.sheets[restored.data.sheetOrder[0]].cellData[1][1].v).toBe("Revised sales");
});

test("edits a document with the custom toolbar and saves on navigation", async ({ page }) => {
  await openProduct(page, "Docs");
  await page.getByRole("button", { name: /Blank document/ }).click();
  await saved(page);
  await page.locator(".univer-host canvas:visible").last().click({ position: { x: 320, y: 100 } });
  await page.getByRole("button", { name: "Bold", exact: true }).click();
  await page.keyboard.type("Workspace draft");
  // The toolbar shows the format at the cursor: the paragraph style, the font, the size and the pressed Bold.
  await expect(page.getByRole("combobox", { name: "Paragraph style", exact: true })).toContainText("Normal text");
  await expect(page.getByRole("combobox", { name: "Font family", exact: true })).toContainText("Arial");
  await expect(page.getByLabel("Font size", { exact: true })).toHaveValue("11");
  await expect(page.getByRole("button", { name: "Bold", exact: true })).toHaveAttribute("aria-pressed", "true");
  const exported = await downloadSnapshot(page);
  expect(exported.data.body.dataStream).toContain("Workspace draft");
  expect(exported.data.body.textRuns.some((run: { ts: { bl?: number } }) => run.ts.bl === 1)).toBe(true);
  const editorURL = page.url();
  await page.locator(".univer-host canvas:visible").last().click({ position: { x: 550, y: 100 } });
  await page.keyboard.type(" saved");
  // The product icon leads to the product home page, where the saved document is the most recent one.
  await page.getByRole("link", { name: "Docs home" }).click();
  await expect(page.getByRole("heading", { name: "Recent documents" })).toBeVisible();
  await expect(page.locator(".ph-card-title").first()).toHaveText("Untitled document");
  await page.goto(editorURL);
  await saved(page);
  expect((await downloadSnapshot(page)).data.body.dataStream).toContain("Workspace draft saved");
});

test("adds slides and editable text in a Pro presentation", async ({ page }) => {
  await openProduct(page, "Slides");
  await page.getByRole("button", { name: /^Monthly business review/ }).click();
  await saved(page);
  const original = await downloadSnapshot(page);
  expect(original.data.slideOrder).toHaveLength(5);
  await page.getByRole("button", { name: "New slide", exact: true }).click();
  await page.getByRole("button", { name: "Text box", exact: true }).click();
  await page.getByRole("button", { name: "Shape", exact: true }).click();
  const updated = await downloadSnapshot(page);
  expect(updated.data.slideOrder).toHaveLength(6);
  const added = updated.data.slides[updated.data.slideOrder.find((id: string) => !original.data.slideOrder.includes(id))];
  expect(JSON.stringify(added)).toContain("Add your text");
  expect(JSON.stringify(added)).toContain("roundRect");
  await page.reload();
  await saved(page);
  expect((await downloadSnapshot(page)).data.slideOrder).toHaveLength(6);
  await page.getByRole("button", { name: "Slideshow", exact: true }).click();
  const exit = page.getByText("Exit", { exact: true });
  await expect(exit).toBeVisible();
  await exit.click();
  await expect(exit).toHaveCount(0);
});

test("sorts, filters and charts a spreadsheet through the application menus", async ({ page }) => {
  await openProduct(page, "Sheets");
  await page.getByRole("button", { name: /Blank spreadsheet/ }).click();
  await saved(page);
  const grid = page.locator('.univer-host canvas[id^="univer-sheet-main-canvas_"]');
  await grid.click({ position: { x: 76, y: 35 } });
  for (const row of [["Name", "Qty"], ["pear", "3"], ["apple", "10"], ["fig", "7"]]) {
    await page.keyboard.type(row[0]);
    await page.keyboard.press("Tab");
    await page.keyboard.type(row[1]);
    await page.keyboard.press("Enter");
  }
  // Select A2:B4, sort it, then put a filter and a chart on the same data.
  await grid.click({ position: { x: 76, y: 58 } });
  await page.keyboard.press("Shift+ArrowRight");
  await page.keyboard.press("Shift+ArrowDown");
  await page.keyboard.press("Shift+ArrowDown");
  await menu(page, "Data", "Sort range", "Sort range A to Z");
  await menu(page, "Insert", "Chart");
  const chartDialog = page.getByRole("dialog", { name: "Insert chart" });
  await expect(chartDialog).toBeVisible();
  await chartDialog.getByRole("button", { name: "Insert", exact: true }).click();
  await expect(chartDialog).toHaveCount(0);
  await menu(page, "Data", "Create a filter");
  await expect(page.getByRole("alert")).toHaveCount(0);
  const exported = await downloadSnapshot(page);
  const cells = exported.data.sheets[exported.data.sheetOrder[0]].cellData;
  expect([cells[1][0].v, cells[2][0].v, cells[3][0].v]).toEqual(["apple", "fig", "pear"]);
  expect(resource(exported, "SHEET_CHART_PLUGIN").length).toBeGreaterThan(20);
  expect(resource(exported, "SHEET_FILTER_PLUGIN").length).toBeGreaterThan(4);
  await page.getByRole("menubar").getByRole("menuitem", { name: "Data", exact: true }).click();
  await expect(page.getByRole("menuitem", { name: "Remove filter", exact: true })).toBeVisible();
});

test("builds a paged document with a table, a code block and a word count", async ({ page }) => {
  await openProduct(page, "Docs");
  await page.getByRole("button", { name: /Blank document/ }).click();
  await saved(page);
  await page.locator(".univer-host canvas:visible").last().click({ position: { x: 600, y: 200 } });
  await page.keyboard.type("Launch plan for the workspace");
  await page.keyboard.press("Enter");
  await menu(page, "Insert", "Table");
  await page.locator('.office-table-cell[data-row="2"][data-col="2"]').click();
  await page.keyboard.press("Control+End");
  await menu(page, "Insert", "Building blocks", "Code block");
  await page.keyboard.type("x = 1");
  await menu(page, "Tools", "Word count");
  const wcDialog = page.getByRole("dialog", { name: "Word Count" });
  await expect(wcDialog).toBeVisible();
  await expect(wcDialog.getByTestId("wc-pages")).toHaveText("1");
  await expect(wcDialog.getByTestId("wc-words")).not.toHaveText("0");
  await wcDialog.getByRole("button", { name: "OK", exact: true }).click();
  await expect(wcDialog).toHaveCount(0);
  const exported = await downloadSnapshot(page);
  // New documents have pages, which footnotes, breaks and headers depend on.
  expect(exported.data.documentStyle.documentFlavor).toBe(1);
  expect(exported.data.body.tables).toHaveLength(1);
  expect(exported.data.body.blockRanges).toHaveLength(1);
  await menu(page, "Insert", "Page elements", "Footnote");
  await expect(page.getByRole("alert")).toHaveCount(0);
  // Formula is removed from Docs Insert while Equation remains available.
  await menu(page, "Insert");
  await expect(page.locator('.ow-menu:not(.nested) .ow-menu-label').getByText("Equation", { exact: true })).toBeVisible();
  await expect(page.getByRole("menuitem", { name: "Data formula", exact: true })).toBeDisabled();
  await page.keyboard.press("Escape");
  await expect(page.getByRole("alert")).toHaveCount(0);
});

test("renders Google Docs visual list grids, skips empty lines in lists, and exposes spacing, indent and page numbers", async ({ page, request }, info) => {
  try {
    await openProduct(page, "Docs");
    await page.getByRole("button", { name: /Blank document/ }).click();
    await saved(page);

    const canvas = page.locator(".univer-host canvas:visible").last();
    await canvas.click({ position: { x: 320, y: 120 } });

    // Toolbar button tooltips carry keyboard shortcuts via data-tooltip with no native title leak.
    const boldBtn = page.getByRole("button", { name: "Bold", exact: true });
    const bulletBtn = page.getByRole("button", { name: "Bulleted list", exact: true });
    await expect(boldBtn).toHaveAttribute("data-tooltip", /Bold \(.+\)/);
    await expect(boldBtn).not.toHaveAttribute("title");
    await expect(bulletBtn).toHaveAttribute("data-tooltip", /Bulleted list \(.+\)/);
    await expect(bulletBtn).not.toHaveAttribute("title");

    // Bulleted list dropdown opens a 3x2 visual preset grid rather than text labels.
    await page.getByRole("button", { name: "Bulleted list: more options", exact: true }).click();
    const bulletGrid = page.locator(".ow-preset-grid");
    await expect(bulletGrid).toBeVisible();
    const bulletTiles = bulletGrid.locator(".ow-preset-tile");
    await expect(bulletTiles).toHaveCount(6);
    await expect(bulletTiles.first()).toHaveAttribute("aria-label", "Filled circles");
    await expect(bulletTiles.first()).toHaveAttribute("data-tooltip", "Filled circles");
    await expect(bulletTiles.first()).not.toHaveAttribute("title");
    await expect(bulletTiles.first()).toHaveText("●○■");
    await bulletTiles.first().hover();
    await expect(page.locator(".ow-tooltip")).toHaveText("Filled circles", { timeout: 5_000 });
    await info.attach("docs-bullet-grid-en", { body: await page.screenshot(), contentType: "image/png" });
    await page.keyboard.press("Escape");

    // Numbered list dropdown opens a 3x2 visual preset grid.
    await page.getByRole("button", { name: "Numbered list: more options", exact: true }).click();
    const orderGrid = page.locator(".ow-preset-grid");
    await expect(orderGrid).toBeVisible();
    const orderTiles = orderGrid.locator(".ow-preset-tile");
    await expect(orderTiles).toHaveCount(6);
    await expect(orderTiles.nth(2)).toHaveText("1.1.1.1.1.1.");
    await page.keyboard.press("Escape");

    // Format › Bullets & numbering › Bulleted list submenu renders the same 3x2 visual grid.
    await page.getByRole("menubar").getByRole("menuitem", { name: "Format", exact: true }).click();
    await page.getByRole("menu").locator(".ow-menu-label").getByText("Bullets & numbering", { exact: true }).hover();
    await page.getByRole("menu").locator(".ow-menu-label").getByText("Bulleted list", { exact: true }).hover();
    await expect(page.locator(".ow-preset-grid .ow-preset-tile")).toHaveCount(6);
    await expect(page.locator(".ow-preset-grid .ow-preset-tile").first()).not.toHaveAttribute("title");
    await page.keyboard.press("Escape");
    await page.keyboard.press("Escape");
    await page.keyboard.press("Escape");
    await expect(page.getByRole("menu")).toHaveCount(0);

    // Multi-paragraph selection with blank lines skips empty lines when applying bulleted or numbered lists.
    await canvas.click({ position: { x: 320, y: 120 } });
    await page.keyboard.type("First requirement");
    await page.keyboard.press("Enter");
    await page.keyboard.type("Second requirement");
    await page.keyboard.press("Enter");
    await page.keyboard.press("Enter");
    await page.keyboard.type("Third requirement");
    await page.keyboard.press("Enter");
    await page.keyboard.press("Enter");
    await page.keyboard.type("Fourth requirement");

    await menu(page, "Edit", "Select all");
    await bulletBtn.click();
    await expect(bulletBtn).toHaveAttribute("aria-pressed", "true");

    const inspectParagraphs = (snapshot: { data: { body: { dataStream: string; paragraphs: { startIndex: number; bullet?: { listType?: string; listId?: string } }[] } } }) => {
      const paragraphs = snapshot.data.body.paragraphs;
      const stream = snapshot.data.body.dataStream;
      return paragraphs.map((paragraph, index) => {
        const start = index > 0 ? paragraphs[index - 1].startIndex + 1 : 0;
        return { text: stream.slice(start, paragraph.startIndex).trim(), listType: paragraph.bullet?.listType, listId: paragraph.bullet?.listId };
      });
    };

    const bulleted = inspectParagraphs(await downloadSnapshot(page));
    expect(bulleted.filter((p) => p.text.length > 0)).toHaveLength(4);
    expect(bulleted.filter((p) => p.text.length > 0).every((p) => p.listType === "BULLET_LIST")).toBe(true);
    expect(bulleted.filter((p) => p.text.length === 0).length).toBeGreaterThanOrEqual(2);
    expect(bulleted.filter((p) => p.text.length === 0).every((p) => !p.listType)).toBe(true);
    await info.attach("docs-bullet-no-empty-lines", { body: await page.screenshot(), contentType: "image/png" });

    // Choosing a numbered preset from the 3x2 grid keeps empty lines unnumbered and shares one listId.
    await page.getByRole("button", { name: "Numbered list: more options", exact: true }).click();
    await page.locator(".ow-preset-grid .ow-preset-tile").nth(2).click();
    await expect(page.getByRole("button", { name: "Numbered list", exact: true })).toHaveAttribute("aria-pressed", "true");

    const ordered = inspectParagraphs(await downloadSnapshot(page));
    const orderedNonEmpty = ordered.filter((p) => p.text.length > 0);
    expect(orderedNonEmpty.every((p) => p.listType === "ORDER_LIST_2")).toBe(true);
    expect(new Set(orderedNonEmpty.map((p) => p.listId)).size).toBe(1);
    expect(ordered.filter((p) => p.text.length === 0).every((p) => !p.listType)).toBe(true);

    // Toggling off clears the list cleanly.
    await page.getByRole("button", { name: "Numbered list", exact: true }).click();
    await expect(page.getByRole("button", { name: "Numbered list", exact: true })).toHaveAttribute("aria-pressed", "false");

    // Align opens a horizontal 4-icon strip, line spacing sets Double + space before, and plain-paragraph indent works.
    await page.getByRole("button", { name: "Align", exact: true }).click();
    await expect(page.locator(".ow-tool-row .ow-row-item")).toHaveCount(4);
    await page.getByRole("menuitemcheckbox", { name: "Center", exact: true }).click();

    await page.getByRole("button", { name: "Line & paragraph spacing", exact: true }).click();
    await page.getByRole("menuitemcheckbox", { name: "Double", exact: true }).click();
    await page.getByRole("button", { name: "Line & paragraph spacing", exact: true }).click();
    await page.getByRole("menuitem", { name: "Add space before paragraph", exact: true }).click();

    await page.getByRole("button", { name: "Increase indent", exact: true }).click();
    const formatted = await downloadSnapshot(page);
    const firstStyle = formatted.data.body.paragraphs[0].paragraphStyle;
    expect(firstStyle.horizontalAlign).toBe(2);
    expect(firstStyle.lineSpacing).toBe(2);
    expect(firstStyle.spaceAbove?.v).toBe(10);
    expect(firstStyle.indentStart?.v).toBe(36);

    // Page numbers inserts a dynamic PAGE field into the footer.
    await menu(page, "Insert", "Page elements", "Page numbers", "Bottom of page (footer)");
    const withPageNumber = await downloadSnapshot(page);
    const footers = Object.values(withPageNumber.data.footers ?? {}) as { body?: { customRanges?: { properties?: { fieldType?: string } }[] } }[];
    expect(footers.some((footer) => footer.body?.customRanges?.some((range) => range.properties?.fieldType === "PAGE"))).toBe(true);

    // In Chinese, the bulleted list dropdown renders the 3x2 visual grid with no visible Chinese labels.
    await menu(page, "File", "Language", "简体中文");
    await expect(page.getByRole("menubar").getByRole("menuitem", { name: "格式", exact: true })).toBeVisible({ timeout: 60_000 });
    await page.getByRole("button", { name: /项目符号列表/ }).nth(1).click();
    const zhGrid = page.locator(".ow-preset-grid");
    await expect(zhGrid).toBeVisible();
    await expect(zhGrid).not.toContainText("实心圆点");
    await expect(zhGrid.locator(".ow-preset-tile").first()).toHaveAttribute("aria-label", "实心圆点");
    await expect(zhGrid.locator(".ow-preset-tile").first()).toHaveAttribute("data-tooltip", "实心圆点");
    await expect(zhGrid.locator(".ow-preset-tile").first()).not.toHaveAttribute("title");
    await info.attach("docs-bullet-grid-zh", { body: await page.screenshot(), contentType: "image/png" });
  } finally {
    await resetPreferences({ request });
  }
});

for (const mode of ["With pivot table", "Chart only"]) {
  test(`Sheets saves a pivot chart from a range using ${mode}`, async ({ page }) => {
    await openProduct(page, "Sheets");
    await page.getByRole("button", { name: /Blank spreadsheet/ }).click();
    await saved(page, 30_000);
    const grid = page.locator('.univer-host canvas[id^="univer-sheet-main-canvas_"]');
    await grid.click({ position: { x: 76, y: 35 } });
    for (const [region, sales] of [["Region", "Sales"], ["North", "10"], ["West", "20"]]) {
      await page.keyboard.type(region);
      await page.keyboard.press("Tab");
      await page.keyboard.type(sales);
      await page.keyboard.press("Enter");
    }
    await grid.click({ position: { x: 76, y: 35 } });
    for (const key of ["Shift+ArrowRight", "Shift+ArrowDown", "Shift+ArrowDown"]) await page.keyboard.press(key);
    await menu(page, "Insert", "Pivot chart", mode);
    if (mode === "With pivot table") await page.getByRole("button", { name: "OK", exact: true }).click();
    const sidebar = page.getByRole("complementary", { name: "Sidebar panel" });
    await expect(sidebar.getByText("Pivot chart editor", { exact: true })).toBeVisible();
    await expect(sidebar.getByText("Region", { exact: true })).toBeVisible();
    await expect(sidebar.getByText("Sales", { exact: true })).toBeVisible();
    await sidebar.locator('[data-u-comp="checkbox"]').first().click();
    await sidebar.locator('[data-u-comp="checkbox"]').nth(1).click();
    await saved(page, 30_000);
    await page.reload();
    await saved(page, 30_000);
    const book = await downloadSnapshot(page);
    const { charts } = JSON.parse(resource(book, "SHEET_PIVOT_CHART_PLUGIN"));
    const [chart] = charts[book.data.sheetOrder.at(-1)];
    expect(book.data.sheetOrder).toHaveLength(mode === "With pivot table" ? 2 : 1);
    if (mode === "With pivot table") expect(chart.pivotTableRef.pivotTableId).toBeTruthy();
    else expect(chart.cacheRef.pivotCacheId).toBeTruthy();
  });
}

for (const product of ["Docs", "Smart Docs", "Slides"]) {
  test(`${product} inserts a symbol and an emoji and keeps both after reopening`, async ({ page }) => {
    await openProduct(page, product);
    await page.getByRole("button", { name: /^Blank / }).click();
    await saved(page, 30_000);
    for (const [picker, choice, x] of [["Symbol", "≠", 685], ["Emoji", "grinning face", 950]] as const) {
      await menu(page, "Insert", picker);
      await page.getByRole("button", { name: choice, exact: true }).first().click();
      // Slides enters the native text placement tool. Click below the title and body placeholders.
      if (product === "Slides") await page.mouse.click(x, 745);
      await saved(page, 30_000);
    }
    await page.reload();
    await saved(page, 30_000);
    const { data } = await downloadSnapshot(page);
    const text = product === "Slides" ? JSON.stringify(data.slides) : data.body.dataStream;
    expect(text).toContain("≠");
    expect(text).toContain("😀");
  });
}

for (const [label, kind] of [
  ["Plain text", "text"], ["Rich text", "richText"], ["Checkbox", "checkbox"], ["Dropdown", "dropDownList"],
  ["Date", "date"], ["Picture", "picture"], ["Combo box", "comboBox"], ["Repeating section", "repeatingSection"],
  ["Group", "group"], ["Building block", "docPartObj"],
]) {
  test(`Docs keeps the ${label} content control after reopening`, async ({ page }) => {
    await openProduct(page, "Docs");
    await page.getByRole("button", { name: /Blank document/ }).click();
    await saved(page, 30_000);
    await menu(page, "Insert", "Content controls", label);
    if (kind === "date") await menu(page, "Format", "Content control", "Date format", "yyyy/MM/dd");
    if (kind === "checkbox") await menu(page, "Format", "Content control", "Checkbox style", "Round");
    // Download flushes pending document operations before the save indicator catches up.
    await downloadSnapshot(page);
    await saved(page, 30_000);
    await page.reload();
    await saved(page, 30_000);
    const { data } = await downloadSnapshot(page);
    expect(data.body.customRanges.map((range: { properties: { kind: string } }) => range.properties.kind)).toContain(kind);
    if (kind === "date") expect(data.body.customRanges[0].properties.date.format).toBe("yyyy/MM/dd");
    if (kind === "checkbox") expect(data.body.customRanges[0].properties.checkbox.checkedState.value).toBe("25CF");
  });
}

for (const kind of ["doc", "smartdoc"]) {
  test(`A local ${kind} saves the data formula and its calculated value`, async ({ page }) => {
    await page.route("**/workspace-api/**", route => route.abort());
    await page.goto(`/#/${kind}`);
    await page.locator(".ph-template").first().click();
    const status = page.locator(".save-status");
    await expect(status).toContainText("Saved locally", { timeout: 30_000 });
    await menu(page, "Insert", "Data formula");
    const editor = page.getByRole("dialog", { name: "Formula" });
    await editor.getByRole("textbox").fill("=2+3");
    await editor.getByRole("button", { name: "Confirm" }).click();
    await expect(editor).toBeHidden();
    await expect(status).toContainText("Saved locally");
    await page.reload();
    await expect(status).toContainText("Saved locally", { timeout: 30_000 });
    const { formulas } = JSON.parse(resource(await downloadSnapshot(page), "DOC_FORMULA_PLUGIN"));
    expect(Object.values(formulas)).toMatchObject([{ formula: "=2+3", lastValue: { v: 5 } }]);
  });
}

test("Slides fits SmartArt design commands in a narrow window and saves the selected design", async ({ page }, info) => {
  await openProduct(page, "Slides");
  await page.getByRole("button", { name: /^Blank / }).click();
  await saved(page, 30_000);
  await menu(page, "Format");
  await expect(page.getByRole("menuitem", { name: "SmartArt" })).toBeDisabled();
  await page.keyboard.press("Escape");
  await menu(page, "Insert", "SmartArt");
  await page.getByRole("button", { name: "Basic Process", exact: true }).click();
  await menu(page, "Format");
  const design = page.getByRole("menuitem", { name: "SmartArt", exact: true });
  await design.focus();
  await design.press("ArrowRight");
  const layout = page.getByRole("menuitem", { name: "Layout", exact: true });
  await expect(layout).toBeFocused();
  await layout.press("ArrowRight");
  const gallery = page.locator(".office-gallery-panel");
  await expect(gallery.getByRole("button", { name: "All", exact: true })).toBeFocused();
  await page.keyboard.press("ArrowDown");
  await expect(gallery.getByRole("button", { name: "List", exact: true })).toBeFocused();
  await page.keyboard.press("Escape");
  await expect(layout).toBeFocused();
  await layout.click();
  await gallery.getByRole("button", { name: "Step Up Process", exact: true }).click();
  await menu(page, "Format", "SmartArt", "SmartArt styles");
  await page.getByRole("button", { name: "White Outline", exact: true }).click();
  await menu(page, "Format", "SmartArt", "Change colors");
  await page.getByRole("button", { name: "Color scheme 2", exact: true }).first().click();
  await page.setViewportSize({ width: 1000, height: 620 });
  await menu(page, "Format", "SmartArt");
  const actions = page.locator(".office-smart-art-actions");
  await expect(actions.getByRole("menuitem", { name: "Convert to shapes" })).toBeInViewport({ ratio: 1 });
  await expect(actions.getByRole("menuitem", { name: "Promote", exact: true })).toBeDisabled();
  expect(await actions.evaluate(element => element.scrollWidth <= element.clientWidth)).toBe(true);
  await info.attach("smartart-design", { body: await actions.screenshot(), contentType: "image/png" });
  await actions.getByRole("menuitem", { name: "Add shape", exact: true }).click();
  await page.getByRole("menuitem", { name: "Add shape after" }).click();
  await saved(page, 30_000);
  await page.reload();
  await saved(page, 30_000);
  const { data } = await downloadSnapshot(page);
  const [element] = Object.values(data.slides[data.slideOrder[0]].elements);
  expect(element).toMatchObject({ shapeData: { smartArt: {
    layout: { id: expect.stringMatching(/\/StepUpProcess$/) },
    style: { quickStyleId: expect.stringMatching(/\/simple2$/), colorStyleId: expect.stringMatching(/\/accent0_2$/) },
    rootNodeIds: [expect.any(String), expect.any(String), expect.any(String), expect.any(String)],
  } } });
});

test("Slides exposes design actions only for a single SmartArt selection", async ({ page }, info) => {
  await openProduct(page, "Slides");
  await page.getByRole("button", { name: /^Blank / }).click();
  await saved(page, 30_000);
  const actions = page.locator(".office-smart-art-actions");
  const checkDisabled = async (state: string) => {
    await menu(page, "Format");
    await expect(page.getByRole("menuitem", { name: "SmartArt", exact: true })).toBeDisabled();
    await expect(actions).toHaveCount(0);
    const format = page.getByRole("menu", { name: "Format", exact: true });
    await info.attach(state, { body: await format.screenshot(), contentType: "image/png" });
    await page.keyboard.press("Escape");
  };
  await checkDisabled("empty-selection");
  await page.getByRole("button", { name: "Shape", exact: true }).click();
  await menu(page, "Edit", "Select all");
  await checkDisabled("ordinary-shape");

  await menu(page, "Insert", "SmartArt");
  await page.getByRole("button", { name: "Basic Process", exact: true }).click();
  await menu(page, "Format", "SmartArt");
  await expect(actions.locator(".ow-menu-label").first()).toHaveText("Layout");
  await expect(actions.getByRole("menuitem", { name: "Change colors" })).toBeVisible();
  await expect(actions.getByRole("menuitem", { name: "SmartArt styles" })).toBeVisible();
  await expect(actions.getByRole("menuitem", { name: "Add shape", exact: true })).toBeVisible();
  await page.keyboard.press("Escape");
  await page.keyboard.press("Escape");

  await menu(page, "Edit", "Select all");
  await menu(page, "Arrange");
  await expect(page.getByRole("menuitem", { name: "Group", exact: true })).toBeEnabled();
  await page.keyboard.press("Escape");
  await checkDisabled("mixed-selection");
});

test("Slides saves both standard and widescreen slide sizes", async ({ page }) => {
  await openProduct(page, "Slides");
  await page.getByRole("button", { name: /^Blank / }).click();
  await saved(page, 30_000);
  for (const [name, ratio] of [["Standard (4:3)", 4 / 3], ["Widescreen (16:9)", 16 / 9]] as const) {
    await menu(page, "View", "Slide size", name);
    await saved(page, 30_000);
    await page.reload();
    await saved(page, 30_000);
    const { width, height } = (await downloadSnapshot(page)).data.defaultPageSize;
    expect(width / height).toBeCloseTo(ratio);
  }
});

test("Slides crops an uploaded image and keeps the crop after reopening", async ({ page }) => {
  await openProduct(page, "Slides");
  await page.getByRole("button", { name: /^Blank / }).click();
  await saved(page, 30_000);
  const search = page.getByRole("combobox", { name: "Search the menus" });
  await search.fill("Crop");
  await expect(page.getByRole("option", { name: /Crop/ })).toBeDisabled();
  await search.press("Escape");
  const buffer = await page.screenshot({ clip: { x: 68, y: 160, width: 260, height: 180 } });
  const choosing = page.waitForEvent("filechooser");
  await menu(page, "Insert", "Image", "Upload from computer");
  await (await choosing).setFiles({ name: "slide.png", mimeType: "image/png", buffer });
  // Select the uploaded image when it has reached the canvas.
  await expect(async () => {
    await page.mouse.click(515, 320);
    await menu(page, "Format");
    const image = page.getByRole("menuitem", { name: "Image", exact: true });
    const enabled = await image.isEnabled();
    await page.keyboard.press("Escape");
    expect(enabled).toBe(true);
  }).toPass({ timeout: 15_000 });
  await menu(page, "Format", "Image", "Crop");
  await page.mouse.move(385, 325);
  await page.mouse.down();
  await page.mouse.move(453, 325, { steps: 10 });
  await page.mouse.up();
  // Finish on the blank margin below the body placeholder.
  await page.mouse.click(816, 759);
  await downloadSnapshot(page);
  await saved(page, 30_000);
  await page.reload();
  await saved(page, 30_000);
  const { data } = await downloadSnapshot(page);
  const images = Object.values(data.slides[data.slideOrder[0]].elements) as { crop?: { left: number } }[];
  expect(images[0].crop?.left).toBeGreaterThan(0);
});

test("PDF tool modes, colored ink and table formatting use the active canvas and cell", async ({ page }) => {
  await openProduct(page, "PDF");
  await page.getByRole("button", { name: /Blank PDF/ }).click();
  await saved(page, 30_000);
  await menu(page, "Tools", "View mode");
  await expect(page.getByRole("button", { name: "View mode", exact: true })).toHaveAttribute("aria-pressed", "true");
  await expect(page.getByRole("button", { name: "Text box", exact: true })).toBeDisabled();
  const search = page.getByRole("combobox", { name: "Search the menus" });
  await search.fill("Upload from computer");
  await expect(page.getByRole("option", { name: /Upload from computer/ })).toBeDisabled();
  await search.press("Escape");
  await menu(page, "Tools", "Text mode");
  await expect(page.getByRole("button", { name: "Text mode", exact: true })).toHaveAttribute("aria-pressed", "true");
  await menu(page, "Insert", "Table");
  await page.locator('.office-table-cell[data-row="3"][data-col="4"]').click();
  await menu(page, "Format", "Table", "Table theme");
  await page.getByRole("button", { name: "Best match 2", exact: true }).click();
  await page.mouse.click(688, 470);
  await menu(page, "Format", "Table", "Vertical alignment", "Bottom");
  await menu(page, "Format", "Table", "Cell background");
  const red = page.getByRole("button", { name: "#F05252", exact: true }).first();
  await red.click();
  await menu(page, "Tools", "Ink color");
  await red.click();
  await expect(page.getByRole("button", { name: "Draw", exact: true })).toHaveAttribute("aria-pressed", "true");
  await page.mouse.move(655, 250);
  await page.mouse.down();
  await page.mouse.move(877, 378, { steps: 9 });
  await page.mouse.up();
  await saved(page, 30_000);
  await page.reload();
  await saved(page, 30_000);
  const { data } = await downloadSnapshot(page);
  const overlays = Object.values(data.editState.overlayObjects) as { object: { type: string } }[];
  const objects = overlays.map(({ object }) => object);
  expect(objects.find(object => object.type === "table")).toMatchObject({
    styleId: "univerPrimaryHeader",
    cells: expect.arrayContaining([expect.objectContaining({ style: { verticalAlign: "bottom", fill: { color: "#f05252" } } })]),
  });
  expect(objects.find(object => object.type === "annotation")).toMatchObject({
    annotationType: "ink", ink: { stroke: { color: "#f05252" } },
  });
});

for (const product of ["Docs", "Smart Docs", "Slides"] as const) {
  test(`${product} inserts editable SmartArt from the layout gallery and keeps it after reopening`, async ({ page }) => {
    await openProduct(page, product);
    await page.getByRole("button", { name: /^Blank / }).click();
    await saved(page, 30_000);
    await menu(page, "Insert", "SmartArt");
    const gallery = page.locator(".ow-menu-panel");
    await gallery.getByRole("button", { name: "Process", exact: true }).click();
    await gallery.getByRole("button", { name: "Basic Process", exact: true }).click();
    await expect(gallery).toBeHidden();
    await saved(page, 30_000);
    // Slides selects the diagram on insertion. In both document formats, select its first box on the canvas.
    if (product !== "Slides") await page.mouse.click(450, 275);
    const firstNode = page.locator("[data-smart-art-text-node-id] input").first();
    await firstNode.fill("Review");
    await expect(firstNode).toHaveValue("Review");
    await saved(page, 30_000);
    await page.reload();
    await saved(page, 30_000);
    const snapshot = await downloadSnapshot(page);
    const { data } = snapshot;
    const shapes = product === "Slides"
      ? Object.values(data.slides[data.slideOrder[0]].elements)
      : JSON.parse(resource(snapshot, "DOC_SHAPE_PLUGIN"));
    const shape = shapes.find((item: { shapeData?: { smartArt?: object } }) => item.shapeData?.smartArt);
    const diagram = shape?.shapeData.smartArt;
    expect(diagram?.layout).toMatchObject({ category: "process", id: expect.stringMatching(/\/process1$/) });
    expect(diagram.nodes[diagram.rootNodeIds[0]].text.text).toBe("Review");
    if (product !== "Slides") expect(data.body.customBlocks).toContainEqual(expect.objectContaining({ blockId: shape.id }));
  });
}

test("writes a smart doc on one page without page-only entries", async ({ page }) => {
  await openProduct(page, "Smart Docs");
  await expect(page).toHaveTitle("Smart Docs");
  await page.getByRole("button", { name: /Blank smart doc/ }).click();
  await saved(page);
  await page.locator(".univer-host canvas:visible").last().click({ position: { x: 600, y: 200 } });
  await page.keyboard.type("Notes that flow without page breaks");
  // Columns need a document without pages; footnotes and breaks need pages and are left out here.
  await menu(page, "Format", "Columns", "Two columns");
  await expect(page.getByRole("alert")).toHaveCount(0);
  await page.getByRole("menubar").getByRole("menuitem", { name: "Insert", exact: true }).click();
  await expect(page.getByRole("menu").locator(".ow-menu-label").getByText("Image", { exact: true })).toBeVisible();
  for (const absent of ["Footnote", "Break", "Table of contents", "Page elements"]) {
    await expect(page.getByRole("menu").locator(".ow-menu-label").getByText(absent, { exact: true })).toHaveCount(0);
  }
  await page.keyboard.press("Escape");
  const exported = await downloadSnapshot(page);
  expect(exported.kind).toBe("smartdoc");
  expect(exported.data.documentStyle.documentFlavor).toBe(2);
});

test("creates and restores a Base, a Board and a PDF", async ({ page }) => {
  for (const [section, blank, kind] of [["Smart Tables", /Blank smart table/, "base"], ["Whiteboard", /Blank whiteboard/, "board"], ["PDF", /Blank PDF/, "pdf"]] as const) {
    await openProduct(page, section);
    await page.getByRole("button", { name: blank }).click();
    await saved(page);
    if (kind === "board") {
      await page.getByRole("button", { name: "Resources", exact: true }).click();
      const cloud = page.getByText("Cloud", { exact: true });
      await expect(cloud).toBeVisible();
      await cloud.click();
      await saved(page);
    }
    if (kind === "pdf") {
      await menu(page, "Insert", "Page");
      await page.getByRole("button", { name: "Text box", exact: true }).click();
      await saved(page);
    }
    const exported = await downloadSnapshot(page);
    expect(exported.kind).toBe(kind);
    await page.reload();
    await saved(page);
    const restored = await downloadSnapshot(page);
    expect(restored.kind).toBe(kind);
    if (kind === "board") expect(JSON.stringify(restored.data)).toContain("open-workspace-board");
    // The inserted page and text box roughly double the size of an empty PDF snapshot.
    if (kind === "pdf") expect(JSON.stringify(restored.data).length).toBeGreaterThan(2000);
    await expect(page.getByRole("alert")).toHaveCount(0);
  }
});

test("runs a menu entry from the toolbar's search box and hides the menus", async ({ page }) => {
  await openProduct(page, "Docs");
  await page.getByRole("button", { name: /^Annual report / }).click();
  await saved(page);
  // Typing in "Menus" lists the matching entries with the menu they sit in; Enter runs the first one.
  const search = page.getByRole("combobox", { name: "Search the menus" });
  await search.fill("word count");
  await expect(page.getByRole("option", { name: /Word count/ })).toContainText("Tools");
  await search.press("Enter");
  const wcDialog = page.getByRole("dialog", { name: "Word Count" });
  await expect(wcDialog).toBeVisible();
  await expect(wcDialog.getByTestId("wc-words")).not.toHaveText("0");
  await wcDialog.getByRole("button", { name: "OK", exact: true }).click();
  await expect(search).toHaveValue("");

  // Docs has an editing mode at the end of its toolbar; only editing is available.
  await page.getByRole("button", { name: "Editing mode" }).click();
  await expect(page.getByRole("menuitem", { name: /Suggesting/ })).toHaveAttribute("aria-disabled", "true");
  await page.keyboard.press("Escape");

  await page.getByRole("button", { name: "Hide the menus" }).click();
  await expect(page.getByRole("menubar")).toBeHidden();
  await expect(page.getByRole("toolbar", { name: "Editing toolbar" })).toBeVisible();
  await page.keyboard.press("Control+Shift+F");
  await expect(page.getByRole("menubar")).toBeVisible();
});

test("takes typing after a menu was used while the spreadsheet was still opening", async ({ page, request }) => {
  const { book, read } = await madeSheet(request);
  // Straight to a menu, before the editor has taken the keyboard. It used to stay deaf to typing after that.
  await page.goto(`/#/file/${book.id}`);
  await downloadSnapshot(page);
  await page.locator('.univer-host canvas[id^="univer-sheet-main-canvas_"]').click({ position: { x: 76, y: 35 } });
  await page.keyboard.type("Typed after the menu");
  await page.keyboard.press("Enter");
  await expect.poll(() => read("A1:A1")).toBe("Typed after the menu");
});

test("opening a spreadsheet does not save it, so a second tab does not stand in the way of the first", async ({ page, request }) => {
  const { book, read, entry } = await madeSheet(request);
  const before = (await entry()).modifiedAt;
  await page.goto(`/#/file/${book.id}`);
  await expect(page.locator('.univer-host canvas[id^="univer-sheet-main-canvas_"]')).toBeVisible();
  // The file opens in a second tab too, and both have settled: neither has saved anything.
  const second = await page.context().newPage();
  await second.goto(`/#/file/${book.id}`);
  await expect(second.locator('.univer-host canvas[id^="univer-sheet-main-canvas_"]')).toBeVisible();
  await second.waitForTimeout(1500);
  expect((await entry()).modifiedAt).toBe(before);
  // What is typed in the first is saved, where the second tab's opening used to make it a change from elsewhere.
  await page.bringToFront();
  await page.locator('.univer-host canvas[id^="univer-sheet-main-canvas_"]').click({ position: { x: 76, y: 35 } });
  await page.keyboard.type("Typed in the first tab");
  await page.keyboard.press("Enter");
  await expect.poll(() => read("A1:A1")).toBe("Typed in the first tab");
  await expect(page.getByRole("alert")).toHaveCount(0);
});

test("Docs menus support rename focus, table grid, shape gallery, page elements, context-aware Format > Table, word count pill, submenu icons and Tools dialogs", async ({ page }) => {
  await openProduct(page, "Docs");
  await page.getByRole("button", { name: /Blank document/ }).click();
  await saved(page);
  const canvas = page.locator('.univer-host canvas[data-u-comp="render-canvas"]:visible').first();
  await canvas.click({ position: { x: 420, y: 180 } });
  await page.keyboard.type("Alpha beta gamma");

  // 1. File > Rename focuses and selects the full file name even when focus was in the canvas.
  await menu(page, "File", "Rename");
  const nameInput = page.getByRole("textbox", { name: "File name", exact: true });
  await expect(nameInput).toBeFocused();
  expect(await nameInput.evaluate((el: HTMLInputElement) => ({ start: el.selectionStart, end: el.selectionEnd, len: el.value.length }))).toEqual({
    start: 0, end: "Untitled document".length, len: "Untitled document".length,
  });
  await page.keyboard.type("Quarterly Spec");
  await page.keyboard.press("Enter");
  await expect(nameInput).toHaveValue("Quarterly Spec");

  // 3. View > Watermark is disabled in Docs.
  await menu(page, "View");
  await expect(page.getByRole("menuitem", { name: "Watermark", exact: true })).toHaveAttribute("aria-disabled", "true");
  await page.keyboard.press("Escape");

  // 4, 6, 8. Insert > Image has a 2-level submenu (no stray top-level Image from Drive), and data formulas require local storage.
  await menu(page, "Insert");
  await expect(page.locator('.ow-menu:not(.nested) .ow-menu-label').getByText("Image from Drive", { exact: true })).toHaveCount(0);
  await expect(page.locator('.ow-menu:not(.nested) .ow-menu-label').getByText("Formula", { exact: true })).toHaveCount(0);
  await expect(page.getByRole("menuitem", { name: "Content controls", exact: true })).toBeEnabled();
  await page.getByRole("menuitem", { name: "Image", exact: true }).hover();
  await expect(page.locator(".ow-menu.nested .ow-menu-item .ow-menu-label")).toHaveText(["Upload from computer", "Image from Drive"]);
  await expect(page.locator(".ow-menu.nested .ow-menu-item .ow-menu-mark svg")).toHaveCount(2);
  await page.keyboard.press("Escape");
  await page.keyboard.press("Escape");

  // 12a. Format > Table is disabled when cursor is outside a table; Format > Text submenu items have icons.
  await menu(page, "Format");
  await expect(page.getByRole("menuitem", { name: "Table", exact: true })).toHaveAttribute("aria-disabled", "true");
  await page.getByRole("menuitem", { name: "Text", exact: true }).hover();
  await expect(page.locator(".ow-menu.nested .ow-menu-item .ow-menu-mark svg")).toHaveCount(7);
  await page.keyboard.press("Escape");
  await page.keyboard.press("Escape");

  // 5 & 12b. Insert > Table shows interactive grid selector, inserts table, and enables Format > Table inside the table.
  await canvas.click({ position: { x: 650, y: 180 } });
  await page.keyboard.press("Enter");
  await menu(page, "Insert", "Table");
  const cell = page.locator('.office-table-cell[data-row="3"][data-col="4"]');
  await cell.hover();
  await expect(page.locator(".office-table-size")).toHaveText("4 × 3");
  await cell.click();
  await expect(page.locator(".office-table-picker")).toHaveCount(0);
  await menu(page, "Format");
  await expect(page.getByRole("menuitem", { name: "Table", exact: true })).not.toHaveAttribute("aria-disabled", "true");
  await page.getByRole("menuitem", { name: "Table", exact: true }).hover();
  await expect(page.locator(".ow-menu.nested .ow-menu-item .ow-menu-mark svg")).toHaveCount(8);
  await page.keyboard.press("Escape");
  await page.keyboard.press("Escape");

  // 7. Insert > Drawing opens Univer's categorized shape gallery.
  await menu(page, "Insert", "Drawing");
  await expect(page.locator(".office-shape-gallery")).toBeVisible();
  await expect.poll(() => page.locator(".office-shape-gallery button").count()).toBeGreaterThan(50);
  await page.keyboard.press("Escape");
  await page.keyboard.press("Escape");

  // 9. Insert > Page elements aligns with Google Docs & Univer references (Watermark disabled, Page numbers enabled).
  await menu(page, "Insert", "Page elements");
  await expect(page.locator(".ow-menu.nested .ow-menu-item .ow-menu-label")).toHaveText([
    "Table of contents", "Header", "Footer", "Inline caption", "Cross-reference",
    "Table of captions", "Watermark", "Page numbers", "Footnote", "Endnote",
  ]);
  await expect(page.locator(".ow-menu.nested").getByRole("menuitem", { name: "Watermark", exact: true })).toHaveAttribute("aria-disabled", "true");
  await expect(page.locator(".ow-menu.nested .ow-menu-item .ow-menu-mark svg")).toHaveCount(10);
  await page.keyboard.press("Escape");
  await page.keyboard.press("Escape");

  // 13. Word count modal + live word count pill while typing.
  await menu(page, "Tools", "Word count");
  const wcDialog = page.getByRole("dialog", { name: "Word Count" });
  await expect(wcDialog.getByTestId("wc-pages")).toHaveText("1");
  await expect(wcDialog.getByTestId("wc-words")).toHaveText("3");
  await wcDialog.getByLabel("Display word count while typing").check();
  await wcDialog.getByRole("button", { name: "OK", exact: true }).click();
  const pill = page.getByTestId("office-word-count-pill");
  await expect(pill).toContainText("3 words");
  await pill.getByRole("button").click();
  await page.getByRole("button", { name: "Hide word count", exact: true }).click();
  await expect(pill).toHaveCount(0);

  // 14. Tools: Accessibility is disabled (SDK unsupported); Notification settings aligns with Google Docs radios;
  // Translate document shows language dropdown (hiding empty glossary); Spelling and grammar opens non-modal review panel.
  await page.getByRole("menubar").getByRole("menuitem", { name: "Tools", exact: true }).click();
  await expect(page.getByRole("menuitem", { name: "Accessibility", exact: true })).toHaveAttribute("aria-disabled", "true");
  await page.getByRole("menuitem", { name: "Notification settings", exact: true }).click();
  const notifDialog = page.getByRole("dialog", { name: "Notification settings" });
  await expect(notifDialog).toBeVisible();
  await notifDialog.getByRole("radio", { name: /All comments/ }).check();
  await notifDialog.getByRole("radio", { name: /Added or removed content/ }).check();
  await notifDialog.getByRole("button", { name: "OK", exact: true }).click();
  await expect(notifDialog).toHaveCount(0);
  // Reopen and verify persisted per-file notification choices.
  await menu(page, "Tools", "Notification settings");
  const notifReopened = page.getByRole("dialog", { name: "Notification settings" });
  await expect(notifReopened.getByRole("radio", { name: /All comments/ })).toBeChecked();
  await expect(notifReopened.getByRole("radio", { name: /Added or removed content/ })).toBeChecked();
  await page.keyboard.press("Escape");

  // Translate document uses target language dropdown and hides glossary field when org has no glossaries.
  await menu(page, "Tools", "Translate document");
  const translateDialog = page.getByRole("dialog", { name: "Translate document" });
  await expect(translateDialog.getByLabel("Target language")).toBeVisible();
  await expect(translateDialog.getByLabel("Organization glossary (optional)")).toHaveCount(0);
  await page.keyboard.press("Escape");

  // Spelling and grammar opens non-modal right-side review panel with wavy underlines and Accept/Ignore controls.
  await page.route("**/workspace-api/capabilities?availability=*office.doc.proofread*", route => route.fulfill({
    json: [{ id: "office.doc.proofread", availability: { state: "ready" } }],
  }));
  await page.route("**/workspace-api/capabilities/office.doc.proofread", route => route.fulfill({
    json: {
      applied: false,
      revision: 1,
      changed: true,
      correctedText: "Alpha beta gamma",
      suggestions: [
        { id: "s1", category: "spelling", original: "Alpha", replacement: "Alfa", explanation: "Check spelling." },
        { id: "s2", category: "grammar", original: "gamma", replacement: "Gamma", explanation: "Capitalize term." },
      ],
    },
  }));
  await menu(page, "Tools", "Spelling and grammar");
  const proofPanel = page.getByTestId("office-proofread-panel");
  await expect(proofPanel).toBeVisible();
  await expect(proofPanel.getByTestId("proofread-counter")).toHaveText("1 of 2");
  await proofPanel.getByRole("button", { name: "Next suggestion", exact: true }).click();
  await expect(proofPanel.getByTestId("proofread-counter")).toHaveText("2 of 2");
  await proofPanel.getByRole("button", { name: "Ignore", exact: true }).click();
  await expect(proofPanel.getByTestId("proofread-counter")).toHaveText("1 of 1");
  await proofPanel.getByRole("button", { name: "Close", exact: true }).click();
  await expect(proofPanel).toHaveCount(0);
});

test("Slides supports 4 playback modes, selection-aware spacing and formatting, toolbar Image menu, Background panel, Arrange distinction, rename and whole-Office Select All protection", async ({ page }) => {
  await openProduct(page, "Slides");
  await page.getByRole("button", { name: /^Monthly business review/ }).click();
  await saved(page);

  // 1a. Mod+A before focusing canvas must never highlight editor header/menu/toolbar DOM.
  await page.keyboard.press("ControlOrMeta+a");
  expect(await page.evaluate(() => window.getSelection()?.toString() ?? "")).toBe("");

  // 2. Slideshow split button opens all 4 SDK playback modes; primary button and Play from beginning start presentation.
  await page.getByRole("button", { name: "Slideshow: more options", exact: true }).click();
  await expect(page.getByRole("menu", { name: "Slideshow" }).getByRole("menuitem")).toHaveText([
    "Play from beginning",
    "Play from current slide",
    "Dual-screen from beginning",
    "Dual-screen from current slide",
  ]);
  await page.getByRole("menuitem", { name: "Play from beginning", exact: true }).click();
  const exit = page.getByText("Exit", { exact: true });
  await expect(exit).toBeVisible();
  await exit.click();
  await expect(exit).toHaveCount(0);

  // View menu exposes the 4-mode Slideshow submenu, enabled Presenter view, and disabled Watermark (3).
  await menu(page, "View");
  await expect(page.getByRole("menuitem", { name: "Presenter view", exact: true })).not.toHaveAttribute("aria-disabled", "true");
  await expect(page.getByRole("menuitem", { name: "Watermark", exact: true })).toHaveAttribute("aria-disabled", "true");
  await page.getByRole("menuitem", { name: "Slideshow", exact: true }).hover();
  await expect(page.locator(".ow-menu.nested .ow-menu-item .ow-menu-label")).toHaveText([
    "Play from beginning",
    "Play from current slide",
    "Dual-screen from beginning",
    "Dual-screen from current slide",
  ]);
  await page.keyboard.press("Escape");
  await page.keyboard.press("Escape");

  // 2b. Dual-screen audience URL (?playMode=1) hides editor header and toolbar chrome.
  const audiencePage = await page.context().newPage();
  const audienceUrl = new URL(page.url());
  audienceUrl.searchParams.set("playMode", "1");
  await audiencePage.goto(audienceUrl.toString());
  await expect(audiencePage.locator(".univer-host")).toBeVisible();
  await expect(audiencePage.locator(".editor-header")).toBeHidden();
  await expect(audiencePage.locator(".ow-toolbar-bar")).toHaveCount(0);
  await audiencePage.close();

  // 4. Toolbar Image button opens upload + Drive menu matching Insert > Image.
  await page.getByRole("button", { name: "Image", exact: true }).click();
  await expect(page.getByRole("menu", { name: "Image" }).getByRole("menuitem")).toHaveText([
    "Upload from computer",
    "Image from Drive",
  ]);
  await page.keyboard.press("Escape");

  // 6. File > Rename focuses and selects the full presentation title.
  await menu(page, "File", "Rename");
  const nameInput = page.getByRole("textbox", { name: "File name", exact: true });
  await expect(nameInput).toBeFocused();
  await page.keyboard.type("Quarterly Deck");
  await page.keyboard.press("Enter");
  await expect(nameInput).toHaveValue("Quarterly Deck");

  // 9 & 10. Start a fresh blank slide: Theme is removed from toolbar and disabled in Slide menu; Background opens the panel;
  // selection-dependent formatting and Arrange items stay disabled until objects are selected.
  await page.getByRole("button", { name: "New slide", exact: true }).click();
  await expect(page.getByRole("combobox", { name: "Theme", exact: true })).toHaveCount(0);
  await expect(page.getByRole("button", { name: "Theme", exact: true })).toHaveCount(0);
  await menu(page, "Slide");
  await expect(page.getByRole("menuitem", { name: "Change theme", exact: true })).toHaveAttribute("aria-disabled", "true");
  await page.keyboard.press("Escape");

  await expect(page.getByRole("button", { name: "Bold", exact: true })).toBeDisabled();
  await expect(page.getByRole("button", { name: "Line & paragraph spacing", exact: true })).toBeDisabled();
  await expect(page.getByRole("button", { name: "Insert link", exact: true })).toBeDisabled();
  await expect(page.getByRole("button", { name: "Background", exact: true })).toBeEnabled();
  await page.getByRole("button", { name: "Background", exact: true }).click();
  await expect(page.locator('[data-u-comp="sidebar"]')).toBeVisible();
  await page.locator('[data-u-comp="sidebar"] button').first().click();

  await menu(page, "Format");
  await expect(page.getByRole("menuitem", { name: "Text", exact: true })).toHaveAttribute("aria-disabled", "true");
  await expect(page.getByRole("menuitem", { name: "Line & paragraph spacing", exact: true })).toHaveAttribute("aria-disabled", "true");
  await expect(page.getByRole("menuitem", { name: "Format options", exact: true })).toHaveAttribute("aria-disabled", "true");
  await page.keyboard.press("Escape");

  // 5 & 8. Insert 1 text box and select it: text controls + Line & paragraph spacing + Center on page activate,
  // while Distribute stays disabled (< 3 objects) and Align / Distribute / Center on page use distinct icons.
  await page.getByRole("button", { name: "Text box", exact: true }).click();
  await page.keyboard.press("ControlOrMeta+a");
  expect(await page.evaluate(() => window.getSelection()?.toString() ?? "")).toBe("");

  await expect(page.getByRole("button", { name: "Bold", exact: true })).toBeEnabled();
  await expect(page.getByRole("button", { name: "Line & paragraph spacing", exact: true })).toBeEnabled();
  await page.getByRole("button", { name: "Line & paragraph spacing", exact: true }).click();
  await page.getByRole("menuitemcheckbox", { name: "Double", exact: true }).click();
  await page.getByRole("button", { name: "Line & paragraph spacing", exact: true }).click();
  await page.getByRole("menuitem", { name: "Add space before paragraph", exact: true }).click();

  const spaced = await downloadSnapshot(page);
  const lastSlide = spaced.data.slides[spaced.data.slideOrder.at(-1)];
  const paragraphs = Object.values(lastSlide.elements as Record<string, { shapeData?: { shapeText?: { dataModel?: { doc?: { body?: { paragraphs?: { paragraphStyle?: { lineSpacing?: number; spaceAbove?: { v?: number } } }[] } } } } } }>)
    .flatMap((el) => el.shapeData?.shapeText?.dataModel?.doc?.body?.paragraphs ?? []);
  expect(paragraphs.some((p) => p.paragraphStyle?.lineSpacing === 2 && p.paragraphStyle?.spaceAbove?.v === 10)).toBe(true);

  await menu(page, "Arrange");
  const alignItem = page.getByRole("menuitem", { name: "Align", exact: true });
  const distributeItem = page.getByRole("menuitem", { name: "Distribute", exact: true });
  const centerItem = page.getByRole("menuitem", { name: "Center on page", exact: true });
  await expect(alignItem).not.toHaveAttribute("aria-disabled", "true");
  await expect(centerItem).not.toHaveAttribute("aria-disabled", "true");
  await expect(distributeItem).toHaveAttribute("aria-disabled", "true");
  const iconPaths = await Promise.all([alignItem, distributeItem, centerItem].map((item) => item.locator("svg path").first().getAttribute("d")));
  expect(new Set(iconPaths).size).toBe(3);
  await page.keyboard.press("Escape");

  // With 3 objects selected via Mod+A, Distribute activates while chrome DOM stays unselected.
  await page.getByRole("button", { name: "Shape", exact: true }).click();
  await page.getByRole("button", { name: "Shape", exact: true }).click();
  await page.keyboard.press("ControlOrMeta+a");
  expect(await page.evaluate(() => window.getSelection()?.toString() ?? "")).toBe("");
  await menu(page, "Arrange");
  await expect(page.getByRole("menuitem", { name: "Distribute", exact: true })).not.toHaveAttribute("aria-disabled", "true");
  await page.keyboard.press("Escape");

  // 1b. Whole-Office Mod+A protection also holds in Docs and Sheets before canvas focus.
  await openProduct(page, "Docs");
  await page.getByRole("button", { name: /Blank document/ }).click();
  await saved(page);
  await page.keyboard.press("ControlOrMeta+a");
  expect(await page.evaluate(() => window.getSelection()?.toString() ?? "")).toBe("");

  await openProduct(page, "Sheets");
  await page.getByRole("button", { name: /Blank spreadsheet/ }).click();
  await saved(page);
  await page.keyboard.press("ControlOrMeta+a");
  expect(await page.evaluate(() => window.getSelection()?.toString() ?? "")).toBe("");
});

test("Smart Tables: compact single-row header without menubar, More actions menu, comments/history handoff, immediate watermark repaint, and zh-CN parity", async ({ page }, info) => {
  test.setTimeout(180_000);
  await openProduct(page, "Smart Tables");
  await page.getByText("Product catalog").first().click();
  await saved(page, 60_000);

  // 0. Compact single-row header: no menubar, no duplicate Version history button (Univer BaseToolbar renders it),
  // while one-click Comments stays available alongside Create form, Share, and More actions.
  await expect(page.getByRole("menubar")).toHaveCount(0);
  const header = page.locator(".editor-header");
  await expect(header).toBeVisible();
  const headerBox = await header.boundingBox();
  expect(headerBox!.height).toBeLessThanOrEqual(52);
  await expect(header.getByRole("button", { name: "Version history", exact: true })).toHaveCount(0);
  await expect(header.getByRole("button", { name: "Comments", exact: true })).toBeVisible();
  await expect(header.getByRole("button", { name: "Create form", exact: true })).toBeVisible();
  await expect(header.getByRole("button", { name: "Share", exact: true })).toBeVisible();
  await info.attach("smart-tables-compact-header", { body: await page.screenshot(), contentType: "image/png" });

  // 1. More actions > New omits assistant commands without a model, and omits disabled stubs & header/toolbar duplicates.
  const moreButton = page.getByRole("button", { name: "More actions", exact: true });
  await moreButton.click();
  const rootLabels = page.locator(".ow-menu:not(.nested) .ow-menu-label");
  await expect(rootLabels.getByText("Create form from table", { exact: true })).toBeVisible();
  await expect(rootLabels.getByText("Notification settings", { exact: true })).toBeVisible();
  for (const omitted of ["Accessibility", "Print", "Email", "Rename", "Move", "Version history", "Comments", "Use record as evidence…"]) {
    await expect(rootLabels.getByText(omitted, { exact: true })).toHaveCount(0);
  }
  await page.getByRole("menuitem", { name: "New", exact: true }).hover();
  await expect(page.locator(".ow-menu.nested .ow-menu-item .ow-menu-label")).toHaveText([
    "Smart table", "From a template",
  ]);
  await expect(page.locator(".ow-menu.nested .ow-menu-item .ow-menu-mark svg")).toHaveCount(2);
  await page.keyboard.press("Escape");
  await page.getByRole("menuitem", { name: "Help", exact: true }).hover();
  await expect(page.locator(".ow-menu.nested .ow-menu-item .ow-menu-label")).toHaveText([
    "Univer documentation", "Feature availability on phones",
  ]);
  await page.keyboard.press("Escape");
  await page.keyboard.press("Escape");

  // 2. Mod+A outside inputs must not select shell header DOM text.
  await page.getByText("Still life", { exact: true }).first().click();
  await page.keyboard.press("ControlOrMeta+a");
  expect(await page.evaluate(() => window.getSelection()?.toString() ?? "")).toBe("");

  // 3. Watermark applies and clears immediately on the active Base canvas without switching views.
  const baseCanvas = page.locator(".univer-host canvas:visible").first();
  await expect(baseCanvas).toBeVisible();
  const sampleCanvas = () => baseCanvas.evaluate((el: HTMLCanvasElement) => el.toDataURL());
  const beforeDraft = await sampleCanvas();
  await moreButton.click();
  await page.getByRole("menuitem", { name: "Watermark", exact: true }).hover();
  await expect(page.locator(".ow-menu.nested .ow-menu-item .ow-menu-mark svg")).toHaveCount(5);
  await page.locator(".ow-menu.nested .ow-menu-label").getByText("Draft", { exact: true }).click();
  await expect.poll(sampleCanvas, { timeout: 10_000 }).not.toBe(beforeDraft);

  // Switch to Grid view ("All records") and confirm clearing Watermark repaints immediately there too.
  await page.getByText("All records", { exact: true }).first().click();
  await page.waitForTimeout(500);
  const gridWithDraft = await sampleCanvas();
  await editorMenu(page, "Watermark", "No watermark");
  await expect.poll(sampleCanvas, { timeout: 10_000 }).not.toBe(gridWithDraft);

  // 4. Comments: compact header Comments button toggles open and closed, closes native Version history before opening, and record comments persist.
  const sidebar = page.locator('[data-u-comp="sidebar"]');
  const commentsBtn = header.getByRole("button", { name: "Comments", exact: true });
  await commentsBtn.click();
  await expect(sidebar).toBeVisible({ timeout: 10_000 });
  await expect(sidebar).toContainText("Comments");
  await commentsBtn.click();
  await expect(sidebar).toBeHidden({ timeout: 10_000 });

  // Open Version history via Univer BaseToolbar, then invoke Comments: Version history overlay must close so panels never stack.
  await page.locator(".univer-host").getByRole("button", { name: "Version history", exact: true }).click();
  const historyBack = page.getByRole("button", { name: "Back", exact: true }).first();
  await expect(historyBack).toBeVisible({ timeout: 20_000 });
  await commentsBtn.click();
  await expect(historyBack).toBeHidden({ timeout: 10_000 });
  await expect(sidebar).toBeVisible({ timeout: 10_000 });
  await commentsBtn.click();
  await expect(sidebar).toBeHidden({ timeout: 10_000 });

  // Add a real comment on the first record via Grid context menu and verify it renders in the Comments panel.
  const box = await baseCanvas.boundingBox();
  expect(box).not.toBeNull();
  await page.mouse.click(box!.x + 120, box!.y + 60, { button: "right" });
  await page.getByText("Add comment", { exact: true }).click();
  await expect(sidebar).toBeVisible({ timeout: 10_000 });
  await sidebar.locator("canvas").first().click();
  await page.keyboard.type("Verify Base record comment");
  await sidebar.getByRole("button", { name: "Comment", exact: true }).last().click();
  await expect(sidebar).toContainText("Verify Base record comment", { timeout: 15_000 });
  await commentsBtn.click();
  await expect(sidebar).toBeHidden({ timeout: 10_000 });

  // 5. More actions > New > From a template opens the Smart table template picker and creates a new Smart table.
  await editorMenu(page, "New", "From a template");
  const templateDialog = page.getByRole("dialog", { name: "Smart table templates" });
  await expect(templateDialog).toBeVisible({ timeout: 10_000 });
  await templateDialog.getByRole("button", { name: /Team tasks/i }).first().click();
  await expect(templateDialog).toHaveCount(0);
  await saved(page, 60_000);
  await expect(page.getByRole("textbox", { name: "File name", exact: true })).toHaveValue("Team tasks");

  // 6. Verify zh-CN menu parity (More actions > New, Form, Notification settings, and template picker), restoring en-US.
  try {
    await editorMenu(page, "Language", "简体中文");
    const zhMore = page.getByRole("button", { name: "更多操作", exact: true });
    await expect(zhMore).toBeVisible({ timeout: 15_000 });
    await expect(page.getByRole("menubar")).toHaveCount(0);
    await zhMore.click();
    await expect(page.locator(".ow-menu:not(.nested) .ow-menu-label").getByText("从智能表格创建表单", { exact: true })).toBeVisible();
    await expect(page.locator(".ow-menu:not(.nested) .ow-menu-label").getByText("通知设置", { exact: true })).toBeVisible();
    await page.getByRole("menuitem", { name: "新建", exact: true }).hover();
    await expect(page.locator(".ow-menu.nested .ow-menu-item .ow-menu-label")).toHaveText(["智能表格", "来自模板"]);
    await page.keyboard.press("Escape");
    await page.keyboard.press("Escape");
    await editorMenu(page, "新建", "来自模板");
    const zhTemplateDialog = page.getByRole("dialog", { name: "智能表格模板" });
    await expect(zhTemplateDialog).toBeVisible({ timeout: 10_000 });
    try {
      await expect(zhTemplateDialog.getByRole("button", { name: /^产品目录/ })).toBeVisible();
      await expect(zhTemplateDialog.getByRole("button", { name: /^团队任务/ })).toBeVisible();
    } finally {
      // The dialog must not block the language menu if a translated label regresses.
      await zhTemplateDialog.getByRole("button", { name: "取消", exact: true }).click();
    }
    await expect(zhTemplateDialog).toHaveCount(0);
  } finally {
    await editorMenu(page, "语言", "English").catch(() => {});
  }
  await expect(page.getByRole("button", { name: "More actions", exact: true })).toBeVisible({ timeout: 15_000 });
});

test("Whiteboard keeps the floating panel and Share in place while saving and reconnecting", async ({ page, request }) => {
  test.setTimeout(90_000);
  const { id } = await tool(request, "office_document_create", { kind: "board", name: "Sprint architecture" });

  const reconnect = Promise.withResolvers<void>();
  let disconnect: (() => Promise<void>) | undefined;
  await page.routeWebSocket(/\/universer-api\/comb\/connect/, socket => {
    const server = socket.connectToServer();
    if (!disconnect) disconnect = async () => { await socket.close(); await server.close(); };
    else server.onMessage(async message => { await reconnect.promise; socket.send(message); });
  });
  await page.goto(`/#/file/${id}`);
  await saved(page, 30_000);
  await page.evaluate(() => document.fonts.ready);
  const panel = page.locator(".editor-float");
  const status = panel.getByRole("status");
  const share = panel.getByRole("button", { name: "Share", exact: true });
  const positions = () => Promise.all([panel.boundingBox(), status.boundingBox(), share.boundingBox()]);
  const initial = await positions();
  const icon = status.locator("svg");
  const savedPath = await icon.locator("path").getAttribute("d");

  // Hold submission while the board saves a new text element.
  const submit = Promise.withResolvers<void>();
  await page.route("**/universer-api/comb/**", async route => {
    if (route.request().method() === "POST") await submit.promise;
    await route.continue();
  });
  try {
    await page.getByRole("button", { name: "Text", exact: true }).click();
    await page.locator(".univer-host").click({ position: { x: 480, y: 320 } });
    await page.keyboard.type("New idea");
    await page.locator(".univer-host").click({ position: { x: 780, y: 450 } });
    await expect(status).toHaveText("Saving…");
    await expect(status).toHaveAttribute("title", "Saving…");
    await expect(icon).toHaveCSS("animation-name", "ow-save-spin");
    expect(await positions()).toEqual(initial);
  } finally { submit.resolve(); }
  await saved(page, 20_000);
  try {
    await disconnect!();
    await expect(status).toHaveText("Trying to connect…");
    await page.emulateMedia({ reducedMotion: "reduce" });
    await expect(icon).toHaveCSS("animation-name", "none");
    expect(await positions()).toEqual(initial);
  } finally { reconnect.resolve(); }
  await saved(page, 20_000);
  await expect(icon.locator("path")).toHaveAttribute("d", savedPath!);
  expect(await positions()).toEqual(initial);
});

test("Whiteboard: full-bleed canvas with floating top-start logo menu, inline rename, Share, non-overlap and exit", async ({ page }, info) => {
  test.setTimeout(120_000);
  await openProduct(page, "Whiteboard");
  await page.getByRole("button", { name: /Blank whiteboard/ }).click();
  await saved(page, 30_000);

  // Full-bleed canvas: no top header bar and no menubar.
  await expect(page.locator(".editor-header")).toHaveCount(0);
  await expect(page.getByRole("menubar")).toHaveCount(0);

  // Floating top-start capsule holds Whiteboard menu, inline rename, save status, and Share without touching SDK's top-right toolbar.
  const floatBar = page.locator(".editor-float");
  const canvasHost = page.locator(".univer-host");
  const sdkTopRight = page.locator('[data-board-top-right-menu="true"]');
  await expect(floatBar).toBeVisible();
  await expect(sdkTopRight).toBeVisible();
  const [floatBox, canvasBox, rightBox] = await Promise.all([floatBar.boundingBox(), canvasHost.boundingBox(), sdkTopRight.boundingBox()]);
  expect(floatBox).not.toBeNull();
  expect(canvasBox).not.toBeNull();
  expect(rightBox).not.toBeNull();
  expect(Math.abs(floatBox!.x - canvasBox!.x - 20)).toBeLessThanOrEqual(4);
  expect(Math.abs(floatBox!.y - canvasBox!.y - 20)).toBeLessThanOrEqual(4);
  expect(floatBox!.x + floatBox!.width).toBeLessThan(rightBox!.x);

  // Opening Univer's docked 260 px Shape Sidebar shifts the floating capsule clear of it and restores it on close.
  await page.locator('.univer-host button[aria-label="Shape"]:visible, .univer-host button[title="Shape"]:visible').first().click();
  await page.getByText("More shapes", { exact: false }).first().click();
  const shapePanel = page.locator("[data-board-shape-panel]").first();
  await expect(shapePanel).toBeVisible();
  await expect.poll(async () => (await floatBar.boundingBox())!.x).toBeGreaterThanOrEqual(canvasBox!.x + 276);
  await shapePanel.locator("button").first().click();
  await expect(shapePanel).toBeHidden();
  await expect.poll(async () => Math.abs((await floatBar.boundingBox())!.x - canvasBox!.x - 20)).toBeLessThanOrEqual(4);

  // Inline rename and Share trigger are directly exposed on the floating capsule.
  const titleInput = floatBar.getByRole("textbox", { name: "File name", exact: true });
  await titleInput.click();
  await titleInput.fill("Sprint architecture");
  await titleInput.press("Enter");
  await expect(titleInput).toHaveValue("Sprint architecture");
  await floatBar.getByRole("button", { name: "Share", exact: true }).click();
  await expect(page.getByRole("button", { name: "Copy link", exact: true })).toBeVisible();
  await page.keyboard.press("Escape");

  // Logo menu omits redundant SDK-owned items (Print, Undo, Cut, Chart, Accessibility) and keeps workspace actions + exit.
  const logoMenu = floatBar.getByRole("button", { name: "Whiteboard menu", exact: true });
  await logoMenu.click();
  const menuLabels = page.locator(".ow-menu:not(.nested) .ow-menu-label");
  await expect(menuLabels.first()).toHaveText("Whiteboard home");
  await expect(menuLabels.getByText("Download", { exact: true })).toBeVisible();
  await expect(menuLabels.getByText("Settings", { exact: true })).toBeVisible();
  await expect(menuLabels.getByText("Protected parts", { exact: true })).toBeVisible();
  for (const omitted of ["Print", "Undo", "Cut", "Chart", "Rename", "Accessibility"]) {
    await expect(menuLabels.getByText(omitted, { exact: true })).toHaveCount(0);
  }
  await info.attach("whiteboard-floating-menu", { body: await page.screenshot(), contentType: "image/png" });

  // Exiting via the floating logo menu returns to Whiteboard home with the renamed board saved.
  await menuLabels.first().click();
  await expect(page.getByRole("heading", { name: "Recent whiteboards" })).toBeVisible({ timeout: 30_000 });
  await expect(page.locator(".ph-card-title").first()).toHaveText("Sprint architecture");
});

/** Builds a minimal single-page scanned-image PDF (an embedded RGB XObject filling the center of the page). */
function minimalScannedPdf(): Buffer {
  const width = 32;
  const height = 32;
  const rgb = Buffer.alloc(width * height * 3);
  for (let y = 0; y < height; y++) {
    for (let x = 0; x < width; x++) {
      const idx = (y * width + x) * 3;
      const red = ((x >> 3) + (y >> 3)) % 2 === 0;
      rgb[idx] = red ? 210 : 30;
      rgb[idx + 1] = 40;
      rgb[idx + 2] = red ? 40 : 210;
    }
  }
  const content = Buffer.from("q 400 0 0 400 100 220 cm /Im0 Do Q\n", "latin1");
  const objects: Buffer[] = [
    Buffer.from("1 0 obj\n<< /Type /Catalog /Pages 2 0 R >>\nendobj\n", "latin1"),
    Buffer.from("2 0 obj\n<< /Type /Pages /Kids [3 0 R] /Count 1 >>\nendobj\n", "latin1"),
    Buffer.from("3 0 obj\n<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Resources << /XObject << /Im0 4 0 R >> >> /Contents 5 0 R >>\nendobj\n", "latin1"),
    Buffer.concat([
      Buffer.from(`4 0 obj\n<< /Type /XObject /Subtype /Image /Width ${width} /Height ${height} /ColorSpace /DeviceRGB /BitsPerComponent 8 /Length ${rgb.length} >>\nstream\n`, "latin1"),
      rgb,
      Buffer.from("\nendstream\nendobj\n", "latin1"),
    ]),
    Buffer.concat([
      Buffer.from(`5 0 obj\n<< /Length ${content.length} >>\nstream\n`, "latin1"),
      content,
      Buffer.from("endstream\nendobj\n", "latin1"),
    ]),
  ];
  const header = Buffer.from("%PDF-1.4\n", "latin1");
  const offsets: number[] = [];
  let cursor = header.length;
  for (const obj of objects) {
    offsets.push(cursor);
    cursor += obj.length;
  }
  const xref = [
    `xref\n0 ${objects.length + 1}\n0000000000 65535 f \n`,
    ...offsets.map((offset) => `${String(offset).padStart(10, "0")} 00000 n \n`),
    `trailer\n<< /Size ${objects.length + 1} /Root 1 0 R >>\nstartxref\n${cursor}\n%%EOF\n`,
  ].join("");
  return Buffer.concat([header, ...objects, Buffer.from(xref, "latin1")]);
}

const RED_PNG = Buffer.from("iVBORw0KGgoAAAANSUhEUgAAAAgAAAAICAIAAABLbSncAAAAEUlEQVR4nGO4IyeHFTEMLQkAid1GAXiz9RcAAAAASUVORK5CYII=", "base64");

test("Organize pages commits the active PDF edit and switches between the toolbar and View menu", async ({ page }) => {
  await openProduct(page, "PDF");
  await page.getByRole("button", { name: /Blank PDF/ }).click();
  await saved(page, 30_000);
  await page.getByRole("button", { name: "Text box", exact: true }).click();
  await page.keyboard.type("Keep this edit");
  const organize = page.getByRole("button", { name: "Organize pages", exact: true });
  await organize.click();
  const pages = page.getByRole("region", { name: "Organize pages", exact: true });
  await expect(pages).toBeVisible();
  await expect(organize).toHaveAttribute("aria-pressed", "true");
  await expect(page.getByRole("button", { name: "Text box", exact: true })).toBeDisabled();
  await pages.getByRole("button", { name: "Insert blank page" }).click();
  await expect(pages.locator("[data-pdf-organizer-page-id]")).toHaveCount(2);
  await menu(page, "View");
  const entry = page.getByRole("menuitemcheckbox", { name: "Organize pages", exact: true });
  await expect(entry).toHaveAttribute("aria-checked", "true");
  await entry.click();
  await expect(pages).toBeHidden();
  await expect(organize).toHaveAttribute("aria-pressed", "false");
  await expect(page.getByRole("button", { name: "Text box", exact: true })).toBeEnabled();
  await saved(page, 30_000);
  await page.reload();
  await saved(page, 30_000);
  await menu(page, "View", "Organize pages");
  await expect(pages.locator("[data-pdf-organizer-page-id]")).toHaveCount(2);
  await organize.click();
  await expect(pages).toBeHidden();
  const { data } = await downloadSnapshot(page);
  const overlays = Object.values(data.editState.overlayObjects) as Array<{ object: { type: string; runs?: { text: string }[] } }>;
  const textBox = overlays.find(({ object }) => object.type === "textBox");
  expect(textBox?.object.runs?.map(run => run.text).join("")).toBe("Keep this edit");
});

test("PDF menus provide icons, text alignment, table grid picker, list style presets, active-page image insertion, image rotation gating, and scanned PDF import/export", async ({ page }) => {
  test.setTimeout(120_000);
  await openProduct(page, "PDF");
  await page.getByRole("button", { name: /Blank PDF/ }).click();
  await saved(page);

  const measureLargestCanvas = () => page.evaluate(() => {
    const canvases = Array.from(document.querySelectorAll(".univer-host canvas")) as HTMLCanvasElement[];
    let best = { w: 0, h: 0, nonWhite: 0, minX: Infinity, maxX: -1 };
    for (const c of canvases) {
      if (c.width * c.height <= best.w * best.h) continue;
      const ctx = c.getContext("2d");
      if (!ctx) continue;
      const d = ctx.getImageData(0, 0, c.width, c.height).data;
      let nonWhite = 0, minX = Infinity, maxX = -1;
      for (let y = 0; y < c.height; y++) {
        for (let x = 0; x < c.width; x++) {
          const i = (y * c.width + x) * 4;
          if (d[i + 3] > 20 && (d[i] < 240 || d[i + 1] < 240 || d[i + 2] < 240)) {
            nonWhite++;
            if (x < minX) minX = x;
            if (x > maxX) maxX = x;
          }
        }
      }
      best = { w: c.width, h: c.height, nonWhite, minX, maxX };
    }
    return best;
  });

  // 1. Every top-level PDF menu entry (including Tools) renders an SVG icon.
  for (const menuName of ["File", "Edit", "View", "Insert", "Format", "Arrange", "Tools", "Help"]) {
    await page.getByRole("menubar").getByRole("menuitem", { name: menuName, exact: true }).click();
    const missingIcons = await page.locator(".ow-menu:not(.nested) .ow-menu-item").evaluateAll((items) =>
      items.filter((el) => !el.querySelector(".ow-menu-mark svg")).map((el) => el.getAttribute("data-entry")));
    expect(missingIcons, `${menuName} menu missing icons`).toEqual([]);
    await page.keyboard.press("Escape");
  }

  // 2. Text box alignment visually shifts text Left / Center / Right; Justified is disabled on plain text boxes.
  await page.getByRole("button", { name: "Text box", exact: true }).click();
  await page.keyboard.type("ALIGN");
  const alignBtn = page.getByRole("button", { name: "Align", exact: true });
  await expect(alignBtn).toBeEnabled();
  await alignBtn.click();
  await expect(page.getByRole("menuitemcheckbox", { name: "Justified", exact: true })).toHaveAttribute("aria-disabled", "true");
  await page.getByRole("menuitemcheckbox", { name: "Left", exact: true }).click();
  await expect.poll(async () => (await measureLargestCanvas()).nonWhite).toBeGreaterThan(50);
  const leftPixels = await measureLargestCanvas();

  await alignBtn.click();
  await page.getByRole("menuitemcheckbox", { name: "Right", exact: true }).click();
  await expect.poll(async () => (await measureLargestCanvas()).minX).toBeGreaterThan(leftPixels.minX + 80);
  const rightPixels = await measureLargestCanvas();

  await alignBtn.click();
  await page.getByRole("menuitemcheckbox", { name: "Center", exact: true }).click();
  await expect.poll(async () => (await measureLargestCanvas()).minX).toBeLessThan(rightPixels.minX - 30);
  const centerPixels = await measureLargestCanvas();
  expect(centerPixels.minX).toBeGreaterThan(leftPixels.minX + 30);

  // 3. With a text box selected, Format > Image is disabled and Arrange exposes Order & Flip (no image-only Rotate).
  await page.getByRole("menubar").getByRole("menuitem", { name: "Format", exact: true }).click();
  await expect(page.locator('[data-entry="format.image"]')).toHaveAttribute("aria-disabled", "true");
  await expect(page.locator('[data-entry="format.alignment"]')).not.toHaveAttribute("aria-disabled", "true");
  await page.keyboard.press("Escape");
  await page.getByRole("menubar").getByRole("menuitem", { name: "Arrange", exact: true }).click();
  await expect(page.locator(".ow-menu:not(.nested) .ow-menu-item .ow-menu-label")).toHaveText(["Order", "Flip"]);
  await page.keyboard.press("Escape");

  // 4. Story-backed Paragraph supports Justified alignment.
  await menu(page, "Insert", "Paragraph");
  await page.keyboard.type("Justify test");
  await alignBtn.click();
  const justifyItem = page.getByRole("menuitemcheckbox", { name: "Justified", exact: true });
  await expect(justifyItem).not.toHaveAttribute("aria-disabled", "true");
  await justifyItem.click();

  // 5. Insert > Table opens interactive TableGridPicker and inserts chosen dimensions.
  await menu(page, "Insert", "Table");
  await expect(page.locator(".office-table-picker")).toBeVisible();
  const cell = page.locator('.office-table-cell[data-row="3"][data-col="4"]');
  await cell.hover();
  await expect(page.locator(".office-table-size")).toHaveText("4 × 3");
  await cell.click();
  await expect(page.locator(".office-table-picker")).toHaveCount(0);

  // 6. Insert > List offers 3x2 visual grids for all 6 bulleted and 6 numbered SDK presets.
  await page.getByRole("menubar").getByRole("menuitem", { name: "Insert", exact: true }).click();
  await page.locator('[data-entry="insert.list"]').hover();
  await page.locator('[data-entry="insert.list.bullet"]').hover();
  await expect(page.locator(".ow-preset-grid .ow-preset-tile")).toHaveCount(6);
  await page.locator('[data-entry="insert.list.bullet.unorderedCheck"]').click();

  await page.getByRole("menubar").getByRole("menuitem", { name: "Insert", exact: true }).click();
  await page.locator('[data-entry="insert.list"]').hover();
  await page.locator('[data-entry="insert.list.ordered"]').hover();
  await expect(page.locator(".ow-preset-grid .ow-preset-tile")).toHaveCount(6);
  await page.locator('[data-entry="insert.list.ordered.orderedMultilevel"]').click();

  // 7. Adding Page 2 and inserting an image places it on Page 2, and Format > Image > Rotate clockwise 90° succeeds.
  await page.getByRole("button", { name: "Page", exact: true }).click();
  const uploaded = page.waitForResponse((response) => response.url().includes("/universer-api/stream/file/upload") && response.status() === 200);
  const [imgChooser] = await Promise.all([
    page.waitForEvent("filechooser"),
    page.getByRole("button", { name: "Image", exact: true }).click(),
  ]);
  await imgChooser.setFiles({ name: "red.png", mimeType: "image/png", buffer: RED_PNG });
  await uploaded;
  await expect.poll(async () => {
    const current = await downloadSnapshot(page);
    const items = Object.values(current.data.editState.overlayObjects ?? {}) as Array<{ object: { type: string } }>;
    return items.some((item) => item.object.type === "image");
  }, { timeout: 20_000 }).toBe(true);
  await saved(page);
  const snap = await downloadSnapshot(page);
  const overlays = Object.values(snap.data.editState.overlayObjects) as Array<{ pageId: string; object: { type: string; rows?: unknown[]; columns?: unknown[] } }>;
  const insertedTable = overlays.find((o) => o.object.type === "table");
  expect(insertedTable?.object.rows).toHaveLength(3);
  expect(insertedTable?.object.columns).toHaveLength(4);
  const insertedImage = overlays.find((o) => o.object.type === "image");
  expect(insertedImage).toBeTruthy();
  expect(insertedImage?.pageId).not.toBe(snap.data.document.pages[0].id);
  const stories = Object.values(snap.data.editState.overlayTextStories) as Array<{ blocks?: Array<{ align?: string }>; lists?: Record<string, { kind?: string }> }>;
  expect(stories.some((s) => s.blocks?.some((b) => b.align === "justify"))).toBe(true);
  const listKinds = stories.flatMap((s) => Object.values(s.lists ?? {}).map((l) => l.kind));
  expect(listKinds).toContain("unordered");
  expect(listKinds).toContain("ordered");

  await menu(page, "Format", "Image", "Rotate clockwise 90°");
  await expect(page.locator('.editor-error[role="alert"]')).toHaveCount(0);

  // 8. Importing a scanned-image PDF via File > Import converts on server, renders non-blank pixels, and exports valid PDF.
  const prevUrl = page.url();
  const [pdfChooser] = await Promise.all([
    page.waitForEvent("filechooser"),
    menu(page, "File", "Import"),
  ]);
  await pdfChooser.setFiles({ name: "scanned-check.pdf", mimeType: "application/pdf", buffer: minimalScannedPdf() });
  await expect.poll(() => page.url(), { timeout: 30_000 }).not.toBe(prevUrl);
  await saved(page, 30_000);
  await expect.poll(async () => (await measureLargestCanvas()).nonWhite, { timeout: 20_000 }).toBeGreaterThan(1000);

  const [download] = await Promise.all([
    page.waitForEvent("download", { timeout: 30_000 }),
    menu(page, "File", "Download", "PDF Document (.pdf)"),
  ]);
  const exportedBytes = await readFile((await download.path())!);
  expect(exportedBytes.subarray(0, 5).toString("latin1")).toBe("%PDF-");
  expect(exportedBytes.byteLength).toBeGreaterThan(200);
  await expect(page.locator('.editor-error[role="alert"]')).toHaveCount(0);
});
