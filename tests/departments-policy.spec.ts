import { randomBytes } from "node:crypto";
import { expect, test, type Browser, type Page } from "@playwright/test";
import { api, call, closeAccounts, PAGE, prepareAccounts, visit, workIn } from "./support/accounts";

/*
 * BP51 Step B — Department policy layer, IT group exceptions & priority order, IT-locked groups,
 * and delegated department administrators in Admin UI (DAT-05, DAT-06, DAT-07; DEP-013 to DEP-020).
 * Uses an isolated organization so other tests on the shared accounts server are unaffected.
 */

const madePassword = () => `${randomBytes(24).toString("base64url")}A1!`;

async function inviteAndSignIn(browser: Browser, admin: Page, email: string, name: string) {
  const invited = await call<{ link: string }>(admin, "organization.invitation.create", { email, role: "member", link: true });
  const token = /#\/join\/([\w-]+)/.exec(invited.link)![1];
  const context = await browser.newContext();
  const page = await context.newPage();
  const created = await page.request.post(api("account/create"), {
    data: { token, name, password: madePassword() },
    headers: { origin: PAGE },
  });
  expect(created.ok(), await created.text()).toBe(true);
  const session = await (await page.request.get(api("session"))).json() as { principal: { user: { id: string } } };
  return { id: session.principal.user.id, name, email, page, context };
}

async function assertNoHorizontalOverflow(page: Page, width: number, height: number) {
  await page.setViewportSize({ width, height });
  await page.waitForTimeout(150);
  const metrics = await page.evaluate(() => ({
    scrollWidth: document.documentElement.scrollWidth,
    innerWidth: window.innerWidth,
  }));
  expect(metrics.scrollWidth, `Horizontal overflow at ${width}x${height}`).toBeLessThanOrEqual(metrics.innerWidth + 1);
}

