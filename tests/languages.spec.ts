import { expect, test, type Page } from "@playwright/test";
import { writeFile } from "node:fs/promises";
import { startEmpty } from "./support/workspace";
import { preferences, resetOrganizationLanguage, resetPreferences, setLanguage } from "./support/localization";

/*
 * The interface languages (docs/design/globalization.md, section 5). English and Simplified Chinese are complete:
 * a page in Chinese has a text of its own for every message it can show, in Drive, on each app's home page and in
 * every editor's menus and toolbar, whether a menu has been opened or not. The release inventory covers
 * all 19 languages independently of linguistic review.
 */
test.beforeEach(startEmpty);
test.beforeEach(resetOrganizationLanguage);
test.beforeEach(resetPreferences);
test.afterEach(resetPreferences);

type Missing = { id: string; english: string }[];
const missing = (page: Page) => page.evaluate(() =>
  (globalThis as unknown as { openWorkspaceMessages: { missing: (locale: string) => Missing } }).openWorkspaceMessages.missing("zh-CN"));

// Each kind of file and how many of its home page's template cards to open: the blank one, and one from a template.
const kinds: [string, number][] = [["doc", 2], ["smartdoc", 2], ["sheet", 2], ["slide", 2], ["base", 1], ["board", 1], ["pdf", 1]];

test("administrator roles and the privilege picker translate registered names and descriptions", async ({ page, request }) => {
  await setLanguage(request, "zh-CN");
  await page.goto("/#/admin/p/console.roles");
  await expect(page.getByText("超级管理员", { exact: true })).toBeVisible();
  await page.getByRole("button", { name: "创建自定义角色" }).click();
  const localization = page.getByRole("dialog").getByRole("group", { name: "本地化", exact: true });
  await localization.getByRole("button", { expanded: false }).click();
  await expect(localization.getByText("语言包", { exact: true })).toBeVisible();
  await expect(localization.getByText("验证、发布和回滚语言包，管理组织翻译术语表。")).toBeVisible();
  expect(await missing(page)).toEqual([]);
});

test("the Admin palette picker translates colors and keeps the Slack name", async ({ page, request }) => {
  for (const [locale, label] of [["en-US", "Emerald"], ["zh-CN", "翡翠绿"]] as const) {
    await setLanguage(request, locale);
    await page.goto(`/?pack=slack&localeTest=${locale}#/admin/p/console.interface`);
    const slack = page.getByTestId("interface-pack-card-slack");
    await expect(slack).toContainText("Slack");
    await slack.click();
    await expect(page.getByTestId("interface-palette-emerald")).toContainText(label);
  }
});

test("an unreadable Sites logo shows the local error and leaves the form editable", async ({ page, request }) => {
  await setLanguage(request, "zh-CN");
  await page.route("**/capabilities/sites.home.settings.get", route => route.fulfill({ json: {
    site: "home", siteName: "Home", available: true, drive: null, name: "Workspace", logo: null,
    theme: { primary: "#1a73e8" }, navigation: [], audience: [], publishers: [], landing: false,
    logoBytes: 100000, release: null, version: 1, designatedAt: 1, designatedBy: { id: "local", name: "Ada" },
  } }));
  await page.goto("/#/admin/p/sites.settings");
  const look = page.getByRole("region", { name: "名称、徽标和颜色" });
  await look.getByRole("button", { name: "更改" }).click();
  await page.evaluate(() => {
    FileReader.prototype.readAsDataURL = function () {
      this.onerror?.call(this, {} as ProgressEvent<FileReader>);
    };
  });
  await look.getByLabel("徽标", { exact: true }).setInputFiles({
    name: "unreadable.png", mimeType: "image/png", buffer: Buffer.from("unreadable"),
  });
  const save = look.getByRole("button", { name: "保存" });
  await save.click();
  await expect(look.getByRole("alert")).toHaveText("无法读取徽标文件。");
  await expect(save).toBeEnabled();
});

test("administrator reports use the current language for server findings", async ({ page, request }) => {
  await setLanguage(request, "zh-CN");
  await page.goto("/#/admin/p/console.posture");
  await expect(page.getByRole("heading", { name: "启用两步验证或硬件安全密钥" })).toBeVisible();
  await page.goto("/#/admin/p/rtc.settings");
  await expect(page.getByText(/未设置 STUN 或 TURN 服务器/)).toBeVisible();
  await page.goto("/#/admin/p/region.settings");
  await expect(page.getByText("云端硬盘目录和对象存储", { exact: true })).toBeVisible();
  await page.goto("/#/admin/p/region.operations");
  await expect(page.getByText(/运行环境支持全部 .* 种界面语言/)).toBeVisible();
  await expect(page.getByText(/IANA 时区数据库版本/)).toBeVisible();
});

