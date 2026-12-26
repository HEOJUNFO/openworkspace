import { expect, test, type Page } from "@playwright/test";
import type { IWorksheetData } from "@univerjs/core";
import { resetPreferences, setLanguage } from "./support/localization";
import { downloadSnapshot, openProduct, resource, saved, startEmpty } from "./support/workspace";

test.beforeEach(startEmpty);

test("a missing Chinese starter can be retried on the same file and is not needed on reopen", async ({ page, request }) => {
  test.slow();
  await setLanguage(request, "zh-CN");
  try {
    let downloads = 0;
    const pending = Promise.withResolvers<void>();
    await page.route("**/assets/zh-CN-*.js*", async route => {
      const response = await route.fetch();
      if (!(await response.text()).includes("请在下方填写目标和各区域销售额。")) return route.fulfill({ response });
      downloads++;
      if (downloads === 1) {
        await pending.promise;
        return route.abort();
      }
      await route.fulfill({ response });
    });
    await page.goto("/#/sheet");
    await page.getByRole("button", { name: "模板库" }).click();
    expect(downloads).toBe(0);
    await page.locator(".ph-template").filter({ has: page.getByText("销售目标", { exact: true }) }).click();
    await expect.poll(() => downloads).toBe(1);
    const url = page.url();
    const started = await page.evaluate(() => performance.timeOrigin);
    await expect(page.locator(".editor-shell").getByRole("progressbar")).toBeVisible();
    pending.resolve();
    await expect(page.getByRole("alert")).toContainText("无法加载模板，请重试。");
    await page.getByRole("button", { name: "重试", exact: true }).click();
    await expect(page.locator(".save-status")).toContainText("已保存到云端硬盘", { timeout: 30_000 });
    expect(page.url()).toBe(url);
    expect(await page.evaluate(() => performance.timeOrigin)).toBe(started);
    expect(downloads).toBe(2);
    await page.reload();
    await expect(page.locator(".save-status")).toContainText("已保存到云端硬盘");
    expect(downloads).toBe(2);
  } finally {
    await resetPreferences({ request });
  }
});

test("a Japanese sales workbook retains its labels and recalculates in an English session", async ({ page, request }) => {
  test.slow();
  await setLanguage(request, "ja-JP");
  try {
    await page.goto("/#/sheet");
    await page.getByRole("button", { name: "テンプレート ギャラリー" }).click();
    await page.locator(".ph-template").filter({ has: page.getByText("売上目標", { exact: true }) }).click();
    await expect(page.locator(".save-status")).toContainText("ドライブに保存しました", { timeout: 45_000 });
    await setLanguage(request, "en-US");
    await page.reload();
    await saved(page);
    const original = await downloadSnapshot(page);
    const sheet = original.data.sheets[original.data.sheetOrder[0]];
    expect(sheet.cellData[1][1].v).toBe("売上実績");
    expect(sheet.cellData[1][6].v).toContain("USD");
    expect([2, 3, 7, 8].map(col => sheet.cellData[15][col].v)).toEqual(["目標", "実績", "差異", "達成率"]);
    await edit(page, sheet, 17, 5, "41000");
    await page.reload();
    await saved(page);
    const reopened = await downloadSnapshot(page);
    const cells = reopened.data.sheets[sheet.id].cellData;
    expect(cells[1][1].v).toBe("売上実績");
    expect(cells[16][3]).toMatchObject({ f: "=SUM(E17:G17)", v: 74700 });
  } finally {
    await resetPreferences({ request });
  }
});

async function openStarter(page: Page, name: string) {
  await openProduct(page, "Sheets");
  await page.getByRole("button", { name: "Template gallery" }).click();
  await page.locator(".ph-template").filter({ has: page.getByText(name, { exact: true }) }).click();
  await saved(page);
  return downloadSnapshot(page);
}

