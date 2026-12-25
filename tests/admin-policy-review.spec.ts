import { expect, test } from "@playwright/test";
import { expandAdmin } from "./support/admin";
import { api, call, closeAccounts, prepareAccounts, sessionUserId, setAccountLanguage, visit, workIn, workTogetherInNewOrganization } from "./support/accounts";

type Setting = { key: string; own?: { version: number }; effective: { value?: unknown } };

test("Account groups expose each visible key once and retain a mobile draft across a conflict", async ({ browser }) => {
  const pages = await prepareAccounts(browser, "Hedy Lamarr");
  const [page, security] = pages;
  try {
    const workspace = await call<{ id: string }>(page, "organization.organization.create", { name: "Policy test " + Date.now() });
    await workIn(page, workspace.id);
    await page.setViewportSize({ width: 390, height: 844 });
    await visit(page, "#/admin/identity");
    const filter = page.getByRole("searchbox", { name: "Filter settings on this page" });
    await expect(filter).toBeInViewport();
    const groups = page.locator(".ad-main .ad-identity-group:visible");
    await expect(groups).toHaveCount(6);
    await groups.first().press("ArrowUp");
    await expect(groups.last()).toBeFocused();
    await groups.last().press("ArrowDown");
    await expect(groups.first()).toBeFocused();
    await groups.first().press("End");
    await expect(groups.last()).toBeFocused();
    await groups.last().press("Home");
    await expect(groups.first()).toBeFocused();
    await filter.fill("identity.");
    const settings = (await call<Setting[]>(page, "admin.setting.list", { scope: "organization" })).filter(row => row.key.startsWith("identity."));
    const keys = await page.locator(".ad-main [data-setting-key^='identity.']").evaluateAll(rows => rows.map(row => row.getAttribute("data-setting-key")).sort());
    expect(keys).toEqual(settings.map(row => row.key).sort());
    expect(keys.length).toBeGreaterThanOrEqual(41);
    await filter.fill("SCIM");
    await filter.press("Enter");
    const scim = page.locator('[data-setting-key="identity.scim.ownsDepartmentTree"]');
    await expect(scim).toBeInViewport();
    await expect(scim.getByRole("button", { name: "Change", exact: true })).toBeFocused();
    await filter.fill("identity.sessionMaxHours");
    const row = page.locator('[data-setting-key="identity.sessionMaxHours"]');
    await row.getByRole("button", { name: "Change", exact: true }).click();
    await row.getByRole("spinbutton").fill("48");
    await filter.fill("SCIM");
    await filter.fill("identity.sessionMaxHours");
    await expect(row.getByRole("spinbutton")).toHaveValue("48");
    await workIn(security, workspace.id);
    await visit(security, "#/admin/p/identity.sessions");
    const duration = security.getByLabel("Web session duration", { exact: true });
    await expect(duration).toHaveValue("336");
    await duration.selectOption("168");
    await expect(security.getByRole("status").filter({ hasText: "Saved." })).toBeVisible();
    await row.getByRole("button", { name: "Save", exact: true }).click();
    await expect(row.getByRole("alert")).toBeVisible();
    await expect(row.getByRole("spinbutton")).toHaveValue("48");
    await expect(row).toContainText("168");
    await expect(filter).toHaveValue("identity.sessionMaxHours");
    await row.getByRole("spinbutton").fill("36");
    await expect(row.getByRole("button", { name: "Save", exact: true })).toBeDisabled();
    await expect(row).toContainText("168");
    await row.getByRole("button", { name: "Reload", exact: true }).click();
    await expect(row.getByRole("spinbutton")).toHaveCount(0);
    await expect(row).toContainText("168");
    const updated = await call<Setting[]>(page, "admin.setting.list", { scope: "organization" });
    expect(updated.find(item => item.key === "identity.sessionMaxHours")?.effective.value).toBe(168);
    await setAccountLanguage(page, "zh-CN");
    await visit(page, "#/admin/identity");
    await expect(page.getByRole("heading", { name: "账号与登录策略" })).toBeVisible();
    await page.locator(".ad-identity-search input").fill("SCIM");
    await expect(scim).toContainText("由 SCIM 管理部门树");
  } finally { await closeAccounts(pages); }
});

