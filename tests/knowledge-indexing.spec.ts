import { expect, test } from "@playwright/test";
import { call, closeAccounts, prepareAccounts, sessionUserId, visit, workTogetherInNewOrganization } from "./support/accounts";
import { SERVER, startEmpty } from "./support/workspace";

test.beforeEach(startEmpty);

test("Admin previews, publishes and restores an organization ontology mapping", async ({ page }) => {
  await page.goto("/#/admin/knowledge");
  await page.getByRole("button", { name: /Advanced settings · OCR/ }).click();
  const editor = page.getByRole("region", { name: "Organization ontology mappings" });
  const catalog = page.getByRole("region", { name: "Knowledge ontology" });
  const terms = catalog.getByLabel("Entity type or relation");
  await editor.getByRole("button", { name: "Add entity type" }).click();
  await editor.getByLabel("Organization term").fill("org.Report");
  await editor.getByLabel("Source term").selectOption("Document");
  await editor.getByLabel("Meaning").fill("A reviewed report.");
  await editor.getByText("Business terms and connections").click();
  await editor.getByLabel("Aliases").fill("Briefing, Summary");
  await editor.getByLabel("Business states").fill("Draft\u060C Final");
  await editor.getByLabel("States to watch").fill("Review");
  await expect(editor.getByRole("alert")).toContainText("Review");
  await expect(editor.getByRole("button", { name: "Save mapping draft" })).toBeDisabled();
  await editor.getByLabel("States to watch").fill("Draft");
  const outside = editor.getByRole("switch", { name: "Map records from a Studio connection" });
  await outside.check();
  await editor.getByLabel("Studio connection ID").fill("crm-demo");
  await editor.getByLabel("Record type in that system").fill("Account");
  await outside.uncheck();
  await expect(editor.getByLabel("Studio connection ID")).toHaveCount(0);
  await editor.getByRole("button", { name: "Map a field" }).click();
  await editor.getByRole("textbox", { name: "Field name", exact: true }).fill("subject");
  await editor.getByRole("button", { name: "Save mapping draft" }).click();
  await expect(editor.getByText("Draft revision 1, published version 0")).toBeVisible();
  await expect(terms.locator('option[value="org.Report"]')).toHaveCount(0);
  await editor.getByRole("button", { name: "Preview changes" }).click();
  await expect(editor.getByText("Added terms: org.Report")).toBeVisible();
  await editor.getByRole("button", { name: "Publish this draft" }).click();
  await expect(editor.getByText("Draft revision 2, published version 2")).toBeVisible();
  await terms.selectOption("org.Report");
  await expect(catalog.getByText("A reviewed report.")).toBeVisible();
  await editor.getByLabel("Meaning").fill("A revised report.");
  await editor.getByRole("button", { name: "Save mapping draft" }).click();
  await expect(editor.getByText("Draft revision 3, published version 2")).toBeVisible();
  await editor.getByRole("button", { name: "Preview changes" }).click();
  await expect(editor.getByText("Changed terms: org.Report")).toBeVisible();
  await editor.getByRole("button", { name: "Publish this draft" }).click();
  await expect(editor.getByText("Draft revision 4, published version 4")).toBeVisible();
  await editor.getByLabel("Published versions").selectOption("2");
  await expect(catalog.getByText("A revised report.")).toBeVisible();
  await editor.getByRole("button", { name: "Preview rollback" }).click();
  await expect(editor.getByText("Changed terms: org.Report")).toBeVisible();
  await editor.getByRole("button", { name: "Restore as a new version" }).click();
  await expect(editor.getByText("Draft revision 5, published version 5")).toBeVisible();
  await expect(catalog.getByText("A reviewed report.")).toBeVisible();
  await page.reload();
  await expect(editor.getByLabel("Meaning")).toHaveValue("A reviewed report.");
  await editor.getByText("Business terms and connections").click();
  await expect(editor.getByLabel("Aliases")).toHaveValue("Briefing, Summary");
  await expect(editor.getByLabel("Business states")).toHaveValue("Draft, Final");
  await expect(editor.getByLabel("States to watch")).toHaveValue("Draft");
  await editor.getByRole("button", { name: "Add relation" }).click();
  await editor.getByLabel("Organization term").fill("org.precedes");
  await editor.getByLabel("Meaning").fill("Happens earlier.");
  await editor.getByLabel("Find a term").fill("Briefing");
  await editor.getByRole("button", { name: /org.Report/ }).click();
  await expect(editor.getByLabel("Meaning")).toHaveValue("A reviewed report.");
  await editor.getByLabel("Find a term").clear();
  await editor.getByRole("button", { name: /org.precedes/ }).click();
  await editor.getByRole("button", { name: "Remove term" }).click();
  await editor.getByRole("button", { name: "Confirm removal" }).click();
  await expect(editor.getByLabel("Organization term")).toHaveValue("org.Report");
  await page.setViewportSize({ width: 390, height: 844 });
  await expect.poll(() => editor.evaluate(el => el.scrollWidth - el.clientWidth)).toBeLessThanOrEqual(1);
});

