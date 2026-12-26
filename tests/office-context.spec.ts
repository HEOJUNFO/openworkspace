import { expect, test, type Page } from "@playwright/test";
import { downloadSnapshot, menu, openProduct, resource, saved, startEmpty } from "./support/workspace";

test.beforeEach(startEmpty);

async function blank(page: Page, product: string) {
  await openProduct(page, product);
  await page.getByRole("button", { name: /^Blank / }).first().click();
  await saved(page, 30_000);
}

async function reopen(page: Page) {
  // Download flushes the editor's pending operations before checking the saved copy.
  await downloadSnapshot(page);
  await saved(page, 30_000);
  await page.reload();
  await saved(page, 30_000);
  return downloadSnapshot(page);
}

for (const product of ["Docs", "Smart Docs", "Sheets", "Slides", "Smart Tables", "Whiteboard"]) {
  test(`${product} opens and closes the localized Comments panel without changing the SDK sidebar snapshot`, async ({ page }) => {
    const errors: string[] = [];
    page.on("pageerror", (error) => errors.push(error.message));
    await blank(page, product);
    const comments = page.getByRole("button", { name: /^(Open )?comments$/i }).first();
    const header = page.locator('[data-u-comp="sidebar"] header');
    await comments.click();
    await expect(header.getByText("Comments", { exact: true })).toBeVisible();
    await header.getByRole("button").first().click();
    await expect(header).toBeHidden();
    await comments.click();
    await expect(header.getByText("Comments", { exact: true })).toBeVisible();
    expect(errors).toEqual([]);
  });
}

for (const product of ["Docs", "Smart Docs"]) {
  test(`${product} enables SmartArt tools for the selected diagram and saves the design and nodes`, async ({ page }, info) => {
    await blank(page, product);
    await menu(page, "Format");
    await expect(page.getByRole("menuitem", { name: "SmartArt", exact: true })).toBeDisabled();
    await page.keyboard.press("Escape");
    await menu(page, "Insert", "SmartArt");
    await page.getByRole("button", { name: "Basic Process", exact: true }).click();
    await saved(page, 30_000);
    await page.mouse.click(450, 275);
    await menu(page, "Format", "SmartArt", "Layout");
    await page.getByRole("button", { name: "Step Up Process", exact: true }).click();
    await menu(page, "Format", "SmartArt", "Change colors");
    await page.getByRole("button", { name: "Color scheme 2", exact: true }).first().click();
    await menu(page, "Format", "SmartArt", "SmartArt styles");
    await page.getByRole("button", { name: "White Outline", exact: true }).click();
    await menu(page, "Format");
    const design = page.getByRole("menuitem", { name: "SmartArt", exact: true });
    await design.focus();
    await design.press("ArrowRight");
    await expect(page.getByRole("menuitem", { name: "Layout", exact: true })).toBeFocused();
    for (const name of ["Change colors", "SmartArt styles", "Add and edit shapes"]) {
      await page.keyboard.press("ArrowDown");
      await expect(page.getByRole("menuitem", { name, exact: true })).toBeFocused();
    }
    await page.keyboard.press("ArrowRight");
    const add = page.getByRole("button", { name: "Add shape", exact: true });
    await expect(add).toBeFocused();
    await info.attach("document-diagram-menu", { body: await page.screenshot(), contentType: "image/png" });
    if (product === "Docs") await page.keyboard.press("Enter");
    else await add.click();
    const after = page.getByRole("menuitem", { name: "Add shape after", exact: true });
    await expect(after).toBeVisible();
    await saved(page, 30_000);
    await after.click();
    await expect(page.locator("[data-smart-art-text-node-id] input")).toHaveCount(4);
    await page.mouse.click(1000, 650);
    const [shape] = JSON.parse(resource(await reopen(page), "DOC_SHAPE_PLUGIN"));
    const diagram = shape.shapeData.smartArt;
    expect(diagram.layout.id).toMatch(/\/StepUpProcess$/);
    expect(diagram.style.quickStyleId).toMatch(/\/simple2$/);
    expect(diagram.style.colorStyleId).toMatch(/\/accent0_2$/);
    expect(diagram.rootNodeIds).toHaveLength(4);
  });
}

