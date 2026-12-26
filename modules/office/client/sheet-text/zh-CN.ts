import type { SheetTexts } from "../sheet-texts.ts";

export default {
  target: {
    target: "目标", actual: "实际", attainment: "达成率", variance: "差额", north: "北区", central: "中区", south: "南区",
    title: "销售业绩", monthly: "01    /    月销售额与目标对比", regions: "02    /    各区域贡献", hint: "请在下方填写目标和各区域销售额。",
    month: "月份",
  },
  cashflow: {
    settled: "已结算", forecast: "预测", opening: "期初余额", closing: "期末余额", title: "现金流量表　/　2026 年",
    projection: "USD　·　未来 6 个月预测", june: "6 月末余额", december: "12 月末预测余额", lowest: "预计最低余额", monthEnd: "月末可用现金",
    hint: "在下方修改收支，7 月至 12 月使用预估值。在 I15 填写期初余额。", month: "月份", receipts: "收款", payroll: "薪资", operating: "运营支出",
    net: "净现金流", basis: "数据类型",
  },
  year: {
    income: "收入", expenses: "支出", savings: "储蓄", rate: "储蓄率", title: "年度家庭账本", monthly: "每月收支",
    breakdown: "支出构成", housing: "住房", essentials: "日用品", leisure: "休闲", month: "月份", category: "类别",
  },
  profit: {
    tab: "损益", revenue: "营收", profit: "利润", margin: "利润率", costs: "总成本", title: "工作室运营预算", monthly: "每月利润",
    peak: "最高月利润", year: "全年", payroll: "薪资", month: "月份", rent: "租金", supplies: "耗材",
  },
  ads: {
    budget: "预算", spend: "花费", orders: "订单数", revenue: "营收", title: "广告投放效果", quarter: "第三季度　/　USD",
    roas: "广告支出回报率", costs: "01    /    预算与花费", byChannel: "02    /    各渠道订单数", channel: "渠道", clicks: "点击次数",
    perOrder: "每单成本", search: "搜索", social: "社交媒体", display: "展示广告", video: "视频", creators: "内容创作者",
    email: "电子邮件", referrals: "推荐", events: "活动",
  },
  funnel: {
    visits: "访问量", cart: "加入购物车", checkout: "结账", orders: "订单数", rate: "转化率", revenue: "营收", title: "店铺转化情况",
    period: "14 天　/　USD", dailyRevenue: "每日营收", dailyRate: "每日转化率", basket: "平均订单金额",
    calculation: "转化率 = 订单数 ÷ 访问量", day: "天数",
  },
  aging: {
    balance: "应收余额", overdue: "逾期金额", title: "应收账款　/　USD", asOf: "截至日期", overThirty: "逾期超 30 天",
    overNinety: "逾期超 90 天", byClient: "各客户未收款项", byAge: "按账龄划分的余额", client: "客户", invoice: "发票号",
    billed: "开票金额", paid: "已收金额", due: "到期日", daysLate: "逾期天数", collected: "回款率", age: "账龄（天）", current: "未逾期",
  },
  hiring: {
    tab: "第三季度", applications: "申请人数", screened: "通过筛选", interviewed: "已面试", offers: "发出录用通知", accepted: "接受录用",
    offerRate: "录用率", acceptance: "接受率", title: "招聘进度", quarter: "2026 年第三季度", candidates: "各阶段候选人数",
    hires: "各渠道入职人数", channel: "招聘渠道", referrals: "内部推荐", careers: "招聘官网", campus: "校园招聘", agencies: "招聘机构",
    boards: "招聘网站", social: "社交媒体", events: "招聘活动",
  },
  event: {
    budget: "预算", actual: "实际支出", remaining: "剩余预算", title: "秋季市集　/　活动预算", hint: "USD　·　修改数量和单价",
    breakdown: "资金去向", comparison: "预算与实际支出", attendance: "预计到场人数", perGuest: "人均实际成本", category: "类别",
    units: "数量", price: "单价", share: "占比", used: "使用率", venue: "场地", catering: "餐饮", lighting: "灯光",
    signage: "标识牌", security: "安保", print: "印刷", transport: "运输",
  },
  reconcile: {
    planned: "计划付款", paid: "实际付款", variance: "差额", title: "月度对账", unmatched: "不符笔数", plan: "01    /    计划付款",
    payments: "02    /    实际付款", category: "类别", planShare: "计划占比", actualShare: "实际占比", reference: "凭证号",
    check: "核对", rent: "租金", software: "软件", transport: "交通", supplies: "耗材", travel: "差旅", insurance: "保险",
    legend: "✓ 金额一致　　≠ 请按收据核对付款金额",
  },
  wallet: {
    income: "收入", expenses: "支出", savings: "储蓄", title: "我的钱花在哪儿", remaining: "未分配金额", breakdown: "每月分配",
    goals: "储蓄目标", emergency: "应急金", travel: "旅行", education: "教育", progressHeader: "用途　/　已存　/　目标　/　进度",
    amount: "金额", saved: "已存", target: "目标", progress: "进度", salary: "工资", contract: "合同收入", interest: "利息",
    housing: "住房", food: "餐饮", transport: "交通", utilities: "水电燃气", insurance: "保险", leisure: "休闲",
    fitness: "健身", hint: "圆环图显示支出、储蓄和结余。余额为负表示计划用款超过收入。", category: "类别",
  },
  inventory: {
    journal: "亚麻封面笔记本", planner: "周计划本", cards: "卡片套装", markers: "马克笔套装", mat: "桌垫", case: "笔袋", tabs: "索引标签",
    ruler: "黄铜尺", ink: "钢笔墨水", tape: "纸胶带",
  },
  stock: {
    onHand: "现有库存", value: "库存价值", received: "入库量", shipped: "出库量", title: "仓库概况", movement: "各商品出入库数量",
    quantityFormula: "期末库存 = 期初库存 + 入库量 − 出库量", valueFormula: "库存价值 = 期末库存 × 单位成本", product: "商品",
    opening: "期初库存", cost: "单位成本", sellThrough: "售罄率",
  },
  reorder: {
    quantity: "订货量", days: "可用天数", reorder: "需补货", title: "补货跟踪", extra: "额外备货天数", needed: "需增加的数量",
    empty: "缺货", orderUsd: "订货金额　/　USD", hint: "目标库存 = 日需求量 ×（到货天数 + 额外备货天数）。留空表示未知，0 表示无库存或无需求。",
    product: "商品", onHand: "现有库存", daily: "日需求量", lead: "到货天数", cost: "单位成本", value: "订货金额",
  },
  buildcost: {
    estimate: "预估成本", actual: "实际成本", remaining: "剩余预算", used: "使用率", title: "装修成本控制", phase: "第一阶段　/　USD",
    byTrade: "各工种预估与实际成本", byType: "实际成本构成", materials: "材料", labor: "人工", equipment: "设备",
    overBudget: "超出预算的工种数", trade: "工种", setup: "现场准备", flooring: "地面铺装", partitions: "隔断", electrical: "电气施工",
    plumbing: "给排水", joinery: "木工", painting: "油漆", lighting: "照明", finishing: "收尾",
  },
  timeline: {
    tab: "第 1 至 12 周", owner: "负责人", progress: "进度", title: "上线排期", hint: "填写起始周和持续周数，时间轴会随计划更新。",
    discovery: "前期调研", scope: "确定范围", userFlows: "用户流程", prototype: "原型制作", study: "可用性研究", design: "视觉设计",
    ui: "界面", services: "服务", integration: "集成测试", pilot: "试点", rollout: "推广上线", review: "复盘",
    define: "01    /    定义", build: "02    /    开发", release: "03    /    发布", task: "任务", start: "起始周",
    weeks: "周数", completed: "已完成任务数", average: "平均进度",
  },
  shifts: {
    tab: "7 天", rest: "休息", early: "早班", midday: "中班", late: "晚班", title: "团队排班表", week: "本周开始日期",
    codes: "班次代码", hint: "在下方可编辑的排班表中填写上面的代码。每个班次按 8 小时计算。", member: "团队成员", hours: "工时",
    roster: "在此编辑班次　/　0 休息　1 早班　2 中班　3 晚班",
  },
  matrix: {
    now: "立即处理", schedule: "安排时间", delegate: "委派", reconsider: "重新考虑", title: "任务优先级",
    hint: "重要和紧急两列中，1 表示是，0 表示否。", task: "任务", important: "重要", urgent: "紧急", key: "排序键", payment: "修复支付流程",
    summer: "准备夏季简报", meeting: "预订会议室", themes: "测试新配色主题", quote: "确认供应商报价", mentoring: "规划辅导课程",
    guests: "更新来宾名单", plants: "重新摆放办公室绿植", launch: "批准上线文案", goals: "回顾季度目标", badges: "检查活动名牌",
    survey: "规划下一次调查", summary: "每个象限显示前 7 项匹配任务，计数包含列表中所有匹配的任务。",
  },
  editorial: {
    title: "内容日历", byChannel: "各渠道发布量", blog: "博客", social: "社交媒体", video: "视频", email: "电子邮件",
    scheduled: "已排期", hint: "在 G2 设置月份。日期下的数字表示计划发布的内容数量。请使用右侧的渠道名称。", day: "日期", channel: "渠道", story: "选题",
    owner: "负责人", format: "形式", stage: "阶段", studio: "工作室的一周", tour: "60 秒逛工作室", materials: "如何选择本地材料",
    team: "团队来信", sketch: "从草图到上架", reuse: "包装盒再利用的三种方法", makers: "认识创作者", collection: "新品系列指南", article: "文章",
    gallery: "图集", clip: "短片", letter: "信件", published: "已发布", review: "审核中", draft: "草稿",
  },
  meetings: {
    tab: "两周", booked: "会议时长", available: "可用时长", meetings: "会议数", title: "日程负荷", current: "本周", next: "下周",
    schedule: "每日安排（小时）", daily: "每日会议数", day: "日期", hours: "工作时长", away: "不在岗", focus: "专注时长", rate: "会议占比",
    hint: "可用时长不含休假、会议和专注时间。珊瑚色标记日程超出工作时长的日期。",
  },
  pulse: {
    tab: "14 天", energy: "精力", mood: "心情", sleep: "睡眠（小时）", title: "每日状态记录", hint: "请给精力和心情打 1 到 5 分",
    averageEnergy: "平均精力评分", averageMood: "平均心情评分", averageSleep: "平均睡眠时长（小时）", summary: "两周概览",
    scores: "各心情评分对应的天数", day: "日期", moment: "值得记住的时刻", walk: "上班前沿河散步。", draft: "午饭前写完了初稿。",
    dinner: "和朋友一起吃晚饭。", reading: "放下手机读了一小时书。",
  },
} satisfies SheetTexts;