test("Account search, draft counts and app access follow changes to an assigned role", async ({ browser }) => {
  const pages = await prepareAccounts(browser, "Grace Hopper");
  const [owner, member] = pages;
  try {
    await workTogetherInNewOrganization(owner, member, "Limited policies " + Date.now());
    const principalId = await sessionUserId(member);
    async function assign(privilege: string) {
      const role = await call<{ id: string }>(owner, "admin.role.create", { name: "Review " + privilege, privileges: [privilege] });
      return call<{ id: string }>(owner, "admin.role.assignment.assign", {
        roleId: role.id, principalKind: "user", principalId, scopeKind: "organization",
      });
    }
    await assign("identity.scim.manage");
    await visit(member, "#/admin/identity");
    const filter = member.getByRole("searchbox", { name: "Filter settings on this page" });
    const counts = member.locator(".ad-identity-search [aria-live]");
    const rows = member.locator(".ad-main [data-setting-key]");
    const appLink = member.locator('.ad-main a[href="#/admin/p/security.apps"]');
    await expect(counts).toHaveText("1 setting · 0 unsaved");
    await filter.fill("identity.");
    await expect(rows).toHaveCount(1);
    await expect(rows).toHaveAttribute("data-setting-key", "identity.scim.ownsDepartmentTree");
    await filter.fill("identity.sessionMaxHours");
    await expect(counts).toHaveText("0 settings · 0 unsaved");
    await expect(rows).toHaveCount(0);
    await expect(appLink).toHaveCount(0);

    const grant = await assign("identity.apps.manage");
    await member.evaluate(() => window.dispatchEvent(new Event("focus")));
    await expect(filter).toHaveValue("");
    await filter.fill("identity.sessionMaxHours");
    await rows.getByRole("button", { name: "Change", exact: true }).click();
    await rows.getByRole("spinbutton").fill("48");
    await filter.fill("identity.appAccess");
    await expect(counts).toHaveText("1 setting · 1 unsaved");
    await expect(appLink).toHaveAccessibleName("App access control");
    await appLink.click();
    await expect(member.getByRole("heading", { name: "App access control" })).toBeVisible();
    await member.goBack();
    await expect(filter).toHaveValue("identity.appAccess");
    await filter.fill("identity.sessionMaxHours");
    await expect(rows.getByRole("spinbutton")).toHaveValue("48");

    await call(owner, "admin.role.assignment.revoke", { id: grant.id });
    await member.evaluate(() => window.dispatchEvent(new Event("focus")));
    await expect(counts).toHaveText("1 setting · 0 unsaved");
    await expect(filter).toHaveValue("");
    await filter.fill("identity.");
    await expect(rows).toHaveCount(1);
    await expect(rows).toHaveAttribute("data-setting-key", "identity.scim.ownsDepartmentTree");
    await expect(appLink).toHaveCount(0);
    await expect(member.getByRole("spinbutton")).toHaveCount(0);
  } finally { await closeAccounts(pages); }
});

