import { expect, test, type APIRequestContext, type Page } from "@playwright/test";
import { resetOrganizationLanguage, resetPreferences, setLanguage } from "./support/localization";
import { SERVER } from "./support/workspace";

/*
 * Admin › Account › Language packs (G3.2): an organization's own texts, published in versions, refused when stale,
 * published again from an earlier version, and switched to without losing what a person is typing.
 */

const capability = (request: APIRequestContext, id: string, data: object) => request.post(`${SERVER}/workspace-api/capabilities/${id}`, { data });
const LEAD = "localization.packs.lead";

/** The current version of the organization's pack of a language, or zero. */
async function versionOf(request: APIRequestContext, locale: string) {
  const answer = await capability(request, "localization.catalog.list", {});
  expect(answer.ok()).toBeTruthy();
  const { languages } = await answer.json() as { languages: { locale: string; pack?: { version: number } }[] };
  return languages.find((language) => language.locale === locale)?.pack?.version ?? 0;
}

/** Leaves the organization with no texts of its own: an empty version, since history is never removed. */
async function clearPacks({ request }: { request: APIRequestContext }) {
  for (const locale of ["en-US", "zh-CN"]) {
    const expectedVersion = await versionOf(request, locale);
    if (expectedVersion) expect((await capability(request, "localization.catalog.publish", { locale, entries: {}, expectedVersion })).ok()).toBeTruthy();
  }
}

async function addText(page: Page, id: string, text: string) {
  await page.getByLabel("Message ID", { exact: true }).fill(id);
  await page.getByRole("textbox", { name: "Text", exact: true }).fill(text);
  await page.getByRole("button", { name: "Add text", exact: true }).click();
}

test.beforeEach(clearPacks);
test.beforeEach(resetOrganizationLanguage);
test.beforeEach(resetPreferences);
test.afterEach(resetPreferences);
test.afterEach(clearPacks);

test("publishes an organization's text, refuses a stale version and publishes an earlier one again (GAT-08, GLB-022, GLB-023)", async ({ context, page, request }) => {
  const before = await versionOf(request, "en-US");
  await page.goto("/#/admin/p/localization.packs");
  await expect(page.getByRole("heading", { name: "Language packs", exact: true })).toBeVisible();
  const languages = page.getByRole("table", { name: "Interface languages" });
  await expect(languages.getByRole("row")).toHaveCount(20);
  await expect(languages.getByRole("row", { name: /Deutsch/ })).toContainText("Awaiting review");
  await languages.getByRole("link", { name: "Manage the English pack" }).click();
  await expect(page.getByRole("heading", { name: /English/ })).toBeVisible();

  // A second administrator opens the same pack before the first publishes.
  const second = await context.newPage();
  try {
    await second.goto(page.url());
    await expect(second.getByRole("heading", { name: /English/ })).toBeVisible();

    await addText(page, LEAD, "Texts chosen by Harbor for its people.");
    await page.getByRole("button", { name: "Check", exact: true }).click();
    await expect(page.getByText("Ready to publish: 1 text, 1 reviewed.")).toBeVisible();
    await page.getByRole("button", { name: "Publish", exact: true }).click();
    await expect(page.getByText(`Version ${before + 1} is published.`)).toBeVisible();
    // The page's own context names the new version, so it loads and caches that version (GAT-08).
    await expect.poll(() => page.evaluate(() => (globalThis as unknown as { openWorkspaceMessages: { catalogRevision(): string } }).openWorkspaceMessages.catalogRevision()))
      .toMatch(new RegExp(`^pack:en-US:${before + 1}:`));

    // The second administrator's version is older now: theirs is refused, nothing of it is published.
    await addText(second, LEAD, "Words that arrive too late.");
    await second.getByRole("button", { name: "Publish", exact: true }).click();
    await expect(second.getByRole("alert")).toContainText("Read it again before publishing");
  } finally {
    await second.close();
  }

  // The organization's text shows before the release's.
  await page.goto("/#/admin/p/localization.packs");
  await expect(page.getByText("Texts chosen by Harbor for its people.")).toBeVisible();

  // A second version, then the first published again as a third.
  await page.goto("/#/admin/p/localization.packs/en-US");
  await addText(page, LEAD, "A second wording.");
  await page.getByRole("button", { name: "Publish", exact: true }).click();
  await expect(page.getByText(`Version ${before + 2} is published.`)).toBeVisible();
  await page.getByRole("button", { name: `Publish version ${before + 1} again` }).click();
  await expect(page.getByText(`Version ${before + 1}’s texts are published again as version ${before + 3}.`)).toBeVisible();
  await expect(page.getByRole("table", { name: "Versions" }).getByRole("row").nth(1)).toContainText(`restores version ${before + 1}`);
  await page.goto("/#/admin/p/localization.packs");
  await expect(page.getByText("Texts chosen by Harbor for its people.")).toBeVisible();
});