for (const product of ["Docs", "Smart Docs", "Slides"]) {
  test(`${product} menu search follows the selected SmartArt and opens its gallery by keyboard`, async ({ page }) => {
    await blank(page, product);
    const search = page.getByRole("combobox", { name: "Search the menus" });
    const results = page.getByRole("option");
    await page.keyboard.press("Alt+Slash");
    await expect(search).toBeFocused();
    await search.fill("SmartArt");
    await expect(results.first()).toContainText("Insert");
    await search.press("Enter");
    await page.getByRole("button", { name: "Basic Process", exact: true }).click();
    await saved(page, 30_000);
    if (product !== "Slides") await page.mouse.click(450, 275);
    await search.fill("SmartArt");
    await expect(results.first()).toContainText("Format");
    await search.fill("SmartArt colors");
    await expect(results.first()).toContainText("Change colors");
    await search.press("Enter");
    const gallery = page.getByRole("menu", { name: "Change colors" });
    await expect(gallery.locator("button:enabled").first()).toBeFocused();
    await page.keyboard.press("Escape");
    await expect(gallery).toBeHidden();
    if (product === "Slides") {
      for (const label of ["Promote", "Move up"]) {
        await search.fill(label);
        await expect(results.filter({ hasText: "Format › SmartArt" })).toBeDisabled();
      }
    }
    await search.fill(product === "Slides" ? "Add shape after" : "Add shape");
    await search.press("Enter");
    if (product !== "Slides") await page.getByRole("button", { name: "Add shape", exact: true }).click();
    await page.getByRole("menuitem", { name: "Add shape after", exact: true }).click();
    await page.mouse.click(1055, 681);
    await search.fill("SmartArt colors");
    await expect(results).toHaveCount(0);
    await search.press("Escape");
    const snapshot = await reopen(page);
    const { data } = snapshot;
    const shape = product === "Slides" ? Object.values(data.slides[data.slideOrder[0]].elements)[0]
      : JSON.parse(resource(snapshot, "DOC_SHAPE_PLUGIN"))[0];
    expect(shape.shapeData.smartArt.rootNodeIds).toHaveLength(4);
  });
}

test("Docs removes the previous SmartArt extrusion when switching 3D styles", async ({ page }) => {
  await blank(page, "Docs");
  await menu(page, "Insert", "SmartArt");
  await page.getByRole("button", { name: "Basic Process", exact: true }).click();
  await saved(page, 30_000);
  for (const name of ["Brick Scene", "Inset"]) {
    await page.mouse.click(450, 275);
    await menu(page, "Format", "SmartArt", "SmartArt styles");
    await page.getByRole("button", { name, exact: true }).click();
    const [shape] = JSON.parse(resource(await reopen(page), "DOC_SHAPE_PLUGIN"));
    const diagram = shape.shapeData.smartArt;
    const parts = Object.values<{ shapeData: { shape3d?: { extrusionHeight?: number } } }>(diagram.presentationShapes);
    expect(diagram.style.quickStyleId).toMatch(name === "Brick Scene" ? /\/3d5$/ : /\/3d2$/);
    expect(parts.some(part => part.shapeData.shape3d?.extrusionHeight === 30)).toBe(name === "Brick Scene");
  }
});

test("Docs saves the outline level and citation style and opens the SDK note settings", async ({ page }) => {
  await blank(page, "Docs");
  await page.mouse.click(442, 259);
  await page.keyboard.type("Outline");
  await menu(page, "Tools", "Citations", "Table of contents level", "Level 1");
  await menu(page, "Tools", "Citations", "Citation style", "IEEE");
  const { data } = await reopen(page);
  expect(data.body.paragraphs[0].paragraphStyle.outlineLevel).toBe(0);
  await menu(page, "Tools", "Citations", "Citation style");
  await expect(page.getByRole("menuitemcheckbox", { name: "IEEE" })).toBeChecked();
  await page.mouse.click(1150, 635);
  await page.mouse.click(442, 259);
  await menu(page, "Insert", "Page elements", "Footnote");
  await page.keyboard.type("First note");
  await menu(page, "Tools", "Citations");
  await expect(page.getByRole("menuitem", { name: "Bibliography", exact: true })).toBeDisabled();
  await page.mouse.click(1150, 635);
  await page.mouse.click(452, 259);
  await menu(page, "Tools", "Citations", "Next footnote");
  for (const label of ["Next footnote", "Previous footnote", "Next endnote", "Previous endnote"]) {
    await expect(page.locator(".ow-menu.nested").last().getByText(label, { exact: true })).toBeVisible();
  }
  await page.mouse.click(1150, 635);
  await menu(page, "Tools", "Citations", "Note settings", "Footnote settings");
  await expect(page.getByRole("dialog")).toContainText("Footnote settings");
});

