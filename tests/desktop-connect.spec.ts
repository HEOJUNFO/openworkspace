import { createHash, randomBytes } from "node:crypto";
import { createServer, type Server } from "node:http";
import type { AddressInfo } from "node:net";
import { expect, test, type Page } from "@playwright/test";
import { api, call, closeAccounts, organizationName, PAGE, prepareAccounts, setAccountLanguage, visit } from "./support/accounts";
import { expectContrast } from "./support/contrast";

/*
 * The page's half of connecting the desktop client (DT1; apps/desktop/DESIGN.md, DAT-01 to DAT-04), on the server with
 * accounts. A small server on this computer stands in for the client: it listens where the client would, takes the
 * browser's answer and sends it back to the page. What the server holds is in apps/api/src/desktop.test.ts.
 */

let accounts: Page[];
let desktop: Server;
let port: number;
let answers: URL[] = [];

test.beforeAll(async ({ browser }) => {
  desktop = createServer((request, response) => {
    const address = new URL(request.url!, `http://${request.headers.host}`);
    if (address.pathname === "/connected") answers.push(address);
    response.writeHead(302, { Location: `${PAGE}/#/desktop?ended=${address.searchParams.has("code") ? "connected" : "declined"}` }).end();
  });
  await new Promise<void>((done) => desktop.listen(0, "127.0.0.1", done));
  port = (desktop.address() as AddressInfo).port;
  accounts = await prepareAccounts(browser, "Grace Hopper");
});
test.afterAll(async () => {
  await closeAccounts(accounts ?? []);
  await new Promise((done) => desktop.close(done));
});
test.beforeEach(() => { answers = []; });

function ask(device = "Grace's laptop") {
  const verifier = randomBytes(32).toString("base64url"), state = randomBytes(16).toString("base64url");
  const query = new URLSearchParams({ challenge: createHash("sha256").update(verifier).digest("base64url"), state, port: String(port), device });
  return { verifier, state, route: `#/desktop?${query}` };
}
/** What a workspace that gives the client out answers. The server's half is in apps/api/src/desktop-release.test.ts. */
async function giveOut(page: Page) {
  const entry = (system: string, arch: string, kind: string) => ({ name: `open-workspace-0.2.0-${system}-${arch}.${kind}`, system, arch, kind, size: 48_000_000, sha256: "a".repeat(64) });
  const manifest = JSON.stringify({
    product: "open-workspace-desktop", version: "0.2.0",
    packages: [entry("macos", "aarch64", "dmg"), entry("macos", "x86_64", "dmg"), entry("windows", "x86_64", "exe"), entry("linux", "x86_64", "deb"), entry("linux", "x86_64", "tar.gz")],
  });
  await page.route(api("desktop/release"), (route) => route.fulfill({ json: { manifest } }));
}
/** The exchange as the desktop makes it: from no browser. */
const exchange = async (code: string, verifier?: string) => await fetch(api("desktop/session"), {
  method: "POST", headers: { "Content-Type": "application/json", "User-Agent": "OpenWorkspaceDesktop/0.1.0" },
  body: JSON.stringify({ code, ...(verifier ? { verifier } : {}), client: { version: "0.1.0", system: "linux" } }),
});

