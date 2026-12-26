import { expect, test } from "@playwright/test";
import { addDays, calendarDays } from "../platform/intl/src/time";
import { SERVER, startEmpty, tool } from "./support/workspace";

test.beforeEach(startEmpty);

test("an old link to the statistics opens the desk", async ({ page }) => {
  await page.goto("/#/workbench?view=statistics");
  await expect(page.getByRole("heading", { name: "My work", level: 1 })).toBeVisible();
  await expect(page.getByRole("link", { name: "Statistics" })).toHaveCount(0);
});

for (const pack of ["google", "slack"]) {
  test(`${pack} Workbench searches workspace content beyond the names it knows and returns to the desk`, async ({ page, request }) => {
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
    await expect(page.getByRole("heading", { name: "My work", level: 1 })).toBeVisible();
  });
}

test("Workbench finds work by name without Knowledge, also when one app does not answer", async ({ page, request }) => {
  await page.route("**/capabilities?availability=*knowledge.search*", route => route.fulfill({ json: [] }));
  const word = "Renewal" + Date.now();
  const project = await tool(request, "projects_project_create", { title: word + " portfolio" });
  const task = await tool(request, "todos_item_create", { title: "Check terms of " + word });
  const file = await tool(request, "office_document_create", { kind: "doc", name: word + " notes" });
  await page.route("**/capabilities/calendar.event.list", route => route.fulfill({ status: 503, json: {} }));
  // Nothing is read for the search before somebody searches.
  const asked: string[] = [];
  page.on("request", sent => { if (/projects\.project\.list/.test(sent.url())) asked.push(sent.url()); });
  await page.goto("/#/workbench");
  await expect(page.getByRole("heading", { name: "My work", level: 1 })).toBeVisible();
  const search = page.getByRole("searchbox", { name: "Search this workbench" });
  await expect(search).toBeVisible();
  const before = asked.length;
  await search.fill(word.toLowerCase());
  // The page of the shared search, without its filters.
  const results = page.getByRole("region", { name: "Search results" });
  await expect(results.getByRole("heading", { name: "Matching names" })).toBeVisible();
  const links = results.getByRole("listitem");
  await expect(links).toHaveCount(3);
  expect(asked.length).toBeGreaterThan(before);
  // The tasks come first and the files last, whichever app answers first.
  for (const [index, kind, href] of [[0, "Tasks", "#/tasks/item/" + task.id], [1, "Projects", "#/projects/p/" + project.id], [2, "Document", "#/file/" + file.id]] as const) {
    await expect(links.nth(index).getByRole("link")).toHaveAttribute("href", href);
    await expect(links.nth(index)).toContainText(kind);
  }
  await search.fill(word + "missing");
  await expect(results.getByText("No readable sources matched your search.")).toBeVisible();
  await search.clear();
  await expect(page.getByRole("heading", { name: "My work", level: 1 })).toBeVisible();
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
  expect(result.facts).toEqual([expect.objectContaining({ action: "completed", id: task.id, reopened: true })]);
  expect(await tool(request, "workbench_activity_list", input)).toEqual(result);
  const invalid = await request.post(SERVER + "/workspace-api/capabilities/workbench.activity.list", { data: { ...input, actorId: "another" } });
  expect(invalid.ok()).toBe(false);
});

test("a summary of a person's own work names what is finished and agrees over HTTP and MCP", async ({ request }) => {
  const stamp = Date.now();
  const done = await tool(request, "todos_item_create", { title: "Sign the lease " + stamp });
  await tool(request, "todos_item_complete", { item: done.id });
  const open = await tool(request, "todos_item_create", { title: "Read the contract " + stamp });
  await tool(request, "todos_item_complete", { item: open.id });
  await tool(request, "todos_item_reopen", { item: open.id });
  const file = await tool(request, "office_document_create", { kind: "doc", name: "Lease notes " + stamp });
  // The dates are the ones of the caller's time zone, which the answer names.
  const call = async (data: object) => {
    const response = await request.post(SERVER + "/workspace-api/capabilities/workbench.activity.summary", { data });
    return { ok: response.ok(), body: await response.json() };
  };
  const { body: { timeZone } } = await call({ start: "2026-01-01", end: "2026-01-02" });
  const { today } = calendarDays(timeZone);
  const input = { start: today, end: addDays(today, 1) };
  const { ok, body } = await call(input);
  expect(ok).toBe(true);
  expect([body.firstDay, body.lastDay]).toEqual([today, today]);
  const kind = (source: string, action: string) => body.work.find((entry: { source: string; action: string }) => entry.source === source && entry.action === action);
  expect(kind("tasks", "completed").latest[0]).toEqual({ title: "Sign the lease " + stamp, date: today, link: "#/tasks/item/" + done.id });
  expect(kind("drive", "created").latest[0]).toEqual({ title: "Lease notes " + stamp, date: today, link: "#/file/" + file.id });
  expect(JSON.stringify(body)).not.toContain("Read the contract " + stamp);
  expect(await tool(request, "workbench_activity_summary", input)).toEqual(body);
  expect((await call({ start: today, end: today })).ok).toBe(false);
  expect((await call({ ...input, actorId: "another" })).ok).toBe(false);
});

test("the record of work follows the organization's activity window independently of subscription replay", async ({ page, request }) => {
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
    expect((await change("365")).ok()).toBe(true);
    expect((await read()).retentionDays).toBe(365);
    expect((await change("90")).ok()).toBe(true);
    expect((await read()).retentionDays).toBe(90);
  } finally {
    if ((await settings()).version !== original.version) expect((await change(original.value)).ok()).toBe(true);
  }
});