test("Docs inserts Works Cited through the bibliography menu and exposes citation sources", async ({ page }) => {
  await blank(page, "Docs");
  await page.mouse.click(442, 259);
  await page.keyboard.type("References");
  await page.keyboard.press("Enter");
  await menu(page, "Tools", "Citations", "Insert citation…");
  await expect(page.getByText(/Add new source/i).first()).toBeVisible();
  await page.mouse.click(1150, 635);
  await page.mouse.click(442, 259);
  await page.keyboard.press("End");
  await menu(page, "Tools", "Citations", "Bibliography", "Works Cited");
  // A new document has no sources. The editor reports this while inserting the field.
  await page.getByRole("dialog", { name: "Reference warnings" }).getByRole("button", { name: "Close", exact: true }).first().click();
  expect((await reopen(page)).data.body.dataStream).toContain("Works Cited");
});

test("Sheets saves quick conditional formatting and date validation rules", async ({ page }) => {
  await blank(page, "Sheets");
  const grid = page.locator('.univer-host canvas[id^="univer-sheet-main-canvas_"]');
  await grid.click({ position: { x: 76, y: 35 } });
  for (const value of ["12", "21", "25"]) {
    await page.keyboard.type(value);
    await page.keyboard.press("Enter");
  }
  const apply = async (x: number, y: number, group: string, submenu: string, preset: string) => {
    await grid.click({ position: { x, y } });
    await menu(page, group, submenu);
    // The default preset and its parent can share a label.
    await page.locator(".ow-menu.nested").getByRole("menuitem", { name: preset, exact: true }).click();
    await expect(page.getByRole("menu")).toHaveCount(0);
    await saved(page, 30_000);
  };
  await apply(76, 35, "Format", "Data bar", "Data bar");
  await apply(76, 60, "Format", "Icon set", "Shape");
  await apply(188, 35, "Insert", "Date", "Date & time");
  await apply(188, 60, "Insert", "Date", "Date");
  await grid.click({ position: { x: 76, y: 35 } });
  const snapshot = await reopen(page);
  const rules = resource(snapshot, "SHEET_CONDITIONAL_FORMATTING_PLUGIN");
  expect(rules).toContain('"dataBar"');
  expect(rules).toContain('"iconSet"');
  const validation = resource(snapshot, "SHEET_DATA_VALIDATION_PLUGIN");
  expect(validation).toContain('"showTime":true');
  expect(validation.match(/"type":"date"/g)).toHaveLength(2);
});

test("Sheets sets the crosshair color and saves the workbook calculation options", async ({ page }) => {
  await blank(page, "Sheets");
  await menu(page, "View", "Show", "Crosshair highlight color");
  await page.locator('.office-native-panel [style*="background-color"]').nth(2).click();
  await menu(page, "View", "Show");
  await expect(page.getByRole("menuitemcheckbox", { name: "Crosshair highlight", exact: true })).toBeChecked();
  await page.mouse.click(1150, 635);
  const search = page.getByRole("combobox", { name: "Search the menus" });
  await search.fill("Calculation options");
  await search.press("Enter");
  const dialog = page.getByRole("dialog");
  await dialog.getByText("Enable iterative calculation").click();
  await dialog.getByRole("button", { name: "OK", exact: true }).click();
  await expect(dialog).toBeHidden();
  expect((await reopen(page)).data.calculationSettings).toMatchObject({ iterativeCalculation: true });
});

