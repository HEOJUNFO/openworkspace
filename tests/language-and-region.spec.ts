import { expect, test } from "@playwright/test";
import { interfaceLanguages } from "../platform/core/src/localization";
import { preferences, resetOrganizationLanguage, resetPreferences, setLanguage } from "./support/localization";
import { openAccountSettings, row, SERVER, startEmpty, tool } from "./support/workspace";

test.beforeEach(startEmpty);
test.beforeEach(resetOrganizationLanguage);
test.beforeEach(resetPreferences);
test.afterEach(resetPreferences);
test.afterEach(resetOrganizationLanguage);

test("every offered interface language loads its own settings, direction and accessible label (GAT-03)", async ({ page, request }) => {
  test.slow();
  await page.goto("/#/settings");
  await page.getByLabel("Interface language").click();
  const choices = page.getByRole("dialog").locator("button[lang]");
  await expect(choices).toHaveCount(interfaceLanguages.length);
  for (const { tag, name, direction, state } of interfaceLanguages) {
    const group = page.getByRole("dialog").getByRole("group", { name: state === "complete" ? "Complete" : "Awaiting review" });
    const option = group.locator(`button[lang="${tag}"]`);
    await expect(option).toHaveText(name);
    await expect(option).toHaveAttribute("dir", direction);
  }
  await page.keyboard.press("Escape");
  const titles = new Set<string>();
  for (const { tag, direction } of interfaceLanguages) {
    await setLanguage(request, tag);
    await page.goto(`/?languageTest=${tag}#/settings`);
    await expect(page.locator("html")).toHaveAttribute("lang", tag);
    await expect(page.locator("html")).toHaveAttribute("dir", direction);
    const title = page.locator(".lr-settings h1");
    await expect(title).toBeVisible();
    const label = await title.innerText();
    expect(label).not.toContain("localization.");
    if (tag !== "en-US") expect(label).not.toBe("Language and region");
    if (tag !== "en-US") {
      const gaps = await page.evaluate(locale => {
        const { openWorkspaceMessages } = globalThis as unknown as { openWorkspaceMessages: { missing(tag: string): { id: string }[] } };
        return openWorkspaceMessages.missing(locale).map(({ id }) => id);
      }, tag);
      expect(gaps, tag).toEqual([]);
    }
    titles.add(label);
    const control = page.locator("#uiLocale");
    await expect(control).toHaveAccessibleName(/\S/);
    if (tag !== "en-US") await expect(control).not.toHaveAccessibleName("Interface language");
  }
  // Hong Kong and Taiwan may share the same heading.
  expect(titles.size).toBeGreaterThanOrEqual(interfaceLanguages.length - 1);
});

test("Drive selection counts follow the saved format region in the same interface language (GAT-09)", async ({ page, request }) => {
  await tool(request, "office_document_create", { kind: "doc", name: "Regional format check" });
  const saveAndSelectFile = async (expected: string) => {
    await page.getByRole("button", { name: "Save", exact: true }).click();
    await expect(page.getByRole("status")).toHaveText("Preferences saved.");
    await page.goto("/#/files");
    await page.getByRole("radio", { name: "List layout" }).click();
    await row(page, "Regional format check").click();
    await expect(page.getByRole("toolbar")).toContainText(expected);
    await expect(page.locator("html")).toHaveAttribute("lang", "en-US");
  };
  await page.goto("/#/settings");
  const region = page.getByLabel("Format region", { exact: true });
  await region.selectOption("");
  await page.getByRole("textbox", { name: "Custom format region (BCP 47)" }).fill("en-US-u-nu-arab");
  await saveAndSelectFile("\u0661 selected");
  await page.goto("/#/settings");
  await region.selectOption("de-DE");
  await saveAndSelectFile("1 selected");
});

