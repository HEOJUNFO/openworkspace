import { expect, test, type APIRequestContext, type Page } from "@playwright/test";
import type { Desk } from "../platform/core/src/desk";
import { resetPreferences } from "./support/localization";
import { SERVER, startEmpty, tool } from "./support/workspace";

// What a person does inside the widgets of the Workbench desk, and that the app behind each of them has it.
test.beforeEach(startEmpty);
test.afterEach(resetPreferences);

const capability = async <T>(request: APIRequestContext, id: string, data: object = {}) => await (await request.post(`${SERVER}/workspace-api/capabilities/${id}`, { data })).json() as T;
async function open(page: Page, request: APIRequestContext, ...widgets: [string, string][]) {
  const { version: expectedVersion } = await capability<Desk>(request, "workbench.desk.get");
  await capability(request, "workbench.desk.update", { widgets: widgets.map(([widget, size]) => ({ widget, size })), expectedVersion });
  await page.goto("/#/workbench?view=desk");
}
const tile = (page: Page, id: string) => page.locator(`[data-widget="${id}"]`);
const undo = (page: Page) => page.getByRole("button", { name: "Undo", exact: true }).click();
/** Tomorrow and later, so that nothing here depends on the hour the tests run. */
const day = (days: number) => { const at = new Date(); at.setDate(at.getDate() + days); return at; };
const plain = (at: Date) => `${at.getFullYear()}-${String(at.getMonth() + 1).padStart(2, "0")}-${String(at.getDate()).padStart(2, "0")}`;

test("a decision is made in its tile, the next one takes its place, and the header says how many wait", async ({ page, request }) => {
  const stamp = Date.now();
  const ids: string[] = [];
  for (const title of ["Raise the test budget", "Extend the trial"]) {
    const made = await tool(request, "notifications_attention_create", {
      kind: "admin.incident.open", title: `${title} ${stamp}`, level: "P1", decision: true, facts: { kind: "request", summaryLines: [], amounts: [title.startsWith("Raise") ? "USD 8,600" : "EUR 1.500,00"] },
      actions: [{ id: "confirm", label: "Approve", capability: "notifications.attention.act", fingerprint: title, primary: true }],
    }) as { ids: string[] };
    ids.push(...made.ids);
  }
  try {
    await open(page, request, ["notifications.decisions", "medium"], ["calendar.agenda", "small"]);
    const decisions = tile(page, "notifications.decisions");
    await expect(decisions.getByRole("button", { name: "Approve", exact: true })).toBeVisible();
    await expect(page.locator(".wd-head")).toContainText("2 decisions");
    const first = await decisions.locator(".nd-title").innerText();
    // The amount is in the reader's format, not as the program wrote it.
    await expect(decisions.locator(".wk-figure")).toHaveText(first.startsWith("Raise") ? "$8,600.00" : "€1,500.00");
    await decisions.getByRole("button", { name: "Approve", exact: true }).click();
    await expect(decisions.locator(".nd-title")).not.toHaveText(first);
    await decisions.getByRole("button", { name: "Approve", exact: true }).click();
    // With nothing left to decide the tile gives its place to the next one.
    await expect(decisions).toBeHidden({ timeout: 10_000 });
    await expect(page.locator(".wd-tile:visible").first()).toHaveAttribute("data-widget", "calendar.agenda");
    const { items } = await capability<{ items: { title: string }[] }>(request, "notifications.attention.list", { status: "todo" });
    expect(items.filter(({ title }) => title.endsWith(String(stamp)))).toEqual([]);
  } finally {
    await tool(request, "notifications_notification_remove", { ids });
  }
});

