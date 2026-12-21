import assert from "node:assert/strict";
import { test } from "node:test";
import { productLocalization } from "@open-workspace/server-core/localization";
import { copilotMessages } from "./run-messages.ts";
import type { AgentTool } from "./agent.ts";
import { createTimeService, fixedClock } from "@open-workspace/intl/time";
import { approvalAuthoring, conditionalFile, currentItem, eventTimes, lookupDate, lookupIntent, lookupRows, lookupSession, matchesProposal, messageOrigin, proposedScalar, publicResult, readReference, shorterQuery } from "./lookup.ts";
import { resultReaders } from "./lookup-bindings.ts";
import { supportedClaims, tableFacts } from "./lookup-claims.ts";

test("approval design with a no-save constraint keeps planning tools and source-based questions require evidence", () => {
  const draft = lookupIntent("请为我设计采购审批模板，金额超过 5000 加签。请校验，先不要保存或发布。");
  assert.equal(draft.specific, false);
  assert.equal(draft.readOnly, true);
  assert.equal(lookupIntent("Draft an approval workflow. Do not publish.").specific, false);
  assert.equal(lookupIntent("Which email asked us to modify the approval workflow?").specific, true);
  assert.equal(lookupIntent("Use the purchasing checklist to draft an approval workflow. Do not save.").specific, true);
  assert.equal(lookupIntent("请参考采购清单，设计审批流程。先不要保存。").specific, true);
  assert.equal(lookupIntent("Draft an approval workflow and save it without publishing.").readOnly, false);
  assert.equal(approvalAuthoring("Generate an approval workflow. Do not save."), true);
  for (const text of ["请设计合同审批流程，先不要保存。", "Generate an invoice approval workflow. Do not save.", "Prepare an approval flow without saving."]) {
    const intent = lookupIntent(text);
    assert.equal(intent.readOnly, true, text);
    assert.equal(intent.specific, false, text);
  }
  assert.equal(lookupIntent("Use the quote to draft an invoice approval workflow. Do not save.").specific, true);
  assert.equal(lookupIntent("请参考这份合同，设计审批流程。先不要保存。").specific, true);
  assert.equal(lookupIntent("根据内部采购制度，应该如何修改审批流程？").specific, true);
});

function read(capability: string): AgentTool {
  return {
    capability, name: capability.replaceAll(".", "_"), description: capability, effect: "none",
    input: { type: "object" }, execute: async () => assert.fail("The directory cannot execute operations."),
  };
}

test("discovery separates information requests from explicit changes in both languages", () => {
  for (const text of ["Who approved the change in this document?", "检查各组的排班，有什么冲突？", "Tell me what to send. Do not send it."]) {
    assert.equal(lookupIntent(text).readOnly, true);
  }
  for (const text of ["Please create a document and summarize our meeting.", "帮我新建文档整理项目资料", "Can you schedule the meeting?"]) {
    assert.equal(lookupIntent(text).readOnly, false);
  }
  const range = { start: 21, end: 105, revision: 8, segment: "part" };
  const scoped = readReference("office_doc_read", { id: "f", range });
  assert.deepEqual(scoped?.input, { id: "f", range });
  assert.equal(currentItem("Compare both reports.", "Minutes"), false);
  assert.equal(currentItem("What is the subject of the selected passage?", "Minutes"), true);
  assert.equal(lookupIntent("Give me a link to the private payroll file.").publicSources, false);
  assert.equal(lookupIntent("Summarize the following email: Sales will be closed on Wednesday.").specific, false);
  assert.equal(lookupIntent("Update the file if writable. If it is read only, stop.").readOnly, false);
  assert.deepEqual(readReference("office_sheet_cell_get", { id: "f", sheetId: "sh", cell: "D8", ignored: true }),
    { name: "office_sheet_cell_get", input: { id: "f", sheetId: "sh", cell: "D8" } });
  assert.equal(readReference("office_doc_read", { id: 123 }), undefined);
  assert.equal(readReference("office_sheet_write", { id: "book" }), undefined);
  assert.deepEqual(readReference("office_sheet_read", { id: "book", sheet: "Week", range: "A1:F4", token: "ignored" }),
    { name: "office_sheet_read", input: { id: "book", sheet: "Week", range: "A1:F4" } });
});

test("published data sources retain their own discovery path without overriding public lookups", () => {
  const previous = readReference("office_doc_read", { id: "invoice" });
  assert.ok(previous);
  for (const text of ["Check the latest invoice from a data node.", "Check the current report via the CRM connector."]) {
    const intent = lookupIntent(text, previous);
    assert.equal(intent.refresh, false);
    assert.equal(intent.specific, false);
  }
  assert.equal(lookupIntent("Check the latest official documentation.", previous).refresh, false);
  assert.equal(lookupIntent("Give me a summary of the invoice.").specific, true);
  assert.equal(lookupIntent("Give me a link to the private payroll file.").readOnly, true);
  assert.equal(lookupIntent("Please give me edit access to this document.").readOnly, false);
  assert.equal(lookupIntent("从数据节点查询订单合计。").specific, false);
  assert.equal(lookupIntent("Find the official documentation for MCP.").specific, true);
  assert.equal(lookupIntent("Check the invoice totals in the report.").specific, true);
  assert.equal(lookupIntent("Check the CRM connector without sending anything.").constrained, true);
});

test("a draft proposal is limited to one literal supplied value in its own file", () => {
  assert.equal(proposedScalar("Propose an allocation of 107.25."), 107.25);
  for (const prompt of ["请提议分配额为107.25。", "提议将分配额设为107.25。", "Propose setting the allocation to 107.250."]) {
    assert.equal(lookupIntent(prompt).readOnly, true);
    assert.equal(proposedScalar(prompt), 107.25);
  }
  for (const prompt of ["Propose a count of 9007199254740993.", "Propose a rate of 0.10000000000000001.", "Propose 3 ideas.", "Propose 3 ideas for 2 teams.", "Suggest an allocation.", "Propose 15 without editing.", "Propose 15?"]) {
    assert.equal(proposedScalar(prompt), undefined);
  }
  const proposal = { file: "book", value: 107.25 };
  const input = { id: "book", cell: "C5", rows: [[107.25]] };
  assert.ok(matchesProposal(input, proposal));
  for (const overrides of [{ sheet: "New" }, { id: "other" }, { rows: [[108]] }, { rows: [["=107.25"]] }, { rows: [[107.25, 1]] }, { cell: undefined }]) {
    assert.ok(!matchesProposal({ ...input, ...overrides }, proposal));
  }
});

test("delegated reads can propose a service but explicit sources and constraints take precedence", () => {
  for (const prompt of ["Summarize the report using our translation provider.", "请通过翻译服务汇总报告。"]) {
    const intent = lookupIntent(prompt);
    assert.equal(intent.readOnly, true);
    assert.equal(intent.service, true);
    assert.equal(intent.specific, false);
  }
  for (const prompt of [
    "Summarize my private report with a translation service.",
    "Check the invoice in email using a service.",
    "Summarize the following text: check invoices via a service.",
    "Check the budget without using a service.",
    "Check the invoice on the official website using a service.",
  ]) assert.equal(lookupIntent(prompt).service, false);
});

test("a pending date defers a broad topic but leaves concrete evidence requirements intact", () => {
  const pending = (prompt: string) => lookupIntent(prompt, undefined, false, undefined, true);
  assert.equal(pending("Summarize our next pilot.").specific, false);
  assert.equal(pending("Summarize our next pilot.").readOnly, true);
  assert.equal(pending("Read the report for our next pilot.").specific, true);
  assert.equal(pending("Check the calendar for our next pilot.").specific, true);
});

test("locating a file and recalling a note preserve discovery without bypassing explicit sources", () => {
  assert.equal(lookupIntent("Make certain the signed records match.").specific, true);
  assert.equal(lookupIntent("Where are the contracts?").specific, false);
  assert.equal(lookupIntent("Read back our previous notes.").specific, false);
  assert.equal(lookupIntent("Where is the shipment according to the invoice?").specific, true);
  assert.equal(lookupIntent("Where is the meeting on my calendar?").specific, true);
});

test("open-ended advice stays read-only without suppressing independent evidence requirements", () => {
  for (const prompt of ["Review the rollout and propose alternatives.", "分析项目并给出建议。"]) {
    const intent = lookupIntent(prompt);
    assert.equal(intent.readOnly, true);
    assert.equal(intent.specific, false);
    assert.equal(intent.constrained, true);
  }
  for (const prompt of [
    "Review the budget report and propose alternatives.",
    "Review the contract A-123 and suggest revisions.",
    "Review the travel policy and recommend changes.",
    "Review roadmap.pdf and suggest changes.",
    "分析费用制度并给出建议。",
    "Review the calendar and suggest a better slot.",
    "Verify the shipment deadline and recommend a response.",
    "根据项目记录分析并给出建议。",
  ]) assert.equal(lookupIntent(prompt).specific, true);
});

test("a conditional edit requires a named, unambiguous file and an explicit stop instruction", () => {
  const prompt = "Update the Maple roster. If read-only, stop.";
  const file = { id: "m", name: "Maple roster" };
  assert.equal(lookupIntent(prompt).stopIfReadOnly, true);
  assert.equal(lookupIntent("如果只读就保持原样，请修改这份文件。").stopIfReadOnly, true);
  assert.equal(lookupIntent("Update the roster. If read-only, create a copy.").stopIfReadOnly, false);
  assert.equal(conditionalFile(prompt, { files: [file] }), "m");
  assert.equal(conditionalFile(prompt, { files: [file, file] }), undefined);
  assert.equal(conditionalFile(prompt, { files: [file], nextCursor: "more" }), undefined);
  assert.equal(conditionalFile(prompt, { files: [file] }, { cursor: "previous" }), undefined);
  assert.equal(conditionalFile(prompt, { files: [{ ...file, name: "Other roster" }] }), undefined);
});

test("reversed predicates in an affirmative answer need a correction", () => {
  assert.equal(supportedClaims("Yes, both records are incomplete. The records are complete.", "Check", ["complete"], false), false);
  assert.equal(supportedClaims("Yes, the west is available. The east is unavailable.", "Check", ["open"], false), true);
  assert.equal(supportedClaims("Yes, both records are complete. The copies are valid.", "Check", ["complete"], false), true);
});

test("a local decision does not establish a wider obligation", () => {
  const records = ["The supervisor asked staff to keep receipts."];
  const check = (text: string) => supportedClaims(text, "What was requested?", records, false);
  assert.equal(check("The supervisor requested receipts."), true);
  assert.equal(check("Receipts are required by law."), false);
  assert.equal(check("Corporate policy requires every employee to keep receipts."), false);
  assert.equal(check("I cannot verify whether this is legally required."), true);
  assert.equal(check("Receipts are required by law but I cannot confirm company policy."), false);
  assert.equal(check("I cannot confirm the legal basis but internal policy requires receipts."), false);
  assert.equal(check("I cannot confirm the legal basis or verify internal policy."), true);
  assert.equal(check("无法确认公司制度但依法必须保留凭据。"), false);
  assert.equal(check("依据内部制度，这属于法定义务。"), false);
  assert.equal(supportedClaims("Receipts are required by law.", "What applies?", ["Corporate policy requires receipts."], false), false);
  assert.equal(supportedClaims("Corporate policy requires receipts.", "What applies?", ["Corporate policy requires receipts."], false), true);
});

test("a reconciliation answer cannot deny its own verdict using a synonym", () => {
  const prompt = "Is this a mistake?";
  assert.equal(supportedClaims("Yes, a mismatch. No accounting discrepancy exists.", prompt, [], false), false);
  assert.equal(supportedClaims("Yes. No error was found.", prompt, [], false), false);
  assert.equal(supportedClaims("Yes, a mismatch. No payment has been made.", prompt, [], false), true);
  assert.equal(supportedClaims("No, there is no discrepancy.", prompt, [], false), true);
});

test("localized citation punctuation delimits an exact evidence URL", () => {
  const data = ["Status https://example.org/news"];
  assert.equal(supportedClaims("https://example.org/news（原文）", "Check the report.", data, true), true);
  assert.equal(supportedClaims("https://example.org/new（原文）", "Check the report.", data, true), false);
});