test("Sheets adds and removes the worksheet background image", async ({ page }) => {
  await blank(page, "Sheets");
  const buffer = await page.screenshot({ clip: { x: 10, y: 10, width: 130, height: 93 } });
  await menu(page, "View", "Background image");
  await expect(page.getByRole("menuitem", { name: "Delete background image", exact: true })).toBeDisabled();
  const choosing = page.waitForEvent("filechooser");
  await page.getByText("Add background image", { exact: true }).click();
  const uploaded = page.waitForResponse(response => response.url().includes("/universer-api/stream/file/upload") && response.ok());
  await (await choosing).setFiles({ name: "background.png", mimeType: "image/png", buffer });
  await uploaded;
  await saved(page, 30_000);
  const { data } = await reopen(page);
  expect(data.sheets[data.sheetOrder[0]].backgroundImage).toBeTruthy();
  await menu(page, "View", "Background image", "Delete background image");
  const removed = await reopen(page);
  expect(removed.data.sheets[data.sheetOrder[0]].backgroundImage).toBeFalsy();
});

test("Smart Docs saves the appearance and lock of the active control", async ({ page }) => {
  await blank(page, "Smart Docs");
  await menu(page, "Insert", "Content controls", "Plain text");
  await menu(page, "Format", "Content control", "Appearance", "Start/end tags");
  await menu(page, "Format", "Content control", "Lock", "Control cannot be removed");
  const { data } = await reopen(page);
  expect(data.body.customRanges[0].properties).toMatchObject({ kind: "text", appearance: "tags", lock: "sdtLocked" });
});

test("Docs keeps next column, even page and odd page section breaks", async ({ page }) => {
  await blank(page, "Docs");
  await page.mouse.click(442, 259);
  for (const type of ["next column", "even page", "odd page"]) {
    await page.keyboard.type(type);
    await menu(page, "Insert", "Break", `Section break (${type})`);
    await expect(page.getByRole("menu")).toHaveCount(0);
    await saved(page, 30_000);
  }
  const sectionTypes = async () => {
    const { data } = await downloadSnapshot(page);
    return data.body.sectionBreaks.map((section: { sectionType?: number }) => section.sectionType);
  };
  const inserted = await sectionTypes();
  expect(inserted).toEqual(expect.arrayContaining([2, 4, 5]));
  await saved(page, 30_000);
  await page.reload();
  await saved(page, 30_000);
  expect(await sectionTypes()).toEqual(inserted);
});

test("Sheets keeps shrink to fit, opens print layout and reapplies and clears a filter", async ({ page }) => {
  await blank(page, "Sheets");
  const grid = page.locator('.univer-host canvas[id^="univer-sheet-main-canvas_"]');
  const first = { position: { x: 76, y: 35 } };
  await grid.click(first);
  for (const city of ["City", "Rome", "Paris"]) {
    await page.keyboard.type(city);
    await page.keyboard.press("Enter");
  }
  await grid.click(first);
  await menu(page, "Format", "Wrapping", "Shrink to fit");
  await menu(page, "View", "Print layout");
  await expect(page.getByRole("complementary", { name: "Sidebar panel" })).toContainText("Print layout");
  const { data } = await reopen(page);
  const cell = data.sheets[data.sheetOrder[0]].cellData[0][0];
  expect(data.styles[cell.s].stf).toBe(1);
  await grid.click(first);
  await menu(page, "Data");
  for (const name of ["Clear filter conditions", "Re-calc filter conditions", "Add a slicer", "Timeline"]) {
    await expect(page.getByRole("menuitem", { name, exact: true })).toBeDisabled();
  }
  await page.getByRole("menuitem", { name: "Create a filter", exact: true }).click();
  await grid.click({ position: { x: 127, y: 35 } });
  await page.getByRole("treeitem", { name: /Rome/ }).locator('[data-u-comp="checkbox"]').click();
  await page.getByRole("button", { name: "Confirm", exact: true }).click();
  const criteria = async () => JSON.parse(resource(await downloadSnapshot(page), "SHEET_FILTER_PLUGIN"))[data.sheetOrder[0]];
  await menu(page, "Data", "Re-calc filter conditions");
  expect((await criteria()).cachedFilteredOut).toEqual([1]);
  await menu(page, "Data", "Clear filter conditions");
  expect(await criteria()).toMatchObject({ filterColumns: [], cachedFilteredOut: [] });
});

