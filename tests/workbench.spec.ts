import { expect, test } from "@playwright/test";
import { instant } from "../platform/intl/src/time";
import { expectContrast } from "./support/contrast";
import { preferences, resetPreferences, setLanguage } from "./support/localization";
import { SERVER, madeSheet, offerMailbox, openProduct, startEmpty, tool } from "./support/workspace";

test.beforeEach(startEmpty);

test("workbench and project counts and date ranges follow the format region independently of the UI language", async ({ page, request }) => {
  const { preferences: initial } = await preferences(request);
  const project = await tool(request, "projects_project_create", { title: "International customer support renewal and contract review" });
  const task = await tool(request, "todos_item_create", { title: "Check contract terms" });
  await tool(request, "todos_item_complete", { item: task.id });
  await tool(request, "projects_project_bind", {
    projectId: project.id, resource: { workspace: project.workspaceId, type: "todos.item", id: task.id }, bindingRole: "supporting",
  });
  try {
    const saved = await request.post(SERVER + "/workspace-api/capabilities/localization.preferences.update", { data: { changes: {
      uiLocale: { value: "zh-CN", expectedVersion: initial.uiLocale.version },
      formatLocale: { value: "en-US-u-nu-arab", expectedVersion: initial.formatLocale.version },
      timeZone: { value: "America/Los_Angeles", expectedVersion: initial.timeZone.version },
    } } });
    expect(saved.ok()).toBeTruthy();
    await page.goto("/#/workbench");
    await expect(page.locator("html")).toHaveAttribute("lang", "zh-CN");
    const search = page.getByRole("searchbox", { name: "搜索工作区内容" });
    await search.fill("renewal");
    const sources = page.getByRole("group", { name: "按应用筛选" });
    await sources.getByRole("button", { name: "更多", exact: true }).click();
    for (const name of ["项目", "组织制度", "外部记录"]) {
      await expect(page.getByRole("menuitem", { name, exact: true })).toBeVisible();
    }
    await page.keyboard.press("Escape");
    await search.clear();
    const metric = page.getByRole("region", { name: "个人工作概览" }).getByRole("button", { name: /完成任务/ });
    await expect(metric.locator("strong")).toHaveText(/^[\u0661-\u0669][\u0660-\u0669]*$/);
    await expect(page.locator(".wb-tone-tasks.wb-metric")).toContainText(/待办 [\u0660-\u0669]+ · 逾期 [\u0660-\u0669]+/);
    const today = page.locator('.wb-week [aria-current="date"] span');
    await expect(today).toHaveText(/^[\u0660-\u0669]{1,2}$/);
    expect((await today.boundingBox())!.height).toBe((await today.boundingBox())!.width);
    await metric.click();
    const details = page.getByRole("dialog", { name: "完成任务" });
    await expect(details.getByRole("tab", { name: /已完成/, selected: true })).toContainText(/[\u0661-\u0669]/);
    await expect(details.getByRole("link", { name: "查看全部任务" })).toHaveAttribute("href", "#/calendar/tasks");
    await page.keyboard.press("Escape");
    const ranges = page.getByRole("combobox", { name: "更多时间范围" });
    await ranges.selectOption("thirty");
    await expect(page.locator(".wb-feed-info > small")).toHaveText(/^[A-Za-z]+ [\u0660-\u0669]+, [\u0660-\u0669]{4} – .* · [\u0660-\u0669]+ 条记录$/);
    await ranges.selectOption("custom");
    await expect(page.getByLabel("开始日期", { exact: true })).toHaveValue(/^\d{4}-\d{2}-\d{2}$/);
    await page.getByRole("main").getByRole("button", { name: "应用", exact: true }).click();
    await expect(page.locator(".wb-dates > button")).toContainText(/[\u0660-\u0669]{4} – /);
    await page.setViewportSize({ width: 390, height: 844 });
    expect(await page.locator(".wb-main").evaluate(node => node.scrollWidth - node.clientWidth)).toBeLessThanOrEqual(1);
    await page.goto("/#/projects/p/" + project.id);
    const distribution = page.getByRole("region", { name: "任务状态分布" });
    await expect(distribution.getByRole("button", { name: /已完成/ })).toContainText("\u0661");
    await expect(distribution).toContainText("未完成 \u0660 项");
    expect(await page.locator(".po-summary").evaluate(node => node.scrollWidth - node.clientWidth)).toBeLessThanOrEqual(1);
    const missing = await page.evaluate(() =>
      (globalThis as unknown as { openWorkspaceMessages: { missing(locale: string): { id: string }[] } }).openWorkspaceMessages.missing("zh-CN"));
    expect(missing.filter(({ id }) => /^(workbench|projects)\./.test(id))).toEqual([]);
  } finally {
    await resetPreferences({ request });
  }
});

test("Japanese metric details keep a task title intact when switching from history to open tasks", async ({ page, request }) => {
  const title = "Microsoft 365 / OpenAI API";
  await tool(request, "todos_item_create", { title });
  try {
    await setLanguage(request, "ja-JP");
    // Completion history can outlive the task that produced it.
    await page.route("**/capabilities/workbench.activity.list", route => route.fulfill({ json: {
      facts: [], partial: [], retentionDays: 90,
    } }));
    await page.goto("/#/workbench");
    await page.getByRole("region", { name: "個人の概要" }).getByRole("button", { name: /完了したタスク/ }).click();
    const panel = page.getByRole("dialog");
    await expect(panel.getByText("この期間に完了したタスクはありません")).toBeVisible();
    await expect(panel).toContainText("タスクを再度開いても完了履歴は残ります。");
    await panel.getByRole("tab", { name: /未完了/ }).click();
    await expect(panel).toContainText("期限切れや期限のないタスクも含まれます。");
    await expect(panel.getByText(title, { exact: true })).toBeVisible();
    await expect(panel.getByRole("link", { name: "タスクを開く" })).toHaveAttribute("href", "#/calendar/tasks");
  } finally {
    await resetPreferences({ request });
  }
});

