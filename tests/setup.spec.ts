import { expect, test, type Page } from "@playwright/test";
import { agentColors } from "../platform/core/src/agent-face.ts";
import { chooseInitialLayout, CORE, fillAdministrator, freshServer, makeAdministrator, openAgentSetup, skipStarterPack, WITH_AI } from "./support/first-run";
import { expectReadableHover } from "./support/contrast";
import { menuItem, row, side } from "./support/workspace";
import { STUB_KEY, startModelStub } from "./support/model-stub.mjs";

/*
 * The set-up pages (FR1; docs/requirements-first-run.md, SUT-01 to SUT-04, SUT-06 and SUT-12 as a person sees them):
 * a server of the test's own, with accounts of the workspace's own and nobody named, prints its link; the pages show
 * the steps of what it loaded. At 1440x900 and at 390x844, with motion and with reduced motion. The model is the
 * stand-in of tests/support; its key is no real key. The server sides are apps/api/src/setup.test.ts.
 */

async function checkProviderChoices(page: Page, origin: string, locale: "en-US" | "zh-CN") {
  const response = await page.request.post(origin + "/workspace-api/capabilities/models.preset.list", { data: {} });
  expect(response.ok()).toBe(true);
  const presets: { id: string; name: string; description: string }[] = await response.json();
  const provider = page.getByRole("combobox", { name: locale === "zh-CN" ? "提供方" : "Provider" });
  const note = page.locator(".setup-step-form > .setup-note");
  await expect(provider.locator("option")).toHaveCount(presets.length);
  for (const preset of presets) {
    await provider.selectOption(preset.id);
    const option = provider.locator("option:checked");
    if (locale === "en-US") {
      await expect(option).toHaveText(preset.name);
      await expect(note).toHaveText(preset.description);
    } else {
      await expect(option).toHaveText(preset.name.includes("server") || preset.id === "qwen" ? /\p{Script=Han}/u : preset.name);
      await expect(note).toHaveText(/\p{Script=Han}/u);
    }
  }
  await provider.selectOption("openai");
  await provider.blur();
}

test("SET-002, SET-051: resume from a new tab without using the link until submission", async ({ page, context }) => {
  test.setTimeout(90_000);
  const server = await freshServer(CORE);
  const address = server.origin + "/#/setup";
  let starts = 0;
  context.on("request", request => {
    if (request.url().endsWith("/workspace-api/setup/begin")) starts++;
  });
  try {
    const first = await context.newPage();
    await first.goto(server.link);
    await expect(first.getByTestId("setup-interface-continue")).toBeVisible();
    await expect(first).toHaveURL(address);
    await first.close();

    await page.goto(address);
    await expect(page.getByRole("heading", { name: "Resume setup" })).toBeVisible();
    await expect(page.getByRole("link", { name: "Sign in" })).toHaveCount(0);
    const field = page.getByLabel("Full setup link");
    await expect(field).toHaveAttribute("type", "password");
    const resume = page.getByRole("button", { name: "Continue setup" });
    await expect(resume).toBeDisabled();
    for (const invalid of [address, "https://other.example/#/setup/another-workspace-link"]) {
      await field.fill(invalid);
      await resume.click();
      await expect(page.getByRole("alert")).toContainText("full link for this server");
      await expect(page).toHaveURL(address);
    }
    await field.fill(server.link);
    await field.press("Enter");
    await expect(page.getByTestId("setup-interface-continue")).toBeVisible();
    await expect(page).toHaveURL(address);
    await page.reload();
    await chooseInitialLayout(page);
    expect(starts).toBe(0);
    await makeAdministrator(page);
    await expect(page.getByLabel("Pack language")).toBeVisible({ timeout: 30_000 });
    expect(starts).toBe(1);
    expect(await page.evaluate(() => sessionStorage.getItem("ow:setup:pending-token"))).toBeNull();
  } finally {
    await server.stop();
  }
});

test("SET-053: only a refused link asks for a replacement, and the original link still opens", async ({ page }) => {
  test.setTimeout(90_000);
  const server = await freshServer(CORE);
  try {
    await page.goto(server.origin + "/#/setup/no-longer-current-setup-link");
    await page.route("**/workspace-api/setup/begin", route => route.fulfill({
      status: 429, json: { reason: "slow-down" },
    }), { times: 1 });
    await makeAdministrator(page);
    await expect(page.getByRole("alert")).toBeVisible();
    await page.reload();
    await makeAdministrator(page);
    await expect(page.getByText(/The server no longer accepts that link/)).toBeVisible();
    expect(await page.evaluate(() => sessionStorage.getItem("ow:setup:pending-token"))).toBeNull();
    await page.goto(server.link);
    await makeAdministrator(page);
    await expect(page.getByLabel("Pack language")).toBeVisible({ timeout: 30_000 });
  } finally {
    await server.stop();
  }
});

test("SET-051: a shortened setup address on a phone gives recovery instructions in Chinese", async ({ browser }) => {
  const server = await freshServer(CORE);
  const page = await browser.newPage({ locale: "zh-CN", viewport: { width: 390, height: 844 }, colorScheme: "dark" });
  try {
    await page.goto(server.origin + "/#/setup");
    const field = page.getByLabel("完整的初始化链接");
    await field.fill(server.origin + "/#/setup");
    await page.getByRole("button", { name: "继续设置" }).click();
    await expect(page.getByRole("alert")).toContainText("请粘贴本服务的完整链接");
    expect(await page.evaluate(() => document.scrollingElement!.scrollWidth)).toBeLessThanOrEqual(390);
    await field.fill(server.link);
    await page.getByRole("button", { name: "继续设置" }).click();
    await expect(page.getByRole("heading", { name: "选择工作区界面布局" })).toBeVisible();
  } finally {
    await page.close();
    await server.stop();
  }
});

