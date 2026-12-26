import assert from "node:assert/strict";
import { test } from "node:test";
import { approvalStarterTemplates, type ApprovalRequestDetail, type ApprovalTemplateView } from "@open-workspace/core/approvals";
import type { AttentionItemView } from "@open-workspace/core/attention";
import type { NotificationPage } from "@open-workspace/core/notification";
import type { ServerModule } from "@open-workspace/server-core/module";
import { PENDING_CHANGES_PORT, type PendingChangesPort } from "@open-workspace/server-core/pending-changes";
import { installed } from "./modules.ts";
import { accountsServer, type Headers } from "./testing.ts";

/* What the server writes for one person is in that person's language and number format (GLB-021, GLB-025). */

type Messages = { messages: { id: string; text: string; sender: { name: string }; approvalCard?: { summary: string } }[] };

const link = (id: string) => `/#/approvals/${id}`;

async function start(context: Parameters<typeof accountsServer>[0]) {
  let pending: PendingChangesPort | undefined;
  const probe: ServerModule = {
    manifest: { id: "proberecipientlanguage", version: "0.0.1", platform: 1, optional: [PENDING_CHANGES_PORT] },
    start(_context, services) { pending = services.find(PENDING_CHANGES_PORT); return {}; },
  };
  const server = await accountsServer(context, { WORKSPACE_TESTING: "1" }, [...installed, probe]);
  const ok = async <T>(id: string, input: object, who: Headers): Promise<T> => {
    const answer = await server.capability(id, input, who);
    assert.equal(answer.status, 200, `${id}: ${JSON.stringify(answer.body)}`);
    return answer.body as T;
  };
  const reads = async (id: string, uiLocale: string, formatLocale: string) => {
    const who = await server.person(id, "member");
    const change = (value: string) => ({ value, expectedVersion: 0 });
    await ok("localization.preferences.update", { changes: { uiLocale: change(uiLocale), formatLocale: change(formatLocale) } }, who);
    return who;
  };
  const people = {
    ada: await server.person("ada", "admin"),
    grace: await reads("grace", "en-US", "en-US"),
    bob: await reads("bob", "zh-CN", "zh-CN"),
    cleo: await reads("cleo", "en-US", "en-US"),
    dora: await reads("dora", "en-US", "de-DE"),
  };
  return { server, ok, people, pending: pending! };
}

test("each approver's direct message is in their own language, with the amount in their own format", async (context) => {
  const { server, ok, people } = await start(context);
  const starter = approvalStarterTemplates.find(({ slug }) => slug === "expense-claim")!;
  const template = await ok<ApprovalTemplateView>("approvals.template.create", {
    slug: starter.slug, name: starter.name, category: "finance", formSchema: starter.formSchema, publish: true,
    chainSpec: { nodes: [{ id: "sign", kind: "step", label: "Sign-off", mode: "all", target: { kind: "users", userIds: ["bob", "cleo", "dora"] } }] },
  }, people.ada);
  const request = await ok<ApprovalRequestDetail>("approvals.request.create", {
    templateId: template.id,
    formValues: { title: "Q4 summit", currency: "USD", items: [{ description: "Booth", category: "Events", amount: 12500 }] },
  }, people.grace);

  const card = async (user: "bob" | "cleo" | "dora") => {
    const id = `approval-card:${request.id}:${request.steps[0].id}:${user}`;
    const delivered = await server.database.approvals.getChatCard("default", id);
    assert.ok(delivered, `${user} has a card under its usual id`);
    const page = await ok<Messages>("chat.message.list", { conversation: delivered.conversationId }, people[user]);
    const message = page.messages.find((entry) => entry.id === id)!;
    return { text: message.text.replace(/\u00a0/g, " "), sender: message.sender.name, summary: message.approvalCard?.summary.replace(/\u00a0/g, " ") };
  };
  assert.deepEqual(await card("bob"), {
    text: `审批请求：Q4 summit\n费用报销 · US$12,500.00\n在审批中心打开：${link(request.id)}`, sender: "审批中心", summary: "费用报销 · US$12,500.00",
  });
  assert.deepEqual(await card("cleo"), {
    text: `Approval requested: Q4 summit\nExpense claim · $12,500.00\nOpen in Approvals: ${link(request.id)}`, sender: "Approvals", summary: "Expense claim · $12,500.00",
  });
  const conversations = await ok<{ last?: { snippet: string } }[]>("chat.conversation.list", {}, people.bob);
  assert.deepEqual(conversations.map(({ last }) => last?.snippet.replace(/\u00a0/g, " ")), ["审批请求：Q4 summit 费用报销 · US$12,500.00"], "a preview ends before the long address");
  const german = await card("dora");
  assert.equal(german.text, `Approval requested: Q4 summit\nExpense claim · 12.500,00 $\nOpen in Approvals: ${link(request.id)}`);

  // What the phone confirmation signs is the same for everyone, and still says the amount.
  for (const user of ["bob", "cleo"] as const) {
    const { items } = await ok<{ items: AttentionItemView[] }>("notifications.attention.list", { status: "todo" }, people[user]);
    const facts = items.find(({ kind }) => kind === "notifications.request.pending")?.facts;
    assert.ok(facts?.summaryLines.includes("Amounts: USD 12500"), `${user}: ${JSON.stringify(facts)}`);
  }
});

