import { expect, test } from "@playwright/test";
import { openAdminPage } from "./support/admin";
import { api, call, closeAccounts, prepareAccounts, visit, workIn } from "./support/accounts";

// ADP-030: plain HTTP cannot cut off administration. The API suite covers the trusted HTTPS path.

test("the administrator must verify HTTPS before enforcing encrypted connections", async ({ browser }) => {
  test.setTimeout(120_000);
  const pages = await prepareAccounts(browser);
  const [hedy] = pages;
  try {
    const organization = await call<{ id: string }>(hedy, "organization.organization.create", {
      name: `Encrypted Org ${Date.now()}`,
    });
    await workIn(hedy, organization.id);

    await visit(hedy, "#/admin");
    await openAdminPage(hedy, "Security", "Data protection", "Encrypted connections");
    await expect(hedy.getByRole("heading", { name: "Encrypted connections", level: 1 })).toBeVisible();

    const posture = hedy.getByRole("table", { name: "Current connection and trusted proxies" });
    await expect(posture).toContainText("Not encrypted (plain HTTP)");
    await expect(posture).toContainText("None configured");

    const toggle = hedy.getByRole("switch", { name: /Require encrypted connections/ });
    await expect(toggle).not.toBeChecked();
    await expect(toggle).toBeDisabled();
    await hedy.getByRole("button", { name: "Check administrator connection" }).click();
    await expect(hedy.getByText(/No verified HTTPS path/)).toBeVisible();
    await hedy.evaluate(() => window.dispatchEvent(new Event("blur")));
    await expect(hedy.getByText(/No verified HTTPS path/)).toHaveCount(0);
    const renewed = hedy.waitForResponse(response => response.url().endsWith("/capabilities/identity.transport.get"));
    await hedy.evaluate(() => window.dispatchEvent(new Event("focus")));
    expect((await renewed).ok()).toBe(true);
    await expect(hedy.getByText(/No verified HTTPS path/)).toBeVisible();
    await expect(toggle).toBeDisabled();
    // The policy can change between the two reads. A failed refresh must clear old proxy details and the old review.
    const verify = hedy.getByRole("button", { name: "Check administrator connection" });
    await hedy.route("**/capabilities/identity.transport.get", async route => {
      const response = await route.fetch();
      await route.fulfill({ response, json: { ...await response.json(), required: true } });
    }, { times: 1 });
    await verify.click();
    await expect(hedy.locator(".ad-main [role=alert]")).toContainText("could not be confirmed");
    await expect(posture).toHaveCount(0);
    await expect(toggle).toHaveCount(0);
    await verify.click();
    await expect(posture).toContainText("Not encrypted (plain HTTP)");
    await expect(toggle).not.toBeChecked();
    await expect(toggle).toBeDisabled();
    const refused = await hedy.request.post(api("capabilities/admin.setting.change"), {
      data: { key: "identity.requireEncryptedConnections", expectedVersion: 0, value: true },
    });
    expect(refused.status()).toBe(403);
    expect(await call(hedy, "identity.transport.get", {})).toMatchObject({ required: false });
  } finally {
    await closeAccounts(pages);
  }
});
