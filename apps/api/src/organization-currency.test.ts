import assert from "node:assert/strict";
import { test, type TestContext } from "node:test";
import type { ApprovalAgentDelegationView, ApprovalFormSchema, ApprovalRequestDetail, ApprovalRoutePreview, ApprovalStarterTemplate, ApprovalTemplateView } from "@open-workspace/core/approvals";
import type { FormQuestion } from "@open-workspace/core/forms";
import { localizationSettingKeys as keys } from "@open-workspace/core/localization-settings";
import type { OrganizationRole } from "@open-workspace/core/org-roles";
import { accountsServer, type Headers } from "./testing.ts";

/*
 * The organization's own currency (localization.defaultCurrency, GLB-039): what it is until somebody sets it, who may
 * set it and how, and that approvals and forms start with it for programs while everything saved keeps its currency.
 */

async function setup(context: TestContext, modules = "", variables: Record<string, string> = {}) {
  const server = await accountsServer(context, { WORKSPACE_MODULES: `organization,admin,localization${modules}`, ...variables });
  const ada = await server.person("ada", "owner");
  const lee = await server.person("lee", "member");
  const ok = async <T = any>(id: string, input: object, who: Headers = ada): Promise<T> => {
    const { status, body } = await server.capability(id, input, who);
    assert.equal(status, 200, `${id}: ${JSON.stringify(body)}`);
    return body as T;
  };
  const versions = new Map<string, number>();
  /** Changes one organization setting, or gives it back to its default when there is no value. */
  const set = async (key: string, value?: unknown, more: object = {}) => {
    const place = key + JSON.stringify(more);
    const expectedVersion = versions.get(place) ?? 0;
    versions.set(place, expectedVersion + 1);
    return ok("admin.setting.change", { key, ...(value === undefined ? {} : { value }), expectedVersion, ...more });
  };
  const currency = async (who: Headers = lee) => (await ok("localization.preferences.get", {}, who)).context.defaultCurrency as string;
  return { ...server, ada, lee, ok, set, currency };
}

const chainSpec = { nodes: [{ id: "review", kind: "step", label: "Review", mode: "any_one", target: { kind: "users", userIds: ["ada"] } }] };
const expense = (options: string[], more: Partial<ApprovalFormSchema> = {}) => ({
  amountFieldId: "amount", currencyFieldId: "currency", ...more,
  fields: [
    { id: "currency", label: "Currency", type: "single_select", required: true, options },
    { id: "amount", label: "Amount", type: "currency", required: true },
  ],
});
const fee = { amountFieldId: "amount", fields: [{ id: "amount", label: "Amount", type: "currency", required: true }] };