test("a decision shows its amount as each reader writes it, and whoever decided sees their own decision", async (context) => {
  const { ok, people } = await start(context);
  const template = await ok<ApprovalTemplateView>("approvals.template.create", {
    name: "Fee", category: "finance", publish: true,
    formSchema: { amountFieldId: "amount", defaultCurrency: "USD", fields: [{ id: "amount", label: "Amount", type: "currency", required: true }] },
    chainSpec: { nodes: [{ id: "sign", kind: "step", label: "Sign", mode: "any_one", target: { kind: "users", userIds: ["cleo", "dora"] } }] },
  }, people.ada);
  await ok("approvals.request.create", { templateId: template.id, formValues: { amount: 12500 } }, people.grace);
  const waiting = async (user: "cleo" | "dora") => (await ok<{ items: AttentionItemView[] }>("notifications.attention.list", { status: "todo" }, people[user]))
    .items.filter(({ kind }) => /^(?:approvals\.request\.assigned|notifications\.request\.pending)$/.test(kind));
  const figure = (items: AttentionItemView[]) => items.find(({ kind }) => kind === "approvals.request.assigned")!.effect?.figure?.value.replace(/\u00a0/g, " ");
  const [cleo, dora] = [await waiting("cleo"), await waiting("dora")];
  // Both read English.
  assert.deepEqual([figure(cleo), figure(dora)], ["$12,500", "12.500 $"]);

  const { capability, input } = cleo.find(({ kind }) => kind === "approvals.request.assigned")!.actions[0];
  await ok(capability!, input as object, people.cleo);
  const ended = async (user: "cleo" | "dora", items: AttentionItemView[]) => Promise.all(items.filter(({ kind }) => kind === "approvals.request.assigned")
    .map(async ({ id }) => { const { item } = await ok<{ item: AttentionItemView }>("notifications.attention.get", { id }, people[user]); return [item.state, item.decidedAction]; }));
  assert.deepEqual([await ended("cleo", cleo), await ended("dora", dora)], [[["decided", "approve"]], [["expired", undefined]]]);
});

test("a proposed action tells its owner the facts in their language and keeps the signed lines", async (context) => {
  const { ok, people, pending } = await start(context);
  const propose = async (user: "bob" | "cleo", shown: Record<string, unknown>, target: string) => {
    const proposal = await pending.createContentTriggeredProposal!({
      workspace: "default", role: "member", actor: { id: user, name: user, kind: "person" }, scopes: ["read", "write"], channel: "page", requestId: target,
    }, {
      ownerUserId: user, sourceKind: "chat.message", sourceId: target, sourceText: "Please pay the vendor.", outsideOrg: false,
      targetKind: "mail.message", targetId: target, summary: "Pay the vendor", priority: "P1", capability: "mail.draft.create", effect: "write", shown,
    });
    assert.equal(proposal.blocked, false);
    const { notifications } = await ok<NotificationPage>("notifications.notification.list", {}, people[user]);
    const notice = notifications.find(({ resource }) => resource?.id === proposal.pendingChange!.id);
    return { body: notice?.body?.replace(/\u00a0/g, " "), lines: proposal.pendingChange!.computedFacts.summaryLines };
  };
  const shown = { recipients: ["vendor@outside.example"], text: "USD 12500" };
  const lines = ["Recipients: vendor@outside.example", "Reaches outside organization (vendor@outside.example)", "Amounts: USD 12500", "Affects 1 person"];
  assert.deepEqual(await propose("bob", shown, "draft-bob"), {
    body: "收件人：vendor@outside.example · 涉及组织外部（vendor@outside.example） · 金额：US$12,500.00 · 影响 1 人", lines,
  });
  assert.deepEqual(await propose("cleo", shown, "draft-cleo"), {
    body: "Recipients: vendor@outside.example · Reaches outside organization (vendor@outside.example) · Amounts: $12,500.00 · Affects 1 person", lines,
  });
  // Without a fact to name, the notice does not show the id of the action.
  assert.equal((await propose("bob", { text: "Weekly update" }, "plain-bob")).body, "请先查看详情，再确认。");
  assert.equal((await propose("cleo", { text: "Weekly update" }, "plain-cleo")).body, "Check the details before confirming.");
});
