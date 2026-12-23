import type { StarterPackLocalizedText, StarterPackSample } from "./starter-packs.ts";
import { generatedPackText as local } from "./starter-pack-text.ts";

type Text = StarterPackLocalizedText;
type Row = readonly [label: Text, b: number, c: number, d: number];
type Model = "shortfall" | "overrun" | "unmatched" | "errors" | "weighted" | "uncovered" | "margin" | "orders";

interface Case {
  roles: { department: string; title: Text }[];
  title: Text;
  question: Text;
  evidence: Text;
  decision: Text;
  owner: Text;
  check: Text;
  handoff: Text;
  metric: Text;
  model: Model;
  headers: [Text, Text, Text, Text];
  rows: Row[];
  trial: number;
}

const text = (en: string, zh: string): Text => ({ en, "zh-CN": zh });
const role = (department: string, en: string, zh: string) => ({ department, title: text(en, zh) });
const row = (en: string, zh: string, b: number, c: number, d: number): Row => [text(en, zh), b, c, d];

const labels = {
  exercise: text("Change F3 from {trial} to {original}. {cell} returns to {total}. Restore {trial} to test the proposal.",
    "把 F3 从 {trial} 改回 {original}，{cell} 合计将回到 {total}。再填入 {trial} 验证方案。"),
  edit: text("Edit F3", "试改 F3"),
  current: text("Current", "当前"),
  proposed: text("Proposed", "方案"),
  currentResult: text("Current", "当前结果"),
  input: text("Trial input", "试算输入"),
  proposedResult: text("Proposed", "方案结果"),
  change: text("Change", "变化"),
  total: text("Total", "合计"),
  action: text("Action and verification", "执行与复核"),
  handoff: text("Handoff", "交接记录"),
  modelTitle: text("{title} · Model", "{title}测算表"),
  decisionTitle: text("{title} · Decision", "{title}决策书"),
  vote: text("Ask for a vote before revealing the numbers. {question}", "先请参会人投票，再对照数据讨论。{question}"),
  test: text("Test the assumption", "验证关键假设"),
  decision: text("Decision", "本次决议"),
  checkpoint: text("Next checkpoint", "下次复核"),
};

export function caseFields(): Record<string, Text> {
  const fields: Record<string, Text> = {};
  for (const [key, field] of Object.entries(labels)) fields["case." + key] = field;
  for (const [id, item] of Object.entries(cases)) {
    const prefix = id + ".case.";
    for (const key of ["title", "question", "evidence", "decision", "owner", "check", "handoff", "metric"] as const) {
      fields[prefix + key] = item[key];
    }
    item.roles.forEach((role, i) => { fields[prefix + "speaker." + i] = role.title; });
    item.headers.forEach((field, i) => { fields[prefix + "column." + i] = field; });
    item.rows.forEach(([field], i) => { fields[prefix + "row." + (i + 3)] = field; });
  }
  return fields;
}

// Columns B and D stay fixed. C is the recorded input, F the editable alternative.
// Keep the compact preview calculation beside its native sheet formula.
function result(model: Model, [, b, c, d]: Row, index: number, trial?: number) {
  const value = trial ?? c;
  const input = (trial === undefined ? "C" : "F") + index;
  switch (model) {
    case "shortfall": return { amount: Math.max(0, b - value) * d, formula: `=MAX(0,B${index}-${input})*D${index}` };
    case "overrun": return { amount: Math.max(0, value - b) * d, formula: `=MAX(0,${input}-B${index})*D${index}` };
    case "unmatched": return { amount: Math.max(0, Math.abs(b - value) - d), formula: `=MAX(0,ABS(B${index}-${input})-D${index})` };
    case "errors": return { amount: Math.max(0, value - b * d / 10000), formula: `=MAX(0,${input}-B${index}*D${index}/10000)` };
    case "weighted": return { amount: b * value * d / 100, formula: `=B${index}*${input}*D${index}/100` };
    case "uncovered": return { amount: Math.max(0, b - value - d), formula: `=MAX(0,B${index}-${input}-D${index})` };
    case "margin": return { amount: value * d - b, formula: `=${input}*D${index}-B${index}` };
    case "orders": return { amount: Math.ceil(Math.max(0, b - value) / d), formula: `=ROUNDUP(MAX(0,B${index}-${input})/D${index},0)` };
  }
}