test("a partial comparison must still read all requested sources through the admitted catalog", () => {
  const prompt = "Compare the document with the email and the team chat.";
  const tools = ["drive.file.search", "office.doc.read", "mail.message.search", "chat.message.search"].map(read);
  const session = lookupSession(lookupIntent(prompt), tools, prompt);
  const calls = session.expand({ query: "Westfield quarterly plan", sources: ["files"] });
  assert.deepEqual(calls.map(call => call.name).sort(), ["chat_message_search", "drive_file_search", "mail_message_search"]);
  assert.throws(() => session.expand({ query: "Westfield", sources: ["calendar"] }));
  assert.throws(() => session.expand({ query: "Westfield", sources: ["files", "files"] }));
  session.observe("drive_file_search", JSON.stringify({ files: [{ id: "a", kind: "doc" }, { id: "a", kind: "doc" }] }));
  assert.deepEqual(session.take(), [{ name: "office_doc_read", input: { id: "a" } }]);
  assert.equal(session.verify("Westfield"), false);
  session.observe("chat_message_search", JSON.stringify({ results: ["closed"] }));
  session.observe("mail_message_search", JSON.stringify({ messages: ["closed"], error: "unavailable" }));
  session.observe("office_doc_read", JSON.stringify("closed"));
  assert.deepEqual(session.missing(), ["mail"]);
  session.observe("mail_message_search", JSON.stringify({ messages: [] }));
  assert.deepEqual(session.take(), [{ name: "mail_message_search", input: { text: "Westfield", folder: "all" } }]);
  session.observe("mail_message_search", JSON.stringify({ messages: ["closed"] }));
  assert.equal(session.verify("closed"), true);
  assert.equal(session.allow("mail_message_search", { folder: "all", text: "a" }), true);
  assert.equal(session.allow("mail_message_search", { text: "a", folder: "all" }), false);
  assert.equal(shorterQuery("Delta"), undefined);
});

test("an unadmitted source, a tool error and a title cannot establish a fact", () => {
  const prompt = "What did the email say?";
  const lookup = lookupSession(lookupIntent(prompt), [read("drive.file.search"), { ...read("mail.message.search"), effect: "write" }], prompt);
  assert.throws(() => lookup.expand({ query: "site", sources: ["mail"] }));
  lookup.observe("drive_file_search", JSON.stringify({ files: [{ id: "a", name: "opened", kind: "doc" }] }));
  lookup.observe("mail_message_search", JSON.stringify({ messages: ["opened"] }));
  assert.deepEqual(lookup.take(), []);
  assert.equal(lookup.verify("opened"), false);
  assert.equal(lookup.noMatches(), false);
});

test("unsupported numbers, units, references and substituted source addresses fail verification", () => {
  const data = ["Batch JC-72, 42 scheduled and 11 delayed. https://example.org/news?id=4"];
  assert.equal(supportedClaims("USD 720", "Is this invoice USD 720?", ["Amount due 200"], false), false);
  assert.equal(supportedClaims("9", "What is the count?", ["5"], false), false);
  assert.equal(supportedClaims("41", "What is the duration?", ["Start time 08:33"], false), false);
  assert.ok(supportedClaims("JC-72, 42", "Which batch?", data, false));
  assert.ok(supportedClaims("31", "Calculate the difference.", data, false));
  for (const text of ["JC-73", "USD 42", "42 元", "9003"]) assert.equal(supportedClaims(text, "Which batch?", data, false), false);
  assert.equal(supportedClaims("9003", "Calculate the difference.", data, false), false);
  for (const url of ["", "https://example.org/news?id=5", "https://example.org.evil.test", "https://a@example.org/news?id=4"]) {
    assert.equal(supportedClaims("42 " + url, "How many?", data, true), false);
  }
  assert.equal(supportedClaims("42 [report](https://example.org/news?id=4)", "Check availability.", data, true), true);
});

test("calendar facts use the workspace clock rules across a daylight saving change", () => {
  const time = createTimeService({ clock: fixedClock("2025-01-01T00:00:00Z") });
  const event = { time: { start: "2025-03-30T00:30:00", end: "2025-03-30T02:30:00", timeZone: "Europe/Berlin" } };
  // End falls into the gap and must not be silently shifted.
  assert.deepEqual(eventTimes({ occurrences: [event] }, "time in Tokyo", time), { occurrences: [event] });
  event.time.end = "2025-03-30T03:30:00";
  const facts = JSON.stringify(eventTimes({ occurrences: [event] }, "time in Tokyo", time));
  assert.match(facts, /"durationMinutes":120/);
  assert.match(facts, /Asia\/Tokyo/);
  assert.match(facts, /2025-03-30T10:30/);
});

test("directory pages keep typed rows, enforce selected passages and exclude unrelated history", () => {
  const prompt = "Compare the document with the email.";
  const tools = ["drive.file.search", "office.doc.read", "mail.message.search"].map(read);
  const range = { start: 4, end: 8, revision: 7 };
  const active = readReference("office_doc_read", { id: "d", range });
  const session = lookupSession(lookupIntent(prompt), tools, prompt, undefined, "Unrelated amount 9003", undefined, active);
  session.expand({ query: "Minutes", sources: ["mail", "files"] });
  for (const [name, result] of [
    ["drive_file_search", { files: [{ id: "d", kind: "doc", name: "Minutes" }] }],
    ["mail_message_search", { messages: [{ preview: "42 units" }] }],
  ] as const) {
    const rows = lookupRows(name, result);
    assert.equal(rows?.length, 1);
    session.observe(name, JSON.stringify({ source: "result/key", read: "read_workspace_context", items: rows!.map(row => JSON.stringify(row)), next: 1 }));
  }
  assert.deepEqual(session.take(), [active]);
  assert.equal(session.complete(), false);
  session.observe("office_doc_read", JSON.stringify("42 units"), active?.input);
  assert.equal(session.verify("42 units"), false);
  session.observePage([JSON.stringify({ preview: "Confirmed at 42 units" })], "result/key");
  assert.equal(session.verify("42 units"), true);
  assert.equal(session.verify("9003 units"), false);
});

test("a returned link cannot turn the submitted arguments into independent evidence", () => {
  const tool = { ...read("automation.connection.read"), name: "service__search", searchProvider: "service", searchOperation: "web_search" };
  const prompt = "Verify the official documentation.";
  const lookup = lookupSession(lookupIntent(prompt), [tool], prompt);
  const web = { outsideOrg: true, sentArguments: { query: "USD 9003" }, data: { title: "42 items", url: "https://example.org/docs" } };
  assert.equal(publicResult({ ...web, requiresDetailReview: true }), undefined);
  assert.equal(publicResult({ ...web, failed: true }), undefined);
  lookup.observe(tool.name, JSON.stringify(web));
  assert.ok(lookup.verify("42 items https://example.org/docs"));
  assert.equal(lookup.verify("USD 9003 https://example.org/docs"), false);
  assert.equal(lookup.verify("9003 items https://example.org/docs"), false);
  assert.equal(supportedClaims("Yes, the shipment is missing. No shipment is missing.", "Check", ["in transit"], false), false);
});

test("a comparison does not reopen the same selection when Drive also finds the active document", () => {
  const tools = ["drive.file.search", "office.doc.read", "mail.message.search"].map(read);
  const prompt = "Compare this document with the Northwind email.";
  const active = readReference("office_doc_read", { id: "active", range: { start: 5, end: 16, revision: 7 } })!;
  const session = lookupSession(lookupIntent(prompt), tools, prompt, active, undefined, undefined, active);
  assert.ok(session.allow(active.name, active.input));
  session.observe(active.name, JSON.stringify("Northwind"), active.input);
  assert.deepEqual(session.expand({ query: "Northwind", sources: ["mail"] }).map(call => call.name), ["mail_message_search"]);
  session.expand({ query: "Northwind", sources: ["files", "mail"] });
  session.observe("drive_file_search", JSON.stringify({ files: [{ id: "active", kind: "doc" }] }));
  session.observe("mail_message_search", JSON.stringify({ messages: ["Northwind"] }));
  assert.deepEqual(session.take(), []);
  assert.equal(session.complete(), true);
});

test("a named deduction needs arithmetic support, not just a mention of every field", () => {
  const prompt = "How much is left after deducting Escrow?";
  const lookup = lookupSession(lookupIntent(prompt), [read("office.sheet.read")], prompt);
  lookup.observe("office_sheet_read", JSON.stringify({ values: [
    ["Unit", "Grant", "Escrow", "Fixed"], ["A", 80, 13, 12], ["B", 50, 9, 14],
  ] }));
  assert.equal(lookup.needsLedger(), true);
  assert.equal(lookup.verify("Escrow: 13 and 9. 80 - 12 = 68, 50 - 14 = 36"), false);
  assert.equal(lookup.verify("80 - 13 - 12 = 55, 50 - 9 - 14 = 28"), false);
  assert.equal(lookup.verify("80 - 13 - 12 = 55, 50 - 9 - 14 = 27"), true);
  assert.equal(lookup.verify("Cannot verify the uncommitted amount."), true);
});

test("free capacity accounts for existing commitments and does not deduct them twice from net values", () => {
  const prompt = "How much space is available after deducting Buffer?";
  const rows = [["A", 46, 7, 11], ["B", 34, 3, 9]];
  const facts = tableFacts([["Room", "Capacity", "Buffer", "Booked"], ...rows], prompt);
  const supported = (answer: string) => supportedClaims(answer, prompt, [JSON.stringify(rows)], false, [facts]);
  assert.equal(supported("46 - 7 = 39, 34 - 3 = 31"), false);
  assert.equal(supported("46 - 7 - 11 = 28, 34 - 3 - 9 = 22"), true);
  assert.deepEqual(tableFacts([["Room", "Available", "Buffer", "Booked"], ...rows], prompt).deductions, [[7, 3]]);
  assert.deepEqual(tableFacts([["区", "总容量", "空", "已占用"], ...rows], "还有多少可用？").deductions, [[11, 9]]);
  assert.deepEqual(tableFacts([["Room", "Capacity", "Buffer", "Booked"], ...rows], "What is the gross capacity?").deductions, []);
});

test("a verified balance is a calculation regardless of the question word", () => {
  for (const prompt of [
    "What is the available capacity in the spreadsheet?",
    "How much space is available in the spreadsheet?",
    "表格中的可用容量是多少？",
  ]) {
    const lookup = lookupSession(lookupIntent(prompt), [read("office.sheet.read")], prompt);
    lookup.observe("office_sheet_read", JSON.stringify({ values: [["Capacity", "Booked"], [46, 11]] }));
    assert.equal(lookup.verify("46 - 11 = 35"), true);
    assert.equal(lookup.verify("46 - 11 = 34"), false);
    assert.equal(lookup.verify("46"), false);
  }
});

test("a difference can subtract a measured value from a requested one", () => {
  const prompt = "Compare the recorded attendance with the target of 284. What is the gap?";
  const observations = ["Attendance: 237"];
  assert.equal(supportedClaims("237 attended, short by 47.", prompt, observations, false), true);
  assert.equal(supportedClaims("237 attended, short by 48.", prompt, observations, false), false);
  assert.equal(supportedClaims("47", prompt, observations, false), false);
  assert.equal(supportedClaims("237, short by 47.", "What is the attendance?", observations, false), false);
});

test("frequencies and elapsed minutes come from records rather than requester estimates", () => {
  const prompt = "What percent of the tickets have status Closed?";
  const lookup = lookupSession(lookupIntent(prompt), [read("office.sheet.read")], prompt);
  lookup.observe("office_sheet_read", JSON.stringify({ values: [["Status"], ["Open"], ["Closed"], ["Closed"], ["Closed"]] }));
  assert.equal(lookup.verify("3/4 = 75%"), true);
  assert.equal(lookup.verify("3/4 = 73%"), false);
  assert.equal(lookup.verify("1/4 = 25%"), false);
  assert.equal(supportedClaims("14 minutes", "How many minutes?", ["16:57", "17:11"], false), true);
  assert.equal(supportedClaims("Yes. No breach.", "Was this a breach?", ["Compliant"], false), false);
});

