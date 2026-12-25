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
  }
  const { data } = await reopen(page);
  const types = data.body.sectionBreaks.map((section: { sectionType?: number }) => section.sectionType);
  expect(types).toEqual(expect.arrayContaining([2, 4, 5]));
});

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

test("PDF preserves the inline text selection while opening Format", async ({ page }) => {
  await blank(page, "PDF");
  await page.getByRole("button", { name: "Text box", exact: true }).click();
  await page.keyboard.type("Sample text");
  await page.keyboard.press("ControlOrMeta+a");
  await menu(page, "Format", "Text", "Bold");
  await page.mouse.click(723, 709);
  const { data } = await reopen(page);
  const [entry] = Object.values(data.editState.overlayObjects);
  expect(entry).toMatchObject({ object: { type: "textBox", runs: [expect.objectContaining({ text: "Sample text", bold: true })] } });
});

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
