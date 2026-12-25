import { spawn, type ChildProcess } from "node:child_process";
import { createInterface } from "node:readline";
import { expect, test, type Page } from "@playwright/test";
import type { Desk } from "../platform/core/src/desk";
import { call, closeAccounts, prepareAccounts, sessionUserId, visit } from "./support/accounts";

// What other people send a person, answered in the widgets of the Workbench desk: messages and mail.
async function arrange(page: Page, ...widgets: [string, string][]) {
  const { version: expectedVersion } = await call<Desk>(page, "workbench.desk.get");
  await call(page, "workbench.desk.update", { widgets: widgets.map(([widget, size]) => ({ widget, size })), expectedVersion });
  await visit(page, "#/workbench?view=desk");
}
async function everyones(page: Page) {
  const { version: expectedVersion, isDefault } = await call<Desk>(page, "workbench.desk.get");
  if (!isDefault) await call(page, "workbench.desk.restore", { version: 0, expectedVersion });
}
const tile = (page: Page, id: string) => page.locator(`[data-widget="${id}"]`);
/** As when the person returns to a page they left for a while: the widgets read again. */
const refreshed = (page: Page) => page.evaluate(() => {
  const now = Date.now;
  Date.now = () => now() + 130_000;
  document.dispatchEvent(new Event("visibilitychange"));
  Date.now = now;
});
const undo = (page: Page) => page.getByRole("button", { name: "Undo", exact: true }).click();

test("a message is answered and marked as read in the chat tile, and both can be undone", async ({ browser }) => {
  const accounts = await prepareAccounts(browser, "Ada Lovelace", "Grace Hopper");
  const [, ada, grace] = accounts;
  const stamp = Date.now();
  type Message = { id: string; text: string; removed?: boolean };
  type Conversation = { id: string; unread: number };
  try {
    const { id: conversation } = await call<Conversation>(ada, "chat.conversation.create", { kind: "direct", people: [await sessionUserId(grace)] });
    const said = async () => (await call<{ messages: Message[] }>(grace, "chat.message.list", { conversation, limit: 10 })).messages.filter(({ removed }) => !removed).map(({ text }) => text);
    const unread = async () => (await call<Conversation[]>(ada, "chat.conversation.list", { limit: 50 })).find(({ id }) => id === conversation)!.unread;
    const asked = `Which features make the cut? ${stamp}`, answer = `The first two. ${stamp}`;
    await call(grace, "chat.message.send", { conversation, text: asked });
    await arrange(ada, ["chat.messages", "medium"]);
    const chat = tile(ada, "chat.messages");

    await chat.getByRole("button", { name: "Mark Grace Hopper as read" }).click();
    await expect.poll(unread).toBe(0);
    await undo(ada);
    await expect.poll(unread).toBeGreaterThan(0);

    await chat.getByRole("button", { name: asked }).click();
    await chat.getByRole("textbox", { name: "Reply to Grace Hopper" }).fill(answer);
    await ada.keyboard.press("Enter");
    await expect.poll(said).toContain(answer);
    await undo(ada);
    await expect.poll(said).not.toContain(answer);
    // What was taken back stands in the line again, to be put right.
    await expect(chat.getByRole("textbox", { name: "Reply to Grace Hopper" })).toHaveValue(answer);
    await chat.getByRole("link", { name: /Grace Hopper/ }).first().click();
    await expect(ada).toHaveURL(new RegExp(`#/chat/.*${conversation.replace(/[^\w-]/g, ".")}|#/chat/`));
  } finally {
    await everyones(ada).catch(() => {});
    await closeAccounts(accounts);
  }
});

test("what a blocked person writes stays hidden in the chat tile, as in Chat", async ({ browser }) => {
  const accounts = await prepareAccounts(browser, "Ada Lovelace", "Grace Hopper");
  const [, ada, grace] = accounts;
  const stamp = Date.now();
  const direct = (await call<{ id: string }>(ada, "chat.conversation.create", { kind: "direct", people: [await sessionUserId(grace)] })).id;
  try {
    const { id: conversation } = await call<{ id: string }>(ada, "chat.conversation.create", { kind: "space", name: `Shared ${stamp}`, people: [await sessionUserId(grace)] });
    await call(grace, "chat.message.send", { conversation, text: `Unwanted ${stamp}` });
    await call(ada, "chat.message.send", { conversation, text: `Wanted ${stamp}` });
    await call(ada, "chat.preference.update", { conversation: direct, blocked: true });
    await arrange(ada, ["chat.messages", "xlarge"]);
    const chat = tile(ada, "chat.messages");
    await chat.getByRole("button", { name: new RegExp(`Shared ${stamp}`) }).first().click();
    const lines = chat.getByRole("list", { name: new RegExp(`Shared ${stamp}`) });
    await expect(lines).toContainText(`Wanted ${stamp}`);
    await expect(lines).toContainText("Message from a blocked person");
    await expect(chat).not.toContainText(`Unwanted ${stamp}`);
    await expect(lines.getByRole("button", { name: /Grace Hopper/ })).toHaveCount(0);
  } finally {
    await call(ada, "chat.preference.update", { conversation: direct, blocked: false }).catch(() => {});
    await everyones(ada).catch(() => {});
    await closeAccounts(accounts);
  }
});