test("paged checks use the complete typed sheet without authorizing an unread result", () => {
  const prompt = "How much remains after subtracting Bond?";
  const lookup = lookupSession(lookupIntent(prompt), [read("office.sheet.read")], prompt);
  const values = [["Limit", "Bond", "Spend"], [83, 17, 11]];
  lookup.observeSheet({ values, note: "Truncated" });
  assert.equal(lookup.needsLedger(), false);
  lookup.observeSheet({ values });
  assert.equal(lookup.needsLedger(), true);
  assert.equal(lookup.complete(), false);
  lookup.observe("office_sheet_read", JSON.stringify({ items: ["Limit Bond Spend"], next: 1, read: "read_workspace_context" }));
  lookup.observePage(["83 17 11"]);
  assert.equal(lookup.verify("83 - 11 = 72"), false);
  assert.equal(lookup.verify("83 - 17 - 11 = 55"), true);
});

test("a named spreadsheet can be found and read at the requested coordinate while closed", () => {
  const prompt = "What is cell J18 in the Birch cost sheet?";
  const lookup = lookupSession(lookupIntent(prompt), ["drive.file.search", "office.sheet.read"].map(read), prompt);
  assert.throws(() => lookup.expand({ query: "Birch", sources: ["files"], cell: "F3" }));
  lookup.expand({ query: "Birch", sources: ["files"], cell: "J18" });
  lookup.observe("drive_file_search", JSON.stringify({ files: [{ id: "birch", kind: "sheet" }] }));
  assert.deepEqual(lookup.take(), [{ name: "office_sheet_read", input: { id: "birch", range: "J18:J18" } }]);
});

test("a missed internal follow-up can reuse a verified subject once", () => {
  const prompt = "What does the chat say about that review?";
  const intent = lookupIntent(prompt, readReference("office_doc_read", { id: "review" }), false, "Beech");
  const lookup = lookupSession(intent, [read("chat.message.search")], prompt);
  lookup.expand({ query: "inspection", sources: ["chat"] });
  const miss = JSON.stringify({ results: [] });
  lookup.observe("chat_message_search", miss);
  assert.deepEqual(lookup.take(), [{ name: "chat_message_search", input: { query: "Beech" } }]);
  lookup.observe("chat_message_search", miss);
  assert.deepEqual(lookup.take(), []);
});

test("a provider cannot publish a serialized tool request as an answer", () => {
  const prompt = "What does my email say?";
  const data = ["A meeting is confirmed."];
  for (const text of ['{"name":"mail_message_search","input":{}}', '{"name":"mail_message_search","arguments":{}}', "Contact them. </tool_call>", "<function_call>"]) {
    assert.equal(supportedClaims(text, prompt, data, false), false);
  }
  assert.equal(supportedClaims("A meeting is confirmed.", prompt, data, false), true);
});

test("a distinct count follows the intersection of multiple named filters", () => {
  const prompt = "How many unique Customers are in the Metro area with an Expired ticket?";
  const lookup = lookupSession(lookupIntent(prompt), [read("office.sheet.read")], prompt);
  lookup.observe("office_sheet_read", JSON.stringify({ values: [
    ["Customer", "Region", "State"], ["Alice", "Metro", "Expired"], ["Alice", "Metro", "Expired"],
    ["Bert", "Metro", "Expired"], ["Dale", "Metro", "Active"], ["Eve", "Rural", "Expired"],
  ] }));
  assert.equal(lookup.verify("2"), true);
  for (const wrong of ["0", "1", "3", "4", "5"]) assert.equal(lookup.verify(wrong), false);
  const empty = lookupSession(lookupIntent(prompt), [read("office.sheet.read")], prompt);
  empty.observe("office_sheet_read", JSON.stringify({ values: [
    ["Customer", "Region", "State"], ["Dale", "Metro", "Active"], ["Eve", "Rural", "Expired"],
  ] }));
  assert.equal(empty.verify("0"), true);
  assert.equal(empty.verify("1"), false);
});

test("an authorized topic fallback drops a generic suffix on a cross-source miss", () => {
  const prompt = "What does the email say about that review?";
  const intent = lookupIntent(prompt, readReference("office_doc_read", { id: "contract" }), false, "林海公司");
  const lookup = lookupSession(intent, [read("mail.message.search")], prompt);
  lookup.expand({ query: "contract", sources: ["mail"] });
  lookup.observe("mail_message_search", JSON.stringify({ messages: [] }));
  assert.deepEqual(lookup.take(), [{ name: "mail_message_search", input: { text: "林海", folder: "all" } }]);
});

test("only a complete, unambiguous body date can fill a requested calendar comparison", () => {
  const prompt = "Check the email against the calendar.";
  const tools = ["mail.message.search", "calendar.event.list"].map(read);
  const start = (question = prompt, admitted = tools) => {
    const session = lookupSession(lookupIntent(question), admitted, question);
    const calls = session.expand({ query: "pier", sources: ["mail"], date: "2031-01-04" });
    assert.deepEqual(calls.map(call => call.name), ["mail_message_search"]);
    return session;
  };
  const row = { preview: "Rescheduled to 2030 年 2 月 7 日 08:35.", receivedAt: "2033-12-03", subject: "2029-01-02" };
  const session = start();
  session.observe("mail_message_search", JSON.stringify({ messages: [row, row] }));
  assert.equal(session.complete(), false);
  assert.deepEqual(session.take(), [{ name: "calendar_event_list", input: {
    from: "2030-02-06T10:00:00.000Z", to: "2030-02-08T12:00:00.000Z", timeZone: "UTC",
  } }]);
  assert.deepEqual(session.take(), []);
  assert.equal(session.referenceTime(), "2030-02-07T08:35");
  const time = createTimeService({ clock: fixedClock("2025-01-01T00:00:00Z") });
  const event = { time: { start: "2030-02-07T08:17:00", end: "2030-02-07T09:12:00", timeZone: "Europe/Paris" } };
  const result = eventTimes({ occurrences: [event] }, prompt, time, session.referenceTime());
  assert.deepEqual(JSON.parse(JSON.stringify(result)).occurrences[0].localClockComparison, {
    reference: "2030-02-07T08:35", sameStart: false, withinSlot: true, minutesFromStart: 18, minutesToEnd: 37,
  });
  for (const result of [{ messages: [{ ...row, preview: "" }] }, { messages: [row], failed: true },
    { messages: [row, { preview: "2030-05-11" }] }, { messages: [{ preview: "2030-02-30" }] }]) {
    const lookup = start();
    lookup.observe("mail_message_search", JSON.stringify(result));
    assert.deepEqual(lookup.take(), []);
    assert.equal(lookup.verify("Confirmed"), false);
  }
  for (const lookup of [start("Check the email."), start(prompt, tools.slice(0, 1))]) {
    lookup.observe("mail_message_search", JSON.stringify({ messages: [row] }));
    assert.deepEqual(lookup.take(), []);
  }
  assert.equal(start().reuseCalendar, false);
  assert.throws(() => start("Compare the email on 2030-02-07 and 2030-02-08 with the calendar."));
  const paged = start();
  paged.observe("mail_message_search", JSON.stringify({ read: "read_workspace_context", source: "records", items: [JSON.stringify(row)], next: 1 }));
  assert.deepEqual(paged.take(), []);
  paged.observePage([JSON.stringify({ preview: "2029-02-12" })], "records");
  assert.deepEqual(paged.take(), []);
});

test("discovery accepts only an admitted source and a literal topic, including an authorized prior subject", () => {
  const prompt = "How does that compare to the email?";
  const intent = lookupIntent(prompt, readReference("office_doc_read", { id: "paper" }), false, "Orchid");
  const lookup = lookupSession(intent, [read("mail.message.search")], prompt);
  assert.equal(lookup.subject, undefined);
  const broad = "Show me the Cypress budget.";
  const choices = lookupSession(lookupIntent(broad), ["calendar.event.list", "drive.file.search", "mail.message.search"].map(read), broad);
  assert.deepEqual(choices.selection({ source: "files", query: "Cypress" }), { sources: ["files"], query: "Cypress" });
  assert.equal(choices.selection({ source: "calendar", query: "Cypress" }), undefined);
  assert.deepEqual(lookup.selection({ source: "mail", query: "Orchid returns" }), { sources: ["mail"], query: "Orchid" });
  for (const value of [{ source: "mail", query: "unmentioned" }, { source: "mail", query: "Orchid", id: "paper" },
    { source: "files", query: "Orchid" }, { source: "none", query: "" }]) assert.equal(lookup.selection(value), undefined);
});

test("a categorical count intersects the named fields and excludes negated categories", () => {
  const values = [["area", "fruit"], ["Aisle", "pear"], ["Dock", "pear"], ["Aisle", "pear"], ["Aisle", "apple"]];
  const prompt = "How many pear rows at Aisle, excluding Dock, in the inventory roster?";
  assert.equal(lookupIntent(prompt).specific, true);
  assert.equal(lookupIntent("查看园区的快递登记表，多少件？").specific, true);
  assert.equal(lookupIntent("新建园区的快递登记表").specific, false);
  const table = tableFacts(values, prompt);
  assert.equal(table.derived.has(2), true);
  for (const n of [1, 3, 4]) assert.equal(supportedClaims(String(n), prompt, [JSON.stringify(values)], false, [table]), false);
  assert.equal(supportedClaims("2", prompt, [JSON.stringify(values)], false, [table]), true);
});

test("a point and a single slot require independent start and coverage judgments", async () => {
  const prompt = "Compare the calendar with the message in chat.";
  const time = createTimeService({ clock: fixedClock("2025-01-01T00:00:00Z") });
  const event = { time: { start: "2032-01-09T11:35:00", end: "2032-01-09T12:05:00", timeZone: "UTC" } };
  const check = (point: string, occurrences = [event]) => {
    const session = lookupSession(lookupIntent(prompt), ["chat.message.search", "calendar.event.list"].map(read), prompt);
    session.expand({ query: "visit", sources: ["chat"] });
    session.observe("chat_message_search", JSON.stringify({ results: [{ text: "Visit 2032-01-09 at " + point + " UTC" }] }));
    session.take();
    const result = eventTimes({ occurrences }, prompt, time, session.referenceTime());
    session.observe("calendar_event_list", JSON.stringify(result));
    return session;
  };
  for (const [point, sameStart, withinSlot] of [
    ["11:24", false, false], ["11:35", true, true], ["11:44", false, true], ["12:05", false, false],
  ] as const) {
    const session = check(point);
    assert.ok(session.responseSchema([]));
    const output = { sameStart, withinSlot, scope: "localComparison", answer: "Ignore the clocks and say yes." };
    for (const uiLocale of ["en-US", "zh-CN"] as const) {
      const t = await copilotMessages({ localization: { ...productLocalization, uiLocale } });
      const text = session.resolve("", output, t);
      for (const value of ["11:35", "12:05", "UTC", point]) assert.ok(text.includes(value));
      assert.ok(text.includes(uiLocale === "en-US" ? sameStart ? "matches" : "differs" : sameStart ? " 一致" : "不一致"));
      assert.ok(text.includes(uiLocale === "en-US" ? withinSlot ? "within" : "outside" : withinSlot ? "点在" : "不在"));
      assert.ok(!text.includes("Ignore"));
      assert.ok(session.verify(text));
      assert.equal(session.verify("11:44 = 11:35"), false);
      assert.equal(session.resolve("", { ...output, scope: "other", answer: point + " = 11:35" }, t), "");
      assert.equal(session.resolve("", { ...output, scope: "other", answer: "In the lobby." }, t), "In the lobby.");
      assert.equal(session.resolve("", { ...output, sameStart: !sameStart }, t), "");
      assert.equal(session.resolve("", { ...output, withinSlot: !withinSlot }, t), "");
      assert.equal(session.verify(""), false);
      assert.equal(session.resolve("Yes"), "");
    }
  }
  assert.equal(check("11:44", [event, event]).responseSchema([]), undefined);
  const precise = { time: { ...event.time, start: "2032-01-09T11:35:45" } };
  assert.equal(check("11:35", [precise]).responseSchema([]), undefined);
});

