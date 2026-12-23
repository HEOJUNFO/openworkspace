import { expect, type Locator, type Page } from "@playwright/test";

/** Other scenarios can grow the shared test directory past the inline select threshold. */
export async function chooseAdminMember(field: Locator, email: string, name: string) {
  await expect(field).toBeEnabled();
  if (await field.evaluate(node => node instanceof HTMLSelectElement)) {
    await field.selectOption({ label: `${name} (${email})` });
    return;
  }
  await field.fill(email);
  const option = field.page().getByRole("listbox").getByRole("option").filter({ hasText: email });
  await expect(option).toContainText(name);
  await option.click();
  await expect(field).toHaveValue(`${name} (${email})`);
}

/** Conversation IDs determine the order, so a newly created space can be on any page. */
export async function loadAdminConversation(page: Page, target: Locator) {
  const more = page.getByRole("button", { name: "Load more conversations" });
  await expect.poll(async () => {
    if (await target.count()) return true;
    if (await more.isVisible() && await more.isEnabled()) await more.click();
    return false;
  }, { timeout: 30_000, intervals: [100, 250, 500] }).toBe(true);
}

/** Follow the visible path, leaving a section already open on a direct visit alone. */
export async function expandAdmin(page: Page, ...path: string[]) {
  const nav = page.getByRole("navigation", { name: "Admin", exact: true });
  for (const name of path) {
    const summary = nav.getByText(name, { exact: true });
    if (!await summary.evaluate((element) => element.closest("details")?.open)) await summary.click();
  }
  return nav;
}

export async function openAdminPage(page: Page, ...path: string[]) {
  const nav = await expandAdmin(page, ...path.slice(0, -1));
  await nav.getByRole("link", { name: path.at(-1), exact: true }).click();
}
