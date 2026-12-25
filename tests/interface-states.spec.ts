import { expect, test } from "@playwright/test";
import { contrast } from "../interfaces/tools/tokens.mjs";
import { colors, expectContrast } from "./support/contrast";
import { expectSingleFocusRing, openAccountSettings, saved, tool } from "./support/workspace";

for (const pack of ["google", "slack"]) {
  test(`${pack} keeps search hints readable on hover and focus across palettes`, async ({ page }) => {
    test.slow();
    for (const [route, field] of [
      ["workbench", page.getByRole("searchbox", { name: "Search workspace content" })],
      ["files", page.getByRole("searchbox", { name: "Search in Drive" })],
      ["chat", page.getByRole("searchbox", { name: "Search in chat" })],
      ["calendar", page.getByRole("combobox", { name: "Search for people" })],
    ] as const) {
      await page.goto(`/?pack=${pack}#/${route}`);
      await expect(field).toHaveValue("");
      for (const palette of pack === "slack" ? ["blue", "slate", "emerald", "plum"] : ["default"]) {
        for (const theme of ["light", "dark"]) {
          await page.evaluate(({ theme, palette }) => {
            document.documentElement.dataset.theme = theme;
            if (palette === "blue" || palette === "default") delete document.documentElement.dataset.palette;
            else document.documentElement.dataset.palette = palette;
          }, { theme, palette });
          await field.hover();
          await expectContrast(field, 4.5, "::placeholder");
          await field.focus();
          await expectContrast(field, 4.5, "::placeholder");
          await field.blur();
        }
      }
    }
  });

  test(`${pack} keeps the enabled comment button readable in Docs`, async ({ page, request }) => {
    test.slow();
    const text = "Review this paragraph";
    const { id } = await tool(request, "office_document_create", { kind: "doc", name: "Review", text });
    await page.goto(`/?pack=${pack}#/file/${id}`);
    await saved(page, 60_000);
    await page.locator(".univer-host canvas:visible").last().click({ position: { x: 550, y: 100 } });
    for (const _ of text) await page.keyboard.press("ArrowLeft");
    for (const _ of "Review") await page.keyboard.press("Shift+ArrowRight");
    await page.getByRole("button", { name: "Insert comment", exact: true }).click();
    const submit = page.getByRole("button", { name: "Comment", exact: true });
    await expect(submit).toBeVisible();
    await page.keyboard.type("Check the figures");
    await expect(submit).toBeEnabled();
    for (const theme of ["light", "dark"]) {
      await page.evaluate(value => { document.documentElement.dataset.theme = value; }, theme);
      await submit.hover();
      await expectContrast(submit);
    }
  });

  test(`${pack} keeps recent form titles readable on hover regardless of accent`, async ({ page, request }) => {
    const titles = [];
    for (const accentColor of ["#673ab7", "#e37400"]) {
      const title = `Survey ${accentColor} ${Date.now()}`;
      await tool(request, "forms_form_create", { title, theme: { accentColor } });
      titles.push(title);
    }
    await page.goto(`/?pack=${pack}#/forms`);
    for (const theme of ["light", "dark"]) {
      await page.evaluate(value => { document.documentElement.dataset.theme = value; }, theme);
      for (const title of titles) {
        const link = page.getByRole("link", { name: title, exact: true });
        await link.hover();
        await expectContrast(link);
      }
    }
  });

  test(`${pack} keeps the close icon visible on a form's publication notice`, async ({ page, request }) => {
    const { id } = await tool(request, "forms_form_create", { title: "Event survey", templateId: "event-registration" });
    await page.goto(`/?pack=${pack}#/forms/${id}`);
    await page.getByRole("button", { name: "Publish", exact: true }).click();
    await page.getByRole("button", { name: "Publish form", exact: true }).click();
    const close = page.getByRole("status").filter({ hasText: "Form published." }).getByRole("button", { name: "Close" });
    for (const theme of ["light", "dark"]) {
      await page.evaluate(value => { document.documentElement.dataset.theme = value; }, theme);
      await close.hover();
      await expectContrast(close.locator("svg"), 3);
    }
  });

  test(`${pack} keeps the primary action readable in notification details`, async ({ page, request }) => {
    const title = "Check delivery " + Date.now();
    const { ids } = await tool(request, "notifications_attention_create", {
      kind: "admin.incident.open", title, level: "P1", decision: true,
      actions: [{ id: "confirm", label: "Approve fix", capability: "notifications.attention.act", fingerprint: title, primary: true }],
    });
    try {
      await page.goto(`/?pack=${pack}#/notifications`);
      await page.getByRole("link").filter({ hasText: title }).click();
      const primary = page.getByTestId("attention-detail-panel").getByRole("button", { name: "Approve fix" });
      for (const theme of ["light", "dark"]) {
        await page.evaluate(value => { document.documentElement.dataset.theme = value; }, theme);
        await primary.hover();
        await expectContrast(primary);
      }
    } finally {
      await tool(request, "notifications_notification_remove", { ids });
    }
  });

  test(`${pack} keeps a task's hover handle and completed due label readable`, async ({ page, request }) => {
    const title = "Check figures " + Date.now();
    const task = await tool(request, "todos_item_create", { title, due: "2037-11-26" });
    await page.goto(`/?pack=${pack}#/tasks`);
    const row = page.getByRole("listitem").filter({ has: page.getByRole("button", { name: title, exact: true }) });
    for (const theme of ["light", "dark"]) {
      await page.evaluate(value => { document.documentElement.dataset.theme = value; }, theme);
      await row.hover();
      await expectContrast(row.locator(".cal-todo-grip svg"), 3);
    }
    await tool(request, "todos_item_complete", { item: task.id });
    await page.goto(`/?pack=${pack}#/calendar/week/2037-11-26`);
    const label = page.getByRole("button", { name: "Due: " + title, exact: false });
    await expect(label).toHaveAccessibleName(/completed$/);
    for (const theme of ["light", "dark"]) {
      await page.evaluate(value => { document.documentElement.dataset.theme = value; }, theme);
      await label.hover();
      await expectContrast(label);
      await expectContrast(label.locator(".cal-due-word"));
    }
  });

  test(`${pack} keeps selected appearance controls highlighted when hovered`, async ({ page }) => {
    await page.goto(`/?pack=${pack}#/workbench`);
    await openAccountSettings(page);
    const selected = [page.getByRole("group", { name: "Theme", exact: true }).getByRole("button", { pressed: true })];
    if (pack === "slack") {
      selected.push(page.getByRole("radiogroup", { name: "Palette" }).getByRole("radio", { checked: true }));
    }
    for (const theme of ["light", "dark"]) {
      await page.evaluate(value => { document.documentElement.dataset.theme = value; }, theme);
      for (const control of selected) {
        await page.mouse.move(1, 1);
        await expect(control).toBeVisible();
        const idle = await colors(control, true);
        await control.hover();
        await expectContrast(control.locator("span").last());
        expect(await colors(control, true)).toEqual(idle);
      }
    }
  });

  test(`${pack} keeps Drive suggestion filters readable on hover and while open`, async ({ page }) => {
    await page.goto(`/?pack=${pack}#/files`);
    await page.getByRole("searchbox", { name: "Search in Drive" }).fill("Report");
    const filters = page.getByTestId("drive-search-suggestions").getByRole("group", { name: "Search filters" });
    const type = filters.getByRole("button", { name: "Type", exact: true });
    for (const theme of ["light", "dark"]) {
      await page.evaluate(value => { document.documentElement.dataset.theme = value; }, theme);
      await type.hover();
      await expectContrast(type);
    }
    await type.click();
    await expect(type).toHaveAttribute("aria-expanded", "true");
    await page.mouse.move(1, 1);
    await expectContrast(type);
  });

  test(`${pack} keeps Drive advanced search hints and actions readable on hover`, async ({ page }) => {
    await page.goto(`/?pack=${pack}#/files`);
    await page.getByRole("search").getByRole("button", { name: "Advanced search" }).click();
    const dialog = page.getByRole("dialog", { name: "Advanced search" });
    const field = dialog.getByLabel("Item name");
    const submit = dialog.getByRole("button", { name: "Search", exact: true });
    const close = dialog.getByRole("button", { name: "Close" });
    for (const theme of ["light", "dark"]) {
      await page.evaluate(value => { document.documentElement.dataset.theme = value; }, theme);
      await field.hover();
      await expectContrast(field, 4.5, "::placeholder");
      await submit.hover();
      await expectContrast(submit);
      await close.hover();
      await expectContrast(close.locator("svg"), 3);
    }
  });

  test(`${pack} keeps the duplicate contact count readable in the navigation`, async ({ page }) => {
    await page.route("**/capabilities/contacts.contact.duplicates.all", route => route.fulfill({
      json: { pairs: [{ primary: { id: "first" }, duplicate: { id: "second" } }] },
    }));
    await page.goto(`/?pack=${pack}#/contacts`);
    const merge = page.getByRole("button", { name: /^Merge & fix/ });
    const count = merge.getByText("1", { exact: true });
    await expect(count).toBeVisible();
    for (const theme of ["light", "dark"]) {
      await page.evaluate(value => { document.documentElement.dataset.theme = value; }, theme);
      await page.mouse.move(1, 1);
      await expectContrast(count);
      await merge.hover();
      await expectContrast(count);
    }
  });

  test(`${pack} keeps the whole metric highlighted and its labels readable on hover`, async ({ page }) => {
    await page.goto(`/?pack=${pack}#/workbench`);
    const overview = page.getByRole("region", { name: "Personal overview" });
    const metrics = overview.getByRole("button", { name: /Tasks completed|Scheduled events|File activity|Mail in and out|Chats I posted in|Approval actions/ });
    await expect(metrics).toHaveCount(6);
    for (const theme of ["light", "dark"]) {
      await page.evaluate(value => { document.documentElement.dataset.theme = value; }, theme);
      for (const metric of await metrics.all()) {
        await metric.hover();
        expect((await colors(metric)).fill.alpha).toBe(0);
        expect((await colors(metric.locator(".."))).fill.alpha).toBe(1);
        await expectContrast(metric);
        await expectContrast(metric.locator("strong"));
        await expectContrast(metric.locator("svg").first(), 3);
      }
      const open = overview.getByRole("button", { name: /^\d+ open$/ });
      await open.hover();
      expect((await colors(open)).fill.alpha).toBe(0);
      await expectContrast(open);
    }
  });

  test(`${pack} keeps gallery and workspace search actions readable on hover`, async ({ page }) => {
    for (const [route, name] of [["forms", "Template gallery"], ["copilot/search", "Search"]]) {
      await page.goto(`/?pack=${pack}#/${route}`);
      const surface = route === "forms" ? page : page.getByRole("region", { name: "Search workspace content" });
      const button = surface.getByRole("button", { name, exact: true });
      await expect(button).toBeVisible();
      for (const theme of ["light", "dark"]) {
        await page.mouse.move(0, 0);
        await page.evaluate(value => { document.documentElement.dataset.theme = value; }, theme);
        await button.hover();
        await expectContrast(button);
      }
    }
  });

  test(`${pack} retains filled actions and selected controls on hover in both themes`, async ({ page }) => {
    for (const { route, name, selected, icon } of [
      { route: "projects", name: "New project" },
      { route: "contacts", name: "My contacts", selected: true },
      { route: "copilot", name: "New conversation" },
      { route: "admin/p/organization.users", name: /^All users \(/, selected: true },
      { route: "slide", name: "Create new presentation", icon: true },
    ]) {
      await page.setViewportSize({ width: icon ? 390 : 1440, height: 844 });
      await page.goto(`/?pack=${pack}#/${route}`);
      const control = page.getByRole("button", { name, exact: true });
      await expect(control).toBeVisible();
      await page.addStyleTag({ content: "button { transition: none !important }" });
      for (const theme of ["light", "dark"]) {
        await page.mouse.move(0, 0);
        await page.evaluate(value => { document.documentElement.dataset.theme = value; }, theme);
        const initial = await colors(control);
        await control.hover();
        const hovered = await colors(control);
        for (const { ink, fill } of [initial, hovered]) {
          expect(fill.alpha, `${route} ${theme}`).toBe(1);
          expect(contrast(ink, fill), `${route} ${theme}`).toBeGreaterThanOrEqual(icon ? 3 : 4.5);
        }
        if (selected) expect(hovered).toEqual(initial);
      }
    }
  });

  test(`${pack} shows a single focus indicator around composite searches`, async ({ page }) => {
    await page.goto(`/?pack=${pack}#/chat`);
    const chat = page.getByRole("searchbox", { name: "Search in chat" });
    await expectSingleFocusRing(chat);
    if (pack === "slack") {
      await chat.focus();
      await expect(chat.locator("..")).toHaveCSS("outline-color", await chat.evaluate(el => getComputedStyle(el).color));
    }
    await page.goto(`/?pack=${pack}#/help`);
    await expectSingleFocusRing(page.getByRole("searchbox", { name: /Search concepts/ }));
    await page.goto(`/?pack=${pack}#/admin/p/office.document-management`);
    await expectSingleFocusRing(page.getByRole("searchbox", { name: "Search templates" }));
    await page.goto(`/?pack=${pack}#/admin/knowledge`);
    await page.getByRole("button", { name: /Advanced settings · OCR/ }).click();
    await page.getByRole("button", { name: "Add entity type" }).click();
    await expectSingleFocusRing(page.getByRole("searchbox", { name: "Find a term" }));
  });
}