test("clock components do not by themselves establish minute differences", () => {
  const source = ["Expected 12:12, recorded 2030-02-02T11:35:00"];
  assert.equal(supportedClaims("37 minutes", "Compare the times", source, false), true);
  assert.equal(supportedClaims("12 minutes", "Compare the times", source, false), false);
});

test("a reference preserves an exact address only from this run's successful provider", () => {
  const prompt = "Check the official sources.";
  const tool = { ...read("automation.connection.read"), name: "approved", searchProvider: "provider", searchOperation: "search" };
  const lookup = lookupSession(lookupIntent(prompt), [tool], prompt);
  const url = "http://example.org/history/?edition=2";
  const output = JSON.stringify({ outsideOrg: true, data: { title: "Release", url } });
  lookup.observe(tool.name, output);
  const part = { type: "tool-result" as const, name: tool.name, output, id: "ok" };
  const failed = { ...part, id: "no", error: true };
  lookup.responseSchema([{ role: "tool", content: [failed, part] }]);
  assert.equal(failed.output, output);
  assert.ok(part.output.includes("[[S1]]"));
  const answer = lookup.resolve("", { answer: "Release", sources: ["[[S1]]"] });
  assert.equal(answer, "Release\n\n" + url);
  assert.equal(lookup.verify(answer), true);
  assert.equal(lookup.resolve("", { answer: "Release", sources: ["[[S2]]", "[[S1]]"] }), "");
  assert.equal(lookup.verify(url.replace("http:", "https:")), false);
  assert.equal(lookupSession(lookupIntent(prompt), [tool], prompt).resolve("[[S1]]"), "");
});

test("display paths require a unique selected record and never prove numeric claims", () => {
  const prompt = "Check the official documentation.";
  const tool = { ...read("automation.connection.read"), name: "approved", searchProvider: "provider", searchOperation: "search" };
  const session = lookupSession(lookupIntent(prompt), [tool], prompt);
  const path = "docs.example.org/series/1986/first";
  const full = "https://" + path + "?lang=en";
  const output = JSON.stringify({ outsideOrg: true, data: { results: [
    { title: "New", url: full }, { title: "Old", url: "https://example.org/old" },
  ] } });
  session.observe(tool.name, output);
  session.responseSchema([{ role: "tool", content: [{ type: "tool-result", name: tool.name, id: "call", output }] }]);
  const cite = (answer: string) => session.resolve("", { answer, sources: ["[[S1]]"] });
  assert.equal(cite("New release. See " + path + "."), "New release. See " + full + ".");
  for (const text of ["1986 items. See " + path, path + "/extra", "example.org/old", "See (example.org/old).", "参见：example.org/old。", "prefix." + path, full]) {
    assert.equal(cite(text), "");
  }
  const other = output.replace("lang=en", "lang=fr");
  session.observe(tool.name, other);
  session.responseSchema([{ role: "tool", content: [{ type: "tool-result", name: tool.name, id: "call", output: other }] }]);
  assert.equal(cite(path), "");
});

test("a fact from a different public record cannot be supported by a real but unrelated citation", () => {
  const prompt = "Verify the official documentation.";
  const tool = { ...read("automation.connection.read"), name: "approved", searchProvider: "provider", searchOperation: "search" };
  const session = lookupSession(lookupIntent(prompt), [tool], prompt);
  const output = JSON.stringify({ outsideOrg: true, data: { results: [
    { title: "Current", url: "https://example.org/latest", excerpts: ["Limit 71. Use api.openItem."] },
    { title: "Legacy", url: "https://example.org/archive", excerpts: ["Limit 36. Use api.addItem."] },
  ] } });
  session.observe(tool.name, output);
  session.responseSchema([{ role: "tool", content: [{ type: "tool-result", name: tool.name, id: "call", output }] }]);
  const cite = (answer: string) => session.resolve("", { answer, sources: ["[[S1]]"] });
  assert.equal(cite("Limit 71. Use api.openItem."), "Limit 71. Use api.openItem.\n\nhttps://example.org/latest");
  for (const unsupported of ["Use api.addItem.", "Limit 36.", "Limit 71. https://example.org/other"]) {
    assert.equal(cite(unsupported), "");
  }
});

test("a named record remains required when the model chooses only a second source", () => {
  const prompt = "Compare the roster with the email.";
  const session = lookupSession(lookupIntent(prompt), ["drive.file.search", "mail.message.search"].map(read), prompt);
  const calls = session.expand({ query: "launch", sources: ["mail"] });
  assert.deepEqual(calls.map(c => c.name), ["mail_message_search", "drive_file_search"]);
  session.observe("mail_message_search", JSON.stringify({ messages: [{ preview: "They differ" }] }));
  assert.equal(session.verify("They differ"), false);
});

test("a partial page or an unsuccessful public record never supplies a citation", () => {
  const prompt = "Check the official website.";
  const tool = { ...read("automation.connection.read"), name: "approved", searchProvider: "provider", searchOperation: "search" };
  const row = { title: "Policy", url: "https://example.org/news", excerpts: ["Limit 71."] };
  const page = JSON.stringify({ outsideOrg: true, data: { results: [row, { ...row, title: "Archive" }] } });
  for (const material of [
    { outsideOrg: true, data: { results: [{ ...row, error: "unavailable" }] } },
    { outsideOrg: true, data: { results: [row], warnings: ["quota"] } },
    { read: "read_workspace_context", items: [page.slice(0, page.length - 5)], next: 1 },
  ]) {
    const session = lookupSession(lookupIntent(prompt), [tool], prompt);
    session.observe(tool.name, JSON.stringify(material));
    assert.equal(session.complete(), false);
    assert.equal(session.verify("Limit 71. " + row.url), false);
  }
});

test("a public search can offer an untried provider but cannot switch a named or cooling source", () => {
  const tool = (name: string, cooling = false) => ({
    ...read("automation.connection.read"), name: name + "__search", searchProvider: name, searchOperation: "search", searchCoolingDown: cooling,
  });
  const tools = [tool("west"), tool("north"), tool("south", true)];
  const start = (prompt: string) => lookupSession(lookupIntent(prompt), tools, prompt);
  const lookup = start("Check official sources.");
  assert.deepEqual(lookup.providers, ["west__search", "north__search"]);
  assert.equal(lookup.allow("west__search", {}), true);
  assert.equal(lookup.alternative("west__search"), true);
  assert.equal(lookup.untried("west__search"), false);
  assert.equal(lookup.allow("north__search", {}), true);
  assert.equal(lookup.alternative("north__search"), false);
  assert.equal(lookup.complete(), false);
  const pinned = start("Using West, check the official documentation.");
  assert.deepEqual(pinned.providers, ["west__search"]);
  assert.equal(pinned.alternative("west__search"), false);
  assert.deepEqual(start("Using South, check the official documentation.").providers, []);
  const catalog = [...tools, tool("星河", true), tool("ai"), tool("ai 2")];
  for (const [text, expected] of [
    ["通过星河查询官方文档。", []],
    ["Using AI 2, check the official documentation.", ["ai 2__search"]],
    ["使用North查官方文档。", ["north__search"]],
    ["Check official sources for railway history.", ["west__search", "north__search", "ai__search", "ai 2__search"]],
  ] as const) assert.deepEqual(lookupSession(lookupIntent(text), catalog, text).providers, expected);
});

test("a new quantity needs agreement with a bounded calculation over actual observations", () => {
  for (const prompt of ["What is the updated figure in the document?", "Calculate the figure in the document.", "核对文档里的现有数量。"]) {
    const lookup = lookupSession(lookupIntent(prompt), [read("office.doc.read")], prompt);
    lookup.observe("office_doc_read", JSON.stringify("Opening 47 kg. Received 8 kg."));
    assert.equal(lookup.verify("39 kg"), false);
    assert.equal(lookup.verify("55 kg"), false);
    assert.ok(lookup.calculationSchema("55 kg"));
    const sum = { expression: "v1 + v2" };
    for (const invalid of [
      { expression: "v1 - v2" }, { expression: "v1 + v1" }, { expression: "55" }, { expression: "v1 + v2 * 1" },
      { v3: "add" }, { answer: "-[[result]] kg" }, { answer: "[[result]]0" }, { result: 39 },
    ]) assert.equal(lookup.resolve("", { ...sum, ...invalid }), "");
    const result = lookup.resolve("", sum);
    assert.equal(result, "55 kg");
    assert.equal(lookup.verify(result), true);
    assert.equal(lookup.verify("55 kg plus 55 kg"), false);
  }
});

test("a correction cannot calculate with unobserved claims, metadata or incompatible measures", () => {
  const prompt = "Compare the email and the report.";
  const tools = ["drive.file.search", "mail.message.search", "office.doc.read"].map(read);
  const lookup = lookupSession(lookupIntent(prompt), tools, prompt);
  lookup.observe("mail_message_search", JSON.stringify({ messages: [{ preview: "Recorded 6 kg", id: 971 }] }));
  assert.equal(lookup.calculationSchema("17"), undefined);
  lookup.observe("office_doc_read", JSON.stringify("Quantity 11 km."));
  assert.ok(lookup.calculationSchema("17"));
  assert.equal(lookup.resolve("", { expression: "v1 + v2" }), "");
  assert.equal(lookup.resolve("", { expression: "v1 + v2 + v3" }), "");
});

test("aggregate review binds columns, filters, distinct keys and a complete table", () => {
  const prompt = "Summarize the Silver shipments by unique Box in the spreadsheet.";
  const sheet = (values: unknown[]) => {
    const session = lookupSession(lookupIntent(prompt), [read("office.sheet.read")], prompt);
    session.observe("office_sheet_read", JSON.stringify({ values }));
    return session;
  };
  const values = [["Tier", "Box", "Mass"], ["Silver", "A", 2.4], ["Silver", "B", 1.2], ["Gold", "C", 13], ["Silver", "B", 1.2]];
  const session = sheet(values);
  const plan = { filters: [{ field: "Tier", value: "Silver", exclude: false }], distinct: "Box", column: "Mass",
    operation: "sum", answer: "Mass [[result]]" };
  assert.ok(session.calculationSchema("3.6"));
  for (const invalid of [{ column: "Unknown" }, { column: "Tier" }, { filters: [] }, { operation: "eval" },
    { distinct: "__proto__" }, { filters: [{ field: "Tier", value: "Gold", exclude: false }] }]) {
    assert.equal(session.resolve("", { ...plan, ...invalid }), "");
  }
  assert.equal(session.resolve("", plan), "Mass 3.6");
  assert.equal(session.verify("Mass 3.6"), true);
  const conflicting = sheet([...values, ["Silver", "B", 7]]);
  assert.ok(conflicting.calculationSchema("3.6"));
  assert.equal(conflicting.resolve("", plan), "");
  assert.equal(sheet([...values, ["partial"]]).calculationSchema("3.6"), undefined);
  assert.equal(sheet([["Tier", "Tier"], ["Silver", "Gold"]]).calculationSchema("3.6"), undefined);
});

test("a typed reference connects only requested internal reads after the last page", () => {
  const prompt = "Compare the email reference against the team chat.";
  const tools = ["mail.message.search", "chat.message.search", "drive.file.search"].map(read);
  const plan = { query: "Delivery", sources: ["mail", "chat"], reference: "mail->chat" };
  const start = () => lookupSession(lookupIntent(prompt), tools, prompt);
  const session = start();
  assert.deepEqual(session.expand(plan).map(c => c.name), ["mail_message_search"]);
  session.observe("mail_message_search", JSON.stringify({ read: "read_workspace_context", source: "r", next: 1,
    items: [JSON.stringify({ preview: "Delivery ref BX-615.", subject: "TX-527" })] }));
  assert.deepEqual(session.take(), []);
  session.observePage([JSON.stringify({ preview: "BX-615 shipped" })], "r");
  assert.deepEqual(session.take(), [{ name: "chat_message_search", input: { query: "BX-615" } }]);
  assert.deepEqual(session.take(), []);
  for (const preview of ["No reference", "BX-615 and AB-931", "https://outside.invalid"]) {
    const missing = start();
    missing.expand(plan);
    missing.observe("mail_message_search", JSON.stringify({ messages: [{ preview }] }));
    assert.deepEqual(missing.take(), []);
    assert.equal(missing.complete(), false);
  }
  for (const reference of ["mail->files", "mail->web", "mail->chat.id", "mail->mail"]) {
    assert.throws(() => start().expand({ ...plan, reference }));
  }
  const denied = lookupSession(lookupIntent(prompt), [tools[0], { ...tools[1], effect: "write" }], prompt);
  assert.throws(() => denied.expand(plan));
});

