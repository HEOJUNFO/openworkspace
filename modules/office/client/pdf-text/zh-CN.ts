import type { PdfTexts } from "../pdf-texts.ts";

export default {
  uplands: {
    series: "UPLANDS / 年度报告", title: "登上高地", subtitle: "北部山地携手耕耘的一年", notes: "野外笔记", outcomes: "首季成果",
    paths: "重新开放的步道", shrubs: "种植的本地灌木株数", budget: "8万美元用在哪里？", trails: "65% 步道工程", habitat: "25% 栖息地",
    support: "10% 后勤",
  },
  bluewater: {
    series: "TIDAL / 实地报告", title: ["潮水", "之下"], subtitle: "一季珊瑚礁调查", season: "五月至九月", metrics: "珊瑚礁数据",
    sites: "调查点", surveys: "夏季风暴过后，四支志愿队重访已标记的相同区域。", coral: "活珊瑚覆盖率", growth: "样区覆盖率从64%上升，避风区增幅最大。",
    photos: "存档照片", tagging: "每张照片标注地点和深度，方便其他团队复查。", next: "下次走访", plan: "五月，团队将在低潮时比对影像，检查新生珊瑚是否平安过冬。",
  },
  hirebrief: {
    series: "人力资源 / 产品设计", quarter: "四月至六月", title: "招聘报告", open: "在招岗位", days: "24天", time: "发出录用通知用时",
    acceptance: "接受率", funnel: "招聘转化漏斗", counts: "人数 / 占比", applied: "申请", screened: "通过筛选", interviews: "面试",
    offered: "收到录用通知", hired: "入职", action: "七月行动", plan: "每四次面试仅发出一份录用通知。安排集体面试前先审核作品集。再面试20人后复核录用通知发放率。",
  },
  quarterly: {
    series: "CLEARWIND / 财务", quarter: "第三季度", title: "业绩", period: "季度截至9月30日", margin: "营业利润率保持在30%",
    results: "服务续约贡献6万美元新增收入。四个新风电场上线，技术人员工时增加。", units: "千美元", previous: "第二季度", change: "变动", revenue: "营收",
    field: "现场服务", overhead: "管理费用", profit: "营业利润", outlook: "第四季度展望", plan: "两份合同待续约。批准周末加班前先安排冬季检查。",
  },
  milestones: {
    series: "工作室历程 / 2016–2026", title: "十年童趣", first: "初次印刷", print: "两位插画师在共用厨房印了50本马戏团故事书。", studio: "自己的工作室",
    evenings: "新印刷工作室每月举办绘画之夜。", tour: "巡展之旅", schools: "巡展把故事带到六个城镇的18所学校。", future: "新篇章",
    readers: "小读者参与编辑第十本书并挑选封面。",
  },
  designweek: {
    dates: "10月5日、6日", title: "设计节", program: "讲座、工作室与装置", weekend: "周末活动", opening: "开放时间 09:00–19:00 / 免费入场",
    saturday: "周六 / 05", sunday: "周日 / 06", type: "动态字体", print: "印出一条街区", light: "用光筑造", critiques: "公开点评",
    remarks: "开幕致辞", public: "公共空间设计", materials: "新材料实验室", archive: "档案之后", stage: "A舞台", gallery: "主展厅",
    studio: "2号工作室", courtyard: "庭院", workshops: "每场工作坊限24人。每天早上到接待处领取时段票。",
  },
  identity: {
    title: "视觉识别", subtitle: "标志、配色与字体系统", edition: "工作室手册 / 第01版", essentials: "基本规范", space: "01 留白",
    margin: "四周留出正方形边长一半的空白。超过24像素时用完整标志，保持句点可见。", color: "02 色彩", type: "03 字体",
    fonts: "标题用 Arial Bold，说明用 Arial Regular。标题与图注左侧对齐。",
  },
  facilitate: {
    series: "主持人指南 / 45分钟", title: ["让想法", "成真"], subtitle: "快速原型工作坊", teams: "三人一组 / 纸、胶带和一支笔", test: "验证一个假设",
    prototype: "选择熟悉的任务，做出无需说明就能让同伴试用的最简纸质原型。", sketch: "01 草图 / 15分钟", observe: "02 观察 / 30分钟",
    watch: "把原型交给另一组两人，记录首次停顿和下一步尝试。", draw: "画出任务起点和用户知道任务完成的时刻。", close: "共同总结 / 圈出下次测试前要改进的一点。",
  },
  summer: {
    series: "开放学校 / 2027", title: ["暑期", "工作室"], subtitle: "短期课程指南", month: "七月", choose: "选择工作室",
    hours: "每门课周一至周五10点至16点上课，学费含材料费。", paperDate: "7月5日", paper: "纸上造型", print: "用纸质遮罩和两色油墨制作一小批版画。",
    lightDate: "7月12日", light: "观察光线", portraits: "用单灯拍五张人像，编辑一张接触印样。", bookDate: "7月19日", books: "手工书",
    bind: "折纸、缝线，装订一本带印花书衣的笔记本。", deadline: "5月28日前报名", apply: "将第一和第二志愿发送到 school@example.com。每门课限12人，学费180美元。",
  },
  seasons: {
    series: "年度计划 / 零售", title: "门店这一年", winter: "一季度", winterMonths: "1月至3月", listen: "倾听",
    interview: "访谈24位顾客", returns: "梳理退货流程", wait: "检查等待时间", spring: "二季度", springMonths: "4月至6月", try: "试验",
    layouts: "测试两种布局", pickup: "试行到店自提", train: "培训楼面主管", summer: "三季度", summerMonths: "7月至9月", expand: "扩展",
    stores: "增设三家店", labels: "检查货架标签", reorder: "设定补货点", autumn: "四季度", autumnMonths: "10月至12月", review: "回顾",
    sales: "比较销售额", survey: "调查团队意见", targets: "制定下阶段目标",
  },
  archive: {
    title: "雕刻", subtitle: "木与记忆展", bird: "聆听的鸟", gallery: "作品聚焦 / 04展厅", dates: "5月12日至8月20日",
    study: "01 / 藏品研究", grain: "读懂木纹", caption: "聆听的鸟 / 梨木雕刻、油和蜡",
    description: "鸟喙、身体和脚由一整块梨木雕成。找找从眼睛斜向尾部的木纹。作者让它在一道道刻痕间显露。", again: "再看一眼",
    observe: "走到展柜左侧。斜光把每道螺旋刻纹变成一幅影画。鸟的轮廓在哪里结束，图案又从哪里开始？",
  },
  postmark: {
    series: "PORT / 第01期", title: "步行看城市", hours: "24小时", route: "从市场到港口", day: "漫长的星期六",
    market: "买一个热面包卷和新鲜水果，从西门前往花摊。", arcade: "沿阳台下的瓷砖小径走，抬头看彩绘天花板。", lane: "在旧仓库吃午饭，再参观楼上的印刷工作室。", river: "河畔",
    bank: "沿宁静的河岸经过渡口，拾级而上去玫瑰园。", lights: "港口灯火", sunset: "看夕阳落到音乐厅后面。乘4路车返回市场。",
    distance: "4.2公里 / 起终点均为 Market Hall",
  },
  orchard: {
    venue: "围墙花园", title: "仲夏晚餐", hours: "周四至周日 / 晚6点起", menu: "花园风味", soup: "豌豆汤", mint: "薄荷、柠檬油与烤黑麦面包",
    tomatoes: "传统品种番茄", basil: "配手撕罗勒与新鲜奶酪", squash: "烤南瓜", sage: "鼠尾草黄油与烟熏杏仁", trout: "炭烤鳟鱼",
    fennel: "茴香、新土豆与酸模", tart: "杏子挞", cream: "迷迭香奶油与蜂蜜", soda: "柠檬马鞭草苏打水", citrus: "柑橘皮与气泡水",
    allergies: "如有食物过敏，请在点餐时告知服务人员。",
  },
  farmfold: {
    share: "认领一份收成", pickup: "六月至十月，每周六领取一箱蔬菜。您的认购帮助我们规划春播量。", visit: "来访指南", barn: "谷仓",
    address: "26 Willow Lane, East Vale。沿小路经过池塘，寻找黄色大门。", hours: "开放时间", open: "周六9点至14点，请自带袋子装蔬菜。", farm: "农场",
    subtitle: "田间一季", spring: "春季", sow: "播种", seed: "豌豆和萝卜先在棚内育苗。土壤回暖后，在行间种生菜。", swap: "参加种子交换会",
    swapDate: "4月12日 / 10点", summer: "夏季", pick: "采摘", harvest: "首批番茄七月成熟。我们趁清晨凉爽采摘，在阴凉处装箱。", tour: "参观大棚",
    tourDate: "7月19日 / 9点", autumn: "秋季", save: "储藏", store: "南瓜存入谷仓，豆子留种，空地种上冬黑麦。", packet: "制作种子袋",
    packetDate: "10月11日 / 正午",
  },
  imprint: {
    issue: "第08期", title: "阴影的形状", visit: "工作室探访 / MIRA LIN", subtitle: "柔和的边缘",
    brim: "窗边，Mira 转动帽檐，直到影子触及衣领。再缝一针，布料就能自己定型。", fabric: "第二套造型中，她用疏织面料换下硬帆布。轮廓不变，光却透了进来。",
    credits: "摄影 Rae Kim / 造型 Lila Moore",
  },
  specimen: {
    series: "NORTH / 产品说明", title: "Arc 台灯", subtitle: "一小片光",
    description: "低矮的灯罩让光线聚在书本或床头柜旁。扁平底座可滑入一摞纸下，开关触手可及。", finish: "饰面", red: "氧化红", height: "高度", diameter: "直径",
    cable: "电线", orders: "订购 studio@example.com",
  },
  ratecard: {
    kit: "媒体资料", subtitle: "关于美食、制作者和相聚地点的故事。", audience: "受众与广告", season: "春季 / 夏季", partnership: "携手合作",
    readers: "每周五，18,400名读者会收到一份食谱、一篇短访谈和一份街区指南。", newsletter: "电子通讯", placement: "一则60词广告、一张产品照和一个直达链接。",
    visit: "工作室探访", interview: "一篇精编访谈、五张原创照片和两条社交帖。", sponsor: "季度伙伴", offer: "八周内投放四期通讯广告并探访一次工作室。",
    booking: "预订 / media@example.com", rates: "价格以美元计。请提前三周预订版位。",
  },
  furnish: {
    series: "STILL / 家居", collection: "系列03", title: "静谧居室", subtitle: "赭石、橡木与亚麻的柔和造型", selection: "精选单品",
    sofa: "双人沙发", velvet: "赭色天鹅绒", lamp: "台灯", red: "氧化红", samples: "材料样本", set: "八件套",
    orders: "订购 / home@example.com / 软包家具请预留六周。",
  },
  nocturne: {
    venue: "RIVER HALL / 10月18日", subtitle: "水岸音乐与电影", prospectus: "合作计划书", edition: "第04版", join: "加入计划",
    funding: "为本地短片资助现场配乐。去年三场放映接待840位观众，向12位乐手支付报酬。", lead: "首席伙伴", score: "委约新配乐，与导演同台。含20个预留座位。",
    screen: "放映伙伴", screening: "主持首映并列名片尾。含十个预留座位。", access: "公益伙伴", tickets: "为音乐专业学生提供50张免费票。含四个预留座位及节目单署名。",
    deadline: "8月12日前预订", contact: "合作 / riverhall@example.com",
  },
  foresee: {
    series: "设计风向 / 第07期", title: "多点趣味", subtitle: "印刷小实验", edges: "粗糙边缘", cut: "保留一道切痕，展示形状如何制成。",
    characters: "大角色", mascot: "让吉祥物占半张封面，把文字移到封底。", inks: "两种油墨", overlap: "叠印透明色，发现第三种颜色。",
  },
} satisfies PdfTexts;