test("Sheets extends a table when typing below it and keeps the new row after reopening", async ({ page }) => {
  await blank(page, "Sheets");
  const grid = page.locator('.univer-host canvas[id^="univer-sheet-main-canvas_"]');
  await grid.click({ position: { x: 76, y: 35 } });
  for (const city of ["City", "Rome", "Paris"]) {
    await page.keyboard.type(city);
    await page.keyboard.press("Enter");
  }
  await grid.click({ position: { x: 76, y: 35 } });
  await page.keyboard.press("Shift+ArrowDown");
  await page.keyboard.press("Shift+ArrowDown");
  await menu(page, "Format", "Convert to table");
  const dialog = page.getByRole("dialog");
  await dialog.getByRole("button", { name: /OK|Confirm/ }).click();
  await expect(dialog).toBeHidden();
  const address = page.locator('.univer-host [data-u-comp="defined-name"] input');
  await address.fill("A4");
  await address.press("Enter");
  await expect(address).not.toBeFocused();
  await page.keyboard.type("Berlin");
  await page.keyboard.press("Enter");
  await expect(address).toHaveValue("A5");
  const snapshot = await reopen(page);
  const id = snapshot.data.sheetOrder[0];
  expect(snapshot.data.sheets[id].cellData[3][0].v).toBe("Berlin");
  expect(JSON.parse(resource(snapshot, "SHEET_TABLE_PLUGIN"))[id].tables[0].range)
    .toMatchObject({ startRow: 0, endRow: 3, startColumn: 0, endColumn: 0 });
});

for (const timeline of [false, true]) {
  test(`Sheets inserts and saves a ${timeline ? "date timeline on a pivot table" : "slicer on a table"}`, async ({ page }) => {
    await blank(page, "Sheets");
    const grid = page.locator('.univer-host canvas[id^="univer-sheet-main-canvas_"]');
    await grid.click({ position: { x: 76, y: 35 } });
    const field = timeline ? "Date" : "City";
    for (const [label, value] of [[field, "Sales"], [timeline ? "2026-01-01" : "Rome", "10"], [timeline ? "2026-03-02" : "Paris", "20"]]) {
      await page.keyboard.type(label);
      await page.keyboard.press("Tab");
      await page.keyboard.type(value);
      await page.keyboard.press("Enter");
    }
    await grid.click({ position: { x: 76, y: 35 } });
    for (const key of ["Shift+ArrowRight", "Shift+ArrowDown", "Shift+ArrowDown"]) await page.keyboard.press(key);
    if (timeline) {
      await menu(page, "Insert", "Pivot chart", "With pivot table");
      await page.getByRole("button", { name: "OK", exact: true }).click();
      const fields = page.getByRole("complementary", { name: "Sidebar panel" }).locator('[data-u-comp="checkbox"]');
      await fields.first().click();
      await fields.nth(1).click();
      await saved(page, 30_000);
    } else {
      await menu(page, "Format", "Convert to table");
      await page.getByRole("dialog").getByRole("button", { name: /OK|Confirm/ }).click();
    }
    await grid.last().click({ position: { x: 76, y: 60 } });
    await menu(page, "Data", timeline ? "Timeline" : "Add a slicer");
    const dialog = page.getByRole("dialog");
    await expect(dialog).toContainText(timeline ? "Insert timeline" : "Insert slicer");
    await dialog.getByRole("button", { name: "Apply", exact: true }).click();
    await menu(page, "Format");
    await expect(page.getByRole("menuitem", { name: "Slicer", exact: true })).toBeEnabled();
    await page.keyboard.press("Escape");
    const controls = JSON.parse(resource(await reopen(page), "SHEET_SLICER_PLUGIN"));
    expect(timeline ? controls.timelines : controls.slicers).toHaveLength(1);
    expect(timeline ? controls.timelineCaches : controls.slicerCaches).toMatchObject([{ sourceName: field }]);
  });
}