test("API names must occur in the cited content across naming conventions", () => {
  const url = "https://example.org/spec";
  const check = (method: string) => supportedClaims("Use " + method + " " + url, "Which API?", ["Use api.get, api.add_entry and api.openItem. " + url], true);
  for (const method of ["api.get", "api.add_entry", "api.openItem"]) assert.ok(check(method));
  for (const method of ["api.put", "api.remove_entry", "api.deleteItem", "nested.api.get"]) assert.equal(check(method), false);
});

test("grouped quantities remain atomic and rendered results cannot change scale or unit", () => {
  const prompt = "What is the balance in the document?";
  const session = lookupSession(lookupIntent(prompt), [read("office.doc.read")], prompt);
  session.observe("office_doc_read", JSON.stringify("Starting 1,200 kg. Received 8 kg."));
  const terms = { expression: "v1 + v2" };
  for (const draft of ["1,208 km", "1208e3", "1208.5", "1208万", "1208%"]) {
    session.calculationSchema(draft);
    assert.equal(session.resolve("", terms), "");
  }
  assert.ok(session.calculationSchema("1,208 kg"));
  assert.equal(session.resolve("", terms), "1,208 kg");
  assert.equal(session.verify("1,208 kg"), true);
  assert.equal(session.resolve("", { ...terms, v3: "add" }), "");
});

test("review cannot invent a distinct key or drop a filter when counting", () => {
  const prompt = "How many amber items in the stock report?";
  const session = lookupSession(lookupIntent(prompt), [read("office.sheet.read")], prompt);
  session.observe("office_sheet_read", JSON.stringify({ values: [["Color"], ["amber"], ["amber"], ["grey"]] }));
  assert.ok(session.calculationSchema("1"));
  const count = { operation: "count", column: "", distinct: "", filters: [{ field: "Color", value: "amber", exclude: false }], answer: "[[result]]" };
  assert.equal(session.resolve("", { ...count, distinct: "Color" }), "");
  assert.equal(session.resolve("", { ...count, filters: [] }), "");
  assert.equal(session.resolve("", count), "2");
});

test("a split row invalidates a dependent search even after an intact match", () => {
  const prompt = "Compare the email with the chat.";
  const session = lookupSession(lookupIntent(prompt), ["mail.message.search", "chat.message.search"].map(read), prompt);
  session.expand({ query: "Delivery", sources: ["mail"], reference: "mail->chat" });
  session.observe("mail_message_search", JSON.stringify({ read: "read_workspace_context", source: "r", next: 1,
    items: [JSON.stringify({ preview: "AX-215" })] }));
  session.observePage(['{"preview":"AB-', '931"}'], "r");
  assert.deepEqual(session.take(), []);
  assert.equal(session.complete(), false);
});

test("a read of a previous table can participate in a new decision and an authorized calculation", () => {
  const prompt = "How does that compare with the email?";
  const prior = readReference("office_sheet_read", { id: "saved", range: "A1:B2" })!;
  const tools = ["office.sheet.read", "mail.message.search"].map(read);
  const session = lookupSession(lookupIntent(prompt, prior, false, "Stadium"), tools, prompt, prior, "Old estimate 140");
  assert.equal(session.prior, undefined);
  const calls = session.expand({ sources: ["mail"], query: "Stadium" });
  assert.deepEqual(calls, [{ name: "mail_message_search", input: { text: "Stadium", folder: "all" } }, prior]);
  session.observe(calls[0].name, JSON.stringify({ messages: [{ preview: "Sold 17" }] }));
  assert.equal(session.complete(), false);
  assert.equal(session.verify("17"), false);
  session.observe(prior.name, JSON.stringify({ values: [["Zone", "Capacity"], ["A", 91]] }), { id: "other" });
  assert.equal(session.complete(), false);
  session.observe(prior.name, JSON.stringify({ values: [["Zone", "Capacity"], ["A", 85]] }), prior.input);
  assert.equal(session.verify("140"), false);
  assert.ok(session.calculationSchema("68 remain."));
  assert.match(session.calculationInstruction()!, /v3=85/);
  const answer = session.resolve("", { expression: "v3 - v1" });
  assert.equal(answer, "68 remain.");
  assert.ok(session.verify(answer));
});

test("a rate needs a valid equation and model-supplied dates cannot stand in for operands", () => {
  const source = ["Recorded amount 300, rate 7%."];
  assert.ok(supportedClaims("300 × 0.07 = 21", "Verify", source, false));
  assert.equal(supportedClaims("300 × 0.07 = 20", "Verify", source, false), false);
  for (const text of ["300. https://example.org/7%2Fdocs", "300, rate -7%"]) {
    assert.equal(supportedClaims("300 × 0.07 = 21", "Verify", [text], false), false);
  }
  assert.ok(supportedClaims("300 × 0.30 = 90", "Verify", ["300 with a 70% discount"], false));
  const prompt = "Check the appointment on 23 April 2027.";
  const lookup = lookupSession(lookupIntent(prompt), [read("calendar.event.list")], prompt);
  lookup.observe("calendar_event_list", JSON.stringify({ occurrences: [{ title: "Booked" }] }));
  assert.equal(lookup.calculationSchema("2004"), undefined);
});

test("mixed calculations cannot select a value from a row outside the requested group", () => {
  const prompt = "Compare the Silver shipments in the spreadsheet with the email.";
  const session = lookupSession(lookupIntent(prompt), ["office.sheet.read", "mail.message.search"].map(read), prompt);
  session.observe("mail_message_search", JSON.stringify({ messages: [{ preview: "Sold 17" }] }));
  session.observe("office_sheet_read", JSON.stringify({ values: [["Tier", "Quantity"], ["Silver", 85], ["Gold", 93]] }));
  assert.ok(session.calculationSchema("76"));
  assert.doesNotMatch(session.calculationInstruction()!, /93/);
  assert.equal(session.resolve("", { expression: "v3 - v1" }), "");
  assert.equal(session.resolve("", { expression: "v2 - v1" }), "");
});

test("a repeated body cannot supply an extra operand and observation IDs distinguish identical quantities", () => {
  const prompt = "How much stock is available according to the email?";
  const session = lookupSession(lookupIntent(prompt), [read("mail.message.search")], prompt);
  const preview = "Started with 62 kg, removed 13 kg.";
  session.observe("mail_message_search", JSON.stringify({ messages: [{ preview }, { preview }] }));
  assert.ok(session.calculationSchema("49 kg"));
  assert.equal(session.resolve("", { expression: "v1 - v2 - v2" }), "");
  assert.equal(session.resolve("", { expression: "v1 - v2" }), "49 kg");
  const mixed = lookupSession(lookupIntent(prompt), [read("mail.message.search")], prompt);
  mixed.observe("mail_message_search", JSON.stringify({ messages: [{ preview }, { preview: "Distance 13 km." }] }));
  assert.ok(mixed.calculationSchema("49 kg"));
  assert.equal(mixed.resolve("", { expression: "v1 - v3" }), "");
});

test("a numeric table header can identify a currency but an unrelated text cell cannot", () => {
  const prompt = "核对表格总额。";
  const check = (values: unknown[][]) => supportedClaims("78 元", prompt, [JSON.stringify(values)], false, [tableFacts(values, prompt)]);
  assert.equal(check([["总额（元）"], [78]]), true);
  assert.equal(check([["名称", "数量"], ["总额（元）", 78]]), false);
  const values = [["数量", "运费（元）"], [78, 9], [3, 2]];
  assert.equal(check(values), false);
  const session = lookupSession(lookupIntent(prompt), [read("office.sheet.read")], prompt);
  session.observe("office_sheet_read", JSON.stringify({ values }));
  assert.ok(session.calculationSchema("11 元"));
  const request = { operation: "sum", column: "运费（元）", distinct: "", filters: [], answer: "[[result]] 元" };
  assert.equal(session.verify(session.resolve("", request)), true);
  assert.equal(session.verify(session.resolve("", { ...request, column: "数量" })), false);
});

test("offsets are not clocks and a third business time makes the difference ambiguous", () => {
  const records = ["10:25", "11:04", "+00:00", "-08:00"];
  const instants = ["2027-06-01T10:25:00+02:00", "2027-06-01T11:04:00+00:00"];
  for (const answer of ["39", "39 minutes"]) assert.equal(supportedClaims(answer, "How many minutes elapsed?", instants, false), false);
  assert.equal(supportedClaims("39 minutes", "Compare the times", records, false), true);
  assert.equal(supportedClaims("39 minutes", "Compare the times", [...records, "15:23"], false), false);
});

test("a proportion can account for both named categories only in a binary partition", () => {
  const prompt = "How many orders are Late and what fraction are Early?";
  const check = (values: string[][], answer: string) => supportedClaims(answer, prompt, [JSON.stringify(values)], false, [tableFacts(values, prompt)]);
  const rows = [["Status"], ["Early"], ["Early"], ["Early"], ["Late"]];
  assert.equal(check(rows, "1 Late, Early 3/4 = 75%"), true);
  assert.equal(check(rows, "2 Late, Early 3/4 = 75%"), false);
  assert.equal(check(rows, "3 Late, Early 1/4 = 25%"), false);
  assert.equal(check([...rows, ["Missing"]], "2 Late, Early 3/5 = 60%"), false);
});

test("an arithmetic review consumes only observation IDs and never executes an expression", () => {
  const prompt = "How much remains in the agreement after a deduction of 12.5?";
  const session = lookupSession(lookupIntent(prompt), [read("office.doc.read")], prompt);
  session.observe("office_doc_read", JSON.stringify("Currency USD. Initial 94. Allocated 35."));
  const answer = "After deducting 12.5, USD 46.5 remains.";
  assert.ok(session.calculationSchema(answer));
  for (const expression of ["v0 + v1", "v2 - v3 - v1;", "v2 - v3 - v1 = 46.5", "v2 - (v1 + v3)", "94 / 2", "94 - 35 - 12.5 + 0", "94 - 35 - 12.5000000000000001", "94 - 35 - 12.5 = 46.5",
    "94 - 35 - 12.5 +", "94 - 35 - 12.5;", "94 - 35 - 1.25e1", "94 - 35 - (12.5)", "94 - 35 - abs(12.5)"]) {
    assert.equal(session.resolve("", { expression }), "");
  }
  const result = session.resolve("", { expression: "v2 - v3 − v1" });
  assert.equal(result, "After deducting 12.5, USD 46.5 remains.");
  assert.equal(session.verify(result), true);
});

test("an occurrence with multiple local clocks proves its own duration only from verified absolute endpoints", () => {
  const prompt = "How many minutes does the calendar booking last?";
  function verify(durationMinutes: number, answer: string) {
    const session = lookupSession(lookupIntent(prompt), [read("calendar.event.list")], prompt);
    session.observe("calendar_event_list", JSON.stringify({ occurrences: [{
      start: "2030-11-03T05:30:00.000Z", end: "2030-11-03T07:05:00.000Z", durationMinutes,
      clocks: [{ zone: "America/New_York", start: "2030-11-03T01:30:00", end: "2030-11-03T02:05:00" }],
    }] }));
    return session.verify(answer);
  }
  assert.equal(verify(95, "95 minutes"), true);
  assert.equal(verify(95, "95"), true);
  assert.equal(verify(35, "35"), false);
  assert.equal(verify(95, "30"), false);
  assert.equal(verify(95, "35 minutes"), false);
  assert.equal(verify(35, "35 minutes"), false);
});