test("Skip AI setup opens starter packs and keeps the selected layout without an assistant", async ({ page }, info) => {
  test.setTimeout(120_000);
  const server = await freshServer(WITH_AI, "embedded");
  const writes: string[] = [];
  page.on("request", request => {
    if (request.url().endsWith("/admin.interface.update")) writes.push(request.url());
  });
  try {
    await page.goto(server.link);
    await expect(page.getByRole("heading", { name: "Choose your workspace layout" })).toBeVisible();
    await expect(page.getByTestId("setup-interface-pack-google")).toHaveAccessibleName("Google Workspace Open apps from the grid in the top bar.");
    await expect(page.getByTestId("setup-interface-pack-slack")).toHaveAccessibleName("Slack Switch apps from the left sidebar.");
    await info.attach("initial-layout", { body: await page.screenshot(), contentType: "image/png" });
    await chooseInitialLayout(page, "slack");
    expect(writes).toHaveLength(0);
    await makeAdministrator(page);
    const skip = page.getByRole("button", { name: "Skip AI setup for now" });
    await expect(skip).toBeVisible({ timeout: 30_000 });
    expect(writes).toHaveLength(1);
    const layout = await page.request.post(server.origin + "/workspace-api/capabilities/admin.interface.get", { data: {} });
    expect((await layout.json()).effective.pack).toBe("slack");
    await expect(page.locator(".md-skip-ai")).toContainText("Admin");
    await checkProviderChoices(page, server.origin, "en-US");
    await info.attach("skip-ai", { body: await page.screenshot(), contentType: "image/png" });
    await page.route("**/capabilities/admin.setup.step.defer", route => route.abort(), { times: 1 });
    await skip.click();
    await expect(page.getByRole("alert")).toBeVisible();
    await expect(skip).toBeEnabled();
    await skip.click();
    const packs = page.getByRole("heading", { name: "Workspace starter pack" });
    await expect(packs).toBeVisible();
    await page.reload();
    await expect(packs).toBeVisible();
    await expect(page.getByRole("navigation", { name: "Steps of the set-up" })).not.toContainText(/Speech-to-text|Features, the few|Meet your Workspace Agent/);
    await page.getByRole("button", { name: "Continue with Clean Slate" }).click();
    await expect(page.getByRole("heading", { name: "Your workspace is ready" })).toBeVisible();
    await page.getByRole("button", { name: "Open the workspace" }).click();
    await expect(page).toHaveURL(server.origin + "/#/");
    await expect(page.getByRole("button", { name: /^Account: Ada Lovelace/ }).first()).toBeVisible();
    await expect(page.getByRole("dialog")).toHaveCount(0);
    await page.goto(server.origin + "/#/admin");
    const checklist = page.getByRole("region", { name: "Set up your workspace" });
    await expect(checklist).toContainText("Left for later");
    await expect(checklist).not.toContainText(/Speech-to-text|Features, the few|Meet your Workspace Agent/);
    await checklist.getByRole("link", { name: "Continue" }).click();
    await expect(skip).toBeVisible();

    await page.goto(server.origin + "/#/admin/p/console.interface");
    await expect(page.getByTestId("interface-pack-card-google")).toHaveAccessibleName("Google Workspace Open apps from the grid in the top bar.");
    await expect(page.getByTestId("interface-pack-card-slack")).toHaveAccessibleName("Slack Active Switch apps from the left sidebar.");
    await expect(page.getByText("To choose which app opens first, go to Account › Start page.")).toBeVisible();
  } finally {
    await server.stop();
  }
});