test("security scores use the selected digits on screen and in the accessible name, as do reports (BP31, BP16, GAT-09)", async ({ page, request }) => {
  const { preferences: current } = await preferences(request);
  const saved = await request.post(SERVER + "/workspace-api/capabilities/localization.preferences.update", {
    data: { changes: {
      uiLocale: { value: "ja-JP", expectedVersion: current.uiLocale.version },
      formatLocale: { value: "en-US-u-nu-arab", expectedVersion: current.formatLocale.version },
    } },
  });
  expect(saved.ok()).toBeTruthy();
  await page.goto("/#/admin/p/console.posture");
  const score = page.locator(".sp-gauge-value");
  await expect(score).toHaveText(/^[\u0660-\u0669]+$/);
  await expect(page.locator(".sp-gauge")).toHaveAccessibleName("セキュリティ スコア：\u0661\u0660\u0660 点中 " + await score.textContent() + " 点");
  await expect(page.locator(".sp-metric strong").first()).toHaveText(/^[\u0660-\u0669]+$/);

  await page.goto("/#/admin/p/console.reports");
  await expect(page.locator(".rp-private")).toContainText("このグループは \u0661\u0660 人未満です。");
  await expect(page.getByRole("option", { name: "過去 \u0661\u0664 日間" })).toHaveCount(1);
});

test("saves independent language, format and zone preferences, and can opt out of following the device (GAT-01, GAT-07)", async ({ browser, page, request }) => {
  const { preferences: initial } = await preferences(request);
  await page.goto("/");
  await openAccountSettings(page, "Language and region");
  await expect(page.getByRole("heading", { name: "Language and region" })).toBeVisible();
  const suggestions = [initial.uiLocale, initial.formatLocale, initial.timeZone].some((field) => field.version === 0 && !field.locked);
  await expect(page.getByRole("button", { name: "Use device suggestions" })).toHaveCount(suggestions ? 1 : 0);
  const language = page.getByLabel("Interface language");
  await expect(language).toHaveCSS("background-color", "rgb(233, 238, 246)");
  await page.evaluate(() => { document.documentElement.dataset.theme = "dark"; });
  await expect(language).toHaveCSS("background-color", "rgb(53, 54, 58)");
  await expect(language).toHaveCSS("height", "52px");
  await page.evaluate(() => { delete document.documentElement.dataset.theme; });
  await language.click();
  const chooser = page.getByRole("dialog", { name: "Choose a language" });
  await expect(chooser.getByRole("button", { name: "Save" })).toBeDisabled();
  const search = chooser.getByRole("searchbox", { name: "Search languages" });
  await expect(search).toBeFocused();
  await expect(chooser).toHaveCSS("width", "560px");
  await expect(search).toHaveCSS("height", "56px");
  await search.fill("no such language");
  await expect(chooser.getByRole("status")).toHaveText("No matching languages");
  await search.fill("Chinese");
  await chooser.getByRole("button", { name: "简体中文" }).click();
  await chooser.getByRole("button", { name: "Cancel" }).click();
  await expect(language).toHaveText("English");
  await language.click();
  await chooser.getByRole("button", { name: "简体中文" }).click();
  await chooser.getByRole("button", { name: "Save" }).click();
  await expect(page.locator("html")).toHaveAttribute("lang", "en-US");
  await expect(page.getByLabel("Format region", { exact: true }).locator("option[value=en-US]")).toHaveText("United States");
  await expect(page.getByLabel("Format region", { exact: true }).locator("option[value=en-GB]")).toHaveText("United Kingdom");
  await page.getByLabel("Format region", { exact: true }).selectOption("de-DE");
  const follow = page.getByRole("checkbox", { name: "Follow this device’s time zone" });
  await expect(follow).toBeChecked();
  await follow.uncheck();
  await page.getByLabel("Time zone", { exact: true }).fill("Asia/Tokyo");
  await page.getByRole("button", { name: "Save", exact: true }).click();
  await expect(page.locator("html")).toHaveAttribute("lang", "zh-CN");
  await expect(page.getByText(/12\.345,67.*21:00/)).toBeVisible();
  const chosen = await preferences(request);
  expect([chosen.context.uiLocale, chosen.context.formatLocale, chosen.context.timeZone]).toEqual(["zh-CN", "de-DE", "Asia/Tokyo"]);

  const device = await browser.newContext({ locale: "en-US", timezoneId: "America/New_York", viewport: { width: 390, height: 844 } });
  try {
    const traveling = await device.newPage();
    await traveling.goto(page.url());
    await expect(traveling.getByRole("heading", { name: "语言和地区" })).toBeVisible();
    await expect(traveling.getByLabel("地区格式", { exact: true })).toHaveValue("de-DE");
    await expect(traveling.getByLabel("时区", { exact: true })).toHaveValue("Asia/Tokyo");
    await expect(traveling.getByText(/12\.345,67.*21:00/)).toBeVisible();
    await traveling.getByRole("checkbox", { name: "跟随此设备的时区" }).check();
    await traveling.getByRole("button", { name: "保存", exact: true }).click();
    await expect(traveling.getByText(/12\.345,67.*07:00/)).toBeVisible();
    await expect(traveling.getByLabel("时区", { exact: true })).toHaveValue("America/New_York");
    expect((await preferences(request)).context.timeZone).toBe("Asia/Tokyo");
    await traveling.getByRole("checkbox", { name: "跟随此设备的时区" }).uncheck();
    await traveling.getByRole("button", { name: "保存", exact: true }).click();
    await expect(traveling.getByText(/12\.345,67.*21:00/)).toBeVisible();
  } finally {
    await device.close();
  }

  const folder = await request.post(`${SERVER}/workspace-api/capabilities/drive.folder.create`, { data: { name: "Regional example" } });
  expect(folder.ok()).toBeTruthy();
  await page.goto("/#/files");
  await page.getByRole("button", { name: "Regional example 的操作" }).click();
  await page.getByRole("menuitem", { name: "文件夹信息" }).click();
  await expect(page.getByRole("dialog", { name: "Regional example" })).toContainText("创建时间");
});