test("agenda day numbers follow the same calendar as their accessible dates", async ({ page, request }) => {
  const { preferences: { formatLocale } } = await preferences(request);
  try {
    const saved = await request.post(SERVER + "/workspace-api/capabilities/localization.preferences.update", { data: {
      changes: { formatLocale: { value: "en-US-u-ca-islamic", expectedVersion: formatLocale.version } },
    } });
    expect(saved.ok()).toBeTruthy();
    await page.goto("/#/workbench");
    const days = page.locator(".wb-week button");
    await expect(days).toHaveCount(7);
    for (const day of await days.all()) {
      const date = await day.getAttribute("aria-label");
      const number = date?.match(/ (\d{1,2}), /)?.[1];
      expect(number, date ?? "").toBeTruthy();
      await expect(day.locator("span")).toHaveText(number!);
    }
  } finally {
    await resetPreferences({ request });
  }
});

test("a busy agenda and project list can be explored beyond the first screen", async ({ page }) => {
  const now = Date.now();
  await page.route("**/capabilities/projects.project.list", route => route.fulfill({ json: {
    goals: Array.from({ length: 13 }, (_, i) => ({
      id: "project-" + i, title: "Workstream " + i, participants: [], bindings: [], updatedAt: instant(now - i),
    })),
  } }));
  await page.route("**/capabilities/calendar.event.list", route => {
    const { from } = route.request().postDataJSON();
    const occurrences = Array.from({ length: 13 }, (_, i) => ({
      calendar: "schedule", event: "session-" + i, title: "Session " + i, recurrenceId: "single", invited: true,
      start: instant(Date.parse(from) + (i + 1) * 3600000), end: instant(Date.parse(from) + (i + 1) * 3600000 + 60000),
      time: { kind: "instant" },
    }));
    return route.fulfill({ json: { occurrences } });
  });
  await page.route("**/capabilities/calendar.event.get", route => route.fulfill({ json: { attendees: [] } }));
  await page.goto("/#/workbench");
  for (const [name, title] of [["Next 7 days", "Session 12"], ["My active projects", "Workstream 12"]]) {
    const section = page.getByRole("region", { name });
    await section.getByRole("button", { name: "Show more" }).click();
    const last = section.getByRole("link", { name: new RegExp(title) });
    await last.scrollIntoViewIfNeeded();
    await expect(last).toBeInViewport();
    await expect(section.getByRole("button", { name: "Show more" })).toHaveCount(0);
  }
});

test("Slack keeps task dates and empty states readable on light and dark navigation palettes", async ({ page }) => {
  await page.route("**/capabilities/todos.item.list", route => route.fulfill({ json: { items: [] } }));
  await page.goto("/?pack=slack#/workbench");
  const card = page.getByRole("region", { name: "Task status" });
  await expect(card.getByRole("button", { name: "Add a task with a due date" })).toBeVisible();
  for (const theme of ["light", "dark"]) {
    for (const palette of ["emerald", "slate", "plum"]) {
      const ink = await card.evaluate((element, { theme, palette }) => {
        const root = document.documentElement;
        root.dataset.theme = theme;
        root.dataset.palette = palette;
        return getComputedStyle(element).color;
      }, { theme, palette });
      await expect(card.locator("small")).toHaveCSS("color", ink);
      await expect(card.locator("p")).toHaveCSS("color", ink);
    }
  }
});

test("an empty task history explains the count and leads to real work in both packs", async ({ page, request }) => {
  const file = await tool(request, "office_document_create", { kind: "doc", name: "Review goals", text: "Plan" });
  await page.route("**/capabilities/workbench.activity.list", route => route.fulfill({ json: {
    facts: [{ source: "drive", id: file.id, at: Date.now() - 1000, action: "created" }], partial: [], retentionDays: 90,
  } }));
  await page.route("**/capabilities/todos.item.list", route => route.fulfill({ json: { items: [] } }));
  await page.route("**/capabilities/calendar.event.list", route => route.fulfill({ json: { occurrences: [] } }));
  for (const pack of ["google", "slack"]) {
    await page.goto("/?pack=" + pack + "#/workbench");
    await page.getByRole("combobox", { name: "More date ranges" }).selectOption("seven");
    const stats = page.getByRole("region", { name: "Personal overview" });
    await expect(stats.getByRole("button", { name: /File activity/ })).toContainText("1");
    const agenda = page.getByRole("region", { name: "Next 7 days" });
    await expect(agenda.locator('[aria-current="date"]')).toHaveCount(1);
    await expect(agenda.getByRole("status")).toContainText("Nothing scheduled");
    await stats.getByRole("button", { name: /Tasks completed/ }).click();
    const panel = page.getByRole("dialog");
    await expect(panel.getByText("No tasks completed in this period")).toBeVisible();
    await expect(panel.getByRole("group", { name: "Activity by day" })).toHaveCount(0);
    const completed = panel.getByRole("tab", { name: /Completed/ });
    const add = panel.getByRole("button", { name: "Add task" });
    for (const width of [1440, 390]) {
      await page.setViewportSize({ width, height: 844 });
      expect((await panel.boundingBox())!.width).toBeCloseTo(Math.min(510, width));
      expect(await panel.evaluate(element => element.scrollWidth - element.clientWidth)).toBeLessThanOrEqual(1);
      for (const theme of ["light", "dark"]) {
        await page.evaluate(theme => { document.documentElement.dataset.theme = theme; }, theme);
        await completed.hover();
        await expectContrast(completed.locator("strong"));
        await add.hover();
        await expectContrast(add);
      }
    }
    await add.click();
    await expect(panel).toHaveCount(0);
    await expect(page.getByRole("textbox", { name: "Task title" })).toBeFocused();
    await page.setViewportSize({ width: 1440, height: 900 });
  }
});