test("operations translates built-in provider types and keeps vendor names and custom types", async ({ page, request }) => {
  await setLanguage(request, "ja-JP");
  await page.route("**/workspace-api/capabilities/region.operations.get", async route => {
    const response = await route.fetch();
    const report = await response.json();
    report.providers.push(
      { id: "models.custom", name: "OpenAI / Microsoft 365", kind: "model", processes: true, allowed: true },
      { id: "partner.archive", name: "Gmail", kind: "partner.custom", stores: true, allowed: true },
    );
    await route.fulfill({ response, json: report });
  });
  await page.goto("/#/admin/p/region.operations");
  const rows = page.getByRole("row");
  const audit = rows.filter({ hasText: "admin.audit" });
  await expect(audit).toContainText("監査ログ");
  await expect(audit).toContainText("データベース");
  const model = rows.filter({ hasText: "models.custom" });
  await expect(model).toContainText("OpenAI / Microsoft 365");
  await expect(model).toContainText("モデル");
  const partner = rows.filter({ hasText: "partner.archive" });
  await expect(partner).toContainText("Gmail");
  await expect(partner).toContainText("partner.custom");
});

test("dynamic group examples translate the job title and preserve CEL identifiers", async ({ page, request }) => {
  for (const [locale, pack, create, mode, title] of [
    ["en-US", "google", "Create dynamic group", "Expression (CEL)", "Sales manager"],
    ["zh-CN", "slack", "创建动态群组", "表达式（CEL）", "销售经理"],
  ]) {
    await setLanguage(request, locale);
    await page.goto(`/?pack=${pack}#/admin/p/organization.groups`);
    await page.getByRole("button", { name: create }).click();
    const dialog = page.getByRole("dialog", { name: create });
    await dialog.getByRole("button", { name: mode }).click();
    await expect(dialog.locator("textarea")).toHaveAttribute("placeholder", `title == "${title}" && department_and_below == "dept-sales"`);
    await page.keyboard.press("Escape");
  }
});