test("Sheets keeps the selected border style and color on all four edges", async ({ page }, info) => {
  await blank(page, "Sheets");
  await page.locator('.univer-host canvas[id^="univer-sheet-main-canvas_"]').click({ position: { x: 66, y: 32 } });
  const borders = page.getByRole("button", { name: "Borders", exact: true });
  for (const [setting, value] of [["Border style", "Thick"], ["Border color", "#C81E1E"]]) {
    await borders.click();
    await page.getByRole("button", { name: setting, exact: true }).click();
    await page.getByRole("button", { name: value, exact: true }).first().click();
    await expect(page.locator(".office-native-panel")).toBeHidden();
  }
  await borders.click();
  await info.attach("border-controls", { body: await page.locator(".office-native-panel").screenshot(), contentType: "image/png" });
  await page.getByRole("button", { name: "All borders", exact: true }).click();
  const { data } = await reopen(page);
  const cell = data.sheets[data.sheetOrder[0]].cellData[0][0];
  for (const edge of ["t", "b", "l", "r"]) expect(data.styles[cell.s].bd[edge]).toMatchObject({ s: 13, cl: { rgb: "#c81e1e" } });
});

test("Slides pastes plain text and an image separately from the same clipboard contents", async ({ page }) => {
  await page.addInitScript(() => {
    const text = "Plain text from clipboard";
    const item = {
      types: ["text/plain", "image/png"],
      getType: (type: string) => fetch(type === "text/plain"
        ? "data:text/plain," + encodeURIComponent(text) : document.createElement("canvas").toDataURL()).then(response => response.blob()),
    };
    Object.defineProperty(navigator, "clipboard", { value: { readText: async () => text, read: async () => [item] } });
  });
  await blank(page, "Slides");
  await menu(page, "Edit", "Paste without formatting");
  await menu(page, "Edit", "Paste as image");
  const { data } = await reopen(page);
  const elements = Object.values(data.slides[data.slideOrder[0]].elements);
  expect(elements).toHaveLength(2);
  expect(JSON.stringify(elements)).toContain("Plain text from clipboard");
  expect(elements).toContainEqual(expect.objectContaining({ source: expect.any(String) }));
});

test("PDF Find uses the search panel and matches text on the page", async ({ page }) => {
  await blank(page, "PDF");
  await page.getByRole("button", { name: "Text box", exact: true }).click();
  await page.keyboard.type("Find this text");
  await page.mouse.click(690, 710);
  await menu(page, "Edit", "Find");
  const panel = page.locator("[data-pdf-search-panel]");
  await panel.locator("input").fill("Find");
  await expect(panel).toContainText("1/1");
});

test("Slides keeps the chosen theme and reopens its native gallery on that theme", async ({ page }) => {
  await blank(page, "Slides");
  await menu(page, "Slide", "Change theme");
  const gallery = page.getByRole("button", { name: "Gallery", exact: true });
  await gallery.click();
  await expect(gallery).toHaveAttribute("aria-pressed", "true");
  await page.mouse.click(1150, 635);
  expect((await reopen(page)).data.theme.id).toBe("gallery");
  const search = page.getByRole("combobox", { name: "Search the menus" });
  await search.fill("Change theme");
  await search.press("Enter");
  await expect(gallery).toHaveAttribute("aria-pressed", "true");
});

test("Slides edits the selected table cell and keeps the new row and theme", async ({ page }) => {
  await blank(page, "Slides");
  await menu(page, "Insert", "Table");
  await page.locator('.office-table-cell[data-row="3"][data-col="3"]').click();
  await saved(page, 30_000);
  // The first click selects the table. The next selects the cell for row and column operations.
  await page.mouse.click(669, 370);
  await menu(page, "Format", "Table");
  const insert = page.getByRole("menuitem", { name: "Insert row above" });
  if (await insert.isDisabled()) {
    await page.keyboard.press("Escape");
    await page.keyboard.press("Escape");
    await page.mouse.click(669, 370);
    await menu(page, "Format", "Table");
  }
  await insert.click();
  await menu(page, "Format", "Table", "Table styles");
  await page.getByRole("button", { name: "Table theme", exact: true }).click();
  await page.getByRole("button", { name: "Medium 17", exact: true }).click();
  await page.mouse.click(1055, 686);
  const { tables } = JSON.parse(resource(await reopen(page), "SLIDE_TABLE_PLUGIN"));
  const [table] = Object.values(tables) as { rows: unknown[]; styleId: string }[];
  expect(table.rows).toHaveLength(4);
  expect(table.styleId).toBe("univerOrangeMediumFirstColumn");
});

