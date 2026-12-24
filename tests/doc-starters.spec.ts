import { expect, test, type APIRequestContext, type Page } from "@playwright/test";
import type { IDocumentData } from "@univerjs/core";
import { resetPreferences, setLanguage } from "./support/localization";
import { downloadSnapshot, openProduct, saved, startEmpty } from "./support/workspace";

test.beforeEach(startEmpty);
test.describe.configure({ timeout: 120_000 });
test.use({ viewport: { width: 1440, height: 1200 } });

async function openStarter(page: Page, app: string, name: string) {
  await openProduct(page, app);
  await page.getByRole("button", { name: "Template gallery" }).click();
  await page.locator(".ph-template").filter({ has: page.getByText(name, { exact: true }) }).click();
  await saved(page, 30_000);
  const initial: IDocumentData = (await downloadSnapshot(page)).data;
  expect(initial.title).toBe(name);
}

async function reopen(page: Page, app: string): Promise<IDocumentData> {
  const url = page.url();
  await page.getByRole("link", { name: app + " home", exact: true }).click();
  await expect(page.locator(".ph-gallery-button")).toBeVisible({ timeout: 80_000 });
  await page.goto(url);
  await saved(page, 30_000);
  return (await downloadSnapshot(page)).data;
}

test("a paged report retains edits, the page break, a local picture and the results table", async ({ page }) => {
  await openStarter(page, "Docs", "Annual report");
  await page.mouse.click(561, 705);
  await page.keyboard.press("Control+Home");
  await page.keyboard.type("Edited ");
  const doc = await reopen(page, "Docs");
  expect(doc.body?.dataStream).toContain("Edited AXIS");
  expect(doc.body?.dataStream).toContain("More space, less demolition");
  expect(doc.body?.paragraphs?.filter(p => p.paragraphStyle?.pageBreakBefore)).toHaveLength(1);
  expect(doc.body?.tables).toHaveLength(1);
  expect(doc.body?.customBlocks).toHaveLength(1);
  expect(doc.drawingsOrder).toHaveLength(1);
  expect(doc.drawings?.[doc.drawingsOrder![0]]).toMatchObject({
    unitId: doc.id, imageSourceType: "UUID", source: expect.stringMatching(/^[a-f0-9]{64}$/),
  });
});

test("a Smart Docs agenda saves a checked action without changing the remaining tasks", async ({ page }) => {
  await openStarter(page, "Smart Docs", "Team meeting room");
  // The first follow-up checkbox in the centred, pageless editor at 100% zoom.
  await page.mouse.click(314, 889);
  const doc = await reopen(page, "Smart Docs");
  expect(doc.body?.paragraphs?.flatMap(p => p.bullet ? [p.bullet.listType] : [])).toEqual([
    "CHECK_LIST_CHECKED", "CHECK_LIST", "CHECK_LIST_CHECKED",
  ]);
  expect(doc.body?.tables).toHaveLength(1);
  expect(doc.body?.dataStream).toContain("Walk through the route for visitors");
});

async function localizedStarter(
  { page, request }: { page: Page; request: APIRequestContext },
  kind: "doc" | "smartdoc", locale: string, subtitle: string, status: string,
): Promise<IDocumentData> {
  await setLanguage(request, locale);
  try {
    await page.goto(`/#/${kind}`);
    const gallery = page.locator(".ph-gallery-button");
    if (await gallery.getAttribute("aria-expanded") === "false") await gallery.click();
    await page.getByText(subtitle, { exact: true }).click();
    await expect(page.getByRole("menubar")).toBeVisible();
    await expect(page.locator(".save-status")).toContainText(status, { timeout: 30_000 });
  } finally { await resetPreferences({ request }); }
  await page.reload();
  await saved(page, 30_000);
  return (await downloadSnapshot(page)).data;
}

test("a Chinese report keeps its cover, headings and results when reopened in English", async ({ page, request }) => {
  const doc = await localizedStarter({ page, request }, "doc", "zh-CN", "回顾经营情况，展望未来发展", "已保存");
  expect(doc.body?.dataStream).toContain("年度报告");
  expect(doc.body?.dataStream).toContain("90 天后入驻率");
  expect(doc.body?.dataStream).toContain("下一笔投资");
  expect(doc.body?.dataStream).not.toContain("Annual report");
  expect(doc.body?.paragraphs?.filter(p => p.paragraphStyle?.pageBreakBefore)).toHaveLength(1);
  expect(doc.body?.tables).toHaveLength(1);
  expect(doc.drawings?.[doc.drawingsOrder![0]]?.description).toBe("从街上仰望办公楼");
});

test("a Japanese Smart Docs agenda retains its outline, table and action items in English", async ({ page, request }) => {
  const doc = await localizedStarter({ page, request }, "smartdoc", "ja-JP", "議題、決定事項、今後の対応", "保存しました");
  expect(doc.body?.dataStream).toContain("スタジオ定例会");
  expect(doc.body?.dataStream).toContain("見学ルートを歩いて確認");
  expect(doc.body?.dataStream).toContain("次回の会議");
  expect(doc.body?.dataStream).not.toContain("Walk through the route");
  expect(doc.body?.tables).toHaveLength(1);
  const headings = doc.body?.paragraphs?.flatMap(p => p.paragraphStyle?.headingId ? [p.paragraphStyle.headingId] : []);
  expect(headings).toHaveLength(5);
  expect(doc.body?.paragraphs?.flatMap(p => p.bullet ? [p.bullet.listType] : [])).toEqual([
    "CHECK_LIST", "CHECK_LIST", "CHECK_LIST_CHECKED",
  ]);
});