test("the panel returns to an existing task draft without replacing its title or date", async ({ page }) => {
  await page.route("**/capabilities/todos.item.list", route => route.fulfill({ json: { items: [] } }));
  await page.goto("/#/workbench");
  await page.getByRole("button", { name: "Add a task with a due date" }).click();
  const title = page.getByRole("textbox", { name: "Task title" });
  const due = page.getByLabel("Due date");
  await title.fill("Prepare an agenda");
  await due.fill("2031-04-08");
  await page.getByRole("button", { name: /Tasks completed/ }).click();
  await page.getByRole("dialog").getByRole("button", { name: "Add task" }).click();
  await expect(title).toBeFocused();
  await expect(title).toHaveValue("Prepare an agenda");
  await expect(due).toHaveValue("2031-04-08");
});

test("task details switch between completion history and live tasks without changing the board", async ({ page, request }) => {
  const title = "Review open questions " + Date.now();
  const task = await tool(request, "todos_item_create", { title, due: "2001-01-01" });
  await page.route("**/capabilities/todos.item.list", async route => {
    const response = await route.fetch();
    const result = await response.json();
    await route.fulfill({ response, json: { ...result, items: result.items.filter((item: { id: string }) => item.id === task.id) } });
  });
  await page.route("**/capabilities/workbench.activity.list", route => route.fulfill({ json: { facts: [], partial: [], retentionDays: 90 } }));
  await page.goto("/#/workbench");
  const stats = page.getByRole("region", { name: "Personal overview" });
  const entry = stats.getByRole("button", { name: /Tasks completed/ });
  await entry.click();
  const panel = page.getByRole("dialog");
  const link = panel.getByRole("link", { name: new RegExp(title) });
  await expect(link).toHaveAttribute("href", "#/tasks/item/" + task.id);
  await panel.getByRole("tab", { name: /Open/ }).click();
  await expect(panel.getByText("Current status")).toBeVisible();
  await panel.getByRole("tab", { name: /Open/ }).press("ArrowRight");
  await expect(panel.getByRole("tab", { name: /Overdue/ })).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(panel.getByRole("tab", { name: /Overdue/, selected: true })).toBeVisible();
  await expect(link).toContainText("Overdue");
  await page.keyboard.press("Escape");
  await expect(entry).toBeFocused();
  await stats.getByRole("button", { name: /overdue/ }).click();
  await expect(panel.getByRole("tab", { name: /Overdue/, selected: true })).toBeVisible();
  await link.click();
  await expect(page).toHaveURL(/#\/tasks\/item\//);
});

test("the inspector distinguishes missing history from an empty result and retries in place", async ({ page }) => {
  await page.route("**/capabilities/workbench.activity.list", route => route.fulfill({ status: 503, json: {} }));
  await page.goto("/#/workbench");
  await page.getByRole("region", { name: "Personal overview" }).getByRole("button", { name: /Tasks completed/ }).click();
  const panel = page.getByRole("dialog");
  await expect(panel.getByRole("status")).toContainText("Couldn’t load");
  await expect(panel.getByRole("tab")).toHaveCount(0);
  await page.route("**/capabilities/workbench.activity.list", route => route.fulfill({ json: { facts: [], partial: [], retentionDays: 90 } }));
  await panel.getByRole("button", { name: "Refresh", exact: true }).click();
  await expect(panel.getByRole("tab", { name: /Completed/ })).toContainText("0");
  await expect(panel.getByText("No tasks completed in this period")).toBeVisible();
});

test("a due task moves between status lists while completion history survives reopening", async ({ page, request }) => {
  const name = "Due for review " + Date.now();
  // Resetting Drive does not discard tasks left by other scenarios in this workspace.
  await page.route("**/capabilities/todos.item.list", async route => {
    const response = await route.fetch();
    const result = await response.json();
    await route.fulfill({ response, json: { ...result, items: result.items.filter((task: { title: string }) => task.title === name) } });
  });
  await page.goto("/#/workbench");
  await page.getByRole("button", { name: "Today", exact: true }).click();
  const distribution = page.getByRole("region", { name: "Task status" });
  const pending = page.getByRole("region", { name: "Needs attention" });
  await distribution.getByRole("button", { name: "Add a task with a due date" }).click();
  await pending.getByRole("textbox", { name: "Task title" }).fill(name);
  await expect(pending.getByLabel("Due date")).toHaveValue(/^\d{4}-\d{2}-\d{2}$/);
  await pending.getByRole("button", { name: "Add", exact: true }).click();
  const link = pending.getByRole("link", { name: new RegExp(name) });
  await expect(link).toBeVisible();
  const id = (await link.getAttribute("href"))!.split("/").at(-1);
  const refresh = page.getByRole("button", { name: "Refresh", exact: true });
  const done = distribution.getByRole("button", { name: /Done/ });
  const open = distribution.getByRole("button", { name: /Pending/ });
  await expect(open).toContainText("1");
  await expect(done).toBeDisabled();
  await tool(request, "todos_item_complete", { item: id });
  await refresh.click();
  await done.click();
  await expect(link).toBeVisible();
  await expect(open).toBeDisabled();
  await tool(request, "todos_item_reopen", { item: id });
  await refresh.click();
  await open.click();
  await expect(link).toBeVisible();
  await expect(done).toBeDisabled();
  await expect(page.getByRole("region", { name: "Work history" }).getByText(name)).toBeVisible();
  await page.getByRole("region", { name: "Personal overview" }).getByRole("button", { name: /Tasks completed/ }).click();
  await expect(page.getByRole("dialog").getByRole("link", { name: new RegExp(name) })).toContainText("Open again");
  await page.keyboard.press("Escape");
  await page.route("**/capabilities/todos.item.list", route => route.fulfill({ status: 503, json: {} }));
  await refresh.click();
  await expect(distribution.getByRole("status")).toContainText("Couldn’t load");
  await expect(distribution.getByRole("button")).toHaveCount(0);
});

test("approval highlights use final approval time, show overflow only on confirmation and drill into the original", async ({ page, request }) => {
  const { ownerId } = await tool(request, "projects_project_create", { title: "Approval review" });
  let hasMore = false;
  await page.route("**/capabilities/approvals.request.list", async route => {
    const { view, state, completedFrom, completedBefore, limit } = route.request().postDataJSON();
    expect({ view, state, limit }).toEqual({ view: "sent", state: "approved", limit: 200 });
    const items = Array.from({ length: limit }, (_, i) => ({
      id: "request-" + i, title: "Approved budget " + i, link: "#/approvals/request-" + i,
      requester: { id: ownerId }, status: "approved", completedAt: completedBefore - 1, createdAt: completedFrom - 86400000,
    }));
    await route.fulfill({ json: { items, hasMore } });
  });
  await page.goto("/#/workbench");
  const counter = page.getByRole("button", { name: /My requests approved/ });
  await expect(counter).toHaveAccessibleName("My requests approved · 200");
  await counter.click();
  await expect(page.getByRole("link", { name: /Approved budget 199/ })).toHaveAttribute("href", "#/approvals/request-199");
  await page.keyboard.press("Escape");
  hasMore = true;
  await page.getByRole("button", { name: "Refresh", exact: true }).click();
  await expect(counter).toHaveAccessibleName("My requests approved · 200+");
});

for (const pack of ["google", "slack"]) {
  test(`${pack} Workbench searches workspace content beyond the loaded titles and the selected period`, async ({ page, request }) => {
    const word = "Harbor" + Date.now();
    const document = await tool(request, "office_document_create", { kind: "doc", name: "Project notes", text: word + " milestones" });
    const named = await tool(request, "office_document_create", { kind: "doc", name: word + " budget", text: "Estimates" });
    const trash = await tool(request, "drive_folder_create", { name: word + " archive" });
    await tool(request, "drive_folder_create", { name: word + " obsolete", folder: trash.id });
    await tool(request, "drive_file_trash", { id: trash.id });
    const event = await tool(request, "calendar_event_create", {
      title: word + " kickoff", time: { kind: "instant", start: "2031-01-07T09:00:00.000Z", end: "2031-01-07T10:00:00.000Z" },
    });
    await expect.poll(async () => {
      const { passages } = await tool(request, "knowledge_search", { query: word, ranking: "keyword" });
      return passages.map((passage: { resource: { id: string } }) => passage.resource.id);
    }, { timeout: 15_000 }).toEqual(expect.arrayContaining([document.id, event.id, named.id]));
    await page.goto(`/?pack=${pack}#/workbench`);
    await page.getByRole("button", { name: "Today", exact: true }).click();
    const search = page.getByRole("searchbox", { name: "Search workspace content" });
    await search.fill(word);
    const results = page.getByRole("region", { name: "Search workspace content" });
    await expect(results.getByText(word + " milestones")).toBeVisible();
    await expect(results.getByText(word + " kickoff")).toBeVisible();
    const notes = results.getByRole("link", { name: "Project notes" });
    await expect(notes).toHaveAttribute("href", new RegExp("/file/" + document.id));
    const names = results.getByRole("region", { name: "Matching names" });
    await expect(results.getByRole("link", { name: word + " budget" })).toHaveCount(1);
    await expect(names).toHaveCount(0);
    await expect(results.getByRole("link", { name: /archive|obsolete/ })).toHaveCount(0);
    const sources = results.getByRole("group", { name: "Filter by app" });
    await sources.getByRole("button", { name: "More", exact: true }).click();
    for (const name of ["Projects", "Policies", "External records"]) {
      await expect(page.getByRole("menuitem", { name, exact: true })).toBeVisible();
    }
    await page.keyboard.press("Escape");
    await page.setViewportSize({ width: 390, height: 844 });
    await expect(search).toBeInViewport({ ratio: 1 });
    expect(await results.evaluate(element => element.scrollWidth - element.clientWidth)).toBeLessThanOrEqual(1);
    await sources.getByRole("button", { name: "Calendar" }).click();
    await expect(results.getByText(word + " kickoff")).toBeVisible();
    await expect(notes).toHaveCount(0);
    await expect(names).toHaveCount(0);
    await sources.getByRole("button", { name: "Drive" }).click();
    await expect(notes).toBeVisible();
    await results.getByRole("button", { name: "Advanced search" }).click();
    const field = results.getByRole("combobox", { name: "Content field" });
    await field.selectOption("formula");
    await expect(results.getByText("No readable sources matched your search.")).toBeVisible();
    await field.selectOption("body");
    await expect(notes).toBeVisible();
    const person = results.getByRole("textbox", { name: "Person or email" });
    await person.fill("nobody@example.test");
    await expect(results.getByText("No readable sources matched your search.")).toBeVisible();
    await results.getByRole("button", { name: "Clear filters" }).click();
    await expect(notes).toBeVisible();
    // The final visibility check can empty a page while the catalog and later pages still have matches.
    const nextPage = await tool(request, "knowledge_search", { query: word + " budget", ranking: "keyword" });
    await page.route("**/capabilities/knowledge.search", route => route.fulfill({
      json: route.request().postDataJSON().cursor === "next" ? nextPage : { passages: [], nextCursor: "next" },
    }), { times: 2 });
    await search.fill(word + " budget");
    await expect(names.getByRole("link", { name: word + " budget" })).toHaveAttribute("href", "#/file/" + named.id);
    await expect(results.getByText("No readable sources matched your search.")).toHaveCount(0);
    const more = results.getByRole("button", { name: "More sources" });
    await expect(more).toBeVisible();
    await page.route("**/capabilities/knowledge.search", route => route.abort(), { times: 1 });
    await more.click();
    await results.getByRole("button", { name: "Retry" }).click();
    await expect(names).toHaveCount(0);
    await expect(results.getByRole("link", { name: word + " budget" })).toHaveCount(1);
    await expect(more).toHaveCount(0);
    await search.fill(word + "missing");
    await search.press("Enter");
    await expect(results.getByText("No readable sources matched your search.")).toBeVisible();
    await page.getByRole("button", { name: "Clear search", exact: true }).click();
    await expect(results).toHaveCount(0);
    await expect(page.getByRole("button", { name: "Today", exact: true })).toHaveAttribute("aria-pressed", "true");
  });
}

test("Workbench retains local title search without Knowledge and isolates a failed section", async ({ page, request }) => {
  await page.route("**/capabilities?availability=*knowledge.search*", route => route.fulfill({ json: [] }));
  const run = Date.now();
  const projectTitle = "Renewal portfolio " + run;
  const taskTitle = "Check renewal terms " + run;
  const project = await tool(request, "projects_project_create", { title: projectTitle });
  const task = await tool(request, "todos_item_create", { title: taskTitle, due: "2001-01-01" });
  await openProduct(page, "Workbench");
  await expect(page.getByRole("heading", { name: "My work", level: 1 })).toBeVisible();
  const taskLink = page.getByRole("link", { name: new RegExp(taskTitle) });
  await expect(taskLink).toHaveAttribute("href", "#/tasks/item/" + task.id);
  const projectLink = page.getByRole("link", { name: new RegExp(projectTitle) });
  await expect(projectLink).toHaveAttribute("href", "#/projects/p/" + project.id);
  await expect(page.getByRole("textbox", { name: "Ask the secretary" })).toHaveCount(0);
  const filter = page.getByRole("combobox", { name: "Filter work" });
  await filter.selectOption("approvals");
  await expect(taskLink).toHaveCount(0);
  await filter.selectOption("all");
  await expect(taskLink).toBeVisible();
  const inbox = page.getByRole("region", { name: "Recent communication" });
  await expect(inbox.getByRole("button", { name: "Email", exact: true })).toHaveCount(0);
  await page.getByRole("button", { name: "Mail", exact: true }).click();
  await expect(page.getByRole("button", { name: "Mail", exact: true })).toHaveAttribute("aria-pressed", "true");
  const search = page.getByRole("searchbox", { name: "Search this workbench" });
  await search.fill("portfolio");
  await expect(page.getByRole("heading", { name: "Workbench results" })).toBeVisible();
  await expect(taskLink).toHaveCount(0);
  await expect(projectLink).toBeVisible();
  await search.clear();
  await expect(taskLink).toBeVisible();
  const calendar = page.getByRole("region", { name: "Next 7 days" });
  await expect(calendar.getByRole("progressbar", { includeHidden: true })).toHaveCount(0);
  await expect(calendar.getByText(/Couldn’t load/)).toHaveCount(0);
  await page.route("**/capabilities/calendar.event.list", route => route.fulfill({ status: 503, json: {} }));
  await page.getByRole("button", { name: "Refresh", exact: true }).click();
  await expect(calendar.getByRole("status")).toHaveText("Couldn’t load this section. Refresh to try again.");
  await expect(taskLink).toBeVisible();
  await page.unroute("**/capabilities/calendar.event.list");
  await page.getByRole("button", { name: "Refresh", exact: true }).click();
  await expect(calendar.getByText(/Couldn’t load/)).toHaveCount(0);
  await projectLink.click();
  await expect(page.getByTestId("goal-dashboard-title")).toHaveText(projectTitle);
});

test("personal activity drills into a date, a category and a project without changing upcoming work", async ({ page, request }) => {
  const now = Date.now();
  const projectTitle = "Support renewal " + now;
  const taskTitle = "Reconcile service credits " + now;
  const past = "Earlier pricing review " + now;
  const future = "Next handoff " + now;
  const project = await tool(request, "projects_project_create", { title: projectTitle });
  const completed = await tool(request, "todos_item_create", { title: taskTitle });
  await tool(request, "todos_item_complete", { item: completed.id });
  await tool(request, "projects_project_bind", {
    projectId: project.id, resource: { workspace: project.workspaceId, type: "todos.item", id: completed.id },
    bindingRole: "supporting",
  });
  const day = 86400000;
  for (const [title, start] of [[past, now - 14 * day], ["Follow-up", now - 3 * day], [future, now + day]] as const) {
    await tool(request, "calendar_event_create", {
      title, location: "West studio", time: { kind: "instant", start: instant(start), end: instant(start + 1800000) },
    });
  }
  await page.goto("/#/workbench");
  const feed = page.getByRole("region", { name: "Work history" });
  const stats = page.getByRole("region", { name: "Personal overview" });
  const panel = page.getByRole("dialog", { name: "Scheduled events" });
  const bars = panel.getByRole("group", { name: "Activity by day" }).getByRole("button");
  const next = page.getByRole("region", { name: "Next 7 days" }).getByText(future);
  await expect(next).toBeVisible();
  await expect(stats).toBeInViewport({ ratio: 1 });
  expect((await stats.boundingBox())!.y).toBeLessThan((await next.boundingBox())!.y);
  await expect(page.getByRole("button", { name: "This week", exact: true })).toHaveAttribute("aria-pressed", "true");
  await page.getByRole("combobox", { name: "More date ranges" }).selectOption("thirty");
  const eventButton = stats.getByRole("button", { name: /Scheduled events/ });
  const before = (await stats.boundingBox())!.y;
  await eventButton.click();
  await expect(panel).toBeInViewport();
  await expect(bars).toHaveCount(30);
  await expect(bars.first()).toHaveCSS("border-top-width", "0px");
  expect((await bars.last().boundingBox())!.x - (await bars.first().boundingBox())!.x).toBeGreaterThan(400);
  await expect(bars.nth(15)).toHaveAccessibleName(/ · [1-9]/);
  await bars.nth(15).click();
  await expect(panel.getByRole("link", { name: new RegExp(past) })).toHaveAttribute("href", /#\/calendar\?.*event=/);
  await expect(panel.getByRole("link", { name: new RegExp(past) })).toContainText(/\d+:\d+.*–.*\d+:\d+.*West studio/);
  await expect(panel.getByText(future)).toHaveCount(0);
  await page.keyboard.press("Escape");
  await expect(panel).toHaveCount(0);
  await expect(eventButton).toBeFocused();
  expect((await stats.boundingBox())!.y).toBeCloseTo(before);
  await stats.getByRole("group", { name: "Scheduled events" }).getByRole("button").nth(15).click();
  await expect(bars.nth(15)).toHaveAttribute("aria-pressed", "true");
  await expect(panel.getByRole("link", { name: new RegExp(past) })).toBeVisible();
  await expect(panel.getByText("Follow-up", { exact: true })).toHaveCount(0);
  await page.keyboard.press("Escape");
  await stats.getByRole("button", { name: /ahead in 7 days/ }).click();
  await expect(page.getByRole("dialog").getByText(future)).toBeVisible();
  await expect(page.getByRole("dialog").getByRole("link", { name: new RegExp(future) })).toContainText(/\d+:\d+.*–.*\d+:\d+.*West studio/);
  await page.getByRole("dialog").getByRole("button", { name: "Close" }).click();
  await page.getByRole("button", { name: "Today", exact: true }).click();
  await expect(feed.getByRole("group", { name: "Activity by day" })).toHaveCount(0);
  await expect(feed.getByText(past)).toHaveCount(0);
  await stats.getByRole("button", { name: /Tasks completed/ }).click();
  const details = page.getByRole("dialog", { name: "Tasks completed" });
  await expect(details.getByRole("link", { name: new RegExp(taskTitle) })).toHaveAttribute("href", "#/tasks/item/" + completed.id);
  await expect(details.getByRole("link", { name: new RegExp(taskTitle) })).toContainText(projectTitle);
  await details.getByRole("button", { name: "Close" }).click();
  const task = feed.getByRole("link", { name: new RegExp(taskTitle) });
  await page.getByRole("article").filter({ hasText: projectTitle }).getByRole("button").click();
  await expect(task).toBeVisible();
  await feed.getByRole("button", { name: /Clear filter/ }).click();
  await feed.getByRole("button", { name: new RegExp(projectTitle) }).click();
  await expect(task).toBeVisible();
  await expect(next).toBeVisible();
  await page.setViewportSize({ width: 390, height: 844 });
  await expect(stats.getByRole("button", { name: /Tasks completed/ })).toBeVisible();
  expect(await feed.evaluate(node => node.scrollWidth - node.clientWidth)).toBeLessThanOrEqual(1);
});

test("approval actions keep the full list after clearing a day and split reviews from submissions", async ({ page }) => {
  const actions = ["submitted", "returned", "decided", "submitted", "decided", "submitted"];
  let empty = false;
  await page.route("**/capabilities/workbench.activity.list", route => {
    const { to } = route.request().postDataJSON();
    const facts = actions.map((action, i) => ({
      source: "approvals", action, id: "request-" + i, title: "Purchase " + i, at: to - i - 1,
    }));
    return route.fulfill({ json: { facts: empty ? [] : facts, partial: [], retentionDays: 90 } });
  });
  await page.goto("/#/workbench");
  await page.getByRole("combobox", { name: "More date ranges" }).selectOption("seven");
  const stats = page.getByRole("region", { name: "Personal overview" });
  const entry = stats.getByRole("button", { name: /Approval actions/ });
  await entry.click();
  const panel = page.getByRole("dialog");
  const rows = panel.getByRole("link", { name: /Purchase/ });
  await expect(rows).toHaveCount(6);
  const chart = panel.getByRole("group", { name: "Activity by day" });
  await chart.getByRole("button").first().click();
  await expect(rows).toHaveCount(0);
  await panel.getByRole("button", { name: "All dates" }).click();
  await expect(rows).toHaveCount(6);
  await panel.getByRole("tab", { name: /Submitted/ }).click();
  await expect(rows).toHaveCount(3);
  await expect(rows.first()).toHaveAttribute("href", "#/approvals/request-0");
  await page.keyboard.press("Escape");
  await stats.getByRole("button", { name: "3 reviewed" }).click();
  await expect(panel.getByRole("tab", { name: /Reviewed/, selected: true })).toBeVisible();
  await expect(rows).toHaveCount(3);
  await expect(rows.first()).toHaveAttribute("href", "#/approvals/request-1");
  await page.keyboard.press("Escape");
  empty = true;
  await page.getByRole("button", { name: "Refresh", exact: true }).click();
  await expect(entry).toContainText("0");
  await entry.click();
  await expect(panel.getByText("No approval actions in this period")).toBeVisible();
  await expect(chart).toHaveCount(0);
  await expect(panel.getByRole("link", { name: "Open Approvals" })).toHaveAttribute("href", "#/approvals");
});

test("unread conversations remain reachable when I did not post during the period", async ({ page }) => {
  await page.route("**/capabilities/workbench.activity.list", route => route.fulfill({ json: { facts: [], partial: [], retentionDays: 90 } }));
  await page.route("**/capabilities/chat.conversation.list", route => route.fulfill({ json: [
    { id: "reviews", name: "Design reviews", lastActivityAt: Date.now(), unread: 3, mentions: 2, threadUnread: 0 },
    { id: "studio", name: "Studio", lastActivityAt: Date.now(), unread: 1, mentions: 0, threadUnread: 0 },
  ] }));
  await page.goto("/#/workbench");
  await page.getByRole("region", { name: "Personal overview" }).getByRole("button", { name: /Chats I posted in/ }).click();
  const panel = page.getByRole("dialog");
  await expect(panel.getByRole("link", { name: /Studio/ })).toBeVisible();
  await panel.getByRole("tab", { name: /Mentions/ }).click();
  await expect(panel.getByRole("link", { name: /Studio/ })).toHaveCount(0);
  await expect(panel.getByRole("link", { name: /Design reviews/ })).toContainText("2 mentions");
});

test("an inspector can retry a failed source while the other source stays visible", async ({ page }) => {
  await offerMailbox(page);
  let failed = true;
  await page.route("**/capabilities/mail.message.search", route => {
    const { mailbox, folder, before } = route.request().postDataJSON();
    if (failed && folder === "sent") return route.fulfill({ status: 503, json: {} });
    const messages = [{ id: folder, subject: folder === "sent" ? "Sent notes" : "Inbox notes",
      from: "team@example.test", to: [mailbox], unread: false, receivedAt: before - 1 }];
    return route.fulfill({ json: { mailbox, messages, total: 1 } });
  });
  await page.route("**/capabilities/calendar.event.list", route => {
    const { from, to } = route.request().postDataJSON();
    if (Date.parse(to) > Date.now() + 86400000) return route.fulfill({ status: 503, json: {} });
    return route.fulfill({ json: { occurrences: [{
      calendar: "team", event: "review", title: "Planning call", invited: true, recurrenceId: "single",
      time: { kind: "instant" }, start: from, end: to,
    }] } });
  });
  await page.goto("/#/workbench");
  const stats = page.getByRole("region", { name: "Personal overview" });
  const panel = page.getByRole("dialog");
  const retry = panel.getByRole("button", { name: "Refresh" });
  await stats.getByRole("button", { name: /Mail in and out/ }).click();
  await expect(panel.getByText("Inbox notes")).toBeVisible();
  await expect(retry).toBeEnabled();
  failed = false;
  await retry.click();
  await expect(panel.getByText("Sent notes")).toBeVisible();
  await expect(panel.getByText("Inbox notes")).toBeVisible();
  await expect(retry).toHaveCount(0);
  await page.keyboard.press("Escape");
  await stats.getByRole("button", { name: /Scheduled events/ }).click();
  await expect(panel.getByText("Planning call")).toBeVisible();
  await expect(panel.getByRole("status")).toContainText("Couldn’t load events");
  await page.unroute("**/capabilities/calendar.event.list");
  await retry.click();
  await expect(panel.getByRole("tab", { name: /Next 7 days/ })).toBeVisible();
  await expect(retry).toHaveCount(0);
});

test("the communication summary prioritizes unread personal mail and counts beyond the first page", async ({ page }) => {
  const address = "member@example.test";
  const now = Date.now();
  const boxes = [
    { address: "team@example.test", kind: "shared", rights: { read: true } },
    { address, kind: "personal", rights: { read: true } },
  ];
  await page.route("**/capabilities/mail.mailbox.list", route => route.fulfill({ json: { mailboxes: boxes } }));
  await page.route("**/capabilities/mail.message.search", route => {
    const { mailbox, folder, position, limit } = route.request().postDataJSON();
    expect(mailbox).toBe(address);
    const messages = folder === "sent" ? [] : Array.from({ length: 65 }, (_, index) => ({
      id: "note-" + index, from: "team@example.test", to: [address], subject: "Budget update " + index,
      receivedAt: now - index, unread: index === 10, preview: "Keep this body out of the dashboard",
    }));
    return route.fulfill({ json: { mailbox, messages: messages.slice(position, position + limit), total: messages.length } });
  });
  await page.goto("/#/workbench");
  const summary = page.getByRole("region", { name: "Recent communication" });
  const mailFilter = summary.getByRole("button", { name: "Email", exact: true });
  await mailFilter.click();
  await expect(mailFilter).toHaveAttribute("aria-pressed", "true");
  const first = summary.getByRole("link", { name: /Budget update/ }).first();
  await expect(first).toContainText("Budget update 10");
  await expect(first).toHaveAttribute("href", "#/mail/member%40example.test/all/note-10");
  const mail = page.getByRole("button", { name: /Mail in and out/ });
  await expect(mail).toContainText("65");
  await mail.click();
  const history = page.getByRole("dialog", { name: "Mail in and out" });
  await expect(history.getByText(/65 records/)).toBeVisible();
  await expect(history.getByRole("link").first()).toContainText("Budget update 0");
  await history.getByRole("tab", { name: /Sent/ }).click();
  await expect(page.getByRole("dialog").getByText("No matching activity in this period.")).toBeVisible();
  await expect(page.getByRole("dialog").getByRole("group", { name: "Activity by day" })).toHaveCount(0);
  await expect(page.getByText(/Keep this body/)).toHaveCount(0);
});

test("personal activity filters real Drive files by kind and keeps the original links", async ({ page, request }) => {
  const { book } = await madeSheet(request);
  await tool(request, "office_document_create", { kind: "doc", name: "Quote notes", text: "Review" });
  await page.goto("/#/workbench");
  await page.getByRole("region", { name: "Personal overview" }).getByRole("button", { name: /File activity/ }).click();
  const feed = page.getByRole("dialog", { name: "File activity" });
  const sheet = feed.getByRole("button", { name: /Spreadsheet/ });
  await expect(feed.getByText("Quote notes")).toBeVisible();
  await sheet.click();
  await expect(feed.getByText("Quote notes")).toHaveCount(0);
  const file = feed.getByRole("link", { name: /Budget/ });
  expect(await file.getAttribute("href")).toContain(book.id);
  await sheet.click();
  await expect(feed.getByText("Quote notes")).toBeVisible();
});

test("Workbench history retains a completion after reopening and agrees over HTTP and MCP", async ({ request }) => {
  const from = Date.now() - 100;
  const task = await tool(request, "todos_item_create", { title: "Check the renewal" });
  await tool(request, "todos_item_complete", { item: task.id });
  await tool(request, "todos_item_reopen", { item: task.id });
  const input = { sources: ["tasks"], from, to: Date.now() + 1 };
  const response = await request.post(SERVER + "/workspace-api/capabilities/workbench.activity.list", { data: input });
  expect(response.ok()).toBe(true);
  const result = await response.json();
  expect(result.partial).toEqual([]);
  expect(result.facts).toEqual([expect.objectContaining({ action: "completed", id: task.id })]);
  expect(await tool(request, "workbench_activity_list", input)).toEqual(result);
  const invalid = await request.post(SERVER + "/workspace-api/capabilities/workbench.activity.list", { data: { ...input, actorId: "another" } });
  expect(invalid.ok()).toBe(false);
});

test("Workbench follows the organization's activity window independently of subscription replay", async ({ page, request }) => {
  const key = "workspace.events.storageDays";
  const settings = async () => {
    const response = await request.post(SERVER + "/workspace-api/capabilities/admin.setting.list", { data: { scope: "organization" } });
    expect(response.ok()).toBe(true);
    const rows = await response.json() as { key: string; own: { version: number; value?: string } }[];
    return rows.find(row => row.key === key)!.own;
  };
  const change = async (value?: string) => {
    const data = { key, value, expectedVersion: (await settings()).version };
    return request.post(SERVER + "/workspace-api/capabilities/admin.setting.change", { data });
  };
  const original = await settings();
  const input = { from: Date.now() - 45 * 86400000, to: Date.now(), sources: ["tasks"] };
  const read = () => tool(request, "workbench_activity_list", input);
  const ranges = page.getByRole("combobox", { name: "More date ranges" });
  const refresh = page.getByRole("button", { name: "Refresh", exact: true });
  try {
    await page.goto("/#/admin/workspace");
    await page.getByRole("tab", { name: "Operations", exact: true }).click();
    const setting = (name: string) => page.locator(".ad-setting").filter({ has: page.getByRole("heading", { name, exact: true }) });
    const row = setting("Work activity retention");
    await expect(row.locator(".ad-value")).toHaveText("90 days");
    expect((await read()).retentionDays).toBe(90);
    await row.getByRole("button", { name: "Change", exact: true }).click();
    await row.getByRole("combobox").selectOption("30");
    await row.getByRole("button", { name: "Save", exact: true }).click();
    await expect(row.locator(".ad-value")).toHaveText("30 days");
    await expect(setting("Days events can be read back").locator(".ad-value")).toHaveText("7");
    expect(await read()).toMatchObject({ retentionDays: 30, partial: ["tasks"] });
    expect((await change("31")).ok()).toBe(false);
    await page.goto("/#/workbench");
    await expect(refresh).toBeEnabled();
    await expect(ranges.getByRole("option", { name: "Last 90 days" })).toHaveCount(0);
    await ranges.selectOption("custom");
    const from = page.getByLabel("From", { exact: true });
    await expect(from).toHaveAttribute("min", /^\d{4}-\d{2}-\d{2}$/);
    await from.fill("2001-01-01");
    const apply = page.getByRole("button", { name: "Apply", exact: true });
    await expect(apply).toBeDisabled();
    await from.fill((await from.getAttribute("min"))!);
    await apply.click();
    await expect(refresh).toBeEnabled();
    expect((await change("365")).ok()).toBe(true);
    const title = "Verify annual results " + Date.now();
    const task = await tool(request, "todos_item_create", { title });
    await tool(request, "todos_item_complete", { item: task.id });
    await refresh.click();
    await expect(ranges.getByRole("option", { name: "Last 365 days" })).toHaveCount(1);
    await ranges.selectOption("year");
    await expect(refresh).toBeEnabled();
    await expect(ranges).toHaveValue("year");
    const months = page.getByRole("group", { name: "Activity by month" }).getByRole("button");
    await expect(months.last()).toBeVisible();
    expect(await months.count()).toBeLessThanOrEqual(13);
    await months.last().click();
    await expect(page.getByRole("region", { name: "Work history" }).getByText(title)).toBeVisible();
    expect((await read()).retentionDays).toBe(365);
    expect((await change("90")).ok()).toBe(true);
    await refresh.click();
    await expect(page.getByRole("button", { name: "This week", exact: true })).toHaveAttribute("aria-pressed", "true");
    await expect(ranges.getByRole("option", { name: "Last 365 days" })).toHaveCount(0);
    await expect(ranges.getByRole("option", { name: "Last 90 days" })).toHaveCount(1);
  } finally {
    if ((await settings()).version !== original.version) expect((await change(original.value)).ok()).toBe(true);
  }
});

test("Workbench offers creation in the section it belongs to", async ({ page }) => {
  // The shared test workspace retains projects between scenarios. Exercise an empty membership first.
  await page.route("**/capabilities/projects.project.list", route => route.fulfill({ json: { goals: [] } }));
  await page.goto("/#/workbench");
  await expect(page.getByRole("link", { name: /Browse projects/ })).toHaveAttribute("href", "#/projects");
  await expect(page.getByRole("link", { name: /Open Drive/ })).toHaveAttribute("href", "#/files");
  await page.unroute("**/capabilities/projects.project.list");
  const pending = page.getByRole("region", { name: "Needs attention" });
  await pending.getByRole("button", { name: "Add task" }).click();
  const title = "Renewal follow-up " + Date.now();
  await pending.getByRole("textbox", { name: "Task title" }).fill(title);
  await pending.getByRole("button", { name: "Add", exact: true }).click();
  await expect(pending.getByRole("link", { name: new RegExp(title) })).toBeVisible();
  for (const [section, name, menu] of [
    ["My active projects", "New project"],
    ["Recent communication", "Start chat", "New conversation"],
    ["Next 7 days", "Schedule meeting", "Schedule an event"],
    ["My groups", "New group"],
    ["In progress", "New flow"],
  ]) {
    await expect(page.getByRole("button", { name: "Refresh", exact: true })).toBeEnabled();
    const area = page.getByRole("region", { name: section });
    if (menu) await area.getByRole("button", { name: menu, exact: true }).click();
    await (menu ? page : area).getByRole("link", { name, exact: true }).click();
    await expect(page.getByRole("dialog").first(), name).toBeVisible();
    await page.goto("/#/workbench");
  }
  await page.getByRole("region", { name: "Recent files" }).getByRole("button", { name: "New file" }).click();
  await expect(page.getByRole("button", { name: "New spreadsheet", exact: true })).toBeVisible();
  await page.getByRole("button", { name: "New document", exact: true }).click();
  await expect(page).toHaveURL(/#\/file\//);
});
