import { expect, test } from "@playwright/test";
import { call, closeAccounts, prepareAccounts, setAccountLanguage, visit, workTogetherInNewOrganization } from "./support/accounts";
import { turnOff, turnOnWithDefaults } from "./support/features";
import { STUB_KEY, startModelStub } from "./support/model-stub.mjs";

test("A private admin handoff requires an explicit send, delivers once and closes only after checking Admin", async ({ browser }) => {
  test.setTimeout(150_000);
  const pages = await prepareAccounts(browser, "Grace Hopper");
  const [admin, member] = pages;
  const model = await startModelStub();
  const features = ["copilot.assistant", "copilot.agentWork"];
  let connection: string | undefined;
  try {
    await workTogetherInNewOrganization(admin, member, "Private handoff " + Date.now());
    connection = (await call<{ id: string }>(admin, "models.connection.create", {
      preset: "openai-compatible", name: "Review", address: model.url, key: STUB_KEY,
    })).id;
    await call(admin, "models.connection.test", { id: connection });
    for (const [kind, model] of [["chat", "gpt-4.1"], ["fast", "gpt-4.1-mini"]]) {
      await call(admin, "models.default.set", { kind, model: { connection, model } });
    }
    await turnOnWithDefaults((id, input) => call(admin, id, input), features);
    await call(member, "copilot.agent.get");
    await member.setViewportSize({ width: 390, height: 844 });
    await visit(member, "#/chat/agent");
    const composer = member.getByRole("textbox", { name: /^Ask / });
    const turn = member.locator(".cp-turn[data-state]").filter({ hasText: "PRIVATE-DETAIL" }).last();
    const ask = async () => {
      await composer.fill("Disable Document tools for this organization, reason: PRIVATE-DETAIL");
      await composer.press("Enter");
      await turn.getByRole("button", { name: "Ask an administrator" }).click();
      await expect(turn.locator(".cp-review")).toContainText("one administrator");
      await expect(turn.locator(".cp-review")).not.toContainText("PRIVATE-DETAIL");
    };
    const requests = async () => (await call<{ id: string; capability: string }[]>(admin, "workspace.request.list", { role: "decider" }))
      .filter(item => item.capability === "copilot.adminreview.send");
    await ask();
    await turn.getByRole("button", { name: "Cancel", exact: true }).click();
    expect(await requests()).toHaveLength(0);
    await ask();
    await turn.getByRole("button", { name: "Confirm and send" }).click();
    const link = turn.getByRole("link", { name: "Open the request" });
    await expect(link).toBeVisible();
    await expect(turn.locator(".cp-review [role=status]")).toHaveText("Waiting for a decision");
    const pending = await requests();
    expect(pending).toHaveLength(1);
    const { id } = pending[0];
    const path = "#/requests/" + id;
    await expect(link).toHaveAttribute("href", path);
    const alerts = async () => (await call<{ notifications: { link?: string }[] }>(admin, "notifications.notification.list", { app: "requests" }))
      .notifications.filter(item => item.link?.endsWith(path));
    await expect.poll(alerts).toHaveLength(1);
    await member.reload();
    await expect(link).toBeVisible();
    await link.click();
    await expect(member.locator(".rq-page")).not.toContainText("PRIVATE-DETAIL");
    await expect(member.getByRole("button", { name: "Review in Admin" })).toHaveCount(0);
    await visit(admin, path);
    const verify = admin.getByRole("button", { name: "Verify result and close" });
    await verify.click();
    await expect(admin.getByRole("alert").filter({ hasText: "cannot be verified" })).toBeVisible();
    expect(await requests()).toHaveLength(1);
    await admin.getByRole("button", { name: "Review in Admin" }).click();
    const toggle = admin.getByRole("switch", { name: "Turn Document tools on or off for your organization" });
    await expect(admin.locator('[data-review-control="office"]')).toBeFocused();
    await expect(toggle).toBeChecked();
    await toggle.click();
    await admin.getByRole("button", { name: "Confirm disabling Document tools" }).click();
    await expect(toggle).not.toBeChecked();
    await visit(admin, path);
    await verify.click();
    await expect(admin.getByText("Result verified", { exact: true })).toBeVisible();
    await member.reload();
    await expect(member.getByText("Result verified", { exact: true })).toBeVisible();
    expect(await requests()).toHaveLength(0);
    await visit(member, "#/chat/agent");
    await expect(turn.locator(".cp-review [role=status]")).toHaveText("Result verified");

    // Only the administrator can choose which delivered notice closes this second request.
    const notice = member.locator(".cp-turn[data-state]").filter({ hasText: "PRIVATE-NOTE" }).last();
    await composer.fill("Send an urgent announcement to everyone, message: PRIVATE-NOTE");
    await composer.press("Enter");
    await notice.getByRole("button", { name: "Ask an administrator" }).click({ timeout: 10000 });
    await expect(notice.locator(".cp-review")).not.toContainText("PRIVATE-NOTE");
    await notice.getByRole("button", { name: "Confirm and send" }).click();
    await expect(notice.locator(".cp-review [role=status]")).toHaveText("Waiting for a decision");
    const [announcement] = await requests();
    const announcementPath = "#/requests/" + announcement.id;
    await visit(admin, announcementPath);
    await expect(admin.locator(".rq-page")).not.toContainText("PRIVATE-NOTE");
    await expect(verify).toBeDisabled();
    await admin.getByRole("button", { name: "Review in Admin" }).click();
    const form = admin.getByRole("form", { name: "Write a notice" });
    const title = "Scheduled maintenance";
    await form.getByRole("textbox", { name: "Title", exact: true }).fill(title);
    await form.getByRole("textbox", { name: "Notice", exact: true }).fill("Work from home on Friday.");
    await form.getByRole("radio", { name: "Everyone in the organization" }).check();
    await form.getByRole("checkbox", { name: "Urgent" }).check();
    await form.getByRole("button", { name: "Review notice" }).click();
    const dialog = admin.getByRole("dialog");
    await expect(dialog).toContainText("Recipients: 2");
    await dialog.getByRole("button", { name: /Send to Private handoff/ }).click();
    await expect(admin.getByRole("row").filter({ hasText: title })).toContainText("Sent to 2 people");
    await visit(admin, announcementPath);
    await expect(verify).toBeDisabled();
    const picker = admin.getByRole("combobox", { name: "Select the delivered notice" });
    await expect(picker.getByRole("option").last()).toContainText(title);
    await picker.selectOption({ index: 1 });
    await expect(admin.locator(".rq-decision")).toContainText("Work from home on Friday.");
    await admin.setViewportSize({ width: 390, height: 844 });
    await expect(picker).toBeVisible();
    expect(await admin.locator(".rq-page").evaluate(node => node.scrollWidth - node.clientWidth)).toBe(0);
    await expect(verify).toBeEnabled();
    await verify.click();
    await expect(admin.getByText("Result verified", { exact: true })).toBeVisible();
    await member.reload();
    await expect(notice.locator(".cp-review [role=status]")).toHaveText("Result verified");
    expect(await requests()).toHaveLength(0);
    const { notices } = await call<{ notices: { title: string }[] }>(admin, "notifications.notice.list");
    expect(notices.map(item => item.title)).toEqual([title]);

    await setAccountLanguage(member, "zh-CN");
    await member.reload();
    await expect(notice.locator(".cp-review [role=status]")).toHaveText("已核实结果");
    await notice.getByRole("link").click();
    await expect(member.locator(".rq-page")).toContainText("已核实结果");
    await expect(member.locator(".rq-page")).not.toContainText("PRIVATE-NOTE");
  } finally {
    if (connection) {
      await turnOff((id, input) => call(admin, id, input), features).catch(() => undefined);
      await call(admin, "models.connection.remove", { id: connection }).catch(() => undefined);
    }
    await model.close();
    await closeAccounts(pages);
  }
});