test("a letter is put away, brought back and answered in the mail tile", async ({ browser }) => {
  test.setTimeout(120_000);
  const accounts = await prepareAccounts(browser, "Ada Lovelace");
  const [hedy, ada] = accounts;
  const subject = "Two questions about your offer " + Date.now();
  const mailbox = "grace@imap.test";
  const allowed = async (value: string[]) => {
    const settings = await call<{ key: string; own?: { version: number } }[]>(hedy, "admin.setting.list", { scope: "organization" });
    await call(hedy, "admin.setting.change", { key: "mail.imap.servers", value, expectedVersion: settings.find(({ key }) => key === "mail.imap.servers")?.own?.version ?? 0 });
  };
  let child: ChildProcess | undefined;
  try {
    // The stand-in for a mail server people already have, as in tests/mail.spec.ts.
    child = spawn(process.execPath, ["tests/support/mail-providers.mjs"], { env: { ...process.env, PORT: "0" }, stdio: ["ignore", "pipe", "inherit"] });
    const line = await new Promise<string>(resolve => createInterface({ input: child!.stdout! }).once("line", resolve));
    const { http, imap, smtp } = JSON.parse(line.slice(line.indexOf("{"))) as { http: string; imap: number; smtp: number };
    const deliver = (from: string, subject: string) => fetch(`${http}/control/deliver`, {
      method: "POST", headers: { "content-type": "application/json" },
      body: JSON.stringify({ provider: "imap", to: mailbox, from, subject, text: "Can we pay in two parts?" }),
    });
    await deliver("buying@example.com", subject);
    await allowed(["127.0.0.1"]);
    const at = (port: number) => ({ host: "127.0.0.1", port, security: "none" });
    await call(ada, "mail.account.imap.add", { address: mailbox, password: "imap-app-password", imap: at(imap), smtp: at(smtp) });
    const letters = async (folder: string) => (await call<{ messages: { subject: string; unread: boolean }[] }>(ada, "mail.message.search", { mailbox, folder })).messages.filter(message => message.subject === subject);

    await arrange(ada, ["mail.inbox", "small"]);
    const mail = tile(ada, "mail.inbox");
    await expect(mail.getByRole("link", { name: subject })).toBeVisible({ timeout: 15_000 });
    // What can be done with the letter shows when the hand or the keyboard comes to it.
    await mail.hover();
    await mail.getByRole("button", { name: `Archive ${subject}` }).click();
    await expect.poll(async () => (await letters("inbox")).length).toBe(0);
    await undo(ada);
    await expect.poll(async () => (await letters("inbox")).length).toBe(1);

    await mail.hover();
    await mail.getByRole("button", { name: "Reply to buying@example.com" }).click();
    const field = mail.getByRole("textbox", { name: "Reply to buying@example.com" });
    await field.fill("Yes, two parts are fine.");
    await mail.getByRole("button", { name: "Send reply" }).click();
    await expect(ada.getByText("Reply sent to buying@example.com")).toBeVisible();
    // Held back for a moment, so that it can still be taken back with its words kept.
    await undo(ada);
    await expect(field).toHaveValue("Yes, two parts are fine.");
    await mail.getByRole("button", { name: "Cancel" }).click();
    await expect.poll(async () => (await letters("inbox"))[0]?.unread).toBe(true);

    // The letter being answered stays, although it leaves the list and a newer one comes.
    await mail.hover();
    await mail.getByRole("button", { name: "Reply to buying@example.com" }).click();
    await field.fill("One moment.");
    const [{ id }] = await letters("inbox");
    await call(ada, "mail.message.move", { mailbox, messages: [id], to: "archive" });
    const newer = "A newer one " + Date.now();
    await deliver("sales@example.com", newer);
    await expect.poll(async () => (await call<{ messages: { subject: string }[] }>(ada, "mail.message.search", { mailbox, folder: "inbox" })).messages.some(message => message.subject === newer)).toBe(true);
    await refreshed(ada);
    await expect(field).toHaveValue("One moment.");
    await mail.getByRole("button", { name: "Cancel" }).click();
    await expect(mail.getByRole("link", { name: newer })).toBeVisible();

    // Replies go where the sender asks for them, and the line says so before anything is sent.
    const listed = "From the list " + Date.now(), everyoneThere = "team@list.example";
    const raw = [`From: ada@list.example`, `Reply-To: ${everyoneThere}`, `To: ${mailbox}`, `Subject: ${listed}`, `Date: ${new Date().toUTCString()}`, `Message-ID: <${Date.now()}@list.example>`, "", "Who can help?", ""].join("\r\n");
    await fetch(`${http}/control/deliver`, { method: "POST", headers: { "content-type": "application/json" }, body: JSON.stringify({ provider: "imap", to: mailbox, raw: Buffer.from(raw).toString("base64") }) });
    await expect.poll(async () => (await call<{ messages: { subject: string }[] }>(ada, "mail.message.search", { mailbox, folder: "inbox" })).messages.some(message => message.subject === listed)).toBe(true);
    await arrange(ada, ["mail.inbox", "large"]);
    await mail.getByRole("button", { name: new RegExp(listed) }).click();
    await mail.getByRole("button", { name: "Reply", exact: true }).click();
    const toList = mail.getByRole("textbox", { name: `Reply to ${everyoneThere}` });
    await expect(mail.locator(".iw-to")).toHaveText(`Reply to ${everyoneThere}`);
    await toList.fill("I can.");
    // Turning to another letter leaves what was written at its own.
    await mail.getByRole("button", { name: new RegExp(newer) }).click();
    await expect(toList).toHaveCount(0);
    await mail.getByRole("button", { name: new RegExp(listed) }).click();
    await expect(toList).toHaveValue("I can.");
    // The first answers of the server are lost on the way. Trying again sends one reply, not two.
    const tries: { send: string; text: string }[] = [];
    let lost = 2;
    await ada.route("**/capabilities/mail.message.reply", async route => {
      tries.push(route.request().postDataJSON() as { send: string; text: string });
      const response = await route.fetch();
      if (lost-- > 0) await route.abort(); else await route.fulfill({ response });
    });
    const send = mail.getByRole("button", { name: "Send reply" });
    for (const count of [1, 2]) {
      await send.click();
      await expect.poll(() => tries.length).toBe(count);
      await expect(send).toBeEnabled();
      await expect(toList).toHaveValue("I can.");
    }
    expect(tries[1]).toEqual(tries[0]);
    // Other words are another reply, so the one that did arrive is taken back first.
    await toList.fill("I can, on Monday.");
    await send.click();
    await expect(ada.getByText(`Reply sent to ${everyoneThere}`)).toBeVisible();
    expect(tries[2].send).not.toBe(tries[0].send);
    const state = async (id: string) => (await call<{ state: string }>(ada, "mail.outbox.get", { mailbox, send: id })).state;
    expect([await state(tries[0].send), await state(tries[2].send)]).toEqual(["cancelled", "waiting"]);
    await undo(ada);
    await expect(toList).toHaveValue("I can, on Monday.");
    expect(await state(tries[2].send)).toBe("cancelled");
    await mail.getByRole("button", { name: "Cancel" }).click();
    await ada.unroute("**/capabilities/mail.message.reply");

    // A prepared answer names everyone who gets it, and keeps what is changed in it.
    // An IMAP server gives no conversations, so the draft is added to the answer, with another id each time, as after a save.
    let reads = 0;
    await ada.route("**/capabilities/mail.thread.get", async route => {
      const response = await route.fetch();
      const answer = await response.json() as { messages: object[] };
      answer.messages.push({ ...answer.messages[0], id: `draft-${++reads}`, draft: true, from: mailbox, to: ["sales@example.com"], cc: ["boss@example.com"], bcc: [], text: "Thank you." });
      await route.fulfill({ response, json: answer });
    });
    await arrange(ada, ["mail.inbox", "large"]);
    const everyone = "Reply to sales@example.com, boss@example.com";
    const prepared = mail.getByRole("textbox", { name: everyone });
    await expect(prepared).toHaveValue("Thank you.", { timeout: 15_000 });
    await expect(mail.locator(".iw-to")).toHaveText(everyone);
    await prepared.fill("Thank you, Ada.");
    await deliver("late@example.com", "The latest one " + Date.now());
    await expect.poll(async () => (await call<{ messages: { from: string }[] }>(ada, "mail.message.search", { mailbox, folder: "inbox" })).messages.some(({ from }) => from.includes("late@"))).toBe(true);
    await refreshed(ada);
    await expect(mail.getByRole("button", { name: /The latest one/ })).toBeVisible();
    await expect(prepared).toHaveValue("Thank you, Ada.");
    // Cancelling gives the prepared words back.
    await mail.getByRole("button", { name: "Cancel" }).click();
    await expect(mail.getByRole("textbox")).toHaveValue("Thank you.");
  } finally {
    await everyones(ada).catch(() => {});
    await call(ada, "mail.account.remove", { address: mailbox }).catch(() => {});
    await allowed([]).catch(() => {});
    child?.kill();
    await closeAccounts(accounts);
  }
});