test("keeps a draft being typed when the language changes right after the page loads (GAT-11, GLB-026)", async ({ page, request }) => {
  await page.goto("/#/admin/p/localization.packs/en-US");
  await expect(page.getByRole("heading", { name: /English/ })).toBeVisible();
  const text = page.getByRole("textbox", { name: "Text", exact: true });
  await text.fill("A draft nobody saved");
  // The person chooses Chinese elsewhere; this page learns of it when it is focused again.
  await setLanguage(request, "zh-CN");
  await page.evaluate(() => window.dispatchEvent(new Event("focus")));
  await expect(page.locator("html")).toHaveAttribute("lang", "zh-CN");
  await expect(page.getByRole("heading", { name: "覆盖情况" })).toBeVisible();
  await expect(page.getByRole("textbox", { name: "文本", exact: true })).toHaveValue("A draft nobody saved");

  // Two reads in a row, the later one in English: the earlier answer never wins over it.
  await setLanguage(request, "en-US");
  await page.evaluate(() => { window.dispatchEvent(new Event("focus")); window.dispatchEvent(new Event("focus")); });
  await expect(page.locator("html")).toHaveAttribute("lang", "en-US");
  await expect(page.getByRole("heading", { name: "Coverage", exact: true })).toBeVisible();
  await expect(page.getByRole("textbox", { name: "Text", exact: true })).toHaveValue("A draft nobody saved");
});

test("pack findings follow the display language and keep technical details (GLB-021, GAT-11)", async ({ page, request }) => {
  await page.goto("/#/admin/p/localization.packs/en-US");
  await expect(page.getByRole("heading", { name: "Coverage", exact: true })).toBeVisible();
  await addText(page, LEAD, "<b>{extra}</b>");
  await page.getByRole("button", { name: "Publish", exact: true }).click();
  const findings = page.locator(".lp-findings");
  await expect(findings).toContainText("The arguments differ from the source text.");
  await expect(findings).toContainText("+extra");
  await expect(findings).toContainText("<b> </b>");
  await expect(findings.locator("b")).toHaveCount(0);

  for (const [locale, message] of [["zh-CN", "参数与原文不一致。"], ["de-DE", "Die Argumente weichen vom Ausgangstext ab."]]) {
    await setLanguage(request, locale);
    await page.evaluate(() => window.dispatchEvent(new Event("focus")));
    await expect(page.locator("html")).toHaveAttribute("lang", locale);
    await expect(findings).toContainText(message);
    await expect(findings).toContainText(LEAD);
    await expect(findings).toContainText("+extra");
    await expect(findings).not.toContainText("The arguments differ");
  }
  await page.locator('input[type="file"]').setInputFiles({ name: "pack.json", mimeType: "application/json", buffer: Buffer.from("{") });
  await expect(page.getByRole("alert")).toContainText("Die Datei ist kein Sprachpaket für en-US.");
});

test("the entire downloaded catalog fits a single pack validation (GLB-023)", async ({ page, request }) => {
  await page.goto("/#/admin/p/localization.packs/en-US");
  const pending = page.waitForEvent("download");
  await page.getByRole("button", { name: "Download all texts" }).click();
  const chunks: Buffer[] = [];
  for await (const chunk of await (await pending).createReadStream()) chunks.push(chunk as Buffer);
  const draft = JSON.parse(Buffer.concat(chunks).toString()) as { locale: string; entries: Record<string, { source: string; text: string }> };
  expect(draft.locale).toBe("en-US");
  expect(draft.entries[LEAD].source).toBeTruthy();
  for (const entry of Object.values(draft.entries)) entry.text = entry.source;
  const response = await capability(request, "localization.catalog.validate", draft);
  expect(response.ok()).toBeTruthy();
  expect(await response.json()).toMatchObject({ valid: true, entries: Object.keys(draft.entries).length, problems: [] });
});