test("Grace answers a computer that asks, and the desktop is signed in as her (DAT-01, DAT-02)", async () => {
  const [, grace] = accounts;
  await grace.setViewportSize({ width: 1440, height: 900 });
  await visit(grace, "#/files");
  await grace.getByRole("button", { name: /^Account: Grace Hopper/ }).click();
  await expect(grace.getByRole("button", { name: "Sign out" })).toBeVisible();
  // No desktop was connected from this browser, so there is none to open a place in.
  await expect(grace.getByRole("button", { name: "Open in the desktop app" })).toHaveCount(0);

  const declined = ask();
  await visit(grace, declined.route);
  await expect(grace.getByRole("heading", { name: "Connect this computer?" })).toBeVisible();
  await expect(grace.getByText("grace@example.com")).toBeVisible();
  await expect(grace.getByLabel("Organization")).toHaveText(await organizationName(grace));
  await expect(grace.getByLabel("Computer")).toHaveText("Grace's laptop");
  await grace.getByRole("button", { name: "Cancel" }).click();
  await expect(grace.getByRole("heading", { name: "This computer was not connected" })).toBeVisible();
  expect([answers[0].searchParams.get("error"), answers[0].searchParams.get("state"), answers[0].searchParams.has("code")]).toEqual(["declined", declined.state, false]);

  const asked = ask();
  await visit(grace, asked.route);
  await grace.getByRole("button", { name: "Connect", exact: true }).click();
  await expect(grace.getByRole("heading", { name: "This computer is connected" })).toBeVisible();
  expect(answers).toHaveLength(2);
  expect(answers[1].searchParams.get("state")).toBe(asked.state);
  const connected = await exchange(answers[1].searchParams.get("code")!, asked.verifier);
  expect(connected.status).toBe(200);
  const cookie = connected.headers.get("set-cookie")!.split(";")[0];
  const session = await (await fetch(api("session"), { headers: { Cookie: cookie, "User-Agent": "OpenWorkspaceDesktop/0.1.0" } })).json();
  expect(session.principal.user.email).toBe("grace@example.com");

  // An address that lacks a part asks nothing.
  await visit(grace, "#/desktop?port=80&state=short");
  await expect(grace.getByRole("alert")).toHaveText("This address is not complete. Start again from the desktop app.");
  await expect(grace.getByRole("button", { name: "Connect", exact: true })).toHaveCount(0);
});