test("DAT-05, DAT-06, DAT-07: department policy inheritance/lock, IT group exception priority & lock badge, and delegated department admin lifecycle", async ({ browser }) => {
  test.setTimeout(180_000);
  const pages = await prepareAccounts(browser);
  const [hedy] = pages;
  const extraContexts: Array<Awaited<ReturnType<Browser["newContext"]>>> = [];
  const invitedIds: string[] = [];
  try {
    const stamp = Date.now();
    const org = await call<{ id: string }>(hedy, "organization.organization.create", {
      name: `Dept Policy Org ${stamp}`,
    });
    await workIn(hedy, org.id);

    const grace = await inviteAndSignIn(browser, hedy, `grace.bp51b.${stamp}@example.com`, "Grace DeptAdmin");
    extraContexts.push(grace.context);
    invitedIds.push(grace.id);

    // Business responsibility is explicit, independent of the initial administrator.
    await visit(hedy, "#/admin/p/organization.account");
    const heads = hedy.getByRole("region", { name: "Organization business heads" });
    await expect(heads).toContainText("No business heads assigned");
    await heads.getByRole("button", { name: "Manage heads" }).click();
    const headDialog = hedy.getByRole("dialog", { name: "Organization business heads" });
    await expect(headDialog.getByRole("button", { name: "Save", exact: true })).toBeDisabled();
    await headDialog.getByRole("searchbox").fill("grace.bp51b");
    await expect(headDialog.getByRole("checkbox")).toHaveCount(1);
    await headDialog.getByRole("checkbox", { name: /Grace DeptAdmin/ }).check();
    await headDialog.getByRole("searchbox").fill("Hedy");
    await expect(headDialog.getByRole("button", { name: /Grace DeptAdmin/ })).toBeVisible();
    await headDialog.getByRole("button", { name: "Save", exact: true }).click();
    await expect(heads).toContainText("Grace DeptAdmin");
    expect((await call<{ headIds: string[] }>(hedy, "organization.organization.get", {})).headIds).toEqual([grace.id]);

    // Seed department tree (Sales -> EMEA) and groups (VIP, Pilot) via API
    const sales = await call<{ id: string }>(hedy, "organization.department.create", { name: "Sales", code: "SLS" });
    const emea = await call<{ id: string }>(hedy, "organization.department.create", { name: "EMEA", parentId: sales.id });
    const vip = await call<{ id: string }>(hedy, "organization.group.save", { name: "VIP" });
    const pilot = await call<{ id: string }>(hedy, "organization.group.save", { name: "Pilot" });

    // 1. Department Policy Editor & Lock Inheritance (DAT-05)
    await visit(hedy, `#/admin/p/organization.units/${encodeURIComponent(sales.id)}`);
    const policies = hedy.getByRole("region", { name: "Department policies" });
    await expect(policies).toBeVisible();
    await assertNoHorizontalOverflow(hedy, 1440, 900);

    await hedy.getByRole("link", { name: "Policies", exact: true }).click();
    await expect(policies.getByRole("heading", { level: 1 })).toBeVisible();
    await expect(policies).toContainText("/Sales");
    await expect(hedy.getByRole("tree", { name: "Department tree" })).toBeHidden();
    await policies.getByRole("link", { name: "Back to department" }).click();
    await expect(hedy.getByRole("heading", { name: "Sales", level: 2 })).toBeVisible();

    // Filter to Department directory visibility and lock it on Sales
    await policies.getByRole("searchbox", { name: "Filter policies" }).fill("Department directory visibility");
    const visRow = policies.getByRole("region", { name: "Department directory visibility", exact: true });
    await expect(visRow).toBeVisible();
    await visRow.getByRole("button", { name: "Change" }).click();
    const visibility = visRow.getByRole("combobox", { name: "Department directory visibility" });
    await expect(visibility.getByRole("option", { name: "All departments in the organization", exact: true })).toHaveAttribute("value", "everyone");
    await visibility.selectOption("own_and_descendants");
    await visRow.getByRole("checkbox", { name: "Lock this setting" }).check();
    await expect(visRow.getByRole("button", { name: "Save" })).toBeDisabled();
    await visRow.getByLabel("Lock reason").fill("Sales confidentiality");
    await visRow.getByRole("button", { name: "Save" }).click();
    await expect(visRow).toContainText("Locked by /Sales: Sales confidentiality");

    // Navigate to child department EMEA and verify inherited value + lock stops child editing
    const tree = hedy.getByRole("tree", { name: "Department tree" });
    await tree.getByRole("button", { name: /^EMEA\b/ }).click();
    await expect(hedy.getByRole("heading", { name: "EMEA", level: 2 })).toBeVisible();
    const emeaPolicies = hedy.getByRole("region", { name: "Department policies" });
    const emeaFilter = emeaPolicies.getByRole("searchbox", { name: "Filter policies" });
    await expect(emeaFilter).toHaveValue("");
    await emeaFilter.fill("Department directory visibility");
    const emeaVisRow = emeaPolicies.getByRole("region", { name: "Department directory visibility", exact: true });
    await expect(emeaVisRow).toContainText("Department: /Sales");
    await expect(emeaVisRow).toContainText("Locked by /Sales: Sales confidentiality");
    await expect(emeaVisRow.getByRole("button", { name: "Change" })).toHaveCount(0);

    // 2. IT Group Exception, Priority Order, and IT-Locked Group Badge (DAT-07)
    await visit(hedy, `#/admin/p/organization.groups/${encodeURIComponent(vip.id)}`);
    const groupPolicies = hedy.getByRole("region", { name: "IT policy exceptions" });
    await expect(groupPolicies).toBeVisible();
    const budgetRow = groupPolicies.getByRole("region", { name: "Department directory visibility", exact: true });
    await expect(groupPolicies).toContainText("No exceptions for this group");
    await expect(budgetRow).toBeHidden();
    const policySearch = groupPolicies.getByRole("searchbox", { name: "Filter policies" });
    await policySearch.fill("organization.directoryVisibleDepartments");
    const visible = groupPolicies.getByRole("region", { name: "Visible departments in directory" });
    await visible.getByRole("button", { name: "Change" }).click();
    await visible.getByRole("searchbox").fill("EMEA");
    await visible.getByRole("checkbox", { name: "/Sales/EMEA" }).check();
    await visible.getByRole("button", { name: "Preview" }).click();
    await expect(visible.getByRole("status").last()).toContainText("/Sales/EMEA");
    await visible.getByRole("button", { name: "Cancel" }).click();
    await policySearch.fill("Department directory visibility");
    await expect(budgetRow).toBeVisible();
    await budgetRow.getByRole("button", { name: "Change" }).click();
    await budgetRow.getByRole("combobox", { name: "Department directory visibility" }).selectOption("selected_departments");
    await budgetRow.getByRole("button", { name: "Save" }).click();
    // The server's new setting version replaces the row, including its priority editor.
    await expect(budgetRow.getByRole("button", { name: "Use the inherited value" })).toBeVisible();

    await policySearch.clear();
    await expect(groupPolicies.locator(".ad-setting:visible")).toHaveCount(1);
    await expect(budgetRow).toBeVisible();

    // Open Exception priority editor and save [VIP, Pilot]
    await budgetRow.getByRole("button", { name: "Exception priority" }).click();
    const orderBox = budgetRow.getByRole("region", { name: "Exception priority" });
    await expect(orderBox).toBeVisible();
    await orderBox.getByLabel("Add group to priority list").selectOption(vip.id);
    await orderBox.getByRole("button", { name: "Add group to priority list" }).click();
    await orderBox.getByLabel("Add group to priority list").selectOption(pilot.id);
    await orderBox.getByRole("button", { name: "Add group to priority list" }).click();
    await orderBox.getByRole("button", { name: "Save" }).click();
    await expect(budgetRow).toContainText("Group exception: VIP (priority #1)");
    await expect(orderBox).toContainText("Priority order saved.");

    // Reload group page and verify IT policy lock banner names the locking setting
    await visit(hedy, `#/admin/p/organization.groups/${encodeURIComponent(vip.id)}`);
    await expect(hedy.locator(".og-lock-banner")).toContainText("organization.directoryVisibility");

    // 3. Delegated Department Administrator Assignment & Scoped Console (DAT-06)
    await visit(hedy, `#/admin/p/organization.units/${encodeURIComponent(sales.id)}`);
    await hedy.getByRole("link", { name: "Assign department admin" }).click();
    const scopesSection = hedy.getByRole("region", { name: "Delegated department administrators" });
    const dialog = hedy.getByRole("dialog", { name: "Assign department admin" });
    const next = dialog.getByRole("button", { name: "Next" });
    await expect(next).toBeDisabled();
    await dialog.getByLabel("Administrator").selectOption(grace.id);
    await expect(dialog.getByLabel("Department scope")).toHaveValue(sales.id);
    await expect(dialog.getByLabel("Include sub-departments")).not.toBeChecked();
    await dialog.getByLabel("Include sub-departments").check();
    await next.click();
    const summary = dialog.locator(".og-grant-summary");
    await expect(summary).toContainText("Grace DeptAdmin");
    await expect(summary).toContainText("Includes sub-departments");
    await expect(dialog.getByRole("button", { name: "Save" })).toBeDisabled();
    await dialog.getByLabel("Manage sub-departments").check();
    await dialog.getByRole("button", { name: "Back" }).click();
    await expect(dialog.getByLabel("Include sub-departments")).toBeChecked();
    await next.click();
    await expect(dialog.getByLabel("Manage sub-departments")).toBeChecked();
    await dialog.getByLabel("Department policies").check();
    await expect(dialog.getByLabel("Manage department approval templates")).not.toBeChecked();
    await expect(dialog.getByLabel("Prepare department policy drafts")).not.toBeChecked();
    await dialog.getByLabel("Department groups & spaces").check();
    await dialog.locator(".og-grant-label summary").click();
    await dialog.locator(".og-grant-label input").fill("Sales operations");
    await dialog.getByRole("button", { name: "Save" }).click();
    await expect(dialog).toBeHidden();
    const grant = hedy.locator(".og-dept-grants");
    await expect(grant).toContainText("Grace DeptAdmin");
    await expect(grant).toContainText("Sales operations");
    await expect(grant).toContainText("Includes sub-departments");
    await grant.locator("summary").click();
    await expect(grant.locator("details li")).toHaveCount(3);
    await expect(grant.locator("details ul")).toContainText("Department groups & spaces");
    await visit(hedy, "#/admin/p/console.roles");
    await expect(scopesSection.getByRole("table", { name: "Delegated department administrators" })).toContainText("Grace DeptAdmin");
    await assertNoHorizontalOverflow(hedy, 1440, 900);
    await assertNoHorizontalOverflow(hedy, 390, 844);
    await hedy.setViewportSize({ width: 1440, height: 900 });

    // Sign in as Grace and verify scoped Admin console lets her manage EMEA inside Sales
    await visit(grace.page, `#/admin/p/organization.units/${encodeURIComponent(emea.id)}`);
    await expect(grace.page.getByRole("heading", { name: "EMEA", level: 2 })).toBeVisible();
    await expect(grace.page.getByRole("button", { name: "Add sub-department" })).toBeVisible();
    await expect(grace.page.getByRole("region", { name: "Department policies" })).toBeVisible();
    await grace.page.getByRole("button", { name: "Add sub-department" }).click();
    const subDialog = grace.page.getByRole("dialog", { name: "Add sub-department under EMEA" });
    await subDialog.getByLabel("Name").fill("DACH");
    await subDialog.getByRole("button", { name: "Create" }).click();
    await expect(subDialog).toBeHidden();
    await expect(grace.page.getByText("/Sales/EMEA/DACH")).toBeVisible();

    // Explicit appointments work in the scope without making the head a manager by default.
    const directory = await call<{ userId: string; role: string }[]>(hedy, "organization.member.list", {});
    const owner = directory.find(member => member.role === "owner")!;
    for (const userId of [grace.id, owner.userId]) {
      await call(hedy, "organization.member.departments.set", { userId, primaryDepartmentId: emea.id });
    }
    await call(hedy, "organization.department.update", { id: emea.id, headIds: [owner.userId] });
    await visit(grace.page, `#/admin/p/organization.units/${encodeURIComponent(emea.id)}`);
    const appoint = grace.page.getByRole("checkbox", { name: /make current department heads/ });
    await expect(appoint).toBeVisible();
    await expect(appoint).not.toBeChecked();
    const managers = grace.page.locator(".og-space-managers");
    await managers.locator("summary").click();
    const panel = managers.locator(".og-heads-list");
    // Constrain the results without having to create a large directory.
    await panel.evaluate(node => { node.style.maxHeight = "64px"; node.scrollTop = node.scrollHeight; });
    expect(await panel.evaluate(node => node.scrollTop)).toBeGreaterThan(0);
    const searchBottom = await managers.getByRole("searchbox").evaluate(node => node.getBoundingClientRect().bottom);
    expect(await panel.evaluate(node => node.getBoundingClientRect().top)).toBeGreaterThanOrEqual(searchBottom);
    await managers.getByRole("checkbox", { name: /Grace DeptAdmin/ }).check();
    await managers.getByRole("searchbox").fill("Nobody");
    await expect(managers.getByRole("button", { name: /Deselect Grace/ })).toBeVisible();
    await managers.getByRole("searchbox").clear();
    await grace.page.getByRole("combobox", { name: "Owner", exact: true }).selectOption(grace.id);
    await expect(managers.getByRole("checkbox", { name: /Grace DeptAdmin/ })).toHaveCount(0);
    await expect(managers.locator("summary")).toContainText("0 selected");
    await grace.page.getByRole("button", { name: "Enable Chat space" }).click();
    await expect(grace.page.getByRole("button", { name: "Sync members" })).toBeVisible();
    const list = await call<{ departments: { id: string; chatSpaceId?: string }[] }>(hedy, "organization.department.list", {});
    const conversation = list.departments.find(entry => entry.id === emea.id)!.chatSpaceId!;
    const members = () => call<{ id: string; role: string; isOwner?: boolean }[]>(grace.page, "chat.member.list", { conversation });
    expect((await members()).find(member => member.isOwner)?.id).toBe(grace.id);
    expect((await members()).find(member => member.id === owner.userId)?.role).toBe("member");
    await appoint.check();
    await grace.page.getByRole("button", { name: "Sync members" }).click();
    await expect(appoint).not.toBeChecked();
    expect((await members()).find(member => member.id === owner.userId)?.role).toBe("manager");

    // The scoped department administrator can change the mailing address, independently of Chat.
    const mail = grace.page.locator(".og-department-mail");
    const address = mail.getByRole("textbox", { name: "Department mailing list" });
    const saveMail = mail.getByRole("button", { name: "Save", exact: true });
    await expect(saveMail).toBeDisabled();
    const email = `emea.${stamp}@example.com`;
    await address.fill(email);
    await saveMail.click();
    await expect(mail.getByRole("status")).toHaveText("Mailing list updated");
    await grace.page.reload();
    await expect(address).toHaveValue(email);
    await address.clear();
    await saveMail.click();
    const disable = grace.page.getByRole("dialog", { name: "Turn off the mailing list?" });
    await expect(disable).toContainText(email);
    await disable.getByRole("button", { name: "Save", exact: true }).click();
    await expect(disable).toBeHidden();
    await expect(mail.getByRole("status")).toHaveText("Mailing list updated");
    await grace.page.reload();
    await expect(address).toHaveValue("");
    expect((await members()).find(member => member.isOwner)?.id).toBe(grace.id);

    // Revoke Grace's scope and verify immediate loss of Admin console access
    await visit(hedy, "#/admin/p/console.roles");
    const revokeBtn = hedy.getByRole("region", { name: "Delegated department administrators" }).getByRole("button", { name: "Revoke" }).first();
    await revokeBtn.click();
    const revokeDialog = hedy.getByRole("dialog", { name: /Revoke delegated scope/ });
    await revokeDialog.getByRole("button", { name: "Revoke" }).click();
    await expect(revokeDialog).toBeHidden();

    await visit(grace.page, "#/admin");
    await expect(grace.page.getByRole("alert")).toContainText("You do not have permission to open this Admin page.");

    // A single active group owner must hand over before removal.
    const group = await call<{ id: string }>(grace.page, "organization.group.create", { name: "Delivery leads" });
    await visit(hedy, "#/admin/p/organization.users");
    await hedy.getByRole("button", { name: "More actions for Grace DeptAdmin" }).click();
    await hedy.getByRole("menuitem", { name: "Remove Grace DeptAdmin from the organization" }).click();
    const remove = hedy.getByRole("dialog", { name: "Remove Grace DeptAdmin?" });
    await expect(remove.getByRole("link", { name: "Delivery leads" })).toBeVisible();
    await expect(remove.getByText(/Only active owner/)).toBeVisible();
    const confirmRemoval = remove.getByRole("button", { name: "Remove from organization", exact: true });
    const transferDrive = remove.getByRole("checkbox", { name: /Drive and Docs/ });
    await transferDrive.uncheck();
    await expect(confirmRemoval).toBeDisabled();
    await remove.getByRole("button", { name: "Cancel" }).click();
    await call(hedy, "organization.group.member.add", { id: group.id, kind: "user", member: owner.userId, role: "owner" });
    await hedy.getByRole("button", { name: "More actions for Grace DeptAdmin" }).click();
    await hedy.getByRole("menuitem", { name: "Remove Grace DeptAdmin from the organization" }).click();
    await transferDrive.uncheck();
    await expect(confirmRemoval).toBeEnabled();
    await remove.getByRole("button", { name: "Cancel" }).click();
  } finally {
    for (const ctx of extraContexts) await ctx.close().catch(() => undefined);
    await workIn(hedy, "default").catch(() => undefined);
    for (const userId of invitedIds) {
      await call(hedy, "organization.member.remove", { userId }).catch(() => undefined);
    }
    await closeAccounts(pages);
  }
});