test("personal settings use the measured field size and keep section navigation keyboard accessible", async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 747 });
  await page.goto("/#/settings");
  const nav = page.getByRole("navigation", { name: "Language and region" });
  await expect(nav.getByRole("button", { name: "Time zone" })).toBeEnabled();
  await nav.getByRole("button", { name: "Time zone" }).focus();
  await page.keyboard.press("Enter");
  await expect(page.locator("#settings-timeZone")).toBeFocused();
  await expect(nav).toHaveCSS("width", "240px");
  await expect(page.getByLabel("Interface language")).toHaveCSS("width", "352px");
  await expect(page.getByRole("button", { name: "Save", exact: true })).toHaveCSS("border-radius", "20px");
  await page.setViewportSize({ width: 390, height: 844 });
  await expect(page.locator("html")).toHaveAttribute("data-form-factor", "mobile");
  await expect(nav).toBeHidden();
  await expect(page.getByLabel("Time zone", { exact: true })).toBeVisible();
  expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(390);
});

test("keeps custom formatting tags across reloads and the chooser within a phone viewport", async ({ page, request }) => {
  await page.setViewportSize({ width: 390, height: 844 });
  await page.goto("/#/settings");
  const language = page.getByLabel("Interface language");
  await language.click();
  const chooser = page.getByRole("dialog", { name: "Choose a language" });
  await expect(chooser).toBeVisible();
  const rect = await chooser.boundingBox();
  expect(rect!.x).toBeGreaterThanOrEqual(0);
  expect(rect!.x + rect!.width).toBeLessThanOrEqual(390);
  await page.keyboard.press("Escape");
  await expect(chooser).toBeHidden();
  await expect(language).toBeFocused();
  const region = page.getByLabel("Format region", { exact: true });
  await region.selectOption("");
  const custom = page.getByRole("textbox", { name: "Custom format region (BCP 47)" });
  await custom.fill("en-NZ");
  await page.getByRole("button", { name: "Save", exact: true }).click();
  await expect(page.getByRole("status")).toHaveText("Preferences saved.");
  await page.reload();
  await expect(custom).toHaveValue("en-NZ");
  await region.selectOption("fr-FR");
  await expect(custom).toBeHidden();
  await page.getByRole("button", { name: "Save", exact: true }).click();
  await expect(page.getByRole("status")).toHaveText("Preferences saved.");
  expect((await preferences(request)).context.formatLocale).toBe("fr-FR");
});

