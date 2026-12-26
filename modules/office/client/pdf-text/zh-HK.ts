import type { PdfTexts } from "../pdf-texts.ts";

export default {
  uplands: {
    series: "UPLANDS / 年報", title: "再登高峰", subtitle: "北部山區攜手耕耘的一年", notes: "實地紀錄", outcomes: "首季成果",
    paths: "重新開放的遠足徑", shrubs: "種植的原生灌木株數", budget: "8萬美元如何運用？", trails: "65% 遠足徑工程", habitat: "25% 生境",
    support: "10% 後勤",
  },
  bluewater: {
    series: "TIDAL / 田野報告", title: ["潮汐", "之下"], subtitle: "一季珊瑚礁調查", season: "五月至九月", metrics: "數字看珊瑚礁",
    sites: "調查點", surveys: "夏季風暴過後，四支義工隊重訪已標記的相同區段。", coral: "活珊瑚覆蓋率", growth: "樣區覆蓋率從64%上升，避風處增幅最大。",
    photos: "已存檔相片", tagging: "每張相片註記地點和深度，方便其他團隊覆核。", next: "下次訪查", plan: "五月，團隊將在退潮時比對影像，確認新生珊瑚是否平安過冬。",
  },
  hirebrief: {
    series: "人力資源 / 產品設計", quarter: "四月至六月", title: "招聘報告", open: "招聘空缺", days: "24天", time: "發出聘書耗時",
    acceptance: "接受率", funnel: "招聘流程轉換率", counts: "人數 / 佔比", applied: "申請", screened: "通過篩選", interviews: "面試",
    offered: "收到聘書", hired: "入職", action: "七月行動", plan: "每四次面試僅發出一份聘書。安排小組面試前先查閱作品集。再面試20人後檢討獲聘比率。",
  },
  quarterly: {
    series: "CLEARWIND / 財務", quarter: "第三季度", title: "業績報告", period: "季度截至9月30日", margin: "營業溢利率維持在30%",
    results: "服務續約帶來6萬美元新增收入。四個新風場啟用，技術人員工時增加。", units: "千美元", previous: "第二季度", change: "變動", revenue: "收入",
    field: "現場服務", overhead: "管理費用", profit: "營業溢利", outlook: "第四季度展望", plan: "兩份合約待續約。批准周末加班前先安排冬季檢查。",
  },
  milestones: {
    series: "工作室發展歷程 / 2016–2026", title: "十年童趣", first: "初次印刷", print: "兩位插畫家在共用廚房印了50本馬戲團故事書。",
    studio: "我們的工作室", evenings: "新印刷工作室每月舉辦繪畫之夜。", tour: "巡展之旅", schools: "巡展將故事帶到六個城鎮的18所學校。", future: "新篇章",
    readers: "小讀者參與編輯第十本書並挑選封面。",
  },
  designweek: {
    dates: "10月5日、6日", title: "設計節", program: "講座、工作室與裝置", weekend: "周末節目表", opening: "開放時間 09:00–19:00 / 免費入場",
    saturday: "星期六 / 05", sunday: "星期日 / 06", type: "動態字體", print: "印出一條街區", light: "用光築造", critiques: "公開評賞",
    remarks: "開幕致辭", public: "公共空間設計", materials: "新材料實驗室", archive: "檔案之後", stage: "A舞台", gallery: "主展廳",
    studio: "2號工作室", courtyard: "庭院", workshops: "每節工作坊設24個名額，每朝可到接待處選取時段。",
  },
  identity: {
    title: "視覺識別", subtitle: "標誌、配色與字體系統", edition: "工作室手冊 / 第01版", essentials: "基本指引", space: "01 留白",
    margin: "四周保留正方形邊長一半的空白。超過24像素時使用完整標誌，保持句點可見。", color: "02 色彩", type: "03 字款",
    fonts: "標題用 Arial Bold，說明用 Arial Regular。標題與圖說靠左對齊。",
  },
  facilitate: {
    series: "帶領者手冊 / 45分鐘", title: ["讓想法", "成真"], subtitle: "快速原型製作工作坊", teams: "三人一組 / 紙、膠紙和一支筆",
    test: "驗證一項假設", prototype: "選擇熟悉的任務，做出不需說明就能讓伙伴試用的最簡印刷本原型。", sketch: "01 草圖 / 15分鐘", observe: "02 觀察 / 30分鐘",
    watch: "將原型交給另一組兩人，記錄首次停頓和下一步嘗試。", draw: "畫出任務起點和用戶知道任務完成的時刻。", close: "共同總結 / 圈出下次測試前要改善的一點。",
  },
  summer: {
    series: "開放學校 / 2027", title: ["暑假", "工作室"], subtitle: "短期課程指南", month: "七月", choose: "選擇工作室",
    hours: "每個課程由星期一至五上午10時至下午4時上課，學費已包括材料費。", paperDate: "7月5日", paper: "紙上造型", print: "用紙質遮罩和雙色油墨製作一小批版畫。",
    lightDate: "7月12日", light: "觀察光線", portraits: "用單燈拍五張人像，編輯一張接觸印樣。", bookDate: "7月19日", books: "手工書",
    bind: "摺紙、縫線，裝訂一本有印花書衣的筆記本。", deadline: "5月28日前報名", apply: "將第一和第二志願寄到 school@example.com。每個課程限12人，學費180美元。",
  },
  seasons: {
    series: "年度計劃 / 零售", title: "分店的一年", winter: "第一季度", winterMonths: "1月至3月", listen: "傾聽",
    interview: "訪談24位顧客", returns: "整理退貨流程", wait: "檢查等待時間", spring: "第二季度", springMonths: "4月至6月", try: "試驗",
    layouts: "測試兩種佈局", pickup: "試行到店取貨", train: "培訓現場主管", summer: "第三季度", summerMonths: "7月至9月", expand: "擴展",
    stores: "增設三間分店", labels: "核對貨架標價牌", reorder: "設定補貨點", autumn: "第四季度", autumnMonths: "10月至12月", review: "回顧",
    sales: "比較銷售額", survey: "調查團隊意見", targets: "制訂下階段目標",
  },
  archive: {
    title: "雕刻", subtitle: "木與記憶展", bird: "聆聽的鳥", gallery: "焦點展品 / 04展館", dates: "5月12日至8月20日",
    study: "01 / 藏品研究", grain: "讀懂木紋", caption: "聆聽的鳥 / 梨木雕刻、油與蠟",
    description: "鳥喙、身體和腳由一整塊梨木雕成。找找從眼睛斜向尾部的木紋。作者讓它在一道道刻痕間顯露。", again: "再細看一次",
    observe: "走到展櫃左側。斜光將每道螺旋刻紋變成一幅影畫。鳥的輪廓在哪裡結束，圖案又從哪裡開始？",
  },
  postmark: {
    series: "PORT / 第01期", title: "漫步遊城", hours: "24小時", route: "從市場到港口", day: "悠長的星期六",
    market: "買個熱麵包卷和新鮮生果，從西門前往花攤。", arcade: "沿露台下的瓷磚小徑走，抬頭看彩繪天花。", lane: "在舊倉庫吃午餐，再參觀樓上的印刷工作室。", river: "河畔",
    bank: "沿寧靜的河岸經過渡口，拾級而上前往玫瑰園。", lights: "港口燈火", sunset: "看夕陽落到音樂廳後方。搭4號巴士回市場。",
    distance: "4.2公里 / 起終點均為 Market Hall",
  },
  orchard: {
    venue: "圍牆花園", title: "仲夏晚宴", hours: "星期四至星期日 / 晚上6點起", menu: "花園餐牌", soup: "豌豆湯", mint: "薄荷、檸檬油與烤黑麥麵包",
    tomatoes: "傳統品種番茄", basil: "搭手撕羅勒與新鮮芝士", squash: "烤南瓜", sage: "鼠尾草牛油與煙燻杏仁", trout: "炭燒鱒魚",
    fennel: "茴香、新薯仔與酸模", tart: "杏脯撻", cream: "迷迭香鮮忌廉與蜂蜜", soda: "檸檬馬鞭草梳打水", citrus: "柑橘皮與梳打水",
    allergies: "如有食物過敏，請在落單時告知侍應。",
  },
  farmfold: {
    share: "認購農場收成", pickup: "六月至十月，每星期六領取一箱蔬菜。認購數量能協助我們規劃春播量。", visit: "來訪指南", barn: "穀倉",
    address: "26 Willow Lane, East Vale。沿小路經過池塘，尋找黃色大門。", hours: "開放時間", open: "星期六上午9時至下午2時，請自備購物袋。",
    farm: "農場", subtitle: "田間一季", spring: "春季", sow: "播種", seed: "豌豆和白蘿蔔先在棚內育苗。土壤回暖後，在行間種生菜。", swap: "參加種子交換會",
    swapDate: "4月12日 / 10點", summer: "夏季", pick: "採摘", harvest: "首批番茄七月成熟。我們趁清晨涼爽採摘，在陰涼處裝箱。", tour: "參觀溫室",
    tourDate: "7月19日 / 9點", autumn: "秋季", save: "儲藏", store: "南瓜存入穀倉，豆子留種，空地種上冬黑麥。", packet: "製作種子袋",
    packetDate: "10月11日 / 正午",
  },
  imprint: {
    issue: "第08期", title: "陰影的形狀", visit: "走訪工作室 / MIRA LIN", subtitle: "柔和的線條",
    brim: "窗邊，Mira 轉動帽簷，直到影子碰到衣領。再縫一針，布料就能自己定型。", fabric: "第二套造型中，她用疏織布料換下硬帆布。輪廓不變，光卻透了進來。",
    credits: "攝影 Rae Kim / 造型 Lila Moore",
  },
  specimen: {
    series: "NORTH / 產品簡介", title: "Arc 座枱燈", subtitle: "一小片光",
    description: "低矮的燈罩讓光線聚在書本或床頭櫃旁。扁平底座可滑入一疊紙下方，開關觸手可及。", finish: "飾面", red: "氧化紅", height: "高度",
    diameter: "直徑", cable: "電線", orders: "訂購 studio@example.com",
  },
  ratecard: {
    kit: "媒體價目表", subtitle: "關於美食、製作者與相聚地點的故事。", audience: "讀者與廣告", season: "春季 / 夏季", partnership: "攜手合作",
    readers: "每星期五，18,400位讀者會收到一份食譜、一篇短訪談和一份街區指南。", newsletter: "電子通訊", placement: "一則60字廣告、一張產品照和一個直接連結。",
    visit: "工作室探訪", interview: "一篇精編訪談、五張原創相片和兩則社交媒體帖文。", sponsor: "季度伙伴", offer: "八周內刊登四期電子通訊廣告並探訪一次工作室。",
    booking: "預訂 / media@example.com", rates: "價格以美元計算，請於刊登前三星期預訂廣告位。",
  },
  furnish: {
    series: "STILL / 居家", collection: "系列03", title: "恬靜家居", subtitle: "赭石、橡木與亞麻的柔和造型", selection: "精選傢俬",
    sofa: "雙人沙發", velvet: "赭色天鵝絨", lamp: "座枱燈", red: "氧化紅", samples: "材質樣本", set: "八件套",
    orders: "訂購 / home@example.com / 軟墊傢俬請預留六周。",
  },
  nocturne: {
    venue: "RIVER HALL / 10月18日", subtitle: "水岸音樂與電影", prospectus: "合作建議書", edition: "第04版", join: "參與計劃",
    funding: "為本地短片贊助現場伴奏。去年三場放映接待840位觀眾，支付12位樂手酬勞。", lead: "首席伙伴", score: "委託創作新配樂，與導演同台。含20個保留座位。",
    screen: "放映伙伴", screening: "主持首映並列名片尾。含十個保留座位。", access: "公益伙伴", tickets: "提供50張免費票給音樂系學生。含四個保留座位及節目單署名。",
    deadline: "請於8月12日或之前預訂", contact: "合作 / riverhall@example.com",
  },
  foresee: {
    series: "設計風向 / 第07期", title: "玩味多一點", subtitle: "印刷小試驗", edges: "粗糙邊緣", cut: "保留一道切痕，呈現形狀如何製成。",
    characters: "大角色", mascot: "讓吉祥物佔半張封面，把文字移到封底。", inks: "兩種油墨", overlap: "疊印透明色，發現第三種顏色。",
  },
} satisfies PdfTexts;
