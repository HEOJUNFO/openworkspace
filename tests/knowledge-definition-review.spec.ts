import { expect, test } from "@playwright/test";
import type { OntologyMappingState } from "../platform/core/src/knowledge.ts";
import { call, closeAccounts, prepareAccounts, sessionUserId, visit, workTogetherInNewOrganization } from "./support/accounts";
import { expectReadableHover } from "./support/contrast";

test("a type owner requests a change and the organization administrator sees the difference before publishing", async ({ browser }) => {
  test.setTimeout(120_000);
  const accounts = await prepareAccounts(browser, "Grace Hopper");
  const [admin, owner] = accounts;
  try {
    const workspace = await workTogetherInNewOrganization(admin, owner, "Business definitions");
    const mapping = { id: "org.Order", kind: "type", source: "Document", description: "Warehouse orders", aliases: ["Order"], states: ["Open", "Held"] };
    const state = () => call<OntologyMappingState>(admin, "knowledge.ontology.settings");
    await call(admin, "knowledge.ontology.change", { expectedWorkspace: workspace, expectedRevision: 0, action: "draft", mappings: [mapping] });
    await visit(admin, "#/admin/knowledge");
    await admin.getByRole("button", { name: /Advanced settings · OCR/ }).click();
    await admin.getByRole("combobox", { name: "Type owner (optional)" }).fill("Grace");
    await admin.getByRole("option").filter({ hasText: "Grace Hopper" }).first().click();
    await admin.getByRole("button", { name: "Save mapping draft" }).click();
    await expect.poll(async () => (await state()).revision).toBe(2);
    await admin.getByRole("button", { name: "Preview changes", exact: true }).click();
    await admin.getByRole("button", { name: "Publish this draft" }).click();
    await expect.poll(async () => (await state()).published).toBe(3);
    expect((await state()).mappings[0].ownerId).toBe(await sessionUserId(owner));

    await visit(owner, "#/approvals");
    await owner.getByRole("button", { name: "New request", exact: true }).first().click();
    const form = owner.getByRole("dialog");
    const submit = form.getByRole("button", { name: "Submit for approval" });
    await expect(submit).toBeDisabled();
    await form.getByRole("checkbox", { name: "Held" }).check();
    await form.getByLabel("Reason (optional)").fill("Holds need a second check.");
    await expectReadableHover(submit);
    await submit.click();
    await expect(owner.locator(".rq-definition")).toContainText("Waiting for an organization administrator");
    expect((await state()).published).toBe(3);

    await visit(admin, "#/approvals");
    const review = admin.getByRole("link", { name: "Review changes" });
    await review.click();
    await expect(admin.locator(".rq-difference")).toHaveCount(1);
    await expect(admin.locator(".rq-difference dd")).toHaveText(["None", "Held"]);
    await admin.setViewportSize({ width: 390, height: 844 });
    await expect(admin.locator(".rq-definition")).toContainText("Holds need a second check.");
    expect(await admin.locator(".rq-page").evaluate(page => page.scrollWidth <= page.clientWidth)).toBe(true);
    await admin.getByRole("button", { name: "Approve and publish" }).click();
    await expect(admin.locator(".rq-state")).toContainText("Published");
    await owner.reload();
    await expect(owner.locator(".rq-state")).toContainText("Published");
    expect((await state()).mappings[0].watchStates).toEqual(["Held"]);
  } finally {
    await closeAccounts(accounts);
  }
});