test("after skipping AI, Admin verifies the provider, resumes suggested roles and records the first Copilot call", async ({ page }) => {
  test.setTimeout(120_000);
  const server = await freshServer(WITH_AI, "embedded");
  const model = await startModelStub();
  const admin = server.origin + "/#/admin/p/models.ai";
  const read = async (id: string) => {
    const response = await page.request.post(server.origin + "/workspace-api/capabilities/" + id, { data: {} });
    expect(response.ok()).toBe(true);
    return response.json();
  };
  try {
    await page.goto(server.link);
    await makeAdministrator(page);
    await page.getByRole("button", { name: "Skip AI setup for now" }).click();
    await skipStarterPack(page);
    await page.getByRole("button", { name: "Open the workspace" }).click();
    await expect(page).toHaveURL(server.origin + "/#/");
    const header = page.locator('button[data-panel="copilot"]');
    const panel = page.locator('aside.side-panel[data-panel="copilot"]');
    await page.goto(server.origin + "/#/admin/copilot");
    await expect(header).toHaveCount(0);
    await page.getByRole("link", { name: "Open AI models and policies" }).click();
    const setup = page.getByRole("button", { name: "Set up AI", exact: true });
    await expectReadableHover(setup);
    await setup.click();
    const dialog = page.getByRole("dialog");
    await dialog.getByLabel("Provider").selectOption("openai-compatible");
    await dialog.getByLabel("Address").fill(model.url);
    await dialog.getByLabel("API key").fill("incorrect");
    await dialog.getByRole("button", { name: "Connect and continue" }).click();
    await expect(dialog.getByRole("alert")).toContainText("refused the key");
    expect(await read("models.connection.list")).toEqual([]);

    await dialog.getByLabel("API key").fill(STUB_KEY);
    await dialog.getByRole("button", { name: "Connect and continue" }).click();
    await expect(dialog.getByLabel("Main model")).toHaveValue(/\/gpt-4\.1$/);
    await expect(dialog.getByRole("combobox")).toHaveCount(1);
    await dialog.getByText("Advanced settings", { exact: false }).click();
    await expect(dialog.getByLabel("Fast model")).toHaveValue(/\/gpt-4\.1-mini$/);
    await dialog.getByRole("button", { name: "Cancel" }).click();
    await expect(dialog).toBeHidden();
    expect(await read("models.connection.list")).toHaveLength(1);
    expect((await read("models.role.list")).roles.some((role: { model?: object }) => role.model)).toBe(false);

    await page.goto(server.origin + "/#/admin/copilot");
    await page.reload();
    await page.getByRole("link", { name: "Set up Copilot" }).click();
    await expect(dialog.getByLabel("Main model")).toHaveValue(/\/gpt-4\.1$/);
    await dialog.getByRole("button", { name: "Save roles and continue" }).click();
    await expect(dialog.getByRole("button", { name: "Enable recommended features" })).toBeVisible();
    await expect(dialog.getByRole("checkbox")).toHaveCount(0);
    await expect(header).toHaveCount(0);
    expect((await read("models.feature.list")).features.some((feature: { enabled: boolean }) => feature.enabled)).toBe(false);
    await dialog.getByRole("button", { name: "Choose features myself" }).click();
    await expect(dialog.getByRole("listitem").filter({ has: page.getByText("Copilot", { exact: true }) }).getByRole("checkbox")).toBeChecked();
    await dialog.getByRole("button", { name: "Select all on-demand", exact: true }).click();
    await expect(dialog.getByRole("button", { name: "Enable recommended features" })).toHaveCount(0);
    const selected = await dialog.getByRole("checkbox", { checked: true }).count();
    await dialog.getByRole("button", { name: "Turn on the ticked features" }).click();
    await expect(dialog).toBeHidden();
    await expect(page.getByRole("status").filter({ hasText: selected + " AI features enabled" })).toBeVisible();
    // Neither a reload nor a window focus change should be needed to refresh the panel.
    await expect(header).toBeVisible();
    await page.getByRole("button", { name: "Try Copilot" }).click();
    await expect(panel).toBeVisible();
    await expect(panel.getByText("Which AI features still need a model?", { exact: true })).toBeVisible();
    const organizationSetup = panel.getByRole("button", { name: "Set up the organization" });
    await expectReadableHover(organizationSetup);
    await organizationSetup.focus();
    await organizationSetup.press("Enter");
    await expect(panel.getByText("What would you like to set up? You approve each change.")).toBeVisible();
    await expect(panel.getByRole("button", { name: "Help me create groups and invite people from my list." })).toBeVisible();
    await panel.getByRole("button", { name: "Back", exact: true }).click();
    await expect(organizationSetup).toBeVisible();
    await header.click();
    await expect(panel).toBeHidden();
    const enabled = (await read("models.feature.list")).features.filter((feature: { enabled: boolean }) => feature.enabled);
    expect(enabled).toHaveLength(selected);
    expect(enabled.every((feature: { runs: string }) => feature.runs === "asked")).toBe(true);
    await page.getByRole("tab", { name: "Usage" }).click();
    await expect(page.getByText("Connection tests and setup greetings", { exact: false })).toBeVisible();
    await page.getByRole("combobox", { name: "Outcome" }).selectOption("failed");
    await expect(page.getByText("No calls match these filters.")).toBeVisible();

    await page.getByRole("tab", { name: "Advanced settings", exact: true }).click();
    await expect(page.locator(".ad-setting").first()).toBeVisible();
    await page.locator(".ad-nav").getByRole("link", { name: "Copilot for employees", exact: true }).click();
    await page.reload();
    await expect(header).toBeVisible();
    const navigation = page.locator(".ad-nav");
    await expect(navigation.locator('a[href="#/admin/p/copilot.setup"], a[href="#/admin/models"]')).toHaveCount(0);
    await expect(navigation.getByRole("link", { name: "Shared agents", exact: true, includeHidden: true })).toHaveCount(1);
    await expect(page.getByRole("link", { name: "My preferences" })).toHaveAttribute("href", "#/agent/profile");
    const style = page.locator('[data-setting-key="copilot.profile.style"]');
    await expect(style).toContainText("Default · members can change");
    await style.getByRole("button", { name: "Change", exact: true }).click();
    await style.getByRole("combobox").selectOption("formal");
    await style.getByRole("checkbox", { name: "Require this value for everyone" }).check();
    const save = style.getByRole("button", { name: "Save", exact: true });
    await expect(save).toBeDisabled();
    await style.getByLabel("Lock reason").fill("Company style guide");
    await save.click();
    await expect(style).toContainText("Locked for everyone");
    expect((await read("copilot.profile.read")).profile.items.style).toMatchObject({ value: "formal", locked: "Company style guide" });
    await page.getByRole("tab", { name: "Employee assistants" }).click();
    await expect(page.getByRole("tab", { name: "Employee assistants", selected: true })).toBeVisible();
    await page.getByRole("tab", { name: "Organization settings", exact: true }).click();
    const open = page.getByRole("button", { name: "Open Copilot", exact: true });
    await expectReadableHover(open);
    await open.click();
    const input = panel.locator(".cp-composer").getByRole("textbox");
    await page.request.post(`http://127.0.0.1:${model.port}/stub/script`, {
      data: { model: "gpt-4.1", responses: [{ text: "Hello from your assistant." }] },
    });
    await input.fill("Say hello");
    await input.press("Enter");
    await expect(panel.getByText("Hello from your assistant.", { exact: true })).toBeVisible({ timeout: 20_000 });
    await expect.poll(() => read("models.usage.list"), { timeout: 20_000 }).toContainEqual(
      expect.objectContaining({ use: "copilot.chat", model: "gpt-4.1", outcome: "done" }),
    );
    await header.click();
    await page.goto(admin + "/usage");
    await expect(page.getByRole("table", { name: "Usage" })).toContainText("copilot.chat");
    await expect(page.getByText("Some calls have no cost estimate.", { exact: false })).toBeVisible();
  } finally {
    await model.close();
    await server.stop();
  }
});

test("The first language carries through the phone setup, AI skip and starter packs", async ({ page }, info) => {
  test.setTimeout(120_000);
  const server = await freshServer(WITH_AI, "embedded");
  try {
    await page.setViewportSize({ width: 390, height: 844 });
    await page.emulateMedia({ colorScheme: "dark", reducedMotion: "reduce" });
    await page.goto(server.link);
    await page.getByRole("combobox", { name: "Your interface language", exact: true }).selectOption("zh-CN");
    await expect(page.getByRole("heading", { name: "选择工作区界面布局" })).toBeVisible();
    await expect(page.getByTestId("setup-interface-pack-google")).toHaveAccessibleName("Google Workspace 从顶部的九宫格菜单打开应用。");
    await expect(page.getByTestId("setup-interface-pack-slack")).toHaveAccessibleName("Slack 从左侧导航栏直接切换应用。");
    await info.attach("initial-layout-zh", { body: await page.screenshot({ fullPage: true }), contentType: "image/png" });
    await page.getByTestId("setup-interface-continue").click();
    await expect(page.getByLabel("你的姓名")).toBeVisible();
    await expect(page.locator("form.setup-step select, form.setup-step details")).toHaveCount(0);
    expect(await page.evaluate(() => document.scrollingElement!.scrollWidth)).toBeLessThanOrEqual(390);
    await info.attach("simple-admin-zh", { body: await page.locator("form.setup-step").screenshot(), contentType: "image/png" });
    await page.getByLabel("你的姓名").fill("Ada Lovelace");
    await page.getByLabel("你的电子邮件地址").fill("ada@example.com");
    const password = page.getByRole("button", { name: "改用密码" });
    if (await password.isVisible()) await password.click();
    await page.getByLabel("创建密码").fill("copper lantern orchard river");
    const confirm = page.getByLabel("确认", { exact: true });
    await confirm.fill("different");
    await page.getByLabel("组织名称").fill("Analytical Engines");
    await page.getByRole("button", { name: "创建账号" }).click();
    await expect(page.getByRole("alert")).toHaveText("两次输入的密码不一致，请重试。");
    await page.getByRole("button", { name: "显示确认密码" }).click();
    await expect(confirm).toHaveAttribute("type", "text");
    await expect(page.getByLabel("创建密码")).toHaveAttribute("type", "password");
    await page.getByRole("button", { name: "隐藏确认密码" }).click();
    await confirm.fill("copper lantern orchard river");
    await page.getByRole("button", { name: "创建账号" }).click();
    const skip = page.getByRole("button", { name: "暂不配置 AI，继续体验" });
    await expect(skip).toBeInViewport({ timeout: 30_000 });
    await expect(page.locator(".md-skip-ai")).toContainText("管理控制台");
    expect(await page.evaluate(() => document.scrollingElement!.scrollWidth)).toBeLessThanOrEqual(390);
    await checkProviderChoices(page, server.origin, "zh-CN");
    await info.attach("skip-ai-zh", { body: await page.screenshot(), contentType: "image/png" });
    await skip.click();
    await expect(page.getByLabel("启动包语言")).toHaveValue("en-US");
  } finally {
    await server.stop();
  }
});