test("the organization's currency follows its format region until somebody sets it, and never a person's (GLB-039)", async (context) => {
  const { ok, set, currency, capability, ada, lee, app, mcp } = await setup(context);
  assert.equal(await currency(), "USD");
  const explain = async () => (await ok("localization.resolution.explain", {}, lee)).trace.find(({ field }: { field: string }) => field === "defaultCurrency");
  await set(keys.formatLocale, "de-DE");
  assert.equal(await currency(), "EUR");
  assert.deepEqual([(await explain()).source, (await explain()).effectiveValue], ["derived", "EUR"]);
  await ok("localization.preferences.update", { changes: { formatLocale: { value: "ja-JP", expectedVersion: 0 } } }, lee);
  assert.equal(await currency(), "EUR", "a person's own format region says nothing about the organization's money");

  // A department in another country starts in its own currency without a setting of its own.
  const team = await ok("organization.department.create", { name: "Shanghai" });
  await ok("organization.member.departments.set", { userId: "lee", primaryDepartmentId: team.id });
  await set(keys.formatLocale, "zh-CN", { departmentId: team.id });
  assert.deepEqual([await currency(), await currency(ada)], ["CNY", "EUR"]);

  const listed = async () => (await ok<{ key: string; effective: { value: string; source: string } }[]>("admin.setting.list", { scope: "organization" }))
    .find(({ key }) => key === keys.defaultCurrency)!;
  assert.deepEqual([(await listed()).effective.value, (await listed()).effective.source], ["EUR", "default"]);
  for (const value of ["YUAN", "XAU", "HRK", ""]) {
    assert.equal((await capability("admin.setting.change", { key: keys.defaultCurrency, value, expectedVersion: 0 }, ada)).status, 400, value);
  }
  assert.equal((await capability("admin.setting.change", { key: keys.defaultCurrency, value: "CNY", expectedVersion: 0 }, lee)).status, 403);
  // A code typed in small letters is the same currency.
  assert.equal((await set(keys.defaultCurrency, "gbp")).effective.value, "GBP");
  assert.deepEqual([await currency(), await currency(ada), (await explain()).source], ["GBP", "GBP", "organization"]);
  await set(keys.defaultCurrency, "HKD", { departmentId: team.id });
  assert.deepEqual([await currency(), await currency(ada)], ["HKD", "GBP"]);
  await set(keys.defaultCurrency, undefined, { departmentId: team.id });
  await set(keys.defaultCurrency);
  assert.deepEqual([await currency(), await currency(ada)], ["CNY", "EUR"]);

  // An administrator's assistant reads and changes it like any other setting, once the organization lets it.
  await set("workspace.mcpAdministration", true);
  const assistant = await app("Ada's assistant", ada, "read write administer");
  const changed = await mcp("tools/call", { name: "admin_setting_change", arguments: { key: keys.defaultCurrency, value: "CNY", expectedVersion: 2 } }, assistant.headers);
  assert.ok(!changed.body.result?.isError, JSON.stringify(changed.body));
  const seen = await mcp("tools/call", { name: "localization_preferences_get", arguments: {} }, assistant.headers);
  assert.equal(JSON.parse(seen.body.result.content[0].text).context.defaultCurrency, "CNY");
});

test("the deployment's currency and format region come first, and a format without a country leaves US dollars", async (context) => {
  const set = await setup(context, "", { WORKSPACE_I18N_DEFAULT_CURRENCY: "chf" });
  assert.equal(await set.currency(), "CHF");
  await set.set(keys.formatLocale, "zh-CN");
  assert.equal(await set.currency(), "CHF", "a currency somebody chose is not replaced by a region");
  const region = await setup(context, "", { WORKSPACE_I18N_DEFAULT_FORMAT_LOCALE: "en-GB" });
  assert.equal(await region.currency(), "GBP");
  await region.set(keys.formatLocale, "es-419");
  assert.equal(await region.currency(), "USD");
});