test("Studio offers a private graph review and opens it as an inactive draft", async ({ page, request }) => {
  const call = async (id: string, data: object) => {
    const response = await request.post(SERVER + "/workspace-api/capabilities/" + id, { data });
    expect(response.status()).toBe(200);
    return response.json();
  };
  const task = await call("todos.item.create", { title: "Private renewal", due: "2020-05-03" });
  try {
    await expect.poll(async () => (await call("knowledge.graph.context", {})).risks.length, { timeout: 15_000 }).toBeGreaterThan(0);
    await page.goto("/#/flows");
    const featured = page.getByRole("region", { name: "Featured templates" });
    await expect(featured.getByRole("heading", { name: "Review work that needs attention" })).toBeVisible();
    await expect(featured).not.toContainText("Private renewal");
    await expect(featured.getByText("Mondays at 9 AM")).toBeVisible();
    await expect(featured.getByText("Starts off")).toBeVisible();
    await featured.getByRole("button", { name: "Use template", exact: true }).click();
    await expect(page).toHaveURL(/#\/flows\/f\//);
    const flows = await call("automation.flow.list", { format: "document" });
    expect(flows.find((flow: { id: string }) => page.url().includes(flow.id))?.enabled).toBe(false);
  } finally {
    await call("todos.item.complete", { item: task.id });
  }
});

test("Admin controls indexing for a Drive folder and the organization without opening its content", async ({ page, request }) => {
  const api = async (id: string, input: object) => {
    const response = await request.post(SERVER + "/workspace-api/capabilities/" + id, { data: input });
    expect(response.status()).toBe(200);
    return response.json();
  };
  const folder = await api("drive.folder.create", { name: "Contract archive" });
  const nested = await api("drive.folder.create", { name: "IndexApproval", folder: folder.id });
  const other = await api("drive.folder.create", { name: "Vendor archive" });
  for (const parent of [folder, other]) await api("drive.folder.create", { name: "Shared name", folder: parent.id });
  const search = async () => (await api("knowledge.search", { query: "IndexApproval" })).passages.map((p: { resource: { id: string } }) => p.resource.id);
  await expect.poll(search, { timeout: 20_000 }).toContain(nested.id);
  await page.goto("/#/admin/knowledge");
  const controls = page.getByRole("region", { name: "Content indexing", exact: true });
  await expect(controls.getByRole("switch", { name: "Index content from Drive" })).toBeChecked();
  const find = controls.getByLabel("Folder or shared drive name");
  await find.fill("Shared name");
  await find.press("Enter");
  await expect(controls.getByRole("button", { name: "Vendor archive / Shared name" })).toBeVisible();
  await page.route("**/capabilities/admin.indexing.get", route => route.fulfill({
    status: 503, json: { code: "unavailable", message: "Scope unavailable" },
  }), { times: 1 });
  await controls.getByRole("button", { name: "Contract archive / Shared name" }).click();
  const selected = page.getByRole("switch", { name: "Index content in Contract archive / Shared name" });
  const card = controls.locator(".ad-indexing-switch").filter({ has: selected });
  await expect(card.getByRole("alert")).toContainText("Scope unavailable");
  await card.getByRole("button", { name: "Check again" }).click();
  await expect(selected).toBeEnabled();
  await expect(card.getByRole("alert")).toHaveCount(0);
  await selected.click();
  const dialog = page.getByRole("dialog");
  await expect(dialog).toContainText("Contract archive / Shared name");
  await dialog.getByRole("button", { name: "Cancel" }).click();
  await find.fill("Contract archive");
  await controls.getByRole("button", { name: "Find folders and shared drives" }).click();
  await controls.getByRole("button", { name: "Contract archive", exact: true }).click();
  const scope = controls.getByRole("switch", { name: "Index content in Contract archive" });
  await expect(scope).toBeChecked();
  const sample = controls.getByRole("searchbox", { name: "Words from the document" });
  await sample.fill("IndexApproval");
  await controls.getByRole("button", { name: "Check results" }).click();
  await expect(controls.getByText("IndexApproval", { exact: false }).first()).toBeVisible();
  await expect(controls.getByText(/Last search with a readable result/)).toBeVisible();
  await expect(controls.getByText(/Recent indexing jobs/).first()).toBeVisible();
  await expect(controls.getByRole("link").first()).toHaveAttribute("href", /#\//);
  await page.route("**/workspace-api/capabilities/admin.indexing.change", route => route.fulfill({
    status: 409, json: { code: "conflict", message: "This indexing setting changed. Read it again before saving." },
  }), { times: 1 });
  await scope.click();
  await page.getByRole("button", { name: "Stop indexing" }).click();
  await expect(controls.getByRole("alert")).toBeVisible();
  await expect(scope).toBeChecked();
  await expect(scope).toBeEnabled();
  await scope.click();
  await page.getByRole("button", { name: "Stop indexing" }).click();
  await expect.poll(search).toEqual([]);
  await page.reload();
  await controls.getByLabel("Folder or shared drive name").fill("Contract archive");
  await controls.getByRole("button", { name: "Find folders and shared drives" }).click();
  await controls.getByRole("button", { name: "Contract archive", exact: true }).click();
  await expect(scope).toBeEnabled(); await expect(scope).not.toBeChecked();
  await scope.click();
  await page.getByRole("button", { name: "Enable indexing" }).click();
  await expect.poll(search, { timeout: 20_000 }).toContain(nested.id);
  const whole = controls.getByRole("switch", { name: "Index content from Drive" });
  await whole.click();
  await page.getByRole("button", { name: "Stop indexing" }).click();
  await expect(controls.getByRole("status")).toContainText("Indexing is off");
  await expect.poll(search).toEqual([]);
  await page.setViewportSize({ width: 390, height: 844 });
  await expect(whole).toBeInViewport();
  expect(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth)).toBe(true);
  await whole.click();
  await page.getByRole("button", { name: "Enable indexing" }).click();
  await expect.poll(search, { timeout: 20_000 }).toContain(nested.id);
});

// On the server with accounts, whose organization has a message server (tests/chat.spec.ts).
test("KAT-05: an administrator turns off indexing of a space in Admin, and its messages stop being found", async ({ browser }) => {
  test.setTimeout(180_000);
  const accounts = await prepareAccounts(browser, "Ada Lovelace", "Grace Hopper");
  const [hedy, ada, grace] = accounts;
  try {
    const stamp = Date.now();
    // Re-enabling a space backfills Chat in organization order. Keep this check
    // independent of the message history left by other tests on the accounts server.
    await workTogetherInNewOrganization(hedy, [ada, grace], `Space indexing ${stamp}`);
    const graceId = await sessionUserId(grace);
    const word = `Spaceword${stamp}`;
    const room = await call<{ id: string; name: string }>(ada, "chat.conversation.create", { kind: "space", name: `Indexed ${stamp}`, people: [graceId] });
    await call(ada, "chat.message.send", { conversation: room.id, text: `${word} stays with its members` });
    const found = async (who = grace) => (await call<{ passages: unknown[] }>(who, "knowledge.search", { query: word })).passages.length;
    await expect.poll(() => found(), { timeout: 30_000 }).toBe(1);
    // The administrator is not in the space: Admin names it and switches it, and never finds its messages.
    expect(await found(hedy)).toBe(0);
    await visit(hedy, "#/admin/knowledge");
    await hedy.getByRole("button", { name: /Advanced settings · OCR/ }).click();
    const ontology = hedy.getByRole("region", { name: "Knowledge ontology" });
    await ontology.getByLabel("Entity type or relation").selectOption("authorOf");
    await expect(ontology.getByText(/Source events:/)).toContainText("chat.message.created");
    await ontology.getByLabel("Search your accessible examples").fill(word);
    await ontology.getByRole("button", { name: "Find examples" }).click();
    await expect(ontology.getByRole("status")).toHaveText("No accessible examples match this search.");
    const controls = hedy.getByRole("region", { name: "Content indexing", exact: true });
    await controls.getByLabel("Content source").selectOption({ label: "Chat" });
    await expect(controls.getByRole("switch", { name: "Index content from Chat" })).toBeChecked();
    await controls.getByLabel("Space name").fill(room.name);
    await controls.getByRole("button", { name: "Find spaces" }).click();
    await controls.getByRole("button", { name: room.name, exact: true }).click();
    const scope = controls.getByRole("switch", { name: `Index content in ${room.name}` });
    await expect(scope).toBeChecked();
    await scope.click();
    await hedy.getByRole("button", { name: "Stop indexing" }).click();
    await expect.poll(() => found()).toBe(0);
    await hedy.setViewportSize({ width: 390, height: 844 });
    await expect(scope).toBeInViewport();
    expect(await hedy.evaluate(() => document.documentElement.scrollWidth <= innerWidth)).toBe(true);
    await scope.click();
    await hedy.getByRole("button", { name: "Enable indexing" }).click();
    await expect.poll(() => found(), { timeout: 30_000 }).toBe(1);
    const hedyId = await sessionUserId(hedy);
    await call(ada, "chat.member.add", { conversation: room.id, people: [hedyId] });
    const shared = `Newexample${stamp}`;
    await call(ada, "chat.message.send", { conversation: room.id, text: shared });
    await expect.poll(async () => (await call<{ entities: unknown[] }>(hedy, "knowledge.entity.search", { query: shared })).entities.length,
      { timeout: 30_000 }).toBe(1);
    await ontology.getByLabel("Search your accessible examples").fill(shared);
    const find = ontology.getByRole("button", { name: "Find examples" });
    await find.click();
    await ontology.getByRole("combobox", { name: "Example", exact: true }).selectOption({ index: 1 });
    await expect(ontology.getByText(/→ authorOf →/)).toBeVisible();
    await call(ada, "chat.member.remove", { conversation: room.id, user: hedyId });
    await find.click();
    await expect(ontology.getByRole("status")).toHaveText("No accessible examples match this search.");
    await expect(ontology.getByText(/→ authorOf →/)).toHaveCount(0);
  } finally {
    await closeAccounts(accounts);
  }
});