test("SUT-01, SUT-03, SUT-04, SUT-05, SUT-06: the link opens the steps of what was installed once, a model is kept once it answered, and what is left is in Admin", async ({ page, browser }) => {
  test.setTimeout(240_000);
  const stub = await startModelStub();
  const server = await freshServer(WITH_AI, "embedded");
  try {
    await page.goto(server.link, { waitUntil: "domcontentloaded" });
    // The link is out of the address at once (SET-051), and reloading before submitting still keeps setup open.
    await expect(page).toHaveURL(`${server.origin}/#/setup`);
    await page.reload({ waitUntil: "domcontentloaded" });
    await expect(page).toHaveURL(`${server.origin}/#/setup`);
    await expect(page.getByRole("heading", { name: "Choose your workspace layout" })).toBeVisible();
    const steps = page.getByRole("navigation", { name: "Steps of the set-up" });
    await expect(steps).toContainText("The administrator and the organization");
    await expect(steps).toContainText("A model that works");
    await expect(steps).not.toContainText("Speech-to-text model");
    await expect(steps).not.toContainText("Features, the few that matter");
    await expect(steps).toContainText("Workspace starter pack");
    await expect(steps).toContainText("Choose your workspace layout");
    await expect(steps).not.toContainText("Meet your Workspace Agent");
    await chooseInitialLayout(page);
    await expect(page.locator("form.setup-step select, form.setup-step details")).toHaveCount(0);
    await makeAdministrator(page);

    // A wrong key is not kept and says why; the right one brings the agent's first words, and only then the main model.
    await expect(page.getByRole("heading", { name: "A model that works" })).toBeVisible({ timeout: 30_000 });
    expect(await page.evaluate(() => window.sessionStorage.getItem("ow:setup:pending-token"))).toBeNull();
    await page.getByLabel("Provider").selectOption({ label: "OpenAI-compatible server" });
    await page.getByLabel("Address of its API").fill(stub.url);
    await page.getByLabel("API key, if it needs one").fill("not-the-key");
    await page.getByRole("button", { name: "Connect" }).click();
    await expect(page.getByRole("alert")).toContainText("refused the key");
    await expect(page.getByRole("heading", { name: "The main model" })).toHaveCount(0);
    await page.getByLabel("API key, if it needs one").fill(STUB_KEY);
    await page.getByRole("button", { name: "Connect" }).click();
    await expect(page.locator(".setup-typed")).toHaveAttribute("aria-busy", "false", { timeout: 30_000 });
    await expect(page.locator(".setup-typed")).not.toBeEmpty();
    await expect(page.locator("main.setup")).toHaveClass(/setup-alive/);
    await expect(page.getByRole("heading", { name: "The main model" })).toBeVisible();
    await expect(page.getByLabel("API key, if it needs one")).toHaveCount(0);
    await page.getByRole("button", { name: "Confirm the main model" }).click();

    // Speech is left for later; features are confirmed as proposed; Clean Slate finishes organization setup.
    await expect(page.getByRole("heading", { name: "Speech-to-text model" })).toBeVisible();
    await page.getByRole("button", { name: "Later" }).click();
    await expect(page.getByRole("heading", { name: "Features, the few that matter" })).toBeVisible();
    const copilotFeature = page.getByRole("checkbox", { name: "Copilot", exact: true });
    await expect(copilotFeature).toBeChecked();
    await page.getByRole("button", { name: "Clear all", exact: true }).click();
    await expect(page.getByRole("button", { name: "Turn on 0 features", exact: true })).toBeVisible();
    await copilotFeature.check();
    await expect(page.getByRole("button", { name: "Turn on 1 feature", exact: true })).toBeVisible();
    await page.getByRole("button", { name: "Select suggested on-demand features" }).click();
    await page.getByRole("button", { name: /^Turn on \d+ features?$/ }).click();
    await expect(page.getByRole("heading", { name: "Workspace starter pack" })).toBeVisible();
    await page.getByRole("button", { name: "Continue with Clean Slate" }).click();

    await expect(page.getByRole("heading", { name: "Your workspace is ready" })).toBeVisible();
    await openAgentSetup(page, server.origin);
    const face = page.getByRole("img", { name: /Ada.*agent/ });
    await expect(face).toBeVisible();
    await expect(face).toHaveAttribute("data-state", "idle");
    const bounds = await face.boundingBox();
    expect(bounds?.width).toBe(112);
    expect(bounds?.height).toBe(112);
    await expect(page.getByLabel("Persona", { exact: true })).toBeVisible();
    await test.info().attach("first-run-agent-wide", { body: await page.locator(".setup-frame").screenshot(), contentType: "image/png" });
    await page.setViewportSize({ width: 390, height: 844 });
    await page.emulateMedia({ reducedMotion: "reduce" });
    await expect(face).toHaveAttribute("data-still", "true");
    expect(await steps.getByRole("listitem").evaluateAll((items) => items.every((item) => item.scrollWidth <= item.clientWidth))).toBe(true);
    expect(await page.evaluate(() => document.scrollingElement!.scrollWidth)).toBeLessThanOrEqual(390);
    await test.info().attach("first-run-agent-phone", { body: await page.locator(".setup-frame").screenshot(), contentType: "image/png" });
    await page.emulateMedia({ reducedMotion: "no-preference" });
    await page.setViewportSize({ width: 1440, height: 900 });
    const readAgent = async () => {
      const response = await page.request.post(server.origin + "/workspace-api/capabilities/copilot.agent.get", { data: {} });
      expect(response.ok()).toBe(true);
      return response.json() as Promise<{ face: { shape: string; color: string; eyes: string }; firstFace: { shape: string }; version: number }>;
    };
    const initial = await readAgent();
    const different = initial.face.shape === "ghost" ? "star" : "ghost";
    await page.getByText("More appearance", { exact: true }).click();
    const shape = page.getByRole("combobox", { name: "Shape" });
    await shape.selectOption(different);
    await expect(face).toHaveAttribute("data-shape", different);
    expect((await readAgent()).version).toBe(initial.version);
    await page.getByRole("button", { name: "Skip changes" }).click();
    await expect(page.getByRole("heading", { name: "Your workspace is ready" })).toBeVisible();
    expect((await readAgent()).face).toEqual(initial.face);

    await openAgentSetup(page, server.origin);
    await page.getByText("More appearance", { exact: true }).click();
    await page.getByRole("radio", { name: "Light eyes" }).click();
    await page.getByRole("button", { name: "Shuffle", exact: true }).click();
    await expect(page.getByRole("radio", { name: "Dark eyes" })).toHaveAttribute("aria-checked", "true");
    await page.getByRole("button", { name: "Reset", exact: true }).click();
    await expect(face).toHaveAttribute("data-shape", initial.firstFace.shape);
    await shape.selectOption(different);
    // Another caller changes the same identity while the preview is open. Its version survives the stale save.
    const renamed = await page.request.post(server.origin + "/workspace-api/capabilities/copilot.agent.update", { data: { name: "Juniper Grove", expectedVersion: initial.version } });
    expect(renamed.ok()).toBe(true);
    await page.getByRole("button", { name: "Keep this identity and continue" }).click();
    await expect(page.getByRole("alert")).toContainText("changed since it was read");
    await expect(page.getByLabel("Name", { exact: true })).toHaveValue("Juniper Grove");
    await expect(face).toHaveAttribute("data-shape", initial.face.shape);
    await shape.selectOption(different);
    const red = page.getByRole("radiogroup", { name: "Color", exact: true }).getByRole("radio", { name: "Red", exact: true });
    const redColor = agentColors.find((entry) => entry.name === "red")!.value;
    await red.click();
    const eyes = page.getByRole("radio", { name: "Light eyes" });
    await eyes.click();
    await expect(red).toHaveAttribute("aria-checked", "true");
    await expect(eyes).toHaveAttribute("aria-checked", "true");
    await page.emulateMedia({ reducedMotion: "reduce" });
    await expect(face.locator("svg")).toBeVisible();
    expect(await face.locator("svg").innerHTML()).toContain(redColor);
    expect((await face.locator("svg").innerHTML()).toLowerCase()).toContain("#ffffff");
    await expect(page.locator('input[type="file"]')).toHaveCount(0);
    await page.getByRole("button", { name: "Keep this identity and continue" }).click();
    await expect(page.getByRole("heading", { name: "Your workspace is ready" })).toBeVisible();
    expect((await readAgent()).face).toEqual({ shape: different, color: redColor, eyes: "#ffffff" });
    await expect(page.getByText("Steps left for later: 1.")).toBeVisible();

    // Admin lists what is left, with what it keeps waiting, and opens the step again.
    await page.goto(`${server.origin}/#/admin`);
    const left = page.getByRole("region", { name: "Set up your workspace" });
    await expect(left).toContainText("Speech-to-text model");
    await expect(left).toContainText("Left for later");
    await expect(left).toContainText("Voice input");
    await left.getByRole("link", { name: "Continue" }).click();
    await expect(page.getByRole("heading", { name: "Speech-to-text model" })).toBeVisible();

    // A second use of the link: nobody new gets in by it.
    const other = await browser.newContext();
    const second = await other.newPage();
    await second.goto(server.link, { waitUntil: "domcontentloaded" });
    await expect(second.getByRole("heading", { name: "Sign in to go on with the set-up" })).toBeVisible();
    await other.close();
  } finally {
    await server.stop();
    await stub.close();
  }
});

