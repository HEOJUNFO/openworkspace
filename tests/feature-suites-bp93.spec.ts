import { expect, test } from "@playwright/test";
import { expandAdmin } from "./support/admin";
import { openWorkspaceDatabase } from "../platform/database/src/open.ts";
import { CORE, freshServer, makeAdministrator, skipStarterPack } from "./support/first-run.ts";

test("BP93: Project creation policy stays available without the retired register", async ({ page }) => {
  test.setTimeout(150_000);
  const server = await freshServer(
    `${CORE},files,drive,chat,projects,notifications`,
    "off",
  );
  const db = await openWorkspaceDatabase(server.databaseUrl ? "postgres" : "sqlite", {
    directory: server.data,
    url: server.databaseUrl,
  });

  const call = async <T = Record<string, unknown>>(name: string, data: object): Promise<T> => {
    const response = await page.request.post(`${server.origin}/workspace-api/capabilities/${name}`, {
      headers: { origin: server.origin },
      data,
    });
    const body = await response.json();
    expect(response.status(), `${name}: ${JSON.stringify(body)}`).toBe(200);
    return body as T;
  };

  try {
    await page.setViewportSize({ width: 1440, height: 900 });
    await page.goto(server.link);
    await makeAdministrator(page);
    await expect(page.getByRole("heading", { name: "The administrator and the organization" })).toHaveCount(0);
    await expect.poll(() => db.accounts.hasAdministratorSignIn()).toBe(true);
    const cleanSlate = page.getByRole("button", { name: "Continue with Clean Slate" });
    if (await cleanSlate.isVisible({ timeout: 2_000 }).catch(() => false)) {
      await skipStarterPack(page);
    }

    const session = (await (await page.request.get(`${server.origin}/workspace-api/session`)).json()) as {
      modelsConfigured?: boolean;
      enabledSuites?: string[];
      principal: { user: { id: string }; workspace: { id: string } };
    };
    const userId = session.principal.user.id;
    expect(session.modelsConfigured).toBe(false);
    expect(session.enabledSuites).toEqual(["workspace.core", "automation.flows", "projects.core"]);

    const room = await call<{ id: string }>("chat.conversation.create", {
      kind: "space",
      name: "BP93 Rollout Chat",
      people: [],
    });
    const msg = await call<{ id: string }>("chat.message.send", {
      conversation: room.id,
      text: "Pilot feedback looks great for staged rollout.",
    });

    // -------------------------------------------------------------------------
    // 1. Out-of-the-box defaults: clean Projects UI + clean Chat + clean Admin
    // -------------------------------------------------------------------------
    await page.goto(`${server.origin}/#/projects`);
    await expect(page.getByRole("heading", { name: "My projects", exact: true })).toBeVisible({ timeout: 30_000 });
    await expect(page.locator('a[href="#/projects/records"]')).toHaveCount(0);
    await page.goto(`${server.origin}/#/chat/c/${encodeURIComponent(room.id)}`);
    const chatMsg = page.getByRole("log", { name: "Messages" }).locator(`[id="message-${msg.id}"]`);
    await expect(chatMsg).toBeVisible({ timeout: 20_000 });
    await chatMsg.locator("[data-message-content]").hover();
    await chatMsg.getByRole("button", { name: "More options" }).click();
    await expect(chatMsg.getByTestId("chat-use-as-evidence")).toHaveCount(0);
    await expect(chatMsg.getByTestId("chat-make-decision")).toHaveCount(0);
    await expect(chatMsg.getByTestId("chat-propose-for-decision")).toHaveCount(0);
    await expect(chatMsg.getByTestId("decision-stance-bar")).toHaveCount(0);
    await page.keyboard.press("Escape");

    // Admin console hides the 3 governance pages while showing Feature suites
    await page.goto(`${server.origin}/#/admin/p/workspace.featureSuites`);
    await expect(page.getByTestId("admin-feature-suites-page")).toBeVisible({ timeout: 20_000 });
    await expect(page.getByTestId("feature-suites-no-model-banner")).toBeVisible();
    await expect(page.getByTestId("feature-suite-requires-model-ai.assistant")).toBeVisible();
    await expect(page.getByTestId("feature-suite-toggle-projects.governance")).toHaveCount(0);
    await expect(page.getByTestId("feature-suite-toggle-ai.extraction")).toHaveCount(0);
    const adminNav = page.locator("nav.ad-nav");
    await expect(adminNav.locator('a[href="#/admin/p/authorization.decisionRights"]')).toHaveCount(0);
    await expect(adminNav.locator('a[href="#/admin/p/projects.apps"]')).toHaveCount(0);
    await expect(adminNav.locator('a[href="#/admin/p/projects.reporting"]')).toHaveCount(0);

    // Creation policy remains available to administrators.
    await expandAdmin(page, "Apps", "Automation & projects");
    const projectsSettings = adminNav.locator('a[href="#/admin/p/projects.settings"]');
    await expect(adminNav.locator('a[href="#/admin/projects"]')).toHaveCount(0);
    await projectsSettings.click();
    await expect(page.getByTestId("goal-policy-mode-everyone")).toBeChecked();
    await page.getByTestId("goal-policy-mode-scoped").check();
    await page.getByTestId(`goal-policy-user-${userId}`).check();
    await page.getByTestId("goal-policy-save-btn").click();
    await expect(page.getByText("Project creation policy saved.")).toBeVisible();
    await page.reload();
    await expect(page.getByTestId(`goal-policy-user-${userId}`)).toBeChecked();
    await page.goto(`${server.origin}/#/admin/p/workspace.featureSuites`);

    const stanceReads: string[] = [];
    page.on("request", request => {
      if (/stance-proposals|projects\.stance\.list/.test(request.url())) stanceReads.push(request.url());
    });
    await page.goto(`${server.origin}/#/chat/c/${encodeURIComponent(room.id)}`);
    await expect(chatMsg).toBeVisible({ timeout: 20_000 });
    await chatMsg.locator("[data-message-content]").hover();
    await chatMsg.getByRole("button", { name: "More options" }).click();
    await expect(chatMsg.getByTestId("chat-propose-for-decision")).toHaveCount(0);
    await expect(chatMsg.getByTestId("chat-make-decision")).toHaveCount(0);
    await expect(chatMsg.getByTestId("decision-stance-bar")).toHaveCount(0);
    expect(stanceReads).toEqual([]);
    await page.screenshot({ path: test.info().outputPath("chat-menu.png"), animations: "disabled" });
    await page.keyboard.press("Escape");

    await page.goto(`${server.origin}/#/admin/p/workspace.featureSuites`);
    await expect(page.getByTestId("admin-feature-suites-page")).toBeVisible({ timeout: 20_000 });
    const coreToggle = page.getByTestId("feature-suite-toggle-projects.core");
    await expect(coreToggle).toBeChecked();
    await coreToggle.click();
    await page.getByRole("dialog").getByRole("button", { name: /Confirm disabling/ }).click();
    await expect(coreToggle).not.toBeChecked({ timeout: 15_000 });
    await expect(adminNav.locator('a[href="#/admin/p/authorization.decisionRights"]')).toHaveCount(0);

    // App Launcher no longer shows Projects
    await page.getByRole("button", { name: "Apps" }).click();
    await expect(page.locator('.apps-group-grid a[href="#/projects"]')).toHaveCount(0);
    await page.keyboard.press("Escape");

    // Chat hides the project action when Projects is disabled.
    await page.goto(`${server.origin}/#/chat/c/${encodeURIComponent(room.id)}`);
    await expect(chatMsg).toBeVisible({ timeout: 20_000 });
    await chatMsg.locator("[data-message-content]").hover();
    await chatMsg.getByRole("button", { name: "More options" }).click();
    await expect(chatMsg.getByTestId("chat-use-as-evidence")).toHaveCount(0);
    await expect(chatMsg.getByTestId("chat-make-decision")).toHaveCount(0);
    await expect(chatMsg.getByTestId("chat-propose-for-decision")).toHaveCount(0);

    const { preferences } = await call<{ preferences: { uiLocale: { version: number } } }>("localization.preferences.get", {});
    await call("localization.preferences.update", { changes: { uiLocale: { value: "ar-SA", expectedVersion: preferences.uiLocale.version } } });
    await page.goto(server.origin + "/#/admin/p/workspace.featureSuites");
    await page.reload();
    await expect(page.locator("html")).toHaveAttribute("dir", "rtl");
    await expect(coreToggle).toHaveAccessibleName("تفعيل المشاريع");
    const core = page.getByTestId("feature-suite-card-workspace.core");
    await expect(core).toContainText("مساحات التخزين المشتركة ومحررات Office");
    await expect(core.getByText("workspace.core", { exact: true })).toHaveAttribute("dir", "ltr");
    await expect(page.getByTestId("feature-suite-card-ai.operations")).toContainText("LLMOps");
  } finally {
    await db.close();
    await server.stop();
  }
});
