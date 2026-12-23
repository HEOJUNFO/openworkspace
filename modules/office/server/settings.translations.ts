import zhCN from "./settings.zh-CN.ts";

export default {
  "zh-CN": zhCN,
  "zh-TW": {
    "office.mention.quiet": {
      label: "靜音提及",
      description: "在 Office 內文和留言中提及他人，或在智慧表格中選取人員和群組時，不傳送通知。",
    },
    "exchange.clusterLicense": {
      label: "Office 伺服器授權",
      description: "部署管理員可在「Univer Office 設定」中設定這組 Univer 授權憑證。憑證會加密儲存，立即生效，無須停機。",
    },
    "exchange.automaticLicense": {
      label: "自動取得免費授權",
      description: "未設定伺服器授權時，向 Univer 申請免費授權並自動續期。關閉後，伺服器會使用內建的開發授權。",
    },
    "exchange.unitRuntime": {
      label: "文件處理位置",
      description: "協作服務套用已開啟文件的變更及匯出時讀取文件的位置。worker 使用獨立執行緒，in-process 使用伺服器本身的執行緒。",
      options: { "worker": "背景處理程序", "in-process": "目前的處理程序" },
    },
    "exchange.unitWorkers": {
      label: "文件處理執行緒數",
      description: "在 worker 模式下處理文件的執行緒數。設為 0 時，由協作服務依處理器和記憶體決定。",
    },
    "features.worktree.enabled": {
      label: "啟用工作樹",
      description: "啟用工作樹以供審核文件並套用代理程式的待審核變更政策。關閉後，無須強制審核的文件可直接修改，需要審核的變更則會遭到封鎖。現有工作樹會保留，但無法合併。",
    },
    "office.generation.maxSlides": {
      label: "產生的簡報投影片數",
      description: "每份產生的簡報可包含的投影片數量上限。預設為 20 張，最多 30 張，這是模型一次回覆能完整寫出的數量。Google 和 Microsoft 都未公布自家產品的這項數據。",
    },
    "office.generation.maxSources": {
      label: "每次要求的來源文件數",
      description: "每次要求可指定幾份文件供模型擷取事實。預設為 5 份，最多 10 份。Google 和 Microsoft 都未公布自家產品的這項數據。",
    },
    "office.generation.sourceCharacters": {
      label: "每份來源文件讀取的字元數",
      description: "每份來源文件傳送給模型的字元數。若只讀取部分內容，系統會通知使用者。預設為 16,000，與 Copilot 讀取一次工具回覆的字元數相同。",
    },
    "office.branding.enabled": {
      label: "套用文件品牌預設值",
      description: "自動將機構的預設字型、強調色、頁首文字和投影片主題套用至新建的文件、智慧文件、試算表和簡報。",
    },
    "office.branding.useOrgBrand": {
      label: "沿用機構品牌設定",
      description: "Office 設定為沿用時，從「帳戶 › 品牌」取得預設字型、強調色和文件頁首文字。",
    },
    "office.branding.fontFamily": {
      label: "預設文件字型",
      description: "新建文件、試算表和簡報的預設字型。選擇 inherit 即可沿用「帳戶 › 品牌」中的字型。",
      options: { "inherit": "沿用機構字型", "Arial": "Arial", "Roboto": "Roboto", "DM Sans": "DM Sans", "Google Sans": "Google Sans", "Georgia": "Georgia", "Times New Roman": "Times New Roman", "Courier New": "Courier New", "Noto Sans SC": "Noto Sans SC" },
    },
    "office.branding.accentColor": {
      label: "預設文件強調色",
      description: "文件頁首、試算表標題列和工作表分頁標籤、投影片主題的主要強調色（#rrggbb）。設為 inherit 即可沿用「帳戶 › 品牌」中的顏色。",
    },
    "office.branding.headerText": {
      label: "預設文件頁首文字",
      description: "自動加到新建分頁文件和簡報的頁首文字。設為 inherit 即可沿用機構品牌名稱，設為 none 則不加入。",
    },
    "office.branding.slideTheme": {
      label: "預設投影片主題",
      description: "新建簡報的預設投影片背景主題，可選 light（淺色）、tinted（品牌淡色調）或 dark（深色）。",
      options: { "light": "淺色", "tinted": "淡彩", "dark": "深色" },
    },
    "office.branding.sheetHeaderStyle": {
      label: "試算表標題列樣式",
      description: "在新建試算表中，將機構強調色和品牌字型套用到第 1 列標題儲存格，並設定工作表分頁標籤的顏色。",
    },
    "office.template.maxPictureMegabytes": {
      label: "每個範本的圖片容量上限（MB）",
      description: "機構範本內的圖片總容量上限（MB）。範本會把圖片存入內容，而文件會將每張圖片儲存兩次，因此圖片每出現一次就計算一次。超過上限的範本無法發布。預設為 50，與檔案附屬項目大小上限相同。",
    },
    "office.worktree.staleResyncDays": {
      label: "工作樹閒置後自動重新同步及提醒的天數",
      description: "代理程式的工作樹尚未合併時，經過這段天數後自動與 main 重新同步，並傳送 P2 提醒給擁有者。預設為 7 天，參考版本控制和提取要求的公開預設期限。",
    },
    "office.worktree.staleDiscardDays": {
      label: "自動捨棄閒置工作樹的等待天數",
      description: "代理程式的工作樹尚未合併時，自動捨棄前的等待天數。系統會通知擁有者、留下稽核記錄，並依保留政策讓待處理的變更失效。預設為 30 天，參考版本控制和提取要求的公開預設期限。",
    },
  },
  "zh-HK": {
    "office.mention.quiet": {
      label: "靜音提及",
      description: "在 Office 正文和評論中提及他人，或在智能表格中選取人員和群組時，不傳送通知。",
    },
    "exchange.clusterLicense": {
      label: "Office 伺服器授權",
      description: "部署管理員可在「Univer Office 設定」中設定這組 Univer 授權憑證。憑證會加密儲存，即時生效，毋須停機。",
    },
    "exchange.automaticLicense": {
      label: "自動取得免費授權",
      description: "未設定伺服器授權時，向 Univer 申請免費授權並自動續期。關閉後，伺服器會使用內置開發授權。",
    },
    "exchange.unitRuntime": {
      label: "文件處理位置",
      description: "協作服務套用已開啟文件的變更及匯出時讀取文件的位置。worker 使用獨立執行緒，in-process 使用伺服器本身的執行緒。",
      options: { "worker": "背景處理程序", "in-process": "目前的處理程序" },
    },
    "exchange.unitWorkers": {
      label: "文件處理執行緒數",
      description: "在 worker 模式下處理文件的執行緒數。設為 0 時，由協作服務按處理器和記憶體決定。",
    },
    "features.worktree.enabled": {
      label: "啟用工作樹",
      description: "啟用工作樹以供審核文件並套用代理程式的待審核變更政策。關閉後，毋須強制審核的文件可直接修改，需要審核的變更則會被封鎖。現有工作樹會保留，但無法合併。",
    },
    "office.generation.maxSlides": {
      label: "產生的簡報投影片數",
      description: "每份產生的簡報可包含的投影片數目上限。預設為 20 張，最多 30 張，這是模型一次回覆能完整寫出的數量。Google 和 Microsoft 均未公佈旗下產品的這項數據。",
    },
    "office.generation.maxSources": {
      label: "每次要求的來源文件數目",
      description: "每次要求可指定多少份文件供模型擷取事實。預設為 5 份，最多 10 份。Google 和 Microsoft 均未公佈旗下產品的這項數據。",
    },
    "office.generation.sourceCharacters": {
      label: "每份來源文件讀取的字元數",
      description: "每份來源文件傳送給模型的字元數。如只讀取部分內容，系統會通知用戶。預設為 16,000，與 Copilot 讀取一次工具回覆的字元數相同。",
    },
    "office.branding.enabled": {
      label: "套用文件品牌預設值",
      description: "自動將機構的預設字體、強調色、頁首文字和投影片主題套用至新建的文件、智能文件、試算表和簡報。",
    },
    "office.branding.useOrgBrand": {
      label: "沿用機構品牌設定",
      description: "Office 設為沿用時，從「帳戶 › 品牌」取得預設字體、強調色和文件頁首文字。",
    },
    "office.branding.fontFamily": {
      label: "預設文件字體",
      description: "新建文件、試算表和簡報的預設字體。選擇 inherit 即可沿用「帳戶 › 品牌」中的字體。",
      options: { "inherit": "沿用機構字體", "Arial": "Arial", "Roboto": "Roboto", "DM Sans": "DM Sans", "Google Sans": "Google Sans", "Georgia": "Georgia", "Times New Roman": "Times New Roman", "Courier New": "Courier New", "Noto Sans SC": "Noto Sans SC" },
    },
    "office.branding.accentColor": {
      label: "預設文件強調色",
      description: "文件頁首、試算表標題列和工作表分頁標籤、投影片主題的主要強調色（#rrggbb）。設為 inherit 即可沿用「帳戶 › 品牌」中的顏色。",
    },
    "office.branding.headerText": {
      label: "預設文件頁首文字",
      description: "自動加入新建分頁文件和簡報的頁首文字。設為 inherit 即可沿用機構品牌名稱，設為 none 則不加入。",
    },
    "office.branding.slideTheme": {
      label: "預設投影片主題",
      description: "新建簡報的預設投影片背景主題，可選 light（淺色）、tinted（品牌淡色調）或 dark（深色）。",
      options: { "light": "淺色", "tinted": "淡彩", "dark": "深色" },
    },
    "office.branding.sheetHeaderStyle": {
      label: "試算表標題列樣式",
      description: "在新建試算表中，將機構強調色和品牌字體套用至第 1 列標題儲存格，並設定工作表分頁標籤的顏色。",
    },
    "office.template.maxPictureMegabytes": {
      label: "每個範本的圖片容量上限（MB）",
      description: "機構範本內的圖片總容量上限（MB）。範本會將圖片存入內容，而文件會將每張圖片儲存兩次，因此圖片每出現一次就計算一次。超過上限的範本無法發佈。預設為 50，與檔案附屬項目大小上限相同。",
    },
    "office.worktree.staleResyncDays": {
      label: "工作樹閒置後自動重新同步及提醒的日數",
      description: "代理程式的工作樹尚未合併時，經過這段日數後自動與 main 重新同步，並向擁有者發送 P2 提醒。預設為 7 日，參考版本控制和提取要求的公開預設期限。",
    },
    "office.worktree.staleDiscardDays": {
      label: "自動捨棄閒置工作樹的等候日數",
      description: "代理程式的工作樹尚未合併時，自動捨棄前的等候日數。系統會通知擁有者、留下審計記錄，並按保留政策讓待處理的變更失效。預設為 30 日，參考版本控制和提取要求的公開預設期限。",
    },
  },
  "ja-JP": {
    "office.mention.quiet": {
      label: "メンションの通知をミュート",
      description: "Office の本文やコメントのメンション、スマートテーブルでのユーザーやグループの選択による通知をミュートします。",
    },
    "exchange.clusterLicense": {
      label: "Office サーバーライセンス",
      description: "デプロイ管理者が「Univer Office 設定」で指定する Univer ライセンスの認証情報のペアです。暗号化して保存され、サービスを停止せずに即時反映されます。",
    },
    "exchange.automaticLicense": {
      label: "無料ライセンスの自動取得",
      description: "サーバーライセンスが未設定の場合は Univer に無料ライセンスを申請し、自動更新します。オフにすると同梱の開発用ライセンスを使います。",
    },
    "exchange.unitRuntime": {
      label: "ドキュメントの処理場所",
      description: "共同編集サービスが開いている文書に変更を適用し、エクスポート時に読み取る場所です。worker は専用スレッド、in-process はサーバー自身のスレッドを使います。",
      options: { "worker": "バックグラウンドワーカー", "in-process": "現在のプロセス" },
    },
    "exchange.unitWorkers": {
      label: "ドキュメント処理のスレッド数",
      description: "worker モードで文書を処理するスレッド数です。0 なら共同編集サービスがプロセッサとメモリに応じて決定します。",
    },
    "features.worktree.enabled": {
      label: "作業ツリーを有効化",
      description: "文書のレビューとエージェントの保留中の変更ポリシーに作業ツリーを使います。オフの場合、レビュー不要の文書は直接編集でき、レビューが必須の変更はブロックされます。既存の作業ツリーは参照できますがマージできません。",
    },
    "office.generation.maxSlides": {
      label: "生成するプレゼンテーションのスライド数",
      description: "生成するプレゼンテーション 1 件のスライド数の上限です。既定は 20 枚、最大はモデルが 1 回の回答で書き切れる 30 枚です。Google と Microsoft は自社製品の枚数を公表していません。",
    },
    "office.generation.maxSources": {
      label: "リクエストあたりの参照文書数",
      description: "モデルが事実を抽出するために 1 回のリクエストで指定できる文書数です。既定は 5 件、最大 10 件です。Google と Microsoft は自社製品の件数を公表していません。",
    },
    "office.generation.sourceCharacters": {
      label: "参照文書ごとの読み取り文字数",
      description: "各参照文書からモデルに送る文字数です。一部のみを読んだ場合はユーザーに通知します。既定は Copilot が 1 回のツール応答から読む文字数と同じ 16,000 文字です。",
    },
    "office.branding.enabled": {
      label: "ブランドの既定の文書設定を適用",
      description: "新しいドキュメント、スマートドキュメント、スプレッドシート、プレゼンテーションに組織のフォント、アクセントカラー、ヘッダー文字、スライドテーマを自動で適用します。",
    },
    "office.branding.useOrgBrand": {
      label: "組織のブランド設定を継承",
      description: "Office 側で継承を選んだ項目は「アカウント › ブランド」から既定フォント、アクセントカラー、文書のヘッダー文字を取得します。",
    },
    "office.branding.fontFamily": {
      label: "既定の文書フォント",
      description: "新規ドキュメント、スプレッドシート、プレゼンテーションの既定フォントです。inherit を選ぶと「アカウント › ブランド」の設定を継承します。",
      options: { "inherit": "組織のフォントを継承", "Arial": "Arial", "Roboto": "Roboto", "DM Sans": "DM Sans", "Google Sans": "Google Sans", "Georgia": "Georgia", "Times New Roman": "Times New Roman", "Courier New": "Courier New", "Noto Sans SC": "Noto Sans SC" },
    },
    "office.branding.accentColor": {
      label: "文書の既定のアクセントカラー",
      description: "文書ヘッダー、表の見出しとシートタブ、スライドテーマのアクセントカラー（#rrggbb）です。inherit で「アカウント › ブランド」の色を継承します。",
    },
    "office.branding.headerText": {
      label: "文書の既定のヘッダー文字",
      description: "新規のページ形式の文書とスライドに追加するヘッダー文字です。inherit で組織のブランド名を使い、none で省略します。",
    },
    "office.branding.slideTheme": {
      label: "既定のスライドテーマ",
      description: "新しいプレゼンテーションの既定の背景です。light（ライト）、tinted（薄いブランドカラー）、dark（ダーク）から選びます。",
      options: { "light": "ライト", "tinted": "淡い色", "dark": "ダーク" },
    },
    "office.branding.sheetHeaderStyle": {
      label: "スプレッドシートの見出し行のスタイル",
      description: "新しいスプレッドシートの 1 行目の見出しセルに組織のアクセントカラーとブランドフォントを適用し、シートタブの色を設定します。",
    },
    "office.template.maxPictureMegabytes": {
      label: "テンプレートあたりの画像容量上限（MB）",
      description: "組織のテンプレートに含められる画像の合計容量（MB）です。テンプレートは本文に画像を保存し、文書は各画像を 2 回保持するため、含まれる回数ごとに数えます。上限を超えると公開できません。既定はファイル構成要素の上限と同じ 50 です。",
    },
    "office.worktree.staleResyncDays": {
      label: "古い作業ツリーの再同期と通知までの日数",
      description: "未マージのエージェントの作業ツリーを main と自動で再同期し、オーナーに P2 リマインダーを送るまでの日数です。バージョン管理とプルリクエストの公開基準に合わせ、既定は 7 日です。",
    },
    "office.worktree.staleDiscardDays": {
      label: "古い作業ツリーの自動破棄までの日数",
      description: "未マージのエージェントの作業ツリーを自動破棄するまでの日数です。オーナーに通知し、監査記録を残して、保持ポリシーに従い保留中の変更を失効させます。バージョン管理とプルリクエストの公開基準に合わせ、既定は 30 日です。",
    },
  },
  "ko-KR": {
    "office.mention.quiet": {
      label: "멘션 알림 끄기",
      description: "Office 본문과 댓글에서 멘션하거나 스마트 테이블에서 사용자나 그룹을 선택할 때 알림을 보내지 않습니다.",
    },
    "exchange.clusterLicense": {
      label: "Office 서버 라이선스",
      description: "배포 관리자가 Univer Office 설정에서 지정하는 Univer 라이선스 자격 증명 쌍입니다. 암호화하여 저장하고 서비스 중단 없이 바로 적용합니다.",
    },
    "exchange.automaticLicense": {
      label: "무료 라이선스 자동 발급",
      description: "서버 라이선스가 설정되지 않으면 Univer에 무료 라이선스를 요청하고 자동 갱신합니다. 끄면 기본 제공 개발용 라이선스를 사용합니다.",
    },
    "exchange.unitRuntime": {
      label: "문서 처리 위치",
      description: "공동작업 서비스가 열린 문서에 변경사항을 적용하고 내보낼 때 문서를 읽는 위치입니다. worker는 별도 스레드, in-process는 서버 자체 스레드를 사용합니다.",
      options: { "worker": "백그라운드 작업자", "in-process": "현재 프로세스" },
    },
    "exchange.unitWorkers": {
      label: "문서 처리 스레드 수",
      description: "worker 모드에서 문서를 처리할 스레드 수입니다. 0이면 공동작업 서비스가 프로세서와 메모리에 따라 결정합니다.",
    },
    "features.worktree.enabled": {
      label: "작업 트리 사용",
      description: "문서 검토와 에이전트의 검토 대기 변경사항 정책에 작업 트리를 사용합니다. 끄면 검토가 필수가 아닌 문서는 바로 수정할 수 있고 검토가 필요한 수정은 차단됩니다. 기존 작업 트리는 유지되지만 병합할 수 없습니다.",
    },
    "office.generation.maxSlides": {
      label: "생성된 프레젠테이션의 슬라이드 수",
      description: "생성된 프레젠테이션 하나의 슬라이드 수 한도입니다. 기본 20장, 최대 30장으로 모델이 한 번의 답변으로 완성할 수 있는 분량입니다. Google과 Microsoft는 자사 제품의 한도를 공개하지 않았습니다.",
    },
    "office.generation.maxSources": {
      label: "요청당 참조 문서 수",
      description: "한 요청에서 모델이 사실을 추출할 문서를 몇 개까지 지정할 수 있는지 설정합니다. 기본 5개, 최대 10개입니다. Google과 Microsoft는 자사 제품의 한도를 공개하지 않았습니다.",
    },
    "office.generation.sourceCharacters": {
      label: "참조 문서당 읽을 문자 수",
      description: "참조 문서마다 모델에 보내는 문자 수입니다. 일부만 읽은 경우 사용자에게 알립니다. 기본값은 Copilot이 도구 응답 하나에서 읽는 문자 수와 같은 16,000자입니다.",
    },
    "office.branding.enabled": {
      label: "문서에 브랜드 기본값 적용",
      description: "새 문서, 스마트 문서, 스프레드시트, 프레젠테이션에 조직의 글꼴, 강조색, 머리글 텍스트, 슬라이드 테마를 자동으로 적용합니다.",
    },
    "office.branding.useOrgBrand": {
      label: "조직 브랜드 설정 상속",
      description: "Office에서 상속으로 설정한 기본 글꼴, 강조색, 문서 머리글 텍스트를 계정 › 브랜드에서 가져옵니다.",
    },
    "office.branding.fontFamily": {
      label: "기본 문서 글꼴",
      description: "새 문서, 스프레드시트, 프레젠테이션의 기본 글꼴입니다. inherit를 선택하면 계정 › 브랜드 설정을 따릅니다.",
      options: { "inherit": "조직 글꼴 상속", "Arial": "Arial", "Roboto": "Roboto", "DM Sans": "DM Sans", "Google Sans": "Google Sans", "Georgia": "Georgia", "Times New Roman": "Times New Roman", "Courier New": "Courier New", "Noto Sans SC": "Noto Sans SC" },
    },
    "office.branding.accentColor": {
      label: "기본 문서 강조색",
      description: "문서 머리글, 스프레드시트 머리글과 시트 탭, 슬라이드 테마의 주 강조색(#rrggbb)입니다. inherit로 설정하면 계정 › 브랜드의 색상을 따릅니다.",
    },
    "office.branding.headerText": {
      label: "기본 문서 머리글 텍스트",
      description: "새 페이지 형식 문서와 슬라이드에 추가할 머리글 텍스트입니다. inherit는 조직 브랜드 이름을 사용하고 none은 추가하지 않습니다.",
    },
    "office.branding.slideTheme": {
      label: "기본 슬라이드 테마",
      description: "새 프레젠테이션의 기본 슬라이드 배경 테마입니다. light(밝게), tinted(연한 브랜드 색상), dark(어둡게) 중에서 선택하세요.",
      options: { "light": "밝게", "tinted": "연한 색", "dark": "어둡게" },
    },
    "office.branding.sheetHeaderStyle": {
      label: "스프레드시트 머리글 행 스타일",
      description: "새 스프레드시트의 1행 머리글 셀에 조직 강조색과 브랜드 글꼴을 적용하고 시트 탭 색상을 설정합니다.",
    },
    "office.template.maxPictureMegabytes": {
      label: "템플릿당 최대 이미지 용량(MB)",
      description: "조직 템플릿에 포함할 수 있는 이미지의 총크기(MB)입니다. 템플릿은 본문에 이미지를 저장하고 문서는 각 이미지를 두 번 저장하므로 포함된 횟수만큼 계산합니다. 한도 초과 시 게시할 수 없습니다. 기본값은 파일 구성 요소 한도와 같은 50입니다.",
    },
    "office.worktree.staleResyncDays": {
      label: "오래된 작업 트리 재동기화 및 알림 대기 일수",
      description: "병합되지 않은 에이전트 작업 트리를 main과 자동으로 다시 동기화하고 소유자에게 P2 알림을 보낼 때까지 기다리는 일수입니다. 버전 관리 및 풀 리퀘스트의 공개된 만료 기준에 따라 기본값은 7일입니다.",
    },
    "office.worktree.staleDiscardDays": {
      label: "오래된 작업 트리 자동 삭제 대기 일수",
      description: "병합되지 않은 에이전트 작업 트리를 자동으로 삭제하기 전까지 기다리는 일수입니다. 소유자에게 알리고 감사를 기록하며 보관 정책에 따라 대기 중인 변경사항을 만료시킵니다. 버전 관리 및 풀 리퀘스트의 공개된 만료 기준에 따라 기본값은 30일입니다.",
    },
  },
  "fr-FR": {
    "office.mention.quiet": {
      label: "Mentions silencieuses",
      description: "Désactivez les notifications de mention dans le texte et les commentaires Office et celles de sélection de personnes ou de groupes dans les tableaux intelligents.",
    },
    "exchange.clusterLicense": {
      label: "Licence du serveur Office",
      description: "Les administrateurs du déploiement définissent la paire d’identifiants de licence Univer dans les paramètres d’Univer Office. Elle est chiffrée au repos et appliquée immédiatement sans interruption.",
    },
    "exchange.automaticLicense": {
      label: "Obtention automatique d’une licence gratuite",
      description: "Si aucune licence serveur n’est configurée, demandez une licence gratuite à Univer et renouvelez-la automatiquement. Désactivez cette option pour utiliser la licence de développement fournie.",
    },
    "exchange.unitRuntime": {
      label: "Emplacement du traitement des documents",
      description: "Choisissez où le service de collaboration applique les modifications aux documents ouverts et où l’export les lit. worker utilise des threads dédiés et in-process celui du serveur.",
      options: { "worker": "Traitement en arrière-plan", "in-process": "Processus actuel" },
    },
    "exchange.unitWorkers": {
      label: "Threads de traitement des documents",
      description: "Nombre de threads traitant les documents en mode worker. Avec 0, le service de collaboration choisit selon les processeurs et la mémoire disponibles.",
    },
    "features.worktree.enabled": {
      label: "Activer les arbres de travail",
      description: "Activez les arbres de travail pour la révision des documents et la politique de modifications en attente de l’agent. Sinon, les modifications sans révision obligatoire peuvent être appliquées directement, les autres sont bloquées. Les arbres existants restent accessibles sans fusion.",
    },
    "office.generation.maxSlides": {
      label: "Diapositives par présentation générée",
      description: "Limite de diapositives par présentation générée. Par défaut 20, au maximum 30, soit ce que le modèle peut rédiger en une réponse. Ni Google ni Microsoft ne publient ce chiffre pour leurs produits.",
    },
    "office.generation.maxSources": {
      label: "Documents sources par requête",
      description: "Nombre de documents dont le modèle peut extraire des faits par requête. Par défaut 5, au maximum 10. Ni Google ni Microsoft ne publient ce chiffre pour leurs produits.",
    },
    "office.generation.sourceCharacters": {
      label: "Caractères lus par source",
      description: "Nombre de caractères de chaque source transmis au modèle. Une lecture partielle est signalée à l’utilisateur. Par défaut, 16 000, comme pour une réponse d’outil lue par Copilot.",
    },
    "office.branding.enabled": {
      label: "Appliquer les paramètres de marque par défaut aux documents",
      description: "Appliquez automatiquement la police, la couleur d’accentuation, le texte d’en-tête et le thème des diapositives de l’organisation aux nouveaux documents, documents intelligents, feuilles de calcul et présentations.",
    },
    "office.branding.useOrgBrand": {
      label: "Hériter de la marque de l’organisation",
      description: "Pour les valeurs héritées dans Office, reprenez la police par défaut, la couleur d’accentuation et le texte d’en-tête dans Compte › Marque.",
    },
    "office.branding.fontFamily": {
      label: "Police par défaut des documents",
      description: "Police par défaut des nouveaux documents, feuilles de calcul et présentations. Choisissez inherit pour reprendre celle de Compte › Marque.",
      options: { "inherit": "Hériter de la police de l’organisation", "Arial": "Arial", "Roboto": "Roboto", "DM Sans": "DM Sans", "Google Sans": "Google Sans", "Georgia": "Georgia", "Times New Roman": "Times New Roman", "Courier New": "Courier New", "Noto Sans SC": "Noto Sans SC" },
    },
    "office.branding.accentColor": {
      label: "Couleur d’accentuation par défaut des documents",
      description: "Couleur d’accentuation principale (#rrggbb) des en-têtes de documents, des en-têtes et onglets de feuilles et des thèmes de diapositives. Utilisez inherit pour reprendre celle de Compte › Marque.",
    },
    "office.branding.headerText": {
      label: "Texte d’en-tête par défaut des documents",
      description: "Texte d’en-tête ajouté aux nouveaux documents paginés et diapositives. Utilisez inherit pour reprendre le nom de marque de l’organisation ou none pour l’omettre.",
    },
    "office.branding.slideTheme": {
      label: "Thème des diapositives par défaut",
      description: "Thème de fond des nouvelles présentations, au choix light (clair), tinted (teinte légère de la marque) ou dark (sombre).",
      options: { "light": "Clair", "tinted": "Teinté", "dark": "Sombre" },
    },
    "office.branding.sheetHeaderStyle": {
      label: "Style des lignes d’en-tête des feuilles de calcul",
      description: "Appliquez la couleur d’accentuation et la police de la marque aux cellules d’en-tête de la ligne 1 des nouvelles feuilles de calcul et colorez les onglets.",
    },
    "office.template.maxPictureMegabytes": {
      label: "Taille totale maximale des images par modèle (MB)",
      description: "Taille totale des images d’un modèle de l’organisation en MB. Les images sont intégrées au contenu et un document garde chaque image deux fois. Chaque occurrence compte. La publication est refusée au-delà de la limite. Par défaut, 50, comme pour un composant de fichier.",
    },
    "office.worktree.staleResyncDays": {
      label: "Délai de resynchronisation et de rappel pour un arbre de travail inactif (jours)",
      description: "Nombre de jours avant de resynchroniser automatiquement un arbre de travail d’agent non fusionné avec main et d’envoyer un rappel P2 au propriétaire. Le délai de 7 jours par défaut suit les valeurs publiées pour la gestion de versions et les demandes de fusion.",
    },
    "office.worktree.staleDiscardDays": {
      label: "Délai de suppression d’un arbre de travail inactif (jours)",
      description: "Jours avant la suppression automatique d’un arbre de travail d’agent non fusionné. Le propriétaire est averti, l’audit est consigné et les modifications en attente expirent selon les règles de conservation. Les 30 jours par défaut suivent les délais publiés pour la gestion de versions et les demandes de fusion.",
    },
  },
  "de-DE": {
    "office.mention.quiet": {
      label: "Stille Erwähnungen",
      description: "Benachrichtigungen bei Erwähnungen in Office-Texten und -Kommentaren sowie bei Auswahl von Personen und Gruppen in intelligenten Tabellen stummschalten.",
    },
    "exchange.clusterLicense": {
      label: "Office-Serverlizenz",
      description: "Die Bereitstellungsadministratoren legen das Univer-Lizenzdatenpaar in den Einstellungen für Univer Office fest. Es wird verschlüsselt gespeichert und ohne Ausfallzeit sofort übernommen.",
    },
    "exchange.automaticLicense": {
      label: "Kostenlose Lizenz automatisch beziehen",
      description: "Wenn keine Serverlizenz eingerichtet ist, eine kostenlose Lizenz bei Univer anfordern und automatisch verlängern. Bei deaktivierter Option wird die mitgelieferte Entwicklungslizenz verwendet.",
    },
    "exchange.unitRuntime": {
      label: "Ausführungsort der Dokumentverarbeitung",
      description: "Hier übernimmt der Zusammenarbeitsdienst Änderungen an geöffneten Dokumenten und der Export liest sie aus. worker nutzt eigene Threads, in-process den Thread des Servers.",
      options: { "worker": "Hintergrundverarbeitung", "in-process": "Aktueller Prozess" },
    },
    "exchange.unitWorkers": {
      label: "Threads für Dokumente",
      description: "Anzahl der Threads für Dokumente im Modus worker. Bei 0 entscheidet der Zusammenarbeitsdienst anhand der verfügbaren Prozessoren und des Arbeitsspeichers.",
    },
    "features.worktree.enabled": {
      label: "Arbeitsbäume aktivieren",
      description: "Arbeitsbäume für Dokumentprüfung und die Richtlinie für ausstehende Agentenänderungen aktivieren. Bei deaktivierter Option können Änderungen ohne Prüfpflicht direkt wirksam werden. Prüfpflichtige Änderungen werden blockiert. Vorhandene Arbeitsbäume bleiben ohne Zusammenführung verfügbar.",
    },
    "office.generation.maxSlides": {
      label: "Folien pro erstellter Präsentation",
      description: "Folienlimit je erstellter Präsentation. Standardmäßig 20, höchstens 30, so viele wie ein Modell in einer Antwort vollständig schreiben kann. Weder Google noch Microsoft veröffentlichen dazu Zahlen für ihre Produkte.",
    },
    "office.generation.maxSources": {
      label: "Quelldokumente pro Anfrage",
      description: "Anzahl der Dokumente, aus denen das Modell pro Anfrage Fakten entnehmen darf. Standardmäßig 5, höchstens 10. Weder Google noch Microsoft veröffentlichen dazu Zahlen für ihre Produkte.",
    },
    "office.generation.sourceCharacters": {
      label: "Gelesene Zeichen pro Quelle",
      description: "Zeichenzahl, die pro Quelldokument an das Modell gesendet wird. Bei unvollständigem Lesen wird die Person benachrichtigt. Standardmäßig 16.000, so viele wie Copilot aus einer Toolantwort liest.",
    },
    "office.branding.enabled": {
      label: "Markenvorgaben für Dokumente anwenden",
      description: "Schriftart, Akzentfarbe, Kopfzeilentext und Foliendesign der Organisation automatisch auf neue Dokumente, intelligente Dokumente, Tabellen und Präsentationen anwenden.",
    },
    "office.branding.useOrgBrand": {
      label: "Markeneinstellungen der Organisation übernehmen",
      description: "Bei vererbten Office-Einstellungen Standardschriftart, Akzentfarbe und Kopfzeilentext aus „Konto › Marke“ übernehmen.",
    },
    "office.branding.fontFamily": {
      label: "Standardschriftart für Dokumente",
      description: "Standardschriftart für neue Dokumente, Tabellen und Präsentationen. Mit inherit wird die Schriftart aus „Konto › Marke“ übernommen.",
      options: { "inherit": "Schriftart der Organisation übernehmen", "Arial": "Arial", "Roboto": "Roboto", "DM Sans": "DM Sans", "Google Sans": "Google Sans", "Georgia": "Georgia", "Times New Roman": "Times New Roman", "Courier New": "Courier New", "Noto Sans SC": "Noto Sans SC" },
    },
    "office.branding.accentColor": {
      label: "Standardakzentfarbe für Dokumente",
      description: "Primäre Akzentfarbe (#rrggbb) für Dokumentkopfzeilen, Tabellenüberschriften und -reiter sowie Foliendesigns. Mit inherit wird die Farbe aus „Konto › Marke“ übernommen.",
    },
    "office.branding.headerText": {
      label: "Standardtext für Dokumentkopfzeilen",
      description: "Kopfzeilentext für neue Dokumente mit Seiten und neue Folien. inherit übernimmt den Markennamen der Organisation, none lässt den Text weg.",
    },
    "office.branding.slideTheme": {
      label: "Standardfoliendesign",
      description: "Standardhintergrund neuer Präsentationen mit light (hell), tinted (dezente Markenfarbe) oder dark (dunkel).",
      options: { "light": "Hell", "tinted": "Getönt", "dark": "Dunkel" },
    },
    "office.branding.sheetHeaderStyle": {
      label: "Stil der Tabellenkopfzeilen",
      description: "In neuen Tabellen Akzentfarbe und Markenschriftart der Organisation auf die Kopfzellen in Zeile 1 anwenden und die Blattreiter einfärben.",
    },
    "office.template.maxPictureMegabytes": {
      label: "Maximale Bilddatenmenge pro Vorlage (MB)",
      description: "Bilddatenlimit pro Organisationsvorlage in MB. Vorlagen speichern Bilder im Inhalt und Dokumente jedes Bild zweimal. Jedes Vorkommen zählt. Größere Vorlagen lassen sich nicht veröffentlichen. Standardmäßig 50 wie bei einem Dateibestandteil.",
    },
    "office.worktree.staleResyncDays": {
      label: "Frist für erneute Synchronisierung und Erinnerung bei veralteten Arbeitsbäumen (Tage)",
      description: "Wartezeit in Tagen, bis ein nicht zusammengeführter Agenten-Arbeitsbaum automatisch mit main synchronisiert wird und der Eigentümer eine P2-Erinnerung erhält. Standardmäßig 7 Tage nach veröffentlichten Fristen für Versionsverwaltung und Pull Requests.",
    },
    "office.worktree.staleDiscardDays": {
      label: "Frist zum Verwerfen veralteter Arbeitsbäume (Tage)",
      description: "Tage bis zum automatischen Verwerfen eines nicht zusammengeführten Agenten-Arbeitsbaums. Der Eigentümer wird benachrichtigt, der Vorgang protokolliert und ausstehende Änderungen laufen gemäß Aufbewahrungsrichtlinie ab. Standardmäßig 30 Tage nach veröffentlichten Fristen für Versionsverwaltung und Pull Requests.",
    },
  },
  "es-ES": {
    "office.mention.quiet": {
      label: "Menciones silenciosas",
      description: "Silencia las notificaciones de menciones en el texto y los comentarios de Office y de la selección de personas o grupos en tablas inteligentes.",
    },
    "exchange.clusterLicense": {
      label: "Licencia del servidor de Office",
      description: "Los administradores del despliegue configuran el par de credenciales de licencia de Univer en los ajustes de Univer Office. Se guarda cifrado y se aplica al instante sin interrumpir el servicio.",
    },
    "exchange.automaticLicense": {
      label: "Obtener automáticamente una licencia gratuita",
      description: "Si no hay licencia de servidor configurada, solicita una gratuita a Univer y renuévala automáticamente. Desactiva la opción para usar la licencia de desarrollo incluida.",
    },
    "exchange.unitRuntime": {
      label: "Dónde se procesan los documentos",
      description: "Dónde se aplican los cambios a los documentos abiertos durante la colaboración y se leen al exportar. worker usa hilos independientes e in-process usa el hilo del servidor.",
      options: { "worker": "Proceso en segundo plano", "in-process": "Proceso actual" },
    },
    "exchange.unitWorkers": {
      label: "Hilos para documentos",
      description: "Número de hilos para procesar documentos en modo worker. Con 0, el servicio de colaboración decide según los procesadores y la memoria disponibles.",
    },
    "features.worktree.enabled": {
      label: "Activar árboles de trabajo",
      description: "Activa árboles de trabajo para revisar documentos y aplicar la política de cambios pendientes del agente. Al desactivarlos se aplican directamente las ediciones sin revisión obligatoria y se bloquean las que la requieren. Los árboles existentes siguen disponibles sin fusionar.",
    },
    "office.generation.maxSlides": {
      label: "Diapositivas por presentación generada",
      description: "Límite de diapositivas por presentación generada. El valor predeterminado es 20 y el máximo 30, lo que el modelo puede redactar en una sola respuesta. Ni Google ni Microsoft publican esta cifra para sus productos.",
    },
    "office.generation.maxSources": {
      label: "Documentos de origen por solicitud",
      description: "Documentos que puedes indicar por solicitud para que el modelo extraiga datos. Por defecto 5 y como máximo 10. Ni Google ni Microsoft publican esta cifra para sus productos.",
    },
    "office.generation.sourceCharacters": {
      label: "Caracteres leídos por fuente",
      description: "Caracteres de cada documento enviados al modelo. Se avisa al usuario si la lectura es parcial. Por defecto, 16 000, los que Copilot lee de la respuesta de una herramienta.",
    },
    "office.branding.enabled": {
      label: "Aplicar los valores de marca predeterminados a los documentos",
      description: "Aplica la fuente, el color de énfasis, el texto del encabezado y el tema de diapositivas de la organización a los nuevos documentos, documentos inteligentes, hojas de cálculo y presentaciones de forma automática.",
    },
    "office.branding.useOrgBrand": {
      label: "Heredar la marca de la organización",
      description: "Si Office usa valores heredados, toma la fuente predeterminada, el color de énfasis y el texto del encabezado de Cuenta › Marca.",
    },
    "office.branding.fontFamily": {
      label: "Fuente predeterminada de los documentos",
      description: "Fuente predeterminada de los nuevos documentos, hojas de cálculo y presentaciones. Elige inherit para usar la de Cuenta › Marca.",
      options: { "inherit": "Heredar la fuente de la organización", "Arial": "Arial", "Roboto": "Roboto", "DM Sans": "DM Sans", "Google Sans": "Google Sans", "Georgia": "Georgia", "Times New Roman": "Times New Roman", "Courier New": "Courier New", "Noto Sans SC": "Noto Sans SC" },
    },
    "office.branding.accentColor": {
      label: "Color de énfasis predeterminado de los documentos",
      description: "Color de énfasis principal (#rrggbb) de los encabezados de documentos, las cabeceras y pestañas de hojas de cálculo y los temas de diapositivas. Usa inherit para tomar el de Cuenta › Marca.",
    },
    "office.branding.headerText": {
      label: "Texto de encabezado predeterminado",
      description: "Texto de encabezado que se añade a documentos paginados y diapositivas nuevos. Usa inherit para tomar el nombre de marca de la organización o none para omitirlo.",
    },
    "office.branding.slideTheme": {
      label: "Tema de diapositivas predeterminado",
      description: "Tema de fondo predeterminado de las nuevas presentaciones. Elige light (claro), tinted (tono suave de la marca) o dark (oscuro).",
      options: { "light": "Claro", "tinted": "Tintado", "dark": "Oscuro" },
    },
    "office.branding.sheetHeaderStyle": {
      label: "Estilo de las filas de encabezado de hojas de cálculo",
      description: "Aplica el color de énfasis y la fuente de marca de la organización a las celdas de encabezado de la fila 1 de las nuevas hojas de cálculo y colorea sus pestañas.",
    },
    "office.template.maxPictureMegabytes": {
      label: "Tamaño máximo de imágenes por plantilla (MB)",
      description: "Límite total de imágenes de una plantilla de la organización en MB. La plantilla guarda las imágenes en su contenido y el documento guarda cada una dos veces. Se cuenta cada aparición. No se permite publicar si se supera el límite. Por defecto, 50, como para un componente de archivo.",
    },
    "office.worktree.staleResyncDays": {
      label: "Días para resincronizar un árbol de trabajo inactivo y enviar un recordatorio",
      description: "Días de espera para resincronizar automáticamente con main un árbol de trabajo de agente sin fusionar y enviar un recordatorio P2 al propietario. El valor predeterminado de 7 días sigue los plazos publicados para control de versiones y solicitudes de incorporación.",
    },
    "office.worktree.staleDiscardDays": {
      label: "Días para descartar un árbol de trabajo inactivo",
      description: "Días hasta descartar automáticamente un árbol de trabajo de agente sin fusionar. Se avisa al propietario, se registra la auditoría y caducan los cambios pendientes según la política de conservación. El valor predeterminado de 30 días sigue los plazos publicados para control de versiones y solicitudes de incorporación.",
    },
  },
  "ca-ES": {
    "office.mention.quiet": {
      label: "Mencions silencioses",
      description: "Silencia les notificacions de mencions al text i als comentaris de l’Office i de la selecció de persones o grups a les taules intel·ligents.",
    },
    "exchange.clusterLicense": {
      label: "Llicència del servidor de l’Office",
      description: "Els administradors del desplegament configuren el parell de credencials de llicència d’Univer a la configuració d’Univer Office. Es desa xifrat i s’aplica a l’instant sense interrompre el servei.",
    },
    "exchange.automaticLicense": {
      label: "Obtén automàticament una llicència gratuïta",
      description: "Si no hi ha cap llicència de servidor configurada, demaneu-ne una de gratuïta a Univer i renoveu-la automàticament. Desactiveu l’opció per utilitzar la llicència de desenvolupament inclosa.",
    },
    "exchange.unitRuntime": {
      label: "On es processen els documents",
      description: "On el servei de col·laboració aplica canvis als documents oberts i l’exportació els llegeix. worker fa servir fils independents i in-process el fil del servidor.",
      options: { "worker": "Procés en segon pla", "in-process": "Procés actual" },
    },
    "exchange.unitWorkers": {
      label: "Fils per a documents",
      description: "Nombre de fils per processar documents en mode worker. Amb 0, el servei de col·laboració decideix segons els processadors i la memòria disponibles.",
    },
    "features.worktree.enabled": {
      label: "Activa els arbres de treball",
      description: "Activa els arbres de treball per revisar documents i aplicar la política de canvis pendents de l’agent. En desactivar-los, es poden aplicar directament els canvis sense revisió obligatòria i es bloquegen els que la requereixen. Els arbres existents continuen disponibles sense fusionar.",
    },
    "office.generation.maxSlides": {
      label: "Diapositives per presentació generada",
      description: "Límit de diapositives per presentació generada. El valor per defecte és 20 i el màxim 30, les que el model pot redactar en una sola resposta. Ni Google ni Microsoft publiquen aquesta xifra per als seus productes.",
    },
    "office.generation.maxSources": {
      label: "Documents d’origen per sol·licitud",
      description: "Documents que podeu indicar per sol·licitud perquè el model n’extregui dades. Per defecte 5 i com a màxim 10. Ni Google ni Microsoft publiquen aquesta xifra per als seus productes.",
    },
    "office.generation.sourceCharacters": {
      label: "Caràcters llegits per font",
      description: "Caràcters de cada document enviats al model. S’avisa l’usuari si la lectura és parcial. Per defecte, 16.000, els que Copilot llegeix de la resposta d’una eina.",
    },
    "office.branding.enabled": {
      label: "Aplica els valors de marca per defecte als documents",
      description: "Aplica automàticament la lletra, el color d’èmfasi, el text de capçalera i el tema de diapositives de l’organització als documents, documents intel·ligents, fulls de càlcul i presentacions nous.",
    },
    "office.branding.useOrgBrand": {
      label: "Hereta la marca de l’organització",
      description: "Si l’Office hereta els valors, pren la lletra per defecte, el color d’èmfasi i el text de capçalera de Compte › Marca.",
    },
    "office.branding.fontFamily": {
      label: "Lletra per defecte dels documents",
      description: "Lletra per defecte dels documents, fulls de càlcul i presentacions nous. Trieu inherit per fer servir la de Compte › Marca.",
      options: { "inherit": "Hereta la lletra de l’organització", "Arial": "Arial", "Roboto": "Roboto", "DM Sans": "DM Sans", "Google Sans": "Google Sans", "Georgia": "Georgia", "Times New Roman": "Times New Roman", "Courier New": "Courier New", "Noto Sans SC": "Noto Sans SC" },
    },
    "office.branding.accentColor": {
      label: "Color d’èmfasi per defecte dels documents",
      description: "Color d’èmfasi principal (#rrggbb) de les capçaleres de documents, les capçaleres i pestanyes de fulls i els temes de diapositives. Feu servir inherit per prendre el de Compte › Marca.",
    },
    "office.branding.headerText": {
      label: "Text de capçalera per defecte dels documents",
      description: "Text de capçalera afegit als documents paginats i les diapositives nous. Feu servir inherit per prendre el nom de marca de l’organització o none per ometre’l.",
    },
    "office.branding.slideTheme": {
      label: "Tema de diapositives per defecte",
      description: "Tema de fons per defecte de les presentacions noves. Trieu light (clar), tinted (to suau de la marca) o dark (fosc).",
      options: { "light": "Clar", "tinted": "Tintat", "dark": "Fosc" },
    },
    "office.branding.sheetHeaderStyle": {
      label: "Estil de les files de capçalera dels fulls de càlcul",
      description: "Aplica el color d’èmfasi i la lletra de marca de l’organització a les cel·les de capçalera de la fila 1 dels fulls de càlcul nous i acoloreix les pestanyes.",
    },
    "office.template.maxPictureMegabytes": {
      label: "Mida màxima de les imatges per plantilla (MB)",
      description: "Límit total d’imatges d’una plantilla de l’organització en MB. La plantilla desa les imatges al contingut i el document en desa cadascuna dues vegades. Cada aparició compta. Si se supera el límit, no es pot publicar. Per defecte, 50, com per a un component de fitxer.",
    },
    "office.worktree.staleResyncDays": {
      label: "Dies per tornar a sincronitzar un arbre de treball inactiu i enviar un recordatori",
      description: "Dies d’espera per tornar a sincronitzar automàticament amb main un arbre de treball d’agent sense fusionar i enviar un recordatori P2 al propietari. El valor per defecte de 7 dies segueix els terminis publicats per al control de versions i les sol·licituds de fusió.",
    },
    "office.worktree.staleDiscardDays": {
      label: "Dies abans de descartar un arbre de treball inactiu",
      description: "Dies fins a descartar automàticament un arbre de treball d’agent sense fusionar. S’avisa el propietari, es registra l’auditoria i caduquen els canvis pendents segons la política de conservació. Els 30 dies per defecte segueixen els terminis publicats per al control de versions i les sol·licituds de fusió.",
    },
  },
  "it-IT": {
    "office.mention.quiet": {
      label: "Menzioni silenziose",
      description: "Disattiva le notifiche per le menzioni nei testi e nei commenti di Office e per la selezione di persone e gruppi nelle tabelle intelligenti.",
    },
    "exchange.clusterLicense": {
      label: "Licenza del server Office",
      description: "Gli amministratori della distribuzione impostano la coppia di credenziali della licenza Univer nelle impostazioni di Univer Office. Le credenziali sono salvate in forma cifrata e applicate subito senza interruzioni.",
    },
    "exchange.automaticLicense": {
      label: "Ottieni automaticamente una licenza gratuita",
      description: "Se non è configurata una licenza server, richiedi una licenza gratuita a Univer e rinnovala automaticamente. Disattiva per usare la licenza di sviluppo inclusa.",
    },
    "exchange.unitRuntime": {
      label: "Dove elaborare i documenti",
      description: "Dove il servizio di collaborazione applica le modifiche ai documenti aperti e l’esportazione li legge. worker usa thread dedicati e in-process il thread del server.",
      options: { "worker": "Processo in background", "in-process": "Processo corrente" },
    },
    "exchange.unitWorkers": {
      label: "Thread per i documenti",
      description: "Numero di thread che elaborano i documenti in modalità worker. Con 0 il servizio di collaborazione decide in base ai processori e alla memoria disponibili.",
    },
    "features.worktree.enabled": {
      label: "Abilita gli alberi di lavoro",
      description: "Abilita gli alberi di lavoro per la revisione dei documenti e i criteri delle modifiche in sospeso dell’agente. Se disattivati, le modifiche senza revisione obbligatoria possono avere effetto subito e le altre sono bloccate. Gli alberi esistenti restano disponibili senza unione.",
    },
    "office.generation.maxSlides": {
      label: "Diapositive per presentazione generata",
      description: "Limite di diapositive per presentazione generata. Il valore predefinito è 20, il massimo 30, quante il modello riesce a scrivere per intero in una risposta. Né Google né Microsoft pubblicano questo dato per i loro prodotti.",
    },
    "office.generation.maxSources": {
      label: "Documenti di origine per richiesta",
      description: "Numero di documenti indicabili per richiesta da cui il modello può estrarre fatti. Il valore predefinito è 5, il massimo 10. Né Google né Microsoft pubblicano questo dato per i loro prodotti.",
    },
    "office.generation.sourceCharacters": {
      label: "Caratteri letti per fonte",
      description: "Caratteri di ogni documento inviati al modello. L’utente riceve un avviso se la lettura è parziale. Il valore predefinito è 16.000, quanti ne legge Copilot nella risposta di uno strumento.",
    },
    "office.branding.enabled": {
      label: "Applica ai documenti le impostazioni di marca predefinite",
      description: "Applica automaticamente carattere, colore principale, testo di intestazione e tema delle diapositive dell’organizzazione ai nuovi documenti, documenti intelligenti, fogli di lavoro e presentazioni.",
    },
    "office.branding.useOrgBrand": {
      label: "Eredita il marchio dell’organizzazione",
      description: "Se Office eredita i valori, usa il carattere predefinito, il colore principale e il testo di intestazione da Account › Marchio.",
    },
    "office.branding.fontFamily": {
      label: "Carattere predefinito dei documenti",
      description: "Carattere predefinito per nuovi documenti, fogli di lavoro e presentazioni. Scegli inherit per usare quello di Account › Marchio.",
      options: { "inherit": "Eredita il carattere dell’organizzazione", "Arial": "Arial", "Roboto": "Roboto", "DM Sans": "DM Sans", "Google Sans": "Google Sans", "Georgia": "Georgia", "Times New Roman": "Times New Roman", "Courier New": "Courier New", "Noto Sans SC": "Noto Sans SC" },
    },
    "office.branding.accentColor": {
      label: "Colore principale predefinito dei documenti",
      description: "Colore principale (#rrggbb) per intestazioni dei documenti, intestazioni e schede dei fogli e temi delle diapositive. Usa inherit per riprendere quello di Account › Marchio.",
    },
    "office.branding.headerText": {
      label: "Testo predefinito di intestazione dei documenti",
      description: "Testo dell’intestazione aggiunto ai nuovi documenti con pagine e alle diapositive. Usa inherit per il nome del marchio dell’organizzazione o none per ometterlo.",
    },
    "office.branding.slideTheme": {
      label: "Tema predefinito delle diapositive",
      description: "Tema di sfondo predefinito delle nuove presentazioni. Scegli light (chiaro), tinted (colore tenue del marchio) o dark (scuro).",
      options: { "light": "Chiaro", "tinted": "Colorato tenue", "dark": "Scuro" },
    },
    "office.branding.sheetHeaderStyle": {
      label: "Stile delle righe di intestazione dei fogli",
      description: "Applica il colore principale e il carattere del marchio alle celle di intestazione della riga 1 dei nuovi fogli di lavoro e colora le schede.",
    },
    "office.template.maxPictureMegabytes": {
      label: "Dimensione massima delle immagini per modello (MB)",
      description: "Limite totale delle immagini di un modello dell’organizzazione in MB. Il modello incorpora le immagini nel contenuto e il documento conserva ogni immagine due volte. Ogni occorrenza conta. Oltre il limite la pubblicazione viene rifiutata. Il valore predefinito è 50, come per un componente del file.",
    },
    "office.worktree.staleResyncDays": {
      label: "Giorni prima della risincronizzazione e del promemoria per un albero di lavoro inattivo",
      description: "Giorni di attesa prima di risincronizzare automaticamente con main un albero di lavoro dell’agente non unito e inviare un promemoria P2 al proprietario. I 7 giorni predefiniti seguono le soglie pubblicate per il controllo versione e le richieste di unione.",
    },
    "office.worktree.staleDiscardDays": {
      label: "Giorni prima di eliminare un albero di lavoro inattivo",
      description: "Giorni prima dell’eliminazione automatica di un albero di lavoro dell’agente non unito. Il proprietario riceve una notifica, l’operazione viene registrata e le modifiche in sospeso scadono secondo i criteri di conservazione. I 30 giorni predefiniti seguono le soglie pubblicate per il controllo versione e le richieste di unione.",
    },
  },
  "pt-BR": {
    "office.mention.quiet": {
      label: "Menções silenciosas",
      description: "Silencie as notificações de menções no texto e nos comentários do Office e da seleção de pessoas ou grupos em tabelas inteligentes.",
    },
    "exchange.clusterLicense": {
      label: "Licença do servidor do Office",
      description: "Os administradores da implantação definem o par de credenciais da licença do Univer nas configurações do Univer Office. As credenciais são armazenadas com criptografia e aplicadas imediatamente sem interrupções.",
    },
    "exchange.automaticLicense": {
      label: "Obter licença gratuita automaticamente",
      description: "Se não houver licença de servidor configurada, solicite uma licença gratuita ao Univer e renove-a automaticamente. Desative para usar a licença de desenvolvimento incluída.",
    },
    "exchange.unitRuntime": {
      label: "Local de processamento dos documentos",
      description: "Onde o serviço de colaboração aplica mudanças aos documentos abertos e a exportação os lê. worker usa threads próprias e in-process usa a thread do servidor.",
      options: { "worker": "Processo em segundo plano", "in-process": "Processo atual" },
    },
    "exchange.unitWorkers": {
      label: "Threads de documentos",
      description: "Número de threads que processam documentos no modo worker. Com 0, o serviço de colaboração decide com base nos processadores e na memória disponíveis.",
    },
    "features.worktree.enabled": {
      label: "Ativar árvores de trabalho",
      description: "Ative árvores de trabalho para revisão de documentos e a política de alterações pendentes do agente. Se desativadas, edições sem revisão obrigatória podem ser aplicadas diretamente e as que exigem revisão são bloqueadas. As árvores existentes continuam disponíveis sem mesclagem.",
    },
    "office.generation.maxSlides": {
      label: "Slides por apresentação gerada",
      description: "Limite de slides por apresentação gerada. O padrão é 20 e o máximo é 30, o que o modelo consegue redigir por completo em uma resposta. Nem Google nem Microsoft divulgam esse número para seus produtos.",
    },
    "office.generation.maxSources": {
      label: "Documentos de origem por solicitação",
      description: "Número de documentos que podem ser indicados por solicitação para o modelo extrair fatos. O padrão é 5 e o máximo é 10. Nem Google nem Microsoft divulgam esse número para seus produtos.",
    },
    "office.generation.sourceCharacters": {
      label: "Caracteres lidos por fonte",
      description: "Caracteres de cada documento enviados ao modelo. O usuário é avisado quando a leitura é parcial. Por padrão, 16.000, o que o Copilot lê em uma resposta de ferramenta.",
    },
    "office.branding.enabled": {
      label: "Aplicar padrões da marca aos documentos",
      description: "Aplique automaticamente a fonte, a cor de destaque, o texto do cabeçalho e o tema de slides da organização a novos documentos, documentos inteligentes, planilhas e apresentações.",
    },
    "office.branding.useOrgBrand": {
      label: "Herdar a marca da organização",
      description: "Quando o Office herdar valores, use a fonte padrão, a cor de destaque e o texto do cabeçalho de Conta › Marca.",
    },
    "office.branding.fontFamily": {
      label: "Fonte padrão dos documentos",
      description: "Fonte padrão de novos documentos, planilhas e apresentações. Escolha inherit para usar a de Conta › Marca.",
      options: { "inherit": "Herdar a fonte da organização", "Arial": "Arial", "Roboto": "Roboto", "DM Sans": "DM Sans", "Google Sans": "Google Sans", "Georgia": "Georgia", "Times New Roman": "Times New Roman", "Courier New": "Courier New", "Noto Sans SC": "Noto Sans SC" },
    },
    "office.branding.accentColor": {
      label: "Cor de destaque padrão dos documentos",
      description: "Cor de destaque principal (#rrggbb) para cabeçalhos de documentos, cabeçalhos e guias de planilhas e temas de slides. Use inherit para adotar a cor de Conta › Marca.",
    },
    "office.branding.headerText": {
      label: "Texto padrão do cabeçalho dos documentos",
      description: "Texto do cabeçalho adicionado a novos documentos paginados e slides. Use inherit para o nome da marca da organização ou none para omiti-lo.",
    },
    "office.branding.slideTheme": {
      label: "Tema padrão dos slides",
      description: "Tema de fundo padrão das novas apresentações. Escolha light (claro), tinted (tom suave da marca) ou dark (escuro).",
      options: { "light": "Claro", "tinted": "Tonalizado", "dark": "Escuro" },
    },
    "office.branding.sheetHeaderStyle": {
      label: "Estilo das linhas de cabeçalho das planilhas",
      description: "Aplique a cor de destaque e a fonte da marca da organização às células de cabeçalho da linha 1 das novas planilhas e defina a cor das guias.",
    },
    "office.template.maxPictureMegabytes": {
      label: "Tamanho máximo das imagens por modelo (MB)",
      description: "Limite total de imagens de um modelo da organização em MB. O modelo incorpora as imagens ao conteúdo e o documento armazena cada uma duas vezes. Cada ocorrência conta. Acima do limite, a publicação é recusada. Por padrão, 50, como para um componente de arquivo.",
    },
    "office.worktree.staleResyncDays": {
      label: "Dias para ressincronizar uma árvore de trabalho inativa e enviar um lembrete",
      description: "Dias de espera para ressincronizar automaticamente com main uma árvore de trabalho de agente ainda não mesclada e enviar um lembrete P2 ao proprietário. O padrão de 7 dias segue os prazos publicados para controle de versão e solicitações de mesclagem.",
    },
    "office.worktree.staleDiscardDays": {
      label: "Dias para descartar uma árvore de trabalho inativa",
      description: "Dias para descartar automaticamente uma árvore de trabalho de agente não mesclada. O proprietário recebe um aviso, a auditoria é registrada e as alterações pendentes expiram conforme a política de retenção. O padrão de 30 dias segue os prazos publicados para controle de versão e solicitações de mesclagem.",
    },
  },
  "ru-RU": {
    "office.mention.quiet": {
      label: "Упоминания без уведомлений",
      description: "Отключить уведомления об упоминаниях в тексте и комментариях Office и о выборе людей и групп в умных таблицах.",
    },
    "exchange.clusterLicense": {
      label: "Лицензия сервера Office",
      description: "Администраторы развёртывания задают пару учётных данных лицензии Univer в настройках Univer Office. Данные хранятся в зашифрованном виде и применяются сразу без остановки сервиса.",
    },
    "exchange.automaticLicense": {
      label: "Автоматическое получение бесплатной лицензии",
      description: "Если лицензия сервера не настроена, запрашивать у Univer бесплатную лицензию и автоматически продлевать её. При отключении используется встроенная лицензия для разработки.",
    },
    "exchange.unitRuntime": {
      label: "Где обрабатываются документы",
      description: "Где служба совместной работы применяет изменения к открытым документам и где они читаются при экспорте. worker использует отдельные потоки, in-process — поток сервера.",
      options: { "worker": "Фоновый обработчик", "in-process": "Текущий процесс" },
    },
    "exchange.unitWorkers": {
      label: "Потоки обработки документов",
      description: "Число потоков обработки документов в режиме worker. При значении 0 служба совместной работы выбирает число по доступным процессорам и памяти.",
    },
    "features.worktree.enabled": {
      label: "Включить рабочие деревья",
      description: "Использовать рабочие деревья для проверки документов и политики ожидающих изменений агента. При отключении правки без обязательной проверки можно применить сразу, а требующие проверки блокируются. Существующие рабочие деревья остаются доступны без слияния.",
    },
    "office.generation.maxSlides": {
      label: "Слайды в сгенерированной презентации",
      description: "Число слайдов в создаваемой презентации. По умолчанию 20, максимум 30 — столько модель может полностью написать за один ответ. Ни Google, ни Microsoft не публикуют это число для своих продуктов.",
    },
    "office.generation.maxSources": {
      label: "Исходные документы в одном запросе",
      description: "Число документов, из которых модель может извлечь факты по одному запросу. По умолчанию 5, максимум 10. Ни Google, ни Microsoft не публикуют это число для своих продуктов.",
    },
    "office.generation.sourceCharacters": {
      label: "Прочитанные символы на источник",
      description: "Число символов из каждого документа, передаваемых модели. При частичном чтении пользователь получает уведомление. По умолчанию 16 000, столько Copilot читает в одном ответе инструмента.",
    },
    "office.branding.enabled": {
      label: "Применять фирменные настройки документов",
      description: "Автоматически применять шрифт, акцентный цвет, текст верхнего колонтитула и тему слайдов организации к новым документам, умным документам, таблицам и презентациям.",
    },
    "office.branding.useOrgBrand": {
      label: "Наследовать фирменный стиль организации",
      description: "Если в Office выбрано наследование, использовать шрифт по умолчанию, акцентный цвет и текст колонтитула из раздела «Аккаунт › Бренд».",
    },
    "office.branding.fontFamily": {
      label: "Шрифт документов по умолчанию",
      description: "Шрифт по умолчанию для новых документов, таблиц и презентаций. Выберите inherit для наследования из раздела «Аккаунт › Бренд».",
      options: { "inherit": "Наследовать шрифт организации", "Arial": "Arial", "Roboto": "Roboto", "DM Sans": "DM Sans", "Google Sans": "Google Sans", "Georgia": "Georgia", "Times New Roman": "Times New Roman", "Courier New": "Courier New", "Noto Sans SC": "Noto Sans SC" },
    },
    "office.branding.accentColor": {
      label: "Акцентный цвет документов по умолчанию",
      description: "Основной акцентный цвет (#rrggbb) для колонтитулов документов, заголовков таблиц, вкладок листов и тем слайдов. Задайте inherit для наследования из раздела «Аккаунт › Бренд».",
    },
    "office.branding.headerText": {
      label: "Текст колонтитула документа по умолчанию",
      description: "Текст верхнего колонтитула новых документов с разбивкой на страницы и слайдов. Значение inherit подставляет название бренда организации, none пропускает текст.",
    },
    "office.branding.slideTheme": {
      label: "Тема слайдов по умолчанию",
      description: "Фон слайдов новых презентаций по умолчанию. Варианты — light (светлый), tinted (светлый оттенок бренда) и dark (тёмный).",
      options: { "light": "Светлый", "tinted": "С оттенком", "dark": "Тёмный" },
    },
    "office.branding.sheetHeaderStyle": {
      label: "Стиль заголовков электронных таблиц",
      description: "Применить акцентный цвет и фирменный шрифт организации к ячейкам заголовков в строке 1 новых таблиц и задать цвет вкладок листов.",
    },
    "office.template.maxPictureMegabytes": {
      label: "Предельный объём изображений в шаблоне (MB)",
      description: "Общий объём изображений в шаблоне организации в MB. Шаблон хранит изображения в содержимом, а документ сохраняет каждое дважды. Учитывается каждое вхождение. При превышении лимита публикация запрещена. По умолчанию 50, как для части файла.",
    },
    "office.worktree.staleResyncDays": {
      label: "Срок до повторной синхронизации и напоминания об устаревшем рабочем дереве (дни)",
      description: "Через сколько дней несведённое рабочее дерево агента автоматически синхронизируется с main, а владелец получит напоминание P2. По умолчанию 7 дней согласно опубликованным срокам для систем контроля версий и запросов на слияние.",
    },
    "office.worktree.staleDiscardDays": {
      label: "Срок до удаления устаревшего рабочего дерева (дни)",
      description: "Через сколько дней автоматически удаляется рабочее дерево агента без слияния. Владелец получит уведомление, операция попадёт в журнал аудита, а изменения в ожидании утратят силу с учётом правил хранения. По умолчанию 30 дней согласно опубликованным срокам для систем контроля версий и запросов на слияние.",
    },
  },
  "pl-PL": {
    "office.mention.quiet": {
      label: "Ciche wzmianki",
      description: "Wycisz powiadomienia o wzmiankach w tekstach i komentarzach Office oraz o wyborze osób i grup w inteligentnych tabelach.",
    },
    "exchange.clusterLicense": {
      label: "Licencja serwera Office",
      description: "Administratorzy wdrożenia ustawiają parę danych uwierzytelniających licencji Univer w ustawieniach Univer Office. Dane są przechowywane w postaci zaszyfrowanej i stosowane od razu bez przestojów.",
    },
    "exchange.automaticLicense": {
      label: "Automatyczne uzyskiwanie bezpłatnej licencji",
      description: "Jeśli nie skonfigurowano licencji serwera, uzyskaj bezpłatną licencję od Univer i odnawiaj ją automatycznie. Wyłącz, aby używać dołączonej licencji deweloperskiej.",
    },
    "exchange.unitRuntime": {
      label: "Miejsce przetwarzania dokumentów",
      description: "Miejsce nanoszenia zmian w otwartych dokumentach przez usługę współpracy i odczytu przy eksporcie. worker używa osobnych wątków, a in-process wątku serwera.",
      options: { "worker": "Proces w tle", "in-process": "Bieżący proces" },
    },
    "exchange.unitWorkers": {
      label: "Wątki obsługi dokumentów",
      description: "Liczba wątków przetwarzających dokumenty w trybie worker. Wartość 0 pozwala usłudze współpracy dobrać ją na podstawie dostępnych procesorów i pamięci.",
    },
    "features.worktree.enabled": {
      label: "Włącz drzewa robocze",
      description: "Włącz drzewa robocze do sprawdzania dokumentów i obsługi zasad oczekujących zmian agenta. Po wyłączeniu zmiany bez obowiązkowego sprawdzenia mogą wejść w życie od razu, a pozostałe są blokowane. Istniejące drzewa pozostają dostępne bez scalania.",
    },
    "office.generation.maxSlides": {
      label: "Slajdy w wygenerowanej prezentacji",
      description: "Limit slajdów w generowanej prezentacji. Domyślnie 20, maksymalnie 30, czyli tyle, ile model może napisać w całości w jednej odpowiedzi. Ani Google, ani Microsoft nie podają tej liczby dla swoich produktów.",
    },
    "office.generation.maxSources": {
      label: "Dokumenty źródłowe na żądanie",
      description: "Liczba dokumentów, które można wskazać w jednym żądaniu, aby model wydobył z nich fakty. Domyślnie 5, maksymalnie 10. Ani Google, ani Microsoft nie podają tej liczby dla swoich produktów.",
    },
    "office.generation.sourceCharacters": {
      label: "Liczba znaków odczytywanych ze źródła",
      description: "Liczba znaków wysyłanych do modelu z każdego dokumentu. Użytkownik jest informowany o odczytaniu tylko części. Domyślnie 16 000, tyle co Copilot odczytuje z jednej odpowiedzi narzędzia.",
    },
    "office.branding.enabled": {
      label: "Stosuj domyślne ustawienia marki do dokumentów",
      description: "Automatycznie stosuj czcionkę, kolor akcentu, tekst nagłówka i motyw slajdów organizacji do nowych dokumentów, inteligentnych dokumentów, arkuszy i prezentacji.",
    },
    "office.branding.useOrgBrand": {
      label: "Dziedzicz ustawienia marki organizacji",
      description: "Gdy ustawienia Office są dziedziczone, pobierz domyślną czcionkę, kolor akcentu i tekst nagłówka z sekcji Konto › Marka.",
    },
    "office.branding.fontFamily": {
      label: "Domyślna czcionka dokumentów",
      description: "Domyślna czcionka nowych dokumentów, arkuszy i prezentacji. Wybierz inherit, aby użyć czcionki z sekcji Konto › Marka.",
      options: { "inherit": "Dziedzicz czcionkę organizacji", "Arial": "Arial", "Roboto": "Roboto", "DM Sans": "DM Sans", "Google Sans": "Google Sans", "Georgia": "Georgia", "Times New Roman": "Times New Roman", "Courier New": "Courier New", "Noto Sans SC": "Noto Sans SC" },
    },
    "office.branding.accentColor": {
      label: "Domyślny kolor akcentu dokumentów",
      description: "Główny kolor akcentu (#rrggbb) nagłówków dokumentów, nagłówków i kart arkuszy oraz motywów slajdów. Wpisz inherit, aby użyć koloru z sekcji Konto › Marka.",
    },
    "office.branding.headerText": {
      label: "Domyślny tekst nagłówka dokumentu",
      description: "Tekst nagłówka dodawany do nowych dokumentów z podziałem na strony i slajdów. Użyj inherit, aby wstawić nazwę marki organizacji, lub none, aby ją pominąć.",
    },
    "office.branding.slideTheme": {
      label: "Domyślny motyw slajdów",
      description: "Domyślny motyw tła slajdów w nowych prezentacjach. Wybierz light (jasny), tinted (delikatny kolor marki) lub dark (ciemny).",
      options: { "light": "Jasny", "tinted": "Barwiony", "dark": "Ciemny" },
    },
    "office.branding.sheetHeaderStyle": {
      label: "Styl wierszy nagłówka arkusza",
      description: "Zastosuj kolor akcentu i czcionkę marki organizacji do komórek nagłówka w wierszu 1 nowych arkuszy oraz ustaw kolor kart.",
    },
    "office.template.maxPictureMegabytes": {
      label: "Limit rozmiaru obrazów w szablonie (MB)",
      description: "Łączny limit obrazów w szablonie organizacji w MB. Szablon przechowuje obrazy w treści, a dokument zapisuje każdy dwukrotnie. Liczy się każde wystąpienie. Powyżej limitu publikacja jest odrzucana. Domyślnie 50, jak dla części pliku.",
    },
    "office.worktree.staleResyncDays": {
      label: "Dni do ponownej synchronizacji i przypomnienia o nieaktualnym drzewie roboczym",
      description: "Liczba dni przed automatyczną synchronizacją niescalonego drzewa roboczego agenta z main i wysłaniem właścicielowi przypomnienia P2. Domyślne 7 dni odpowiada opublikowanym terminom dla kontroli wersji i żądań scalenia.",
    },
    "office.worktree.staleDiscardDays": {
      label: "Dni do odrzucenia nieaktualnego drzewa roboczego",
      description: "Liczba dni do automatycznego odrzucenia niescalonego drzewa roboczego agenta. Właściciel otrzyma powiadomienie, operacja trafi do dziennika audytu, a oczekujące zmiany wygasną zgodnie z zasadami przechowywania. Domyślne 30 dni odpowiada opublikowanym terminom dla kontroli wersji i żądań scalenia.",
    },
  },
  "sk-SK": {
    "office.mention.quiet": {
      label: "Tiché zmienky",
      description: "Stlmte upozornenia na zmienky v texte a komentároch Office a na výber ľudí a skupín v inteligentných tabuľkách.",
    },
    "exchange.clusterLicense": {
      label: "Licencia servera Office",
      description: "Správcovia nasadenia nastavia dvojicu prihlasovacích údajov licencie Univer v nastaveniach Univer Office. Údaje sa uložia zašifrované a použijú sa ihneď bez výpadku.",
    },
    "exchange.automaticLicense": {
      label: "Automatické získanie bezplatnej licencie",
      description: "Ak licencia servera nie je nastavená, vyžiadajte si od Univer bezplatnú licenciu a automaticky ju obnovujte. Po vypnutí sa použije dodaná vývojárska licencia.",
    },
    "exchange.unitRuntime": {
      label: "Miesto spracovania dokumentov",
      description: "Kde služba spolupráce upravuje otvorené dokumenty a kde sa čítajú pri exporte. worker používa samostatné vlákna, in-process vlákno servera.",
      options: { "worker": "Spracovanie na pozadí", "in-process": "Aktuálny proces" },
    },
    "exchange.unitWorkers": {
      label: "Vlákna na spracovanie dokumentov",
      description: "Počet vlákien na spracovanie dokumentov v režime worker. Pri hodnote 0 ho služba spolupráce zvolí podľa dostupných procesorov a pamäte.",
    },
    "features.worktree.enabled": {
      label: "Povoliť pracovné stromy",
      description: "Povoľte pracovné stromy na kontrolu dokumentov a pravidlá čakajúcich zmien agenta. Po vypnutí sa zmeny bez povinnej kontroly môžu použiť priamo a zmeny vyžadujúce kontrolu sa zablokujú. Existujúce stromy zostanú dostupné bez zlúčenia.",
    },
    "office.generation.maxSlides": {
      label: "Počet snímok vo vygenerovanej prezentácii",
      description: "Limit snímok vo vygenerovanej prezentácii. Predvolene 20, najviac 30, teda toľko, koľko model dokáže celé napísať v jednej odpovedi. Google ani Microsoft tento údaj pre svoje produkty nezverejňujú.",
    },
    "office.generation.maxSources": {
      label: "Zdrojové dokumenty na požiadavku",
      description: "Počet dokumentov, z ktorých môže model získať fakty v jednej požiadavke. Predvolene 5, najviac 10. Google ani Microsoft tento údaj pre svoje produkty nezverejňujú.",
    },
    "office.generation.sourceCharacters": {
      label: "Počet znakov načítaných z každého zdroja",
      description: "Počet znakov z každého dokumentu odoslaných modelu. Používateľ dostane upozornenie, ak sa prečíta iba časť. Predvolene 16 000, toľko ako Copilot prečíta z jednej odpovede nástroja.",
    },
    "office.branding.enabled": {
      label: "Použiť predvolené nastavenia značky na dokumenty",
      description: "Na nové dokumenty, inteligentné dokumenty, tabuľky a prezentácie automaticky použite písmo, farbu zvýraznenia, text hlavičky a motív snímok organizácie.",
    },
    "office.branding.useOrgBrand": {
      label: "Zdediť nastavenia značky organizácie",
      description: "Ak Office dedí hodnoty, prevezmite predvolené písmo, farbu zvýraznenia a text hlavičky z časti Účet › Značka.",
    },
    "office.branding.fontFamily": {
      label: "Predvolené písmo dokumentov",
      description: "Predvolené písmo nových dokumentov, tabuliek a prezentácií. Výberom inherit použijete písmo z časti Účet › Značka.",
      options: { "inherit": "Zdediť písmo organizácie", "Arial": "Arial", "Roboto": "Roboto", "DM Sans": "DM Sans", "Google Sans": "Google Sans", "Georgia": "Georgia", "Times New Roman": "Times New Roman", "Courier New": "Courier New", "Noto Sans SC": "Noto Sans SC" },
    },
    "office.branding.accentColor": {
      label: "Predvolená farba zvýraznenia dokumentov",
      description: "Hlavná farba zvýraznenia (#rrggbb) hlavičiek dokumentov, hlavičiek a kariet hárkov a motívov snímok. Hodnota inherit prevezme farbu z časti Účet › Značka.",
    },
    "office.branding.headerText": {
      label: "Predvolený text hlavičky dokumentu",
      description: "Text hlavičky nových stránkovaných dokumentov a snímok. Hodnota inherit vloží názov značky organizácie a none ho vynechá.",
    },
    "office.branding.slideTheme": {
      label: "Predvolený motív snímok",
      description: "Predvolené pozadie snímok nových prezentácií. Vyberte light (svetlé), tinted (jemný odtieň značky) alebo dark (tmavé).",
      options: { "light": "Svetlé", "tinted": "Tónované", "dark": "Tmavé" },
    },
    "office.branding.sheetHeaderStyle": {
      label: "Štýl riadkov hlavičky tabuľky",
      description: "Na bunky hlavičky v riadku 1 nových tabuliek použite farbu zvýraznenia a písmo značky organizácie a nastavte farbu kariet hárkov.",
    },
    "office.template.maxPictureMegabytes": {
      label: "Limit veľkosti obrázkov v šablóne (MB)",
      description: "Celkový limit obrázkov v šablóne organizácie v MB. Šablóna ukladá obrázky v obsahu a dokument ukladá každý dvakrát. Počíta sa každý výskyt. Po prekročení limitu sa šablóna nezverejní. Predvolene 50 ako pre časť súboru.",
    },
    "office.worktree.staleResyncDays": {
      label: "Počet dní do opätovnej synchronizácie a pripomenutia zastaraného pracovného stromu",
      description: "Počet dní pred automatickou synchronizáciou nezlúčeného pracovného stromu agenta s main a odoslaním pripomenutia P2 vlastníkovi. Predvolených 7 dní vychádza zo zverejnených lehôt pre správu verzií a žiadosti o zlúčenie.",
    },
    "office.worktree.staleDiscardDays": {
      label: "Počet dní do zahodenia zastaraného pracovného stromu",
      description: "Počet dní do automatického zahodenia nezlúčeného pracovného stromu agenta. Vlastník dostane upozornenie, vytvorí sa záznam auditu a čakajúce zmeny vypršia v súlade s pravidlami uchovávania. Predvolených 30 dní vychádza zo zverejnených lehôt pre správu verzií a žiadosti o zlúčenie.",
    },
  },
  "id-ID": {
    "office.mention.quiet": {
      label: "Sebutan tanpa notifikasi",
      description: "Bisukan notifikasi sebutan dalam teks dan komentar Office serta pemilihan orang dan grup di tabel cerdas.",
    },
    "exchange.clusterLicense": {
      label: "Lisensi server Office",
      description: "Administrator penerapan menetapkan pasangan kredensial lisensi Univer di setelan Univer Office. Kredensial disimpan terenkripsi dan langsung diterapkan tanpa menghentikan layanan.",
    },
    "exchange.automaticLicense": {
      label: "Dapatkan lisensi gratis secara otomatis",
      description: "Jika lisensi server belum diatur, minta lisensi gratis dari Univer dan perpanjang secara otomatis. Nonaktifkan untuk memakai lisensi pengembangan bawaan.",
    },
    "exchange.unitRuntime": {
      label: "Lokasi pemrosesan dokumen",
      description: "Tempat layanan kolaborasi menerapkan perubahan pada dokumen terbuka dan membacanya saat ekspor. worker memakai utas terpisah, sedangkan in-process memakai utas server sendiri.",
      options: { "worker": "Pemroses latar belakang", "in-process": "Proses saat ini" },
    },
    "exchange.unitWorkers": {
      label: "Utas pemrosesan dokumen",
      description: "Jumlah utas pemrosesan dokumen dalam mode worker. Jika 0, layanan kolaborasi memilih berdasarkan prosesor dan memori yang tersedia.",
    },
    "features.worktree.enabled": {
      label: "Aktifkan pohon kerja",
      description: "Aktifkan pohon kerja untuk peninjauan dokumen dan kebijakan perubahan tertunda agen. Jika nonaktif, perubahan tanpa kewajiban peninjauan dapat langsung berlaku dan perubahan yang memerlukan peninjauan diblokir. Pohon yang ada tetap tersedia tanpa penggabungan.",
    },
    "office.generation.maxSlides": {
      label: "Slide per presentasi yang dibuat",
      description: "Batas slide per presentasi yang dibuat. Defaultnya 20, maksimal 30, sebanyak yang dapat ditulis lengkap oleh model dalam satu jawaban. Google dan Microsoft tidak memublikasikan angka ini untuk produk mereka.",
    },
    "office.generation.maxSources": {
      label: "Dokumen sumber per permintaan",
      description: "Jumlah dokumen yang dapat ditentukan per permintaan agar model mengambil fakta. Defaultnya 5, maksimal 10. Google dan Microsoft tidak memublikasikan angka ini untuk produk mereka.",
    },
    "office.generation.sourceCharacters": {
      label: "Karakter yang dibaca per sumber",
      description: "Jumlah karakter setiap dokumen sumber yang dikirim ke model. Pengguna diberi tahu jika hanya sebagian yang dibaca. Defaultnya 16.000, sebanyak yang dibaca Copilot dari satu respons alat.",
    },
    "office.branding.enabled": {
      label: "Terapkan standar merek pada dokumen",
      description: "Terapkan font, warna aksen, teks header, dan tema slide organisasi secara otomatis pada dokumen, dokumen cerdas, spreadsheet, dan presentasi baru.",
    },
    "office.branding.useOrgBrand": {
      label: "Warisi merek organisasi",
      description: "Jika Office diatur untuk mewarisi nilai, ambil font default, warna aksen, dan teks header dari Akun › Merek.",
    },
    "office.branding.fontFamily": {
      label: "Font dokumen default",
      description: "Font default untuk dokumen, spreadsheet, dan presentasi baru. Pilih inherit untuk mengikuti Akun › Merek.",
      options: { "inherit": "Warisi font organisasi", "Arial": "Arial", "Roboto": "Roboto", "DM Sans": "DM Sans", "Google Sans": "Google Sans", "Georgia": "Georgia", "Times New Roman": "Times New Roman", "Courier New": "Courier New", "Noto Sans SC": "Noto Sans SC" },
    },
    "office.branding.accentColor": {
      label: "Warna aksen dokumen default",
      description: "Warna aksen utama (#rrggbb) untuk header dokumen, header dan tab sheet, serta tema slide. Gunakan inherit untuk mengikuti warna di Akun › Merek.",
    },
    "office.branding.headerText": {
      label: "Teks header dokumen default",
      description: "Teks header yang ditambahkan ke dokumen berhalaman dan slide baru. Gunakan inherit untuk nama merek organisasi atau none untuk mengosongkannya.",
    },
    "office.branding.slideTheme": {
      label: "Tema slide default",
      description: "Tema latar slide default untuk presentasi baru. Pilih light (terang), tinted (warna merek lembut), atau dark (gelap).",
      options: { "light": "Terang", "tinted": "Berwarna lembut", "dark": "Gelap" },
    },
    "office.branding.sheetHeaderStyle": {
      label: "Gaya baris header spreadsheet",
      description: "Terapkan warna aksen dan font merek organisasi pada sel header baris 1 di spreadsheet baru dan atur warna tab sheet.",
    },
    "office.template.maxPictureMegabytes": {
      label: "Ukuran maksimum gambar per templat (MB)",
      description: "Batas total gambar dalam templat organisasi dalam MB. Templat menyimpan gambar dalam konten dan dokumen menyimpan setiap gambar dua kali. Setiap kemunculan dihitung. Publikasi ditolak jika melebihi batas. Defaultnya 50, sama dengan batas bagian file.",
    },
    "office.worktree.staleResyncDays": {
      label: "Jeda sinkronisasi ulang dan pengingat pohon kerja usang (hari)",
      description: "Jumlah hari sebelum pohon kerja agen yang belum digabung disinkronkan ulang otomatis dengan main dan pengingat P2 dikirim kepada pemilik. Default 7 hari mengikuti tenggat yang dipublikasikan untuk kontrol versi dan permintaan penggabungan.",
    },
    "office.worktree.staleDiscardDays": {
      label: "Jeda membuang pohon kerja usang (hari)",
      description: "Jumlah hari sebelum pohon kerja agen yang belum digabung dibuang otomatis. Pemilik diberi tahu, tindakan dicatat dalam audit, dan perubahan tertunda kedaluwarsa sesuai kebijakan retensi. Default 30 hari mengikuti tenggat yang dipublikasikan untuk kontrol versi dan permintaan penggabungan.",
    },
  },
  "vi-VN": {
    "office.mention.quiet": {
      label: "Lượt nhắc không thông báo",
      description: "Tắt thông báo khi nhắc đến ai đó trong văn bản và bình luận Office hoặc khi chọn người và nhóm trong bảng thông minh.",
    },
    "exchange.clusterLicense": {
      label: "Giấy phép máy chủ Office",
      description: "Quản trị viên triển khai đặt cặp thông tin xác thực giấy phép Univer trong phần cài đặt Univer Office. Thông tin được lưu ở dạng mã hóa và áp dụng ngay mà không gián đoạn dịch vụ.",
    },
    "exchange.automaticLicense": {
      label: "Tự động lấy giấy phép miễn phí",
      description: "Khi chưa định cấu hình giấy phép máy chủ, hãy yêu cầu giấy phép miễn phí từ Univer và tự động gia hạn. Tắt để dùng giấy phép phát triển đi kèm.",
    },
    "exchange.unitRuntime": {
      label: "Nơi xử lý tài liệu",
      description: "Nơi dịch vụ cộng tác áp dụng thay đổi cho tài liệu đang mở và đọc tài liệu khi xuất. worker dùng các luồng riêng, in-process dùng luồng của máy chủ.",
      options: { "worker": "Trình xử lý nền", "in-process": "Tiến trình hiện tại" },
    },
    "exchange.unitWorkers": {
      label: "Số luồng xử lý tài liệu",
      description: "Số luồng xử lý tài liệu ở chế độ worker. Với 0, dịch vụ cộng tác tự chọn theo bộ xử lý và bộ nhớ hiện có.",
    },
    "features.worktree.enabled": {
      label: "Bật cây làm việc",
      description: "Bật cây làm việc để duyệt tài liệu và áp dụng chính sách thay đổi đang chờ của tác nhân. Khi tắt, thay đổi không bắt buộc duyệt có thể áp dụng ngay, còn thay đổi cần duyệt sẽ bị chặn. Cây hiện có vẫn truy cập được nhưng không thể hợp nhất.",
    },
    "office.generation.maxSlides": {
      label: "Số trang chiếu trong mỗi bản trình bày được tạo",
      description: "Giới hạn số trang chiếu mỗi bản trình bày được tạo. Mặc định là 20, tối đa 30, bằng số trang mô hình có thể viết trọn vẹn trong một câu trả lời. Cả Google và Microsoft đều không công bố con số này cho sản phẩm của mình.",
    },
    "office.generation.maxSources": {
      label: "Số tài liệu nguồn mỗi yêu cầu",
      description: "Số tài liệu có thể chỉ định trong một yêu cầu để mô hình trích xuất thông tin thực tế. Mặc định là 5, tối đa 10. Cả Google và Microsoft đều không công bố con số này cho sản phẩm của mình.",
    },
    "office.generation.sourceCharacters": {
      label: "Số ký tự đọc từ mỗi nguồn",
      description: "Số ký tự gửi đến mô hình từ mỗi tài liệu nguồn. Người dùng được thông báo nếu chỉ đọc một phần. Mặc định là 16.000, bằng số ký tự Copilot đọc từ một phản hồi của công cụ.",
    },
    "office.branding.enabled": {
      label: "Áp dụng mặc định thương hiệu cho tài liệu",
      description: "Tự động áp dụng phông chữ, màu nhấn, nội dung đầu trang và chủ đề trang chiếu của tổ chức cho tài liệu, tài liệu thông minh, bảng tính và bản trình bày mới.",
    },
    "office.branding.useOrgBrand": {
      label: "Kế thừa thương hiệu của tổ chức",
      description: "Khi Office được đặt để kế thừa, lấy phông chữ mặc định, màu nhấn và nội dung đầu trang từ Tài khoản › Thương hiệu.",
    },
    "office.branding.fontFamily": {
      label: "Phông chữ mặc định của tài liệu",
      description: "Phông chữ mặc định cho tài liệu, bảng tính và bản trình bày mới. Chọn inherit để dùng phông từ Tài khoản › Thương hiệu.",
      options: { "inherit": "Kế thừa phông chữ của tổ chức", "Arial": "Arial", "Roboto": "Roboto", "DM Sans": "DM Sans", "Google Sans": "Google Sans", "Georgia": "Georgia", "Times New Roman": "Times New Roman", "Courier New": "Courier New", "Noto Sans SC": "Noto Sans SC" },
    },
    "office.branding.accentColor": {
      label: "Màu nhấn mặc định của tài liệu",
      description: "Màu nhấn chính (#rrggbb) cho đầu trang tài liệu, tiêu đề và thẻ trang tính cùng chủ đề trang chiếu. Dùng inherit để lấy màu từ Tài khoản › Thương hiệu.",
    },
    "office.branding.headerText": {
      label: "Văn bản đầu trang mặc định của tài liệu",
      description: "Văn bản đầu trang thêm vào tài liệu phân trang và trang chiếu mới. Dùng inherit để lấy tên thương hiệu của tổ chức hoặc none để bỏ qua.",
    },
    "office.branding.slideTheme": {
      label: "Chủ đề trang chiếu mặc định",
      description: "Chủ đề nền trang chiếu mặc định cho bản trình bày mới. Chọn light (sáng), tinted (tông màu thương hiệu nhạt) hoặc dark (tối).",
      options: { "light": "Sáng", "tinted": "Tông nhạt", "dark": "Tối" },
    },
    "office.branding.sheetHeaderStyle": {
      label: "Kiểu hàng tiêu đề bảng tính",
      description: "Áp dụng màu nhấn và phông chữ thương hiệu của tổ chức cho ô tiêu đề ở hàng 1 trong bảng tính mới và đặt màu thẻ trang tính.",
    },
    "office.template.maxPictureMegabytes": {
      label: "Dung lượng ảnh tối đa mỗi mẫu (MB)",
      description: "Giới hạn tổng dung lượng ảnh trong mẫu của tổ chức tính bằng MB. Mẫu lưu ảnh trong nội dung và tài liệu lưu mỗi ảnh hai lần. Mỗi lần xuất hiện đều được tính. Mẫu vượt giới hạn không thể xuất bản. Mặc định là 50, bằng giới hạn cho một thành phần tệp.",
    },
    "office.worktree.staleResyncDays": {
      label: "Số ngày trước khi đồng bộ lại và nhắc về cây làm việc cũ",
      description: "Số ngày chờ trước khi tự động đồng bộ lại cây làm việc chưa hợp nhất của tác nhân với main và gửi lời nhắc P2 cho chủ sở hữu. Mặc định 7 ngày theo thời hạn công bố cho hệ thống quản lý phiên bản và yêu cầu hợp nhất.",
    },
    "office.worktree.staleDiscardDays": {
      label: "Số ngày trước khi loại bỏ cây làm việc cũ",
      description: "Số ngày trước khi tự động loại bỏ cây làm việc chưa hợp nhất của tác nhân. Hệ thống thông báo cho chủ sở hữu, ghi nhật ký kiểm tra và cho thay đổi đang chờ hết hạn theo chính sách lưu giữ. Mặc định 30 ngày theo thời hạn công bố cho quản lý phiên bản và yêu cầu hợp nhất.",
    },
  },
  "ar-SA": {
    "office.mention.quiet": {
      label: "إشارات صامتة",
      description: "اكتم إشعارات الإشارات في نصوص Office وتعليقاتها وإشعارات اختيار الأشخاص والمجموعات في الجداول الذكية.",
    },
    "exchange.clusterLicense": {
      label: "ترخيص خادم Office",
      description: "يضبط مسؤولو النشر زوج بيانات اعتماد ترخيص Univer في إعدادات Univer Office. تُحفظ البيانات مشفّرة وتُطبَّق فورًا دون انقطاع الخدمة.",
    },
    "exchange.automaticLicense": {
      label: "الحصول على ترخيص مجاني تلقائيًا",
      description: "عند عدم إعداد ترخيص للخادم، اطلب ترخيصًا مجانيًا من Univer وجدّده تلقائيًا. عطّل الخيار لاستخدام ترخيص التطوير المرفق.",
    },
    "exchange.unitRuntime": {
      label: "مكان معالجة المستندات",
      description: "مكان تطبيق خدمة التعاون للتغييرات على المستندات المفتوحة وقراءتها عند التصدير. يستخدم worker سلاسل تنفيذ مستقلة ويستخدم in-process سلسلة تنفيذ الخادم نفسها.",
      options: { "worker": "معالج في الخلفية", "in-process": "العملية الحالية" },
    },
    "exchange.unitWorkers": {
      label: "عدد سلاسل معالجة المستندات",
      description: "عدد سلاسل معالجة المستندات في وضع worker. عند ضبطه على 0، تختار خدمة التعاون العدد حسب المعالجات والذاكرة المتاحة.",
    },
    "features.worktree.enabled": {
      label: "تفعيل أشجار العمل",
      description: "فعّل أشجار العمل لمراجعة المستندات وتطبيق سياسة تغييرات الوكيل المعلّقة. عند التعطيل يمكن تطبيق التعديلات التي لا تتطلب مراجعة مباشرةً وتُحظر التعديلات التي تتطلبها. تظل الأشجار الحالية متاحة دون دمج.",
    },
    "office.generation.maxSlides": {
      label: "عدد الشرائح في العرض التقديمي المُنشأ",
      description: "حد الشرائح في كل عرض تقديمي مُنشأ. القيمة الافتراضية 20 والحد الأقصى 30، وهو عدد الشرائح التي يستطيع النموذج كتابتها كاملة في رد واحد. لا تنشر Google ولا Microsoft هذا الرقم لمنتجاتهما.",
    },
    "office.generation.maxSources": {
      label: "عدد المستندات المصدر في الطلب الواحد",
      description: "عدد المستندات التي يمكن تحديدها في طلب واحد ليستخلص النموذج منها الحقائق. القيمة الافتراضية 5 والحد الأقصى 10. لا تنشر Google ولا Microsoft هذا الرقم لمنتجاتهما.",
    },
    "office.generation.sourceCharacters": {
      label: "عدد الأحرف المقروءة من كل مصدر",
      description: "عدد الأحرف المُرسلة إلى النموذج من كل مستند مصدر. يُبلَّغ المستخدم إذا قُرئ جزء فقط. القيمة الافتراضية 16,000، وهو ما يقرؤه Copilot من رد واحد للأداة.",
    },
    "office.branding.enabled": {
      label: "تطبيق إعدادات العلامة التجارية الافتراضية على المستندات",
      description: "طبّق تلقائيًا خط المؤسسة ولون التمييز ونص الرأس ومظهر الشرائح على المستندات والمستندات الذكية وجداول البيانات والعروض التقديمية الجديدة.",
    },
    "office.branding.useOrgBrand": {
      label: "وراثة إعدادات علامة المؤسسة التجارية",
      description: "عند اختيار الوراثة في Office، استخدم الخط الافتراضي ولون التمييز ونص رأس المستند من «الحساب › العلامة التجارية».",
    },
    "office.branding.fontFamily": {
      label: "خط المستند الافتراضي",
      description: "الخط الافتراضي للمستندات وجداول البيانات والعروض التقديمية الجديدة. اختر inherit لاستخدام الخط من «الحساب › العلامة التجارية».",
      options: { "inherit": "وراثة خط المؤسسة", "Arial": "Arial", "Roboto": "Roboto", "DM Sans": "DM Sans", "Google Sans": "Google Sans", "Georgia": "Georgia", "Times New Roman": "Times New Roman", "Courier New": "Courier New", "Noto Sans SC": "Noto Sans SC" },
    },
    "office.branding.accentColor": {
      label: "لون تمييز المستند الافتراضي",
      description: "لون التمييز الرئيسي (#rrggbb) لرؤوس المستندات ورؤوس جداول البيانات وعلامات تبويب الأوراق ومظاهر الشرائح. استخدم inherit لأخذ اللون من «الحساب › العلامة التجارية».",
    },
    "office.branding.headerText": {
      label: "نص رأس المستند الافتراضي",
      description: "نص الرأس المضاف إلى المستندات المقسّمة إلى صفحات والشرائح الجديدة. استخدم inherit لأخذ اسم علامة المؤسسة التجارية أو none لحذفه.",
    },
    "office.branding.slideTheme": {
      label: "مظهر الشرائح الافتراضي",
      description: "مظهر خلفية الشرائح الافتراضي للعروض الجديدة. اختر light (فاتح) أو tinted (درجة خفيفة من لون العلامة) أو dark (داكن).",
      options: { "light": "فاتح", "tinted": "ملوّن بخفة", "dark": "داكن" },
    },
    "office.branding.sheetHeaderStyle": {
      label: "نمط صفوف عناوين جداول البيانات",
      description: "طبّق لون التمييز وخط علامة المؤسسة على خلايا العنوان في الصف 1 من جداول البيانات الجديدة وحدّد لون علامات تبويب الأوراق.",
    },
    "office.template.maxPictureMegabytes": {
      label: "الحد الأقصى لحجم الصور في القالب (MB)",
      description: "حد حجم الصور في قالب المؤسسة بوحدة MB. يخزّن القالب الصور ضمن المحتوى ويحتفظ المستند بكل صورة مرتين، فتُحسب كل مرة تظهر فيها. يُرفض النشر عند تجاوز الحد. القيمة الافتراضية 50، مثل حد مكوّن الملف.",
    },
    "office.worktree.staleResyncDays": {
      label: "مهلة إعادة مزامنة شجرة العمل القديمة والتذكير بها (أيام)",
      description: "عدد الأيام قبل إعادة مزامنة شجرة عمل الوكيل غير المدمجة تلقائيًا مع main وإرسال تذكير P2 للمالك. المهلة الافتراضية 7 أيام وفق المدد المنشورة للتحكم في الإصدارات وطلبات الدمج.",
    },
    "office.worktree.staleDiscardDays": {
      label: "مهلة تجاهل شجرة العمل القديمة (أيام)",
      description: "عدد الأيام قبل تجاهل شجرة عمل الوكيل غير المدمجة تلقائيًا. يُخطَر المالك وتُسجّل العملية للتدقيق وتنتهي صلاحية التغييرات المعلّقة وفق سياسة الاحتفاظ. المهلة الافتراضية 30 يومًا وفق المدد المنشورة للتحكم في الإصدارات وطلبات الدمج.",
    },
  },
  "fa-IR": {
    "office.mention.quiet": {
      label: "اشاره‌های بی‌صدا",
      description: "اعلان اشاره‌ها در متن و نظرهای Office و انتخاب افراد و گروه‌ها در جدول‌های هوشمند را بی‌صدا کنید.",
    },
    "exchange.clusterLicense": {
      label: "مجوز سرور Office",
      description: "مدیران استقرار جفت اطلاعات اعتبارسنجی مجوز Univer را در تنظیمات Univer Office تعیین می‌کنند. این اطلاعات به‌صورت رمزگذاری‌شده ذخیره و بی‌درنگ بدون توقف سرویس اعمال می‌شود.",
    },
    "exchange.automaticLicense": {
      label: "دریافت خودکار مجوز رایگان",
      description: "اگر مجوز سرور تنظیم نشده است، از Univer مجوز رایگان بگیرید و آن را خودکار تمدید کنید. با خاموش کردن این گزینه مجوز توسعه همراه نرم‌افزار استفاده می‌شود.",
    },
    "exchange.unitRuntime": {
      label: "محل پردازش اسناد",
      description: "جایی که سرویس همکاری تغییرات را روی اسناد باز اعمال می‌کند و اسناد هنگام خروجی گرفتن خوانده می‌شوند. worker از رشته‌های جداگانه و in-process از رشته خود سرور استفاده می‌کند.",
      options: { "worker": "پردازشگر پس‌زمینه", "in-process": "فرایند جاری" },
    },
    "exchange.unitWorkers": {
      label: "تعداد رشته‌های پردازش اسناد",
      description: "تعداد رشته‌های پردازش اسناد در حالت worker. با مقدار 0، سرویس همکاری بر اساس پردازنده‌ها و حافظه موجود تصمیم می‌گیرد.",
    },
    "features.worktree.enabled": {
      label: "فعال‌سازی درخت‌های کاری",
      description: "درخت‌های کاری را برای بازبینی اسناد و سیاست تغییرات در انتظار عامل فعال کنید. در حالت خاموش، ویرایش‌های بدون نیاز به بازبینی می‌توانند مستقیم اعمال شوند و ویرایش‌های نیازمند بازبینی مسدود می‌شوند. درخت‌های موجود بدون امکان ادغام در دسترس می‌مانند.",
    },
    "office.generation.maxSlides": {
      label: "تعداد اسلایدهای هر ارائه تولیدشده",
      description: "سقف تعداد اسلایدها در هر ارائه تولیدشده. پیش‌فرض 20 و حداکثر 30 است، یعنی تعدادی که مدل در یک پاسخ به‌طور کامل می‌نویسد. Google و Microsoft این عدد را برای محصولات خود منتشر نکرده‌اند.",
    },
    "office.generation.maxSources": {
      label: "تعداد اسناد منبع در هر درخواست",
      description: "تعداد اسنادی که می‌توان در هر درخواست برای استخراج واقعیت‌ها توسط مدل مشخص کرد. پیش‌فرض 5 و حداکثر 10 است. Google و Microsoft این عدد را برای محصولات خود منتشر نکرده‌اند.",
    },
    "office.generation.sourceCharacters": {
      label: "تعداد نویسه‌های خوانده‌شده از هر منبع",
      description: "تعداد نویسه‌هایی که از هر سند منبع به مدل فرستاده می‌شود. در صورت خواندن بخشی از سند، به کاربر اطلاع داده می‌شود. مقدار پیش‌فرض 16٬000 است، برابر با تعدادی که Copilot از یک پاسخ ابزار می‌خواند.",
    },
    "office.branding.enabled": {
      label: "اعمال پیش‌فرض‌های برند روی اسناد",
      description: "قلم، رنگ تأکیدی، متن سربرگ و زمینه اسلاید سازمان را خودکار روی اسناد، اسناد هوشمند، صفحه‌گسترده‌ها و ارائه‌های جدید اعمال کنید.",
    },
    "office.branding.useOrgBrand": {
      label: "ارث‌بری از برند سازمان",
      description: "هنگام انتخاب ارث‌بری در Office، قلم پیش‌فرض، رنگ تأکیدی و متن سربرگ را از «حساب › برند» بگیرید.",
    },
    "office.branding.fontFamily": {
      label: "قلم پیش‌فرض سند",
      description: "قلم پیش‌فرض اسناد، صفحه‌گسترده‌ها و ارائه‌های جدید. برای استفاده از قلم «حساب › برند» گزینه inherit را انتخاب کنید.",
      options: { "inherit": "ارث‌بری از قلم سازمان", "Arial": "Arial", "Roboto": "Roboto", "DM Sans": "DM Sans", "Google Sans": "Google Sans", "Georgia": "Georgia", "Times New Roman": "Times New Roman", "Courier New": "Courier New", "Noto Sans SC": "Noto Sans SC" },
    },
    "office.branding.accentColor": {
      label: "رنگ تأکیدی پیش‌فرض سند",
      description: "رنگ تأکیدی اصلی (#rrggbb) برای سربرگ سند، سرستون‌ها و زبانه‌های برگه و زمینه اسلاید. با مقدار inherit رنگ «حساب › برند» اعمال می‌شود.",
    },
    "office.branding.headerText": {
      label: "متن پیش‌فرض سربرگ سند",
      description: "متن سربرگ که به سندهای صفحه‌بندی‌شده و اسلایدهای جدید افزوده می‌شود. برای نام برند سازمان از inherit و برای خالی گذاشتن از none استفاده کنید.",
    },
    "office.branding.slideTheme": {
      label: "زمینه پیش‌فرض اسلاید",
      description: "زمینه پیش‌فرض اسلایدهای ارائه‌های جدید. یکی از گزینه‌های light (روشن)، tinted (رنگ ملایم برند) یا dark (تیره) را انتخاب کنید.",
      options: { "light": "روشن", "tinted": "رنگی ملایم", "dark": "تیره" },
    },
    "office.branding.sheetHeaderStyle": {
      label: "سبک ردیف‌های سرستون صفحه‌گسترده",
      description: "رنگ تأکیدی و قلم برند سازمان را روی سلول‌های سرستون ردیف 1 در صفحه‌گسترده‌های جدید اعمال کنید و رنگ زبانه‌های برگه را تنظیم کنید.",
    },
    "office.template.maxPictureMegabytes": {
      label: "حداکثر حجم تصاویر هر الگو (MB)",
      description: "سقف مجموع تصاویر هر الگوی سازمان بر حسب MB. الگو تصاویر را در محتوا نگه می‌دارد و سند هر تصویر را دو بار ذخیره می‌کند. هر بار درج تصویر به حساب می‌آید. انتشار الگوی بزرگ‌تر رد می‌شود. پیش‌فرض 50 و برابر سقف یک جزء فایل است.",
    },
    "office.worktree.staleResyncDays": {
      label: "مهلت همگام‌سازی دوباره و یادآوری درخت کاری قدیمی (روز)",
      description: "تعداد روزها تا همگام‌سازی خودکار دوباره درخت کاری ادغام‌نشده عامل با main و ارسال یادآوری P2 به مالک. پیش‌فرض 7 روز و مطابق مهلت‌های منتشرشده برای کنترل نسخه و درخواست ادغام است.",
    },
    "office.worktree.staleDiscardDays": {
      label: "مهلت کنار گذاشتن درخت کاری قدیمی (روز)",
      description: "تعداد روزها تا کنار گذاشتن خودکار درخت کاری ادغام‌نشده عامل. به مالک اطلاع داده می‌شود، عملیات در گزارش ممیزی ثبت می‌شود و تغییرات در انتظار طبق سیاست نگهداری منقضی می‌شوند. پیش‌فرض 30 روز و مطابق مهلت‌های منتشرشده برای کنترل نسخه و درخواست ادغام است.",
    },
  },
} satisfies Record<string, typeof zhCN>;