test("SUT-06: one click enables ready AI features and keeps recording a separate choice", async ({ page }) => {
  test.setTimeout(150_000);
  const stub = await startModelStub();
  const server = await freshServer(`${WITH_AI},rtc,meet,recording,transcription,minutes`, "embedded");
  try {
    await page.goto(server.link, { waitUntil: "domcontentloaded" });
    await makeAdministrator(page);
    await page.getByLabel("Provider").selectOption({ label: "OpenAI-compatible server" });
    await page.getByLabel("Address of its API").fill(stub.url);
    await page.getByLabel("API key, if it needs one").fill(STUB_KEY);
    await page.getByRole("button", { name: "Connect", exact: true }).click();
    await page.getByRole("button", { name: "Confirm the main model" }).click();
    await page.getByRole("button", { name: "Confirm", exact: true }).click();
    const enable = page.getByRole("button", { name: "Enable recommended features" });
    await expect(enable).toBeVisible();
    const offer = page.locator(".md-recommendations");
    await expect(offer).toContainText("Transcribe meeting recordings");
    await expect(offer).toContainText("Meeting minutes");
    await expect(page.getByRole("checkbox", { name: "Meeting minutes", exact: true })).not.toBeChecked();
    const consent = page.getByRole("checkbox", { name: /Allow authorized hosts/ });
    await expect(consent).not.toBeChecked();
    await page.setViewportSize({ width: 390, height: 844 });
    await enable.scrollIntoViewIfNeeded();
    expect(await offer.evaluate(node => node.scrollWidth <= node.clientWidth)).toBe(true);
    await enable.focus();
    await enable.press("Enter");
    await expect(page.getByRole("heading", { name: "Workspace starter pack" })).toBeVisible();
    const read = async (id: string, data: object = {}) => {
      const result = await page.request.post(`${server.origin}/workspace-api/capabilities/${id}`, { data });
      expect(result.ok()).toBeTruthy();
      return result.json();
    };
    const { features } = await read("models.feature.list") as { features: { id: string; enabled: boolean; recommended: boolean }[] };
    for (const id of ["copilot.assistant", "minutes.meetings", "transcription.meetings"]) {
      expect(features.find(feature => feature.id === id)?.enabled).toBe(true);
    }
    expect(features.some(feature => feature.recommended)).toBe(false);
    const settings = await read("admin.setting.list", { scope: "organization" }) as { key: string; effective: { value: unknown } }[];
    for (const key of ["recording.allowed", "recording.autoStart", "minutes.automatic"]) {
      expect(settings.find(setting => setting.key === key)?.effective.value).toBe(false);
    }
  } finally {
    await server.stop();
    await stub.close();
  }
});