test("One priority override survives filters and a concurrent change without rewriting unknown types", async ({ browser }) => {
  const pages = await prepareAccounts(browser);
  const [page] = pages;
  try {
    const workspace = await call<{ id: string }>(page, "organization.organization.create", { name: "Priority test " + Date.now() });
    await workIn(page, workspace.id);
    const key = "notifications.attention.kindOverrides";
    const read = async () => (await call<Setting[]>(page, "admin.setting.list", { scope: "organization" })).find(item => item.key === key)!;
    const { kinds } = await call<{ kinds: { id: string }[] }>(page, "notifications.attention.kinds");
    const [one, other] = kinds;
    await page.setViewportSize({ width: 390, height: 844 });
    await visit(page, "#/admin/p/notifications.settings/attention");
    const filter = page.getByRole("searchbox", { name: "Filter notification types" });
    await expect(filter).toBeInViewport();
    for (const key of ["p0cap", "escalation", "collapse"]) await expect(page.getByTestId("admin-attention-" + key)).toBeInViewport();
    await expect(page.locator(".nt-kind-group").first()).toBeVisible();
    await expect(page.locator(".nt-kind-editor")).toHaveCount(0);
    const height = await page.locator(".ad-main").evaluate(main => main.scrollHeight);
    expect(kinds.length).toBeGreaterThanOrEqual(53);
    expect(height).toBeLessThanOrEqual(1576);
    await filter.fill(one.id);
    await page.locator(".nt-kind-group button").first().click();
    const field = page.locator(".nt-kind-editor input[type=number]");
    await field.fill("037");
    const tabs = page.locator(".ad-panel-tabs").getByRole("tab");
    await tabs.first().click();
    await expect(page.getByTestId("admin-mention-delay")).toBeVisible();
    await tabs.nth(1).click();
    await expect(field).toHaveValue("037");
    await filter.fill("no-such-kind");
    await filter.fill(one.id);
    await expect(field).toHaveValue("037");
    const concurrent = [other.id + ":P1:45", "future.module:P2:23"];
    await call(page, "admin.setting.change", { key, value: concurrent, expectedVersion: (await read()).own?.version ?? 0 });
    const save = page.getByTestId("admin-attention-save-overrides");
    await save.click();
    await expect(page.getByRole("alert").filter({ hasText: /Review the latest/ })).toBeVisible();
    await expect(field).toHaveValue("037");
    await save.click();
    await expect.poll(async () => (await read()).effective.value).toEqual([...concurrent, one.id + "::37"]);
    await expect(field).toHaveValue("37");
    await expect(page.getByRole("alert")).toHaveCount(0);
    await field.fill("037");
    await expect(save).toBeDisabled();
    await field.fill("42");
    await page.evaluate(() => { location.hash = "#/admin"; });
    await expect(field).toHaveCount(0);
    await page.goBack();
    await expect(filter).toHaveValue(one.id);
    await expect(field).toHaveValue("42");
    await page.locator(".nt-kind-editor").getByRole("button", { name: "Cancel" }).click();
    await expect(field).toHaveValue("37");
    await page.getByRole("button", { name: /Restore default for/ }).click();
    await save.click();
    await expect.poll(async () => (await read()).effective.value).toEqual(concurrent);
    await field.fill("26");
    const sameKind = [...concurrent, one.id + "::12"];
    await call(page, "admin.setting.change", { key, value: sameKind, expectedVersion: (await read()).own?.version ?? 0 });
    await save.click();
    const rebase = page.getByRole("button", { name: "Keep my draft against the current value" });
    await expect(rebase).toBeVisible();
    await expect(save).toBeDisabled();
    await expect(field).toHaveValue("26");
    expect((await read()).effective.value).toEqual(sameKind);
    await rebase.click();
    await save.click();
    await expect.poll(async () => (await read()).effective.value).toEqual([...concurrent, one.id + "::26"]);
  } finally { await closeAccounts(pages); }
});

