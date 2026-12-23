import { expect, test, type APIRequestContext, type Page } from "@playwright/test";
import { STUB_KEY, startModelStub } from "./support/model-stub.mjs";
import { turnOff, turnOnWithDefaults } from "./support/features";
import { synthesizedMicrophone } from "./support/microphone";
import { preferences, resetPreferences, setLanguage } from "./support/localization";
import { openAccountSettings, SERVER, startEmpty } from "./support/workspace";
import { clickOnceWhilePending } from "./support/pending-action";
import { expectContrast } from "./support/contrast";

/*
 * The Workspace Agent at work (WA2). Ask handles work and approvals. Settings owns the preferences
 * and activity log, including undo in a workspace without accounts (WAT-12, WAT-13, AGP-040).
 * scenarios is apps/api/src/agent-work.test.ts and modules/copilot/server/work.test.ts.
 */

let stub: Awaited<ReturnType<typeof startModelStub>>;
let connection: string;
const FEATURES = ["copilot.assistant", "copilot.agentWork"];
const script = (responses: object[]) =>
  fetch(`http://127.0.0.1:${stub.port}/stub/script`, { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify({ model: "gpt-4.1", responses }) });
async function capability(request: APIRequestContext, id: string, input: object = {}) {
  const response = await request.post(`${SERVER}/workspace-api/capabilities/${id}`, { data: input });
  return { status: response.status(), body: await response.json() };
}
const ok = (request: APIRequestContext) => async (id: string, input: object) => {
  const answer = await capability(request, id, input);
  expect(answer.status, `${id}: ${JSON.stringify(answer.body)}`).toBe(200);
  return answer.body;
};
/** Sets the person's own value of one of their agent's rules, or gives it back with `null`. */
async function ownRule(request: APIRequestContext, key: string, value: unknown) {
  const rule = ((await capability(request, "copilot.policy.get")).body as { key: string; own?: unknown; version: number }[]).find((entry) => entry.key === key)!;
  if (value === null && rule.own === undefined) return;
  expect((await capability(request, "copilot.policy.update", { key, value, expectedVersion: rule.version })).status).toBe(200);
}

test.beforeAll(async ({ request }) => {
  stub = await startModelStub();
  const made = await capability(request, "models.connection.create", { preset: "openai-compatible", name: "Agent work stand-in", address: stub.url, key: STUB_KEY });
  expect(made.status).toBe(200);
  connection = made.body.id;
  await capability(request, "models.connection.test", { id: connection });
  expect((await capability(request, "models.default.set", { kind: "chat", model: { connection, model: "gpt-4.1" } })).status).toBe(200);
  expect((await capability(request, "models.default.set", { kind: "fast", model: { connection, model: "gpt-4.1-mini" } })).status).toBe(200);
  // The agent's work is a feature that runs by itself: turned on here, and off again after, so no other test meets it.
  await turnOnWithDefaults(ok(request), FEATURES);
});
test.afterAll(async ({ request }) => {
  await capability(request, "copilot.agent.resume");
  await ownRule(request, "copilot.agentProactive", null);
  await ownRule(request, "copilot.agentAutonomy", null);
  await turnOff(ok(request), ["copilot.agentWork"]);
  await capability(request, "models.connection.remove", { id: connection });
  await stub.close();
});
test.beforeEach(async ({ request }) => {
  await startEmpty({ request });
  await fetch(`http://127.0.0.1:${stub.port}/stub/reset`, { method: "POST" });
  await capability(request, "copilot.agent.resume");
  // What an earlier run left waiting for the person's decision is declined, so that each test sees its own (AP3).
  const left = (await capability(request, "workspace.request.list", { role: "decider" })).body as { id: string }[];
  for (const asked of Array.isArray(left) ? left : []) await capability(request, "workspace.request.decide", { id: asked.id, decision: "decline" });
});

async function agentOf(request: APIRequestContext) {
  return (await capability(request, "copilot.agent.get")).body as { id: string; name: string; label: string };
}
async function checkAgentLauncher(page: Page) {
  await page.goto("/");
  await page.getByLabel("Apps").click();
  const launcher = page.locator(".apps-card");
  await expect(launcher.getByRole("link", { name: "Drive", exact: true })).toBeVisible();
  await expect(launcher.locator('a[href$="#/copilot"], a[href$="#/agent"]')).toHaveCount(0);
  await page.keyboard.press("Escape");
}
const agentPage = (page: Page) => page.getByRole("main", { name: "Task progress" });

test("Workbench hands an editable draft to the secretary without sending it", async ({ page }) => {
  await page.goto("/#/workbench");
  const draft = "Help me prepare for the renewal meeting.";
  await page.getByRole("textbox", { name: "Ask the secretary", exact: true }).fill(draft);
  await page.getByRole("button", { name: "Open draft with the secretary" }).click();
  await expect(page.locator("textarea").filter({ visible: true }).first()).toHaveValue(draft);
});

test("Workbench prepares a weekly report from real links as an editable secretary draft", async ({ page, request }) => {
  const call = ok(request);
  const task = await call("todos.item.create", { title: "Confirm the service credit" });
  await call("todos.item.complete", { item: task.id });
  await page.goto("/#/workbench");
  await page.getByRole("button", { name: "More drafts" }).click();
  await page.getByRole("button", { name: "Draft weekly report" }).click();
  const composer = page.locator("textarea").filter({ visible: true }).first();
  await expect(composer).toHaveValue(/Draft weekly report/);
  expect(await composer.inputValue()).toContain("Confirm the service credit · #/tasks/item/" + task.id);
  expect(await composer.inputValue()).toContain("Tasks completed this period and still complete");
  expect(await composer.inputValue()).not.toContain("Chats I posted in");
});

