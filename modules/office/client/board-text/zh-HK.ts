import type { BoardTexts } from "../board-texts.ts";

export default {
  sailboat: {
    page: "帆船回顧會", title: "帆船回顧", intro: "15 分鐘 / 一同回顧", destination: "我們的目的地", invite: "邀請首批 100 個團隊",
    wind: "順風", momentum: "什麼推動我們前進？", demos: "每日示範", reviews: "快速審查", sun: "太陽", highlight: "哪一刻最開心？",
    signup: "首次註冊", thanks: "一封感謝信", anchor: "船錨", obstacle: "什麼拖慢了團隊？", trackers: "兩套追蹤工具",
    briefs: "遲交的工作簡介", rocks: "暗礁", risk: "接下來可能遇到什麼難題？", holiday: "假期當值安排", imports: "匯入緩慢",
  },
  blackbox: {
    page: "事故重組", title: "黑盒", incident: "09 / 結賬中斷", prompt: "追查證據，為每項修正指定負責人。", trigger: "起因",
    cache: "縮減快取容量", changes: "變更記錄", peak: "用尖峰資料測試", signal: "警號", errors: "錯誤率上升", orders: "涉及 12% 的訂單",
    alert: "達 2% 時發出警示", impact: "影響", retries: "重試訂單", chats: "43 次客服對話", notice: "發佈公告", response: "應對",
    undo: "撤回更新", ops: "維運人員當值", rollback: "量度還原時間", recovery: "復原", cart: "購物車復原", queue: "清空隊列",
    refunds: "檢查所有退款", followup: "跟進 / Mila 將於星期五主持下一次版本還原演習。",
  },
  climb: {
    page: "項目啟動會", title: "攀登", intro: "先確定要登上的山頂，再選擇路線。", camp: "大本營", hikers: "訪問十位遠足人士",
    july: "7 月 / Rae", ridge: "首道山脊", trail: "測試山徑地圖", august: "8 月 / Finn", summit: "山頂",
    locals: "開放給 500 名當地居民", september: "9 月 / Sol", help: "什麼能幫助我們？", obstacles: "什麼可能阻礙我們？",
    success: "如何確認成效？", partners: "山徑合作夥伴", permits: "許可證延誤", visits: "20 次回訪", trials: "週末試行",
    signal: "訊號不穩", walks: "5 次合作遠足",
  },
  interviews: {
    page: "轉用工具訪問", title: "他們為什麼換工具？", intro: "任務訪問 / 30 分鐘", purpose: "公幹時，我想趁還記得詳情，與同事分享開支。",
    before: "轉用前", break: "什麼打破了習慣？", receipts: "收據遺失", busy: "忙碌的月份", totals: "人手計算總額", deadline: "錯過截止日",
    quotes: "他們的原話", wording: "記下他們的原話。", late: "我總是遲交", guess: "我只能用猜的", scan: "我試著掃描", minute: "只花了一分鐘",
    criteria: "決策標準", outcome: "什麼改變了結果？", setup: "設定快捷", offline: "離線模式", log: "共享記錄", trust: "上司信任",
    test: "下次測試 / 觀察兩名公幹人士如何分攤同一張收據上的開支。",
  },
  festival: {
    page: "音樂節回顧", title: "表演完結後", intro: "戶外音樂節 / 20 分鐘", vote: "用圓點投票", encore: "加演", keep: "保留有效的做法。",
    sunset: "日落時段", vendors: "本地攤檔", break: "中場休息", delay: "哪裡讓人覺得慢？", bags: "行李安檢", merch: "排隊購買紀念品",
    cut: "刪減", drop: "刪除一個多餘的步驟。", tickets: "實體門票", bands: "貴賓手帶", next: "下一季", experiment: "做個小實驗。",
    silent: "靜音舞台", kids: "兒童日場",
  },
  radial: {
    page: "推出計劃圖", intro: "01 / 推向市場", title: "推出計劃圖", prompt: "選擇分支，在每張便箋上寫一項決定。", app: "旅遊應用程式",
    audience: "目標對象", hikers: "週末遠足人士", residents: "新居民", promise: "承諾", plan: "幾分鐘內規劃", routes: "比較路線",
    channels: "渠道", clubs: "戶外活動會所", news: "城市通訊", milestones: "里程碑", beta: "5 月推出測試版", launch: "6 月正式推出",
  },
  relay: {
    page: "退貨流程", title: "一次退貨，三個團隊", intro: "追蹤交接流程", customer: "顧客", support: "客戶服務部", finance: "財務部",
    request: "申請退貨", receipt: "提供收據", check: "核對訂單", confirm: "確認商品", credit: "退款入帳", notice: "發送通知",
    close: "關閉工作單", prompt: "工作坊 / 在每個延誤點加上便箋。誰負責下一步？",
  },
  fishbone: {
    page: "原因分析", title: "訂單為何延誤？", intro: "原因分析 / 25 分鐘", orders: "延誤訂單", people: "人手", gaps: "週末人力不足",
    starters: "新入職員工", process: "流程", batch: "分批放行", review: "額外審查", systems: "系統", scanner: "掃描器緩慢",
    updates: "更新遺失", supplies: "耗材", shortage: "紙箱不足", labels: "欠缺標籤", metrics: "指標", cutoff: "截單時間有誤",
    counts: "統計數字過時", site: "場地", dock: "只有一個上落貨區", aisles: "通道狹窄",
  },
  branching: {
    page: "服務要求分流", title: "進入哪個隊列？", intro: "客戶服務 / 分流決策樹", request: "新要求", urgent: "緊急？", onCall: "通知當值人員",
    refund: "退款？", billing: "轉交賬務組", queue: "標準隊列", yes: "是", no: "否", rule: "緊急 / 整個團隊無法存取，或服務正在中斷。",
  },
  branches: {
    page: "工作約定", title: "我們如何合作", team: "一個團隊", meetings: "會議", decision: "確認要做的決定", recap: "分享摘要",
    focus: "專注", mornings: "保留上午時段", quiet: "使用勿擾時段", feedback: "意見", ask: "依情境提問", revise: "建議修改方案",
    growth: "成長", pair: "逢星期五拍檔工作", rotate: "輪流帶領",
  },
  businessmodel: {
    page: "商業模式", title: "商業模式", intro: "試行 / 社區維修會", partners: "合作夥伴", shops: "單車店", libraries: "圖書館",
    activities: "活動", repairs: "每星期維修", resources: "資源", tools: "工具借用站", value: "價值", help: "社區互助",
    waste: "減少浪費", relationships: "顧客關係", evenings: "晚間開放", channels: "渠道", bulletin: "社區通告",
    customers: "顧客", commuters: "上班族", cyclists: "單車新手", costs: "成本結構", room: "場地租金", parts: "替換零件",
    insurance: "保險", revenue: "收入來源", annual: "年票", day: "即日票", donations: "捐款",
  },
  quadrant: {
    page: "影響與投入", title: "篩選構思", intro: "按影響和投入移動構思", now: "立即執行", form: "精簡表單", search: "快速搜尋",
    filters: "儲存篩選條件", plan: "納入計劃", billing: "團隊計費", offline: "離線存取", boards: "共享白板", gap: "填補空缺",
    icons: "新圖示", help: "說明連結", preview: "分享預覽", postpone: "暫緩", themes: "主題建立工具", editor: "新編輯器",
    video: "視像通話", high: "高", low: "低", impact: "影響", lower: "投入較少", higher: "投入較多",
  },
  outcomes: {
    page: "從工作到改變", title: "我們製造了 10,000 把雨傘。", subtitle: "有人因此沒淋濕嗎？", output: "產出", units: "10,000 把",
    count: "統計產量", ledger: "生產紀錄", reach: "覆蓋人數", people: "6,200 人", check: "確認領取人", receipts: "領取憑證",
    outcome: "成效", users: "4,100 名用戶", observe: "觀察實際使用情況", survey: "雨天調查", impact: "影響", trips: "淋雨次數有否減少？",
    test: "驗證差異", routes: "比較路線", next: "再想想 / 如果沒有我們，有多少次外出也不會淋濕？",
  },
  usecases: {
    page: "技術評估", title: "選擇試行項目", prompt: "投入團隊前先評估證據。", opportunity: "機會", time: "節省時間", evidence: "證據",
    risk: "風險", next: "下一步", tickets: "工作單分流", ticketTime: "每星期 12 小時", labels: "1,200 個標籤", queue: "隊列錯誤",
    pilot: "與營運團隊試行", replies: "建議回覆", replyTime: "每星期 6 小時", examples: "400 個例子", tone: "語氣不當",
    draft: "在草稿中測試", duplicates: "標記重複項目", duplicateTime: "每星期 3 小時", baseline: "沒有基準", orders: "遺漏訂單",
    sample: "收集樣本", decision: "決定 / 在一個隊列測試分流，處理 100 張工作單後一同檢討錯誤。",
  },
  delivery: {
    page: "畫展開幕", title: "由工作簡介到開幕", duration: "8 星期計劃", week: "第 {week} 周", brief: "工作簡介", scope: "議定範圍",
    concept: "概念", layout: "繪製配置草圖", loans: "借展", agreements: "確認協議", fabrication: "製作", displays: "搭建展台",
    promotion: "宣傳", campaign: "啟動宣傳活動", installation: "布展", hang: "掛上展品", opening: "開幕", launch: "開展",
    shipping: "關卡 01 / 付運前簽署借展協議。", lighting: "關卡 02 / 開幕前檢查照明。",
  },
  journey: {
    page: "新會員歷程", title: "從訪客到常客", intro: "顧客歷程", notice: "留意到", share: "朋友分享了\n課程連結。", fit: "適合我嗎？",
    compare: "比較", browse: "瀏覽導師資料\n及各級收費。", level: "哪個級別？", book: "預約", pay: "選擇時段\n並付款。", cancel: "能取消嗎？",
    arrive: "抵達", meet: "在門口與\n接待員見面。", time: "我準時嗎？", join: "參與", try: "與夥伴一起\n嘗試新技巧。", skill: "我學會了嗎？",
    return: "再訪", ask: "詢問下一次\n上課時間。", teacher: "是同一位導師嗎？",
  },
  moodboard: {
    page: "工作室圖冊", title: "靜謐空間", intro: "材質 / 研究 01", forest: "森林綠", sage: "鼠尾草綠", ochre: "赭黃", clay: "陶土紅",
    walnut: "胡桃啡",
  },
  wireframes: {
    page: "課程預約", title: "預約課程", intro: "流動版流程 / 逐一輕觸五個步驟", discover: "探索", find: "搜尋課程", ceramics: "陶藝",
    painting: "繪畫", pottery: "查看陶藝", details: "詳情", basics: "陶藝基礎", saturday: "星期六", price: "45 分鐘 / $30",
    dates: "查看日期", reserve: "預約", time: "選擇時間", morning: "上午 10 時", afternoon: "下午 2 時", spot: "留位",
    review: "核對", seat: "一個名額", studio: "3 號工作室", total: "合計 $30", confirm: "確認", success: "成功",
    booked: "報名成功！", date: "星期六 / 上午 10 時", calendar: "加入日曆", ok: "好", test: "測試 / 新學員能否自行完成星期六上午的課程預約？",
  },
  monsters: {
    page: "怪獸實驗室", title: "怪獸工作坊", intro: "破冰活動 / 6 分鐘", parts: "01 選擇零件", face: "02 拼出一張臉",
    drag: "把圖案拖到臉上。", story: "03 講個故事", prompt: "替牠改名，想想牠的專長\n和最愛吃的小食。",
  },
  chapters: {
    page: "故事節奏", title: "故事節奏", intro: "短篇小說 / 重新排列場景", hook: "懸念", voice: "閣樓內的聲音", lives: "誰住在裏面？",
    call: "召喚", key: "遺失的鑰匙", enter: "進去還是等候？", turn: "第一次轉折", door: "門開了", tune: "熟悉的旋律", climb: "情節推進",
    records: "一整面牆的唱片", spins: "一張還在轉", midpoint: "中點", own: "她自己的聲音", future: "未來的日期", cost: "代價",
    floor: "地板塌了", trapped: "無路可走", choice: "選擇", save: "救下一張唱片", player: "還是救唱盤？", climax: "高潮",
    sing: "她跟著唱", shift: "房間移動了", return: "回歸", sunlight: "陽光重現", empty: "閣樓空了", last: "最後的畫面",
    child: "孩子在哼唱", same: "同一段旋律",
  },
} satisfies BoardTexts;