for (const concurrent of [false, true]) {
  const outcome = concurrent ? "conflicts with a newer format change" : "saves the format draft separately";
  test(`resetting the time zone preserves a format draft and ${outcome} (GAT-06, GAT-08)`, async ({ page, request }) => {
    const initial = await preferences(request);
    const update = `${SERVER}/workspace-api/capabilities/localization.preferences.update`;
    const zone = await request.post(update, { data: { changes: { timeZone: { value: "Asia/Tokyo", expectedVersion: initial.preferences.timeZone.version } } } });
    expect(zone.ok()).toBeTruthy();
    await page.goto("/#/settings");
    const region = page.getByLabel("Format region", { exact: true });
    await region.selectOption("de-DE");
    if (concurrent) {
      const other = await request.post(update, { data: { changes: { formatLocale: { value: "fr-FR", expectedVersion: initial.preferences.formatLocale.version } } } });
      expect(other.ok()).toBeTruthy();
    }
    const reset = page.locator("#settings-timeZone").getByRole("button", { name: "Use organization default" });
    await reset.click();
    await expect(reset).toHaveCount(0);
    await expect(region).toHaveValue("de-DE");
    const afterReset = await preferences(request);
    expect(afterReset.preferences.timeZone.own).toBeUndefined();
    expect(afterReset.context.formatLocale).toBe(concurrent ? "fr-FR" : initial.context.formatLocale);
    await page.getByRole("button", { name: "Save", exact: true }).click();
    if (concurrent) {
      await expect(page.getByRole("alert")).toBeVisible();
      expect((await preferences(request)).context.formatLocale).toBe("fr-FR");
    } else {
      await expect(page.getByRole("status")).toHaveText("Preferences saved.");
      expect((await preferences(request)).context.formatLocale).toBe("de-DE");
    }
  });
}

test("resetting a dirty field refuses an unseen change after a different field was reset", async ({ page, request }) => {
  const initial = await preferences(request);
  const update = `${SERVER}/workspace-api/capabilities/localization.preferences.update`;
  const seed = await request.post(update, { data: { changes: {
    timeZone: { value: "Asia/Tokyo", expectedVersion: initial.preferences.timeZone.version },
    formatLocale: { value: "ja-JP", expectedVersion: initial.preferences.formatLocale.version },
  } } });
  expect(seed.ok()).toBeTruthy();
  const first = await preferences(request);
  await page.goto("/#/settings");
  await page.getByLabel("Format region", { exact: true }).selectOption("de-DE");
  const write = await request.post(update, { data: { changes: { formatLocale: { value: "fr-FR", expectedVersion: first.preferences.formatLocale.version } } } });
  expect(write.ok()).toBeTruthy();
  const reset = (id: string) => page.locator(`#settings-${id}`).getByRole("button", { name: "Use organization default" });
  await reset("timeZone").click();
  await expect(reset("timeZone")).toHaveCount(0);
  await reset("formatLocale").click();
  await expect(page.getByRole("alert")).toBeVisible();
  expect((await preferences(request)).preferences.formatLocale.own).toBe("fr-FR");
});

test("approval date filters include the full local day across the DST transition", async ({ page, request }) => {
  const { preferences: current } = await preferences(request);
  const update = await request.post(`${SERVER}/workspace-api/capabilities/localization.preferences.update`, { data: {
    changes: { timeZone: { value: "America/New_York", expectedVersion: current.timeZone.version } },
  } });
  expect(update.ok()).toBeTruthy();
  await page.setViewportSize({ width: 390, height: 844 });
  await page.goto("/#/approvals");
  await page.locator(".ap-filter-toggle").click();
  const dates = page.locator('.ap-filters input[type="date"]');
  await dates.first().fill("2026-03-08");
  const query = page.waitForRequest(req => req.url().endsWith("/approvals.hub.list") && req.postDataJSON().dateTo !== undefined);
  await dates.last().fill("2026-03-08");
  expect((await query).postDataJSON()).toMatchObject({
    dateFrom: Date.parse("2026-03-08T05:00:00Z"), dateTo: Date.parse("2026-03-09T03:59:59.999Z"),
  });
});

test("currency policy changes the display of the original amount independently of the interface language", async ({ page, request }) => {
  await page.goto("/#/admin/localization");
  const display = page.getByRole("region", { name: "Currency display", exact: true });
  await display.getByRole("button", { name: "Change", exact: true }).click();
  await display.getByLabel("Currency display", { exact: true }).selectOption("code");
  await display.getByRole("button", { name: "Save", exact: true }).click();
  await expect(display).toContainText("Currency code");
  await page.goto("/#/settings");
  await expect(page.getByText(/USD\s*12,345\.67/)).toBeVisible();
  const { context } = await preferences(request);
  expect([context.uiLocale, context.currencyDisplay]).toEqual(["en-US", "code"]);
});