// Click the actual grid using its saved dimensions. These templates have different header and column widths.
async function edit(page: Page, sheet: IWorksheetData, row: number, column: number, value: string) {
  let x = sheet.rowHeader.width + 12, y = sheet.columnHeader.height + 12;
  for (let i = 0; i < column - 1; i++) x += sheet.columnData[i]?.w ?? sheet.defaultColumnWidth;
  for (let i = 0; i < row - 1; i++) y += sheet.rowData[i]?.h ?? sheet.defaultRowHeight;
  await page.locator('.univer-host canvas[id^="univer-sheet-main-canvas_"]').click({ position: { x, y } });
  if (value) {
    await page.keyboard.type(value);
    await page.keyboard.press("Enter");
  } else await page.keyboard.press("Delete");
  await saved(page, 45_000);
}

test("sales targets recalculate both series and keep the edited figures on reopening", async ({ page }) => {
  const original = await openStarter(page, "Sales targets");
  const sheet = original.data.sheets[original.data.sheetOrder[0]];
  expect(sheet.cellData[4][1].v).toBe(1336900);
  // E17 is the first region's January figure. C17 is the target, not an actual.
  await edit(page, sheet, 17, 5, "41000");
  await edit(page, sheet, 17, 3, "0");
  await page.reload();
  await saved(page);
  const reopened = await downloadSnapshot(page);
  const cells = reopened.data.sheets[sheet.id].cellData;
  expect(cells[16][3]).toMatchObject({ f: "=SUM(E17:G17)", v: 74700 });
  expect(cells[16][8].v).toBe("");
  expect(cells[4][1].v).toBe(1346900);
  const charts = JSON.parse(resource(reopened, "SHEET_CHART_PLUGIN"))[sheet.id];
  expect(charts).toHaveLength(1);
  expect(charts[0].context.seriesIndexes).toEqual([1, 2]);
  expect(charts[0].rangeInfo.rangeInfo).toMatchObject({
    unitId: reopened.data.id, subUnitId: sheet.id, range: { startRow: 15, endRow: 27, startColumn: 1, endColumn: 3 },
  });
});

test("cash forecast carries a changed opening balance through actuals and projections", async ({ page }) => {
  const original = await openStarter(page, "Cash forecast");
  const sheet = original.data.sheets[original.data.sheetOrder[0]];
  await edit(page, sheet, 15, 9, "38600");
  const changed = await downloadSnapshot(page);
  const cells = changed.data.sheets[sheet.id].cellData;
  expect(cells[6][1].v).toBe(97900);
  expect(cells[8][1].v).toBe(142900);
  expect(cells[10][1].v).toBe(62900);
  expect(JSON.parse(resource(changed, "SHEET_CHART_PLUGIN"))[sheet.id]).toHaveLength(1);
});

test("reorder alerts distinguish a missing count from a real stockout", async ({ page }) => {
  const original = await openStarter(page, "Reorder alerts");
  const sheet = original.data.sheets[original.data.sheetOrder[0]];
  expect(sheet.cellData[8][7].v).toBe(1);
  expect(sheet.cellData[16][2].v).toBe(104);
  await edit(page, sheet, 17, 4, "");
  const changed = await downloadSnapshot(page);
  const cells = changed.data.sheets[sheet.id].cellData;
  expect(cells[16][2].v).toBe("");
  expect(cells[16][6].v).toBe("");
  expect(cells[8][7].v).toBe(0);
  expect(resource(changed, "SHEET_CONDITIONAL_FORMATTING_PLUGIN")).toContain("=AND(ISNUMBER(D15),D15=0)");
});

test("moving a milestone shifts its two-week bar while keeping the other phase in place", async ({ page }) => {
  const original = await openStarter(page, "Project schedule");
  const sheet = original.data.sheets[original.data.sheetOrder[0]];
  expect(sheet.cellData[5][5].v).toBe("━━");
  await edit(page, sheet, 6, 4, "3");
  const changed = await downloadSnapshot(page);
  const cells = changed.data.sheets[sheet.id].cellData;
  expect([5, 6, 7, 8, 9].map(col => cells[5][col].v)).toEqual(["", "", "━━", "━━", ""]);
  expect(cells[10][8].v).toBe("━━");
  expect(resource(changed, "SHEET_CONDITIONAL_FORMATTING_PLUGIN")).toContain("=F6=");
});