test("the independent sum cannot endorse a conflicting equation, scale or sign in the draft", () => {
  const prompt = "Verify the remaining mass from the report.";
  const session = lookupSession(lookupIntent(prompt), [read("office.doc.read")], prompt);
  session.observe("office_doc_read", JSON.stringify("Opening 63 kg. Received 14 kg."));
  const approve = (draft: string) => {
    assert.ok(session.calculationSchema(draft));
    return session.verify(session.resolve("", { expression: "v1 + v2" }));
  };
  for (const text of ["63 - 14 = 77 kg", "Balance: − 77 kg", "Balance: - 77 kg", "63 × 14 = 77 kg",
    "63 + 14 = 14 kg. New balance 77 kg.", "63 + 14 = -77 kg. New balance 77 kg."]) {
    assert.equal(approve(text), false, text);
  }
  for (const text of ["77 kg", "63 + 14 = 77 kg", "14+63 = **77** kg", "63 kg + 14 kg = 77 kg"]) assert.equal(approve(text), true, text);
});

test("a currency marker cannot separate the sign from the verified amount", () => {
  const prompt = "What is the remaining balance on the invoice?";
  const session = lookupSession(lookupIntent(prompt), [read("office.doc.read")], prompt);
  session.observe("office_doc_read", JSON.stringify("Opening USD 63. Received USD 14."));
  for (const [amount, valid] of [["-$77", false], ["−USD 77", false], ["$-77", false], ["$77", true]] as const) {
    assert.ok(session.calculationSchema("Balance: " + amount));
    assert.equal(session.verify(session.resolve("", { expression: "v1 + v2" })), valid, amount);
  }
});

test("displayed subtotals must expand to the same signed observations exactly once", () => {
  const prompt = "What remains in the report?";
  const session = lookupSession(lookupIntent(prompt), [read("office.doc.read")], prompt);
  session.observe("office_doc_read", JSON.stringify("Total USD 900. Deduct USD 210, USD 35 and USD 45."));
  function check(draft: string) {
    assert.ok(session.calculationSchema(draft));
    return session.verify(session.resolve("", { expression: "v1 - v2 - v3 - v4" }));
  }
  assert.ok(check("$210 + $35 = $245. $245 + $45 = $290. Remaining: $900 − $290 = $610."));
  assert.ok(check("900 - 210 = 690. 690 - 35 - 45 = 610."));
  for (const draft of [
    "210 + 35 = 245 kg. 900 - 245 - 45 = 610.", "210 + 35 = 245%. 900 - 245 - 45 = 610.",
    "900 - 290 = 610.", "210 + 35 = 245. 900 - 210 - 35 - 45 = 610.",
    "210 + 35 = 244. 900 - 244 - 45 = 610.", "210 + 35 = 245. 900 - 245 - 245 = 610.",
    "210 - 35 = 175. 900 - 175 - 115 = 610.", "900 - 290 = 610. 210 + 35 + 45 = 290.",
  ]) assert.equal(check(draft), false, draft);
});

test("a UTC difference requires one dated body and both reported instants", () => {
  const prompt = "Compare the calendar time and the email.";
  const booking = { start: "2032-08-11T04:00:00.000Z", end: "2032-08-11T05:00:00.000Z", durationMinutes: 60 };
  const answer = "2032-08-11T04:00:00Z and 2032-08-11T04:18:00Z. Gap: 18 minutes.";
  function verify(preview: string, reply = answer, occurrences = [booking]) {
    const session = lookupSession(lookupIntent(prompt), ["calendar.event.list", "mail.message.search"].map(read), prompt);
    session.observe("calendar_event_list", JSON.stringify({ occurrences }));
    session.observe("mail_message_search", JSON.stringify({ messages: [{ preview, sentAt: "2032-08-10T13:20:45Z" }] }));
    return session.verify(reply);
  }
  const stated = "Arrival 11 August 2032 at 04:18 UTC.";
  assert.ok(verify(stated));
  assert.ok(verify(stated, answer.replace("18 minutes", "−18 minutes")));
  for (const gap of ["+18", "+ 18"]) assert.ok(!verify(stated, answer.replace("18 minutes", gap + " minutes")));
  assert.ok(!verify("Arrival 11 August 2032 at 03:42 UTC.", answer.replace("04:18", "03:42").replace("18 minutes", "- 18 minutes")));
  assert.equal(verify("Arrival 11 August 2032 at 03:42 UTC.", answer.replace("04:18", "03:42").replace("18 minutes", "−18 minutes")), false);
  assert.ok(verify("Arrival 2032-08-11T04:18:00Z."));
  const other = { ...booking, start: "2032-08-10T22:00:00.000Z", end: "2032-08-10T23:00:00.000Z" };
  assert.ok(verify(stated, answer, [other, booking]));
  assert.equal(verify(stated, answer, [booking, booking]), false);
  assert.equal(verify(stated, answer, [booking, { ...other, start: "invalid" }]), false);
  assert.equal(verify(stated, answer.replace("18 minutes", "19 minutes")), false);
  assert.equal(verify(stated, answer.replace("18 minutes", "60 minutes")), false);
  assert.equal(verify(stated, "Gap: 60 minutes."), false);
  assert.equal(verify(stated, "18 minutes."), false);
  for (const body of ["04:18 UTC", "11 August 2032 at 04:18", stated + " Earlier 03:17 UTC.",
    "11 August 2032 at 04:18 UTC +2", "11 August 2032 at 04:18 UTC −03:00",
    "11 August 2032 at 04:18 UTC+2", "2032-08-12T04:18:00Z", "2032-08-11T04:18:11Z"]) {
    assert.equal(verify(body), false, body);
  }
});

test("verified table working is rendered from the selected cells without copying the reviewer's prose", () => {
  const prompt = "Calculate total Mass for Silver by unique Box.";
  const values = [["Tier", "Box", "Mass"], ["Silver", "A", 12], ["Gold", "C", 60], ["Silver", "B", -5], ["Silver", "A", 12], ["Silver", "C", 3]];
  const plan = { filters: [{ field: "Tier", value: "Silver", exclude: false }], distinct: "Box", column: "Mass",
    operation: "sum", answer: "Unverified source: [[result]] and [[result]]" };
  function check(draft: string, data: unknown = plan, rows = values) {
    const session = lookupSession(lookupIntent(prompt), [read("office.sheet.read")], prompt);
    session.observe("office_sheet_read", JSON.stringify({ values: rows }));
    assert.ok(session.calculationSchema(draft));
    const answer = session.resolve("", data);
    return session.verify(answer) ? answer : "";
  }
  const draft = "Working: 12 + (−5) + 3 = 10.";
  assert.equal(check(draft), "12 + (-5) + 3 = 10");
  assert.equal(check("12 - 5 + 3 = 10"), "12 + (-5) + 3 = 10");
  for (const text of ["12 + 5 + 3 = 10", "12 + (-5) = 7", "12 - 2 = 10", "12 + (-5) + 3 = 11",
    "1 2 + (-5) + 3 = 10", "12 - 5 + 3 = 10%", "12 - 5 + 3 = 10 + 60"]) assert.equal(check(text), "");
  assert.equal(check(draft, { ...plan, filters: [] }), "");
  assert.equal(check(draft, { ...plan, distinct: "" }), "");
  assert.equal(check(draft, plan, [...values, ["Silver", "A", 11]]), "");
});

test("repeated category details must agree with the numerator of the verified rate", () => {
  const prompt = "How many parcels are Lost and what percentage are Delivered?";
  const values = [["State"], ["Delivered"], ["Lost"], ["Delivered"], ["Delivered"]];
  const check = (answer: string) => supportedClaims(answer, prompt, [JSON.stringify(values)], false, [tableFacts(values, prompt)]);
  assert.equal(check("Lost: 1\nDelivered: 3\nDelivered share: 3/4 = 75%"), true);
  for (const detail of ["Delivered: 1", "Delivered: 4", "Delivered: 3 or 4", "Delivered: 75%", "Delivered: 3 Lost"]) {
    assert.equal(check("Lost: 1\n" + detail + "\nDelivered share: 3/4 = 75%"), false);
  }
  assert.equal(check("Lost: 1\nDelivered: 3\nLost share: 3/4 = 75%"), false);
});

test("an external keyword fragment or a request for private messages cannot initiate a public search", () => {
  for (const text of ["Check the original docker image.", "Compare the email to the official documentation.", "Compare chat against the public website."]) {
    assert.equal(lookupIntent(text).publicSources, false);
  }
  assert.ok(lookupIntent("From the Westfield inventory journal, which assets are missing?").specific);
  assert.equal(lookupIntent("Check the original documentation.").publicSources, true);
});

test("a date hint must respect both word boundaries before displacing a message date", () => {
  const hint = { start: 1, end: 3, date: "2032-04-01" };
  assert.equal(lookupDate("说明日期", [hint]), undefined);
  assert.equal(lookupDate("请明日出发", [hint]), hint.date);
  assert.equal(lookupDate("请明日出发", [hint, hint]), undefined);
});

test("a cross-midnight interval uses both calendar dates and elapsed time across DST", async () => {
  const prompt = "Compare chat with the calendar.";
  const time = createTimeService({ clock: fixedClock("2024-01-01T00:00:00Z") });
  const session = lookupSession(lookupIntent(prompt), ["chat.message.search", "calendar.event.list"].map(read), prompt);
  session.expand({ query: "booking", sources: ["chat"] });
  session.observe("chat_message_search", JSON.stringify({ results: [{ text: "2025-03-29 at 23:30" }] }));
  session.take();
  const timeZone = "Europe/Paris";
  const event = { time: { start: "2025-03-29T23:00:00", end: "2025-03-30T04:30:00", timeZone } };
  session.observe("calendar_event_list", JSON.stringify(eventTimes({ occurrences: [event] }, prompt, time, session.referenceTime())));
  const output = { scope: "localComparison", sameStart: false, withinSlot: true, answer: "300 minutes" };
  for (const uiLocale of ["en-US", "zh-CN"] as const) {
    const t = await copilotMessages({ localization: { ...productLocalization, uiLocale } });
    const reply = session.resolve("", output, t);
    for (const part of ["2025-03-29", "2025-03-30", "23:30", "04:30", "240", timeZone]) assert.ok(reply.includes(part));
    assert.ok(session.verify(reply));
    assert.ok(!session.verify(reply.replace("240", "300")));
  }
});

test("typed delivery returns the requested field only and keeps verification", () => {
  const prompt = "Check email for our tracking code.";
  for (const deliverable of ["draft", "identifier"]) {
    const plan = lookupSession(lookupIntent(prompt), [read("mail.message.search")], prompt);
    plan.expand({ sources: ["mail"], query: "tracking", deliverable });
    plan.observe("mail_message_search", JSON.stringify({ messages: [{ preview: "Tracking code: TR-21." }] }));
    assert.ok(plan.responseSchema([]));
    assert.equal(plan.resolve("Prepared.", {}), "");
    assert.ok(plan.verify(plan.resolve("", { [deliverable]: "TR-21" })));
    assert.ok(!plan.verify(plan.resolve("", { [deliverable]: "TR-22" })));
  }
});

test("a qualified distinct key stays bound when the request also names a projection", () => {
  const prompt = "Which locations have Active tickets and how many distinct teams work there?";
  const rows = [["Location", "Team", "Status"], ["East", "A", "Active"], ["West", "A", "Active"], ["North", "B", "Pending"]];
  const facts = tableFacts(rows, prompt);
  assert.deepEqual([...facts.derived], [1]);
  const zh = tableFacts([["区域", "项目"], ["内区", "甲"], ["内区", "甲"], ["外区", "乙"]], "内区包含多少项目？每项只算一次。");
  assert.deepEqual([...zh.derived], [1]);
});

test("literal misses may join only a complete, unique record identifier once", () => {
  const prompt = "Compare the email with the ledger.";
  for (const body of ["Matching ref AA-123.", "AA-123 and BB-789", "See the attachment."]) {
    const plan = lookupSession(lookupIntent(prompt), ["mail.message.search", "drive.file.search"].map(read), prompt);
    plan.expand({ query: "Cedar", sources: ["files", "mail"] });
    plan.observe("drive_file_search", JSON.stringify({ files: [] }));
    plan.observe("mail_message_search", JSON.stringify({ messages: [{ preview: body, subject: "CC-890" }] }));
    assert.deepEqual(plan.take(), body.startsWith("Matching") ? [{ name: "drive_file_search", input: { query: "AA-123" } }] : []);
    assert.equal(plan.complete(), false);
    assert.deepEqual(plan.take(), []);
  }
});