test("An uncertain notice checks the original record before it can retry the reviewed submission", async ({ browser }) => {
  const pages = await prepareAccounts(browser);
  const [page] = pages;
  try {
    const workspace = await call<{ id: string }>(page, "organization.organization.create", { name: "Notice review " + Date.now() });
    await workIn(page, workspace.id);
    await page.setViewportSize({ width: 390, height: 844 });
    await visit(page, "#/admin/p/notifications.notices");
    const form = page.getByRole("form", { name: "Write a notice" });
    const title = "Planned maintenance";
    await form.getByRole("textbox", { name: "Title", exact: true }).fill(title);
    await form.getByRole("textbox", { name: "Notice", exact: true }).fill("Maintenance at noon.");
    const review = form.getByRole("button", { name: "Review notice" });
    await expect(review).toBeDisabled();
    await expect(review).toBeInViewport();
    await form.getByRole("radio", { name: "Everyone in the organization" }).check();
    await form.getByRole("checkbox", { name: "Urgent" }).check();
    await review.click();
    const dialog = page.getByRole("dialog");
    await expect(dialog.getByRole("button", { name: "Cancel", exact: true })).toBeFocused();
    await expect(dialog).toContainText("Recipients: 1");
    await expect(dialog).toContainText(workspace.name);
    await expect(dialog).toContainText("Maintenance at noon.");
    await page.keyboard.press("Escape");
    await expect(review).toBeFocused();
    await page.evaluate(() => { location.hash = "#/admin"; });
    await expect(form).toHaveCount(0);
    await page.goBack();
    await expect(form.getByRole("textbox", { name: "Title", exact: true })).toHaveValue(title);
    await expect(form.getByRole("textbox", { name: "Notice", exact: true })).toHaveValue("Maintenance at noon.");
    await expect(form.getByRole("checkbox", { name: "Urgent" })).toBeChecked();
    await expect(dialog).toHaveCount(0);
    const sent = async () => (await call<{ notices: { title: string }[] }>(page, "notifications.notice.list")).notices;
    expect(await sent()).toHaveLength(0);
    await review.click();
    const attempts: string[] = [];
    const checks: string[] = [];
    page.on("request", request => {
      if (request.url().endsWith("/capabilities/notifications.notice.send")) attempts.push(request.headers()["idempotency-key"]);
    });
    // The server saved the notice, but both its response and the first receipt lookup are lost.
    await page.route("**/capabilities/notifications.notice.list", async route => {
      const { id } = route.request().postDataJSON();
      if (!id) return route.continue();
      checks.push(id);
      if (checks.length === 1) return route.abort("failed");
      await route.continue();
    });
    await page.route("**/capabilities/notifications.notice.send", async route => {
      const response = await route.fetch();
      expect(response.status()).toBe(200);
      await route.abort("failed");
    }, { times: 1 });
    const confirm = dialog.getByRole("button", { name: /Send to Notice review/ });
    await confirm.click();
    const uncertain = form.getByRole("alert").filter({ hasText: "Delivery is unconfirmed" });
    await expect(uncertain).toBeVisible();
    await expect(review.first()).toBeDisabled();
    await expect(uncertain.getByRole("button", { name: "Review notice" })).toHaveCount(0);
    expect(await sent()).toHaveLength(1);
    await uncertain.getByRole("button", { name: "Check again" }).click();
    await expect(form.getByRole("status")).toHaveText(/on its way|Sent to 1 person/);
    await expect(uncertain).toHaveCount(0);
    expect(attempts).toHaveLength(1);
    expect(checks).toEqual([checks[0], checks[0]]);
    expect((await sent()).map(notice => notice.title)).toEqual([title]);

    // This time the request never reached the server. The same title cannot prove submission.
    await form.getByRole("radio", { name: "Everyone in the organization" }).check();
    await form.getByRole("textbox", { name: "Title", exact: true }).fill(title);
    await form.getByRole("textbox", { name: "Notice", exact: true }).fill("Maintenance at four.");
    await review.click();
    await page.route("**/capabilities/notifications.notice.send", route => route.abort("failed"), { times: 1 });
    await confirm.click();
    await expect(uncertain).toBeVisible();
    await expect(review.first()).toBeDisabled();
    await uncertain.getByRole("button", { name: "Review notice" }).click();
    expect(checks).toHaveLength(3);
    expect(checks[2]).not.toBe(checks[0]);
    expect(attempts).toHaveLength(2);
    expect(attempts[1]).not.toBe(attempts[0]);
    await expect(dialog).toContainText("Maintenance at four.");
    await confirm.evaluate((button: HTMLButtonElement) => { button.click(); button.click(); });
    await expect(form.getByRole("status")).toHaveText("The notice is on its way.");
    expect(attempts).toEqual([attempts[0], attempts[1], attempts[1]]);
    expect((await sent()).map(notice => notice.title)).toEqual([title, title]);

    // Even a 200 with the right id is insufficient without a delivery state and matching content.
    await form.getByRole("radio", { name: "Everyone in the organization" }).check();
    await form.getByRole("textbox", { name: "Title", exact: true }).fill(title);
    await form.getByRole("textbox", { name: "Notice", exact: true }).fill("Maintenance cancelled.");
    await review.click();
    await page.route("**/capabilities/notifications.notice.send", async route => {
      const response = await route.fetch();
      const { id, title, text } = await response.json();
      await route.fulfill({ json: { id, title, text } });
    }, { times: 1 });
    await confirm.click();
    await expect(form.getByRole("status")).toHaveText(/on its way|Sent to 1 person/);
    expect(checks).toHaveLength(4);
    expect(attempts).toHaveLength(4);
    expect(await sent()).toHaveLength(3);
  } finally { await closeAccounts(pages); }
});