test("SUT-06: a worker that is off explains why the connected model cannot run features", async ({ page }) => {
  test.setTimeout(120_000);
  const stub = await startModelStub();
  const server = await freshServer(WITH_AI, "off");
  try {
    await page.goto(server.link, { waitUntil: "domcontentloaded" });
    await makeAdministrator(page);
    await page.getByLabel("Provider").selectOption({ label: "OpenAI-compatible server" });
    await page.getByLabel("Address of its API").fill(stub.url);
    await page.getByLabel("API key, if it needs one").fill(STUB_KEY);
    await page.getByRole("button", { name: "Connect", exact: true }).click();
    await page.getByRole("button", { name: "Confirm the main model" }).click();
    await expect(page.getByRole("heading", { name: "Speech-to-text model" })).toBeVisible();
    await page.getByRole("button", { name: "Later" }).click();
    await expect(page.getByRole("status").filter({ hasText: /Enable the worker/ })).toBeVisible();
    await expect(page.getByRole("button", { name: "Enable recommended features", exact: true })).toHaveCount(0);
    await page.locator(".setup-fold").filter({ hasText: "Copilot" }).locator("summary").click();
    await expect(page.getByRole("checkbox", { name: "Copilot", exact: true })).toBeDisabled();
    await page.getByRole("button", { name: "Later" }).click();
    await expect(page.getByRole("heading", { name: "Workspace starter pack" })).toBeVisible();
  } finally {
    await server.stop();
    await stub.close();
  }
});

test("SET-010: the administrator can reveal and mask each password independently", async ({ page }) => {
  test.setTimeout(90_000);
  const server = await freshServer(CORE);
  try {
    await page.goto(server.link);
    await fillAdministrator(page);
    const password = page.getByLabel("Create a password", { exact: true });
    const confirmation = page.getByLabel("Confirm", { exact: true });
    const button = (name: string) => page.getByRole("button", { name, exact: true });
    await expect(password).toHaveAttribute("type", "password");
    await expect(confirmation).toHaveAttribute("type", "password");
    await password.focus();
    await button("Show password").click();
    await expect(password).toBeFocused();
    await expect(password).toHaveAttribute("type", "text");
    await expect(confirmation).toHaveAttribute("type", "password");
    await button("Show confirmation password").press("Space");
    await expect(confirmation).toHaveAttribute("type", "text");
    await button("Hide password").press("Enter");
    await expect(password).toHaveAttribute("type", "password");
    await expect(confirmation).toHaveAttribute("type", "text");
    await button("Hide confirmation password").click();
    await expect(confirmation).toHaveAttribute("type", "password");
    await expect(confirmation).toHaveValue(await password.inputValue());

    if (await button("Use a passkey instead").isVisible()) {
      await button("Show password").click();
      await button("Use a passkey instead").click();
      await button("Use a password instead").click();
      await expect(password).toHaveAttribute("type", "password");
    }
    await confirmation.fill("different");
    await button("Create account").click();
    await expect(page.getByRole("alert")).toHaveText("Those passwords didn't match. Try again.");
  } finally {
    await server.stop();
  }
});

test("SET-053: an interrupted password setup keeps the chosen language separate from the organization", async ({ page }) => {
  test.setTimeout(90_000);
  const server = await freshServer(CORE, "off", { WORKSPACE_I18N_DEFAULT_UI_LOCALE: "zh-CN" });
  try {
    await page.goto(server.link);
    await page.getByLabel("Your interface language").selectOption("zh-CN");
    await page.getByLabel("我的界面语言").selectOption("en-US");
    await fillAdministrator(page);
    await page.getByLabel("Create a password").fill("short");
    await page.getByLabel("Confirm", { exact: true }).fill("short");
    await page.getByRole("button", { name: "Create account" }).click();
    await expect(page.getByRole("alert")).toContainText("too short");
    await page.reload();
    await expect(page.getByLabel("Your interface language")).toHaveValue("en-US");
    await expect(page.locator("form.setup-step select")).toHaveCount(1);
    // An older workspace server returns the packs without defaultLocale.
    let lists = 0;
    await page.route("**/capabilities/organization.starterpack.list", async route => {
      lists++;
      const response = await route.fetch();
      const body = await response.json();
      delete body.defaultLocale;
      await route.fulfill({ response, json: body });
    });
    await makeAdministrator(page);
    const layout = page.getByTestId("setup-interface-continue");
    await expect(layout.or(page.getByLabel("Pack language")).first()).toBeVisible({ timeout: 30_000 });
    if (await layout.isVisible()) await layout.click();
    await expect(page.getByLabel("Pack language")).toHaveValue("zh-CN", { timeout: 30_000 });
    await expect(page.getByLabel("Pack language")).toBeEnabled();
    expect(lists).toBe(1);
    expect(await page.evaluate(() => sessionStorage.getItem("ow:setup:language"))).toBeNull();
  } finally {
    await server.stop();
  }
});

test("SUT-02: with only Drive and Office the administrator can enter without setting up AI", async ({ page }) => {
  test.setTimeout(180_000);
  const server = await freshServer(`${CORE},files,drive,office,exchange,covers,features`);
  try {
    await page.goto(server.link, { waitUntil: "domcontentloaded" });
    const steps = page.getByRole("navigation", { name: "Steps of the set-up" });
    await expect(steps).toContainText("The administrator and the organization");
    await expect(steps).not.toContainText("A model that works");
    await makeAdministrator(page);
    await expect(page.getByRole("heading", { name: "Workspace starter pack" })).toBeVisible({ timeout: 30_000 });
    await page.getByRole("button", { name: "Continue with Clean Slate" }).click();
    await expect(page.getByRole("heading", { name: "Your workspace is ready" })).toBeVisible({ timeout: 30_000 });
    await page.getByRole("button", { name: "Open the workspace" }).click();
    await expect(page).toHaveURL(`${server.origin}/#/`);
  } finally {
    await server.stop();
  }
});