test("a program's requests, templates and limits start in the organization's currency, and saved ones keep theirs", async (context) => {
  const { ok, set, lee, capability, database, mcp, app } = await setup(context, ",files,drive,authorization,approvals");
  const publish = (name: string, formSchema: object) => ok<ApprovalTemplateView>("approvals.template.create", { name, category: "finance", formSchema, chainSpec, publish: true });
  const file = (templateId: string, formValues: object) => ok<ApprovalRequestDetail>("approvals.request.create", { templateId, formValues }, lee);
  const claim = await publish("Expense", expense(["USD", "CNY", "EUR"]));
  const named = await publish("Fee", fee);
  assert.equal(named.formSchema.defaultCurrency, "USD");
  const older = await file(claim.id, { amount: 8600 });
  assert.equal(older.formValues.currency, "USD");
  await ok("approvals.agent.delegation.set", { templateId: claim.id, allowApprove: true, maxAmount: 100 });
  // A template of before templates were given a currency.
  const stored = (await database.approvals.getTemplate("default", named.id))!;
  const { defaultCurrency: _, ...unnamed } = stored.formSchema;
  const version = (await database.approvals.getTemplateVersion("default", named.id, 1))!;
  const usual = { ...stored, id: "before", slug: "before", name: "Before", formSchema: unnamed };
  await database.approvals.putTemplate(usual);
  await database.approvals.putTemplateVersion({ ...version, id: "before-1", templateId: usual.id, formSchema: unnamed });

  await set(keys.defaultCurrency, "CNY");

  const filed = await file(claim.id, { amount: 8600 });
  assert.equal(filed.formValues.currency, "CNY");
  const preview = await ok<ApprovalRoutePreview>("approvals.request.preview", { templateId: claim.id, formValues: { amount: 8600 } }, lee);
  assert.equal(preview.currency, "CNY");
  assert.equal((await file(claim.id, { amount: 8600, currency: "EUR" })).formValues.currency, "EUR");
  const assistant = await app("Lee's assistant", lee);
  const asked = await mcp("tools/call", { name: "approvals_request_preview", arguments: { templateId: claim.id, formValues: { amount: 1 } } }, assistant.headers);
  assert.equal(JSON.parse(asked.body.result.content[0].text).currency, "CNY");

  const again = await ok<ApprovalRequestDetail>("approvals.request.get", { id: older.id }, lee);
  assert.deepEqual(again.formValues, older.formValues);
  assert.equal((await ok<{ template: ApprovalTemplateView }>("approvals.template.get", { id: usual.id })).template.formSchema.defaultCurrency, undefined);
  assert.equal((await ok<ApprovalRoutePreview>("approvals.request.preview", { templateId: usual.id, formValues: { amount: 5 } }, lee)).currency, "USD");
  assert.equal((await ok<{ template: ApprovalTemplateView }>("approvals.template.get", { id: named.id })).template.formSchema.defaultCurrency, "USD");
  const edited = await ok<ApprovalTemplateView>("approvals.template.update", { id: usual.id, formSchema: { ...unnamed, fields: [...fee.fields, { id: "why", label: "Why", type: "paragraph" }] } });
  assert.equal(edited.formSchema.defaultCurrency, undefined, "an edit does not turn its dollars into yuan");

  // Without the organization's currency among the options, the form's own rule stands: here the question is required.
  const abroad = await publish("Abroad", expense(["USD", "EUR"]));
  assert.equal(abroad.formSchema.defaultCurrency, "CNY");
  assert.equal((await capability("approvals.request.create", { templateId: abroad.id, formValues: { amount: 1 } }, lee)).status, 412);

  const own = await publish("New fee", fee);
  assert.equal(own.formSchema.defaultCurrency, "CNY");
  // A program that sends the fields alone changes the fields alone.
  const reworded = await ok<ApprovalTemplateView>("approvals.template.update", { id: own.id, publish: true, formSchema: { ...fee, fields: [...fee.fields, { id: "why", label: "Why", type: "paragraph" }] } });
  assert.equal(reworded.formSchema.defaultCurrency, "CNY");
  assert.equal((await ok<ApprovalRoutePreview>("approvals.request.preview", { templateId: own.id, formValues: { amount: 8600 } }, lee)).currency, "CNY");
  assert.equal((await publish("Named", { ...fee, defaultCurrency: "EUR" })).formSchema.defaultCurrency, "EUR");
  const european = await publish("European", expense(["EUR", "CNY"], { defaultCurrency: "EUR" }));
  assert.equal((await ok<ApprovalRoutePreview>("approvals.request.preview", { templateId: european.id, formValues: { amount: 5 } }, lee)).currency, "EUR", "a currency chosen for the template comes first");
  const words = await publish("Words", { fields: [{ id: "why", label: "Why", type: "paragraph" }] });
  assert.equal(words.formSchema.defaultCurrency, undefined);
  assert.equal((await ok<ApprovalTemplateView>("approvals.template.update", { id: words.id, formSchema: fee })).formSchema.defaultCurrency, "CNY");
  const { starters } = await ok<{ starters: ApprovalStarterTemplate[] }>("approvals.template.starters", {});
  assert.equal(starters.find(({ slug }) => slug === "expense-claim")!.formSchema.defaultCurrency, "CNY");

  // The limit set before stays in dollars when only its amount changes; a new one starts in yuan.
  const limit = (templateId: string, more: object = {}) =>
    ok<ApprovalAgentDelegationView>("approvals.agent.delegation.set", { templateId, allowApprove: true, maxAmount: 200, ...more });
  assert.equal((await limit(claim.id)).currency, "USD");
  assert.equal((await limit(claim.id, { currency: "eur" })).currency, "EUR");
  assert.equal((await limit(claim.id, { currency: null })).currency, null);
  const second = await publish("Second", expense(["USD", "CNY", "EUR"]));
  assert.equal((await limit(second.id)).currency, "CNY");
  assert.equal((await limit(usual.id)).currency, "USD", "its requests are in dollars, so a limit in yuan would never apply");
  assert.equal((await limit(words.id, { maxAmount: null })).currency, null);
});