test("Account drafts survive Admin navigation without crossing organizations or adopting another writer's version", async ({ browser }) => {
  const pages = await prepareAccounts(browser);
  const [page] = pages;
  try {
    const make = (name: string) => call<{ id: string }>(page, "organization.organization.create", { name: name + Date.now() });
    const first = await make("Policy A ");
    const second = await make("Policy B ");
    await workIn(page, first.id);
    await page.setViewportSize({ width: 390, height: 844 });
    await visit(page, "#/admin/identity");
    const filter = page.getByRole("searchbox", { name: "Filter settings on this page" });
    const change = async (key: string, value: string) => {
      await filter.fill(key);
      const row = page.locator(`[data-setting-key="${key}"]`);
      await row.getByRole("button", { name: "Change", exact: true }).click();
      await row.getByRole("spinbutton").fill(value);
      return row;
    };
    const hours = await change("identity.sessionMaxHours", "48");
    const overlap = await change("identity.credentialOverlapHours", "12");
    await page.goto(page.url().split("#")[0] + "#/admin/p/console.apps");
    await expect(page.locator(".ad-overview-table")).toBeVisible();
    await call(page, "admin.setting.change", { key: "identity.sessionMaxHours", value: 72, expectedVersion: 0 });
    await page.goBack();
    await expect(filter).toHaveValue("identity.credentialOverlapHours");
    await expect(overlap.getByRole("spinbutton")).toHaveValue("12");
    await filter.fill("identity.sessionMaxHours");
    await expect(hours.getByRole("spinbutton")).toHaveValue("48");
    await expect(hours).toContainText("72");
    await expect(hours.getByRole("button", { name: "Save", exact: true })).toBeDisabled();
    await hours.getByRole("button", { name: "Reload", exact: true }).click();
    await expect(hours.getByRole("spinbutton")).toHaveCount(0);
    await filter.fill("identity.credentialOverlapHours");
    await expect(overlap.getByRole("spinbutton")).toHaveValue("12");
    await workIn(page, second.id);
    await page.reload();
    await expect(filter).toHaveValue("");
    await filter.fill("identity.credentialOverlapHours");
    await expect(overlap.getByRole("button", { name: "Change", exact: true })).toBeVisible();
    await expect(overlap.getByRole("spinbutton")).toHaveCount(0);
    const settings = await call<Setting[]>(page, "admin.setting.list", { scope: "organization" });
    expect(settings.find(row => row.key === "identity.credentialOverlapHours")?.effective.value).toBe(24);
  } finally { await closeAccounts(pages); }
});

test("The mobile P0 daily cap takes effect without dropping urgent items or changing the other defaults", async ({ browser }) => {
  const pages = await prepareAccounts(browser);
  const [page] = pages;
  try {
    const workspace = await call<{ id: string }>(page, "organization.organization.create", { name: "Cap test " + Date.now() });
    await workIn(page, workspace.id);
    await page.setViewportSize({ width: 390, height: 844 });
    await visit(page, "#/admin/p/notifications.settings/attention");
    const field = page.getByTestId("admin-attention-p0cap");
    const save = page.locator(".nt-admin-policy-row").filter({ has: field }).getByRole("button", { name: "Save" });
    await expect(field).toHaveValue("5");
    const settings = async () => (await call<Setting[]>(page, "admin.setting.list", { scope: "organization" }))
      .filter(item => item.key.startsWith("notifications.attention."));
    const key = "notifications.attention.p0DailyCap";
    const initial = await settings();
    await field.fill("0");
    await save.click();
    await expect(page.getByText("Enter a whole number between 1 and 50.")).toBeVisible();
    expect(await settings()).toEqual(initial);
    await field.fill("1");
    await save.click();
    await expect(page.getByText("Attention policy saved.")).toBeVisible();
    const after = await settings();
    expect(after.find(item => item.key === key)?.effective.value).toBe(1);
    expect(after.filter(item => item.key !== key)).toEqual(initial.filter(item => item.key !== key));
    await page.reload();
    await expect(field).toHaveValue("1");

    const incident = async (title: string) => (await call<{ items: { id: string; level: string; popupSuppressed?: boolean }[] }>(
      page, "notifications.attention.create", { kind: "admin.incident.open", title, level: "P0" })).items[0];
    const first = await incident("First interruption");
    const second = await incident("Second interruption");
    expect(first.popupSuppressed).toBeUndefined();
    expect(second).toMatchObject({ level: "P0", popupSuppressed: true });
    const { items } = await call<{ items: { id: string }[] }>(page, "notifications.attention.list", { kind: "admin.incident.open" });
    expect(items.map(item => item.id)).toEqual(expect.arrayContaining([first.id, second.id]));
    const alerts = await call<{ cap: number; p0Count: number }[]>(page, "notifications.attention.capalerts", { unacknowledgedOnly: true });
    expect(alerts).toContainEqual(expect.objectContaining({ cap: 1, p0Count: 2 }));
  } finally { await closeAccounts(pages); }
});