test("a group exception uses service names, preserves saved IDs and keeps drafts across filters", async ({ browser }) => {
  const pages = await prepareAccounts(browser);
  const [page] = pages;
  try {
    const org = await call<{ id: string }>(page, "organization.organization.create", { name: "Service choices" });
    await workIn(page, org.id);
    const group = await call<{ id: string }>(page, "organization.group.save", { name: "Pilot" });
    const key = "workspace.servicesOff";
    await call(page, "admin.setting.change", { key, groupId: group.id, value: ["retired"], expectedVersion: 0 });
    await page.route("**/capabilities/workspace.module.list", route => route.fulfill({ status: 503, json: {} }), { times: 1 });
    await visit(page, "#/admin/p/organization.groups/" + group.id);
    const policies = page.getByRole("region", { name: "IT policy exceptions" });
    const services = policies.locator('[data-setting-key="workspace.servicesOff"]');
    await expect(policies.getByRole("option", { name: "Drive", exact: true })).toHaveCount(1);
    await expect(services).toContainText("start page");
    await services.getByRole("button", { name: "Change" }).click();
    await expect(services.getByRole("alert")).toBeVisible();
    await expect(services.getByRole("button", { name: "Save" })).toBeDisabled();
    await services.getByRole("alert").getByRole("button").click();
    await expect(services.getByRole("checkbox", { name: /retired/ })).toBeChecked();
    await expect(services.getByRole("checkbox", { name: /Identity/ })).toHaveCount(0);
    await expect(services.getByRole("checkbox", { name: /Forms/ })).toHaveCount(0);
    await services.getByRole("searchbox").fill("calendar");
    await services.getByRole("checkbox", { name: /Calendar/ }).check();
    await services.getByRole("button", { name: "Show selected only" }).click();
    await expect(services.locator(".ad-choices label")).toHaveCount(2);
    await expect(services.getByRole("checkbox", { name: /retired/ })).toBeChecked();
    await services.getByRole("button", { name: "Show all" }).click();
    const filter = policies.getByRole("searchbox", { name: "Filter policies" });
    await filter.fill("workspace.startPage");
    const start = policies.locator('[data-setting-key="workspace.startPage"]');
    await start.getByRole("button", { name: "Change" }).click();
    await start.getByRole("combobox").selectOption("drive");
    await start.getByRole("button", { name: "Cancel" }).click();
    await filter.clear();
    await expect(services.getByRole("checkbox", { name: /Calendar/ })).toBeChecked();
    await services.getByRole("button", { name: "Save" }).click();
    await expect(services.locator(".ad-value")).toContainText("Calendar");
    const saved = await call<{ key: string; own: { value: string[] } }[]>(page, "admin.setting.list", { scope: "group", groupId: group.id });
    expect(saved.find(item => item.key === key)?.own.value).toEqual(["retired", "calendar"]);
    await services.getByRole("button", { name: "Use the inherited value" }).click();
    await expect(policies).toContainText("No exceptions for this group");
    await policies.getByRole("button", { name: "Browse all policies" }).click();
    await expect(services).toBeVisible();
  } finally {
    await closeAccounts(pages);
  }
});