test("SUT-10: the first administrator creates the two samples without a model and opens both native editors", async ({ page }, testInfo) => {
  test.setTimeout(180_000);
  const server = await freshServer(`${CORE},files,drive,office,exchange,covers,features`, "embedded");
  try {
    await page.goto(server.link, { waitUntil: "domcontentloaded" });
    await makeAdministrator(page);
    await expect(page.getByRole("heading", { name: "Workspace starter pack" })).toBeVisible({ timeout: 30_000 });
    await page.getByRole("button", { name: "Continue with Clean Slate" }).click();
    const samples = page.getByRole("region", { name: "Samples in My Drive" });
    const create = samples.getByRole("button", { name: "Create sample files" });
    await expect(create).toBeVisible();
    await testInfo.attach("first-day-before", { body: await page.screenshot(), contentType: "image/png" });
    await create.click();
    const guide = samples.getByRole("link", { name: "Getting-started document" });
    const checklist = samples.getByRole("link", { name: "Setup checklist sheet" });
    await expect(guide).toBeVisible({ timeout: 30_000 });
    const first = await guide.getAttribute("href"), second = await checklist.getAttribute("href");
    expect(first).not.toEqual(second);
    await testInfo.attach("first-day-samples", { body: await page.screenshot(), contentType: "image/png" });
    const screen = page.viewportSize();
    await page.setViewportSize({ width: 390, height: 844 });
    await expect(checklist).toBeInViewport();
    expect(await samples.evaluate(el => el.scrollWidth <= el.clientWidth)).toBe(true);
    await testInfo.attach("first-day-phone", { body: await page.screenshot(), contentType: "image/png" });
    if (screen) await page.setViewportSize(screen);
    await guide.click();
    await expect(page).toHaveTitle(/Getting started \(sample\)/);
    await expect(page.locator("canvas:visible").first()).toBeVisible({ timeout: 60_000 });
    await page.goBack();
    await expect(checklist).toHaveAttribute("href", second!);
    await checklist.click();
    await expect(page).toHaveTitle(/Setup checklist \(sample\)/);
    await expect(page.locator("canvas:visible").first()).toBeVisible({ timeout: 60_000 });
    await page.goBack();
    const setup = page.url();
    await page.goto(`${server.origin}/#/files`);
    await side(page, "My files").click();
    await page.getByRole("radio", { name: "List layout" }).click();
    const original = row(page, "Getting started (sample)");
    await expect(original).toHaveAccessibleDescription("Sample");
    await original.hover();
    await original.getByRole("button", { name: "Rename", exact: true }).click();
    await page.getByLabel("Name", { exact: true }).fill("My onboarding notes");
    await page.getByRole("button", { name: "OK", exact: true }).click();
    const renamed = row(page, "My onboarding notes");
    await expect(renamed.getByText("Sample", { exact: true })).toBeVisible();
    await renamed.click({ button: "right" });
    await menuItem(page, "Make a copy").click();
    await expect(row(page, "Copy of My onboarding notes")).toBeVisible();
    await expect(row(page, "Copy of My onboarding notes").getByText("Sample", { exact: true })).toHaveCount(0);
    await testInfo.attach("drive-original-and-copy", { body: await page.screenshot(), contentType: "image/png" });
    await page.getByRole("radio", { name: "Grid layout" }).click();
    const card = page.getByRole("gridcell", { name: "My onboarding notes", exact: true });
    await expect(card.getByText("Sample", { exact: true })).toBeVisible();
    await page.goto(setup);
    const remove = samples.getByRole("button", { name: "Move samples to Trash" });
    await page.setViewportSize({ width: 390, height: 844 });
    await expect(remove).toBeInViewport();
    await testInfo.attach("withdrawal-button-measurement", { body: JSON.stringify(await remove.boundingBox()), contentType: "application/json" });
    await testInfo.attach("first-day-before-withdrawal", { body: await page.screenshot(), contentType: "image/png" });
    await remove.focus();
    await page.keyboard.press("Enter");
    await expect(page.getByRole("status").filter({ hasText: "Samples removed from setup" })).toBeVisible();
    await expect(samples).toHaveCount(0);
    await testInfo.attach("first-day-after-withdrawal", { body: await page.screenshot(), contentType: "image/png" });
    const loaded = page.waitForResponse(response => response.url().endsWith("/drive.samples.get") && response.ok());
    await page.reload();
    await loaded;
    await expect(samples).toHaveCount(0);
    if (screen) await page.setViewportSize(screen);
    await page.goto(`${server.origin}/#/files`);
    await side(page, "Trash").click();
    await page.getByRole("radio", { name: "List layout" }).click();
    await expect(row(page, "Setup checklist (sample)")).toBeVisible();
    await row(page, "My onboarding notes").click();
    await page.getByRole("toolbar").getByRole("button", { name: "Restore" }).click();
    await side(page, "My files").click();
    await expect(row(page, "My onboarding notes")).toBeVisible();
    await expect(row(page, "My onboarding notes").getByText("Sample", { exact: true })).toHaveCount(0);
  } finally {
    await server.stop();
  }
});

test("SET-023: a Drive-only server finishes setup without querying Office samples", async ({ page }) => {
  test.setTimeout(180_000);
  const server = await freshServer(`${CORE},files,drive`);
  const calls: string[] = [];
  page.on("request", request => { if (request.url().includes("/drive.samples.")) calls.push(request.url()); });
  try {
    await page.goto(server.link, { waitUntil: "domcontentloaded" });
    await makeAdministrator(page);
    await expect(page.getByRole("heading", { name: "Workspace starter pack" })).toBeVisible({ timeout: 30_000 });
    const listed = page.waitForResponse(response => response.url().endsWith("/workspace.module.list") && response.ok());
    await page.getByRole("button", { name: "Continue with Clean Slate" }).click();
    await listed;
    await expect(page.getByRole("region", { name: "Samples in My Drive" })).toHaveCount(0);
    await page.getByRole("button", { name: "Open the workspace" }).click();
    await expect(page).toHaveURL(`${server.origin}/#/`);
    expect(calls).toEqual([]);
  } finally {
    await server.stop();
  }
});