test("the organization language picker stores the original language tags (GAT-06)", async ({ page, request }) => {
  await page.goto("/#/admin/localization");
  const list = page.locator('[data-setting-key="localization.allowedUiLocales"]');
  await list.getByRole("button", { name: "Change", exact: true }).click();
  const choices = list.getByRole("checkbox");
  await expect(choices).toHaveCount(19);
  for (const box of await choices.all()) await box.uncheck();
  for (const tag of ["en-US", "zh-CN", "ja-JP", "ar-SA"]) {
    await list.getByRole("checkbox", { name: new RegExp(tag) }).check();
  }
  await list.getByRole("button", { name: "Save", exact: true }).click();
  await expect(list.getByRole("button", { name: "Change", exact: true })).toBeVisible();
  const allowed = ["ar-SA", "en-US", "ja-JP", "zh-CN"];
  expect((await preferences(request)).allowedUiLocales.toSorted()).toEqual(allowed);
  await page.goto("/#/help");
  await page.reload();
  const language = page.getByTestId("help-language-switch");
  await expect(language.locator("option")).toHaveCount(allowed.length);
  await language.selectOption("ar-SA");
  await expect(page.locator("html")).toHaveAttribute("dir", "rtl");
  await language.selectOption("ja-JP");
  await expect(page.locator("html")).toHaveAttribute("lang", "ja-JP");
  await expect(page.locator("html")).toHaveAttribute("dir", "ltr");
});

test("formats follow the interface language until an administrator keeps one region for everyone (GLB-001)", async ({ page, request }) => {
  await setLanguage(request, "de-DE");
  await page.goto("/#/settings");
  await expect(page.locator("#settings-formatLocale")).toContainText("Folgt der Oberflächensprache");
  await expect(page.locator("#formatLocale")).toHaveValue("de-DE");
  await setLanguage(request, "en-US");
  await page.goto("/#/admin/localization");
  await page.reload();
  const setting = page.locator('[data-setting-key="localization.formatLocale"]');
  await expect(setting.locator(".ad-value")).toHaveText("Follows each person’s interface language");
  // The field opens on the region the setting falls back to, so saving it unchanged has to keep it.
  await setting.getByRole("button", { name: "Change", exact: true }).click();
  await expect(setting.getByRole("combobox")).toHaveValue("en-US");
  await setting.getByRole("button", { name: "Save", exact: true }).click();
  await expect(setting.locator(".ad-value")).toHaveText("United States");
  await setLanguage(request, "de-DE");
  const { context, preferences: chosen } = await preferences(request);
  expect([context.formatLocale, chosen.formatLocale.source]).toEqual(["en-US", "organization"]);
  await setLanguage(request, "en-US");
  await setting.getByRole("button", { name: "Use the inherited value", exact: true }).click();
  await expect(setting.locator(".ad-value")).toHaveText("Follows each person’s interface language");
});