test("an industry pack's purchase requests can be compared with the limits it gives its roles", async (context) => {
  const { ok, set, lee } = await setup(context, ",approvals,authorization");
  await set(keys.formatLocale, "zh-CN");
  await ok("organization.starterpack.apply", { packId: "small-team", components: ["departments", "approvals"] });
  const { roles } = await ok<{ roles: OrganizationRole[] }>("organization.role.list", {});
  assert.deepEqual([...new Set(roles.flatMap(({ approvalLimit }) => approvalLimit?.currency ?? []))], ["CNY"]);
  const { templates } = await ok<{ templates: ApprovalTemplateView[] }>("approvals.template.list", {}, lee);
  const purchase = templates.find(({ slug }) => slug === "purchase-request")!;
  const preview = await ok<ApprovalRoutePreview>("approvals.request.preview", { templateId: purchase.id, formValues: {
    vendor: "Office supplier", category: "Office supplies", items: [{ item: "Desk", quantity: 4, subtotal: 8600 }], justification: "New colleagues",
  } }, lee);
  assert.equal(preview.currency, "CNY");
  assert.deepEqual(preview.blockingErrors, []);
});

test("an organization whose limits are still in dollars keeps filing in dollars until all are rewritten", async (context) => {
  const { ok, set, lee } = await setup(context, ",approvals,authorization");
  await ok("organization.starterpack.apply", { packId: "small-team", components: ["departments", "approvals"] });
  const templates = async () => (await ok<{ templates: ApprovalTemplateView[] }>("approvals.template.list", {}, lee)).templates;
  const file = async (templateId: string, subtotal = 8600) => {
    const preview = await ok<ApprovalRoutePreview>("approvals.request.preview", { templateId, formValues: {
      vendor: "Office supplier", category: "Office supplies", items: [{ item: "Desk", quantity: 4, subtotal }], justification: "New colleagues",
    } }, lee);
    return [preview.currency, preview.blockingErrors, (await templates()).find(({ id }) => id === templateId)!.requestCurrency];
  };
  await set(keys.formatLocale, "zh-CN");
  const installed = (await templates()).find(({ slug }) => slug === "purchase-request")!;
  // A template added since then says yuan because the organization does, not because anybody chose it.
  const { starters } = await ok<{ starters: ApprovalStarterTemplate[] }>("approvals.template.starters", {});
  const { category, formSchema, chainSpec: route } = starters.find(({ slug }) => slug === "purchase-request")!;
  const starter = { category, formSchema, chainSpec: route };
  const added = await ok<ApprovalTemplateView>("approvals.template.create", { ...starter, name: "Purchase", publish: true });
  assert.equal(added.formSchema.defaultCurrency, "CNY");
  for (const { id } of [installed, added]) assert.deepEqual(await file(id), ["USD", [], "USD"]);
  // An agent's limit is in the currency its requests are in.
  assert.equal((await ok<ApprovalAgentDelegationView>("approvals.agent.delegation.set", { templateId: installed.id, maxAmount: 100 }, lee)).currency, "USD");

  // Only where the caller's own department ends at a limit does it matter.
  const team = await ok("organization.department.create", { name: "Purchasing" });
  const other = await ok<ApprovalTemplateView>("approvals.template.create", { ...starter, name: "Elsewhere", publish: true, chainSpec, departmentOverrides: [{ departmentId: team.id, chainSpec: starter.chainSpec }] });
  assert.deepEqual(await file(other.id), ["CNY", [], "CNY"]);
  await ok("organization.member.departments.set", { userId: "lee", primaryDepartmentId: team.id });
  assert.deepEqual(await file(other.id), ["USD", [], "USD"]);

  const { roles } = await ok<{ roles: (OrganizationRole & { version?: number })[] }>("organization.role.list", {});
  const limited = roles.filter(({ approvalLimit }) => approvalLimit).sort((a, b) => a.approvalLimit!.amount - b.approvalLimit!.amount);
  assert.ok(limited.length > 1);
  await ok("organization.role.holder.assign", { roleId: limited.at(-1)!.id, userId: "ada" });
  for (const [index, role] of limited.entries()) {
    await ok("organization.role.update", { id: role.id, expectedVersion: role.version, approvalLimit: { ...role.approvalLimit, currency: "CNY" } });
    const expected = index < limited.length - 1 ? "USD" : "CNY";
    assert.deepEqual(await file(installed.id), [expected, [], expected]);
  }
});