export function industryCase(id: keyof typeof cases) {
  const item: Case = cases[id];
  const rows = item.rows.map((entry, i) => {
    const input = i ? entry[2] : item.trial;
    return { entry, input, before: result(item.model, entry, i + 3), after: result(item.model, entry, i + 3, input) };
  });
  const first = rows[0];
  const [focus, b, from, d] = first.entry;
  const before = rows.reduce((sum, r) => sum + r.before.amount, 0);
  const after = rows.reduce((sum, r) => sum + r.after.amount, 0);
  const last = rows.length + 2;
  const { title, question, evidence, decision, owner, check, handoff, metric, headers } = item;
  const to = item.trial;
  const label = (value: number) => local(({ text: t, number }) => `${t(headers[2])} · ${number(value)}`);
  const change = local(({ text: t, number }) => `${t(focus)} · ${t(headers[2])}   ${number(from)} → ${number(to)}`);
  const totals = local(({ number }) => `${number(before)} → ${number(after)}`);
  const exercise = local(({ text: t, number }) => t(labels.exercise, {
    trial: number(to), original: number(from), cell: "G" + (last + 1), total: number(before),
  }));
  const sheet = local(({ text: t }) => {
    // Column labels are localized. Formulas, cell coordinates and numeric inputs are machine data.
    const encode = (cells: (number | string)[]) => cells.map(cell =>
      typeof cell === "string" && /[",\n]/.test(cell) ? '"' + cell.replaceAll('"', '""') + '"' : cell,
    ).join(",");
    return [
      encode([`${t(title)}   /   ${t(metric)}   ·   ${t(labels.edit)}`]),
      encode([...headers.map(field => t(field)), t(labels.currentResult), t(labels.input), t(labels.proposedResult), t(labels.change)]),
      ...rows.map(({ entry: [name, b, c, d], input, before, after }, i) =>
        encode([t(name), b, c, d, before.formula, i ? `=C${i + 3}` : input, after.formula, `=G${i + 3}-E${i + 3}`])),
      encode([t(labels.total), "", "", "", `=SUM(E3:E${last})`, "", `=SUM(G3:G${last})`, `=SUM(H3:H${last})`]),
    ].join("\n");
  });
  const memo = local(({ text: t, number }) => [
    `# ${t(title)}`,
    `**${t(question)}** ${t(decision)}`,
    t(evidence),
    `## ${t(metric)}  ·  ${t(totals)}`,
    [
      `| ${t(headers[0])} | ${t(labels.current)} | ${t(labels.proposed)} |`,
      "| --- | --- | --- |",
      ...rows.map(r => `| ${t(r.entry[0])} | ${number(r.before.amount)} | ${number(r.after.amount)} |`),
    ].join("\n"),
    `${t(change)}\n\n${t(exercise)}`,
    `## ${t(labels.action)}`,
    `- ${t(owner)}\n- ${t(check)}`,
    `## ${t(labels.handoff)}`,
    t(handoff),
  ].join("\n\n"));
  const samples: StarterPackSample[] = [
    { key: id + "-model", kind: "sheet", title: local(({ text: t }) => t(labels.modelTitle, { title: t(title) })), summary: exercise, body: sheet },
    { key: id + "-memo", kind: "doc", title: local(({ text: t }) => t(labels.decisionTitle, { title: t(title) })), summary: question, body: memo },
    {
      key: id + "-review", kind: "slide", title,
      summary: local(({ text: t }) => t(labels.vote, { question: t(question) })), body: question,
      additionalSlides: [
        { title: focus, body: local(({ text: t, number }) => headers.slice(1).map((h, i) => `${t(h)}   ${number([b, from, d][i])}`).join("\n")), notes: evidence },
        { title: metric, body: local(({ text: t, number }) => `${t(labels.current)}    ${number(before)}\n${t(labels.proposed)}    ${number(after)}`), notes: decision },
        { title: labels.test, body: local(({ text: t }) => `${t(change)}\n${t(metric)}    ${t(totals)}`), notes: exercise },
        { title: labels.decision, body: decision, notes: handoff },
        { title: labels.checkpoint, body: check, notes: owner },
      ],
    },
  ];
  return { samples, review: { roles: item.roles, title, question, evidence, decision, owner, handoff, check, metric, before, after, original: label(from), proposed: label(to), focus } };
}

export type StarterPackReview = ReturnType<typeof industryCase>["review"];

const cases = {
  "small-team": {
    roles: [
      role("GROWTH", "Growth lead", "增长负责人"),
      role("TECH", "Product manager", "产品经理"),
      role("OPS", "Operations analyst", "运营分析师"),
      role("EXEC", "Founder", "创始人"),
      role("GROWTH", "Customer success lead", "客户成功主管"),
    ],
    title: text("Pilot activation", "试点团队激活"),
    question: text("Can we reach 50 active teams by Friday?", "周五前能让 50 支试点团队真正用起来吗？"),
    evidence: text("The launch list counts signups. Activity requires a shared file and a second editor. Six self-serve teams stopped at the invitation screen.", "上线名单把注册当成激活。实际口径要求共享文件且有第二人编辑。自助渠道有六支团队卡在邀请页。"),
    decision: text("Run two group onboarding sessions before buying more traffic.", "先开两场邀请实操课，暂缓追加投放。"),
    owner: text("Growth runs two sessions on Thursday. Product observes where the second editor drops out.", "增长负责人周四开两场实操课，产品经理观察第二位编辑者在哪一步退出。"),
    check: text("Friday · Count teams with two editors.", "周五复查双人编辑团队数。"),
    handoff: text("Send the remaining team IDs to Success. Keep the launch in pilot if any cohort misses its minimum.", "把仍未激活的团队编号交给客户成功。任一渠道未达最低目标，保留试点状态。"),
    metric: text("Teams still needed", "待激活团队数"), model: "uncovered",
    headers: [text("Channel", "渠道"), text("Target", "目标"), text("Active", "已激活"), text("Verified late", "已补验")],
    rows: [row("Self-serve", "自助注册", 20, 12, 2), row("Partners", "伙伴推荐", 10, 8, 1), row("Workshop", "公开课", 8, 8, 0), row("Community", "社区", 7, 5, 1), row("Referrals", "老客推荐", 5, 4, 1)], trial: 18,
  },
  finance: {
    roles: [
      role("FIN", "Controller", "财务负责人"),
      role("TRES", "Treasury specialist", "资金专员"),
      role("ACCT", "Reconciliation accountant", "对账会计"),
      role("IAUD", "Internal auditor", "内审经理"),
      role("FPA", "Planning analyst", "预算分析师"),
    ],
    title: text("Month-end close", "月末银行对账"),
    question: text("Can the controller sign off today?", "财务总监今天能签字关账吗？"),
    evidence: text("A merchant batch appears in the ledger but only part reached the bank export. The card fee already has a voucher. Separate it from the unexplained balance.", "商户批次已全额入账，银行导出表只含部分回款。刷卡手续费已有凭证，需与未解释差额分开。"),
    decision: text("Reconcile the missing batch before signing off.", "先补齐结算批次，暂缓签字。"),
    owner: text("Treasury matches settlement S-418 to the bank export by noon. Accounting reviews the two remaining discrepancies independently.", "资金组午前按 S-418 匹配银行流水。核算组独立复核其余两笔差异。"),
    check: text("Day 3 · Require zero unexplained USD.", "第 3 个工作日核对未解释差额是否归零。"),
    handoff: text("Attach the dated statement and fee voucher to the close file. Return unresolved lines to their owners without netting accounts.", "关账底稿附带日期的流水与手续费凭证。未清项退回责任人，不跨账户冲抵。"),
    metric: text("Unexplained USD", "未解释差额（美元）"), model: "unmatched",
    headers: [text("Account", "账户"), text("Ledger", "账面余额"), text("Bank", "银行余额"), text("Explained", "已解释")],
    rows: [row("Merchant", "商户结算", 128000, 115200, 0), row("Cards", "银行卡", 68000, 67320, 680), row("Payroll", "薪资户", 93000, 92500, 0), row("Returns", "退款户", 21000, 21200, 0), row("Reserve", "备用金", 8000, 8000, 0)], trial: 128000,
  },
  manufacturing: {
    roles: [
      role("MFG", "Shift supervisor", "夜班班长"),
      role("PROD", "Line B lead", "B线组长"),
      role("QA", "Quality engineer", "质量工程师"),
      role("MFG", "Production planner", "排产员"),
      role("QA", "Final inspector", "复检员"),
    ],
    title: text("Lot 412 containment", "412 批次返工排程"),
    question: text("Will the night shift clear rework?", "夜班能在交接前完成返工吗？"),
    evidence: text("Line B has 48 pieces on hold. An extra inspection station can close 30 more records. The night shift has 180 technician minutes left.", "B 线有 48 件待处理。增加一道复检工位可再结清 30 件，夜班还剩 180 分钟工时。"),
    decision: text("Move one inspector to B. Keep lot 412 on hold.", "调一名复检员到 B 线，412 批次继续隔离。"),
    owner: text("Quality logs each serial number and recheck result. The supervisor books the remaining minutes before the 22:00 handover.", "质量组逐件记录序列号和复检结果。班长在 22 点交班前确认剩余工时。"),
    check: text("22:00 · Compare rework with 180 minutes.", "22 点核对剩余工时是否在 180 分钟内。"),
    handoff: text("Record residual defects on the shift log. A shorter queue does not release a lot. Quality signs the disposition separately.", "交班表记录残余缺陷。队列缩短后仍需质量负责人单独签署处置结论。"),
    metric: text("Rework minutes", "待返工分钟数"), model: "shortfall",
    headers: [text("Lot", "批次"), text("Held", "待处理件"), text("Cleared", "已结清"), text("Min/unit", "分钟/件")],
    rows: [row("B · 412", "B 线 412", 48, 10, 6), row("A · 408", "A 线 408", 16, 8, 4), row("B · 410", "B 线 410", 20, 12, 5), row("C · 416", "C 线 416", 12, 6, 7), row("D · 420", "D 线 420", 6, 6, 4)], trial: 40,
  },
  engineering: {
    roles: [
      role("ENG", "Release manager", "发布负责人"),
      role("PLAT", "On-call engineer", "值班工程师"),
      role("APP", "Application engineer", "应用工程师"),
      role("ENG", "Engineering lead", "研发负责人"),
      role("PM", "Product manager", "产品经理"),
    ],
    title: text("Canary release", "灰度发布评审"),
    question: text("Expand the rollout from 5% to 50%?", "灰度流量能从 5% 放大到 50% 吗？"),
    evidence: text("The fleet average masks failed checkouts. Each endpoint has its own error allowance per 10,000 calls. A cache fix is ready for replay.", "全站均值掩盖了结算失败。各接口按每万次调用分别计算错误预算，缓存修复已可回放。"),
    decision: text("Hold at 5% until every endpoint passes.", "保持 5% 灰度，等所有接口达标。"),
    owner: text("The on-call engineer replays a matched 15-minute window. The release owner compares checkout and search separately.", "值班工程师回放同流量的 15 分钟窗口，发布负责人分别核对结算与搜索。"),
    check: text("Two clean windows before expansion.", "连续两个窗口零超额再扩量。"),
    handoff: text("Attach both traces to RFC-27. If search remains over budget, keep the old route and assign an owner before the next rollout.", "将两段链路记录附到 RFC-27。若搜索仍超额，保留旧路由，明确责任人后再安排发布。"),
    metric: text("Excess failures", "超预算失败次数"), model: "errors",
    headers: [text("Endpoint", "接口"), text("Calls", "请求量"), text("Failures", "失败次数"), text("Per 10k", "万次额度")],
    rows: [row("Checkout", "结算", 80000, 360, 10), row("Search", "搜索", 100000, 240, 20), row("Profile", "资料", 60000, 48, 10), row("Cart", "购物车", 40000, 40, 10), row("Receipt", "回执", 20000, 4, 5)], trial: 72,
  },
  "sales-support": {
    roles: [
      role("SALES", "Sales director", "销售总监"),
      role("SALES", "Account executive", "客户经理"),
      role("CS", "Renewals analyst", "续约分析师"),
      role("SE", "Solutions architect", "解决方案架构师"),
      role("SUP", "Support lead", "支持主管"),
    ],
    title: text("Renewal forecast", "续约商机预测"),
    question: text("Does the quarter clear $200k in weighted ARR?", "季度加权年经常性收入能过 20 万美元吗？"),
    evidence: text("Bluepeak has a 200-seat expansion pending support acceptance. The buyer wants evidence that the export problem is closed before procurement meets.", "蓝峰的 200 席扩容卡在支持验收。客户要求采购会前看到导出问题的关闭记录。"),
    decision: text("Retest the export before raising the win probability.", "先让客户复测导出，再上调赢单概率。"),
    owner: text("Support hosts a retest on Tuesday. The account lead attaches acceptance evidence and the buyer’s meeting date to the opportunity.", "支持组周二主持复测，客户经理把验收记录和客户采购会日期附到商机。"),
    check: text("Friday · Separate pipeline from signed ARR.", "周五区分加权商机与已签合同额。"),
    handoff: text("Weight seats by annual price and probability. Revert to 40% if acceptance slips. Deal Desk still reviews any discount.", "席位数乘年单价再乘赢单率。验收延误就恢复到 40%，折扣仍交交易支持组审核。"),
    metric: text("Weighted ARR · USD", "加权年收入（美元）"), model: "weighted",
    headers: [text("Account", "客户"), text("Seats", "席位"), text("Win %", "赢单率 %"), text("USD/year", "年单价")],
    rows: [row("Bluepeak", "蓝峰", 200, 40, 600), row("Harbor", "海港", 100, 80, 600), row("Pioneer", "先锋", 120, 50, 500), row("Helios", "日晖", 80, 75, 600), row("Juniper", "桧木", 60, 50, 500)], trial: 80,
  },
  "hr-admin": {
    roles: [
      role("HR", "People lead", "人力主管"),
      role("TA", "Recruiter", "招聘专员"),
      role("ADMIN", "Facilities coordinator", "工位协调员"),
      role("IT", "IT lead", "IT负责人"),
      role("HR", "Onboarding specialist", "入职专员"),
    ],
    title: text("First-day readiness", "新人首日就绪"),
    question: text("Can Monday’s hires start on time?", "周一入职的新人都能按时开工吗？"),
    evidence: text("The sign-in list is complete, but six engineering laptops are in transit. Loan units and assigned units must have different asset tags.", "入职名单已齐，六台研发电脑仍在运输。临借设备和已分配设备按不同资产编号统计。"),
    decision: text("Collect four devices locally and keep two loan units.", "本地调拨四台，保留两台备用机。"),
    owner: text("IT scans the four local tags by Friday. HR verifies mentor assignments and sends the pickup schedule privately.", "IT 周五前扫描四台调拨设备。人事核验导师分配，单独发送领取时段。"),
    check: text("Monday · Verify asset receipts by team.", "周一分组核对设备签收。"),
    handoff: text("Escalate remaining shortages to Administration. Record returns against the loan register instead of duplicating assignments.", "将剩余缺口交行政协调。临借设备归还时核销借用单，避免重复分配。"),
    metric: text("Missing devices", "设备缺口（台）"), model: "uncovered",
    headers: [text("Team", "团队"), text("Hires", "新人"), text("Assigned", "已分配"), text("Loans", "备用机")],
    rows: [row("Engineering", "研发", 18, 12, 2), row("Sales", "销售", 9, 8, 0), row("Support", "客服", 6, 5, 1), row("Finance", "财务", 3, 3, 0), row("Design", "设计", 4, 3, 1)], trial: 16,
  },
  "legal-procurement": {
    roles: [
      role("LEGAL", "Commercial counsel", "商务法务"),
      role("PROC", "Category buyer", "品类采购"),
      role("PROC", "Spend analyst", "采购分析师"),
      role("COMP", "Compliance lead", "合规主管"),
      role("LEGAL", "Contracts specialist", "合同专员"),
    ],
    title: text("Vendor renewal", "供应商续费审查"),
    question: text("Renew 400 licenses on the same terms?", "400 套许可要按原数量自动续费吗？"),
    evidence: text("The hosting quote counts dormant accounts. The 30-day usage export shows 280 active licenses. The supplier offers a 300-seat floor before the notice date.", "托管报价包含休眠账号，近 30 天只有 280 套活跃。供应商同意在通知截止前将最低承诺降至 300 套。"),
    decision: text("Request a 300-seat amendment in writing.", "要求对方书面确认 300 套的新承诺。"),
    owner: text("Procurement reconciles service accounts before 15 November. Legal compares the revised term, renewal notice and data return clause.", "采购在 11 月 15 日前核对服务账号。法务复核新期限、续约通知与数据返还条款。"),
    check: text("Before renewal · Verify both signatures.", "续约前核对双方签署版本。"),
    handoff: text("Attach the redline and usage report to contract review. If the amendment is unsigned, report the original commitment to Finance.", "将修订对照和用量报告附到合同审查。如未签妥，按原承诺金额向财务报告。"),
    metric: text("Idle spend · USD/yr", "闲置年费（美元）"), model: "overrun",
    headers: [text("Vendor", "供应商"), text("Active", "活跃数"), text("Licensed", "许可数"), text("USD/year", "年单价")],
    rows: [row("CloudWorks", "云基建", 280, 400, 120), row("AuditLab", "盾安", 40, 50, 300), row("Papertrail", "纸迹", 90, 90, 60), row("Forms", "表单云", 160, 180, 48), row("Archive", "档案通", 35, 40, 80)], trial: 300,
  },
  "retail-ops": {
    roles: [
      role("STORES", "Regional manager", "区域经理"),
      role("STORES", "East store manager", "东店店长"),
      role("MERCH", "Inventory planner", "库存计划员"),
      role("LOGI", "Fulfillment lead", "履约主管"),
      role("ECOM", "Campaign manager", "活动运营"),
    ],
    title: text("Weekend promotion", "周末大促补货"),
    question: text("Can East store keep the offer live?", "东店周末还能继续推这款商品吗？"),
    evidence: text("East has 480 confirmed orders but only 300 sellable units. Central stock has 150 unallocated units. Returns awaiting inspection are excluded.", "东店已接 480 单，可售库存只有 300 件。中心仓另有 150 件未分配，待检退货不计入。"),
    decision: text("Transfer 150 units and cap new orders.", "调拨 150 件，限制新增订单。"),
    owner: text("Merchandising reserves stock by SKU before 16:00. The store manager verifies arrivals and reruns the shelf count.", "商品组 16 点前按 SKU 锁库存，店长验收入库后重盘货架。"),
    check: text("18:00 · Reopen only covered quantities.", "18 点按实到数量恢复可售额度。"),
    handoff: text("Use margin per unit to prioritize shortages. Notify affected buyers of pickup changes before extending the promotion.", "按单件毛利排序缺货影响。延长活动前，先通知受影响顾客调整提货安排。"),
    metric: text("Margin at risk · USD", "缺货影响毛利（美元）"), model: "shortfall",
    headers: [text("Store", "门店"), text("Orders", "已接单"), text("Sellable", "可售件"), text("USD/unit", "件毛利")],
    rows: [row("East", "东店", 480, 300, 18), row("West", "西店", 360, 340, 15), row("Central", "中店", 520, 520, 16), row("South", "南店", 210, 205, 20), row("North", "北店", 180, 170, 15)], trial: 450,
  },
  "consulting-agency": {
    roles: [
      role("PART", "Engagement partner", "项目合伙人"),
      role("ACCT", "Account manager", "客户经理"),
      role("BILL", "Billing analyst", "计费分析师"),
      role("DLV", "Delivery lead", "交付负责人"),
      role("DLV", "Workshop facilitator", "工作坊主持人"),
    ],
    title: text("Project scope change", "咨询项目范围变更"),
    question: text("Accept two extra workshops at a fixed fee?", "固定总价内要追加两场工作坊吗？"),
    evidence: text("Helios signed for 320 hours. Two extra workshops push delivery to 378 hours including preparation. Reusing existing research saves 40 hours.", "日晖项目已签 320 小时。新增两场工作坊含备课预计升至 378 小时，复用调研成果可省 40 小时。"),
    decision: text("Offer a smaller scope and price the remaining 18 hours.", "先缩减范围，剩余 18 小时单独报价。"),
    owner: text("The manager revises deliverables and exclusions in the SOW. The partner reviews the unbilled effort before the client call.", "项目经理重写工作说明书的交付物与排除项，合伙人在客户会议前审核未计费投入。"),
    check: text("Signed change order before scheduling.", "签妥变更单后安排工作坊。"),
    handoff: text("Send a choice between removing the second workshop and approving the incremental fee. Log the client’s decision in the engagement file.", "请客户在取消第二场和接受增量报价之间选择，将书面答复归入项目底稿。"),
    metric: text("Unbilled effort · USD", "超范围工时价值（美元）"), model: "overrun",
    headers: [text("Client", "客户"), text("SOW hrs", "签约工时"), text("Forecast h", "预计工时"), text("USD/hr", "小时费率")],
    rows: [row("Helios", "日晖能源", 320, 378, 200), row("Pioneer", "先锋生物", 210, 220, 180), row("Harbor", "海港零售", 180, 168, 150), row("Orbit", "环宇物流", 280, 292, 160), row("Meadow", "原野食品", 120, 120, 140)], trial: 338,
  },
  "marketing-brand": {
    roles: [
      role("BRAND", "Brand director", "品牌总监"),
      role("DEMAND", "Search specialist", "搜索投放专员"),
      role("MOPS", "Marketing analyst", "营销分析师"),
      role("DEMAND", "Growth lead", "增长负责人"),
      role("PR", "Content strategist", "内容策划"),
    ],
    title: text("Launch budget", "新品投放复盘"),
    question: text("Scale paid search or fix the landing page?", "追加搜索预算，还是先修落地页？"),
    evidence: text("Search leads rose while paid orders stalled. The checkout experiment targets 340 attributed orders at the same spend. Counts exclude cancelled orders.", "搜索线索增长，支付订单却停滞。结账页实验目标是在同样预算下达到 340 笔归因订单，已剔除取消单。"),
    decision: text("Test the new page at the current budget.", "维持预算，对比新版落地页。"),
    owner: text("Growth randomizes eligible visits. Analytics checks duplicate attribution and reconciles order IDs against refunds.", "增长组随机分流，分析师排查重复归因，按订单编号核对退款。"),
    check: text("Day 7 · Review net contribution by channel.", "第七天按渠道复核净贡献。"),
    handoff: text("Deduct spend from orders times unit contribution. Submit the budget request with conversion evidence and the approved creative.", "订单数乘单笔贡献再扣投放费用。提交预算申请时附转化证据和已审核素材。"),
    metric: text("Net contribution · USD", "投放净贡献（美元）"), model: "margin",
    headers: [text("Channel", "渠道"), text("Spend", "投放额"), text("Orders", "订单数"), text("USD/order", "单笔贡献")],
    rows: [row("Search", "搜索", 12000, 220, 50), row("Social", "社交", 8000, 205, 48), row("Email", "邮件", 1500, 125, 42), row("Partners", "渠道伙伴", 5200, 150, 45), row("Events", "线下活动", 4500, 100, 54)], trial: 340,
  },
  "logistics-supply": {
    roles: [
      role("FLEET", "Dispatch supervisor", "调度主管"),
      role("WH", "Dock coordinator", "月台协调员"),
      role("INV", "Load planner", "配载计划员"),
      role("FLEET", "Fleet manager", "车队经理"),
      role("CUST", "Carrier buyer", "运力采购"),
    ],
    title: text("Freight cutoff", "干线截单调度"),
    question: text("Book express capacity before the cutoff?", "截单前需要加订多少加急车次？"),
    evidence: text("Dock 3 closes at 17:30. The north route can recover 32 pallet positions from a delayed inbound truck. One express vehicle carries 16 pallets.", "三号月台 17:30 截单。北线可从延误的回程车释放 32 个托位，每辆加急车可装 16 托。"),
    decision: text("Confirm the return truck before booking express.", "回程车确认到场后再锁加急车。"),
    owner: text("Dispatch verifies vehicle IDs and pallet positions at 16:30. Procurement collects a quote from the approved carrier.", "调度 16:30 核对车号与托位，采购向已准入承运商询价。"),
    check: text("17:00 · Freeze the dispatch manifest.", "17 点锁定发车清单。"),
    handoff: text("Round each route up to whole trucks. If the return truck misses the gate, restore the original capacity and request emergency freight approval.", "按线路分别向上取整。若回程车未进场，恢复原运力并提交加急运费审批。"),
    metric: text("Express trucks", "加急车次"), model: "orders",
    headers: [text("Route", "线路"), text("Pallets", "待运托数"), text("Booked", "已锁托位"), text("Per truck", "每车托数")],
    rows: [row("North", "北线", 142, 90, 16), row("Coastal", "沿海线", 84, 72, 14), row("East", "东线", 120, 120, 18), row("West", "西线", 91, 72, 16), row("South", "南线", 50, 50, 14)], trial: 122,
  },
  "construction-engineering": {
    roles: [
      role("SITE", "Site manager", "现场经理"),
      role("SUB", "Subcontract manager", "分包经理"),
      role("QS", "Quantity surveyor", "造价工程师"),
      role("HSE", "Quality inspector", "质量监督员"),
      role("QS", "Contract administrator", "合约管理员"),
    ],
    title: text("Progress payment", "工程进度款复核"),
    question: text("How much of claim 07 lacks signoff?", "第七期进度款有多少工程量尚未签认？"),
    evidence: text("The subcontractor claimed 1,280 m² of facade. The signed survey covers 1,100 m². A second measurement could confirm another 140 m².", "分包方申报幕墙 1,280 平方米，已签测量记录仅 1,100 平方米。二次联测可再核实 140 平方米。"),
    decision: text("Separate the disputed quantity from the payment certificate.", "从支付证书中单列争议工程量。"),
    owner: text("The surveyor attaches measurement records to BOQ-07. The cost engineer checks each unit rate against the signed schedule.", "测量员将联测记录附到 BOQ-07，造价工程师按已签清单核对单价。"),
    check: text("Friday · Reconcile quantities and variations.", "周五核对计量签认和变更单。"),
    handoff: text("Submit verified quantities for progress approval. Keep unsigned variations on the exception list with marked drawings.", "已核实部分进入进度款审批，未签变更连同标注图纸留在异常清单。"),
    metric: text("Unverified claim · USD", "未签认金额（美元）"), model: "shortfall",
    headers: [text("BOQ item", "清单分项"), text("Claimed", "申报量"), text("Signed", "已签量"), text("USD/unit", "综合单价")],
    rows: [row("Facade m²", "幕墙 ㎡", 1280, 1100, 85), row("Paving m²", "铺装 ㎡", 420, 410, 40), row("Cable m", "线缆 m", 1600, 1530, 12), row("Doors", "门 樘", 90, 90, 280), row("Pipe m", "管道 m", 380, 360, 32)], trial: 1240,
  },
  "healthcare-clinic": {
    roles: [
      role("CLIN", "Clinic director", "门诊主任"),
      role("NURS", "Charge nurse", "护士长"),
      role("PHARM", "Inventory specialist", "库存专员"),
      role("PHARM", "Supplies manager", "耗材主管"),
      role("NURS", "Unit coordinator", "科室协调员"),
    ],
    title: text("Clinic replenishment", "诊所耗材补货"),
    question: text("How many full cases should Purchasing order?", "库房复盘后还需采购多少整箱耗材？"),
    evidence: text("Only 96 glove boxes were counted against a target of 120. A sealed delivery of 18 boxes is awaiting receipt. Exclude it until the storekeeper confirms it.", "手套目标库存 120 盒，实盘只有 96 盒。另有 18 盒尚未验收入库，库管确认前不计入可用库存。"),
    decision: text("Verify the delivery before releasing the purchase order.", "先核验在途批次，再提交请购。"),
    owner: text("The storekeeper checks lot, expiry and receipt quantities. Purchasing converts each item to whole cases using its own pack size.", "库管核验批号、效期和实收数量，采购按各品项箱规换算整箱数量。"),
    check: text("15:00 · Recount sealed cases and loose boxes.", "15 点复核整箱及零散盒数。"),
    handoff: text("Attach the inventory count to the supply request. Record discrepancies by lot. The exercise uses inventory only and contains no patient records.", "请购单附盘点记录，差异按批次登记。练习仅使用库存信息，不含患者记录。"),
    metric: text("Cases to order", "待请购箱数"), model: "orders",
    headers: [text("Supply", "耗材"), text("Target", "目标盒数"), text("In stock", "实存盒数"), text("Boxes/case", "每箱盒数")],
    rows: [row("Gloves", "检查手套", 120, 96, 10), row("Dressing", "换药包", 60, 22, 12), row("Labels", "标签纸", 50, 65, 5), row("Pouches", "包装袋", 85, 76, 8), row("Wipes", "清洁巾", 42, 32, 10)], trial: 114,
  },
  "education-training": {
    roles: [
      role("CAMP", "Campus director", "校区负责人"),
      role("ADM", "Admissions advisor", "招生顾问"),
      role("CAMP", "Timetable planner", "排课专员"),
      role("FAC", "Academic lead", "教研主管"),
      role("STU", "Cohort coordinator", "班主任"),
    ],
    title: text("Cohort capacity", "培训班开班容量"),
    question: text("Open another analytics lab this term?", "本期数据分析班要增开一组实验课吗？"),
    evidence: text("Fifty-four learners confirmed for 40 lab seats. Four places are held in a parallel class. A teaching assistant can staff another ten-seat lab.", "数据分析班有 54 人确认报名，现有 40 个实验席位。平行班可接收 4 人，助教能支持新增 10 席的小组。"),
    decision: text("Add one ten-seat lab and confirm four transfers.", "增开十席实验组，逐一确认四个转班名额。"),
    owner: text("The coordinator checks timetable overlap. The course lead assigns the same project rubric and books a second demonstration slot.", "教务核对课表冲突，教研负责人统一项目评分量规并预约第二场答辩。"),
    check: text("Before launch · Verify every lab roster.", "开班前核对各组实验课名单。"),
    handoff: text("Send room assignments to confirmed learners. Keep unresolved places on the waitlist and attach the staffing plan to launch approval.", "向已确认学员发送教室安排，剩余缺口进入候补名单，开班审批附师资排班表。"),
    metric: text("Unplaced learners", "待安排学员数"), model: "uncovered",
    headers: [text("Course", "课程"), text("Confirmed", "已确认"), text("Lab seats", "实验席位"), text("Transfers", "可转班")],
    rows: [row("Analytics", "数据分析", 54, 40, 4), row("Product", "产品管理", 32, 30, 1), row("Design", "交互设计", 24, 24, 0), row("Python", "编程入门", 45, 40, 3), row("Marketing", "营销实务", 27, 30, 0)], trial: 50,
  },
} satisfies Record<string, Case>;