test("shows deployment defaults read-only and rejects a stale organization save (GAT-06, GAT-08)", async ({ context, page }) => {
  let second: typeof page | undefined;
  try {
    await page.goto("/#/admin/localization");
    await expect(page.getByRole("heading", { name: "Language and region" })).toBeVisible();
    await expect(page.getByRole("link", { name: "My language and region" })).toHaveAttribute("href", "#/settings");
    for (const key of ["uiLocale", "formatLocale", "timeZone", "followDevice"]) {
      await expect(page.locator(`[data-setting-key="localization.${key}"]`)).toContainText("Members can personalize");
    }
    await expect(page.locator('[data-setting-key="localization.currencyDisplay"]')).toContainText("Managed by administrators");
    const languages = page.locator('[data-setting-key="localization.allowedUiLocales"]');
    await languages.getByRole("button", { name: "Change" }).click();
    for (const box of await languages.getByRole("checkbox").all()) await box.uncheck();
    await expect(languages.getByRole("button", { name: "Save" })).toBeDisabled();
    await languages.getByRole("checkbox", { name: /English/ }).check();
    await expect(languages.getByRole("button", { name: "Save" })).toBeEnabled();
    await languages.getByRole("button", { name: "Cancel" }).click();
    await page.getByRole("link", { name: "Deployment language and region", exact: true }).click();
    await expect(page.getByRole("heading", { name: "Deployment language and region" })).toBeVisible();
    await expect(page.getByText(/WORKSPACE_TIME_DEFAULT_ZONE/)).toBeVisible();
    await expect(page.getByRole("button", { name: "Change", exact: true })).toHaveCount(0);
    await page.getByRole("link", { name: "Organization language and region", exact: true }).click();
    // Keep the picker in the foreground while exercising all 19 checkboxes.
    second = await context.newPage();
    await second.goto(page.url());
    const setting = (tab: typeof page) => tab.getByRole("region", { name: "Time zone", exact: true });
    for (const tab of [page, second]) await setting(tab).getByRole("button", { name: "Change", exact: true }).click();
    await setting(page).getByLabel("Time zone", { exact: true }).fill("Asia/Tokyo");
    const reason = setting(page).getByRole("textbox", { name: "Lock reason" });
    await expect(reason).toBeHidden();
    await setting(page).getByRole("checkbox", { name: "Lock this setting" }).check();
    await expect(setting(page).getByRole("button", { name: "Save" })).toBeDisabled();
    await reason.fill("Shared hours");
    await setting(page).getByRole("button", { name: "Save", exact: true }).click();
    await expect(setting(page)).toContainText("Shared hours");
    await setting(second).getByLabel("Time zone", { exact: true }).fill("Europe/Berlin");
    await setting(second).getByRole("button", { name: "Save", exact: true }).click();
    await expect(setting(second).getByRole("alert")).toContainText(/changed/i);
    await page.goto("/#/settings");
    await expect(page.getByLabel("Time zone", { exact: true })).toBeDisabled();
    await expect(page.getByLabel("Time zone", { exact: true })).toHaveValue("Asia/Tokyo");
    await page.goto("/#/admin/localization");
    await setting(page).getByRole("button", { name: "Unlock and use the inherited value" }).click();
    await expect(setting(page)).toContainText("Members can personalize");
    await page.getByRole("link", { name: "My language and region" }).click();
    await expect(page.getByLabel("Time zone", { exact: true })).toBeEnabled();
  } finally {
    await second?.close();
  }
});

test("a failed language download keeps the previous preference and other drafts until retry (GAT-11)", async ({ page, request }) => {
  await page.goto("/#/settings");
  await page.getByLabel("Interface language").click();
  const chooser = page.getByRole("dialog", { name: "Choose a language" });
  await chooser.locator('button[lang="de-DE"]').click();
  await chooser.getByRole("button", { name: "Save" }).click();
  const format = page.getByLabel("Format region", { exact: true });
  await format.selectOption("fr-FR");
  await page.route("**/de-DE-*.js", route => route.abort(), { times: 1 });
  await page.getByRole("button", { name: "Save", exact: true }).click();
  const feedback = page.locator(".ow-language-progress");
  await expect(feedback.getByRole("status")).toContainText("Deutsch");
  await expect(page.locator("html")).toHaveAttribute("lang", "en-US");
  await expect(format).toHaveValue("fr-FR");
  expect((await preferences(request)).context.uiLocale).toBe("en-US");
  await feedback.getByRole("button", { name: "Retry" }).click();
  await expect(page.locator("html")).toHaveAttribute("lang", "de-DE");
  await expect(feedback).toHaveCount(0);
  const result = (await preferences(request)).context;
  expect([result.uiLocale, result.formatLocale]).toEqual(["de-DE", "fr-FR"]);
});

test("an inherited language retries without writing the organization setting twice (GAT-06, GAT-11)", async ({ page, request }) => {
  await page.goto("/#/admin/localization");
  const setting = page.locator('[data-setting-key="localization.uiLocale"]');
  await setting.getByRole("button", { name: "Change", exact: true }).click();
  await setting.locator("select").selectOption("ja-JP");
  let writes = 0;
  page.on("request", request => {
    if (request.url().endsWith("/admin.setting.change")) writes++;
  });
  await page.route("**/ja-JP-*.js", route => route.abort(), { times: 1 });
  await setting.getByRole("button", { name: "Save", exact: true }).click();
  const feedback = page.locator(".ow-language-progress");
  await expect(feedback.getByRole("status")).toContainText("日本語");
  await expect(page.locator("html")).toHaveAttribute("lang", "en-US");
  await feedback.getByRole("button", { name: "Retry" }).click();
  await expect(page.locator("html")).toHaveAttribute("lang", "ja-JP");
  expect((await preferences(request)).preferences.uiLocale.own).toBeUndefined();
  expect(writes).toBe(1);
});