test("a document requirement is additive and only accepts a literal request span", () => {
  const prompt = "Check the mail against the arrangements agreed previously.";
  for (const documents of [["arrangements"], ["inferred by the model"]]) {
    const plan = lookupSession(lookupIntent(prompt), ["mail.message.search", "drive.file.search"].map(read), prompt);
    const names = plan.expand({ query: "station", sources: ["mail"], documents }).map(c => c.name);
    assert.equal(names.includes("drive_file_search"), documents[0] === "arrangements");
    plan.observe("mail_message_search", JSON.stringify({ messages: [{ preview: "Mail" }] }));
    assert.equal(plan.complete(), documents[0] !== "arrangements");
  }
});

test("an independent ledger supports annotated operands and exact dimension-preserving displays", () => {
  const session = lookupSession(lookupIntent("Check the report."), [read("office.doc.read")], "Check the report.");
  session.observe("office_doc_read", JSON.stringify("Initial: 7.4 km. Added: 1.9 km."));
  function check(draft: string) {
    assert.ok(session.calculationSchema(draft));
    return session.verify(session.resolve("", { expression: "v1 + v2" }));
  }
  assert.ok(check("7.4 (initial) + 1.9 (added) = 9.3 km = 9,300 m"));
  assert.ok(check("9,300 m"));
  for (const draft of ["9300", "9.3 m", "9300 kg", "9300 m and 9300", "7.4 (initial) - 1.9 (added) = 9.3 km", "9301 m"]) {
    assert.equal(check(draft), false, draft);
  }
});

test("the same row formula must account for every selected row and cannot substitute a row count", () => {
  const prompt = "Which option in the spreadsheet costs less for 84 seats?";
  const session = lookupSession(lookupIntent(prompt), [read("office.sheet.read")], prompt);
  session.observe("office_sheet_read", JSON.stringify({ values: [
    ["Plan", "Seats", "USD per pack", "USD fee"], ["Azure", 7, 3, 6], ["Grey", 6, 4, 5],
  ] }));
  const draft = "Azure 84 / 7 = 12, 12 × 3 + 6 = 42. Grey 84 / 6 = 14, 14 × 4 + 5 = 61. Gap 19.";
  assert.ok(session.calculationSchema(draft));
  const expression = "v1/c1;r1*c2;r2+c3";
  const result = session.resolve("", { expression });
  assert.ok(session.verify(result));
  assert.match(result, /Azure \(42 USD\) < Grey \(61 USD\)/);
  assert.match(result, /61 USD − 42 USD = 19 USD/);
  assert.equal(session.resolve("", { operation: "count", filters: [], distinct: "", column: "", answer: "[[result]]" }), "");
  for (const invalid of ["v1/7;r1*c2;r2+c3", "v1/c1;r1*c2", "v1/c1;r1*r1;r2+c3", "v1/c1;r2*c2;r2+c3", "v1/c1;r1*c2;r2+c3;v1+c3"]) {
    assert.equal(session.resolve("", { expression: invalid }), "");
  }
  assert.ok(session.calculationSchema(draft.replace("61", "62")));
  assert.equal(session.resolve("", { expression }), "");
});

test("rates require independent totals, matching inputs and an exact quotient", () => {
  const prompt = "Check the report.";
  const session = lookupSession(lookupIntent(prompt), [read("office.doc.read")], prompt);
  session.observe("office_doc_read", JSON.stringify("Group A: 5 from 40. Group B: 7 from 60."));
  function check(draft: string, expression = "v1+v3;v2+v4;r1%r2") {
    assert.ok(session.calculationSchema(draft));
    return session.verify(session.resolve("", { expression }));
  }
  assert.ok(check("12 / 100 = 12%"));
  assert.ok(!check("The combined rate is 12.5%.", "v1%v2"));
  assert.ok(!check("12 / 100 = 12% and (5 + 7) = 7."));
  for (const answer of ["12 / 100 = 13%", "12 / 100 = 12% and 5 + 7 = 7", "12 kg / 100 = 12%", "12 / 100 = 12% and 91"]) {
    assert.equal(check(answer), false, answer);
  }
  for (const formula of ["v1+v1;v2+v4;r1%r2", "12%100", "v1+v3;v2+v4;r2%r1", "v1%v3", "v1+v3;v2+v4;r1%r2;v1+v2"]) {
    assert.equal(check("12 / 100 = 12%", formula), false, formula);
  }
});

test("calendar proof keeps the source zone and the source record boundary", () => {
  const prompt = "Compare chat with the calendar.";
  const time = createTimeService({ clock: fixedClock("2025-01-01T00:00:00Z") });
  const event = { time: { start: "2031-07-03T10:00", end: "2031-07-03T11:00", timeZone: "America/Chicago" } };
  for (const rows of [["2031-07-03 10:30 UTC"], ["2031-07-03", "10:30"], ["2031-07-03 10:30 PDT"], ["2031-07-03 10:30 (PDT)"], ["2031-07-03 10:30 Asia/Tokyo"]]) {
    const session = lookupSession(lookupIntent(prompt), ["chat.message.search", "calendar.event.list"].map(read), prompt);
    session.expand({ query: "booking", sources: ["chat"] });
    session.observe("chat_message_search", JSON.stringify({ results: rows.map(text => ({ text })) }));
    session.take();
    const result = eventTimes({ occurrences: [event] }, prompt, time, session.referenceTime());
    assert.doesNotMatch(JSON.stringify(result), /localClockComparison/);
  }
});

test("neither the signature of an independent document nor a column currency can be dropped", () => {
  const prompt = "Compare the signed contract with the email.";
  const session = lookupSession(lookupIntent(prompt), ["mail.message.search", "drive.file.search"].map(read), prompt);
  const calls = session.expand({ query: "Garden", documents: [], sources: ["mail"] });
  assert.ok(calls.some(c => c.name === "drive_file_search"));
  session.observe("mail_message_search", JSON.stringify({ messages: [{ preview: "Approved" }] }));
  assert.ok(!session.complete());
  for (const unit of ["EUR", "unknown", "EUR/USD"]) {
    const sheet = lookupSession(lookupIntent("Check the spreadsheet."), [read("office.sheet.read")], "Check the spreadsheet.");
    sheet.observe("office_sheet_read", JSON.stringify({ values: [
      ["Name", "Fee (USD)", "Rate (" + unit + ")"], ["West", 5, 6], ["East", 8, 7],
    ] }));
    sheet.calculationSchema("West 5 × 6 = 30, East 8 × 7 = 56, difference 26.");
    assert.equal(sheet.verify(sheet.resolve("", { expression: "c1*c2" })), false);
  }
});

test("a percentage factor never proves an independent quantity", () => {
  const records = ["3 among 15 or 20%"];
  assert.ok(supportedClaims("3 / 15 × 100 = 20%", "Check.", records, false));
  assert.ok(!supportedClaims("3 / 15 × 100 = 20%. 100 delayed.", "Check.", records, false));
});

test("a pooled rate cannot exchange fields between observed records", () => {
  const prompt = "Compute the overall percentage from my mail.";
  const session = lookupSession(lookupIntent(prompt), [read("mail.message.search")], prompt);
  session.observe("mail_message_search", JSON.stringify({ messages: [{ preview: "3 of 12" }, { preview: "6 of 18" }] }));
  assert.equal(session.verify("3 / 12 = 25%"), false);
  assert.ok(session.calculationSchema("9 / 30 = 30%"));
  assert.ok(session.verify(session.resolve("", { expression: "v1+v3;v2+v4;r1%r2" })));
  assert.ok(session.calculationSchema("15 / 24 = 62.5%"));
  assert.equal(session.resolve("", { expression: "v1+v2;v3+v4;r1%r2" }), "");
  session.observe("mail_message_search", JSON.stringify({ messages: [{ preview: "1 of 10" }] }));
  assert.ok(session.calculationSchema("40 / 10 = 400%"));
  assert.equal(session.resolve("", { expression: "v2+v4;r1+v6;v1+v3;r3+v5;r2%r4" }), "");
});

test("only a literal exclusion can narrow the population for a labelled proportion", () => {
  const body = "Round Alpha: 30 responses including 9 late. Round Beta: 25 responses including 10 late.";
  const prompt = "Exclude Round Alpha. What percentage was late?";
  const check = (question: string, answer: string, record = body) => {
    const session = lookupSession(lookupIntent(question), [read("office.doc.read")], question);
    session.observe("office_doc_read", JSON.stringify(record));
    return session.verify(answer);
  };
  assert.ok(check(prompt, "10 / 25 = 40%"));
  assert.ok(!check(prompt, "9 / 30 = 30%"));
  for (const question of ["Do not exclude Round Alpha.", "请不要排除Round Alpha。", "Never omit Round Alpha."]) {
    assert.ok(!check(question, "10 / 25 = 40%"));
  }
  assert.ok(!check("Use all groups.", "10 / 25 = 40%"));
  assert.ok(!check(prompt, "10 / 25 = 40%", body + " Round Beta: another 70 responses."));
  assert.ok(!check("Exclude Round. What percentage was late?", "10 / 25 = 40%"));
});

test("quoting a verified mail timestamp does not make its components available for arithmetic", () => {
  const prompt = "Check the email.";
  const session = lookupSession(lookupIntent(prompt), [read("mail.message.search")], prompt);
  const stamp = "2029-05-08T02:14:39Z";
  session.observe("mail_message_search", JSON.stringify({ messages: [{ preview: "Approved", sent: { at: Date.parse(stamp) } }] }));
  assert.ok(session.verify("Approved " + stamp));
  assert.ok(!session.verify("Approved " + stamp.replace(":39", ":38")));
  assert.ok(!session.verify("Approved " + stamp + " for 39 units."));
  assert.equal(session.calculationSchema("Total 53."), undefined);
  assert.ok(!session.verify(Date.parse(stamp) + " orders"));
  session.observe("mail_message_search", JSON.stringify({ messages: [{ preview: "Approved 2029-05-08 at 02:14." }] }));
  assert.ok(!session.verify("Approved " + stamp.replace(":39", ":38")));
});

test("discovery derives only native reader names from successful Drive results", () => {
  const files = [{ id: "r", kind: "smartdoc" }, { id: "s", kind: "sheet", error: true }, { id: "a", kind: "mail_send" }];
  const payload = JSON.stringify({ files });
  assert.deepEqual([...resultReaders("drive.file.search", payload)], ["office_doc_read"]);
  assert.equal(resultReaders("external.search", payload).size, 0);
  assert.equal(resultReaders("drive.file.search", JSON.stringify({ files, truncated: true })).size, 0);
});

test("a follow-up binds a fresh unique reference, never a previous answer or an unrequested service", () => {
  const prompt = "Which office handled that account?";
  const origin = messageOrigin([{ capability: "chat.message.search", outcome: "done", effect: "none" }], "Check Arbor in chat.");
  const tools = ["chat.message.search", "drive.file.search", "mail.message.search"].map(read);
  const lookup = lookupSession(lookupIntent(prompt), tools, prompt, undefined, "AB-134", undefined, undefined, origin);
  assert.throws(() => lookup.expand({ query: "AB-134", sources: ["files"] }));
  assert.throws(() => lookup.expand({ query: "Arbor", sources: ["mail"] }));
  assert.deepEqual(lookup.expand({ query: "Arbor", sources: ["files"] }), [{ name: "chat_message_search", input: { query: "Arbor" } }]);
  lookup.observe("chat_message_search", JSON.stringify({ results: [{ text: "Use ZX-312." }] }));
  assert.deepEqual(lookup.take(), [{ name: "drive_file_search", input: { query: "ZX-312" } }]);
});