for (const product of ["Docs", "Sheets", "Slides"]) {
  test(`${product} saves a quick style when changing the selected shape`, async ({ page }) => {
    await blank(page, product);
    if (product === "Slides") {
      await page.getByRole("button", { name: "Shape", exact: true }).click();
      await menu(page, "Edit", "Select all");
    } else {
      await menu(page, "Insert", "Drawing");
      await page.locator(".office-shape-gallery button").nth(32).click();
      if (product === "Docs") await page.mouse.click(460, 270);
    }
    await menu(page, "Format", "Shape", "Quick styles");
    await page.locator(".office-native-panel button").last().click();
    await page.getByRole("menuitem", { name: "Change shape", exact: true }).click();
    await page.locator(".office-native-panel button").nth(25).click();
    await page.mouse.click(1092, 710);
    const snapshot = await reopen(page);
    const { data } = snapshot;
    const shape = product === "Slides"
      ? Object.values(data.slides[data.slideOrder[0]].elements)[0]
      : product === "Docs" ? JSON.parse(resource(snapshot, "DOC_SHAPE_PLUGIN"))[0]
        : JSON.parse(resource(snapshot, "SHEET_SHAPE_PLUGIN"))[data.sheetOrder[0]][0];
    expect(shape).toMatchObject({ shapeData: { shapeType: "halfFrame", fill: { color: "#548235" } } });
  });
}

for (const path of ["Format", "menu search"]) {
  test(`PDF preserves the inline text selection while opening ${path}`, async ({ page }) => {
    await blank(page, "PDF");
    await page.getByRole("button", { name: "Text box", exact: true }).click();
    await expect(page.locator('[data-u-comp="editor"][contenteditable="true"]:focus')).toBeAttached();
    await page.keyboard.type("Sample text");
    await page.keyboard.press("ControlOrMeta+a");
    if (path === "Format") await menu(page, "Format", "Text", "Bold");
    else {
      const search = page.getByRole("combobox", { name: "Search the menus" });
      await search.click();
      await search.fill("Bold");
      await search.press("Enter");
      await page.getByRole("menu").getByText("Bold", { exact: true }).click();
    }
    await page.mouse.click(723, 709);
    await expect(page.locator("[data-pdf-docs-text-editor]")).toHaveCount(0);
    await saved(page, 30_000);
    const { data } = await reopen(page);
    const [entry] = Object.values(data.editState.overlayObjects);
    expect(entry).toMatchObject({ object: { type: "textBox", runs: [expect.objectContaining({ text: "Sample text", bold: true })] } });
  });
}

test("PDF replaces an image in place and saves the new asset", async ({ page }) => {
  await blank(page, "PDF");
  const upload = async (replace: boolean) => {
    const buffer = await page.screenshot({ clip: { x: 10, y: replace ? 80 : 10, width: 130, height: 93 } });
    const choosing = page.waitForEvent("filechooser");
    if (replace) await menu(page, "Format", "Image", "Replace image");
    else await page.getByRole("button", { name: "Image", exact: true }).click();
    const uploaded = page.waitForResponse(response => response.url().includes("/universer-api/stream/file/upload") && response.ok());
    await (await choosing).setFiles({ name: replace ? "replacement.png" : "original.png", mimeType: "image/png", buffer });
    await uploaded;
    await saved(page, 30_000);
  };
  await upload(false);
  const original = await downloadSnapshot(page);
  const [key] = Object.keys(original.data.editState.overlayObjects);
  const image = original.data.editState.overlayObjects[key].object;
  await upload(true);
  const { data } = await reopen(page);
  const replacement = data.editState.overlayObjects[key].object;
  expect(replacement.assetId).toBeTruthy();
  expect(replacement.assetId).not.toBe(image.assetId);
  expect(replacement.bbox).toEqual(image.bbox);
});
