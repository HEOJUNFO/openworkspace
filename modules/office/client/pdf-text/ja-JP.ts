import type { PdfTexts } from "../pdf-texts.ts";

export default {
  uplands: {
    series: "UPLANDS / 年次報告", title: "より高みへ", subtitle: "北の丘で共に働いた一年", notes: "現地ノート", outcomes: "初年度の成果",
    paths: "再開した遊歩道", shrubs: "植えた在来の低木（本）", budget: "8万ドルの使い道", trails: "65% 遊歩道工事", habitat: "25% 生息地",
    support: "10% 支援",
  },
  bluewater: {
    series: "TIDAL / 現地報告", title: ["潮の", "下で"], subtitle: "サンゴ礁調査の季節", season: "5月〜9月", metrics: "数字で見るサンゴ礁",
    sites: "調査地点", surveys: "夏の嵐の後、ボランティア4班が同じ標識区画を再調査しました。", coral: "生きたサンゴの被度",
    growth: "標本全体で64%から上昇。波の穏やかな地点で特に増えました。", photos: "記録写真", tagging: "他の班も調査を再現できるよう各写真に位置と水深を記録します。",
    next: "次回の訪問", plan: "5月に干潮時の画像を比較し、新しいサンゴが冬を越せたか確認します。",
  },
  hirebrief: {
    series: "人事 / 製品デザイン", quarter: "4〜6月", title: "採用報告", open: "募集中の職種", days: "24日", time: "内定までの日数",
    acceptance: "承諾率", funnel: "選考の流れ", counts: "人数 / 割合", applied: "応募", screened: "書類通過", interviews: "面接",
    offered: "内定", hired: "採用", action: "7月の対策", plan: "内定は面接4件に1件。面接設定前に作品を審査し、次の面接20件の後に内定率を再確認します。",
  },
  quarterly: {
    series: "CLEARWIND / 財務", quarter: "第3四半期", title: "業績", period: "9月30日終了の四半期", margin: "営業利益率は30%を維持",
    results: "保守契約の更新で売上が6万ドル増加。風力発電所4か所の稼働で技術者の作業時間が増えました。", units: "千米ドル", previous: "第2四半期", change: "増減",
    revenue: "売上高", field: "現場サービス", overhead: "間接費", profit: "営業利益", outlook: "第4四半期の見通し",
    plan: "2件が契約更新を迎えます。週末の増員を決める前に冬の検査を予約します。",
  },
  milestones: {
    series: "工房の歴史 / 2016–2026", title: "遊びの10年", first: "初版", print: "絵本作家2人が共同キッチンでサーカスの物語を50部印刷。",
    studio: "自分たちの部屋", evenings: "新しい印刷工房で毎月お絵描きの夜を開催。", tour: "旅に出る", schools: "巡回展で6つの町の18校に物語を届ける。",
    future: "次の章", readers: "小さな読者が10冊目の編集と表紙選びに参加。",
  },
  designweek: {
    dates: "10月5・6日", title: "デザイン祭", program: "講演、工房、インスタレーション", weekend: "週末プログラム",
    opening: "開場 09:00–19:00 / 入場無料", saturday: "土曜 / 05", sunday: "日曜 / 06", type: "動く活字", print: "街区を刷る",
    light: "光で建てる", critiques: "公開講評", remarks: "開会挨拶", public: "公共のデザイン", materials: "新素材ラボ",
    archive: "アーカイブの先へ", stage: "ステージA", gallery: "主展示室", studio: "スタジオ2", courtyard: "中庭",
    workshops: "各講座の定員は24人。毎朝受付で時間帯を選んでください。",
  },
  identity: {
    title: "ビジュアルアイデンティティ", subtitle: "マーク、配色、書体の体系", edition: "工房マニュアル / 第1版", essentials: "基本ルール",
    space: "01 余白", margin: "四辺に正方形の半分の幅を空けます。24ピクセルを超えたら完全なマークを使い、ピリオドを見せます。", color: "02 色", type: "03 書体",
    fonts: "見出しは Arial Bold、説明は Arial Regular。左端をそろえて見出しと説明をまとめます。",
  },
  facilitate: {
    series: "進行用キット / 45分", title: ["形に", "しよう"], subtitle: "高速試作ラボ", teams: "3人組 / 紙、テープ、ペン", test: "仮説を1つ試す",
    prototype: "身近な作業を選び、説明なしで相手が試せる最小限の紙模型を作ります。", sketch: "01 スケッチ / 15分", observe: "02 観察 / 30分",
    watch: "別のペアに渡し、最初に戸惑った点と次に試したことを記録します。", draw: "開始点と、完了したと分かる瞬間を描きます。",
    close: "全員でまとめ / 次のテストまでに変える点を1つ丸で囲みます。",
  },
  summer: {
    series: "公開講座 / 2027", title: ["夏の", "工房"], subtitle: "短期講座案内", month: "7月", choose: "工房を選ぶ",
    hours: "各講座は月〜金曜の10時〜16時。受講料に材料費を含みます。", paperDate: "7月5日", paper: "紙の形", print: "紙の型と2色のインクで少部数の版画を作ります。",
    lightDate: "7月12日", light: "光を見る", portraits: "照明1灯で肖像を5枚撮影し、コンタクトシートを編集します。", bookDate: "7月19日",
    books: "手製本", bind: "紙を折って綴じ、印刷したカバー付きのノートに仕上げます。", deadline: "5月28日締切",
    apply: "第1・第2希望を school@example.com に送付。各講座定員12人、180ドルです。",
  },
  seasons: {
    series: "年間計画 / 小売", title: "店舗の一年", winter: "第1期", winterMonths: "1〜3月", listen: "聞く",
    interview: "買い物客24人に聞く", returns: "返品の流れを整理", wait: "待ち時間を確認", spring: "第2期", springMonths: "4〜6月",
    try: "試す", layouts: "配置を2案試す", pickup: "店頭受取を試行", train: "売場主任を研修", summer: "第3期", summerMonths: "7〜9月",
    expand: "広げる", stores: "3店舗を追加", labels: "棚札を点検", reorder: "発注点を決める", autumn: "第4期", autumnMonths: "10〜12月",
    review: "見直す", sales: "売上を比較", survey: "スタッフ調査", targets: "次の目標を設定",
  },
  archive: {
    title: "彫る", subtitle: "木と記憶の展覧会", bird: "耳を澄ます鳥", gallery: "作品紹介 / 第4展示室", dates: "5月12日〜8月20日",
    study: "01 / 作品研究", grain: "木目を読む", caption: "耳を澄ます鳥 / 梨材の彫刻、油、蝋",
    description: "くちばし、胴、脚は一続きの梨の木です。目から尾に斜めに走る木目を探してください。刻みの列の間に作者が残しました。", again: "もう一度見る",
    observe: "ケースの左に立つと、斜光で渦巻きの彫りが影絵に変わります。鳥はどこまでで、模様はどこからでしょうか。",
  },
  postmark: {
    series: "PORT / 第1号", title: "歩いて巡る街", hours: "24時間", route: "市場から港へ", day: "長い土曜日",
    market: "温かいパンと果物を買い、西口から花屋台へ。", arcade: "バルコニー下のタイル道を進み、天井画を見上げます。", lane: "古い倉庫で昼食を取り、上の印刷工房へ。",
    river: "川辺", bank: "静かな岸を渡船場の先まで歩き、階段を上ってバラ園へ。", lights: "港の灯", sunset: "演奏会場の背後に沈む夕日を見たら4番バスで市場へ。",
    distance: "4.2 km / Market Hall 発着",
  },
  orchard: {
    venue: "塀に囲まれた庭", title: "真夏の夕食", hours: "木〜日曜 / 18時から", menu: "庭の恵み", soup: "豆のスープ",
    mint: "ミント、レモン油、ライ麦トースト", tomatoes: "在来種のトマト", basil: "ちぎったバジルとフレッシュチーズ", squash: "カボチャのロースト",
    sage: "セージバターと燻製アーモンド", trout: "マスの炭火焼き", fennel: "フェンネル、新ジャガ、スイバ", tart: "アプリコットタルト",
    cream: "ローズマリークリームと蜂蜜", soda: "レモンバーベナソーダ", citrus: "柑橘の皮と炭酸水", allergies: "アレルギーはご注文時にお知らせください。",
  },
  farmfold: {
    share: "収穫を分け合う", pickup: "6〜10月の毎週土曜に野菜を1箱お渡しします。予約数で春の種まき量を決めます。", visit: "訪問案内", barn: "納屋",
    address: "26 Willow Lane, East Vale。池を過ぎた黄色い門が目印です。", hours: "営業時間", open: "土曜9〜14時。野菜用の袋をご持参ください。",
    farm: "農場", subtitle: "畑の季節", spring: "春", sow: "まく", seed: "豆とラディッシュを覆いの下で育て、土が温まったら列の間にレタスを植えます。",
    swap: "種の交換会", swapDate: "4月12日 / 10時", summer: "夏", pick: "摘む",
    harvest: "7月に最初のトマトが熟します。暑くなる前に摘み、日陰で箱詰めします。", tour: "トンネル栽培見学", tourDate: "7月19日 / 9時", autumn: "秋",
    save: "蓄える", store: "カボチャを納屋にしまい、豆は種用に残し、空いた畝に冬ライ麦をまきます。", packet: "種袋を作ろう", packetDate: "10月11日 / 正午",
  },
  imprint: {
    issue: "第8号", title: "影の形", visit: "工房訪問 / MIRA LIN", subtitle: "柔らかな縁",
    brim: "窓辺で Mira は影が襟に届くまでつばを回す。あと一針で布はその曲線を保つ。", fabric: "次の装いでは硬い帆布を粗い織りに替える。輪郭は同じでも光が透け始める。",
    credits: "撮影 Rae Kim / スタイリング Lila Moore",
  },
  specimen: {
    series: "NORTH / 製品情報", title: "Arc テーブルランプ", subtitle: "小さな光だまり",
    description: "低い傘で本やベッド脇に光を集めます。薄い台座は紙の束の下に収まり、スイッチも手元にあります。", finish: "仕上げ", red: "酸化鉄レッド", height: "高さ",
    diameter: "直径", cable: "コード", orders: "注文 studio@example.com",
  },
  ratecard: {
    kit: "媒体資料", subtitle: "食と作り手、出会いの場所を巡る物語。", audience: "読者と広告", season: "春 / 夏", partnership: "一緒に作る",
    readers: "毎週金曜、18,400人にレシピと短いインタビュー、街の案内を届けます。", newsletter: "ニュースレター", placement: "60語の広告1点、商品写真、直リンク。",
    visit: "工房訪問", interview: "編集した取材記事、撮り下ろし5枚、SNS投稿2件。", sponsor: "季節パートナー", offer: "8週間にニュースレター掲載4回と工房訪問1回。",
    booking: "予約 / media@example.com", rates: "米ドル建て。掲載3週間前までにご予約ください。",
  },
  furnish: {
    series: "STILL / 住まい", collection: "コレクション03", title: "くつろぎの部屋", subtitle: "黄土色、オーク、リネンの柔らかな形",
    selection: "厳選アイテム", sofa: "2人掛けソファ", velvet: "黄土色のベルベット", lamp: "テーブルランプ", red: "酸化鉄レッド", samples: "素材見本",
    set: "8点セット", orders: "注文 / home@example.com / 張り家具は6週間ほどかかります。",
  },
  nocturne: {
    venue: "RIVER HALL / 10月18日", subtitle: "水辺の音楽と映画", prospectus: "協賛案内", edition: "第4版", join: "企画に参加",
    funding: "地元の短編映画の生演奏をご支援ください。昨年は上映3回で840人を迎え、演奏家12人に報酬を支払いました。", lead: "主協賛",
    score: "新曲を委嘱し監督と登壇。指定席20席付き。", screen: "上映協賛", screening: "初上映を主催し映画にお名前を掲載。指定席10席付き。", access: "鑑賞支援",
    tickets: "音楽学生に無料券50枚を提供。指定席4席とプログラム掲載付き。", deadline: "8月12日予約締切", contact: "協賛 / riverhall@example.com",
  },
  foresee: {
    series: "デザインの兆し / 第7号", title: "もっと遊ぼう。", subtitle: "印刷の小さな実験", edges: "粗い縁", cut: "切り跡を1本残し、形の作り方を見せます。",
    characters: "大きなキャラクター", mascot: "表紙の半分をマスコットに使い、文章は裏へ。", inks: "2色のインク", overlap: "透明な色を重ねて3色目を見つけます。",
  },
} satisfies PdfTexts;