test("a to-do is finished, dated, renamed and added where it stands, and each can be undone", async ({ page, request }) => {
  const stamp = Date.now();
  const title = "Check figures " + stamp;
  const { id } = await tool(request, "todos_item_create", { title, due: plain(day(0)) }) as { id: string };
  const task = () => capability<{ title: string; state: string; due?: { date: string } }>(request, "todos.item.get", { item: id });
  const made: string[] = [id];
  try {
    await open(page, request, ["todos.tasks", "large"]);
    const tasks = tile(page, "todos.tasks");
    const row = tasks.getByRole("listitem").filter({ hasText: title });
    await row.getByRole("checkbox", { name: "Finish " + title }).click();
    await expect.poll(async () => (await task()).state).toBe("done");
    await undo(page);
    await expect.poll(async () => (await task()).state).toBe("open");

    await row.getByRole("button", { name: `Change the date or title of ${title}` }).click();
    await page.getByRole("menuitemcheckbox", { name: "tomorrow" }).click();
    await expect.poll(async () => (await task()).due?.date).toBe(plain(day(1)));
    await undo(page);
    await expect.poll(async () => (await task()).due?.date).toBe(plain(day(0)));

    await row.getByRole("button", { name: `Change the date or title of ${title}` }).click();
    await page.getByRole("menuitem", { name: "Change the title" }).click();
    await tasks.getByRole("textbox", { name: "Title" }).fill("Check the figures again " + stamp);
    await page.keyboard.press("Enter");
    await expect.poll(async () => (await task()).title).toBe("Check the figures again " + stamp);

    await tasks.getByRole("textbox", { name: "Add a task" }).fill("Call the printer " + stamp);
    await page.keyboard.press("Enter");
    const added = tasks.getByRole("link", { name: "Call the printer " + stamp });
    await expect(added).toBeVisible();
    // Its name leads to the task itself.
    await added.click();
    await expect(page).toHaveURL(/#\/tasks\//);
    made.push(new URL(page.url()).hash.split("/").pop()!.split("?")[0]);
  } finally {
    for (const id of made) await capability(request, "todos.item.delete", { item: id });
  }
});

test("a meeting is moved in the timetable by hand and by menu, and an hour is kept free with one press", async ({ page, request }) => {
  const start = day(1); start.setHours(10, 0, 0, 0);
  const title = "Budget review " + Date.now();
  const event = await tool(request, "calendar_event_create", { title, time: { kind: "instant", start: start.toISOString(), end: new Date(+start + 3600000).toISOString() } }) as { id: string };
  type Occurrence = { event: string; title: string; eventKind?: string; start: string };
  const list = async () => (await capability<{ occurrences: Occurrence[] }>(request, "calendar.event.list", { from: day(0).toISOString(), to: day(12).toISOString() })).occurrences;
  const hour = async () => { const at = new Date((await list()).find(({ event: id }) => id === event.id)!.start); return [at.getDate(), at.getHours(), at.getMinutes()]; };
  try {
    await open(page, request, ["calendar.agenda", "xlarge"], ["calendar.focus", "medium"]);
    const agenda = tile(page, "calendar.agenda");
    const block = agenda.getByRole("link", { name: title });
    const box = (await block.boundingBox())!;
    const row = (await agenda.locator(".ag-event").first().boundingBox())!.height;
    await page.mouse.move(box.x + 30, box.y + 6);
    await page.mouse.down();
    // One hour is as high as the event itself.
    await page.mouse.move(box.x + 30, box.y + 6 + row, { steps: 8 });
    await page.mouse.up();
    await expect.poll(hour).toEqual([start.getDate(), 11, 0]);
    expect(page.url(), "letting go of it does not open it").toContain("view=desk");
    await undo(page);
    await expect.poll(hour).toEqual([start.getDate(), 10, 0]);
    // Nor does it keep the keyboard from opening it afterwards.
    await block.press("Enter");
    await expect(page).toHaveURL(/#\/calendar/);
    await page.goBack();
    await block.click();
    await expect(page).toHaveURL(/#\/calendar/);
    await page.goBack();

    // Kept for oneself: an event others see as busy, and given back with a second press.
    const focus = tile(page, "calendar.focus");
    const first = focus.locator(".fo-day:not([disabled])").first();
    await first.click();
    await expect(first).toHaveAttribute("data-kept", "true");
    await expect.poll(async () => (await list()).some(({ eventKind }) => eventKind === "focusTime")).toBe(true);
    await first.click();
    await expect(first).not.toHaveAttribute("data-kept", "true");
    await expect.poll(async () => (await list()).some(({ eventKind }) => eventKind === "focusTime")).toBe(false);
  } finally {
    for (const { event: id, title: name, eventKind } of await list()) if (name === title || eventKind === "focusTime") await capability(request, "calendar.event.delete", { event: id });
  }
});

test("focus time that repeats is given back for the shown day alone, and can be kept again", async ({ page, request }) => {
  const title = "Quiet hours " + Date.now();
  const start = day(1); start.setHours(14, 0, 0, 0);
  while (start.getDay() % 6 === 0) start.setDate(start.getDate() + 1);
  const { id } = await capability<{ id: string }>(request, "calendar.event.create", {
    title, eventKind: "focusTime", busy: true, recurrence: "FREQ=WEEKLY", time: { kind: "zoned", start: plain(start) + "T14:00:00", end: plain(start) + "T16:00:00", timeZone: Intl.DateTimeFormat().resolvedOptions().timeZone },
  });
  type Occurrence = { event: string; title: string; start: string };
  const dates = async () => (await capability<{ occurrences: Occurrence[] }>(request, "calendar.event.list", { from: day(0).toISOString(), to: day(30).toISOString() })).occurrences.filter(event => event.title === title);
  const all = await dates();
  expect(all.length).toBeGreaterThan(3);
  try {
    await open(page, request, ["calendar.focus", "medium"]);
    const kept = tile(page, "calendar.focus").locator(".fo-day[data-kept]").first();
    await kept.click();
    await expect.poll(async () => (await dates()).map(({ start }) => start)).toEqual(all.slice(1).map(({ start }) => start));
    await undo(page);
    await expect.poll(async () => (await dates()).length).toBe(all.length);
    await expect(kept).toBeVisible();
    // The day is kept by an event of its own now, and the series goes on without it.
    const again = await dates();
    expect(again[0].event).not.toBe(id);
    expect(again.slice(1).every(({ event }) => event === id)).toBe(true);
  } finally {
    for (const event of new Set([id, ...(await dates()).map(({ event }) => event)])) await capability(request, "calendar.event.delete", { event });
  }
});

test("a decision keeps its place under the hand, and one press never decides two", async ({ page, request }) => {
  const stamp = Date.now();
  const ids: string[] = [];
  const ask = async (title: string, deadlineAt?: number) => {
    const { ids: made } = await tool(request, "notifications_attention_create", {
      kind: "admin.incident.open", title: `${title} ${stamp}`, level: "P1", decision: true, ...(deadlineAt && { deadlineAt }),
      actions: [{ id: "confirm", label: "Approve", capability: "notifications.attention.act", fingerprint: title, primary: true }],
    }) as { ids: string[] };
    ids.push(...made);
  };
  const open_ = async () => (await capability<{ items: { title: string }[] }>(request, "notifications.attention.list", { status: "todo" })).items.map(({ title }) => title).filter(title => title.endsWith(String(stamp)));
  await ask("First", Date.now() + 40 * 3600000);
  await ask("Second", Date.now() + 80 * 3600000);
  try {
    await open(page, request, ["notifications.decisions", "medium"]);
    const decisions = tile(page, "notifications.decisions");
    const title = decisions.locator(".nd-title");
    await expect(title).toHaveText(`First ${stamp}`);
    const approve = decisions.getByRole("button", { name: "Approve", exact: true });
    await approve.hover();
    // Something more urgent comes in: it waits until the hand has gone.
    await ask("Urgent", Date.now() + 3600000);
    await expect(decisions.getByRole("button", { name: "2 more" })).toBeVisible();
    await expect(title).toHaveText(`First ${stamp}`);
    await page.mouse.move(2, 2);
    await expect(title).toHaveText(`Urgent ${stamp}`);
    // A double click decides one.
    await expect(approve).toBeEnabled();
    await approve.dblclick();
    await expect(title).not.toHaveText(`Urgent ${stamp}`);
    await expect(approve).toBeDisabled();
    await expect(approve).toBeEnabled();
    expect((await open_()).sort()).toEqual([`First ${stamp}`, `Second ${stamp}`]);
  } finally {
    await tool(request, "notifications_notification_remove", { ids });
  }
});

test("a file is starred, renamed and made on the wall of papers, and opens from it", async ({ page, request }) => {
  const name = "Launch plan " + Date.now();
  const { id } = await (await request.post(`${SERVER}/workspace-api/files`, { data: { kind: "folder", name: "Papers " + Date.now(), parentId: null } })).json() as { id: string };
  const file = await (await request.post(`${SERVER}/workspace-api/files`, { data: { kind: "doc", name, parentId: id } })).json() as { id: string };
  const read = async () => await (await request.get(`${SERVER}/workspace-api/files/${file.id}`)).json() as { name: string; starred?: boolean };
  try {
    await open(page, request, ["drive.recent", "large"]);
    const papers = tile(page, "drive.recent");
    await papers.getByRole("button", { name: `Add ${name} to starred` }).click();
    await expect.poll(async () => Boolean((await read()).starred)).toBe(true);
    await undo(page);
    await expect.poll(async () => Boolean((await read()).starred)).toBe(false);

    await papers.getByRole("button", { name: "Rename " + name }).click();
    await papers.getByRole("textbox", { name: "Rename" }).fill(name + ", final");
    await page.keyboard.press("Enter");
    await expect.poll(async () => (await read()).name).toBe(name + ", final");
    await undo(page);
    await expect.poll(async () => (await read()).name).toBe(name);

    await expect(papers.getByRole("group", { name: "New file" }).getByRole("button")).toHaveCount(3);
    // A document opens beside the desk.
    const opened = page.waitForEvent("popup");
    await papers.getByRole("link", { name: "Open " + name }).click();
    const beside = await opened;
    await expect.poll(() => beside.url()).toContain(file.id);
    await beside.close();
  } finally {
    for (const each of [file.id, id]) {
      await request.patch(`${SERVER}/workspace-api/files/${each}`, { data: { trashedAt: Date.now() } });
      await request.delete(`${SERVER}/workspace-api/files/${each}`);
    }
  }
});

test("a milestone is reached and moved on the line of its project, and each can be undone", async ({ page, request }) => {
  const title = "Portal " + Date.now();
  type Project = { id: string; version: number; plan?: { milestones: { id: string; title: string; date: string; done: boolean }[] } };
  const made = await capability<Project>(request, "projects.project.create", { title });
  const read = async () => (await capability<Project>(request, "projects.project.get", { projectId: made.id })).plan!.milestones;
  try {
    await capability(request, "projects.project.update", { projectId: made.id, expectedVersion: made.version, plan: { dependencies: [], milestones: [
      { id: "scope", title: "Scope agreed", date: plain(day(1)), done: false, taskIds: [] }, { id: "trial", title: "Customer trial", date: plain(day(9)), done: false, taskIds: [] },
    ] } });
    await open(page, request, ["projects.progress", "xlarge"]);
    const progress = tile(page, "projects.progress");
    await progress.getByRole("checkbox", { name: "Mark Scope agreed as reached" }).click();
    await expect.poll(async () => (await read()).map(({ done }) => done)).toEqual([true, false]);
    // What comes next is now the other one.
    await expect(progress.getByRole("checkbox", { name: "Mark Customer trial as reached" })).toBeVisible();
    await undo(page);
    await expect.poll(async () => (await read()).map(({ done }) => done)).toEqual([false, false]);

    await progress.getByRole("button", { name: /^Customer trial, / }).click();
    await page.getByRole("dialog").getByRole("textbox", { name: "Date" }).fill(plain(day(12)));
    await page.getByRole("button", { name: "Move", exact: true }).click();
    await expect.poll(async () => (await read())[1].date).toBe(plain(day(12)));
    await undo(page);
    await expect.poll(async () => (await read())[1].date).toBe(plain(day(9)));

    await progress.getByRole("link", { name: new RegExp(title) }).click();
    await expect(page).toHaveURL(new RegExp(`#/projects/p/${made.id}`));
  } finally {
    await capability(request, "projects.project.archive", { projectId: made.id });
  }
});

test("the day's notifications are counted in their tile, which leaves on a day without any", async ({ page, request }) => {
  await open(page, request, ["notifications.statistics", "medium"], ["calendar.agenda", "small"]);
  const statistics = tile(page, "notifications.statistics");
  const today = await capability<{ total: number }>(request, "notifications.attention.summary");
  if (!today.total) await expect(statistics).toBeHidden();
  const { ids } = await tool(request, "notifications_attention_create", { kind: "notifications.notice", title: "Lift out of order " + Date.now(), level: "P2" }) as { ids: string[] };
  try {
    await expect.poll(async () => (await capability<{ total: number }>(request, "notifications.attention.summary")).total).toBeGreaterThan(today.total);
    await expect(statistics).toBeVisible({ timeout: 15_000 });
    const { interrupted } = await capability<{ interrupted: number }>(request, "notifications.attention.summary");
    await expect(statistics).toContainText(interrupted ? /interrupted you|interruption/i : "Nothing interrupted you today");
  } finally {
    await tool(request, "notifications_notification_remove", { ids });
  }
});

test("notifications of one app are looked for in a bounded part of the history, and further on request", async ({ page }) => {
  let reads = 0;
  // Nothing of the app in a history without an end.
  await page.route("**/capabilities/notifications.attention.list", route => {
    if (route.request().postDataJSON().limit !== 100) return route.continue();
    return route.fulfill({ json: { items: [], unread: 0, next: "page-" + ++reads } });
  });
  await page.goto("/#/notifications?app=calendar");
  const more = page.getByRole("button", { name: "Show more" });
  await expect(more).toBeVisible();
  let first = -1;
  await expect.poll(() => { const still = reads === first; first = reads; return still; }, { intervals: [500] }).toBe(true);
  await more.click();
  await expect.poll(() => reads).toBeGreaterThan(first);
  await expect(more).toBeVisible();
  expect(reads).toBeLessThanOrEqual(first + 5);
});
