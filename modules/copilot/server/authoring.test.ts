import assert from "node:assert/strict";
import { test } from "node:test";
import { asksOwnWork, authoringGuide, officeGuideRequest, workspaceResearch } from "./authoring.ts";

test("evidence requests preserve explicit search limits and the destination's format", () => {
  for (const prompt of ["跨文件汇总", "根据已有文件生成报告", "查阅《甲》和《乙》", "Search across files for a decision", "Create a report using existing documents"]) {
    assert.equal(workspaceResearch(prompt), true, prompt);
  }
  for (const prompt of ["生成一份传统文档", "只用下面的数字，跨文件示例", "不要检索已有文件", "Create a document without searching the workspace"]) {
    assert.equal(workspaceResearch(prompt), false, prompt);
  }
  assert.match(authoringGuide("结合已有表格制作一份智能文档"), /Both use Markdown/);
  assert.doesNotMatch(authoringGuide("参考已有系统架构图生成一份传统文档"), /office_board_add/);
});

test("site creation keeps the action verb even when selecting the destination after source instructions", () => {
  for (const prompt of ["做一个书展网站，首日读书会，次日签售", "根据《日程》生成一个活动网站", "Create a landing page from this brief"]) {
    const guide = authoringGuide(prompt);
    assert.match(guide, /Never invent dates/);
    assert.match(guide, /sites_project_create once with name and files/);
    assert.doesNotMatch(guide, /sites_part_read|sites_draft_update/);
  }
  assert.match(authoringGuide("修改当前网站的标题", "sites"), /sites_part_read/);
});

test("authoring reads only the task-specific CLI reference and respects explicit products", () => {
  for (const [prompt, unit, ref] of [
    ["Build an editable flowchart", "board", "flow-state"],
    ["请画一个购物车 ER 图", "board", "class-er"],
    ["UML 时序图", "board", "sequence"],
    ["系统架构图", "board", "uml-structure"],
    ["设计思维导图", "board", "mind-map"],
    ["Make an Excel pivot table", "sheet", "pivot-tables"],
    ["电子表格数据验证", "sheet", "data-validation"],
    ["智能文档", "doc", "markdown"],
    ["传统分页文档", "doc", "markdown"],
    ["根据已有文件《验收文档》生成一张表格", "sheet", undefined],
    ["结合已有表格制作一份智能文档", "doc", "markdown"],
    ["参考原文档生成思维导图", "board", "mind-map"],
    ["智能表公式", "base", "formulas"],
  ] as const) {
    assert.deepEqual(officeGuideRequest(prompt), { unit, start: true, ...(ref && { resource: "references/" + ref + ".md" }) });
  }
  assert.equal(officeGuideRequest("用网站展示思维导图"), undefined);
  assert.equal(officeGuideRequest("做一份活动报名表"), undefined);
  assert.equal(officeGuideRequest("把流程图放在演示文稿里")?.unit, "slide");
  assert.equal(officeGuideRequest("Update the title", "slide")?.unit, "slide");
  assert.equal(officeGuideRequest("Ordinary question"), undefined);
});

test("a question about the person's own work in a period is recognized, and one about others or a plan is not", () => {
  for (const prompt of [
    "总结我这周做了什么", "我上周完成了哪些任务？", "我这个月批了多少审批", "帮我写周报", "工作总结",
    "帮我总结一下我本周的工作", "总结一下这周的工作", "回顾我上个月的工作成果", "把本周的工作汇总一下", "梳理过去两周的进展",
    "Summarize what I did this week", "What have I finished in November?", "Recap my week", "Draft my monthly report",
    "List what I've finished since Monday", "写一份工作总结", "总结一下这周做了什么", "Write my weekly report for my manager",
  ]) assert.equal(asksOwnWork(prompt), true, prompt);
  for (const prompt of [
    "我们这周做了什么决定", "Ada 上周做了什么", "帮我安排下周的工作", "这份合同写了什么",
    "总结我们本周的工作", "总结一下小李本周的工作", "总结这份工作计划", "总结本周的会议纪要", "总结这个文档",
    "本月报销了多少", "今日报价单在哪里", "总结小李的周报", "把这份周报翻译成英文", "我的同事做了什么", "我经理上周做了什么", "我想知道他完成了没有", "帮我看看小李做了什么", "写一份销售月报",
    "Write a monthly report on sales for the board", "Translate my weekly report into French", "Summarize Lee's weekly report",
    "What did Ada do last week?", "Plan my week", "What should I do today?", "Explain what I should do next", "Summarize this document",
  ]) assert.equal(asksOwnWork(prompt), false, prompt);
});