test("The account menu opens the place on the screen in the desktop, and says why it cannot (DAT-03, DAT-04)", async () => {
  const [hedy, grace] = accounts;
  await grace.setViewportSize({ width: 1440, height: 900 });
  await visit(grace, "#/files");
  await grace.evaluate(() => localStorage.setItem("ow.desktop.connected", "yes"));
  await visit(grace, "#/files");
  const open = async () => {
    await grace.getByRole("button", { name: /^Account: Grace Hopper/ }).click();
    const entry = grace.getByRole("button", { name: "Open in the desktop app" });
    await entry.hover();
    await expectContrast(entry.locator(".account-row-label"));
    const answered = grace.waitForResponse(api("desktop/code"));
    await entry.click();
    return await answered;
  };
  const link = new URL((await (await open()).json() as { address: string }).address);
  expect(`${link.protocol}//${link.host}`).toBe("open-workspace://connect");
  expect(link.searchParams.get("server")).toBe(PAGE);
  expect(link.searchParams.get("account")).toBe("grace@example.com");
  expect(link.searchParams.get("open")).toMatch(/^#\/files/);
  await expect(grace.getByRole("status").filter({ hasText: "Opening the desktop app." })).toBeVisible();
  expect((await exchange(link.searchParams.get("code")!)).status).toBe(200);

  const key = "identity.desktopAccess";
  type Listed = { key: string; own?: { version: number } }[];
  const own = async () => (await call<Listed>(hedy, "admin.setting.list", { scope: "organization" })).find((entry) => entry.key === key)?.own?.version ?? 0;
  const before = await own();
  await call(hedy, "admin.setting.change", { key, value: false, expectedVersion: before });
  try {
    await visit(grace, "#/files");
    expect((await open()).status()).toBe(403);
    await expect(grace.getByRole("alert").filter({ hasText: "Your organization does not allow the desktop app." })).toBeVisible();
  } finally {
    await call(hedy, "admin.setting.change", { key, value: true, expectedVersion: await own() });
  }
});

test("The page reads in both languages, in both packs, in light and dark, on a desktop and a phone", async ({}, testInfo) => {
  const [, grace] = accounts;
  const words = { "en-US": ["Connect this computer?", "Connect", "Cancel"], "zh-CN": ["\u8fde\u63a5\u8fd9\u53f0\u7535\u8111\uff1f", "\u8fde\u63a5", "\u53d6\u6d88"] } as const;
  try {
    for (const [language, [title, connect, cancel]] of Object.entries(words)) {
      await setAccountLanguage(grace, language);
      for (const pack of ["google", "slack"]) for (const colorScheme of ["light", "dark"] as const) for (const width of [1440, 390]) {
        await grace.emulateMedia({ colorScheme });
        await grace.setViewportSize({ width, height: 844 });
        await visit(grace, `?pack=${pack}${ask().route}`);
        await expect(grace.getByRole("heading", { name: title })).toBeVisible();
        const accept = grace.getByRole("button", { name: connect, exact: true });
        await accept.hover();
        for (const part of [accept, grace.getByRole("button", { name: cancel, exact: true }), grace.locator(".consent-scopes li").first(), grace.locator(".consent-note")]) {
          await expect(part).toBeVisible();
          await expectContrast(part);
        }
        expect(await grace.evaluate(() => document.documentElement.scrollWidth <= innerWidth)).toBe(true);
        await grace.screenshot({ path: testInfo.outputPath(`${pack}-${language}-${colorScheme}-${width}.png`) });
      }
    }
  } finally {
    await setAccountLanguage(grace, "en-US");
    await grace.emulateMedia({ colorScheme: "light" });
  }
});

test("The page offers the client for the computer it is on, in both languages and packs (DAT-26)", async ({}, testInfo) => {
  const [, grace] = accounts;
  const words = {
    "en-US": ["Get the desktop app", /^(Mac with|Windows|Debian or Ubuntu)/, "For other computers", "It is installed already: open it"],
    "zh-CN": ["\u83b7\u53d6\u684c\u9762\u5e94\u7528", /Mac|Windows|Debian/, "\u5176\u4ed6\u7535\u8111", "\u5df2\u7ecf\u5b89\u88c5\uff1a\u76f4\u63a5\u6253\u5f00"],
  } as const;
  await grace.setViewportSize({ width: 1440, height: 900 });
  await visit(grace, "#/files");
  await grace.evaluate(() => localStorage.removeItem("ow.desktop.connected"));
  try {
    // Without a release there is nothing to offer, and the page says so.
    await visit(grace, "#/desktop");
    await expect(grace.getByText("This workspace gives out no desktop app yet.")).toBeVisible();
    await giveOut(grace);
    for (const [language, [title, own, others, installed]] of Object.entries(words)) {
      await setAccountLanguage(grace, language);
      for (const pack of ["google", "slack"]) for (const colorScheme of ["light", "dark"] as const) for (const width of [1440, 390]) {
        await grace.emulateMedia({ colorScheme });
        await grace.setViewportSize({ width, height: 844 });
        await visit(grace, `?pack=${pack}#/desktop`);
        await expect(grace.getByRole("heading", { name: title })).toBeVisible();
        const first = grace.locator(".sign-in-ways a").first();
        await expect(first).toHaveText(own);
        expect(await first.getAttribute("href")).toMatch(/^\/workspace-api\/desktop\/packages\/open-workspace-0\.2\.0-/);
        await expect(grace.locator(".sign-in-ways a")).toHaveCount(5);
        await first.hover();
        for (const part of [first, first.locator(".desktop-package-size"), grace.getByRole("heading", { name: others }), grace.locator(".sign-in-ways a").last(), grace.getByRole("button", { name: installed })]) await expectContrast(part);
        expect(await grace.evaluate(() => document.documentElement.scrollWidth <= innerWidth)).toBe(true);
        await grace.screenshot({ path: testInfo.outputPath(`get-${pack}-${language}-${colorScheme}-${width}.png`), fullPage: true });
      }
    }
    await setAccountLanguage(grace, "en-US");
    await grace.setViewportSize({ width: 1440, height: 900 });
    // The menu leads there until a computer was connected from this browser.
    await visit(grace, "#/files");
    await grace.getByRole("button", { name: /^Account: Grace Hopper/ }).click();
    await grace.getByRole("link", { name: "Get the desktop app" }).click();
    await expect(grace.getByRole("heading", { name: "Get the desktop app" })).toBeVisible();
  } finally {
    await grace.unroute(api("desktop/release"));
    await setAccountLanguage(grace, "en-US");
    await grace.emulateMedia({ colorScheme: "light" });
  }
});