test("Knowledge retries a failed source and search without duplicating the source, then respects removal of a reader", async ({ browser }) => {
  const pages = await prepareAccounts(browser, "Grace Hopper");
  const [admin, reader] = pages;
  try {
    const stamp = Date.now();
    await workTogetherInNewOrganization(admin, reader, "Shared research " + stamp);
    const subject = { kind: "user", id: await sessionUserId(reader) };
    const name = "Release decisions " + stamp;
    const folder = await call<{ id: string }>(admin, "drive.folder.create", { name: "Quarterly reports" });
    const query = "Juniperscope" + stamp;
    const file = await call<{ id: string }>(admin, "office.document.create", {
      kind: "doc", folder: folder.id, name, text: query + " confirms the route to quay 418.",
    });
    await call(admin, "drive.access.grant", { id: file.id, subject, role: "viewer" });
    const matches = async () => (await call<{ passages: { resource: { id: string } }[] }>(reader, "knowledge.search", { query })).passages;
    await expect.poll(async () => (await matches()).map(hit => hit.resource.id), { timeout: 20_000 }).toContain(file.id);

    const writes: string[] = [];
    admin.on("request", request => {
      if (/capabilities\/(admin\.indexing\.change|knowledge\.search\.rebuild|drive\.folder\.create)$/.test(request.url())) writes.push(request.url());
    });
    await admin.route("**/capabilities/admin.indexing.modules", route => route.fulfill({
      status: 503, json: { code: "unavailable", message: "Sources are unavailable" },
    }), { times: 1 });
    await visit(admin, "#/admin/knowledge");
    const index = admin.getByRole("region", { name: "Content indexing", exact: true });
    await expect(index.getByRole("alert")).toContainText("Sources are unavailable");
    await index.getByRole("button", { name: "Check again" }).click();
    await index.getByLabel("Folder or shared drive name").fill("Quarterly reports");
    await index.getByRole("button", { name: "Find folders and shared drives" }).click();
    await admin.route("**/capabilities/knowledge.searchbackend.status", route => route.fulfill({
      status: 503, json: { code: "unavailable", message: "Index status is unavailable" },
    }), { times: 1 });
    await index.getByRole("button", { name: "Quarterly reports", exact: true }).click();
    await expect(index.getByRole("alert")).toContainText("Index status is unavailable");
    await index.getByRole("button", { name: "Check again" }).click();
    await expect(index.getByRole("alert")).toHaveCount(0);
    const sample = index.getByRole("searchbox", { name: "Words from the document" });
    await sample.fill(query);
    await admin.route("**/capabilities/knowledge.search", route => route.fulfill({
      status: 503, json: { code: "unavailable", message: "Search is unavailable" },
    }), { times: 1 });
    await sample.press("Enter");
    await expect(index.getByRole("alert")).toContainText("Search is unavailable");
    await expect(sample).toHaveValue(query);
    await index.locator("form").getByRole("button", { name: "Check again" }).click();
    const original = index.getByRole("link", { name });
    await expect(original).toHaveAttribute("href", new RegExp(file.id));
    await expect(index).toContainText("quay 418");
    await expect(index.getByRole("switch", { name: "Index content in Quarterly reports" })).toHaveCount(1);
    expect(writes).toEqual([]);

    await visit(reader, "#/workbench");
    const field = reader.getByRole("searchbox", { name: "Search workspace content" });
    const results = reader.getByRole("region", { name: "Search workspace content" });
    await field.fill(query);
    await expect(results.getByRole("link", { name })).toBeVisible();
    await field.clear();
    await expect(results).toHaveCount(0);
    await call(admin, "drive.access.revoke", { id: file.id, subject });
    const fresh = reader.waitForResponse(response => response.url().endsWith("/capabilities/knowledge.search") &&
      response.request().postDataJSON().query === query);
    await field.fill(query);
    const response = await fresh;
    expect(response.ok()).toBe(true);
    expect((await response.json()).passages).toEqual([]);
    await expect(results).toBeVisible();
    await expect(results).not.toContainText(name);
    await expect(results).not.toContainText("quay 418");
    await expect(results.getByRole("link", { name })).toHaveCount(0);
    await expect(original).toBeVisible();
  } finally { await closeAccounts(pages); }
});