test("a program's questions about money start in the organization's currency, and saved ones keep theirs", async (context) => {
  const { ok, set, database } = await setup(context, ",files,drive,office,authorization,forms");
  await set(keys.defaultCurrency, "CNY");
  const cost = (id: string, more: Partial<FormQuestion> = {}) => ({ id, sectionId: "s", order: 0, type: "currency", title: `Cost ${id}`, required: false, ...more });
  const sections = [{ id: "s", title: "Costs", order: 0, nextAction: { kind: "submit" } }];
  const form = await ok("forms.form.create", { title: "Trip", sections, questions: [cost("own"), cost("named", { currencyCode: "EUR" })] });
  const codes = (questions: FormQuestion[]) => Object.fromEntries(questions.map((question) => [question.id, question.currencyCode ?? question.lineItemCurrency]));
  assert.deepEqual(codes(form.questions), { own: "CNY", named: "EUR" });
  // A question of before, saved without a currency, was answered in dollars and stays that way when the form is edited.
  const stored = (await database.forms.getForm("default", form.id))!;
  const { currencyCode: _, ...unnamed } = stored.questions[0];
  assert.ok(await database.forms.updateForm({ ...stored, questions: [unnamed, stored.questions[1]], version: stored.version + 1 }, stored.version));
  const updated = await ok("forms.form.update", { id: form.id, questions: [unnamed, stored.questions[1], cost("later", { order: 2 })] });
  assert.deepEqual(codes(updated.questions), { own: undefined, named: "EUR", later: "CNY" });
  // Sent back without its currency, a question keeps the one it was saved with.
  const reworded = await ok("forms.form.update", { id: form.id, questions: updated.questions.map(({ currencyCode: _code, ...question }: FormQuestion) => ({ ...question, title: question.title + "?" })) });
  assert.deepEqual(codes(reworded.questions), { own: undefined, named: "EUR", later: "CNY" });

  const fromTemplate = await ok("forms.form.create", { title: "Purchases", templateId: "expense-request" });
  assert.equal(codes(fromTemplate.questions)["q-items"], "CNY");
  const { templates } = await ok<{ templates: { id: string; questions: FormQuestion[] }[] }>("forms.templates.list", {});
  assert.equal(codes(templates.find(({ id }) => id === "expense-request")!.questions)["q-items"], "CNY");
});
