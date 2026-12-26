import type { SheetTexts } from "../sheet-texts.ts";

export default {
  target: {
    target: "目標", actual: "実績", attainment: "達成率", variance: "差異", north: "北部", central: "中部", south: "南部",
    title: "売上実績", monthly: "01    /    月別売上と目標の比較", regions: "02    /    地域別売上構成",
    hint: "下の表に目標と地域別売上を入力してください。", month: "月",
  },
  cashflow: {
    settled: "確定", forecast: "予測", opening: "月初残高", closing: "月末残高", title: "資金繰り表　/　2026年",
    projection: "USD　·　6か月分の予測", june: "6月末残高", december: "12月末残高予測", lowest: "予測最低残高", monthEnd: "月末の手元資金",
    hint: "下の表で入金と支出を編集します。7月から12月は見込額を使います。I15 に月初残高を入力してください。", month: "月", receipts: "入金", payroll: "人件費",
    operating: "運営費", net: "純増減", basis: "区分",
  },
  year: {
    income: "収入", expenses: "支出", savings: "貯蓄", rate: "貯蓄率", title: "年間家計簿", monthly: "月別の収支",
    breakdown: "支出の内訳", housing: "住居費", essentials: "生活必需品", leisure: "娯楽費", month: "月", category: "費目",
  },
  profit: {
    tab: "損益", revenue: "売上高", profit: "利益", margin: "利益率", costs: "総費用", title: "スタジオの運営予算", monthly: "月別利益",
    peak: "月間利益の最高額", year: "年間合計", payroll: "人件費", month: "月", rent: "家賃", supplies: "消耗品費",
  },
  ads: {
    budget: "予算", spend: "広告費", orders: "注文数", revenue: "売上高", title: "広告キャンペーン実績", quarter: "第3四半期　/　USD",
    roas: "広告費用対効果", costs: "01    /    予算と広告費", byChannel: "02    /    チャネル別注文数", channel: "チャネル",
    clicks: "クリック数", perOrder: "注文単価", search: "検索", social: "SNS", display: "ディスプレイ広告", video: "動画",
    creators: "クリエイター", email: "メール", referrals: "紹介", events: "イベント",
  },
  funnel: {
    visits: "訪問数", cart: "カート追加", checkout: "購入手続き", orders: "注文数", rate: "購入率", revenue: "売上高",
    title: "ストアの購入率", period: "14日間　/　USD", dailyRevenue: "日別売上高", dailyRate: "日別購入率", basket: "平均注文額",
    calculation: "購入率 ＝ 注文数 ÷ 訪問数", day: "日",
  },
  aging: {
    balance: "未収残高", overdue: "期日超過", title: "売掛金　/　USD", asOf: "基準日", overThirty: "30日超過", overNinety: "90日超過",
    byClient: "顧客別未収額", byAge: "経過日数別残高", client: "顧客", invoice: "請求書番号", billed: "請求額", paid: "入金額",
    due: "支払期日", daysLate: "超過日数", collected: "回収率", age: "経過日数", current: "期日前",
  },
  hiring: {
    tab: "第3四半期", applications: "応募数", screened: "書類通過", interviewed: "面接済み", offers: "内定数", accepted: "内定承諾",
    offerRate: "内定率", acceptance: "承諾率", title: "採用選考の進捗", quarter: "2026年 第3四半期", candidates: "選考段階別の候補者数",
    hires: "経路別採用数", channel: "応募経路", referrals: "社員紹介", careers: "採用サイト", campus: "学内採用", agencies: "人材紹介会社",
    boards: "求人サイト", social: "SNS", events: "イベント",
  },
  event: {
    budget: "予算", actual: "実績", remaining: "残額", title: "秋のマルシェ　/　イベント予算", hint: "USD　·　数量と単価を編集",
    breakdown: "支出の内訳", comparison: "予算と実績", attendance: "来場予定者数", perGuest: "来場者1人あたりの実費", category: "費目",
    units: "数量", price: "単価", share: "構成比", used: "消化率", venue: "会場", catering: "飲食", lighting: "照明",
    signage: "看板", security: "警備", print: "印刷", transport: "運搬",
  },
  reconcile: {
    planned: "予定額", paid: "支払額", variance: "差異", title: "月次照合表", unmatched: "不一致の件数", plan: "01    /    支払予定",
    payments: "02    /    支払実績", category: "費目", planShare: "予定構成比", actualShare: "実績構成比", reference: "伝票番号",
    check: "照合", rent: "家賃", software: "ソフトウェア", transport: "交通費", supplies: "消耗品費", travel: "出張費",
    insurance: "保険料", legend: "✓ 金額が一致　　≠ 支払額を領収書と照合してください",
  },
  wallet: {
    income: "収入", expenses: "支出", savings: "貯蓄", title: "お金の使い道", remaining: "未配分額", breakdown: "月間の内訳",
    goals: "貯蓄目標", emergency: "緊急資金", travel: "旅行", education: "教育費", progressHeader: "目的　/　貯蓄額　/　目標額　/　進捗",
    amount: "金額", saved: "貯蓄額", target: "目標額", progress: "進捗", salary: "給与", contract: "業務委託", interest: "利息",
    housing: "住居費", food: "食費", transport: "交通費", utilities: "水道光熱費", insurance: "保険料", leisure: "娯楽費",
    fitness: "運動費", hint: "ドーナツグラフは支出、貯蓄、残額を示します。残額がマイナスの場合は計画額が収入を超えています。", category: "費目",
  },
  inventory: {
    journal: "麻表紙のノート", planner: "週間手帳", cards: "カードセット", markers: "マーカーセット", mat: "デスクマット", case: "ペンケース",
    tabs: "見出しシール", ruler: "真ちゅう製定規", ink: "万年筆用インク", tape: "紙テープ",
  },
  stock: {
    onHand: "在庫数", value: "在庫評価額", received: "入庫数", shipped: "出庫数", title: "倉庫の在庫状況", movement: "商品別の入出庫数",
    quantityFormula: "期末在庫 ＝ 期首在庫 ＋ 入庫数 − 出庫数", valueFormula: "在庫評価額 ＝ 期末在庫 × 単価", product: "商品",
    opening: "期首在庫", cost: "原価単価", sellThrough: "消化率",
  },
  reorder: {
    quantity: "発注数", days: "残り日数", reorder: "要発注", title: "発注管理表", extra: "予備在庫日数", needed: "追加必要数",
    empty: "在庫切れ", orderUsd: "発注金額　/　USD",
    hint: "目標在庫 ＝ 1日あたりの需要 ×（調達日数 ＋ 予備日数）。不明な場合は空欄、在庫や需要がない場合は 0 と入力します。", product: "商品", onHand: "在庫数",
    daily: "1日の需要", lead: "調達日数", cost: "原価単価", value: "発注金額",
  },
  buildcost: {
    estimate: "見積額", actual: "実績額", remaining: "残額", used: "消化率", title: "内装工事の原価管理", phase: "第1期　/　USD",
    byTrade: "工種別の見積額と実績額", byType: "費目別の実績額", materials: "材料費", labor: "人件費", equipment: "機材費",
    overBudget: "見積超過の工種数", trade: "工種", setup: "仮設工事", flooring: "床工事", partitions: "間仕切り", electrical: "電気工事",
    plumbing: "配管工事", joinery: "木工事", painting: "塗装", lighting: "照明", finishing: "仕上げ",
  },
  timeline: {
    tab: "第1週〜第12週", owner: "担当者", progress: "進捗", title: "リリース計画", hint: "開始週と所要週数を入力すると、工程表に反映されます。",
    discovery: "事前調査", scope: "範囲の決定", userFlows: "ユーザーフロー", prototype: "試作", study: "使いやすさの調査",
    design: "ビジュアル設計", ui: "画面", services: "サービス", integration: "結合テスト", pilot: "試験導入", rollout: "展開",
    review: "振り返り", define: "01    /    定義", build: "02    /    開発", release: "03    /    リリース", task: "タスク",
    start: "開始週", weeks: "週数", completed: "完了したタスク", average: "平均進捗率",
  },
  shifts: {
    tab: "7日間", rest: "休み", early: "早番", midday: "昼番", late: "遅番", title: "チームのシフト表", week: "週の開始日",
    codes: "シフトコード", hint: "下の勤務表に上記のコードを入力します。各シフトは8時間として計算されます。", member: "メンバー", hours: "勤務時間",
    roster: "ここでシフトを編集　/　0 休み　1 早番　2 昼番　3 遅番",
  },
  matrix: {
    now: "今すぐ", schedule: "予定を組む", delegate: "任せる", reconsider: "再検討", title: "タスクの優先順位",
    hint: "重要・緊急の各欄に、該当する場合は1、それ以外は0を入力します。", task: "タスク", important: "重要", urgent: "緊急", key: "キー",
    payment: "決済フローの修正", summer: "夏の企画書を作成", meeting: "会議室の予約", themes: "新しい配色のテスト", quote: "仕入先の見積もりを確認",
    mentoring: "指導の日程を計画", guests: "招待者リストを更新", plants: "オフィスの植物を移動", launch: "公開用の文案を承認", goals: "四半期目標を確認",
    badges: "来場者の名札を確認", survey: "次のアンケートを計画", summary: "各区分には最初の7件が表示されます。件数には該当するすべてのタスクが含まれます。",
  },
  editorial: {
    title: "編集カレンダー", byChannel: "チャネル別投稿数", blog: "ブログ", social: "SNS", video: "動画", email: "メール",
    scheduled: "投稿予定", hint: "G2 で月を設定します。日付の下の数は投稿予定件数です。右のチャネル名を使ってください。", day: "日付", channel: "チャネル",
    story: "記事", owner: "担当者", format: "形式", stage: "段階", studio: "スタジオの一週間", tour: "60秒で巡るスタジオ",
    materials: "地元の素材を選ぶ", team: "チームからの手紙", sketch: "スケッチから店頭まで", reuse: "箱を再利用する3つの方法", makers: "作り手を紹介します",
    collection: "新作コレクションガイド", article: "記事", gallery: "ギャラリー", clip: "短編動画", letter: "手紙", published: "公開済み",
    review: "確認中", draft: "下書き",
  },
  meetings: {
    tab: "2週間", booked: "会議時間", available: "空き時間", meetings: "会議数", title: "予定の混み具合", current: "今週", next: "来週",
    schedule: "日別の予定（時間）", daily: "日別会議数", day: "日付", hours: "勤務時間", away: "不在", focus: "集中時間", rate: "会議の割合",
    hint: "空き時間からは休暇、会議、集中時間を除きます。予定が勤務時間を超える日はコーラル色で示します。",
  },
  pulse: {
    tab: "14日間", energy: "活力", mood: "気分", sleep: "睡眠（時間）", title: "毎日の体調記録", hint: "活力と気分を1〜5で評価してください",
    averageEnergy: "平均活力", averageMood: "平均気分", averageSleep: "平均睡眠時間", summary: "2週間のまとめ", scores: "気分の点数別の日数",
    day: "日付", moment: "心に残ったこと", walk: "出勤前に川沿いを歩いた。", draft: "昼食前に初稿を書き終えた。", dinner: "友人たちと夕食を共にした。",
    reading: "スマホを置いて1時間読書した。",
  },
} satisfies SheetTexts;