test("Knowledge indexing alone gives no access to private samples or backend operations", async ({ browser }) => {
  const pages = await prepareAccounts(browser, "Grace Hopper");
  const [owner, operator] = pages;
  try {
    const stamp = Date.now();
    const workspace = await workTogetherInNewOrganization(owner, operator, "Index operators " + stamp);
    const role = await call<{ id: string }>(owner, "admin.role.create", { name: "Index operator", privileges: ["admin.indexing.manage"] });
    const grant = await call<{ id: string }>(owner, "admin.role.assignment.assign", {
      roleId: role.id, principalKind: "user", principalId: await sessionUserId(operator), scopeKind: "organization",
    });
    const query = "PrivateAlmanac" + stamp;
    const folder = await call<{ id: string }>(owner, "drive.folder.create", { name: query });
    await expect.poll(async () => (await call<{ passages: { resource: { id: string } }[] }>(owner, "knowledge.search", { query }))
      .passages.map(hit => hit.resource.id), { timeout: 20_000 }).toContain(folder.id);
    const operations: string[] = [];
    operator.on("request", request => {
      if (/capabilities\/(knowledge\.searchbackend\.|knowledge\.search\.rebuild|chat\.admin\.conversation\.list)/.test(request.url())) operations.push(request.url());
    });
    await visit(operator, "#/admin");
    const entry = operator.locator('.ad-nav a[href="#/admin/knowledge"]');
    await expect(entry).toHaveText("Content indexing");
    const card = operator.locator(".ad-cards li").filter({ has: operator.locator('a[href="#/admin/knowledge"]') });
    await expect(card).toHaveText("Content indexing");
    await expandAdmin(operator, "Apps", "AI & knowledge");
    await entry.press("Enter");
    await expect(operator).toHaveURL(/#\/admin\/knowledge/);
    const controls = operator.getByRole("region", { name: "Content indexing" });
    await expect(controls).toBeVisible();
    await expect(operator.getByRole("heading", { name: "Content indexing", exact: true })).toHaveCount(1);
    const drive = controls.getByRole("switch", { name: "Index content from Drive" });
    await expect(drive).toBeChecked();
    await expect(operator.locator(".ad-main [data-setting-key]")).toHaveCount(0);
    await expect(operator.getByRole("button", { name: /Advanced settings/ })).toHaveCount(0);
    const search = controls.getByRole("searchbox", { name: "Words from the document" });
    await search.fill(query);
    await search.press("Enter");
    await expect(controls).toContainText("No readable match");
    await expect(controls.getByRole("link")).toHaveCount(0);
    await drive.click();
    await operator.getByRole("button", { name: "Stop indexing" }).click();
    await expect(drive).not.toBeChecked();
    const scope = await call<{ version: number; enabled: boolean }>(owner, "admin.indexing.get", { module: "drive" });
    expect(scope.enabled).toBe(false);
    expect(operations).toEqual([]);
    const backend = await operator.request.post(api("capabilities/knowledge.searchbackend.status"), { data: {} });
    expect(backend.status()).toBe(403);
    await drive.click();
    await expect(operator.getByRole("button", { name: "Enable indexing" })).toBeVisible();
    await call(owner, "admin.role.assignment.revoke", { id: grant.id });
    await operator.evaluate(() => window.dispatchEvent(new Event("focus")));
    await expect(controls).toHaveCount(0);
    await expect(operator.getByRole("dialog")).toHaveCount(0);
    await expect(entry).toHaveCount(0);
    const attempt = await operator.request.post(api("capabilities/admin.indexing.change"), { data: {
      module: "drive", enabled: true, expectedWorkspace: workspace, expectedVersion: scope.version,
    } });
    expect(attempt.status()).toBe(403);
    expect(await call(owner, "admin.indexing.get", { module: "drive" })).toEqual(scope);
  } finally { await closeAccounts(pages); }
});

test("Service and suite changes reject stale reviews, then apply only the newly confirmed choice once", async ({ browser }) => {
  const pages = await prepareAccounts(browser);
  const [page] = pages;
  try {
    const workspace = await call<{ id: string }>(page, "organization.organization.create", { name: "Impact " + Date.now() });
    await workIn(page, workspace.id);
    await page.setViewportSize({ width: 390, height: 844 });
    const actions: string[] = [];
    page.on("request", request => {
      if (/capabilities\/(workspace\.module\.turn|admin\.featureSuites\.set)$/.test(request.url())) {
        actions.push(request.postDataJSON().expectedRevision);
      }
    });
    const dialog = page.getByRole("dialog");
    const cancel = dialog.getByRole("button", { name: "Cancel" });
    const confirm = dialog.getByRole("button", { name: /Confirm disabling/ });
    const twice = (button: HTMLButtonElement) => { button.click(); button.click(); };

    await visit(page, "#/admin/p/console.apps");
    const office = page.getByRole("switch", { name: "Turn Document tools on or off for your organization" });
    await office.press("Space");
    await expect(cancel).toBeFocused();
    await page.keyboard.press("Escape");
    await expect(office).toBeFocused();
    expect(actions).toHaveLength(0);
    await office.press("Space");
    await call(page, "workspace.module.turn", { module: "automation", on: false });
    await confirm.click();
    await expect(page.getByRole("alert")).toContainText("Someone changed");
    await expect(office).toBeChecked();
    await office.press("Space");
    await confirm.evaluate(twice);
    await expect(office).not.toBeChecked();
    const modules = await call<{ id: string; on: boolean }[]>(page, "workspace.module.list", {});
    expect(modules.find(item => item.id === "automation")?.on).toBe(false);
    expect(modules.find(item => item.id === "office")?.on).toBe(false);
    expect(actions).toHaveLength(2);
    expect(actions[0]).toBeTruthy();
    expect(actions[1]).not.toBe(actions[0]);

    await visit(page, "#/admin/p/workspace.featureSuites");
    const locked = page.getByTestId("feature-suite-toggle-workspace.core");
    const projects = page.getByTestId("feature-suite-toggle-projects.core");
    await expect(locked).toBeDisabled();
    await projects.press("Space");
    await expect(dialog).toContainText("Selected · Projects");
    await expect(dialog).toContainText("Unchanged");
    await expect(dialog).not.toContainText("Dependency change");
    await cancel.press("Enter");
    await expect(projects).toBeChecked();
    expect(actions).toHaveLength(2);
    await projects.press("Space");
    await call(page, "admin.featureSuites.set", { suiteId: "policies", enabled: true });
    await confirm.click();
    await expect(page.getByTestId("feature-suites-error")).toContainText("changed");
    await expect(page.getByTestId("feature-suites-notice")).toHaveCount(0);
    await expect(projects).toBeChecked();
    await expect(page.getByTestId("feature-suite-toggle-policies")).toBeChecked();
    await projects.press("Space");
    await confirm.evaluate(twice);
    await expect(page.getByTestId("feature-suites-notice")).toContainText("Projects");
    await expect(projects).not.toBeChecked();
    expect(actions).toHaveLength(4);
    expect(actions[2]).toBeTruthy();
    expect(actions[3]).not.toBe(actions[2]);
    await page.reload();
    await expect(locked).toBeChecked();
    await expect(projects).not.toBeChecked();
    await expect(page.getByTestId("feature-suite-toggle-policies")).toBeChecked();
  } finally {
    await closeAccounts(pages);
  }
});