test("Workbench monthly drafts use final approval dates and separate reopened work", async ({ page, request }) => {
  const call = ok(request);
  const task = await call("todos.item.create", { title: "Confirm the signature" });
  await call("todos.item.complete", { item: task.id });
  await call("todos.item.reopen", { item: task.id });
  const at = Date.now() - 500;
  const old = at - 62 * 86400000;
  const common = { kind: "template", requester: { id: "local-user" }, createdAt: old, updatedAt: at, status: "approved" };
  await page.route("**/capabilities/approvals.request.list", route => route.fulfill({ json: { items: [
    { ...common, id: "new", completedAt: at, title: "Annual discount", link: "/#/approvals/new" },
    { ...common, id: "old", completedAt: old, title: "Previously approved", link: "/#/approvals/old" },
  ] } }));
  await page.goto("/#/workbench");
  await page.getByRole("button", { name: "This month", exact: true }).click();
  await page.getByRole("button", { name: "More drafts" }).click();
  await page.getByRole("button", { name: "Draft monthly report" }).click();
  const composer = page.locator("textarea").filter({ visible: true }).first();
  await expect(composer).toHaveValue(/Annual discount · \/#\/approvals\/new/);
  const draft = await composer.inputValue();
  expect(draft).not.toContain("Previously approved");
  expect(draft.indexOf("Current open items")).toBeGreaterThan(draft.indexOf("Annual discount"));
  expect(draft.indexOf("Confirm the signature")).toBeGreaterThan(draft.indexOf("Current open items"));
});

test("Workbench shows 200+ only when more than 200 requests were approved in this period", async ({ page }) => {
  let hasMore = false;
  const at = Date.now() - 100;
  const items = Array.from({ length: 200 }, (_, i) => ({
    id: String(i), title: "Release " + i, completedAt: at, status: "approved", requester: { id: "local-user" }, link: "/#/approvals/" + i,
  }));
  await page.route("**/capabilities/approvals.request.list", route => {
    const input = route.request().postDataJSON();
    expect(input.completedFrom).toBeLessThanOrEqual(at);
    expect(input.completedBefore).toBeGreaterThan(at);
    return route.fulfill({ json: { items, hasMore } });
  });
  await page.goto("/#/workbench");
  await expect(page.getByText("My approved requests · 200", { exact: true })).toBeVisible();
  hasMore = true;
  await page.getByRole("button", { name: "Refresh", exact: true }).click();
  await expect(page.getByText("My approved requests · 200+", { exact: true })).toBeVisible();
  await page.getByRole("button", { name: "More drafts" }).click();
  await page.getByRole("button", { name: "Draft weekly report" }).click();
  const composer = page.locator("textarea").filter({ visible: true }).first();
  await expect(composer).toHaveValue(/received final approval · 200\+/);
  expect(await composer.inputValue()).not.toContain("192 more records");
});

test("an administrator chooses a calendar interval for the checks employees see on the Agent page", async ({ page, request }, info) => {
  await agentOf(request);
  const key = "copilot.agentWakeSchedule";
  const setting = async () => {
    const result = await capability(request, "admin.setting.list", { scope: "organization" });
    return (result.body as { key: string; own: { version: number; value?: string } }[]).find(row => row.key === key)!.own;
  };
  const original = await setting();
  try {
    await page.goto("/#/admin/copilot");
    await page.getByRole("tab", { name: "Agent actions", exact: true }).click();
    const row = page.getByRole("region", { name: "Scheduled agent checks" });
    await row.getByRole("button", { name: "Change", exact: true }).click();
    await row.getByRole("combobox", { name: "Repeat unit" }).selectOption("WEEKLY");
    await row.getByRole("spinbutton", { name: "Repeat every" }).fill("2");
    await info.attach("organization-recurring-check-controls", { body: await row.screenshot(), contentType: "image/png" });
    await row.getByRole("button", { name: "Save", exact: true }).click();
    await expect(row.getByText("Every 2 weeks", { exact: true })).toBeVisible();
    await page.goto("/#/agent/background");
    await expect(page.getByText("Scheduled checks every 2 weeks", { exact: true })).toBeVisible();
  } finally {
    const saved = await setting();
    if (saved.version !== original.version) expect((await capability(request, "admin.setting.change",
      { key, value: original.value, expectedVersion: saved.version })).status).toBe(200);
  }
});

test("personal checks use the workspace limits and keep the saved interval across languages", async ({ page, request }) => {
  const api = ok(request);
  await agentOf(request);
  const key = "copilot.agentWakeSchedule";
  const schedule = async () => ((await api("admin.setting.list", { scope: "organization" })) as { key: string; own: { version: number; value?: string } }[])
    .find(row => row.key === key)!.own;
  const original = await schedule();
  const before = await api("copilot.wake.get", {});
  try {
    // A one-minute inherited schedule allows five minutes even though the default minimum setting is ten.
    await api("admin.setting.change", { key, value: "FREQ=MINUTELY;INTERVAL=1", expectedVersion: original.version });
    await setLanguage(request, "zh-CN");
    await page.goto("/#/agent/background");
    await expect(page.getByRole("link", { name: "后台运行", exact: true })).toHaveAttribute("aria-current", "page");
    await expect(page.getByRole("combobox", { name: "允许后台运行" })).toHaveCount(1);
    const cadence = page.getByTestId("personal-wake-cadence");
    const field = cadence.getByRole("spinbutton");
    const save = cadence.getByRole("button", { name: "保存" });
    await expect(cadence).toContainText("最短间隔 1 分钟");
    await expect(field).toHaveAttribute("min", "1");
    await expect(field).toHaveAttribute("max", "1440");
    await expect(cadence).not.toContainText("default");
    await expect(save).toBeDisabled();
    await field.fill("0");
    await expect(cadence.getByRole("alert")).toContainText("请输入 1 到 1,440 之间的整数分钟数");
    await expect(save).toBeDisabled();
    await field.fill("5");
    await expect(page.getByTestId("personal-wake-preview")).toBeVisible();
    const inputBox = await field.boundingBox();
    const saveBox = await save.boundingBox();
    expect(saveBox?.height).toBe(inputBox?.height);
    expect(saveBox?.y).toBe(inputBox?.y);
    await clickOnceWhilePending(save, "copilot.wake.set");
    await expect(cadence).toContainText("你的设置");
    const { uiLocale, formatLocale } = (await preferences(request)).preferences;
    await api("localization.preferences.update", { changes: {
      uiLocale: { value: "de-DE", expectedVersion: uiLocale.version },
      formatLocale: { value: "de-DE", expectedVersion: formatLocale.version },
    } });
    await page.reload();
    await expect(field).toHaveValue("5");
    await field.fill("1441");
    await expect(cadence.getByRole("alert")).toContainText("1.440 Minuten");
    await setLanguage(request, "en-US");
    await page.goto("about:blank");
    await page.goto("/#/copilot/tasks");
    await expect(cadence).toHaveCount(0);
    await page.locator(".cp-preferences").click();
    await expect(page.getByRole("dialog")).toHaveCount(0);
    await page.getByRole("link", { name: "Background work", exact: true }).click();
    await expect(page.getByRole("combobox", { name: "Allow background work" })).toBeInViewport();
    await expect(field).toHaveValue("5");
    await page.setViewportSize({ width: 390, height: 844 });
    expect(await cadence.evaluate(node => node.scrollWidth - node.clientWidth)).toBe(0);
    await cadence.getByRole("button", { name: "Use default" }).click();
    await expect(field).toHaveValue("1");
    await page.goBack();
    await page.goBack();
    await expect(page).toHaveURL(/#\/copilot\/tasks$/);
    await expect(cadence).toHaveCount(0);
  } finally {
    const saved = await api("copilot.wake.get", {});
    if (saved.ownMinutes !== before.ownMinutes) {
      await api("copilot.wake.set", { wakeMinutes: before.ownMinutes ?? null, expectedVersion: saved.ownVersion });
    }
    const current = await schedule();
    if (current.version !== original.version) await api("admin.setting.change", { key, value: original.value, expectedVersion: current.version });
    await resetPreferences({ request });
  }
});

test("a monthly AI budget has its own employee-facing notice in English and Chinese", async ({ page, request }) => {
  const api = ok(request);
  const agent = await agentOf(request);
  const key = "models.budget.ownWorkMonthlyLimit";
  const setting = async () => ((await api("admin.setting.list", { scope: "organization" })) as { key: string; own: { version: number; value?: number } }[])
    .find(row => row.key === key)!.own;
  const language = async () => (await api("localization.preferences.get", {})).preferences.uiLocale as { version: number; own?: string };
  const original = await setting();
  const locale = await language();
  const notices = async () => (await api("notifications.notification.list", {})).notifications.map((notice: { title: string }) => notice.title);
  try {
    await api("admin.setting.change", { key, value: 0, expectedVersion: original.version });
    await api("copilot.agent.wake", { task: "Check the monthly report." });
    await expect.poll(async () => (await api("copilot.agent.status", {})).failures.some((failure: { budgetPeriod?: string }) => failure.budgetPeriod === "month")).toBe(true);
    await api("localization.preferences.update", { changes: { uiLocale: { value: "en-US", expectedVersion: locale.version } } });
    await page.goto("/#/agent");
    await expect(page.getByRole("main").getByText(`A monthly AI budget paused ${agent.name}'s work`, { exact: true })).toBeVisible();
    await expect.poll(notices).toContainEqual(expect.stringContaining("A monthly AI budget paused a task."));
    await api("localization.preferences.update", { changes: { uiLocale: { value: "zh-CN", expectedVersion: (await language()).version } } });
    await page.reload();
    const monthly = page.getByRole("main").getByText("的自主工作受到本月 AI 预算限制", { exact: false });
    await expect(monthly).toBeVisible();
    await expect(monthly).toContainText(agent.name);
    await expect.poll(notices).toContainEqual(expect.stringContaining("本月 AI 预算限制"));
  } finally {
    const version = (await language()).version;
    if (locale.own) await api("localization.preferences.update", { changes: { uiLocale: { value: locale.own, expectedVersion: version } } });
    else await api("localization.preferences.reset", { expectedVersions: { uiLocale: version } });
    await api("admin.setting.change", { key, value: original.value, expectedVersion: (await setting()).version });
    await script([{ text: "The monthly report is ready." }]);
    await api("copilot.agent.wake", {});
    await expect.poll(async () => (await api("copilot.agent.status", {})).failures.some((failure: { budgetPeriod?: string }) => failure.budgetPeriod === "month")).toBe(false);
  }
});

test("the launcher omits both agent tiles and settings stay flat even with background work off (WAT-19)", async ({ page, request }) => {
  const agent = await agentOf(request);
  await ownRule(request, "copilot.agentProactive", true);
  await checkAgentLauncher(page);
  await page.locator('button[data-panel="copilot"]').click();
  const panel = page.locator(".cp-panel");
  const shortcut = panel.getByRole("link", { name: "Task progress", exact: true });
  await shortcut.hover();
  await expectContrast(shortcut);
  await expectContrast(shortcut.locator("svg").first(), 3);
  await shortcut.click();
  await expect(page).toHaveURL(/#\/copilot\/tasks$/);
  await expect(panel).toHaveCount(0);
  await expect(agentPage(page)).toBeVisible();

  const main = agentPage(page);
  await expect(main.getByRole("heading", { level: 1, name: agent.name })).toBeVisible();
  await expect(main.getByRole("tab")).toHaveCount(0);
  await expect(main.getByRole("button", { name: "Stop all work" })).toHaveCount(0);
  for (const name of ["Task progress", "Needs approval", "Scheduled tasks"]) {
    await expect(page.getByRole("button", { name })).toBeVisible();
  }
  await openAccountSettings(page, "Permissions & approvals");
  const nav = page.getByRole("navigation", { name: "Account settings" });
  await expect(page.locator(".ma-agent").filter({ hasText: agent.name })).toBeVisible();
  for (const name of ["Agent profile", "Instructions & style", "Memory", "Background work", "Permissions & approvals", "Activity log", "Voice & speech"]) {
    await expect(nav.getByRole("link", { name, exact: true })).toHaveCount(1);
  }
  const entry = nav.getByRole("link", { name: "Agent profile", exact: true });
  await expect(entry.locator(".cp-face")).toHaveAttribute("data-seed", agent.id);
  await entry.click();
  await expect(page.getByRole("form", { name: "Your agent" })).toBeVisible();
  await expect(page.locator(".cp-rule")).toHaveCount(0);
  await nav.getByRole("link", { name: "Memory", exact: true }).click();
  await expect(page.locator('[data-rule="copilot.agentMemory"]')).toBeVisible();
  await ownRule(request, "copilot.agentProactive", false);
  await page.goto("/#/agent");
  await expect(main.getByText("Background work off", { exact: true })).toBeVisible();
  await openAccountSettings(page, "Background work");
  await expect(page.getByRole("combobox", { name: "Allow background work" })).toBeVisible();

  await checkAgentLauncher(page);
  await page.locator('button[data-panel="copilot"]').click();
  await expect(panel).toBeVisible();
  await expect(shortcut).toHaveCount(0);
  await panel.getByRole("button", { name: "Open full page" }).click();
  await expect(page).toHaveURL(/#\/copilot$/);
  await expect(page.locator(".cp-panel")).toHaveCount(0);
  await expect(page).toHaveTitle(`Ask ${agent.name} - Copilot`);
  await expect(page.getByRole("button", { name: "Task progress" })).toBeVisible();
  await expect(page.getByRole("tab", { name: "Scheduled tasks" })).toHaveCount(0);
  const header = page.locator(".ph-logo");
  await expect(header).toHaveAccessibleName(`Ask ${agent.name}`);
  await expect(header.locator(".cp-face")).toHaveAttribute("data-seed", agent.id);
  await ownRule(request, "copilot.agentProactive", null);
});

test("what the agent proposes waits on its page; Ada accepts it there, then undoes an act it made in My agents, which shows it undone (WAT-12, WAT-13)", async ({ page, request }) => {
  await agentOf(request);
  await ownRule(request, "copilot.agentAutonomy", null);
  // Under For me, an event in the calendar may invite people, which speaks for Ada: proposed. A folder in her Drive is hers: done.
  await script([
    { toolCalls: [{ name: "drive_folder_create", arguments: { name: "Acme notes" } }] },
    { toolCalls: [{ name: "calendar_event_create", arguments: { title: "Acme sync", time: { kind: "zoned", start: "2027-06-01T15:00", end: "2027-06-01T15:30", timeZone: "UTC" } } }] },
    { text: "I made a folder and proposed the sync." },
  ]);
  expect((await capability(request, "copilot.agent.wake", { task: "Get the Acme work started: a folder for notes and a calendar event for the sync." })).status).toBe(200);
  await page.goto("/#/copilot/approvals");
  const main = page.getByRole("main", { name: "Needs approval" });
  const proposal = main.locator(".ag-proposal[data-capability='calendar.event.create']");
  await expect(proposal).toBeVisible({ timeout: 15_000 });
  await expect(proposal.locator("strong")).toHaveText("Create a calendar event");
  await expect(proposal).toContainText("Acme sync");

  await page.goto("/#/copilot");
  const tasksButton = page.getByRole("button", { name: "Needs approval" });
  await expect(tasksButton).toContainText("1 waiting");
  await tasksButton.click();
  const overview = main;
  await expect(overview.getByRole("heading", { name: /Requests/ })).toBeVisible();
  await expect(overview.getByText("Acme sync", { exact: true }).first()).toBeVisible();
  await expect(overview.getByRole("meter")).toBeHidden();
  await page.getByRole("button", { name: "Scheduled tasks" }).click();
  await expect(page.getByRole("region", { name: "Scheduled tasks" })).toContainText("Studio");
  await tasksButton.click();
  await expect(overview.locator(".ag-proposal")).toContainText("Acme sync");
  const related = overview.locator(".cp-related-changes");
  await expect(related).toBeVisible();
  const changeId = await related.locator(".cp-pending-card").getAttribute("data-pending-id");
  expect(changeId).toBeTruthy();
  await clickOnceWhilePending(overview.locator(".ag-proposal").getByRole("button", { name: "Approve" }), "copilot.pendingchange.confirm");
  await expect(overview.locator(".ag-proposal")).toHaveCount(0);
  await expect(tasksButton).not.toContainText("waiting");
  const change = page.locator(`[data-pending-id="${changeId}"]`);
  await expect(change).toHaveCount(0);
  const saved = await capability(request, "copilot.pendingchange.list", { statuses: ["confirmed"] });
  expect(saved.body.items).toContainEqual(expect.objectContaining({ id: changeId, status: "confirmed" }));
  await page.goto("/#/copilot/approvals");
  await expect(main.getByRole("heading", { name: "Needs approval" })).toBeVisible();
  await expect(proposal).toHaveCount(0);
  await expect(change).toHaveCount(0);
  await expect(main.locator(`[data-confirmed-undo-id="${changeId}"]`)).toHaveCount(0);
  await openAccountSettings(page, "Activity log");
  await expect(page.getByRole("heading", { name: "Activity log", level: 1 })).toBeVisible();
  const tasks = page.getByRole("list", { name: "Activity log", exact: true });
  const made = tasks.locator(".ma-task").filter({ hasText: "Create Acme notes" }).first();
  await expect(made.locator("summary")).toContainText("did this for you: Create Acme notes");
  await made.locator("summary").click();
  await clickOnceWhilePending(made.getByRole("button", { name: "Undo: Create Acme notes", exact: true }), "identity.activity.undo");
  // Once it is in the trash the page no longer names the folder; the step says it was undone.
  await expect(tasks.locator(".ma-step .ma-chip", { hasText: "Undone" }).first()).toBeVisible();
});

test("an administrator's agent asks once for a plan of administration acts; the request's page lists each act, and one approval runs them (section 13.1 of the agent permissions)", async ({ page, request }) => {
  await agentOf(request);
  const version = async (key: string) => ((await capability(request, "admin.setting.history", { key })).body as { version: number }[])[0]?.version ?? 0;
  const wake = { key: "copilot.agentWakeMinutes", value: 90, expectedVersion: await version("copilot.agentWakeMinutes") };
  await script([
    { toolCalls: [{ name: "ask_for_plan", arguments: { title: "Look less often", acts: [{ tool: "admin.setting.change", input: wake, why: "Fewer wakes for the pilot." }] } }] },
    { text: "Done." },
  ]);
  const started = (await capability(request, "copilot.run.start", { prompt: "Make the agents look less often." })).body as { id: string };
  let asked: { id: string; capability: string } | undefined;
  await expect.poll(async () => {
    asked = ((await capability(request, "copilot.run.read", { id: started.id })).body as { run: { ask?: { id: string; capability: string } } }).run.ask;
    return asked?.capability;
  }, { timeout: 15_000 }).toBe("ask_for_plan");
  // The request's page shows the set as the administrator reviews it, and one button approves it whole.
  await page.goto(`/#/requests/${asked!.id}`);
  const card = page.getByRole("main");
  const own = await agentOf(request);
  await expect(card.locator("header")).toHaveText(own.name);
  await expect(card.locator("header [role='img']")).toHaveAttribute("data-seed", own.id);
  await expect(card.locator("header [role='img']")).toHaveAttribute("data-state", "waiting");
  await expect(card.getByRole("heading", { name: /asks you to approve a plan$/ })).toBeVisible();
  await expect(card.getByRole("heading", { name: "What it will do" })).toBeVisible();
  const act = card.locator("li[data-capability='admin.setting.change']");
  await expect(act).toHaveCount(1);
  for (const text of ["copilot.agentWakeMinutes", "Why: Fewer wakes for the pilot."]) await expect(act).toContainText(text);
  await expect(card).toContainText("Approving lets these acts run once each, in this order, as you. Anything else asks again.");
  await card.getByRole("button", { name: "Allow this act", exact: true }).click();
  await expect(card.getByRole("status")).toHaveText("Approved");
  await expect.poll(async () => ((await capability(request, "copilot.run.read", { id: started.id })).body as { run: { state: string } }).run.state, { timeout: 15_000 }).toBe("done");
  expect(((await capability(request, "admin.setting.history", { key: "copilot.agentWakeMinutes" })).body as { value?: unknown }[])[0]?.value).toBe(90);
});

test("the background work is shown above the conversation while Ada talks to the same agent, and Stop there stops it (WAT-02, WAT-10)", async ({ page, request }) => {
  const agent = await agentOf(request);
  await page.goto("/");
  await page.locator('button[data-panel="copilot"]').click();
  const panel = page.getByRole("complementary", { name: /^Ask / });
  await expect(panel.getByRole("link", { name: "Task progress" })).toBeVisible();
  // Start after the panel loads so a slow first load cannot outlast the background run.
  await script([{ text: "Working through the brief, part by part, slowly.", delayMs: 2000 }]);
  expect((await capability(request, "copilot.agent.wake", { task: "Prepare the Acme brief." })).status).toBe(200);
  const line = panel.getByRole("status").filter({ hasText: `${agent.name} is working on: Prepare the Acme brief.` });
  await expect(line).toBeVisible({ timeout: 15_000 });
  await expect(panel.getByRole("link", { name: "Task progress" })).toHaveCount(0);
  await expect(line.getByRole("link")).toHaveAttribute("href", "#/copilot/tasks");
  await clickOnceWhilePending(line.getByRole("button", { name: "Stop all work" }), "copilot.agent.stop");
  await expect(line).toHaveCount(0, { timeout: 5_000 });
  await page.goto("/#/agent");
  await expect(agentPage(page).getByText("Stopped", { exact: true })).toBeVisible();
  await clickOnceWhilePending(agentPage(page).getByRole("button", { name: "Resume background tasks" }), "copilot.agent.resume");
  await expect(agentPage(page).getByRole("button", { name: "Check now" })).toBeEnabled();
  await expect(agentPage(page).getByRole("button", { name: "Stop all work" })).toHaveCount(0);
});

test("Chinese action names reach the urgent card, detail panel and notification list", async ({ page, request }) => {
  const api = ok(request);
  const prefs = await api("notifications.attention.preferences.get", {});
  let ids: string[] = [];
  try {
    await setLanguage(request, "zh-CN");
    await api("notifications.attention.preferences.update", { allowP0OutsideHours: true });
    const notice = await api("notifications.attention.create", {
      kind: "admin.incident.open", title: "copilot.skill.list", body: "report.v2.pdf", level: "P0", decision: true,
      facts: { kind: "request", capability: "copilot.skill.list", summaryLines: ["Action: workspace.request.list"] },
    });
    ids = notice.ids;
    await page.goto("/?pack=slack#/flows/mine");
    const card = page.getByTestId("attention-card");
    await expect(card).toContainText("列出技能");
    await expect(card).toContainText("列出工作区请求");
    await expect(card).toContainText("report.v2.pdf");
    await expect(card.getByTestId("attention-card-primary")).toHaveCount(0);
    await expect(card).not.toContainText("确认后不可撤销");
    await card.getByTestId("attention-card-details").click();
    const details = page.getByTestId("attention-detail-panel");
    await expect(details.getByRole("heading", { name: "列出技能" })).toBeVisible();
    await expect(details).toContainText("列出工作区请求");
    await expect(details).not.toContainText("copilot.skill.list");
    await expect(details).not.toContainText("确认后此操作不可撤销");
    await page.goto("/#/notifications");
    await expect(page.locator(".nt-list")).toContainText("列出技能");
    await expect(page.locator(".nt-list")).toContainText("report.v2.pdf");
  } finally {
    if (ids.length) await api("notifications.notification.remove", { ids });
    await api("notifications.attention.preferences.update", { allowP0OutsideHours: prefs.allowP0OutsideHours });
    await resetPreferences({ request });
  }
});

for (const review of [false, true]) {
  test(`an attention card confirms ${review ? "only after review in the panel" : "directly without opening details"}`, async ({ page, request }) => {
    const api = ok(request);
    const prefs = await api("notifications.attention.preferences.get", {});
    let ids: string[] = [];
    try {
      await setLanguage(request, "zh-CN");
      await api("notifications.attention.preferences.update", { allowP0OutsideHours: true });
      const notice = await api("notifications.attention.create", {
        kind: "admin.incident.open", title: "维护通知", body: "请确认已收到本周维护安排。", level: "P0", decision: true,
        requiresDetailReview: review,
        effect: { canUndo: false, undoNote: "Cannot be undone once confirmed." },
        actions: [{ id: "confirm", label: "Confirm", capability: "notifications.attention.act", primary: true, fingerprint: "test" }],
      });
      ids = notice.ids;
      await page.goto("/?pack=slack#/flows/mine");
      const card = page.getByTestId("attention-card");
      await expect(card).toContainText("维护通知");
      const primary = card.getByTestId("attention-card-primary");
      if (review) {
        await expect(primary).toHaveCount(0);
        await expect(card).toContainText("确认前请先打开详情核对");
        await card.getByTestId("attention-card-details").click();
        const panel = page.getByTestId("attention-detail-panel");
        await expect(panel).toContainText("确认后不可撤销");
        await expect(panel).not.toContainText("Cannot be undone");
        await panel.getByTestId("attention-detail-action-confirm").click();
      } else {
        await expect(primary).toHaveText("确认");
        await expect(card).not.toContainText("确认前请先打开详情核对");
        await primary.click();
      }
      await expect.poll(async () => (await api("notifications.attention.get", { id: ids[0] })).item)
        .toMatchObject({ state: "decided", decidedVia: review ? "panel" : "card" });
    } finally {
      if (ids.length) await api("notifications.notification.remove", { ids });
      await api("notifications.attention.preferences.update", { allowP0OutsideHours: prefs.allowP0OutsideHours });
      await resetPreferences({ request });
    }
  });
}

test("a notification stays visible without covering the agent's composer or inline approval", async ({ page, request }, info) => {
  const api = ok(request);
  const prefs = await api("notifications.attention.preferences.get", {});
  const rule = (await api("copilot.policy.get", {})).find((entry: { key: string }) => entry.key === "copilot.agentWriteActions");
  let notificationIds: string[] = [];
  try {
    await ownRule(request, rule.key, "ask");
    await api("notifications.attention.preferences.update", { allowP0OutsideHours: true });
    const notice = await api("notifications.attention.create", { kind: "admin.incident.open", title: "Delivery incident", level: "P0", levelReason: "Delivery is blocked", decision: false });
    notificationIds = notice.ids;
    await script([{ toolCalls: [{ name: "drive_folder_create", arguments: { name: "Delivery notes" } }] }, { text: "The folder is ready." }]);
    await page.setViewportSize({ width: 390, height: 844 });
    await page.goto("/#/chat/agent");
    const field = page.locator(".cp-agent-thread textarea");
    const card = page.getByTestId("attention-card");
    await expect(card).toContainText("Delivery incident");
    await expect(card).toContainText("Urgent");
    await expect(card.getByRole("button", { name: "Stop suggesting this kind" })).toBeVisible();
    const later = card.getByRole("button", { name: "Later", exact: true });
    await later.click();
    await expect(card.getByRole("button", { name: "Tomorrow" })).toBeVisible();
    await page.keyboard.press("Escape");
    await expect(card.getByRole("button", { name: "Tomorrow" })).toBeHidden();
    expect(await card.evaluate(node => node.scrollWidth <= node.clientWidth)).toBe(true);
    await expect(page.locator(".ow-app-notices").getByTestId("attention-card")).toBeVisible();
    const send = page.locator(".cp-agent-thread .cp-send");
    await field.fill("Create a folder for delivery notes.");
    await send.click();
    const ask = page.getByRole("alertdialog");
    await expect(ask).toBeVisible();
    await expect(ask.locator(".cp-ask-what")).toHaveText("Create a folder · Delivery notes");
    const command = ask.getByText("drive.folder.create", { exact: true });
    await expect(command).toBeHidden();
    const technical = ask.getByText("Technical details", { exact: true });
    await technical.click();
    await expect(command).toBeVisible();
    await technical.click();
    await expect(card).toContainText("Delivery incident");
    await expect(card).toHaveAttribute("data-inline", "");
    const allow = ask.getByRole("button", { name: "Allow", exact: true });
    await expect(allow).toHaveCSS("color", "rgb(255, 255, 255)");
    await allow.click({ trial: true });
    await page.setViewportSize({ width: 1440, height: 900 });
    await expect(card).toHaveCSS("position", "fixed");
    await expect.poll(async () => {
      const notice = await card.boundingBox();
      const actions = await ask.locator(".cp-ask-actions").boundingBox();
      return !!notice && !!actions && notice.y + notice.height <= actions.y;
    }).toBe(true);
    await info.attach("notification-above-agent-approval", { body: await page.screenshot(), contentType: "image/png" });
    await allow.click();
    // A returning agent can have older folder actions in its conversation.
    const turn = (prompt: string) => page.locator(".cp-turn").filter({ has: page.getByText(prompt, { exact: true }) }).last();
    const folder = turn("Create a folder for delivery notes.");
    await expect(folder.getByText("The folder is ready.", { exact: true })).toBeVisible();
    const folderStep = folder.locator('.cp-step[data-capability="drive.folder.create"]');
    await expect(folderStep.locator("summary")).toHaveText("Create a folder");
    await expect(folderStep.locator("code")).toBeHidden();
    await expect(card).toHaveCSS("position", "fixed");
    // A shared drive uses the same capability as a regular folder, but grants different access.
    await script([{ toolCalls: [{ name: "drive_folder_create", arguments: { name: "Delivery team", project: true } }] }, { text: "Cancelled." }]);
    await field.fill("Create a shared drive called Delivery team.");
    await send.click();
    await expect(ask.locator(".cp-ask-what")).toHaveText("Create a shared drive · Delivery team");
    await expect(turn("Create a shared drive called Delivery team.").locator('.cp-step[data-capability="drive.folder.create"] summary')).toHaveText("Create a shared drive");
    await ask.getByRole("button", { name: "Don't allow", exact: true }).click();
    await expect(ask).toBeHidden();

    await page.goto("/#/copilot");
    await expect(card).toBeVisible();
    const main = page.locator(".cp-main");
    await main.locator("textarea").fill("Prepare a follow-up");
    await main.locator(".cp-send").click({ trial: true });
    await expect(card).toBeVisible();
  } finally {
    if (notificationIds.length) await api("notifications.notification.remove", { ids: notificationIds });
    await ownRule(request, rule.key, rule.own ?? null);
    await api("notifications.attention.preferences.update", { allowP0OutsideHours: prefs.allowP0OutsideHours });
  }
});

test("a person receives private agent messages and continues the same Chat conversation without a message server", async ({ page, request }) => {
  const api = ok(request);
  const setChatProvider = async (value: "auto" | "none") => {
    const items = await api("admin.setting.list", { scope: "organization" }) as { key: string; own?: { version: number } }[];
    const version = items.find((entry) => entry.key === "chat.provider")?.own?.version ?? 0;
    await api("admin.setting.change", { key: "chat.provider", value, expectedVersion: version });
  };
  await setChatProvider("none");
  try {
    expect((await api("chat.status.get", {})).configured).toBe(false);
    const agent = await agentOf(request);
    await ownRule(request, "copilot.agentAutonomy", null);
    await script([
      { toolCalls: [{ name: "calendar_event_create", arguments: { title: "Intake review", time: { kind: "zoned", start: "2027-06-01T15:00", end: "2027-06-01T15:30", timeZone: "UTC" } } }] },
      { text: "I proposed an intake review." },
    ]);
    await api("copilot.agent.wake", { task: "Propose an intake review on the calendar." });

    await page.goto("/#/chat");
    const entry = page.getByRole("link", { name: agent.name, exact: true });
    await expect(entry.locator(".cp-face")).toHaveAttribute("data-seed", agent.id);
    await entry.click();
    const thread = page.getByRole("region", { name: agent.name, exact: true });
    await expect(thread.getByRole("heading", { name: agent.name, exact: true })).toBeVisible();
    await expect(thread.getByRole("img", { name: agent.label }).locator("canvas")).toBeVisible();
    await expect(thread.getByRole("link", { name: "Open the request" }).first()).toBeVisible({ timeout: 15_000 });
    await script([
      { toolCalls: [{ name: "drive_folder_create", arguments: { name: "Invoice intake" } }] },
      { text: "I created the Invoice intake folder." },
    ]);
    const ask = thread.getByRole("textbox", { name: /^Ask / });
    await ask.fill("Make a folder for Invoice intake.");
    await ask.press("Enter");
    await expect(thread.getByText("I created the Invoice intake folder.", { exact: true })).toBeVisible();
    const matches = (await api("drive.file.list", {})).filter((file: { name: string; kind: string }) => file.name === "Invoice intake" && file.kind === "folder");
    expect(matches).toHaveLength(1);

    const session = (await api("copilot.agent.conversation.get", {})).session;
    await page.reload();
    await expect(thread.getByText("I created the Invoice intake folder.", { exact: true })).toBeVisible();
    await script([{ text: "The folder is called Invoice intake." }]);
    await ask.fill("What did you call it?");
    await ask.press("Enter");
    await expect(thread.getByText("The folder is called Invoice intake.", { exact: true })).toBeVisible();
    const kept = await api("copilot.session.read", { id: session });
    expect(kept.turns.slice(-2).map((turn: { prompt: string; context?: { resources: unknown[] } }) => [turn.prompt, turn.context?.resources ?? []]))
      .toEqual([["Make a folder for Invoice intake.", []], ["What did you call it?", []]]);

    await page.goto("/#/drive");
    // Chat's bell stays visible until Drive is ready. Its popover closes when Chat unmounts.
    await expect(page.getByRole("searchbox", { name: "Search in Drive" })).toBeVisible();
    await script([{ text: "The intake review is ready." }]);
    await api("copilot.agent.wake", { task: "Review the intake plan and tell me when you finish." });
    await page.getByRole("button", { name: /^Notifications/ }).click();
    const message = page.getByRole("link", { name: /Your agent has finished work for you/ }).first();
    await expect(message).toHaveAttribute("href", "/#/chat/agent", { timeout: 15_000 });
    await message.click();
    await expect(page).toHaveURL(/#\/chat\/agent$/);
    await expect(thread.getByText("The folder is called Invoice intake.", { exact: true })).toBeVisible();
    await expect(thread.getByRole("article", { name: "Message from your agent" }).filter({ hasText: "Your agent has finished work for you." }).first()).toBeVisible();
  } finally {
    await setChatProvider("auto");
  }
});

test("a sent agent voice note can be replayed after reload and followed up in text", async ({ page, request, baseURL }, info) => {
  const api = ok(request);
  await api("models.default.set", { kind: "transcription", model: { connection, model: "whisper-1" } });
  await turnOnWithDefaults(api, ["copilot.dictation"]);
  try {
    await synthesizedMicrophone(page, new URL(baseURL!).origin);
    await page.goto("/#/chat/agent");
    const thread = page.getByRole("region", { name: (await agentOf(request)).name, exact: true });
    const session = (await api("copilot.agent.conversation.get", {})).session;
    const recording = thread.locator(".ch-rec");
    const started = await api("copilot.session.read", { id: session });
    await recording.getByRole("button", { name: "Record a voice message" }).click();
    await expect(recording.locator(".ch-rec-time")).toHaveText(/^0:0[1-9]$/, { timeout: 15_000 });
    await recording.getByRole("button", { name: "Stop and listen" }).click();
    await expect(recording).toHaveAttribute("data-phase", "recorded");
    expect((await api("copilot.session.read", { id: session })).turns.length).toBe(started.turns.length);
    await script([{ text: "I heard your meeting note." }]);
    const sent = await Promise.all([
      page.waitForResponse(response => response.url().endsWith("/capabilities/copilot.agent.voice.send")),
      recording.getByRole("button", { name: "Send voice message" }).click(),
    ]);
    expect(sent[0].ok()).toBe(true);
    const { id, prompt } = await sent[0].json() as { id: string; prompt: string };
    const turn = thread.locator(`[data-run="${id}"]`);
    await expect(turn.locator(".cp-prompt")).toHaveText(prompt);
    await expect(turn.getByText("I heard your meeting note.", { exact: true })).toBeVisible();
    await page.reload();
    await expect(turn.locator(".cp-prompt")).toHaveText(prompt);
    const [replayed] = await Promise.all([
      page.waitForResponse(response => response.url().endsWith("/capabilities/copilot.agent.voice.get")),
      turn.getByRole("button", { name: "Play original voice message" }).click(),
    ]);
    expect(replayed.ok()).toBe(true);
    const note = await replayed.json();
    const player = turn.locator("audio");
    await expect(player).toBeVisible();
    await expect.poll(() => player.evaluate((audio: HTMLMediaElement) => audio.currentTime)).toBeGreaterThan(0);
    expect(note.mediaType).toBe("audio/wav");
    expect(Buffer.from(note.audio, "base64").subarray(0, 4).toString()).toBe("RIFF");

    await script([{ text: "Your follow-up is in the same conversation." }]);
    const ask = thread.getByRole("textbox", { name: /^Ask / });
    await ask.fill("Continue from my voice note.");
    await ask.press("Enter");
    await expect(thread.getByText("Your follow-up is in the same conversation.", { exact: true })).toBeVisible();
    const kept = await api("copilot.session.read", { id: session });
    expect(kept.turns.slice(-2).map((value: { input?: string; voiceMessage?: boolean }) => [value.input ?? "text", Boolean(value.voiceMessage)]))
      .toEqual([["voice", true], ["text", false]]);

    await info.attach("private-agent-voice-and-text", { body: await page.screenshot(), contentType: "image/png" });
    await thread.getByRole("button", { name: "Delete conversation history" }).click();
    const dialog = page.getByRole("dialog", { name: "Delete conversation history" });
    await dialog.getByRole("button", { name: "Delete forever" }).click();
    await expect(dialog).toHaveCount(0);
    await expect(thread.locator("[data-run]")).toHaveCount(0);
    expect((await capability(request, "copilot.agent.voice.get", { run: id })).status).toBe(404);
    await script([{ text: "This is your new conversation." }]);
    await ask.fill("Start a fresh conversation.");
    await ask.press("Enter");
    await expect(thread.getByText("This is your new conversation.", { exact: true })).toBeVisible();
    await page.reload();
    await expect(thread.locator("[data-run]")).toHaveCount(1);
    await expect(thread.getByText("Start a fresh conversation.", { exact: true })).toBeVisible();
  } finally {
    await turnOff(api, ["copilot.dictation"]);
  }
});
