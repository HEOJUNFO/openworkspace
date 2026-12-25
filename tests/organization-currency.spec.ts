import { execFile } from "node:child_process";
import { promisify } from "node:util";
import { expect, test, type Page } from "@playwright/test";
import type { ApprovalRequestDetail, ApprovalStarterTemplate } from "../platform/core/src/approvals.ts";
import { accountRoutes } from "../platform/core/src/accounts.ts";
import { CORE, freshServer, makeAdministrator, skipStarterPack } from "./support/first-run";

/*
 * The organization's own currency (localization.defaultCurrency, GLB-039): set in Admin or from the command line, it is
 * preselected where people file an expense, limit their agent or ask for money, and changes nothing that is saved.
 */

const setting = "localization.defaultCurrency";
type Listed = { key: string; effective: { value: string }; own?: { version: number } }[];
const listed = (settings: Listed) => settings.find(({ key }) => key === setting)!;

test("the command line reads and changes the organization's currency like any other setting", async () => {
  test.setTimeout(60_000);
  const server = await freshServer(CORE, "off", { WORKSPACE_AUTH: "local" });
  const run = promisify(execFile);
  const ows = async (...args: string[]) => {
    const { stdout } = await run(process.execPath, ["--experimental-strip-types", "--no-warnings=ExperimentalWarning", "apps/cli/src/main.ts", ...args],
      { env: { ...process.env, XDG_CONFIG_HOME: server.data, WORKSPACE_SERVER: server.origin } });
    return JSON.parse(stdout);
  };
  try {
    const list = ["admin", "setting", "list", "--scope", "organization"];
    expect(listed(await ows(...list)).effective.value).toBe("USD");
    await ows("call", "admin.setting.change", JSON.stringify({ key: setting, value: "CNY", expectedVersion: 0 }));
    expect(listed(await ows(...list)).effective.value).toBe("CNY");
    expect((await ows("localization", "preferences", "get")).context.defaultCurrency).toBe("CNY");
  } finally {
    await server.stop();
  }
});