test("SUT-12: with reduced motion every step is still and complete; without it, steps turn into one another", async ({ page }) => {
  test.setTimeout(180_000);
  const server = await freshServer();
  try {
    await page.emulateMedia({ reducedMotion: "reduce" });
    await page.goto(server.link, { waitUntil: "domcontentloaded" });
    await expect(page.getByRole("heading", { name: "Choose your workspace layout" })).toBeVisible();
    await makeAdministrator(page);
    const rail = page.getByRole("navigation", { name: "Steps of the set-up" });
    const step = page.locator(".setup-page");
    await rail.getByRole("button", { name: "Workspace starter pack" }).click();
    await expect(step.getByRole("heading", { name: "Workspace starter pack" })).toBeVisible();
    expect(await step.evaluate((element) => element.getAnimations().length)).toBe(0);

    await page.emulateMedia({ reducedMotion: "no-preference" });
    await rail.getByRole("button", { name: "A model that works" }).click();
    await expect(step.getByRole("heading", { name: "A model that works" })).toBeVisible();
    await expect(step).toHaveCSS("animation-name", "setup-turn");
    await expect(step).toHaveCSS("animation-duration", "0.24s");
    await step.evaluate(async (element) => {
      await Promise.all(element.getAnimations().map((animation) => animation.finished));
    });
    await expect(step).toHaveCSS("opacity", "1");
    await expect(step).toHaveCSS("transform", /^(?:none|matrix\(1, 0, 0, 1, 0, 0\))$/);
  } finally {
    await server.stop();
  }
});

test.describe("on a phone", () => {
  test.use({ viewport: { width: 390, height: 844 } });
  test("the administrator's page fits the width, with the steps above it", async ({ page }) => {
    test.setTimeout(180_000);
    const server = await freshServer();
    try {
      await page.goto(server.link, { waitUntil: "domcontentloaded" });
      await expect(page.getByRole("heading", { name: "Choose your workspace layout" })).toBeVisible();
      expect(await page.evaluate(() => document.scrollingElement!.scrollWidth)).toBeLessThanOrEqual(390);
      await chooseInitialLayout(page);
      expect(await page.evaluate(() => document.scrollingElement!.scrollWidth)).toBeLessThanOrEqual(390);
      const rail = await page.getByRole("navigation", { name: "Steps of the set-up" }).boundingBox();
      const heading = await page.getByRole("heading", { name: "The administrator and the organization" }).boundingBox();
      expect(rail!.y).toBeLessThan(heading!.y);
    } finally {
      await server.stop();
    }
  });
});

test("NIT-04: first run explains unavailable capture on LAN HTTP, and asks for no device", async ({ page }) => {
  test.setTimeout(90_000);
  const server = await freshServer(CORE);
  try {
    // Serve the same production page at two test origins. Chromium evaluates the security of each origin.
    await page.route(/^https?:\/\/first-run\.test\//, async (route) => {
      const url = new URL(route.request().url());
      const response = await route.fetch({ url: server.origin + url.pathname + url.search });
      await route.fulfill({ response });
    });
    await page.addInitScript(() => {
      if (navigator.mediaDevices) navigator.mediaDevices.getUserMedia = async () => {
        document.documentElement.dataset.captureRequested = "true";
        throw new Error("Setup must not request a camera or microphone.");
      };
    });
    for (const origin of ["http://first-run.test", "https://first-run.test", server.origin]) {
      await page.goto(origin + "/#/setup");
      await expect(page.getByRole("navigation", { name: "Steps of the set-up" })).toBeVisible();
      const secure = origin !== "http://first-run.test";
      expect(await page.evaluate(() => window.isSecureContext)).toBe(secure);
      const notice = page.getByRole("note").filter({ hasText: "camera and microphone" });
      if (secure) await expect(notice).toHaveCount(0);
      else await expect(notice).toContainText("trusted HTTPS");
      await expect(page.locator("html")).not.toHaveAttribute("data-capture-requested", "true");
    }
  } finally {
    await server.stop();
  }
});

test("setup defers other catalogs, lets a faster language win and retries a failed download (GAT-11)", async ({ page }) => {
  test.setTimeout(90_000);
  const server = await freshServer(CORE);
  const requests: string[] = [];
  page.on("request", request => {
    if (request.url().includes("/assets/")) requests.push(new URL(request.url()).pathname);
  });
  let release!: () => void;
  const delayed = new Promise<void>(resolve => { release = resolve; });
  try {
    await page.route("**/setup-ja-JP-*.json", async route => {
      await delayed;
      await route.continue();
    });
    await page.route("**/setup-fr-FR-*.json", route => route.fulfill({ status: 503 }), { times: 1 });
    await page.goto(server.link);
    const select = page.locator(".setup-language select");
    const next = page.getByTestId("setup-interface-continue");
    const feedback = page.locator(".ow-language-progress");
    await expect(select).toHaveValue("en-US");
    expect(requests.filter(path => path.includes("ja-JP"))).toEqual([]);
    await page.getByTestId("setup-interface-pack-slack").click();
    await select.selectOption("ja-JP");
    await expect(feedback.getByRole("progressbar")).toHaveAccessibleName(/日本語/);
    await expect(feedback.getByRole("status")).toContainText("Loading 日本語");
    await expect(next).toBeDisabled();
    await expect(select).toBeEnabled();
    await expect(page.locator("html")).toHaveAttribute("lang", "en-US");
    await select.selectOption("ar-SA");
    await expect(page.locator("html")).toHaveAttribute("dir", "rtl");
    const finished = page.waitForResponse("**/setup-ja-JP-*.json");
    release();
    await (await finished).finished();
    await expect(next).toBeEnabled();
    await expect(select).toHaveValue("ar-SA");
    await expect(next).toContainText("Slack");
    await select.selectOption("en-US");
    await expect(page.locator("html")).toHaveAttribute("dir", "ltr");
    await select.selectOption("fr-FR");
    await expect(feedback.getByRole("status")).toContainText("Français");
    await expect(select).toHaveValue("en-US");
    await expect(page.getByRole("heading", { name: "Choose your workspace layout" })).toBeVisible();
    expect(await page.evaluate(() => sessionStorage.getItem("ow:setup:language"))).toBe("en-US");
    await feedback.getByRole("button", { name: "Retry" }).click();
    await expect(page.locator("html")).toHaveAttribute("lang", "fr-FR");
    await expect(feedback).toHaveCount(0);
    await expect(next).toContainText("Slack");
    await select.selectOption("ar-SA");
    await expect(page.locator("html")).toHaveAttribute("lang", "ar-SA");
    expect(requests.filter(path => path.includes("ar-SA"))).toHaveLength(1);
    expect(requests.filter(path => path.includes("fr-FR"))).toHaveLength(2);
    expect(requests.some(path => /\/(ja-JP|fr-FR|ar-SA)-.*\.js$/.test(path))).toBe(false);
    expect(await page.evaluate(() => sessionStorage.getItem("ow:setup:language"))).toBe("ar-SA");
  } finally {
    release();
    await server.stop();
  }
});
