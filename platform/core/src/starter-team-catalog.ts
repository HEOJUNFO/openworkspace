import type { StarterPackId, StarterPackLocalizedText as Text } from "./starter-packs.ts";

const text = (en: string, zh: string): Text => ({ en, "zh-CN": zh });

export const teamMessages = {
  marker: text("Demo", "模拟"),
  greeting: text("Welcome! {brief}", "欢迎加入！{brief}"),
  spreadsheet: text("Here’s the spreadsheet. {focus} is on row 3. Try editing F3 and compare the totals.", "表格发你了。{focus}在第 3 行，试着改一下 F3，对比最后一行的合计。"),
  slides: text("{title} · Slides for our discussion", "{title} · 会前演示稿"),
  assign: text("{task} — I’ll take this one.", "{task}，这件事我来跟进。"),
  compare: text("I ran both options. {metric}  {before} → {after}", "我算了一下两种方案。{metric}  {before} → {after}"),
  forecast: text("Here’s the spreadsheet. Try putting 300 in B3 and check the invoice difference in H3.", "表格发你了。把 B3 改成 300 看看，H3 会算出开票差额。"),
  title: text("Globex renewal", "Globex 续约"),
  question: text("Can we invoice Globex in October?", "Globex 的 10 月账单能发吗？"),
  evidence: text("The order says October 1. The signed addendum says November 1.", "订单写的是 10 月 1 日，签字版补充协议写的是 11 月 1 日。"),
  decision: text("Hold the invoice until Legal confirms the start date in writing.", "先别开票，等法务书面确认生效日。"),
  check: text("Check the 250 seats with the customer before the billing run.", "出账前再跟客户核一下 250 席的数量。"),
  owner: text("Sales will ask Globex to confirm the seat count. Finance will check the start date with Legal.", "销售向 Globex 确认席位，财务找法务核对生效日期。"),
  handoff: text("Attach the signed confirmation to the order before releasing the invoice.", "把签字确认函附到订单上，再通知开票。"),
  comparison: text("At 250 seats, moving the date by a month shifts $13,750. At 300 seats, that becomes $16,500.",
    "按 250 席算，差一个月就是 13,750 美元。如果增到 300 席，就差 16,500 美元。"),
};

const colleague = (department: string, name: string, localName: string, title: string, localTitle: string, line: string, localLine: string) => ({
  department, name: text(name, localName), title: text(title, localTitle), line: text(line, localLine),
});

type CommentTarget = "question" | "decision" | "handoff" | Text | `${"B" | "E" | "F" | "G" | "H"}${number}`;
const comment = (speaker: number, at: CommentTarget, en: string, zh: string) => ({ speaker, at, text: text(en, zh) });

interface Team {
  // The five speakers use the case's existing job titles. Northstar keeps its original company directory.
  leads: [Text, Text, Text, Text, Text] | null;
  colleagues: ReturnType<typeof colleague>[];
  comments: ReturnType<typeof comment>[];
  brief: Text;
  share: Text;
  meetings: [Text, Text];
  tasks: [Text, Text, Text];
  workflow: Text;
}