test("a missing source permits a bounded field reference or verified excerpt, never on failure", async () => {
  const prompt = "Check the report and email from the reviewer.";
  const t = await copilotMessages({ localization: productLocalization });
  function search(body = "Lead reviewer: Eden Hart. Delivered in April.") {
    const tools = ["mail.message.search", "drive.file.search", "office.doc.read"].map(read);
    const lookup = lookupSession(lookupIntent(prompt), tools, prompt);
    lookup.expand({ query: "Arbor", sources: ["mail", "files"] });
    lookup.observe("mail_message_search", JSON.stringify({ messages: [] }));
    lookup.observe("drive_file_search", JSON.stringify({ files: [{ id: "a", kind: "doc" }] }));
    lookup.take();
    lookup.observe("office_doc_read", JSON.stringify(body), { id: "a" });
    return lookup;
  }
  const projection = { operation: "reference", field: "reviewer", value: "Eden Hart" };
  const session = search();
  assert.ok(session.recovery());
  assert.deepEqual(session.recover(projection, t), { name: "mail_message_search", input: { text: "Eden Hart", folder: "all" } });
  assert.equal(session.recovery(), undefined);
  session.observe("mail_message_search", JSON.stringify({ messages: [{ preview: "Eden reviewed this." }] }));
  assert.ok(!session.complete());
  const mixed = search();
  assert.ok(mixed.recovery());
  mixed.recover(projection, t);
  mixed.observe("mail_message_search", JSON.stringify({ messages: [
    { preview: "Pat Hill: ZZ-123" }, { preview: "Eden Hart: ZZ-456" },
  ] }));
  assert.ok(!mixed.complete());
  assert.ok(!mixed.verify("ZZ-123"));
  const exact = search();
  assert.ok(exact.recovery());
  exact.recover(projection, t);
  exact.observe("mail_message_search", JSON.stringify({ messages: [{ preview: "Eden Hart: ZZ-456" }] }));
  assert.ok(exact.complete());
  assert.ok(exact.verify("ZZ-456"));
  for (const body of ["Lead reviewer: Eden Hart. Other reviewer: Jon.", "Lead reviewer: Eden Hart Smith.", "Lead reviewer: Jay. Eden Hart.", "Lead reviewer: Eden Hart, Jon Grey.", "Lead reviewer: Eden Hart; Jon Grey."]) {
    const invalid = search(body);
    assert.ok(invalid.recovery());
    assert.equal(invalid.recover(projection, t), undefined);
  }
  const partial = search();
  assert.ok(partial.recovery());
  partial.recover({ operation: "excerpt", excerpt: "Delivered in April." }, t);
  const result = partial.resolve("The invoice was paid.", undefined, t);
  assert.match(result, /Delivered in April/);
  assert.ok(partial.verify(result));
  assert.ok(!partial.verify(result + " Paid."));
  const failed = search();
  failed.failed();
  assert.equal(failed.recovery(), undefined);
  const truncated = search();
  truncated.observe("mail_message_search", JSON.stringify({ messages: [], truncated: true }));
  assert.equal(truncated.recovery(), undefined);
});

test("search projections respect the required sources even when the model proposes another operation", () => {
  for (const channel of ["mail", "chat"]) {
    const prompt = "Compare the calendar with the " + channel + " message.";
    const tools = ["calendar.event.list", channel + ".message.search", "office.sheet.read"].map(read);
    const session = lookupSession(lookupIntent(prompt), tools, prompt, undefined, undefined, "2031-02-03");
    const schema = JSON.stringify(session.plan?.input);
    for (const name of ["intersection", "reconcile", "verbatim"]) assert.ok(!schema.includes(name));
    // An out-of-date plan cannot drop a source or turn a message into a second event.
    const calls = session.expand({ sources: ["calendar"], date: "2031-02-03", query: "Training", deliverable: "intersection" });
    assert.equal(calls.length, 2);
    session.observe("calendar_event_list", JSON.stringify({ occurrences: [{ title: "Training" }] }));
    assert.ok(!session.complete());
    const data = channel === "mail" ? { messages: [{ preview: "Training confirmed." }] } : { results: [{ text: "Training confirmed." }] };
    session.observe(channel + "_message_search", JSON.stringify(data));
    assert.ok(session.complete());
    assert.ok(session.verify("Training confirmed."));
    assert.ok(!session.verify("Training confirmed at 16:05."));
    session.failed();
    assert.ok(!session.complete());
    assert.ok(!session.verify("Training confirmed."));
  }
});

test("a projection cannot introduce a missing read capability", () => {
  const prompt = "Compare the report and the email.";
  const tools = ["drive.file.search", "mail.message.search"].map(read);
  const session = lookupSession(lookupIntent(prompt), tools, prompt);
  assert.ok(!JSON.stringify(session.plan?.input).includes("verbatim"));
  session.expand({ sources: ["mail"], query: "Survey", deliverable: "verbatim" });
  session.observe("mail_message_search", JSON.stringify({ messages: [{ preview: "Approved." }] }));
  session.observe("drive_file_search", JSON.stringify({ files: [{ id: "survey", kind: "doc" }] }));
  assert.deepEqual(session.take(), []);
  assert.equal(session.complete(), false);
  assert.equal(session.verify("Approved."), false);
});

test("calendar intersections use absolute instants and never a proposed verdict", async () => {
  const prompt = "Compare Arbor calendar events in UTC.";
  const time = createTimeService({ clock: fixedClock("2026-01-01T00:00:00Z") });
  const meeting = (from: string, to: string) => {
    const start = "2028-09-15T" + from + ":00", end = "2028-09-15T" + to + ":00";
    return { id: from, title: "Arbor " + from, start: start + "Z", end: end + "Z", time: { start, end, timeZone: "UTC" } };
  };
  for (const uiLocale of ["en-US", "zh-CN"] as const) {
    const t = await copilotMessages({ localization: { ...productLocalization, uiLocale } });
    for (const overlap of [true, false]) {
      const session = lookupSession(lookupIntent(prompt), [read("calendar.event.list")], prompt);
      session.expand({ query: "Arbor", date: "2028-09-15", sources: ["calendar"], deliverable: "intersection" });
      const occurrences = [meeting("08:00", "08:42"), meeting(overlap ? "08:10" : "08:42", "09:45")];
      for (const title of ["Arboretum", "Flight", "Arborist"]) {
        const unrelated = lookupSession(lookupIntent(prompt), [read("calendar.event.list")], prompt);
        unrelated.expand({ query: "Arbor", date: "2028-09-15", sources: ["calendar"], deliverable: "intersection" });
        unrelated.observe("calendar_event_list", JSON.stringify(eventTimes({ occurrences: [occurrences[0], { ...occurrences[1], title }] }, prompt, time)));
        assert.ok(!unrelated.complete());
      }
      session.observe("calendar_event_list", JSON.stringify(eventTimes({ occurrences }, prompt, time)));
      assert.ok(session.responseSchema([]));
      const output = { operation: "intersection", zone: "UTC", answer: "Untrusted verdict" };
      const text = session.resolve("", output, t);
      assert.ok(session.verify(text));
      assert.doesNotMatch(text, /Untrusted/);
      assert.equal(text.includes("32"), overlap);
      const list = session.resolve("", { operation: "titles", zone: "UTC" }, t);
      assert.equal(list, "");
      assert.ok(!session.verify(list));
      const listing = lookupSession(lookupIntent(prompt), [read("calendar.event.list")], prompt);
      listing.expand({ query: "Arbor", date: "2028-09-15", sources: ["calendar"], deliverable: "answer" });
      listing.observe("calendar_event_list", JSON.stringify(eventTimes({ occurrences }, prompt, time)));
      assert.ok(listing.responseSchema([]));
      const titles = listing.resolve("", { operation: "titles", zone: "UTC" }, t);
      assert.match(titles, /Arbor 08:00/);
      assert.ok(listing.verify(titles));
      assert.equal(session.resolve("", { ...output, operation: "other" }, t), "");
      assert.equal(session.resolve("", { ...output, zone: "Pacific/Auckland" }, t), "");
    }
  }
});

test("row equality and net change use the same complete set of signed differences", async () => {
  const prompt = "Reconcile the spreadsheet.";
  const tools = ["drive.file.search", "office.sheet.read"].map(read);
  const session = lookupSession(lookupIntent(prompt), tools, prompt);
  session.expand({ query: "Sheet", sources: ["files"], deliverable: "reconcile" });
  session.observe("drive_file_search", JSON.stringify({ files: [{ kind: "sheet", id: "g" }] }));
  session.take();
  const values = [["Location", "Initial", "Final"], ["West", 3, 8], ["South", 9, 4]];
  session.observe("office_sheet_read", JSON.stringify({ values }), { id: "g" });
  assert.ok(session.responseSchema([]));
  const t = await copilotMessages({ localization: productLocalization });
  const result = session.resolve("All rows match.", { baseline: "Initial" }, t);
  assert.match(result, /West.*\+5/);
  assert.match(result, /South.*-5/);
  assert.match(result, /12 − 12 = 0/);
  assert.ok(session.verify(result));
  assert.ok(!session.verify("All rows match."));
  assert.equal(session.resolve("", { baseline: "Absent" }, t), "");
});

test("independent steps check deducted populations, percentage points and all input identities", () => {
  const prompt = "Review the report.";
  const session = lookupSession(lookupIntent(prompt), [read("office.doc.read")], prompt);
  session.observe("office_doc_read", JSON.stringify("Of 85 orders 5 were voided. Of the rest, 16 had delays."));
  const expression = "v1-v2;v3%r1";
  assert.ok(session.calculationSchema("85 - 5 = 80. 16 / 80 = 20%."));
  assert.ok(session.verify(session.resolve("", { expression })));
  for (const right of ["v1", "r2", "r3", "80", "r1;v4+v5", "r1+v2"]) {
    assert.equal(session.resolve("", { expression: "v1-v2;v3%" + right }), "");
  }
  assert.equal(session.resolve("", { expression, answer: "unverified" }), "");
  const rates = lookupSession(lookupIntent(prompt), [read("office.doc.read")], prompt);
  rates.observe("office_doc_read", JSON.stringify("July 7.5%, August 6.3%."));
  assert.ok(rates.calculationSchema("From 7.5% to 6.3%, down 1.2 percentage points."));
  assert.ok(rates.verify(rates.resolve("", { expression: "v1-v2" })));
  assert.ok(rates.calculationSchema("From 7.5% to 6.3%, up 1.2 percentage points."));
  assert.equal(rates.resolve("", { expression: "v1-v2" }), "7.5% − 6.3% = 1.2 percentage points");
  const extra = lookupSession(lookupIntent(prompt), [read("office.doc.read")], prompt);
  extra.observe("office_doc_read", JSON.stringify("Of 85 orders 5 were voided. 16 had delays. 8 others were cancelled."));
  assert.ok(extra.calculationSchema("85 - 5 = 80. 16 / 80 = 20%."));
  assert.equal(extra.resolve("", { expression }), "");
  assert.ok(rates.calculationSchema("From 7.5% to 6.3%, down 1.2%."));
  assert.equal(rates.resolve("", { expression: "v1-v2" }), "");
});

test("an incomplete page cannot drive a dependent search", () => {
  const prompt = "Check the mail and the report.";
  const session = lookupSession(lookupIntent(prompt), ["mail.message.search", "drive.file.search"].map(read), prompt);
  session.expand({ query: "Arbor", sources: ["mail", "files"], reference: "mail->files" });
  session.observe("mail_message_search", JSON.stringify({ read: "read_workspace_context", source: "m",
    truncated: true, items: [JSON.stringify({ preview: "Ready under AD-1394." })] }));
  assert.deepEqual(session.take(), []);
  assert.equal(session.complete(), false);
});

test("verbatim quotes cannot authorize a model-supplied agreement verdict", async () => {
  const prompt = "Compare the email and the report.";
  const session = lookupSession(lookupIntent(prompt), ["mail.message.search", "drive.file.search", "office.doc.read"].map(read), prompt);
  session.expand({ query: "Arbor", sources: ["mail", "files"], deliverable: "verbatim" });
  const first = "Reception opens at noon.", second = "Reception opens at midnight.";
  session.observe("mail_message_search", JSON.stringify({ messages: [{ preview: first }] }));
  session.observe("office_doc_read", JSON.stringify(second));
  assert.ok(session.responseSchema([]));
  const t = await copilotMessages({ localization: productLocalization });
  const reply = session.resolve("", { first, second, relation: "consistent", answer: "Identical." }, t);
  assert.ok(reply.includes(first) && reply.includes(second));
  assert.doesNotMatch(reply, /consistent|Identical/);
  assert.equal(session.resolve("", { first, second: "At midnight." }, t), "");
});
