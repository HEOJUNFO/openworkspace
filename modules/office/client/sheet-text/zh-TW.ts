import type { SheetTexts } from "../sheet-texts.ts";

export default {
  target: {
    target: "目標", actual: "實績", attainment: "達成率", variance: "差額", north: "北區", central: "中區", south: "南區",
    title: "銷售業績", monthly: "01    /    每月營收與目標比較", regions: "02    /    各區業績占比", hint: "請在下方輸入目標與各區銷售額。",
    month: "月份",
  },
  cashflow: {
    settled: "已結算", forecast: "預估", opening: "期初餘額", closing: "期末餘額", title: "現金流量表　/　2026 年",
    projection: "USD　·　未來 6 個月預估", june: "6 月底餘額", december: "12 月底預估餘額", lowest: "預估最低餘額", monthEnd: "月底可用現金",
    hint: "在下方編輯收支，7 月至 12 月採用預估值。請在 I15 輸入期初餘額。", month: "月份", receipts: "收款", payroll: "薪資",
    operating: "營運支出", net: "淨現金流", basis: "資料類型",
  },
  year: {
    income: "收入", expenses: "支出", savings: "儲蓄", rate: "儲蓄率", title: "年度家庭收支簿", monthly: "每月收支",
    breakdown: "支出分布", housing: "居住", essentials: "生活用品", leisure: "休閒", month: "月份", category: "類別",
  },
  profit: {
    tab: "損益", revenue: "營收", profit: "利潤", margin: "利潤率", costs: "總成本", title: "工作室營運預算", monthly: "每月利潤",
    peak: "單月最高利潤", year: "全年", payroll: "薪資", month: "月份", rent: "租金", supplies: "耗材",
  },
  ads: {
    budget: "預算", spend: "花費", orders: "訂單數", revenue: "營收", title: "廣告活動成效", quarter: "第 3 季　/　USD",
    roas: "廣告投資報酬率", costs: "01    /    預算與花費", byChannel: "02    /    各管道訂單數", channel: "管道", clicks: "點擊次數",
    perOrder: "每筆訂單成本", search: "搜尋", social: "社群媒體", display: "多媒體廣告", video: "影片", creators: "創作者",
    email: "電子郵件", referrals: "推薦", events: "活動",
  },
  funnel: {
    visits: "造訪次數", cart: "加入購物車", checkout: "結帳", orders: "訂單數", rate: "轉換率", revenue: "營收", title: "商店轉換成效",
    period: "14 天　/　USD", dailyRevenue: "每日營收", dailyRate: "每日轉換率", basket: "平均訂單金額",
    calculation: "轉換率 = 訂單數 ÷ 造訪次數", day: "天數",
  },
  aging: {
    balance: "應收餘額", overdue: "逾期金額", title: "應收帳款　/　USD", asOf: "截至日期", overThirty: "逾期超過 30 天",
    overNinety: "逾期超過 90 天", byClient: "各客戶未收款項", byAge: "各帳齡區間餘額", client: "客戶", invoice: "發票號碼",
    billed: "開票金額", paid: "已收金額", due: "到期日", daysLate: "逾期天數", collected: "收款率", age: "帳齡（天）", current: "未逾期",
  },
  hiring: {
    tab: "第 3 季", applications: "應徵人數", screened: "通過篩選", interviewed: "已面試", offers: "錄取通知", accepted: "接受聘用",
    offerRate: "錄取率", acceptance: "接受率", title: "招募進度", quarter: "2026 年第 3 季", candidates: "各階段應徵人數",
    hires: "各管道錄用人數", channel: "招募管道", referrals: "員工推薦", careers: "徵才網頁", campus: "校園徵才", agencies: "人力仲介",
    boards: "求職網站", social: "社群媒體", events: "徵才活動",
  },
  event: {
    budget: "預算", actual: "實際支出", remaining: "剩餘預算", title: "秋季市集　/　活動預算", hint: "USD　·　編輯數量與單價",
    breakdown: "支出明細", comparison: "預算與實際支出", attendance: "預計出席人數", perGuest: "每人實際成本", category: "類別",
    units: "數量", price: "單價", share: "占比", used: "使用率", venue: "場地", catering: "餐飲", lighting: "燈光",
    signage: "指示牌", security: "保全", print: "印刷", transport: "運輸",
  },
  reconcile: {
    planned: "預計付款", paid: "實際付款", variance: "差額", title: "每月對帳", unmatched: "不符筆數", plan: "01    /    預計付款",
    payments: "02    /    實際付款", category: "類別", planShare: "預計占比", actualShare: "實際占比", reference: "憑證編號",
    check: "核對", rent: "租金", software: "軟體", transport: "交通", supplies: "耗材", travel: "差旅", insurance: "保險",
    legend: "✓ 金額相符　　≠ 請依收據核對付款金額",
  },
  wallet: {
    income: "收入", expenses: "支出", savings: "儲蓄", title: "我的錢都花在哪裡", remaining: "未分配金額", breakdown: "每月分配",
    goals: "儲蓄目標", emergency: "緊急預備金", travel: "旅遊", education: "教育", progressHeader: "用途　/　已存　/　目標　/　進度",
    amount: "金額", saved: "已存", target: "目標", progress: "進度", salary: "薪資", contract: "接案收入", interest: "利息",
    housing: "居住", food: "飲食", transport: "交通", utilities: "水電瓦斯", insurance: "保險", leisure: "休閒",
    fitness: "健身", hint: "環圈圖顯示支出、儲蓄和結餘。餘額為負表示預計用款超過收入。", category: "類別",
  },
  inventory: {
    journal: "亞麻封面筆記本", planner: "週計畫本", cards: "卡片組", markers: "麥克筆組", mat: "桌墊", case: "鉛筆盒", tabs: "索引標籤",
    ruler: "黃銅尺", ink: "鋼筆墨水", tape: "紙膠帶",
  },
  stock: {
    onHand: "現有庫存", value: "庫存價值", received: "入庫量", shipped: "出貨量", title: "倉庫概況", movement: "各商品入庫與出貨數量",
    quantityFormula: "期末庫存 = 期初庫存 + 入庫量 − 出貨量", valueFormula: "庫存價值 = 期末庫存 × 單位成本", product: "商品",
    opening: "期初庫存", cost: "單位成本", sellThrough: "售出率",
  },
  reorder: {
    quantity: "訂購量", days: "可用天數", reorder: "待補貨", title: "補貨追蹤清單", extra: "額外備貨天數", needed: "所需補貨量",
    empty: "缺貨", orderUsd: "訂購金額　/　USD", hint: "目標庫存 = 每日需求量 ×（交貨天數 + 額外備貨天數）。留白表示未知，0 表示無庫存或無需求。",
    product: "商品", onHand: "現有庫存", daily: "每日需求量", lead: "交貨天數", cost: "單位成本", value: "訂購金額",
  },
  buildcost: {
    estimate: "預估成本", actual: "實際成本", remaining: "剩餘預算", used: "使用率", title: "裝修成本控管", phase: "第 1 階段　/　USD",
    byTrade: "各工種預估與實際成本", byType: "各類實際成本", materials: "材料", labor: "人工", equipment: "設備",
    overBudget: "超出預估的工種數", trade: "工種", setup: "工地準備", flooring: "地板工程", partitions: "隔間", electrical: "電氣工程",
    plumbing: "管線工程", joinery: "木作", painting: "油漆", lighting: "照明", finishing: "收尾",
  },
  timeline: {
    tab: "第 1 至 12 週", owner: "負責人", progress: "進度", title: "上線時程表", hint: "輸入起始週與持續週數，時間軸就會隨計畫更新。",
    discovery: "前期調查", scope: "界定範圍", userFlows: "使用者流程", prototype: "製作原型", study: "易用性研究", design: "視覺設計",
    ui: "介面", services: "服務", integration: "整合測試", pilot: "試行", rollout: "全面上線", review: "檢討",
    define: "01    /    定義", build: "02    /    開發", release: "03    /    發布", task: "工作", start: "起始週",
    weeks: "週數", completed: "已完成工作數", average: "平均進度",
  },
  shifts: {
    tab: "7 天", rest: "休假", early: "早班", midday: "中班", late: "晚班", title: "團隊排班表", week: "當週開始日", codes: "班別代碼",
    hint: "在下方可編輯的班表填入上方代碼。每班以 8 小時計算。", member: "團隊成員", hours: "工時", roster: "在這裡編輯班別　/　0 休假　1 早班　2 中班　3 晚班",
  },
  matrix: {
    now: "立即處理", schedule: "排定時間", delegate: "委派", reconsider: "重新評估", title: "工作優先順序",
    hint: "重要與緊急兩欄中，1 表示是，0 表示否。", task: "工作", important: "重要", urgent: "緊急", key: "排序鍵", payment: "修正付款流程",
    summer: "準備夏季簡報", meeting: "預訂會議室", themes: "測試新配色主題", quote: "確認供應商報價", mentoring: "規劃輔導課程",
    guests: "更新賓客名單", plants: "重新擺放辦公室植栽", launch: "核准上線文案", goals: "檢視季度目標", badges: "檢查活動名牌",
    survey: "規劃下次調查", summary: "各象限顯示前 7 項符合條件的工作，總數包含清單中所有符合條件的工作。",
  },
  editorial: {
    title: "編輯行事曆", byChannel: "各管道發文數", blog: "部落格", social: "社群媒體", video: "影片", email: "電子郵件",
    scheduled: "已排程", hint: "在 G2 設定月份。日期下方的數字是排定發布的篇數。請使用右側的管道名稱。", day: "日期", channel: "管道", story: "主題",
    owner: "負責人", format: "格式", stage: "階段", studio: "工作室的一週", tour: "60 秒逛工作室", materials: "如何選用在地材料",
    team: "團隊來信", sketch: "從草圖到上架", reuse: "包裝盒再利用的三種方式", makers: "認識創作者", collection: "新系列導覽", article: "文章",
    gallery: "相簿", clip: "短片", letter: "信件", published: "已發布", review: "審核中", draft: "草稿",
  },
  meetings: {
    tab: "兩週", booked: "會議時間", available: "可用時間", meetings: "會議數", title: "行程負荷", current: "本週", next: "下週",
    schedule: "每日安排（小時）", daily: "每日會議數", day: "日期", hours: "工作時數", away: "不在崗位", focus: "專注時間", rate: "會議占比",
    hint: "可用時間不含休假、會議與專注時段。珊瑚色表示當天行程超過工作時數。",
  },
  pulse: {
    tab: "14 天", energy: "活力", mood: "心情", sleep: "睡眠（小時）", title: "每日狀態紀錄", hint: "請為活力與心情打 1 到 5 分",
    averageEnergy: "平均活力分數", averageMood: "平均心情分數", averageSleep: "平均睡眠時數", summary: "兩週概覽",
    scores: "各心情分數對應的天數", day: "日期", moment: "值得記住的時刻", walk: "上班前沿著河邊散步。", draft: "午餐前寫完初稿。",
    dinner: "和朋友共進晚餐。", reading: "放下手機讀了一小時的書。",
  },
} satisfies SheetTexts;