test("shows Drive, the app homes and every editor in Chinese with no text missing", async ({ page, request }) => {
  test.setTimeout(240_000);
  await setLanguage(request, "zh-CN");
  await page.goto("/");
  await expect(page.locator("html")).toHaveAttribute("lang", "zh-CN");
  await expect(page.getByRole("heading", { name: "欢迎使用云端硬盘" })).toBeVisible();
  // What the page has asked for is kept per page load, so what is missing is gathered after each step.
  const found = new Map((await missing(page)).map((entry) => [entry.id, entry]));
  await page.goto("/#/shared-drives");
  await expect(page.getByRole("heading", { name: "共享云端硬盘", exact: true })).toBeVisible();
  await expect(page.getByRole("link", { name: "与我共享", exact: true })).toBeVisible();
  for (const entry of await missing(page)) found.set(entry.id, entry);
  await page.goto("/#/admin/p/drive.team-drives");
  await expect(page.getByRole("heading", { name: "管理共享云端硬盘", exact: true })).toBeVisible();
  for (const entry of await missing(page)) found.set(entry.id, entry);
  // Admin, with every module's settings and the server's own.
  for (const address of ["/#/admin", "/#/admin/files", "/#/admin/exchange", "/#/admin/workspace", "/#/admin/p/console.apps", "/#/admin/p/organization.users",
    "/#/admin/p/organization.groups", "/#/admin/p/organization.units", "/#/admin/p/organization.account", "/#/admin/p/console.roles", "/#/admin/p/organization.domains", "/#/admin/p/organization.organizations",
    "/#/admin/p/console.audit", "/#/admin/p/console.tasks"]) {
    await page.goto(address);
    await expect(page.locator(".ad-main h1")).toBeVisible();
    await expect(page.locator(".ad-main :is([role=status], .ow-loading-bar)")).toHaveCount(0);
    if (address === "/#/admin/p/console.apps") {
      const running = page.locator(".ad-table tbody tr").filter({ has: page.locator(".ad-status.running") });
      const names = (await running.locator("td:first-child").allInnerTexts()).map(text => text.split("\n")[0]);
      expect(names).toContain("云端硬盘");
      await expect(running.getByRole("cell", { name: "云端硬盘", exact: true }).locator("code")).toHaveText("files");
      expect(names).toEqual([...names].sort((left, right) => left.localeCompare(right, "zh-CN")));
    }
    for (const entry of await missing(page)) found.set(entry.id, entry);
  }
  await page.goto("/#/meet");
  await expect(page.locator(".mh-code input")).toHaveAttribute("placeholder", "输入会议代码或链接");
  for (const entry of await missing(page)) found.set(entry.id, entry);
  await page.goto("/#/contacts");
  await expect(page.getByRole("heading", { name: "我的联系人" })).toBeVisible();
  await page.getByRole("button", { name: "创建联系人" }).first().click();
  await expect(page.getByRole("dialog")).toContainText("姓名读音");
  for (const entry of await missing(page)) found.set(entry.id, entry);
  await page.goto("/#/sites");
  await expect(page.locator(".ph-template").first()).toBeVisible();
  for (const entry of await missing(page)) found.set(entry.id, entry);
  // Mail is built (E2): this server has no mail server, and Web Mail says so.
  await page.goto("/#/mail");
  await expect(page.locator(".ml-empty h1")).toHaveText("邮件尚未设置");
  for (const entry of await missing(page)) found.set(entry.id, entry);
  // Calendar is built (L1): its week, and the dialog that makes an event.
  await page.goto("/#/calendar/week/2026-11-20");
  await expect(page.locator(".cal-today")).toHaveText("今天");
  for (const entry of await missing(page)) found.set(entry.id, entry);
  // Create offers an event or a task (L2); the event's dialog is the one read here.
  await page.locator(".cal-create").click();
  await page.getByRole("menuitem").first().click();
  await expect(page.locator(".cal-event-dialog")).toBeVisible();
  for (const entry of await missing(page)) found.set(entry.id, entry);
  await page.keyboard.press("Escape");
  // Chat works out of the box using the built-in workspace database: its home and navigation render in Chinese.
  await page.goto("/#/chat");
  await expect(page.locator(".ch-drawer")).toBeVisible();
  for (const entry of await missing(page)) found.set(entry.id, entry);
  for (const [kind, cards] of kinds) {
    for (let card = 0; card < cards; card++) {
      await page.goto(`/#/${kind}`);
      await expect(page.locator(".ph-template").first()).toBeVisible();
      for (const entry of await missing(page)) found.set(entry.id, entry);
      await page.locator(".ph-template").nth(card).click();
      await expect(page.getByRole("status", { name: "已保存到云端硬盘", exact: true })).toContainText("已保存到云端硬盘", { timeout: 60_000 });
      // The editor declares its menus' and toolbar's texts once they are built.
      if (kind === "base") {
        await expect(page.getByRole("menubar")).toHaveCount(0);
        await expect(page.getByRole("button", { name: "更多操作", exact: true })).toBeVisible();
      } else if (kind === "board") {
        await expect(page.getByRole("menubar")).toHaveCount(0);
        await expect(page.getByRole("button", { name: "白板菜单", exact: true })).toBeVisible();
      } else {
        await expect(page.getByRole("menubar")).toBeVisible();
      }
      for (const entry of await missing(page)) found.set(entry.id, entry);
    }
  }
  // OPEN_WORKSPACE_MESSAGES names a file to write what is missing to, for the catalogs' upkeep.
  if (process.env.OPEN_WORKSPACE_MESSAGES) await writeFile(process.env.OPEN_WORKSPACE_MESSAGES, JSON.stringify([...found.values()], null, 1));
  expect([...found.values()]).toEqual([]);
});

test("switches between English and Chinese without reloading", async ({ page }) => {
  await page.goto("/#/doc");
  await expect(page.locator("html")).toHaveAttribute("lang", "en-US");
  await page.locator(".ph-template").first().click();
  await expect(page.getByRole("menubar").getByRole("menuitem", { name: "File", exact: true })).toBeVisible({ timeout: 60_000 });
  await page.getByRole("menubar").getByRole("menuitem", { name: "File", exact: true }).click();
  await page.getByRole("menu").locator(".ow-menu-label").getByText("Language", { exact: true }).click();
  await page.getByRole("menu").locator(".ow-menu-label").getByText("简体中文", { exact: true }).click();
  await expect(page.locator("html")).toHaveAttribute("lang", "zh-CN");
  await expect(page.getByRole("menubar").getByRole("menuitem", { name: "文件", exact: true })).toBeVisible({ timeout: 60_000 });
  await expect(page.getByRole("combobox", { name: "字体", exact: true })).toContainText("Arial");
});

