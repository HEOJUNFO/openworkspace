import { expect, test } from "@playwright/test";
import { call, closeAccounts, prepareAccounts, visit, workIn } from "./support/accounts";

test("large directories keep namesakes distinct, restrict candidates and search beyond the first page", async ({ browser }) => {
  test.setTimeout(120_000);
  const pages = await prepareAccounts(browser);
  const [page] = pages;
  try {
    const stamp = Date.now().toString(36);
    const { id } = await call<{ id: string }>(page, "organization.organization.create", { name: "Directory " + stamp });
    await workIn(page, id);
    const address = (index: number) => `member-${index}-${stamp}@example.com`;
    const csv = ["email,name,role,department,groups"];
    for (let index = 0; index < 240; index++) {
      const region = Math.floor(index / 80);
      const team = index % 32;
      csv.push([address(index), index === 138 || index === 238 ? "Alex Kim" : "Colleague " + index, "member",
        `/Region ${region}/Unit ${Math.floor(team / 4)}/Team ${team}`, "Project " + team].join(","));
    }
    const result = await call<{ created: number; errors: number }>(page, "organization.member.import.csv", {
      csv: csv.join("\n"), dryRun: false,
    });
    expect(result.errors).toBe(0);
    expect(result.created).toBe(240);
    await call(page, "organization.group.dynamic.create", { name: "Dynamic leads", expression: 'title == "Lead"' });
    const { departments } = await call<{ departments: { id: string; displayPath: string }[] }>(page, "organization.department.list");
    const root = departments.find(item => item.displayPath === "/Region 0")!;
    expect(departments.length).toBeGreaterThan(100);

    await visit(page, "#/admin/p/organization.users");
    const rows = page.locator(".og-users-actions");
    await expect(rows).toHaveCount(20);
    await page.getByRole("button", { name: "Next page", exact: true }).first().click();
    await expect(page.locator(".ad-list-pages").first()).toContainText("21–40");
    await page.getByRole("searchbox", { name: "Filter users by name or email" }).fill("Alex Kim");
    await expect(rows).toHaveCount(2);

    await visit(page, "#/admin/p/console.reports");
    await page.getByRole("tab", { name: "Member & admin activity" }).click();
    const actor = page.getByRole("combobox", { name: "Actor", exact: true });
    await actor.fill("Alex Kim");
    const namesakes = page.getByRole("listbox", { name: "Actor" }).getByRole("option");
    await expect(namesakes).toHaveCount(2);
    const exportCsv = page.getByRole("button", { name: "Export CSV" });
    await actor.press("Tab");
    await expect(exportCsv).toBeDisabled();
    await expect(actor).toHaveValue("Alex Kim");
    await expect(namesakes).toHaveCount(0);
    const searchConsole = page.getByRole("searchbox", { name: "Search pages and settings" });
    await searchConsole.fill("upload");
    await expect(page.getByRole("heading", { name: "Search results" })).toBeVisible();
    await searchConsole.clear();
    await expect(actor).toHaveValue("Alex Kim");
    await expect(exportCsv).toBeDisabled();
    await actor.focus();
    await namesakes.filter({ hasText: address(238) }).click();
    await expect(page.locator(".ad-person-selected")).toContainText(address(238));
    await expect(exportCsv).toBeEnabled();

    await visit(page, "#/admin/p/organization.units/" + root.id);
    const tree = page.getByRole("tree");
    expect(await tree.getByRole("treeitem").count()).toBeLessThan(30);
    const findDepartment = page.locator(".og-dept-search input");
    await findDepartment.fill("Region 2/Unit 3/Team 14");
    await expect(tree.getByRole("treeitem")).toHaveCount(3);
    await findDepartment.clear();
    const owner = page.getByRole("combobox", { name: "Owner", exact: true });
    await owner.fill(address(238));
    await expect(page.getByRole("listbox", { name: "Owner" })).toContainText("No one found");
    await owner.fill(address(7));
    await expect(page.getByRole("option", { name: /member-7-/ })).toBeVisible();
    await owner.press("Escape");
    await page.getByRole("link", { name: "Assign department admin" }).click();

    const recipient = page.getByRole("combobox", { name: "Administrator", exact: true });
    const options = page.getByRole("listbox", { name: "Administrator" }).getByRole("option");
    const kind = page.getByRole("dialog").getByRole("combobox", { name: "Type", exact: true });
    await kind.selectOption("group");
    await recipient.fill("Project 12");
    await expect(options).toHaveCount(1);
    await recipient.fill("Dynamic leads");
    await expect(options).toHaveCount(0);
    await recipient.fill("Region 0");
    await expect(options).toHaveCount(0);
    await recipient.fill("Project 12");
    await options.first().click();
    const next = page.getByRole("button", { name: "Next", exact: true });
    await next.click();
    await expect(page.locator(".og-grant-summary")).toContainText("Group · Project 12");
    await page.getByRole("button", { name: "Back", exact: true }).click();
    await kind.selectOption("user");
    await expect(next).toBeDisabled();
    await recipient.click();
    await expect(options).toHaveCount(20);
    await recipient.fill("Alex Kim");
    await expect(options).toHaveCount(2);
    await recipient.press("ArrowDown");
    const choice = await options.nth(1).innerText();
    await recipient.press("Enter");
    await expect(recipient).toHaveValue(`Alex Kim (${choice.includes(address(238)) ? address(238) : address(138)})`);
    await recipient.fill(address(238).toUpperCase());
    await recipient.press("Enter");
    await recipient.fill("unmatched");
    await recipient.press("Escape");
    await expect(recipient).toHaveValue(`Alex Kim (${address(238)})`);

    await page.setViewportSize({ width: 390, height: 844 });
    const scope = page.getByRole("button", { name: "Department scope", exact: true });
    await scope.click();
    const picker = page.getByRole("dialog", { name: "Department scope", exact: true });
    await picker.getByRole("searchbox").fill("Region 2/Unit 3");
    await expect(picker.getByRole("radio")).toHaveCount(5);
    await picker.getByRole("radio", { name: /Team 14/ }).check();
    await page.keyboard.press("Escape");
    await expect(scope).toContainText("Region 0");
    await scope.click();
    await picker.getByRole("searchbox").fill("Region 2/Unit 3/Team 14");
    await picker.getByRole("radio").check();
    await picker.getByRole("button", { name: "Done" }).click();
    await page.getByRole("button", { name: "Next", exact: true }).click();
    await expect(page.locator(".og-grant-summary")).toContainText(address(238));
    await expect(page.locator(".og-grant-summary")).toContainText("Region 2/Unit 3/Team 14");
    await page.getByLabel("Manage membership", { exact: true }).check();
    await page.getByRole("button", { name: "Save", exact: true }).click();
    await expect(page.getByRole("dialog")).toHaveCount(0);
    const { scopes } = await call<{ scopes: { principalId: string; scopes: { departmentId: string }[] }[] }>(page, "organization.adminscope.list");
    const members = await call<{ userId: string; email: string }[]>(page, "organization.member.list");
    const chosen = members.find(person => person.email === address(238))!;
    expect(scopes.find(scope => scope.principalId === chosen.userId)?.scopes[0].departmentId)
      .toBe(departments.find(item => item.displayPath === "/Region 2/Unit 3/Team 14")!.id);

    await visit(page, "#/admin/p/console.storage");
    const top = await call<{ userId: string }[]>(page, "admin.storage.users.list", { limit: 100 });
    const outside = members.find(person => person.email?.startsWith("member-") && !top.some(row => row.userId === person.userId))!;
    const search = page.getByRole("searchbox", { name: "Search by name or email" });
    await expect(page.locator(".ad-list-pages").first()).toContainText("241");
    await search.fill("member-1");
    await search.fill(outside.email);
    const table = page.getByRole("table", { name: "User storage usage" });
    await expect(table.locator("tbody tr")).toHaveCount(1);
    await expect(table).toContainText(outside.email);
    expect(await page.locator("main.ad-main").evaluate(node => node.scrollWidth - node.clientWidth)).toBeLessThanOrEqual(1);
  } finally {
    await closeAccounts(pages);
  }
});
