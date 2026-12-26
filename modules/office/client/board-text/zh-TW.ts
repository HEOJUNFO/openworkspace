import type { BoardTexts } from "../board-texts.ts";

export default {
  sailboat: {
    page: "帆船回顧會", title: "帆船回顧", intro: "15 分鐘 / 一起回顧", destination: "我們的目的地", invite: "邀請首批 100 個團隊",
    wind: "風", momentum: "什麼推動我們前進？", demos: "每日示範", reviews: "快速審查", sun: "太陽", highlight: "哪一刻最開心？",
    signup: "首次註冊", thanks: "一封感謝信", anchor: "船錨", obstacle: "什麼拖慢了團隊？", trackers: "兩套追蹤工具",
    briefs: "遲交的需求簡報", rocks: "礁石", risk: "接下來可能遇到什麼難題？", holiday: "假期輪值", imports: "匯入緩慢",
  },
  blackbox: {
    page: "事故重現", title: "黑盒子", incident: "09 / 結帳中斷", prompt: "追查證據，為每項修正指定負責人。", trigger: "起因",
    cache: "縮減快取", changes: "變更記錄", peak: "用尖峰資料測試", signal: "警訊", errors: "錯誤率上升", orders: "涉及 12% 的訂單",
    alert: "達 2% 時發出警示", impact: "影響", retries: "重試訂單", chats: "43 次客服交談", notice: "發布公告", response: "應變",
    undo: "撤回更新", ops: "維運人員值班", rollback: "記錄回復耗時", recovery: "復原", cart: "購物車復原", queue: "清空佇列",
    refunds: "檢查所有退款", followup: "後續行動 / Mila 將於週五主持下次版本回復演練。",
  },
  climb: {
    page: "專案啟動", title: "攀登", intro: "先確定要登上的山頂，再選擇路線。", camp: "基地營", hikers: "訪談十位健行者", july: "7 月 / Rae",
    ridge: "第一道山稜", trail: "測試步道地圖", august: "8 月 / Finn", summit: "山頂", locals: "開放給 500 名當地居民",
    september: "9 月 / Sol", help: "什麼能幫助我們？", obstacles: "什麼可能阻礙我們？", success: "如何確認成效？", partners: "步道合作夥伴",
    permits: "許可延誤", visits: "20 次回訪", trials: "週末試走", signal: "訊號不穩", walks: "5 次合作健行",
  },
  interviews: {
    page: "轉換工具訪談", title: "他們為什麼換工具？", intro: "任務訪談 / 30 分鐘", purpose: "出差時，我想趁還記得細節時和同事分享費用。",
    before: "轉換之前", break: "什麼打破了習慣？", receipts: "收據遺失", busy: "忙碌的月份", totals: "手動加總", deadline: "錯過截止日",
    quotes: "他們的原話", wording: "記下原話。", late: "我總是遲交", guess: "我只能用猜的", scan: "我試著掃描", minute: "只花了一分鐘",
    criteria: "決策標準", outcome: "什麼改變了結果？", setup: "設定快速", offline: "離線模式", log: "共用記錄", trust: "主管信任",
    test: "下次測試 / 觀察兩位出差者如何分攤同一張收據上的費用。",
  },
  festival: {
    page: "音樂節回顧", title: "演出結束後", intro: "戶外音樂節 / 20 分鐘", vote: "用圓點投票", encore: "安可", keep: "保留有效的做法。",
    sunset: "日落時段", vendors: "當地攤商", break: "中場休息", delay: "哪裡讓人覺得慢？", bags: "行李安檢", merch: "排隊買周邊商品",
    cut: "刪減", drop: "刪除一個多餘的步驟。", tickets: "紙本票券", bands: "貴賓手環", next: "下一季", experiment: "做個小實驗。",
    silent: "靜音舞台", kids: "兒童午場",
  },
  radial: {
    page: "上市心智圖", intro: "01 / 推向市場", title: "上市心智圖", prompt: "選擇分支，在每張便利貼上寫一項決定。", app: "旅遊應用程式",
    audience: "受眾", hikers: "週末健行者", residents: "新居民", promise: "承諾", plan: "幾分鐘內規劃", routes: "比較路線",
    channels: "管道", clubs: "戶外社團", news: "城市電子報", milestones: "里程碑", beta: "5 月推出測試版", launch: "6 月上市",
  },
  relay: {
    page: "退貨流程", title: "一次退貨，三個團隊", intro: "追蹤交接流程", customer: "顧客", support: "客服", finance: "財務",
    request: "申請退貨", receipt: "提供收據", check: "核對訂單", confirm: "確認商品", credit: "退款入帳", notice: "傳送通知",
    close: "關閉工單", prompt: "工作坊 / 在每個延誤點加上便利貼。誰負責下一步？",
  },
  fishbone: {
    page: "原因分析", title: "訂單為何延誤？", intro: "原因分析 / 25 分鐘", orders: "延誤訂單", people: "人員", gaps: "週末人力不足",
    starters: "新進人員", process: "流程", batch: "分批放行", review: "額外審查", systems: "系統", scanner: "掃描器緩慢",
    updates: "更新遺失", supplies: "耗材", shortage: "紙箱不足", labels: "缺少標籤", metrics: "指標", cutoff: "截止時間有誤",
    counts: "統計數字過時", site: "場地", dock: "僅一座裝貨平台", aisles: "走道狹窄",
  },
  branching: {
    page: "請求分流", title: "進入哪個佇列？", intro: "客服 / 分流決策樹", request: "新請求", urgent: "緊急？", onCall: "通知值班人員",
    refund: "退款？", billing: "轉交帳務組", queue: "標準佇列", yes: "是", no: "否", rule: "緊急 / 整個團隊無法存取，或線上服務中斷。",
  },
  branches: {
    page: "協作約定", title: "我們如何合作", team: "一個團隊", meetings: "會議", decision: "確認要做的決定", recap: "分享摘要",
    focus: "專注", mornings: "保留上午時段", quiet: "使用靜音時段", feedback: "回饋", ask: "依情境提問", revise: "提出修改建議",
    growth: "成長", pair: "每週五結對", rotate: "輪流帶隊",
  },
  businessmodel: {
    page: "商業模式", title: "商業模式", intro: "試辦 / 社區維修社團", partners: "合作夥伴", shops: "自行車店", libraries: "圖書館",
    activities: "活動", repairs: "每週維修", resources: "資源", tools: "工具借用站", value: "價值", help: "在地互助",
    waste: "減少浪費", relationships: "顧客關係", evenings: "晚間開放", channels: "管道", bulletin: "社區布告欄",
    customers: "顧客", commuters: "通勤族", cyclists: "騎車新手", costs: "成本結構", room: "場地租金", parts: "替換零件",
    insurance: "保險", revenue: "收入來源", annual: "年票", day: "單日票", donations: "捐款",
  },
  quadrant: {
    page: "影響與投入", title: "篩選點子", intro: "依影響和投入移動點子", now: "立即執行", form: "精簡表單", search: "快速搜尋",
    filters: "儲存篩選條件", plan: "納入計畫", billing: "團隊計費", offline: "離線存取", boards: "共用白板", gap: "填補空缺",
    icons: "新圖示", help: "說明連結", preview: "分享預覽", postpone: "暫緩", themes: "主題產生器", editor: "新編輯器",
    video: "視訊聊天", high: "高", low: "低", impact: "影響", lower: "投入較少", higher: "投入較多",
  },
  outcomes: {
    page: "從工作到改變", title: "我們生產了 10,000 把雨傘。", subtitle: "有人因此沒淋濕嗎？", output: "產出", units: "10,000 把",
    count: "統計產量", ledger: "生產紀錄", reach: "觸及", people: "6,200 人", check: "確認領取人", receipts: "領取憑證",
    outcome: "成效", users: "4,100 位使用者", observe: "觀察實際使用情況", survey: "雨天調查", impact: "影響",
    trips: "淋雨的次數減少了嗎？", test: "驗證差異", routes: "比較路線", next: "接著問 / 如果沒有我們，有幾次出門也不會淋濕？",
  },
  usecases: {
    page: "技術評估", title: "選擇試辦項目", prompt: "投入團隊前先評估證據。", opportunity: "機會", time: "節省時間", evidence: "證據",
    risk: "風險", next: "下一步", tickets: "工單分流", ticketTime: "每週 12 小時", labels: "1,200 個標籤", queue: "佇列錯誤",
    pilot: "與營運團隊試辦", replies: "建議回覆", replyTime: "每週 6 小時", examples: "400 個範例", tone: "語氣不當",
    draft: "在草稿中測試", duplicates: "標記重複項目", duplicateTime: "每週 3 小時", baseline: "沒有基準", orders: "遺漏訂單",
    sample: "收集樣本", decision: "決定 / 在一個佇列測試分流，處理 100 張工單後一起檢討錯誤。",
  },
  delivery: {
    page: "畫展開幕", title: "從需求簡報到開幕", duration: "8 週計畫", week: "第 {week} 週", brief: "需求簡報", scope: "議定範圍",
    concept: "概念", layout: "繪製配置草圖", loans: "借展", agreements: "確認協議", fabrication: "製作", displays: "搭建展台",
    promotion: "宣傳", campaign: "啟動宣傳活動", installation: "布展", hang: "懸掛作品", opening: "開幕", launch: "開展",
    shipping: "關卡 01 / 運送前簽署借展協議。", lighting: "關卡 02 / 開幕前檢查照明。",
  },
  journey: {
    page: "新會員旅程", title: "從訪客到常客", intro: "顧客旅程", notice: "注意到", share: "朋友分享了\n課程連結。", fit: "適合我嗎？",
    compare: "比較", browse: "瀏覽教師介紹\n和各級價格。", level: "哪個級別？", book: "預約", pay: "選擇時段\n並付款。", cancel: "能取消嗎？",
    arrive: "抵達", meet: "在門口見到\n接待人員。", time: "我準時嗎？", join: "參與", try: "與夥伴一起\n嘗試新技巧。", skill: "我學會了嗎？",
    return: "再訪", ask: "詢問下一次\n上課時間。", teacher: "還是同一位老師嗎？",
  },
  moodboard: {
    page: "工作室型錄", title: "靜謐空間", intro: "材質 / 研究 01", forest: "森林綠", sage: "鼠尾草綠", ochre: "赭黃", clay: "陶土紅",
    walnut: "胡桃棕",
  },
  wireframes: {
    page: "課程預約", title: "預約課程", intro: "行動版流程 / 依序輕觸五個步驟", discover: "探索", find: "尋找課程", ceramics: "陶藝",
    painting: "繪畫", pottery: "查看陶藝", details: "詳細資料", basics: "陶藝基礎", saturday: "星期六", price: "45 分鐘 / $30",
    dates: "查看日期", reserve: "預約", time: "選擇時間", morning: "上午 10 點", afternoon: "下午 2 點", spot: "保留名額",
    review: "核對", seat: "一個名額", studio: "3 號工作室", total: "合計 $30", confirm: "確認", success: "成功",
    booked: "報名成功！", date: "週六 / 上午 10 點", calendar: "加入行事曆", ok: "好", test: "測試 / 新學員能否自行完成週六上午的課程預約？",
  },
  monsters: {
    page: "怪獸實驗室", title: "怪獸工作坊", intro: "破冰活動 / 6 分鐘", parts: "01 選擇零件", face: "02 拼出一張臉",
    drag: "將圖案拖曳到臉上。", story: "03 講個故事", prompt: "為牠取名，想想牠的專長\n和最愛吃的點心。",
  },
  chapters: {
    page: "故事節拍", title: "故事節拍", intro: "短篇小說 / 重新排列場景", hook: "懸念", voice: "閣樓裡的聲音", lives: "誰住在那裡？",
    call: "召喚", key: "遺失的鑰匙", enter: "進去還是等？", turn: "第一次轉折", door: "門開了", tune: "熟悉的旋律", climb: "情節推進",
    records: "一整面牆的唱片", spins: "一張還在轉", midpoint: "中點", own: "她自己的聲音", future: "未來的日期", cost: "代價",
    floor: "地板塌了", trapped: "無路可走", choice: "選擇", save: "救下一張唱片", player: "還是救下唱機", climax: "高潮",
    sing: "她跟著唱", shift: "房間變了", return: "回歸", sunlight: "陽光重現", empty: "閣樓空了", last: "最後的畫面",
    child: "孩子在哼唱", same: "同一段旋律",
  },
} satisfies BoardTexts;
