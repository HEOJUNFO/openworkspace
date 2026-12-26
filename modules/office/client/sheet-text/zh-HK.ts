import type { SheetTexts } from "../sheet-texts.ts";

export default {
  target: {
    target: "目標", actual: "實際", attainment: "達標率", variance: "差額", north: "北區", central: "中區", south: "南區",
    title: "銷售表現", monthly: "01    /    每月銷售額與目標比較", regions: "02    /    各區銷售佔比", hint: "請在下方填寫目標和各區銷售額。",
    month: "月份",
  },
  cashflow: {
    settled: "已結算", forecast: "預測", opening: "期初結餘", closing: "期末結餘", title: "現金流量表　/　2026 年",
    projection: "USD　·　6 個月預測", june: "6 月底結餘", december: "12 月底預測結餘", lowest: "預測最低結餘", monthEnd: "月底可用現金",
    hint: "在下方修改收支，7 月至 12 月採用估算數字。請在 I15 填寫期初結餘。", month: "月份", receipts: "收款", payroll: "薪金",
    operating: "營運開支", net: "淨現金流", basis: "數據類別",
  },
  year: {
    income: "收入", expenses: "開支", savings: "儲蓄", rate: "儲蓄率", title: "全年家庭收支簿", monthly: "每月收支",
    breakdown: "開支分佈", housing: "住屋", essentials: "日用品", leisure: "消閒", month: "月份", category: "類別",
  },
  profit: {
    tab: "損益", revenue: "營業額", profit: "利潤", margin: "利潤率", costs: "總成本", title: "工作室營運預算", monthly: "每月利潤",
    peak: "最高單月利潤", year: "全年", payroll: "薪金", month: "月份", rent: "租金", supplies: "用品",
  },
  ads: {
    budget: "預算", spend: "開支", orders: "訂單數", revenue: "營業額", title: "廣告成效", quarter: "第三季　/　USD",
    roas: "廣告開支回報率", costs: "01    /    預算與開支", byChannel: "02    /    各渠道訂單數", channel: "渠道", clicks: "點擊次數",
    perOrder: "每張訂單成本", search: "搜尋", social: "社交媒體", display: "展示廣告", video: "影片", creators: "內容創作者",
    email: "電郵", referrals: "轉介", events: "活動",
  },
  funnel: {
    visits: "瀏覽次數", cart: "加入購物車", checkout: "結賬", orders: "訂單數", rate: "轉化率", revenue: "營業額", title: "網店轉化表現",
    period: "14 天　/　USD", dailyRevenue: "每日營業額", dailyRate: "每日轉化率", basket: "平均訂單金額",
    calculation: "轉化率 = 訂單數 ÷ 瀏覽次數", day: "天數",
  },
  aging: {
    balance: "未收結餘", overdue: "逾期金額", title: "應收賬款　/　USD", asOf: "截至", overThirty: "逾期超過 30 天",
    overNinety: "逾期超過 90 天", byClient: "各客戶未收款項", byAge: "按賬齡劃分的結餘", client: "客戶", invoice: "發票編號",
    billed: "發票金額", paid: "已收款項", due: "到期日", daysLate: "逾期天數", collected: "收款率", age: "賬齡（天）", current: "未逾期",
  },
  hiring: {
    tab: "第三季", applications: "申請人數", screened: "通過篩選", interviewed: "已面試", offers: "獲聘人數", accepted: "接受聘用",
    offerRate: "獲聘率", acceptance: "接受率", title: "招聘進度", quarter: "2026 年第三季", candidates: "各階段申請人數",
    hires: "各渠道入職人數", channel: "招聘渠道", referrals: "內部推薦", careers: "招聘專頁", campus: "校園招聘", agencies: "招聘顧問",
    boards: "招聘網站", social: "社交媒體", events: "招聘活動",
  },
  event: {
    budget: "預算", actual: "實際開支", remaining: "預算餘額", title: "秋季市集　/　活動預算", hint: "USD　·　修改數量和單價",
    breakdown: "開支分佈", comparison: "預算與實際開支", attendance: "預計出席人數", perGuest: "實際人均成本", category: "類別",
    units: "數量", price: "單價", share: "佔比", used: "使用率", venue: "場地", catering: "餐飲", lighting: "燈光",
    signage: "指示牌", security: "保安", print: "印刷", transport: "運輸",
  },
  reconcile: {
    planned: "預計付款", paid: "實際付款", variance: "差額", title: "每月對賬", unmatched: "不符項目", plan: "01    /    預計付款",
    payments: "02    /    實際付款", category: "類別", planShare: "預計佔比", actualShare: "實際佔比", reference: "憑證編號",
    check: "核對", rent: "租金", software: "軟件", transport: "交通", supplies: "用品", travel: "公幹", insurance: "保險",
    legend: "✓ 金額相符　　≠ 請對照收據核實付款金額",
  },
  wallet: {
    income: "收入", expenses: "開支", savings: "儲蓄", title: "我的消費去向", remaining: "未分配金額", breakdown: "每月分配",
    goals: "儲蓄目標", emergency: "應急儲備", travel: "旅遊", education: "教育", progressHeader: "用途　/　已存　/　目標　/　進度",
    amount: "金額", saved: "已存", target: "目標", progress: "進度", salary: "薪金", contract: "合約收入", interest: "利息",
    housing: "住屋", food: "膳食", transport: "交通", utilities: "水電煤", insurance: "保險", leisure: "消閒", fitness: "健身",
    hint: "圓環圖顯示開支、儲蓄和結餘。結餘為負數表示預計支出超出收入。", category: "類別",
  },
  inventory: {
    journal: "麻布封面記事簿", planner: "每週計劃簿", cards: "卡片套裝", markers: "顏色筆套裝", mat: "書枱墊", case: "筆袋", tabs: "索引標籤",
    ruler: "黃銅尺", ink: "墨水筆墨水", tape: "紙膠帶",
  },
  stock: {
    onHand: "現有存貨", value: "存貨價值", received: "收貨量", shipped: "出貨量", title: "貨倉概覽", movement: "各產品收貨及出貨數量",
    quantityFormula: "期末存貨 = 期初存貨 + 收貨量 − 出貨量", valueFormula: "存貨價值 = 期末存貨 × 單位成本", product: "產品",
    opening: "期初存貨", cost: "單位成本", sellThrough: "售出率",
  },
  reorder: {
    quantity: "訂貨量", days: "剩餘日數", reorder: "需補貨", title: "補貨監察表", extra: "額外備貨日數", needed: "所需補貨量",
    empty: "缺貨", orderUsd: "訂貨金額　/　USD", hint: "目標存貨 = 每日需求量 ×（交貨日數 + 額外備貨日數）。留空代表未知，0 代表沒有存貨或需求。",
    product: "產品", onHand: "現有存貨", daily: "每日需求量", lead: "交貨日數", cost: "單位成本", value: "訂貨金額",
  },
  buildcost: {
    estimate: "估算成本", actual: "實際成本", remaining: "餘額", used: "使用率", title: "裝修成本管理", phase: "第一階段　/　USD",
    byTrade: "各工種估算及實際成本", byType: "各類實際成本", materials: "物料", labor: "人工", equipment: "設備",
    overBudget: "超出估算的工種數", trade: "工種", setup: "場地準備", flooring: "地板工程", partitions: "間隔工程",
    electrical: "電力工程", plumbing: "水喉工程", joinery: "木工", painting: "油漆", lighting: "照明", finishing: "執修",
  },
  timeline: {
    tab: "第 1 至 12 週", owner: "負責人", progress: "進度", title: "推出時間表", hint: "輸入開始週及所需週數，時間軸會隨計劃更新。",
    discovery: "前期研究", scope: "界定範圍", userFlows: "用戶流程", prototype: "原型設計", study: "可用性研究", design: "視覺設計",
    ui: "介面", services: "服務", integration: "整合測試", pilot: "試行", rollout: "全面推出", review: "檢討",
    define: "01    /    定義", build: "02    /    開發", release: "03    /    發佈", task: "工作", start: "開始週",
    weeks: "週數", completed: "已完成工作數", average: "平均進度",
  },
  shifts: {
    tab: "7 日", rest: "休息", early: "早更", midday: "中更", late: "夜更", title: "團隊更表", week: "本週開始日期", codes: "更次代碼",
    hint: "請在下方的更表填寫以上代碼。每更按 8 小時計算。", member: "團隊成員", hours: "工時", roster: "在此修改更次　/　0 休息　1 早更　2 中更　3 夜更",
  },
  matrix: {
    now: "即時處理", schedule: "安排時間", delegate: "委派", reconsider: "重新考慮", title: "工作優先次序",
    hint: "重要與緊急兩欄中，1 表示是，0 表示否。", task: "工作", important: "重要", urgent: "緊急", key: "排序鍵", payment: "修正付款流程",
    summer: "準備夏季簡報", meeting: "預訂會議室", themes: "測試新配色主題", quote: "確認供應商報價", mentoring: "安排指導環節",
    guests: "更新嘉賓名單", plants: "重新擺放辦公室盆栽", launch: "批核發佈文案", goals: "檢討季度目標", badges: "檢查活動名牌",
    survey: "籌劃下次調查", summary: "各象限顯示前 7 項符合條件的工作，總數包含清單中所有符合條件的工作。",
  },
  editorial: {
    title: "編輯日曆", byChannel: "各渠道發帖數", blog: "網誌", social: "社交媒體", video: "影片", email: "電郵", scheduled: "已排期",
    hint: "在 G2 設定月份。日期下方的數字代表已安排發佈的內容數目。請使用右方的渠道名稱。", day: "日期", channel: "渠道", story: "主題", owner: "負責人",
    format: "格式", stage: "階段", studio: "工作室的一星期", tour: "60 秒遊工作室", materials: "選用本地物料", team: "團隊來信",
    sketch: "從草圖到上架", reuse: "重用包裝盒的三個方法", makers: "認識創作者", collection: "新系列指南", article: "文章", gallery: "相簿",
    clip: "短片", letter: "信件", published: "已發佈", review: "審批中", draft: "草稿",
  },
  meetings: {
    tab: "兩星期", booked: "會議時間", available: "可用時間", meetings: "會議數目", title: "日程負荷", current: "本星期", next: "下星期",
    schedule: "每日安排（小時）", daily: "每日會議數目", day: "日期", hours: "工作時數", away: "離開時間", focus: "專注時間", rate: "會議佔比",
    hint: "可用時間不包括休假、會議及專注時段。珊瑚色表示當天的安排超出工作時數。",
  },
  pulse: {
    tab: "14 日", energy: "精神", mood: "心情", sleep: "睡眠（小時）", title: "每日狀態記錄", hint: "請為精神和心情評 1 至 5 分",
    averageEnergy: "平均精神評分", averageMood: "平均心情評分", averageSleep: "平均睡眠時數", summary: "兩星期概覽",
    scores: "各心情評分的日數", day: "日期", moment: "值得記住的時刻", walk: "上班前沿河散步。", draft: "午飯前完成了初稿。", dinner: "和朋友共進晚餐。",
    reading: "放下手機看了一小時書。",
  },
} satisfies SheetTexts;