export const starterTeams: Record<Exclude<StarterPackId, "blank">, Team> = {
  "small-team": {
    comments: [
      comment(0, "question", "Can you confirm we count a team only after a second editor makes a change?", "再确认一下，第二位协作者实际编辑后才算激活，对吗？"),
      comment(2, "F3", "I have six teams stuck on invitations. Is it realistic to move all six into Friday’s count?", "六支团队卡在邀请页。周五前能把这六支都算进来吗？"),
      comment(4, "decision", "Which teams should I invite to the first walkthrough? I have room for three.", "第一场实操课有三个名额，你建议先邀请哪几支团队？"),
    ],
    leads: [text("Ava Reed", "许嘉禾"), text("Noah Park", "周亦辰"), text("Zoe Lin", "林小满"), text("Leo Price", "程越"), text("Sam Bell", "顾朗")],
    colleagues: [],
    brief: text("Help six teams invite a second editor before Friday.", "帮六个团队在周五前邀请第二位协作者。"),
    share: text("The funnel, launch notes and demo slides are here. Which teams should we call first?", "漏斗表、启动记录和演示稿都在这里。先联系哪几支团队？"),
    meetings: [text("Invitation walkthrough", "邀请流程走查"), text("Friday activation count", "周五激活团队数核对")],
    tasks: [text("Find stalled invitations", "找出停滞的邀请"), text("Host two onboarding sessions", "举办两场上手指导"), text("Verify second editors", "核实第二位协作者")],
    workflow: text("Check activation against the launch list", "对照上线名单核查激活情况"),
  },
  finance: {
    comments: [
      comment(0, "decision", "Can we keep the close on hold until the second bank file lands?", "银行第二份回单到齐前，能否先暂缓关账？"),
      comment(1, "F3", "Does the second settlement receipt cover the missing $12,800 in full?", "第二笔结算回单能补齐差的 12,800 美元吗？"),
      comment(5, "handoff", "Where should I attach the bank receipt so the controller can trace it back to this batch?", "银行回单附在哪里，方便财务主管追溯到这个批次？"),
      comment(7, "G8", "I still see $700 unmatched. Can you check it against the exception list before sign-off?", "还有 700 美元未匹配，签字前能再对一下差异清单吗？"),
    ],
    leads: [text("Diana Brooks", "姚敏"), text("Evan Wu", "吴俊杰"), text("Grace Tan", "谭静"), text("Alan Hughes", "陆衡"), text("Rosa Vega", "唐玥")],
    colleagues: [
      colleague("ACCT", "Ivy Shaw", "邵妍", "Ledger accountant", "总账会计", "The full merchant batch is in the ledger. I’ve marked the posting reference.", "商户批次已全额入账，我标出了记账凭证号。"),
      colleague("TRES", "Omar Ellis", "齐远", "Payments coordinator", "支付专员", "The bank can send the second settlement file before cutoff.", "银行能在截止前补发第二份结算文件。"),
      colleague("IAUD", "Neil Singh", "江柏", "Controls analyst", "内控分析师", "Keep the card fee voucher with the reconciliation. We only need evidence for the residual.", "刷卡手续费凭证留在对账单里，剩下的差额单独补证。"),
    ],
    brief: text("Trace the missing settlement before the books close.", "关账前追踪未匹配的银行结算款。"),
    share: text("I’ve attached the reconciliation, exception memo and close deck. Can we clear the hold?", "附上对账表、差异说明和关账汇报。可以解除暂缓关账吗？"),
    meetings: [text("Settlement exceptions", "结算差异排查"), text("Controller sign-off", "财务主管关账签核")],
    tasks: [text("Match bank batches", "匹配银行批次"), text("Isolate the card fee", "单列刷卡手续费"), text("Collect the settlement receipt", "补齐结算回单")],
    workflow: text("Prepare the reconciliation packet", "整理对账凭证"),
  },
  manufacturing: {
    comments: [
      comment(0, "question", "Can the night shift finish inspection before the dispatch window closes?", "发运窗口关闭前，夜班能完成检验吗？"),
      comment(2, "F3", "I’ve assumed the second station can clear 30 more pieces. Can you check the staffing plan?", "我按第二工位多检 30 件估算，麻烦核对一下排班。"),
      comment(3, "decision", "Please confirm lot 412 stays on hold until Quality signs the release.", "请确认 412 批次在质量部门签字前继续隔离。"),
      comment(1, "G8", "We have 180 technician minutes left. Can we keep the last 18 for a second check?", "还剩 180 分钟工时，能留出最后 18 分钟做复检吗？"),
      comment(4, "handoff", "Which inspection record should travel with the shipment?", "随货发出的是哪份检验记录？"),
      comment(5, "H8", "Does the time saved here include the move between inspection stations?", "这部分节省的工时算上工位切换时间了吗？"),
    ],
    leads: [text("Maya Brooks", "赵晴"), text("Jason Gu", "顾海涛"), text("Nina Hart", "何佳"), text("Victor Lau", "刘立"), text("Grace Li", "李瑛")],
    colleagues: [
      colleague("PROD", "Dean Miller", "郭旭", "Rework technician", "返工技师", "I’ve split the 48 pieces by defect so we can run the first tray now.", "48 件已按缺陷分盘，第一盘现在就能返工。"),
      colleague("QA", "June Ito", "高露", "Metrology technician", "计量员", "The spare gauge passed calibration. Station two can use it.", "备用量规已校准，二号工位可以用。"),
      colleague("EHS", "Amir Ali", "周平", "Safety officer", "安全员", "The aisle beside the spare bench is clear for the night shift.", "备用台旁的通道已清空，夜班可以进场。"),
      colleague("SCM", "Lily West", "田欣", "Materials planner", "物料计划员", "Replacement parts are next to Line B. No wait for stores.", "替换件已放在 B 线旁，不用等仓库发料。"),
      colleague("PROD", "Ben Ko", "郑斌", "Maintenance engineer", "设备工程师", "I can move the test fixture during the shift handover.", "交班时我可以把检测夹具移过去。"),
      colleague("MFG", "Alice Ford", "胡燕", "Night shift lead", "夜班班长", "I’ve reserved the last 180 technician minutes for inspection.", "最后 180 分钟的技师工时已留给复检。"),
      colleague("QA", "Kai Young", "杨帆", "Quality records clerk", "质量记录员", "Lot 412 is still blocked in dispatch until every check is signed.", "412 批次仍锁定发货，等所有复检记录签完再放行。"),
    ],
    brief: text("Plan the night shift around 48 parts on hold at Line B.", "为 B 线待处理的 48 件产品安排夜班复检。"),
    share: text("Here’s the hold notice, station plan and shift briefing. Where should the extra inspector go?", "这是隔离单、工位测算和交班简报。增援的检验员安排在哪一站？"),
    meetings: [text("Line B shift handover", "B 线夜班交接"), text("Lot release inspection", "批次放行复检")],
    tasks: [text("Count held pieces", "清点隔离件"), text("Staff the second station", "安排第二个检验工位"), text("Sign the rework log", "签核返工记录")],
    workflow: text("Compile the lot release evidence", "汇总批次放行依据"),
  },
  engineering: {
    comments: [
      comment(0, "question", "Should the rollout gate use each endpoint’s error allowance? The fleet average looks healthy.", "整体均值正常，放量时是否按每个接口的错误上限来判断？"),
      comment(2, "F3", "Can you verify the 72 failed checkouts came from the replay with the cache fix enabled?", "能确认这 72 次结账失败来自启用缓存修复后的回放吗？"),
      comment(1, "decision", "Will you keep traffic at 5% until the last endpoint passes its replay?", "最后一个接口回放通过前，流量先维持在 5% 可以吗？"),
      comment(3, "G8", "Which endpoint still accounts for the 40 failures over budget?", "剩下超出上限的 40 次失败来自哪个接口？"),
      comment(5, "handoff", "Can you link the replay trace here for the next on-call engineer?", "方便把回放记录贴在这里，交给下一班值班工程师吗？"),
    ],
    leads: [text("Tessa Green", "宋南"), text("Arjun Rao", "沈言"), text("Alex Kim", "金宁"), text("Eli Davis", "赵哲"), text("Leah King", "方雨")],
    colleagues: [
      colleague("PLAT", "Ian Woods", "乔安", "Reliability engineer", "可靠性工程师", "The checkout trace spikes only when the cache is cold.", "只有冷缓存时，结账链路的延迟才会突增。"),
      colleague("APP", "Rita Chen", "陈睿", "Test engineer", "测试工程师", "I saved the failing requests as a replay set for the patch.", "我已把失败请求整理成补丁回放用例。"),
      colleague("SEC", "Jay Rao", "韩宇", "Privacy engineer", "隐私工程师", "The replay set is scrubbed of customer identifiers.", "回放数据里的客户标识已脱敏。"),
      colleague("PM", "Ella Quinn", "袁可", "Checkout designer", "结账体验设计师", "I’ll check that retrying keeps the same cart.", "我来检查重试后购物车内容是否保留。"),
    ],
    brief: text("Decide whether checkout is ready for a 50% rollout.", "确认结账服务能否放量至 50%。"),
    share: text("I’ve posted the replay notes, endpoint budgets and release deck. Which endpoint still blocks us?", "附上回放记录、接口错误预算表和发布简报。哪个接口还在阻塞放量？"),
    meetings: [text("Checkout replay", "结账请求回放"), text("Rollout go/no-go", "放量决策会")],
    tasks: [text("Capture checkout failures", "收集结账失败样本"), text("Replay the cache fix", "回放缓存修复用例"), text("Verify endpoint budgets", "核实各接口错误预算")],
    workflow: text("Assemble the canary release report", "汇总灰度发布报告"),
  },
  "sales-support": {
    comments: [
      comment(0, "question", "Should Bluepeak stay out of the committed forecast until Support confirms the fix?", "客服确认修复前，Bluepeak 是否先不计入承诺业绩？"),
      comment(2, "F3", "Would the buyer’s acceptance email justify raising the probability to 80%?", "客户的验收邮件足以把赢单概率提高到 80% 吗？"),
      comment(1, "decision", "Can you send me the export test result before I meet Procurement?", "我去见采购前，能把导出复测结果发给我吗？"),
      comment(5, "G8", "Does the $225,000 forecast include all 200 expansion seats exactly once?", "22.5 万美元的预测里，扩容的 200 席有没有重复计算？"),
    ],
    leads: [text("Jade Harrison", "谢岚"), text("Carlos Ruiz", "王恺"), text("Bella Song", "宋予"), text("Tom Wu", "吴星"), text("Kate Nash", "黄芮")],
    colleagues: [
      colleague("SUP", "Wes Black", "庄衡", "Escalation engineer", "升级支持工程师", "I can reproduce the export issue on Bluepeak’s largest report.", "用 Bluepeak 最大的报表可以复现导出问题。"),
      colleague("CS", "Sophie James", "黎悦", "Customer success manager", "客户成功经理", "The buyer wants to run the retest with us before the procurement call.", "采购会前，客户希望和我们一起复测。"),
      colleague("SALES", "Theo Myers", "康哲", "Revenue operations analyst", "销售运营分析师", "I’ve left the expansion probability unchanged pending acceptance.", "验收前我先不调增购的成交概率。"),
    ],
    brief: text("Get Bluepeak’s export accepted before updating the forecast.", "拿到 Bluepeak 的导出验收结果，再更新续约预测。"),
    share: text("The customer note, weighted forecast and pipeline slides are attached. Can we count the expansion?", "附上客户纪要、加权预测表和商机汇报。这笔增购能计入预测吗？"),
    meetings: [text("Bluepeak export retest", "Bluepeak 导出复测"), text("Quarterly pipeline call", "季度商机复盘")],
    tasks: [text("Reproduce the export issue", "复现导出问题"), text("Get buyer acceptance", "取得客户验收确认"), text("Refresh weighted ARR", "更新加权年度经常性收入")],
    workflow: text("Review expansion evidence", "核查增购依据"),
  },
  "hr-admin": {
    comments: [
      comment(0, "question", "Which Monday hires need a laptop ready before their first call?", "周一入职的同事里，谁需要在第一场会议前拿到电脑？"),
      comment(1, "F3", "Can you confirm the four local pickups have separate asset tags from the loan units?", "请确认本地领取的四台电脑和借用机使用不同的资产编号。"),
      comment(2, "decision", "Who can sign out the two loan laptops if the shipment slips again?", "如果快递再次延误，谁可以办理两台备用机的借用手续？"),
      comment(5, "G8", "We’re one device short across the teams. Who gets the spare?", "各团队合计还缺一台设备，备用机优先给谁？"),
    ],
    leads: [text("Julia Lane", "江颖"), text("Henry Ma", "马尧"), text("Lena Ross", "许芸"), text("Aaron Patel", "卢瑞"), text("Kay Wang", "汪凯")],
    colleagues: [
      colleague("IT", "Eric Powell", "姜诚", "Device technician", "终端技术员", "Two loaners are imaged. Their asset numbers are in the temporary issue log.", "两台借用电脑已装好系统，资产编号记在临时领用表。"),
      colleague("ADMIN", "Sara Holt", "夏文", "Office coordinator", "行政专员", "I can pick up four laptops locally before the welcome session.", "迎新会前我能从本地取回四台电脑。"),
    ],
    brief: text("Line up laptops for Monday’s new engineering hires.", "为周一入职的工程师备齐电脑。"),
    share: text("The pickup plan, device tracker and orientation deck are ready. Does every new hire have a device?", "取件安排、设备台账和迎新演示稿都齐了。每位新人都有电脑了吗？"),
    meetings: [text("Equipment handoff", "设备交接"), text("First-day check-in", "入职首日回访")],
    tasks: [text("Match hires to devices", "匹配人员与设备"), text("Reserve loan laptops", "预留借用电脑"), text("Confirm device pickup", "确认设备签收")],
    workflow: text("Check onboarding equipment", "核对入职设备"),
  },
  "legal-procurement": {
    comments: [
      comment(0, "question", "Can we send the amendment request before the renewal notice deadline?", "能在续约通知截止前发出变更申请吗？"),
      comment(1, "F3", "Does the supplier’s 300-seat floor leave enough room above the 280 active accounts?", "目前活跃账号 280 个，供应商规定的 300 席下限够留出余量吗？"),
      comment(2, "decision", "Please check that the amendment removes the old 400-seat minimum from the order form.", "请核对补充协议是否已从订单中删除原有的 400 席下限。"),
    ],
    leads: [text("Olivia Blake", "章宁"), text("Liam Shaw", "邱凯"), text("Shreya Das", "徐然"), text("David Cho", "曹原"), text("Iris Stone", "石慧")],
    colleagues: [
      colleague("PROC", "Cole Dean", "周峻", "Supplier manager", "供应商经理", "The supplier will hold the reduced minimum until the renewal notice date.", "供应商同意把降低后的最低采购量保留到续约通知日。"),
    ],
    brief: text("Negotiate the hosting minimum using the last 30 days of usage.", "根据近 30 天用量重新谈托管服务的最低采购量。"),
    share: text("Here are the renewal terms, usage export and negotiation slides. What minimum should we sign?", "续约条款、用量表和谈判简报都在这里。最低采购量签多少合适？"),
    meetings: [text("License true-up", "许可用量核对"), text("Supplier amendment review", "供应商补充协议评审")],
    tasks: [text("Flag inactive accounts", "标出闲置账号"), text("Request revised terms", "索取修订条款"), text("Track the notice date", "跟进通知期限")],
    workflow: text("Compare usage with renewal terms", "比对用量与续约条款"),
  },
  "retail-ops": {
    comments: [
      comment(0, "question", "Can East keep the offer live while the transfer is in transit?", "调拨货还在路上，东店可以继续促销吗？"),
      comment(2, "F3", "Should I count the 150 units only when East scans the delivery?", "这 150 件要等东店扫码收货后才计入可售库存吗？"),
      comment(1, "decision", "There are 480 confirmed orders. Should we pause new orders until we cover the last 30?", "已确认 480 单。补齐最后 30 件之前，要暂停接新单吗？"),
      comment(3, "G8", "Can you check which stores still contribute to the $1,090 margin at risk?", "剩余 1,090 美元毛利风险来自哪些门店，能核对一下吗？"),
      comment(4, "handoff", "Where should the receiving team record damaged stock?", "收货同事在哪里登记破损商品？"),
      comment(5, "H8", "Does this reduction exclude returns still waiting for inspection?", "风险降幅里已剔除待检退货了吗？"),
    ],
    leads: [text("Mia Adams", "姜琳"), text("Jack Wong", "王浩"), text("Chloe Ray", "苏雪"), text("Isaac Lim", "林达"), text("Amy Park", "郑佳")],
    colleagues: [
      colleague("STORES", "Sonya Hill", "乔敏", "Central store manager", "中心店店长", "Central can release 150 units without touching pickup orders.", "中心店能调出 150 件，不会影响已预订的自提订单。"),
      colleague("LOGI", "Ryan Hale", "梁峰", "Transfer coordinator", "调拨专员", "The next store shuttle has space for the whole transfer.", "下一班门店接驳车可以装下全部调拨货品。"),
      colleague("MERCH", "Joy Fox", "邹蕾", "Returns specialist", "退货专员", "I moved returned items into inspection stock. They’re off the sellable count.", "退货已转入待检库，不计入可售库存。"),
      colleague("ECOM", "Hugo Santos", "钟毅", "Storefront operator", "商城运营", "I can cap new orders by location without ending the national offer.", "可以只限制区域新订单，全国活动继续。"),
      colleague("STORES", "Eva Scott", "潘蕊", "Pickup lead", "自提组长", "The pickup queue is sorted by promised collection time.", "自提队列已按承诺取货时间排好。"),
      colleague("LOGI", "Matt Cole", "陈波", "Dispatch lead", "配送主管", "After the transfer we’ll still need 30 units for confirmed orders.", "调拨后已确认订单还缺 30 件。"),
    ],
    brief: text("Cover East store’s confirmed orders before taking more.", "优先补齐东店已确认订单的库存缺口。"),
    share: text("I’ve shared the store note, inventory split and promotion plan. Should we cap East now?", "这里是门店说明、库存分配表和活动方案。东店现在限单吗？"),
    meetings: [text("Store transfer huddle", "门店调拨协调会"), text("Pickup backlog review", "自提积压复盘")],
    tasks: [text("Count sellable units", "盘点可售库存"), text("Release Central stock", "调拨中心店库存"), text("Check order caps", "核对区域订单上限")],
    workflow: text("Reconcile offers with available stock", "对照促销订单与可售库存"),
  },
  "consulting-agency": {
    comments: [
      comment(0, "question", "Will Helios accept one workshop now and a priced follow-up?", "Helios 能接受先做一场工作坊，后续场次另行报价吗？"),
      comment(2, "F3", "Can you verify the research reuse saves 40 hours including preparation?", "请确认复用研究材料能节省 40 小时，已含准备时间。"),
      comment(1, "decision", "May I send the change order for the 18 hours outside the signed scope?", "超出已签范围的 18 小时，我可以发变更单了吗？"),
      comment(5, "G8", "How much of the remaining $7,320 can we bill this month?", "剩余 7,320 美元里，本月可以结算多少？"),
    ],
    leads: [text("Amelia Cruz", "梁璐"), text("Oscar Wright", "陆泽"), text("Aria Evans", "钱菲"), text("Oliver Roy", "傅远"), text("Mona Shah", "高瑶")],
    colleagues: [
      colleague("DLV", "Finn Yates", "马扬", "Research consultant", "研究顾问", "The interviews from discovery cover both workshops. We can reuse the transcripts.", "前期访谈已覆盖两场研讨会，可以复用访谈记录。"),
      colleague("BILL", "Nora York", "田宁", "Resource planner", "资源计划顾问", "Even after reuse, 18 hours fall outside the signed scope.", "复用研究材料后，仍有 18 小时超出签约范围。"),
      colleague("ACCT", "Adam North", "彭博", "Client partner", "客户合伙人", "Helios can choose between a shorter agenda and a change order.", "可以让 Helios 在缩短议程和追加变更单之间选。"),
    ],
    brief: text("Price two extra workshops for Helios without losing the project margin.", "给 Helios 的两场新增研讨会报价，保住项目利润。"),
    share: text("The scope note, hour estimate and client options are attached. Which offer goes to Helios?", "附上范围说明、工时估算和客户提案。给 Helios 报哪一版？"),
    meetings: [text("Workshop estimate", "研讨会工时估算"), text("Helios scope call", "Helios 范围确认会")],
    tasks: [text("Read the signed scope", "核对签约范围"), text("Reuse research notes", "复用调研记录"), text("Quote extra hours", "报价额外工时")],
    workflow: text("Prepare the Helios change order", "准备 Helios 变更单"),
  },
  "marketing-brand": {
    comments: [
      comment(0, "question", "Can we keep search spend flat until the landing page test closes?", "落地页测试结束前，搜索广告预算先保持不变好吗？"),
      comment(2, "F3", "Is the target of 340 orders net of cancellations?", "340 单的目标已经扣除取消订单了吗？"),
      comment(1, "decision", "Which checkout variant should we send paid visitors to first?", "付费流量先进入哪个结账版本？"),
      comment(5, "G8", "Can you confirm the $13,040 contribution uses the same attribution window?", "请确认 13,040 美元的净贡献采用了相同的归因周期。"),
    ],
    leads: [text("Ida Woods", "沈璇"), text("Max Grant", "郑航"), text("Mila Dunn", "孙禾"), text("Louis King", "罗维"), text("Nora Wu", "吴薇")],
    colleagues: [
      colleague("BRAND", "Ruby Carter", "魏薇", "Visual designer", "视觉设计师", "The new page puts the offer above the fold on mobile.", "新版移动页面首屏就能看到优惠。"),
      colleague("MOPS", "Leo Silva", "段飞", "Attribution specialist", "归因分析师", "I removed cancelled orders and tagged the new page separately.", "取消订单已剔除，新落地页也加了独立标记。"),
    ],
    brief: text("Test a new checkout page before raising search spend.", "先测试新结账页面，再决定是否提高搜索预算。"),
    share: text("The experiment brief, order model and launch deck are ready. Would you change the bid or the page?", "实验方案、订单测算和投放汇报已备好。先改出价还是改页面？"),
    meetings: [text("Landing page critique", "落地页走查"), text("Paid order readout", "付费订单复盘")],
    tasks: [text("Exclude cancellations", "剔除取消订单"), text("Run the page experiment", "开展页面实验"), text("Compare attributed orders", "比较归因订单")],
    workflow: text("Collect campaign conversion results", "汇总投放转化结果"),
  },
  "logistics-supply": {
    comments: [
      comment(0, "question", "How late can we hold the express reservation for the north route?", "北线的加急运力最晚能保留到几点？"),
      comment(1, "F3", "Can the return truck really free up 32 pallet positions before 17:30?", "回程车能在 17:30 前腾出 32 个托位吗？"),
      comment(2, "decision", "Who will call dispatch when the truck clears the gate?", "车辆过闸后由谁通知调度？"),
      comment(3, "G8", "Can you reserve five express trucks while we wait for the gate scan?", "等闸口扫码期间，能先预留五辆加急车吗？"),
      comment(5, "handoff", "If we miss the cutoff, who can approve the two extra trucks?", "如果错过截止时间，谁能批准再加两辆车？"),
    ],
    leads: [text("Owen Fisher", "谢东"), text("Jenna Moore", "张琪"), text("Jon Chen", "陈杭"), text("Aisha Khan", "李悦"), text("Peter Hall", "卢舟")],
    colleagues: [
      colleague("FLEET", "Dana Wolf", "白晨", "Route planner", "线路规划师", "The north truck can return via Gate 2 without crossing the outbound queue.", "北线车可以从二号门返回，绕开出库队列。"),
      colleague("WH", "Jules Lane", "齐松", "Loading lead", "装车组长", "I’ve staged two batches of 16 pallets beside Dock 3.", "三号月台旁已分两批备货，每批 16 托。"),
      colleague("INV", "Helen Yu", "余柔", "Stock controller", "库存专员", "The pallet scan agrees with the north route manifest.", "托盘扫码数与北线装运单一致。"),
      colleague("CUST", "Anya Rose", "安然", "Customs coordinator", "关务专员", "The export documents can go with either vehicle.", "这套出口单证两辆车都能用。"),
      colleague("FLEET", "Rob Wells", "任松", "Fleet dispatcher", "车队调度员", "I’ve asked the driver for a gate time before we release the backup vehicle.", "我已请司机确认到门时间，收到回复再放掉备用车。"),
    ],
    brief: text("Find 32 pallet spaces before Dock 3 closes at 17:30.", "三号月台 17:30 关闭前补足 32 个托位。"),
    share: text("The route brief, load plan and carrier options are attached. Should we hold the express slot?", "附上线路说明、配载表和承运方案。加急车还要留吗？"),
    meetings: [text("Dock 3 dispatch", "三号月台发车协调"), text("North route delivery check", "北线交付核对")],
    tasks: [text("Count staged pallets", "清点待装托盘"), text("Confirm the return truck", "确认返程车辆"), text("Release spare capacity", "释放备用运力")],
    workflow: text("Prepare the carrier booking", "准备承运预订材料"),
  },
  "construction-engineering": {
    comments: [
      comment(0, "question", "Which quantities can we certify on claim 07 today?", "第七期申报中，今天能签认哪些工程量？"),
      comment(2, "F3", "Please check the additional 140 m² against the joint survey before we use 1,240 m².", "采用 1,240 平方米前，请对照联测记录核实新增的 140 平方米。"),
      comment(1, "decision", "Can we issue a partial certificate while the facade team reviews the balance?", "幕墙班组复核余量期间，可以先出具部分支付证书吗？"),
      comment(3, "G8", "Which unsigned items make up the remaining $5,280?", "剩余 5,280 美元对应哪些未签认项目？"),
      comment(4, "handoff", "Could you attach the marked elevation drawing to this exception?", "能把标注过的立面图附在这项差异记录上吗？"),
      comment(5, "H8", "Does the reduction match the verified area at the contracted unit rate?", "核减金额是否等于核实面积乘以合同单价？"),
    ],
    leads: [text("Dan Walker", "周建国"), text("Sara Chan", "陈丽"), text("George Bell", "孔卓"), text("Louis Tran", "董平"), text("Claire Ward", "陶敏")],
    colleagues: [
      colleague("SITE", "Ming Ho", "贺铭", "Facade engineer", "幕墙工程师", "The east elevation is finished. The west return is still behind the scaffold.", "东立面已完成，西侧转角仍被脚手架遮挡。"),
      colleague("QS", "Bea Cole", "段颖", "Surveyor", "测量员", "The second measurement covers up to 140 square metres. I need a countersignature.", "复测最多覆盖 140 平方米，还需要会签。"),
      colleague("HSE", "Frank Hall", "蒋华", "Site safety lead", "现场安全主管", "The access platform is available for tomorrow’s joint inspection.", "明天联合检查可以使用升降平台。"),
      colleague("SUB", "Alex Ruiz", "邵军", "Trade coordinator", "分包协调员", "The facade subcontractor will send a representative with the marked drawings.", "幕墙分包商会带标注图纸到场。"),
      colleague("SITE", "Kim Avery", "李晓", "Document controller", "资料员", "I’ve filed the signed sheet against claim 07.", "签字测量单已归档至第 07 期申请。"),
      colleague("QS", "Natalie Page", "邢芳", "Cost engineer", "造价工程师", "Even if the 140 is confirmed, 40 square metres will remain disputed.", "即使 140 平方米全部确认，仍有 40 平方米存在争议。"),
      colleague("HSE", "Terry Stone", "罗毅", "Inspection coordinator", "验收协调员", "I’ll tag the photos by elevation for the certificate.", "我会按立面给照片编号，随支付证书附上。"),
    ],
    brief: text("Verify claim 07 against the signed facade measurements.", "按已签字的幕墙实测量审核第 07 期进度款。"),
    share: text("The survey note, quantity sheet and payment briefing are attached. What area can we certify?", "附上测量记录、工程量表和付款汇报。可以签认多少面积？"),
    meetings: [text("Joint facade measurement", "幕墙联合复测"), text("Payment certificate review", "支付证书审核")],
    tasks: [text("Locate signed surveys", "查找签字测量单"), text("Remeasure the facade", "复测幕墙"), text("Separate disputed quantities", "拆分争议工程量")],
    workflow: text("Assemble claim 07 evidence", "汇编第 07 期计量依据"),
  },
  "healthcare-clinic": {
    comments: [
      comment(0, "question", "Should Purchasing wait for the delivery count before placing today’s order?", "采购今天下单前是否需要等到货清点完成？"),
      comment(1, "F3", "Can you confirm all 18 sealed boxes were received before we count 114?", "计入 114 盒之前，能确认那 18 盒已全部签收吗？"),
      comment(2, "decision", "Who will sign the receipt and update the stock ledger?", "由谁签收并更新库存台账？"),
      comment(3, "G8", "Have you rounded each item up to a full case before ordering these eight cases?", "这八箱下单前，每个品类都按整箱向上取整了吗？"),
      comment(5, "handoff", "Where should the next shift log any discrepancy with the packing slip?", "下一班发现装箱单有差异，应该登记在哪里？"),
    ],
    leads: [text("Elise Young", "冯琳"), text("Eva Allen", "罗霞"), text("Mo Davis", "杜恒"), text("Irene Moon", "张雅"), text("Bill Kane", "薛飞")],
    colleagues: [
      colleague("PHARM", "Claire Han", "韩梅", "Receiving clerk", "收货员", "The 18 boxes are still sealed. I’ll count them against the packing slip.", "18 盒还没拆封，我来按装箱单点收。"),
      colleague("NURS", "Ron Day", "秦涛", "Ward liaison", "病区联络员", "Each unit has submitted its supply count for this shift.", "各病区都已上报本班次的耗材盘点数。"),
      colleague("HIM", "Kira Boyd", "聂静", "Records coordinator", "档案专员", "The receiving log has a delivery number but no acceptance signature yet.", "收货记录上有送货单号，还没有验收签字。"),
      colleague("CLIN", "Luis Reed", "戴川", "Purchasing coordinator", "采购协调员", "The supplier only ships full cases. I’ll update the order after receipt.", "供应商只发整箱，点收完成后我再更新采购单。"),
    ],
    brief: text("Reconcile the sealed glove delivery with clinic stock.", "核对诊所手套库存和待验收的到货。"),
    share: text("Here’s the receiving note, case estimate and purchasing brief. Can we release the order?", "这是收货记录、整箱测算表和采购简报。能下单了吗？"),
    meetings: [text("Supply count", "耗材盘点"), text("Purchase order release", "采购单放行确认")],
    tasks: [text("Verify stock on hand", "核实现有库存"), text("Sign for the delivery", "验收并签字"), text("Round to full cases", "按整箱核算数量")],
    workflow: text("Prepare the replenishment order", "准备耗材补货单"),
  },
  "education-training": {
    comments: [
      comment(0, "question", "Can we confirm a lab place for every learner before the timetable goes out?", "发布课表前，能为每位学员确认实验课名额吗？"),
      comment(2, "F3", "Has the teaching assistant confirmed the ten extra seats?", "助教确认能加开十个名额了吗？"),
      comment(1, "decision", "Can you ask the four learners to confirm their move to the parallel class?", "请联系四位学员，确认是否同意转到平行班。"),
      comment(5, "G8", "Which three learners still need a place across the courses?", "各门课程合计还有哪三位学员没有排上？"),
    ],
    leads: [text("Hazel Shah", "范芸"), text("Luke Mason", "柯明"), text("Tina Ray", "朱萌"), text("Alan Liu", "刘博"), text("Kelly Ford", "邓希")],
    colleagues: [
      colleague("FAC", "Jamie Long", "夏青", "Teaching assistant", "助教", "I can cover the ten-seat lab on Thursday afternoon.", "周四下午我能带十人实验班。"),
      colleague("CAMP", "Anna Cook", "顾淼", "Lab coordinator", "实验室管理员", "All ten workstations have the analytics tools installed.", "十台工作站都装好了分析工具。"),
      colleague("STU", "James Hart", "汪杰", "Student advisor", "学业顾问", "Four learners agreed to switch sections if the times stay the same.", "只要时间不变，有四位学员愿意转到平行班。"),
    ],
    brief: text("Find lab places for 14 more analytics students.", "为多出的 14 位学员安排数据分析实验课。"),
    share: text("The enrollment note, seat plan and timetable options are attached. Can we confirm all 54 places?", "附上报名记录、名额分配和排课方案。54 位学员都能安排吗？"),
    meetings: [text("Lab timetable planning", "实验课排课会"), text("Section transfer check", "转班确认会")],
    tasks: [text("Verify enrollments", "核实报名人数"), text("Reserve the extra lab", "预订加开的实验室"), text("Confirm four transfers", "确认四人转班")],
    workflow: text("Build the class allocation brief", "汇总班级分配方案"),
  },
  "simulated-company": {
    comments: [
      comment(0, text("Hold the October invoice.", "暂缓开具 10 月账单。"), "Can you confirm the invoice stays on hold until Legal replies in writing?", "法务书面回复前，请确认继续暂停开票。"),
      comment(1, "E3", "The signed addendum says November. Can we use month 11 for the forecast?", "签字版补充协议写的是 11 月。预测可以按 11 月起算吗？"),
      comment(2, text("Both dates use the same rate.", "两种日期都适用新价。"), "Does the October price change apply even with a November start?", "即使 11 月才生效，也按 10 月的新价结算吗？"),
      comment(3, "H3", "Can you reconcile the $13,750 difference to one month of service?", "能核实 13,750 美元的差额是否对应一个月服务费吗？"),
      comment(4, text("Before the billing run", "开票前的三项行动"), "Who should record the final decision if Legal replies after the cutoff?", "如果法务在截止后回复，由谁记录最终决定？"),
      comment(5, "B3", "Has Globex confirmed all 250 seats for the renewal?", "Globex 确认续约全部 250 席了吗？"),
      comment(6, text("Please confirm the billing contact.", "请确认收票联系人。"), "Can I send this wording to the customer after you verify the contact?", "你核实收票联系人后，我可以按这份文案回复客户吗？"),
      comment(7, "G11", "Please check the revised $206,250 total before the quarterly review.", "季度评审前，请核对调整后的 206,250 美元合计。"),
    ],
    leads: null,
    colleagues: [
      colleague("SALES", "Yara Hill", "赵岚", "Renewals manager", "续约经理", "Globex signed the addendum after we issued the original order.", "Globex 是在原订单出具后才签的补充协议。"),
      colleague("FIN", "Daniel Scott", "顾洋", "Billing specialist", "开票专员", "I paused the October draft. No invoice has gone out.", "10 月的发票草稿已暂停，还没有发给客户。"),
      colleague("ENG", "Wei Zhang", "张伟", "Provisioning engineer", "开通工程师", "The production tenant is scheduled for November 1.", "生产租户的计划开通日是 11 月 1 日。"),
      colleague("SALES", "Eva Clark", "唐心", "Customer success lead", "客户成功主管", "The customer requested 250 licenses at launch. The other 50 are an option.", "客户要求首批开通 250 个许可，另 50 个是备选。"),
      colleague("FIN", "Isaac Wang", "王言", "Revenue accountant", "收入会计", "I’ll keep October out of the renewal schedule until we have a confirmed date.", "日期确认前，续约计划里先不计 10 月。"),
      colleague("ENG", "Ari Feld", "孙浩", "Migration lead", "迁移负责人", "The October environment is for migration testing only.", "10 月的环境只用于迁移测试。"),
      colleague("SALES", "Lila Quinn", "孟婕", "Deal desk analyst", "商务审核专员", "The quote shows October. I’ve flagged the mismatch in the deal record.", "报价单写的是 10 月，我在商机里标出了日期差异。"),
      colleague("FIN", "Oscar Han", "韩立", "Credit analyst", "信用分析师", "No advance payment is recorded against this renewal.", "这笔续约没有预付款记录。"),
      colleague("HR", "Amina Khan", "景怡", "Enablement manager", "培训经理", "The customer training calendar starts in November too.", "客户培训日历也是从 11 月开始排的。"),
      colleague("ENG", "Mark Hayes", "何峰", "Solutions engineer", "解决方案工程师", "I’ll send the activation checklist to the account team.", "我会把开通清单发给客户经理。"),
      colleague("FIN", "Leah Boyd", "杨静", "Collections lead", "应收主管", "I’ve excluded this draft from the automated reminders.", "这张草稿已从自动催收提醒中排除。"),
      colleague("SALES", "Toby Page", "胡骁", "Contracts coordinator", "合同协调员", "I’ve asked Legal to confirm which start date governs.", "已请法务书面确认以哪个生效日为准。"),
      colleague("FIN", "Nadia Cruz", "叶晴", "Forecast analyst", "预测分析师", "I checked the other seven renewals. Only Globex has conflicting dates.", "其余七笔续约我都核过了，只有 Globex 的日期冲突。"),
      colleague("ENG", "Felix Lee", "赵翔", "Service delivery lead", "交付负责人", "We’ll record the actual go-live time in the handover.", "交付记录中会写明实际启用时间。"),
      colleague("SALES", "Laura Park", "宋悦", "Regional sales lead", "区域销售主管", "I’ll own the customer reply once Finance clears the wording.", "财务确认措辞后，由我向客户回复。"),
    ],
    brief: text("Resolve the Globex start date with Sales, Finance and Engineering.", "与销售、财务和工程团队一起核对 Globex 的生效日。"),
    share: text("Here are the signed terms, Q4 forecast and renewal deck. Which billing date should we send Globex?", "签署条款、第四季度预测和续约汇报都在这里。我们该向 Globex 确认哪个起算日？"),
    meetings: [text("Contract date reconciliation", "合同日期核对"), text("Customer billing confirmation", "客户账期确认")],
    tasks: [text("Compare order and addendum", "比对订单与补充协议"), text("Hold the October draft", "暂缓十月发票草稿"), text("Confirm the activation date", "确认开通日期")],
    workflow: text("Prepare the Globex billing review", "准备 Globex 开票评审"),
  },
};
