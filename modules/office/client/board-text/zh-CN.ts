import type { BoardTexts } from "../board-texts.ts";

export default {
  sailboat: {
    page: "帆船复盘会", title: "帆船复盘", intro: "15 分钟 / 一起回顾", destination: "我们的目的地", invite: "邀请首批 100 个团队",
    wind: "风", momentum: "是什么推动了我们？", demos: "每日演示", reviews: "快速评审", sun: "太阳", highlight: "哪个时刻最让人开心？",
    signup: "首次注册", thanks: "一封感谢信", anchor: "船锚", obstacle: "是什么拖慢了团队？", trackers: "两套跟踪工具",
    briefs: "迟交的需求简报", rocks: "礁石", risk: "接下来可能遇到什么难题？", holiday: "假期值班", imports: "导入缓慢",
  },
  blackbox: {
    page: "故障回放", title: "黑匣子", incident: "09 / 结算中断", prompt: "追踪证据，为每项修复指定负责人。", trigger: "导火索",
    cache: "缓存缩小", changes: "变更日志", peak: "用峰值数据测试", signal: "信号", errors: "错误率上升", orders: "涉及 12% 的订单",
    alert: "达到 2% 时告警", impact: "影响", retries: "订单重试", chats: "43 次客服对话", notice: "发布公告", response: "响应",
    undo: "撤销发布", ops: "运维值班", rollback: "记录回滚耗时", recovery: "恢复", cart: "购物车恢复", queue: "队列清空",
    refunds: "检查全部退款", followup: "跟进 / Mila 将在周五主持下一次回滚演练。",
  },
  climb: {
    page: "项目启动", title: "攀登", intro: "先确定要登上的峰顶，再选择路线。", camp: "大本营", hikers: "访谈十位徒步者", july: "7 月 / Rae",
    ridge: "第一道山脊", trail: "测试步道地图", august: "8 月 / Finn", summit: "峰顶", locals: "向 500 名当地居民开放",
    september: "9 月 / Sol", help: "什么能帮助我们？", obstacles: "什么可能阻碍我们？", success: "如何确认成效？", partners: "步道合作伙伴",
    permits: "许可延期", visits: "20 次回访", trials: "周末试走", signal: "信号不稳", walks: "5 次合作徒步",
  },
  interviews: {
    page: "切换原因访谈", title: "他们为什么换了工具？", intro: "任务访谈 / 30 分钟", purpose: "出差时，我想趁还记得细节把费用分享给同事。",
    before: "切换之前", break: "什么打破了习惯？", receipts: "收据丢失", busy: "繁忙的月份", totals: "手动汇总", deadline: "错过截止日期",
    quotes: "他们的原话", wording: "记录原话。", late: "我总是迟交", guess: "我只能靠猜", scan: "我试着扫了一下", minute: "只花了一分钟",
    criteria: "决策标准", outcome: "什么改变了结果？", setup: "设置快", offline: "离线模式", log: "共享记录", trust: "经理信任",
    test: "下一项测试 / 观察两位出差者如何分摊一张收据上的费用。",
  },
  festival: {
    page: "音乐节复盘", title: "演出结束后", intro: "户外音乐节 / 20 分钟", vote: "用圆点投票", encore: "返场", keep: "保留有效的做法。",
    sunset: "日落时段", vendors: "本地摊商", break: "中场休息", delay: "哪里让人觉得慢？", bags: "行李安检", merch: "周边商品排队",
    cut: "删减", drop: "去掉一个多余步骤。", tickets: "纸质票", bands: "贵宾腕带", next: "下一季", experiment: "做一个小实验。",
    silent: "静音舞台", kids: "儿童午场",
  },
  radial: {
    page: "发布导图", intro: "01 / 推向市场", title: "发布导图", prompt: "选择一个分支，在每张便签上写一项决定。", app: "旅行应用",
    audience: "受众", hikers: "周末徒步者", residents: "新居民", promise: "承诺", plan: "几分钟内规划", routes: "比较路线",
    channels: "渠道", clubs: "户外俱乐部", news: "城市简报", milestones: "里程碑", beta: "5 月公测", launch: "6 月发布",
  },
  relay: {
    page: "退货流程", title: "一次退货，三个团队", intro: "跟踪交接过程", customer: "顾客", support: "客服", finance: "财务",
    request: "申请退货", receipt: "提供收据", check: "核查订单", confirm: "确认商品", credit: "退款入账", notice: "发送通知",
    close: "关闭工单", prompt: "工作坊 / 给每处延误添加便签。谁负责下一步？",
  },
  fishbone: {
    page: "原因分析", title: "订单为何延误？", intro: "原因分析 / 25 分钟", orders: "延误订单", people: "人员", gaps: "周末人手不足",
    starters: "新员工", process: "流程", batch: "分批放行", review: "额外审核", systems: "系统", scanner: "扫码慢",
    updates: "更新丢失", supplies: "耗材", shortage: "纸箱短缺", labels: "标签缺失", metrics: "指标", cutoff: "截止时间有误",
    counts: "计数过时", site: "场地", dock: "只有一个装货台", aisles: "过道狭窄",
  },
  branching: {
    page: "请求分流", title: "进入哪个队列？", intro: "客服 / 分流决策树", request: "新请求", urgent: "紧急？", onCall: "呼叫值班人员",
    refund: "退款？", billing: "转交账务组", queue: "标准队列", yes: "是", no: "否", rule: "紧急 / 整个团队无法访问，或线上服务中断。",
  },
  branches: {
    page: "协作约定", title: "我们如何协作", team: "一个团队", meetings: "会议", decision: "明确要做的决定", recap: "分享纪要",
    focus: "专注", mornings: "保留上午时间", quiet: "使用免打扰时段", feedback: "反馈", ask: "结合情境提问", revise: "提出修改建议",
    growth: "成长", pair: "每周五结对", rotate: "轮流带队",
  },
  businessmodel: {
    page: "商业模式", title: "商业模式", intro: "试点 / 社区维修俱乐部", partners: "合作伙伴", shops: "自行车店", libraries: "图书馆",
    activities: "活动", repairs: "每周维修", resources: "资源", tools: "工具借用站", value: "价值", help: "本地互助",
    waste: "减少浪费", relationships: "客户关系", evenings: "晚间开放", channels: "渠道", bulletin: "社区公告",
    customers: "客户", commuters: "通勤者", cyclists: "骑行新手", costs: "成本结构", room: "场地租金", parts: "替换零件",
    insurance: "保险", revenue: "收入来源", annual: "年票", day: "日票", donations: "捐款",
  },
  quadrant: {
    page: "影响与投入", title: "筛选想法", intro: "按影响和投入移动想法", now: "立即执行", form: "精简表单", search: "快速搜索",
    filters: "保存筛选条件", plan: "纳入计划", billing: "团队计费", offline: "离线访问", boards: "共享白板", gap: "填补空缺",
    icons: "新图标", help: "帮助链接", preview: "分享预览", postpone: "暂缓", themes: "主题生成器", editor: "新编辑器",
    video: "视频聊天", high: "高", low: "低", impact: "影响", lower: "投入较少", higher: "投入较多",
  },
  outcomes: {
    page: "从工作到改变", title: "我们生产了 10,000 把雨伞。", subtitle: "有人因此没淋湿吗？", output: "产出", units: "10,000 把",
    count: "统计产量", ledger: "生产台账", reach: "覆盖", people: "6,200 人", check: "核实领取人", receipts: "领取凭证",
    outcome: "成效", users: "4,100 名使用者", observe: "观察实际使用情况", survey: "雨天调查", impact: "影响",
    trips: "淋雨的次数减少了吗？", test: "验证差异", routes: "比较路线", next: "接着问 / 如果没有我们，有多少次出行也不会淋湿？",
  },
  usecases: {
    page: "技术评估", title: "选择试点", prompt: "投入团队前先评估证据。", opportunity: "机会", time: "节省时间", evidence: "证据",
    risk: "风险", next: "下一步", tickets: "工单分流", ticketTime: "每周 12 小时", labels: "1,200 个标签", queue: "队列错误",
    pilot: "与运营团队试点", replies: "建议回复", replyTime: "每周 6 小时", examples: "400 个示例", tone: "语气不当",
    draft: "在草稿中测试", duplicates: "标记重复项", duplicateTime: "每周 3 小时", baseline: "没有基线", orders: "漏掉订单",
    sample: "收集样本", decision: "决定 / 在一个队列中测试分流，处理 100 张工单后共同复查错误。",
  },
  delivery: {
    page: "画展开幕", title: "从需求简报到开幕", duration: "8 周计划", week: "第 {week} 周", brief: "需求简报", scope: "商定范围",
    concept: "概念", layout: "绘制布局草图", loans: "借展", agreements: "确认协议", fabrication: "制作", displays: "搭建展台",
    promotion: "宣传", campaign: "启动宣传活动", installation: "布展", hang: "悬挂作品", opening: "开幕", launch: "开展",
    shipping: "节点 01 / 发运前签署借展协议。", lighting: "节点 02 / 开幕前检查照明。",
  },
  journey: {
    page: "新会员旅程", title: "从访客到常客", intro: "顾客旅程", notice: "注意到", share: "朋友分享了\n课程链接。", fit: "适合我吗？",
    compare: "比较", browse: "浏览教师介绍\n和各档价格。", level: "哪个级别？", book: "预约", pay: "选择时段\n并付款。", cancel: "能取消吗？",
    arrive: "到达", meet: "在门口见到\n接待人员。", time: "我准时吗？", join: "参与", try: "与搭档一起\n尝试新技能。", skill: "我学会了吗？",
    return: "再来", ask: "询问下一次\n上课时间。", teacher: "还是同一位老师吗？",
  },
  moodboard: {
    page: "工作室图册", title: "静谧空间", intro: "材料 / 研究 01", forest: "森林绿", sage: "鼠尾草绿", ochre: "赭黄", clay: "陶土红",
    walnut: "胡桃棕",
  },
  wireframes: {
    page: "课程预约", title: "预约课程", intro: "移动端流程 / 依次点击五个步骤", discover: "发现", find: "查找课程", ceramics: "陶艺",
    painting: "绘画", pottery: "查看陶艺", details: "详情", basics: "陶艺基础", saturday: "星期六", price: "45 分钟 / $30",
    dates: "查看日期", reserve: "预约", time: "选择时间", morning: "上午 10 点", afternoon: "下午 2 点", spot: "预留名额",
    review: "核对", seat: "一个名额", studio: "3 号工作室", total: "合计 $30", confirm: "确认", success: "成功",
    booked: "报名成功！", date: "周六 / 上午 10 点", calendar: "添加到日历", ok: "好", test: "测试 / 新学员能否独自完成周六上午的课程预约？",
  },
  monsters: {
    page: "怪兽实验室", title: "怪兽工作坊", intro: "破冰活动 / 6 分钟", parts: "01 选择部件", face: "02 拼出一张脸",
    drag: "将形状拖到脸上。", story: "03 讲个故事", prompt: "给它起名，想想它的特长\n和最爱吃的零食。",
  },
  chapters: {
    page: "故事节拍", title: "故事节拍", intro: "短篇小说 / 重排场景", hook: "悬念", voice: "阁楼里的声音", lives: "谁住在那里？",
    call: "召唤", key: "丢失的钥匙", enter: "进去还是等？", turn: "第一次转折", door: "门开了", tune: "熟悉的旋律", climb: "情节推进",
    records: "一整面墙的唱片", spins: "一张还在转", midpoint: "中点", own: "她自己的声音", future: "未来的日期", cost: "代价",
    floor: "地板塌了", trapped: "无路可走", choice: "选择", save: "救下一张唱片", player: "还是救下唱机", climax: "高潮",
    sing: "她跟着唱", shift: "房间变了", return: "回归", sunlight: "阳光重现", empty: "阁楼空了", last: "最后的画面",
    child: "孩子在哼唱", same: "同一段旋律",
  },
} satisfies BoardTexts;