test("a native Docs language failure leaves the current editor open until retry (GAT-11)", async ({ page, request }) => {
  test.slow();
  await page.goto("/#/doc");
  await page.locator(".ph-template").first().click();
  const file = page.getByRole("menubar").getByRole("menuitem", { name: "File", exact: true });
  await expect(file).toBeVisible({ timeout: 60_000 });
  const host = page.locator(".univer-host").first();
  await host.evaluate(element => element.setAttribute("data-language-test", "original"));
  let failed = false;
  // Identify a native Docs bundle by a key, independent of the build hash and request order.
  await page.route("**/de-DE-*.js", async route => {
    if (failed) return route.continue();
    const response = await route.fetch();
    if (!failed && (await response.text()).includes("docs-drawing-ui")) {
      failed = true;
      return route.fulfill({ status: 503, body: "" });
    }
    await route.fulfill({ response });
  });
  await file.click();
  await page.getByRole("menu").locator(".ow-menu-label").getByText("Language", { exact: true }).click();
  await page.getByRole("menu").locator(".ow-menu-label").getByText("Deutsch", { exact: true }).click();
  const feedback = page.locator(".ow-language-progress");
  await expect(feedback.getByRole("status")).toContainText("Deutsch");
  expect(failed).toBe(true);
  await expect(file).toBeVisible();
  await expect(host).toHaveAttribute("data-language-test", "original");
  expect((await preferences(request)).context.uiLocale).toBe("en-US");
  await feedback.getByRole("button", { name: "Retry" }).click();
  await expect(page.locator("html")).toHaveAttribute("lang", "de-DE");
  await expect(page.getByRole("menubar").getByRole("menuitem", { name: "Datei", exact: true })).toBeVisible({ timeout: 60_000 });
  await expect(feedback).toHaveCount(0);
});

test("Studio loads its registry labels on first use and keeps them across navigation (GLB-021)", async ({ page, request }) => {
  await setLanguage(request, "de-DE");
  const scripts: Promise<string>[] = [];
  page.on("response", response => {
    if (response.request().resourceType() === "script" && response.ok()) scripts.push(response.text());
  });
  // Inspect stable keys in the downloaded modules. Chunk names and the bundler's grouping can change.
  const labels = async () => {
    const sources = await Promise.all(scripts);
    return ["flows.actionDescription.mail.message.send", "flows.actionInput.label.subject"]
      .map(id => sources.filter(source => source.includes(id)).length);
  };
  await page.goto("/#/settings");
  await expect(page.locator("html")).toHaveAttribute("lang", "de-DE");
  await expect(page.locator("#uiLocale")).toBeVisible();
  expect(await labels()).toEqual([0, 0]);
  await page.goto("/#/flows");
  await expect(page.locator(".fl-template").first()).toBeVisible();
  expect(await labels()).toEqual([1, 1]);
  await page.goto("/#/settings");
  await expect(page.locator("#uiLocale")).toBeVisible();
  await page.goto("/#/flows");
  await expect(page.locator(".fl-template").first()).toBeVisible();
  expect(await labels()).toEqual([1, 1]);
});

test("Chinese Sites offers localized gallery titles, blank drafts and flow cards", async ({ page, request }) => {
  await setLanguage(request, "zh-CN");
  await page.goto("/#/sites");
  const cards = page.locator(".ph-template");
  await expect(cards).toHaveCount(21);
  await expect(cards.filter({ hasText: "建筑设计工作室" })).toHaveCount(1);
  await expect(cards.filter({ hasText: "Architecture studio" })).toHaveCount(0);
  await expect(cards.filter({ hasText: "活动" })).toHaveCount(0);
  await cards.first().click();
  await expect(page.frameLocator("iframe.ss-frame").getByRole("heading", { name: "您的网页标题" })).toBeVisible();
  await page.goto("/#/flows");
  for (const name of ["将已发布的数据库节点同步到电子表格", "将已发布的 API 节点同步到智能表格"]) {
    const card = page.locator(".fl-template").filter({ hasText: name });
    await expect(card).toBeVisible();
    await expect(card.locator("details li")).toHaveText([/定时启动/, /表结构变化/]);
  }
  expect((await missing(page)).filter(entry => entry.id.startsWith("flows.template."))).toEqual([]);
});