test("an organization that works in yuan files its expenses in yuan, and what was filed before stays as it was", async ({ browser, page: admin }) => {
  test.setTimeout(150_000);
  const server = await freshServer(`${CORE},files,drive,office,approvals,forms`);
  const theirs = await browser.newContext({ viewport: { width: 1440, height: 900 } });
  const page = await theirs.newPage();
  const call = async <T>(id: string, input: object = {}, who: Page = page): Promise<T> => {
    const answer = await who.request.post(`${server.origin}/workspace-api/capabilities/${id}`, { headers: { origin: server.origin }, data: input });
    expect(answer.ok(), `${id}: ${await answer.text()}`).toBe(true);
    return answer.json() as Promise<T>;
  };
  /** Opens a place anew, as on another day: the page reads the organization's settings when it loads. */
  const go = async (path: string, who: Page = page) => { await who.goto(`${server.origin}/${path}`); await who.reload(); };
  const state = async () => listed(await call<Listed>("admin.setting.list", { scope: "organization" }, admin));
  page.setDefaultTimeout(15_000);
  admin.setDefaultTimeout(30_000);
  const newRequest = async () => {
    await go("#/approvals");
    await page.getByRole("button", { name: "New request" }).first().click();
    return page.getByRole("dialog", { name: "New approval request" });
  };
  const fill = async (dialog: ReturnType<Page["getByRole"]>, title: string, amount: string) => {
    await dialog.getByLabel(/Expense title/).fill(title);
    const line = dialog.locator(".ap-line-row").first();
    await line.getByLabel("Description").fill("Train tickets");
    await line.getByLabel("Category").fill("Travel");
    await line.getByLabel("Amount").fill(amount);
  };
  try {
    await admin.goto(server.link);
    await makeAdministrator(admin);
    await skipStarterPack(admin);
    const { link } = await call<{ link: string }>("organization.invitation.create", { email: "grace@example.com", role: "member", link: true }, admin);
    const joined = await page.request.post(server.origin + accountRoutes.create, {
      headers: { origin: server.origin }, data: { token: /#\/join\/([\w-]+)/.exec(link)![1], name: "Grace Hopper", password: "copper lantern orchard river" },
    });
    expect(joined.ok(), await joined.text()).toBe(true);

    // Before anybody chooses a currency: the organization's format region is the United States.
    await go("#/admin/localization", admin);
    const currency = admin.getByRole("region", { name: "Default currency", exact: true });
    await expect(currency).toContainText("USD · US Dollar");
    await expect(currency).toContainText("Managed by administrators");
    const { starters } = await call<{ starters: ApprovalStarterTemplate[] }>("approvals.template.starters", {}, admin);
    const claim = starters.find(({ slug }) => slug === "expense-claim")!;
    await call("approvals.template.create", {
      slug: claim.slug, name: claim.name, category: claim.category, formSchema: claim.formSchema, specialCases: claim.specialCases,
      chainSpec: claim.chainSpec, publish: true,
    }, admin);
    let dialog = await newRequest();
    await expect(dialog.getByLabel("Currency")).toHaveValue("USD");
    await fill(dialog, "Client visit", "8600");
    await dialog.getByRole("button", { name: "Submit request" }).click();
    await expect(dialog).toBeHidden();
    const { items: [older] } = await call<{ items: { id: string }[] }>("approvals.hub.list", { view: "sent" });
    const before = await call<ApprovalRequestDetail>("approvals.request.get", { id: older.id });
    expect(before.formValues.currency).toBe("USD");

    // The administrator chooses yuan next to how currencies are displayed.
    await currency.getByRole("button", { name: "Change", exact: true }).click();
    await currency.getByLabel("Default currency", { exact: true }).selectOption("CNY");
    await currency.getByRole("button", { name: "Save", exact: true }).click();
    await expect(currency).toContainText("CNY · Chinese Yuan");
    expect((await state()).effective.value).toBe("CNY");

    // A new expense starts in yuan; the person picks euros, and euros is what was filed.
    dialog = await newRequest();
    const choice = dialog.getByLabel("Currency");
    await expect(choice).toHaveValue("CNY");
    await fill(dialog, "Berlin trade fair", "8600");
    await expect(dialog.locator("aside")).toContainText("CN¥8,600.00");
    await choice.selectOption("EUR");
    await expect(dialog.locator("aside")).toContainText("€8,600.00");
    await dialog.getByRole("button", { name: "Submit request" }).click();
    await expect(dialog).toBeHidden();
    const { items } = await call<{ items: { id: string; title: string }[] }>("approvals.hub.list", { view: "sent" });
    const filed = items.find(({ id }) => id !== older.id)!;
    await go(`#/approvals/${filed.id}`);
    await expect(page.locator("main").first()).toContainText("€8,600.00");
    expect((await call<ApprovalRequestDetail>("approvals.request.get", { id: filed.id })).formValues.currency).toBe("EUR");
    await go(`#/approvals/${older.id}`);
    await expect(page.locator("main").first()).toContainText("$8,600.00");
    expect((await call<ApprovalRequestDetail>("approvals.request.get", { id: older.id })).formValues).toEqual(before.formValues);

    // An unfinished request keeps what its author picked, whatever the setting says by then.
    dialog = await newRequest();
    await dialog.getByLabel(/Expense title/).fill("Osaka visit");
    await choice.selectOption("JPY");
    await dialog.getByRole("button", { name: "Close" }).first().click();
    await call("admin.setting.change", { key: setting, value: "GBP", expectedVersion: (await state()).own!.version }, admin);
    dialog = await newRequest();
    await expect(dialog.getByLabel("Currency")).toHaveValue("JPY");
    await call("admin.setting.change", { key: setting, value: "CNY", expectedVersion: (await state()).own!.version }, admin);

    // A limit for the person's own agent starts in the currency the requests start in.
    await go("#/approvals");
    await page.getByRole("button", { name: "Delegations", exact: true }).click();
    const delegations = page.getByRole("dialog", { name: "Approval delegations" });
    await delegations.getByRole("button", { name: /Personal agent/ }).click();
    await expect(delegations.getByLabel("Currency")).toHaveValue("CNY");
    await delegations.getByRole("button", { name: "Grant template delegation" }).click();
    await expect(delegations.locator(".ap-card")).toContainText("CN¥1,000.00");

    // A new template's amount, a role's new limit, and a form's new question about money.
    await go("#/approvals/templates", admin);
    await admin.locator(".ap-starter", { hasText: "Business trip" }).getByRole("button", { name: "Customize" }).click();
    const designer = admin.locator(".ap-designer");
    await designer.getByRole("button", { name: "Fields", exact: true }).click();
    await expect(designer.getByLabel("Currency", { exact: true }).first()).toHaveValue("CNY");
    await go("#/admin/p/organization.orgRoles", admin);
    await admin.getByRole("button", { name: "Create organization role" }).first().click();
    await expect(admin.getByRole("dialog", { name: "Create organization role" }).getByLabel(/^Currency/)).toHaveValue("CNY");
    const form = await call<{ id: string }>("forms.form.create", { title: "Trip costs" });
    await go(`#/forms/${form.id}`);
    await page.getByLabel("Question type").first().selectOption("currency");
    await expect(page.getByText("Currency code", { exact: true }).locator("..").getByRole("textbox")).toHaveValue("CNY");

    // In Chinese the setting has its Chinese name and the currency's.
    await call("localization.preferences.update", { changes: { uiLocale: { value: "zh-CN", expectedVersion: 0 } } }, admin);
    await go("#/admin/localization", admin);
    const chinese = admin.getByRole("region", { name: "默认币种", exact: true });
    await expect(chinese).toContainText("CNY · 人民币");
  } finally {
    await theirs.close();
    await server.stop();
  }
});
