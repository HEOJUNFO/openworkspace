import { expect, test } from "@playwright/test";
import type { IBoardData } from "@univerjs-pro/boards";
import { downloadSnapshot, editorMenu, openProduct, saved, startEmpty } from "./support/workspace";
import { resetPreferences, setLanguage } from "./support/localization";

test.beforeEach(startEmpty);
test.afterEach(resetPreferences);

test("a launch map keeps its connections when a sticky moves and changes text", async ({ page }) => {
  test.setTimeout(150_000);
  await page.setViewportSize({ width: 1520, height: 946 });
  await openProduct(page, "Whiteboard");
  await page.getByRole("button", { name: /^Launch map/ }).click();
  await saved(page, 30_000);
  const initial: IBoardData = (await downloadSnapshot(page)).data;
  const { elements } = initial.pages[initial.pageOrder[0]];
  const note = Object.values(elements).find(item => item.name === "Weekend hikers")!;
  const edge = Object.values(elements).find(item => item.type === "connector" && item.connectorData.end.kind === "shapeSite"
    && item.connectorData.end.shapeId === note.id)!;
  expect(edge).toBeTruthy();
  // Start inside the sticky, clear of the title above it, and drag it above the channels branch.
  const destination = { x: 355, y: 545 };
  await page.mouse.move(288, 362);
  await page.mouse.down();
  await page.mouse.move(destination.x, destination.y, { steps: 18 });
  await page.mouse.up();
  await page.mouse.dblclick(destination.x, destination.y);
  await expect(page.locator('[data-u-comp="editor"][contenteditable="true"]:focus')).toBeAttached();
  await page.keyboard.press("ControlOrMeta+a");
  await page.keyboard.type("Bus riders");
  await page.mouse.click(725, 801);
  const url = page.url();
  await editorMenu(page, "Whiteboard home");
  await expect(page.locator(".ph-gallery-button")).toBeVisible({ timeout: 90_000 });
  await page.goto(url);
  await saved(page, 30_000);
  const reopened: IBoardData = (await downloadSnapshot(page)).data;
  const result = reopened.pages[initial.pageOrder[0]].elements;
  expect(result[note.id].transform.top).toBeGreaterThan(note.transform.top! + 100);
  expect(result[note.id]).toMatchObject({ shapeData: { shapeText: { text: "Bus riders" } } });
  expect(result[edge.id]).toMatchObject({ connectorData: { end: { kind: "shapeSite", shapeId: note.id } } });
});

test("a Chinese launch map keeps its labels and links after reopening in English", async ({ page, request }) => {
  test.setTimeout(120_000);
  await setLanguage(request, "zh-CN");
  await page.goto("/#/board");
  await page.getByRole("button", { name: /^发布计划图/ }).click();
  await expect(page.locator(".save-status")).toContainText("已保存到云端硬盘", { timeout: 60_000 });
  await setLanguage(request, "en-US");
  await page.reload();
  await saved(page, 30_000);
  const data: IBoardData = (await downloadSnapshot(page)).data;
  const board = data.pages[data.pageOrder[0]];
  expect(board.name).toBe("发布导图");
  const elements = Object.values(board.elements);
  const note = elements.find(element => element.name === "周末徒步者")!;
  expect(note).toMatchObject({ shapeData: { shapeText: { text: "周末徒步者" } } });
  expect(elements.filter(item => item.type === "connector" && item.connectorData.end.kind === "shapeSite"
    && item.connectorData.end.shapeId === note.id)).toHaveLength(1);
});
