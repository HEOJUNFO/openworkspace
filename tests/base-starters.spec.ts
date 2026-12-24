import { expect, test } from "@playwright/test";
import type { IBaseSnapshot } from "@univerjs/core";
import { downloadSnapshot, openProduct, saved, startEmpty } from "./support/workspace";
import { resetPreferences, setLanguage } from "./support/localization";

test.beforeEach(startEmpty);
test.afterEach(resetPreferences);

test("two catalog copies own independent records, attachment references and a working restock filter", async ({ page }) => {
  test.setTimeout(100_000);
  const catalog = async () => {
    await page.getByRole("button", { name: /^Product catalog/ }).click();
    await saved(page, 30_000);
    const data: IBaseSnapshot = (await downloadSnapshot(page)).data;
    const table = data.tables[data.tableOrder[0]];
    expect(table.recordOrder).toHaveLength(8);
    expect(table.records[table.recordOrder![0]].values[table.primaryFieldId]).toBe("Arc lamp");
    expect(table.views[table.viewOrder[0]].type).toBe("gallery");
    expect(Object.keys(table.resources!.attachments!)).toHaveLength(8);
    return table;
  };
  await openProduct(page, "Smart Tables");
  const first = await catalog();
  await page.getByText("Restock", { exact: true }).click();
  await expect(page.getByRole("button", { name: "1 Filter" })).toBeVisible();
  const filter = Object.values(first.views).find(view => view.name === "Restock")!.filter!.conditions[0];
  const hits = Object.values(first.records).filter(record => record.values[filter.fieldId] === filter.operand);
  expect(hits.map(record => record.values[first.primaryFieldId]).sort()).toEqual(["Moss study", "Spectrum print"]);
  await page.getByRole("link", { name: "Smart Tables home" }).click();
  const second = await catalog();
  expect(first.recordOrder!.some(id => id in second.records)).toBe(false);
  expect(Object.keys(first.resources!.attachments!).some(id => id in second.resources!.attachments!)).toBe(false);
});

test("a receipt changes the total and outstanding amount on the contract dashboard", async ({ page }) => {
  test.setTimeout(150_000);
  await page.setViewportSize({ width: 1520, height: 946 });
  await openProduct(page, "Smart Tables");
  await page.getByRole("button", { name: /^Contract tracker/ }).click();
  await saved(page, 60_000);
  const dashboard = page.getByText("Cash collection", { exact: true });
  await dashboard.click();
  await expect(page.getByText("$71,450", { exact: true })).toBeVisible();
  await page.getByText("Receivables", { exact: true }).click();
  await expect(page.getByText("All records", { exact: true })).toBeVisible();
  // The view tab appears before the grid. Target its canvas to edit the first $28,000 payment.
  await page.locator('canvas[id^="univer-base-main-canvas_"]').dblclick({ position: { x: 831, y: 60 } });
  const amount = page.locator("input:focus");
  await expect(amount).toHaveValue("28000");
  await amount.fill("29000");
  await amount.press("Enter");
  await expect(amount).toHaveCount(0);
  await dashboard.click();
  await expect(page.getByText("$72,450", { exact: true })).toBeVisible({ timeout: 30_000 });
  await expect(page.getByText("$110,130", { exact: true })).toBeVisible();
  await saved(page, 80_000);
});

test("Chinese contract records still drive the dashboard after reopening in English", async ({ page, request }) => {
  test.setTimeout(150_000);
  await page.setViewportSize({ width: 1520, height: 946 });
  await setLanguage(request, "zh-CN");
  await page.goto("/#/base");
  await page.getByRole("button", { name: /^合同跟踪/ }).click();
  await expect(page.locator(".save-status")).toContainText("已保存到云端硬盘", { timeout: 60_000 });
  await page.getByText("回款情况", { exact: true }).click();
  await expect(page.getByText("$71,450", { exact: true })).toBeVisible();
  await setLanguage(request, "en-US");
  await page.reload();
  await saved(page, 60_000);
  const data: IBaseSnapshot = (await downloadSnapshot(page)).data;
  const table = data.tables[data.tableOrder[0]];
  expect(table.name).toBe("应收账款");
  expect(table.records[table.recordOrder![0]].values[table.primaryFieldId]).toBe("Oriel / 装修");
  const filter = Object.values(table.views).find(view => view.name === "逾期款项")!.filter!.conditions[0];
  expect(Object.values(table.records).filter(record => record.values[filter.fieldId] === filter.operand)).toHaveLength(2);
  await page.getByText("回款情况", { exact: true }).click();
  await expect(page.getByText("$71,450", { exact: true })).toBeVisible();
});
