import zhCN from "./settings.zh-CN.ts";

export default {
  "zh-CN": zhCN,
  "zh-TW": {
    "automation.aiStepsPerRun": {
      label: "每次執行的 AI 步驟數",
      description: "每次執行的 AI 步驟（提問、擷取、摘要、分類、撰寫、判斷）數上限。目前沒有公開的預設值，設為 50 可限制單次執行的模型呼叫次數。",
    },
    "automation.branchesPerFlow": {
      label: "流程分支數",
      description: "單一流程可包含的條件分支（檢查條件）步驟數上限。設為 20 可讓流程規模適中且易於閱讀。",
    },
    "automation.activeScheduledActionsPerPerson": {
      label: "每人啟用的排程助理動作數",
      description: "每人可同時啟用的排程流程數上限，僅計入含 AI 或工作區代理程式步驟的流程。預設為 10，與 Google Workspace 的排程動作上限相同。",
    },
    "automation.allowFlows": {
      label: "允許成員建立流程",
      description: "允許機構成員建立流程。已啟用的流程會繼續執行，管理員可從流程清單暫停。",
    },
    "automation.blockedModules": {
      label: "流程無法使用的模組",
      description: "填入流程禁用其觸發條件和步驟的模組 ID（如 mail、chat）。使用這些模組的流程在重新允許前無法通過檢查。",
    },
    "automation.loopItems": {
      label: "迴圈處理的項目數",
      description: "一次執行中單個迴圈可處理的項目數上限。Power Automate 在低效能設定下的「套用至每一個」上限為 5,000。",
    },
    "automation.pauseAfterFailedRuns": {
      label: "連續失敗幾次後暫停",
      description: "流程正式執行連續失敗達到此數時會暫停，並顯示原因。設為 0 則依下方的天數決定。",
    },
    "automation.pauseAfterFailingDays": {
      label: "持續失敗幾天後暫停",
      description: "正式執行持續失敗達到此天數，且期間沒有成功過，流程就會暫停。Power Automate 會關閉持續失敗 14 天的流程。0 表示不按時間暫停。",
    },
    "automation.runsPerDay": {
      label: "流程每日執行次數",
      description: "每個流程在 24 小時內可啟動的次數上限。超出的事件只記錄，不執行。Power Platform 為 Microsoft 365 授權設定的每日要求上限是 6,000 次。",
    },
    "automation.stepsPerRun": {
      label: "流程步驟數上限",
      description: "單一流程可包含、一次執行可完成的步驟數上限。Microsoft Power Automate 每個工作流程最多允許 500 個動作。",
    },
    "automation.personalConnections.policy": {
      label: "可新增個人資料連線的人員",
      description: "指定誰能在設定中新增個人資料庫或 API 連線，可選無人、指定部門或群組、所有人。可依部門設定，預設為所有人（唯讀）。",
      options: { "nobody": "無人", "selected": "指定成員", "everyone": "所有人" },
    },
    "automation.personalConnections.departmentIds": {
      label: "允許新增個人資料連線的部門",
      description: "政策設為指定成員時，允許新增個人資料連線的部門 ID 清單。",
    },
    "automation.personalConnections.groupIds": {
      label: "允許新增個人資料連線的群組",
      description: "政策設為指定成員時，允許新增個人資料連線的群組 ID 清單。",
    },
    "automation.personalConnections.outboundWrite": {
      label: "透過個人連線寫入工作區外部",
      description: "依決策 0042 的最低安全要求，透過個人連線寫入工作區外部須先取得明確核准（ask_first）或一律禁止（forbidden）。下層設定不得放寬。",
      options: { "forbidden": "禁止", "ask_first": "先詢問" },
    },
    "automation.runDetailsRetentionDays": {
      label: "流程執行明細保留天數",
      description: "保留已完成流程步驟的輸入和取樣輸出明細的天數，到期自動清除。預設 30 天，參考 Microsoft Power Automate 的 28 天和 Zapier 的 30 天執行記錄保留期。",
    },
    "automation.incomingWebhooks.enabled": {
      label: "允許外部 Webhook 觸發流程",
      description: "允許流程透過無需登入的 Webhook 接收已簽署的 HTTP 觸發要求。在機構或部門層級關閉後，立即禁止新增傳入 Webhook，現有 Webhook 也無法再觸發流程。",
    },
    "automation.mentionGrantDays": {
      label: "即時通訊提及授權期限（天）",
      description: "新提及產生的授權要求有效天數，預設為 7 天。",
    },
    "automation.mentionInputHours": {
      label: "即時通訊提及工作等待回覆的時間（小時）",
      description: "提及工作等待發起人回答外部代理程式問題的小時數。等待時暫停代理程式計時。Google Chat 未公布此數值，工作區預設為 24 小時。",
    },
    "automation.mentionTimeoutMs": {
      label: "外部代理程式工作時限（毫秒）",
      description: "從派送工作到收到外部代理程式最終答覆的毫秒數上限。預設為 30 秒，與外部連線時限相同。",
    },
    "automation.callbackSeconds": {
      label: "等候回呼的最長時間（秒）",
      description: "流程步驟等候外部服務回呼的最長時間。逾時後會進入逾時分支。86,400 秒等於 24 小時，個別步驟可縮短。",
    },
    "automation.connectionsPrivateOnly": {
      label: "流程只能呼叫機構自有服務",
      description: "為避免資料傳出機構，流程只能使用標記為在機構自有設備上執行的外部連線。其他連線的步驟會停止並指出這項設定。",
    },
    "automation.waitDays": {
      label: "流程單步最長等候天數",
      description: "單一步驟等候指定時間、事件或核准的最長天數。若期限內未收到事件或核准回覆，等候就會結束。Power Automate 的流程執行和核准時限為 30 天。",
    },
    "automation.peopleAddServers": {
      label: "允許成員新增個人 MCP 伺服器",
      description: "成員可在「設定 › 連線」新增僅供自己使用的 MCP 伺服器，仍須遵守機構的資料政策。管理員可在「管理控制台 › 連線 › 外部服務和代理程式」查看及停用。預設關閉。",
    },
    "automation.researchWeb": {
      label: "允許流程進行研究時搜尋網路",
      description: "允許研究步驟同時搜尋網路和工作區知識。若關閉或未連接網路搜尋服務，報告只會使用工作區知識並說明原因。",
    },
  },
  "zh-HK": {
    "automation.aiStepsPerRun": {
      label: "每次運行的 AI 步驟數",
      description: "每次運行的 AI 步驟（提問、提取、總結、分類、撰寫、判斷）數上限。目前沒有公開的預設值，設為 50 可限制單次運行的模型調用次數。",
    },
    "automation.branchesPerFlow": {
      label: "流程分支數",
      description: "單一流程可包含的條件分支（檢查條件）步驟數上限。設為 20 可讓流程規模適中且易於閱讀。",
    },
    "automation.activeScheduledActionsPerPerson": {
      label: "每人啟用的定時助理操作數",
      description: "每人可同時啟用的定時流程數上限，僅計入含 AI 或工作區代理程式步驟的流程。預設為 10，與 Google Workspace 的定時操作上限相同。",
    },
    "automation.allowFlows": {
      label: "允許成員建立流程",
      description: "允許機構成員建立流程。已啟用的流程會繼續運行，管理員可從流程列表暫停。",
    },
    "automation.blockedModules": {
      label: "流程無法使用的模組",
      description: "填入流程禁用其觸發條件和步驟的模組 ID（如 mail、chat）。使用這些模組的流程在重新允許前無法通過檢查。",
    },
    "automation.loopItems": {
      label: "循環處理的項目數",
      description: "一次運行中單個循環可處理的項目數上限。Power Automate 在低效能設定下的「套用至每個項目」上限為 5,000。",
    },
    "automation.pauseAfterFailedRuns": {
      label: "連續失敗幾次後暫停",
      description: "流程正式運行連續失敗達到此次數時會暫停，並顯示原因。設為 0 則按下方的天數決定。",
    },
    "automation.pauseAfterFailingDays": {
      label: "持續失敗幾天後暫停",
      description: "正式運行持續失敗達到此天數，且期間沒有成功過，流程便會暫停。Power Automate 會關閉持續失敗 14 天的流程。0 表示不按時間暫停。",
    },
    "automation.runsPerDay": {
      label: "流程每日運行次數",
      description: "每個流程在 24 小時內可啟動的次數上限。超出的事件只作紀錄，不運行。Power Platform 為 Microsoft 365 授權設定的每日請求上限是 6,000 次。",
    },
    "automation.stepsPerRun": {
      label: "流程步驟數上限",
      description: "單一流程可包含、一次運行可執行的步驟數上限。Microsoft Power Automate 每個工作流程最多允許 500 個操作。",
    },
    "automation.personalConnections.policy": {
      label: "可加入個人數據連接的人士",
      description: "指定誰能在設定中加入個人資料庫或 API 連接，可選無人、指定部門或群組、所有人。可按部門設定，預設為所有人（唯讀）。",
      options: { "nobody": "無人", "selected": "指定成員", "everyone": "所有人" },
    },
    "automation.personalConnections.departmentIds": {
      label: "允許加入個人數據連接的部門",
      description: "政策設為指定成員時，允許加入個人數據連接的部門 ID 列表。",
    },
    "automation.personalConnections.groupIds": {
      label: "允許加入個人數據連接的群組",
      description: "政策設為指定成員時，允許加入個人數據連接的群組 ID 列表。",
    },
    "automation.personalConnections.outboundWrite": {
      label: "透過個人連接寫入工作區外部",
      description: "按決策 0042 的最低安全要求，透過個人連接寫入工作區外部須先取得明確批准（ask_first）或一律禁止（forbidden）。下層設定不得放寬。",
      options: { "forbidden": "禁止", "ask_first": "先詢問" },
    },
    "automation.runDetailsRetentionDays": {
      label: "流程運行詳情保留天數",
      description: "保留已完成流程步驟的輸入和抽樣輸出詳情的天數，到期自動清除。預設 30 天，參考 Microsoft Power Automate 的 28 天和 Zapier 的 30 天運行紀錄保留期。",
    },
    "automation.incomingWebhooks.enabled": {
      label: "允許外部 Webhook 觸發流程",
      description: "允許流程透過無需登入的 Webhook 接收已簽署的 HTTP 觸發請求。在機構或部門層級關閉後，立即禁止新增傳入 Webhook，現有 Webhook 亦無法再觸發流程。",
    },
    "automation.mentionGrantDays": {
      label: "即時通訊提及授權期限（天）",
      description: "新提及產生的授權請求有效天數，預設為 7 天。",
    },
    "automation.mentionInputHours": {
      label: "即時通訊提及任務等候回覆的時間（小時）",
      description: "提及任務等候發起人回答外部代理程式問題的小時數。等候時暫停代理程式計時。Google Chat 未公佈此數值，工作區預設為 24 小時。",
    },
    "automation.mentionTimeoutMs": {
      label: "外部代理程式任務時限（毫秒）",
      description: "從派發任務到收到外部代理程式最終答覆的毫秒數上限。預設為 30 秒，與外部連接時限相同。",
    },
    "automation.callbackSeconds": {
      label: "等候回調的最長時間（秒）",
      description: "流程步驟等候外部服務回調的最長時間。逾時後會進入逾時分支。86,400 秒等於 24 小時，個別步驟可縮短。",
    },
    "automation.connectionsPrivateOnly": {
      label: "流程只可調用機構自有服務",
      description: "為免數據傳出機構，流程只可使用標示為在機構自有設備上運行的外部連接。使用其他連接的步驟會停止並指出此設定。",
    },
    "automation.waitDays": {
      label: "流程單步最長等候天數",
      description: "單一步驟等候指定時間、事件或審批的最長天數。若期限內未收到事件或審批回覆，等候便會結束。Power Automate 的流程運行和審批時限為 30 天。",
    },
    "automation.peopleAddServers": {
      label: "允許成員加入個人 MCP 伺服器",
      description: "成員可在「設定 › 連接」加入僅供自己使用的 MCP 伺服器，仍須遵守機構的數據政策。管理員可在「管理控制台 › 連接 › 外部服務和代理程式」查看及停用。預設關閉。",
    },
    "automation.researchWeb": {
      label: "允許流程進行研究時搜尋網絡",
      description: "允許研究步驟同時搜尋網絡和工作區知識。若關閉或未連接網絡搜尋服務，報告只會使用工作區知識並說明原因。",
    },
  },
  "ja-JP": {
    "automation.aiStepsPerRun": {
      label: "実行ごとの AI ステップ数",
      description: "1 回に実行できる AI ステップ（質問する、抽出、要約、分類、執筆、判断）の上限です。公表された既定値はなく、50 にすると実行ごとのモデル呼び出し数を制限できます。",
    },
    "automation.branchesPerFlow": {
      label: "フローの分岐数",
      description: "1 つのフローに含められる条件分岐（条件を確認）ステップの上限です。20 にすると規模を抑え、読みやすさを保てます。",
    },
    "automation.activeScheduledActionsPerPerson": {
      label: "ユーザーごとの有効なアシスタントの定期アクション数",
      description: "AI またはワークスペース エージェントのステップを含む定期フローを各ユーザーが同時に有効にできる上限です。既定は Google Workspace の定期アクションと同じ 10 件です。",
    },
    "automation.allowFlows": {
      label: "メンバーによるフロー作成を許可",
      description: "組織のメンバーによるフロー作成を許可します。有効なフローは引き続き実行されます。管理者は一覧から一時停止できます。",
    },
    "automation.blockedModules": {
      label: "フローで使用できないモジュール",
      description: "フローでトリガーとステップを使えないモジュールの ID（mail、chat など）です。使っているフローは再許可するまでチェックに失敗します。",
    },
    "automation.loopItems": {
      label: "ループの処理項目数",
      description: "1 回の実行で 1 つのループが処理できる項目数の上限です。Power Automate の低パフォーマンス プロファイルでは「それぞれに適用する」の上限は 5,000 です。",
    },
    "automation.pauseAfterFailedRuns": {
      label: "連続失敗による一時停止までの回数",
      description: "本番実行での連続失敗がこの回数に達すると、フローを一時停止して理由を表示します。0 の場合は下の日数で判定します。",
    },
    "automation.pauseAfterFailingDays": {
      label: "失敗が続いて一時停止するまでの日数",
      description: "本番実行が一度も成功せずにこの日数失敗し続けるとフローを一時停止します。Power Automate では 14 日間失敗すると停止します。0 で日数による停止を無効にします。",
    },
    "automation.runsPerDay": {
      label: "フローの 1 日あたりの実行回数",
      description: "各フローが 24 時間に開始できる実行回数の上限です。超過後のイベントは記録のみ行います。Power Platform の Microsoft 365 ライセンスでは 1 日 6,000 リクエストまでです。",
    },
    "automation.stepsPerRun": {
      label: "フローのステップ数の上限",
      description: "フローに含められるステップ数と 1 回で実行できるステップ数の上限です。Microsoft Power Automate ではワークフローあたり最大 500 アクションです。",
    },
    "automation.personalConnections.policy": {
      label: "個人用データ接続を追加できるユーザー",
      description: "設定で個人用データベースまたは API 接続を追加できる人を、なし、指定の部門やグループ、全員から選びます。部門ごとに設定でき、既定は全員（読み取り専用）です。",
      options: { "nobody": "なし", "selected": "指定したメンバー", "everyone": "全員" },
    },
    "automation.personalConnections.departmentIds": {
      label: "個人用データ接続を追加できる部門",
      description: "ポリシーが「指定したメンバー」の場合に個人用データ接続を追加できる部門の ID 一覧です。",
    },
    "automation.personalConnections.groupIds": {
      label: "個人用データ接続を追加できるグループ",
      description: "ポリシーが「指定したメンバー」の場合に個人用データ接続を追加できるグループの ID 一覧です。",
    },
    "automation.personalConnections.outboundWrite": {
      label: "個人用接続によるワークスペース外への書き込み",
      description: "決定 0042 により、個人用接続でワークスペース外に書き込むには事前の明示的な承認が必要（ask_first）か、禁止（forbidden）です。下位の設定では緩和できません。",
      options: { "forbidden": "禁止", "ask_first": "事前に確認" },
    },
    "automation.runDetailsRetentionDays": {
      label: "フローの実行詳細の保持日数",
      description: "完了したステップの入力と出力サンプルを自動削除するまでの日数です。Microsoft Power Automate の実行履歴の保持期間 28 日と Zapier の 30 日を参考に、既定は 30 日です。",
    },
    "automation.incomingWebhooks.enabled": {
      label: "外部 Webhook からのフロー起動を許可",
      description: "ログイン不要の Webhook で署名付き HTTP リクエストを受け取りフローを起動できます。組織または部門でオフにすると、直ちに受信 Webhook の作成も既存の Webhook による起動もできなくなります。",
    },
    "automation.mentionGrantDays": {
      label: "チャットのメンションの承認期限（日数）",
      description: "新しいメンションに伴う承認リクエストの有効日数です。既定は 7 日です。",
    },
    "automation.mentionInputHours": {
      label: "チャットのメンションで返信を待つ時間",
      description: "メンションの作成者が外部エージェントの質問に答えるまでタスクが待つ時間です。待機中はエージェントの計時を停止します。Google Chat の公表値はなく、既定は 24 時間です。",
    },
    "automation.mentionTimeoutMs": {
      label: "外部エージェントのタスクの制限時間（ミリ秒）",
      description: "タスクの送信から外部エージェントの最終回答までの上限（ミリ秒）です。既定は外部接続と同じ 30 秒です。",
    },
    "automation.callbackSeconds": {
      label: "コールバックの最大待ち時間（秒）",
      description: "外部サービスのコールバックを待ってからタイムアウト分岐に進むまでの最長時間です。86,400 秒で 24 時間です。ステップごとに短縮できます。",
    },
    "automation.connectionsPrivateOnly": {
      label: "フローから組織の自社サービスのみ呼び出す",
      description: "データが組織外に出ないよう、組織所有の機器で稼働すると指定した外部接続だけを許可します。他の接続を使うステップは停止し、この設定を示します。",
    },
    "automation.waitDays": {
      label: "ステップの最大待機日数",
      description: "ステップが時刻、イベント、承認を待つ最長日数です。イベントや承認の応答がなくても期限で待機が終了します。Power Automate のフロー実行と承認の期限は 30 日です。",
    },
    "automation.peopleAddServers": {
      label: "個人用 MCP サーバーの追加を許可",
      description: "「設定 › 接続」で組織のデータ ポリシーに従う本人専用の MCP サーバーを追加できます。管理者は「管理コンソール › 接続 › 外部サービスとエージェント」で確認、無効化できます。既定はオフです。",
    },
    "automation.researchWeb": {
      label: "フローの調査でウェブ検索を許可",
      description: "調査ステップでワークスペースのナレッジに加えてウェブも検索できます。オフの場合やウェブ検索が未接続の場合は、ナレッジのみでレポートを作成し、理由を示します。",
    },
  },
  "ko-KR": {
    "automation.aiStepsPerRun": {
      label: "실행당 AI 단계 수",
      description: "실행당 최대 AI 단계 수입니다(질문하기, 추출, 요약, 분류, 작성, 판단). 공개된 기본값은 없으며 50으로 설정하면 실행당 모델 호출 수를 제한할 수 있습니다.",
    },
    "automation.branchesPerFlow": {
      label: "흐름당 분기 수",
      description: "흐름에 포함할 수 있는 최대 조건 분기(조건 확인) 단계 수입니다. 20으로 설정하면 흐름이 너무 커지지 않고 읽기 쉽습니다.",
    },
    "automation.activeScheduledActionsPerPerson": {
      label: "개인별 활성 예약 어시스턴트 작업 수",
      description: "개인별로 동시에 켤 수 있는 AI 또는 워크스페이스 에이전트 단계가 포함된 예약 흐름 수입니다. 기본값은 Google Workspace의 예약 작업 한도와 같은 10개입니다.",
    },
    "automation.allowFlows": {
      label: "구성원의 흐름 만들기 허용",
      description: "조직 구성원이 흐름을 만들도록 허용합니다. 이미 켜진 흐름은 계속 실행되며 관리자가 목록에서 일시중지할 수 있습니다.",
    },
    "automation.blockedModules": {
      label: "흐름에서 차단된 모듈",
      description: "흐름에서 트리거와 단계를 사용할 수 없는 모듈 ID(예: mail, chat)입니다. 해당 모듈을 쓰는 흐름은 다시 허용할 때까지 검사를 통과하지 못합니다.",
    },
    "automation.loopItems": {
      label: "루프에서 처리하는 항목 수",
      description: "한 번의 실행에서 루프 하나가 처리할 수 있는 최대 항목 수입니다. Power Automate 저성능 프로필의 ‘각각에 적용’ 한도는 5,000개입니다.",
    },
    "automation.pauseAfterFailedRuns": {
      label: "일시중지할 연속 실패 횟수",
      description: "실제 실행이 이 횟수만큼 연속 실패하면 흐름을 일시중지하고 이유를 표시합니다. 0이면 아래 일수를 따릅니다.",
    },
    "automation.pauseAfterFailingDays": {
      label: "일시중지할 연속 실패 일수",
      description: "이 기간 동안 실제 실행이 한 번도 성공하지 못하고 계속 실패하면 흐름을 일시중지합니다. Power Automate는 14일간 실패한 흐름을 끕니다. 0이면 기간에 따라 중지하지 않습니다.",
    },
    "automation.runsPerDay": {
      label: "흐름별 일일 실행 횟수",
      description: "흐름 하나가 24시간 동안 시작할 수 있는 최대 실행 횟수입니다. 초과 이벤트는 기록만 합니다. Power Platform의 Microsoft 365 라이선스당 일일 요청 한도는 6,000개입니다.",
    },
    "automation.stepsPerRun": {
      label: "흐름 단계 수 한도",
      description: "흐름에 포함하거나 한 번에 실행할 수 있는 최대 단계 수입니다. Microsoft Power Automate는 워크플로당 작업을 500개로 제한합니다.",
    },
    "automation.personalConnections.policy": {
      label: "개인 데이터 연결을 추가할 수 있는 사용자",
      description: "설정에서 개인 데이터베이스 또는 API 연결을 추가할 사용자를 없음, 지정 부서나 그룹, 모든 사용자 중에서 선택합니다. 부서별 설정이 가능하며 기본값은 모든 사용자(읽기 전용)입니다.",
      options: { "nobody": "없음", "selected": "지정된 구성원", "everyone": "모든 사용자" },
    },
    "automation.personalConnections.departmentIds": {
      label: "개인 데이터 연결을 추가할 수 있는 부서",
      description: "정책이 ‘지정된 구성원’일 때 개인 데이터 연결을 추가할 수 있는 부서 ID 목록입니다.",
    },
    "automation.personalConnections.groupIds": {
      label: "개인 데이터 연결을 추가할 수 있는 그룹",
      description: "정책이 ‘지정된 구성원’일 때 개인 데이터 연결을 추가할 수 있는 그룹 ID 목록입니다.",
    },
    "automation.personalConnections.outboundWrite": {
      label: "개인 연결을 통한 워크스페이스 외부 쓰기",
      description: "결정 0042에 따라 개인 연결을 통한 워크스페이스 외부 쓰기는 명시적인 사전 승인이 필요하거나(ask_first) 금지됩니다(forbidden). 하위 설정에서 완화할 수 없습니다.",
      options: { "forbidden": "금지", "ask_first": "먼저 묻기" },
    },
    "automation.runDetailsRetentionDays": {
      label: "흐름 실행 세부정보 보관 일수",
      description: "완료된 흐름 단계의 입력과 출력 샘플을 자동 삭제하기 전까지 보관할 일수입니다. Microsoft Power Automate의 실행 기록 보관 기간 28일과 Zapier의 30일을 참고해 기본값은 30일입니다.",
    },
    "automation.incomingWebhooks.enabled": {
      label: "외부 Webhook으로 흐름 트리거 허용",
      description: "로그인 없이 서명된 HTTP Webhook 요청으로 흐름을 시작할 수 있습니다. 조직이나 부서에서 끄면 수신 Webhook 생성과 기존 Webhook을 통한 흐름 실행이 즉시 차단됩니다.",
    },
    "automation.mentionGrantDays": {
      label: "채팅 멘션 승인 기한(일)",
      description: "새 멘션으로 생성된 승인 요청의 유효 일수입니다. 기본값은 7일입니다.",
    },
    "automation.mentionInputHours": {
      label: "채팅 멘션 작업의 응답 대기 시간",
      description: "멘션 작업이 작성자의 외부 에이전트 질문 답변을 기다리는 시간입니다. 대기 중 에이전트 타이머는 멈춥니다. Google Chat은 값을 공개하지 않으며 여기서는 기본 24시간입니다.",
    },
    "automation.mentionTimeoutMs": {
      label: "외부 에이전트 작업 제한 시간(ms)",
      description: "작업 전송부터 외부 에이전트의 최종 답변까지의 제한 시간(ms)입니다. 기본값은 외부 연결과 같은 30초입니다.",
    },
    "automation.callbackSeconds": {
      label: "콜백 최대 대기 시간(초)",
      description: "흐름 단계가 외부 서비스 콜백을 기다린 뒤 시간 초과 분기로 넘어가기까지의 최대 시간입니다. 86,400초는 24시간이며 단계별로 줄일 수 있습니다.",
    },
    "automation.connectionsPrivateOnly": {
      label: "조직 자체 서비스만 흐름에서 호출",
      description: "데이터가 조직 밖으로 나가지 않도록 조직 소유 기기에서 실행된다고 표시된 외부 연결만 허용합니다. 다른 연결을 사용하는 단계는 중지되고 이 설정이 표시됩니다.",
    },
    "automation.waitDays": {
      label: "흐름 단계별 최대 대기 일수",
      description: "한 단계에서 시각, 이벤트, 승인을 기다릴 수 있는 최대 일수입니다. 기한 내 이벤트나 승인 응답이 없으면 대기가 끝납니다. Power Automate의 흐름 실행 및 승인 제한은 30일입니다.",
    },
    "automation.peopleAddServers": {
      label: "구성원의 개인 MCP 서버 추가 허용",
      description: "구성원이 설정 › 연결에서 조직의 데이터 정책이 적용되는 개인 전용 MCP 서버를 추가할 수 있습니다. 관리자는 관리 콘솔 › 연결 › 외부 서비스 및 에이전트에서 확인하거나 끌 수 있습니다. 기본적으로 꺼져 있습니다.",
    },
    "automation.researchWeb": {
      label: "흐름 조사 단계에서 웹 검색 허용",
      description: "조사 단계에서 워크스페이스 지식과 웹을 함께 검색할 수 있습니다. 꺼져 있거나 웹 검색이 연결되지 않으면 워크스페이스 지식만으로 보고서를 작성하고 이유를 표시합니다.",
    },
  },
  "fr-FR": {
    "automation.aiStepsPerRun": {
      label: "Étapes d’IA par exécution",
      description: "Maximum d’étapes d’IA par exécution (Poser une question, Extraire, Résumer, Classer, Rédiger, Décider). Aucune valeur par défaut publiée. La valeur 50 limite les appels au modèle par exécution.",
    },
    "automation.branchesPerFlow": {
      label: "Branches par flux",
      description: "Maximum de branches conditionnelles (Vérifier une condition) par flux. La limite de 20 évite les flux trop longs et facilite la lecture.",
    },
    "automation.activeScheduledActionsPerPerson": {
      label: "Actions planifiées actives de l’assistant par personne",
      description: "Maximum de flux planifiés avec une étape d’IA ou d’agent de l’espace de travail activés en même temps par personne. La valeur par défaut de 10 correspond à la limite de Google Workspace.",
    },
    "automation.allowFlows": {
      label: "Autoriser les membres à créer des flux",
      description: "Permet aux membres de créer des flux. Les flux actifs continuent de fonctionner. Un administrateur peut les suspendre depuis la liste.",
    },
    "automation.blockedModules": {
      label: "Modules interdits dans les flux",
      description: "ID des modules (mail, chat) dont les déclencheurs et étapes sont interdits dans les flux. Les flux concernés échouent aux contrôles jusqu’à réautorisation.",
    },
    "automation.loopItems": {
      label: "Éléments traités par boucle",
      description: "Maximum d’éléments traités par une boucle lors d’une exécution. Power Automate limite « Appliquer à chacun » à 5 000 avec le profil de performances faible.",
    },
    "automation.pauseAfterFailedRuns": {
      label: "Échecs consécutifs avant suspension",
      description: "Après ce nombre d’échecs consécutifs en production, le flux est suspendu avec indication du motif. Avec 0, le délai ci-dessous s’applique.",
    },
    "automation.pauseAfterFailingDays": {
      label: "Jours d’échec avant suspension",
      description: "Le flux est suspendu après ce nombre de jours d’échec en production sans aucun succès. Power Automate désactive un flux après 14 jours d’échec. La valeur 0 exclut la suspension selon la durée.",
    },
    "automation.runsPerDay": {
      label: "Exécutions d’un flux par jour",
      description: "Maximum d’exécutions d’un flux en 24 heures. Les événements en excès sont consignés sans exécution. Power Platform limite les requêtes par licence Microsoft 365 à 6 000 par jour.",
    },
    "automation.stepsPerRun": {
      label: "Limite d’étapes par flux",
      description: "Maximum d’étapes dans un flux et par exécution. Microsoft Power Automate limite chaque flux de travail à 500 actions.",
    },
    "automation.personalConnections.policy": {
      label: "Personnes autorisées à ajouter des connexions de données personnelles",
      description: "Choisissez qui peut ajouter des connexions personnelles à une base de données ou une API dans les paramètres. Personne, certains services ou groupes, ou tout le monde. Configurable par service, par défaut tout le monde en lecture seule.",
      options: { "nobody": "Personne", "selected": "Membres sélectionnés", "everyone": "Tout le monde" },
    },
    "automation.personalConnections.departmentIds": {
      label: "Services autorisés à ajouter des connexions de données personnelles",
      description: "ID des services autorisés à ajouter des connexions personnelles avec la règle « Membres sélectionnés ».",
    },
    "automation.personalConnections.groupIds": {
      label: "Groupes autorisés à ajouter des connexions de données personnelles",
      description: "ID des groupes autorisés à ajouter des connexions personnelles avec la règle « Membres sélectionnés ».",
    },
    "automation.personalConnections.outboundWrite": {
      label: "Écriture externe via les connexions personnelles",
      description: "Selon la décision 0042, écrire hors de l’espace de travail via une connexion personnelle exige un accord explicite (ask_first) ou est interdit (forbidden). Aucun niveau inférieur ne peut assouplir cette règle.",
      options: { "forbidden": "Interdit", "ask_first": "Demander au préalable" },
    },
    "automation.runDetailsRetentionDays": {
      label: "Conservation des détails d’exécution (jours)",
      description: "Jours de conservation des entrées et des échantillons de sortie des étapes terminées avant suppression automatique. Par défaut 30 jours, d’après les historiques de Microsoft Power Automate (28 jours) et Zapier (30 jours).",
    },
    "automation.incomingWebhooks.enabled": {
      label: "Webhooks entrants pour les flux",
      description: "Permet de déclencher les flux par requêtes HTTP signées via Webhook sans connexion. La désactivation pour l’organisation ou le service bloque immédiatement la création de webhooks entrants et les déclenchements par ceux qui existent déjà.",
    },
    "automation.mentionGrantDays": {
      label: "Délai d’approbation des mentions dans Chat (jours)",
      description: "Durée de validité de la demande de consentement créée pour une nouvelle mention. Par défaut 7 jours.",
    },
    "automation.mentionInputHours": {
      label: "Attente de la réponse à une mention dans Chat (heures)",
      description: "Délai de réponse de l’auteur de la mention à la question de l’agent externe. Le décompte de l’agent est suspendu pendant l’attente. Google Chat ne publie pas de valeur. Ici, le délai par défaut est de 24 heures.",
    },
    "automation.mentionTimeoutMs": {
      label: "Délai maximal des tâches d’agent externe (ms)",
      description: "Délai en millisecondes entre l’envoi de la tâche et la réponse finale de l’agent externe. Par défaut 30 secondes, comme pour les connexions externes.",
    },
    "automation.callbackSeconds": {
      label: "Attente maximale d’un rappel externe (secondes)",
      description: "Délai maximal avant de suivre la branche d’expiration si le service externe ne rappelle pas. Les 86 400 secondes correspondent à 24 heures. Chaque étape peut attendre moins longtemps.",
    },
    "automation.connectionsPrivateOnly": {
      label: "Limiter les flux aux services internes",
      description: "Pour garder les données dans l’organisation, seules les connexions externes signalées comme hébergées sur ses machines sont permises. Toute autre connexion arrête l’étape et signale ce réglage.",
    },
    "automation.waitDays": {
      label: "Attente maximale par étape (jours)",
      description: "Jours d’attente d’une heure précise, d’un événement ou d’une approbation par étape. Sans événement ni réponse, l’attente expire. Power Automate limite les exécutions et approbations à 30 jours.",
    },
    "automation.peopleAddServers": {
      label: "Autoriser l’ajout de serveurs MCP personnels",
      description: "Dans Paramètres › Connexions, les membres peuvent ajouter des serveurs MCP à usage personnel soumis aux règles de données de l’organisation. Les administrateurs peuvent les consulter et les désactiver dans Console d’administration › Connexions › Services externes et agents. Désactivé par défaut.",
    },
    "automation.researchWeb": {
      label: "Autoriser la recherche Web dans les études des flux",
      description: "Permet de consulter le Web en plus des connaissances de l’espace de travail. Si la recherche Web est désactivée ou non connectée, le rapport utilise uniquement ces connaissances et en précise la raison.",
    },
  },
  "de-DE": {
    "automation.aiStepsPerRun": {
      label: "KI-Schritte pro Ausführung",
      description: "Maximale KI-Schritte pro Ausführung (Fragen, Extrahieren, Zusammenfassen, Klassifizieren, Schreiben, Entscheiden). Es gibt keinen veröffentlichten Standardwert. 50 begrenzt die Modellaufrufe pro Ausführung.",
    },
    "automation.branchesPerFlow": {
      label: "Verzweigungen pro Ablauf",
      description: "Maximale Schritte für bedingte Verzweigungen (Bedingung prüfen) pro Ablauf. 20 begrenzt den Umfang und hält den Ablauf übersichtlich.",
    },
    "automation.activeScheduledActionsPerPerson": {
      label: "Aktive geplante Assistentenaktionen pro Person",
      description: "Höchstzahl gleichzeitig aktiver geplanter Abläufe mit KI- oder Arbeitsbereichsagenten-Schritt pro Person. Standardmäßig 10 wie bei geplanten Aktionen in Google Workspace.",
    },
    "automation.allowFlows": {
      label: "Mitgliedern das Erstellen von Abläufen erlauben",
      description: "Erlaubt Organisationsmitgliedern, Abläufe zu erstellen. Aktive Abläufe laufen weiter. Administratoren können sie in der Liste pausieren.",
    },
    "automation.blockedModules": {
      label: "Für Abläufe gesperrte Module",
      description: "IDs der Module (mail, chat), deren Auslöser und Schritte in Abläufen gesperrt sind. Betroffene Abläufe bestehen die Prüfung erst nach erneuter Freigabe.",
    },
    "automation.loopItems": {
      label: "Elemente pro Schleife",
      description: "Maximale Anzahl von Elementen pro Schleife und Ausführung. In Power Automate liegt die Grenze für „Auf alle anwenden“ im niedrigen Leistungsprofil bei 5.000.",
    },
    "automation.pauseAfterFailedRuns": {
      label: "Aufeinanderfolgende Fehler bis zur Pause",
      description: "Nach so vielen aufeinanderfolgenden Fehlern im Echtbetrieb pausiert der Ablauf mit Angabe des Grundes. Bei 0 gilt die unten angegebene Tageszahl.",
    },
    "automation.pauseAfterFailingDays": {
      label: "Fehlertage bis zur Pause",
      description: "Nach so vielen Tagen mit Fehlern und ohne erfolgreiche Ausführung im Echtbetrieb pausiert der Ablauf. Power Automate deaktiviert Abläufe nach 14 Tagen mit Fehlern. 0 schaltet die zeitabhängige Pause aus.",
    },
    "automation.runsPerDay": {
      label: "Ausführungen pro Ablauf und Tag",
      description: "Maximale Starts eines Ablaufs in 24 Stunden. Weitere Ereignisse werden nur protokolliert. Power Platform erlaubt pro Microsoft 365-Lizenz täglich 6.000 Anfragen.",
    },
    "automation.stepsPerRun": {
      label: "Maximale Schritte pro Ablauf",
      description: "Höchstzahl der Schritte in einem Ablauf und pro Ausführung. Microsoft Power Automate erlaubt 500 Aktionen pro Workflow.",
    },
    "automation.personalConnections.policy": {
      label: "Wer persönliche Datenverbindungen hinzufügen darf",
      description: "Wer in den Einstellungen persönliche Datenbank- oder API-Verbindungen hinzufügen darf. Niemand, bestimmte Abteilungen oder Gruppen oder alle. Je Abteilung einstellbar, standardmäßig alle mit Lesezugriff.",
      options: { "nobody": "Niemand", "selected": "Ausgewählte Mitglieder", "everyone": "Alle" },
    },
    "automation.personalConnections.departmentIds": {
      label: "Abteilungen mit Erlaubnis für persönliche Datenverbindungen",
      description: "IDs der Abteilungen, die bei „Ausgewählte Mitglieder“ persönliche Datenverbindungen hinzufügen dürfen.",
    },
    "automation.personalConnections.groupIds": {
      label: "Gruppen mit Erlaubnis für persönliche Datenverbindungen",
      description: "IDs der Gruppen, die bei „Ausgewählte Mitglieder“ persönliche Datenverbindungen hinzufügen dürfen.",
    },
    "automation.personalConnections.outboundWrite": {
      label: "Externe Schreibzugriffe über persönliche Verbindungen",
      description: "Nach Beschluss 0042 erfordert das Schreiben außerhalb des Arbeitsbereichs über persönliche Verbindungen vorab eine ausdrückliche Genehmigung (ask_first) oder ist verboten (forbidden). Untergeordnete Ebenen dürfen dies nicht lockern.",
      options: { "forbidden": "Verboten", "ask_first": "Vorher fragen" },
    },
    "automation.runDetailsRetentionDays": {
      label: "Aufbewahrung von Ausführungsdetails (Tage)",
      description: "Tage bis zum automatischen Löschen der Eingaben und Beispielausgaben abgeschlossener Schritte. Standardmäßig 30 Tage, angelehnt an den Ausführungsverlauf von Microsoft Power Automate (28 Tage) und Zapier (30 Tage).",
    },
    "automation.incomingWebhooks.enabled": {
      label: "Eingehende Webhooks für Abläufe",
      description: "Erlaubt signierte HTTP-Anfragen an Webhooks ohne Anmeldung als Auslöser. Das Deaktivieren für eine Organisation oder Abteilung sperrt sofort neue eingehende Webhooks und verhindert, dass bestehende Webhooks Abläufe auslösen.",
    },
    "automation.mentionGrantDays": {
      label: "Genehmigungsfrist für Erwähnungen in Chat (Tage)",
      description: "Gültigkeitsdauer einer Zustimmungsanfrage für eine neue Erwähnung. Standardmäßig 7 Tage.",
    },
    "automation.mentionInputHours": {
      label: "Wartezeit auf Antwort bei Chat-Erwähnungen (Stunden)",
      description: "Zeit, die eine Aufgabe auf die Antwort des Verfassers einer Erwähnung an den externen Agenten wartet. Dessen Zeitlimit pausiert dabei. Google Chat nennt keinen Wert. Hier gelten standardmäßig 24 Stunden.",
    },
    "automation.mentionTimeoutMs": {
      label: "Zeitlimit für Aufgaben externer Agenten (ms)",
      description: "Millisekunden vom Versand der Aufgabe bis zur endgültigen Antwort des externen Agenten. Standardmäßig 30 Sekunden wie bei externen Verbindungen.",
    },
    "automation.callbackSeconds": {
      label: "Maximale Wartezeit auf einen Callback (Sekunden)",
      description: "Maximale Wartezeit auf den Callback eines externen Dienstes vor dem Wechsel zum Timeout-Zweig. 86.400 Sekunden sind 24 Stunden. Ein Schritt kann kürzer warten.",
    },
    "automation.connectionsPrivateOnly": {
      label: "Abläufe auf eigene Dienste beschränken",
      description: "Damit Daten in der Organisation bleiben, sind nur externe Verbindungen erlaubt, die als auf eigenen Geräten betrieben markiert sind. Andere Verbindungen stoppen den Schritt mit Verweis auf diese Einstellung.",
    },
    "automation.waitDays": {
      label: "Maximale Wartezeit pro Schritt (Tage)",
      description: "Maximale Tage, die ein Schritt auf einen Zeitpunkt, ein Ereignis oder eine Genehmigung wartet. Ohne Ereignis oder Antwort endet die Wartezeit. Power Automate begrenzt Ausführungen und Genehmigungen auf 30 Tage.",
    },
    "automation.peopleAddServers": {
      label: "Hinzufügen eigener MCP-Server erlauben",
      description: "Unter Einstellungen › Verbindungen können Mitglieder MCP-Server für den Eigengebrauch hinzufügen. Die Datenrichtlinien gelten weiter. Administratoren können die Server unter Admin-Konsole › Verbindungen › Externe Dienste und Agenten einsehen und deaktivieren. Standardmäßig deaktiviert.",
    },
    "automation.researchWeb": {
      label: "Websuche bei Recherchen in Abläufen erlauben",
      description: "Erlaubt dem Rechercheschritt, neben dem Wissen des Arbeitsbereichs das Web zu durchsuchen. Bei deaktivierter oder nicht angebundener Websuche nutzt der Bericht nur dieses Wissen und nennt den Grund.",
    },
  },
  "es-ES": {
    "automation.aiStepsPerRun": {
      label: "Pasos de IA por ejecución",
      description: "Máximo de pasos de IA por ejecución (Preguntar, Extraer, Resumir, Clasificar, Escribir, Decidir). No hay un valor predeterminado publicado. 50 limita las llamadas al modelo por ejecución.",
    },
    "automation.branchesPerFlow": {
      label: "Ramas por flujo",
      description: "Máximo de pasos de bifurcación condicional (Comprobar condición) por flujo. El límite de 20 mantiene el flujo acotado y legible.",
    },
    "automation.activeScheduledActionsPerPerson": {
      label: "Acciones programadas activas del asistente por persona",
      description: "Máximo de flujos programados activos a la vez por persona con un paso de IA o del agente del espacio de trabajo. El valor predeterminado de 10 coincide con el límite de Google Workspace.",
    },
    "automation.allowFlows": {
      label: "Permitir a los miembros crear flujos",
      description: "Permite a los miembros crear flujos. Los flujos activos siguen funcionando. Un administrador puede pausarlos desde la lista.",
    },
    "automation.blockedModules": {
      label: "Módulos bloqueados en flujos",
      description: "ID de los módulos (mail, chat) cuyos activadores y pasos no pueden usarse en flujos. Los flujos afectados no superarán la comprobación hasta que se vuelvan a permitir.",
    },
    "automation.loopItems": {
      label: "Elementos por bucle",
      description: "Máximo de elementos por bucle en una ejecución. Power Automate limita «Aplicar a cada uno» a 5000 en el perfil de rendimiento bajo.",
    },
    "automation.pauseAfterFailedRuns": {
      label: "Fallos consecutivos antes de pausar",
      description: "El flujo se pausa con el motivo tras este número de fallos consecutivos en ejecuciones reales. Con 0 se usan los días indicados abajo.",
    },
    "automation.pauseAfterFailingDays": {
      label: "Días de fallos antes de pausar",
      description: "El flujo se pausa tras estos días de fallos sin una ejecución real correcta. Power Automate desactiva los flujos tras 14 días de fallos. Con 0 nunca se pausa por tiempo.",
    },
    "automation.runsPerDay": {
      label: "Ejecuciones de un flujo al día",
      description: "Máximo de ejecuciones de un flujo en 24 horas. Los eventos adicionales se registran sin ejecutarse. Power Platform limita las solicitudes diarias por licencia de Microsoft 365 a 6000.",
    },
    "automation.stepsPerRun": {
      label: "Límite de pasos por flujo",
      description: "Máximo de pasos en un flujo y por ejecución. Microsoft Power Automate limita cada flujo de trabajo a 500 acciones.",
    },
    "automation.personalConnections.policy": {
      label: "Quién puede añadir conexiones de datos personales",
      description: "Elige quién puede añadir conexiones personales a bases de datos o API en la configuración. Nadie, determinados departamentos o grupos, o todos. Configurable por departamento, por defecto todos con acceso de solo lectura.",
      options: { "nobody": "Nadie", "selected": "Miembros seleccionados", "everyone": "Todos" },
    },
    "automation.personalConnections.departmentIds": {
      label: "Departamentos que pueden añadir conexiones de datos personales",
      description: "ID de los departamentos que pueden añadir conexiones personales con la política «Miembros seleccionados».",
    },
    "automation.personalConnections.groupIds": {
      label: "Grupos que pueden añadir conexiones de datos personales",
      description: "ID de los grupos que pueden añadir conexiones personales con la política «Miembros seleccionados».",
    },
    "automation.personalConnections.outboundWrite": {
      label: "Escritura externa mediante conexiones personales",
      description: "Según la decisión 0042, escribir fuera del espacio de trabajo mediante una conexión personal exige aprobación explícita previa (ask_first) o se prohíbe (forbidden). Los niveles inferiores no pueden relajar esta regla.",
      options: { "forbidden": "Prohibida", "ask_first": "Preguntar antes" },
    },
    "automation.runDetailsRetentionDays": {
      label: "Conservación de detalles de ejecución (días)",
      description: "Días de conservación de las entradas y muestras de salida de pasos finalizados antes del borrado automático. Por defecto, 30 días, según los historiales de Microsoft Power Automate (28 días) y Zapier (30 días).",
    },
    "automation.incomingWebhooks.enabled": {
      label: "Webhooks entrantes para flujos",
      description: "Permite activar flujos con solicitudes HTTP firmadas de Webhook sin iniciar sesión. Desactivarlo para la organización o el departamento impide de inmediato crear webhooks entrantes y que los existentes activen flujos.",
    },
    "automation.mentionGrantDays": {
      label: "Plazo para aprobar menciones en Chat (días)",
      description: "Días de validez de la solicitud de consentimiento de una nueva mención. Por defecto, 7 días.",
    },
    "automation.mentionInputHours": {
      label: "Espera de respuesta en tareas por menciones de Chat (horas)",
      description: "Tiempo que la tarea espera a que el autor de la mención responda al agente externo. El contador del agente se pausa. Google Chat no publica un valor. Aquí se usan 24 horas por defecto.",
    },
    "automation.mentionTimeoutMs": {
      label: "Límite de tiempo de tareas del agente externo (ms)",
      description: "Milisegundos desde el envío de la tarea hasta la respuesta final del agente externo. Por defecto, 30 segundos, como en las conexiones externas.",
    },
    "automation.callbackSeconds": {
      label: "Espera máxima de devolución de llamada (segundos)",
      description: "Espera máxima de la respuesta del servicio externo antes de pasar a la rama de tiempo agotado. 86.400 segundos son 24 horas. Cada paso puede esperar menos.",
    },
    "automation.connectionsPrivateOnly": {
      label: "Limitar los flujos a servicios propios",
      description: "Para evitar que los datos salgan de la organización, solo se permiten conexiones externas marcadas como alojadas en equipos propios. Los pasos con otras conexiones se detienen e indican este ajuste.",
    },
    "automation.waitDays": {
      label: "Espera máxima por paso (días)",
      description: "Máximo de días que un paso espera una hora, un evento o una aprobación. Sin evento o respuesta, la espera caduca. Power Automate limita las ejecuciones y aprobaciones a 30 días.",
    },
    "automation.peopleAddServers": {
      label: "Permitir añadir servidores MCP personales",
      description: "En Configuración › Conexiones, los miembros pueden añadir servidores MCP de uso personal sujetos a la política de datos de la organización. Los administradores pueden verlos y desactivarlos en Consola de administración › Conexiones › Servicios externos y agentes. Desactivado por defecto.",
    },
    "automation.researchWeb": {
      label: "Permitir búsquedas web en la investigación de los flujos",
      description: "Permite investigar en la web además de consultar el conocimiento del espacio de trabajo. Si la búsqueda web está desactivada o sin conectar, el informe solo usa ese conocimiento e indica el motivo.",
    },
  },
  "ca-ES": {
    "automation.aiStepsPerRun": {
      label: "Passos d’IA per execució",
      description: "Màxim de passos d’IA per execució (Pregunta, Extreu, Resumeix, Classifica, Escriu, Decideix). No hi ha cap valor predeterminat publicat. 50 limita les crides al model per execució.",
    },
    "automation.branchesPerFlow": {
      label: "Branques per flux",
      description: "Màxim de passos de ramificació condicional (Comprova la condició) per flux. El límit de 20 manté el flux acotat i llegible.",
    },
    "automation.activeScheduledActionsPerPerson": {
      label: "Accions programades actives de l’assistent per persona",
      description: "Màxim de fluxos programats actius alhora per persona amb un pas d’IA o de l’agent de l’espai de treball. El valor predeterminat de 10 coincideix amb el límit de Google Workspace.",
    },
    "automation.allowFlows": {
      label: "Permet als membres crear fluxos",
      description: "Permet als membres crear fluxos. Els fluxos actius continuen funcionant. Un administrador els pot posar en pausa des de la llista.",
    },
    "automation.blockedModules": {
      label: "Mòduls bloquejats als fluxos",
      description: "ID dels mòduls (mail, chat) que no es poden utilitzar com a activadors o passos dels fluxos. Els fluxos afectats no superaran la comprovació fins que es tornin a permetre.",
    },
    "automation.loopItems": {
      label: "Elements per bucle",
      description: "Màxim d’elements per bucle en una execució. Power Automate limita «Aplica a cadascun» a 5.000 en el perfil de rendiment baix.",
    },
    "automation.pauseAfterFailedRuns": {
      label: "Errors consecutius abans de posar en pausa",
      description: "El flux es posa en pausa amb el motiu després d’aquest nombre d’errors consecutius en execucions reals. Amb 0 s’usen els dies indicats a sota.",
    },
    "automation.pauseAfterFailingDays": {
      label: "Dies d’errors abans de posar en pausa",
      description: "El flux es posa en pausa després d’aquests dies d’errors sense cap execució real correcta. Power Automate desactiva els fluxos després de 14 dies d’errors. Amb 0 no es posa en pausa per temps.",
    },
    "automation.runsPerDay": {
      label: "Execucions d’un flux al dia",
      description: "Màxim d’execucions d’un flux en 24 hores. Els esdeveniments addicionals es registren sense executar-se. Power Platform limita les sol·licituds diàries per llicència de Microsoft 365 a 6.000.",
    },
    "automation.stepsPerRun": {
      label: "Límit de passos per flux",
      description: "Màxim de passos en un flux i per execució. Microsoft Power Automate limita cada flux de treball a 500 accions.",
    },
    "automation.personalConnections.policy": {
      label: "Qui pot afegir connexions de dades personals",
      description: "Tria qui pot afegir connexions personals a bases de dades o API a la configuració. Ningú, determinats departaments o grups, o tothom. Configurable per departament, per defecte tothom amb accés de només lectura.",
      options: { "nobody": "Ningú", "selected": "Membres seleccionats", "everyone": "Tothom" },
    },
    "automation.personalConnections.departmentIds": {
      label: "Departaments que poden afegir connexions de dades personals",
      description: "ID dels departaments que poden afegir connexions personals amb la política «Membres seleccionats».",
    },
    "automation.personalConnections.groupIds": {
      label: "Grups que poden afegir connexions de dades personals",
      description: "ID dels grups que poden afegir connexions personals amb la política «Membres seleccionats».",
    },
    "automation.personalConnections.outboundWrite": {
      label: "Escriptura externa mitjançant connexions personals",
      description: "Segons la decisió 0042, escriure fora de l’espai de treball mitjançant una connexió personal exigeix aprovació explícita prèvia (ask_first) o es prohibeix (forbidden). Els nivells inferiors no poden relaxar aquesta regla.",
      options: { "forbidden": "Prohibida", "ask_first": "Pregunta abans" },
    },
    "automation.runDetailsRetentionDays": {
      label: "Conservació dels detalls d’execució (dies)",
      description: "Dies de conservació de les entrades i mostres de sortida de passos acabats abans de la supressió automàtica. Per defecte, 30 dies, segons els historials de Microsoft Power Automate (28 dies) i Zapier (30 dies).",
    },
    "automation.incomingWebhooks.enabled": {
      label: "Webhooks entrants per als fluxos",
      description: "Permet activar fluxos amb sol·licituds HTTP signades de Webhook sense iniciar sessió. Desactivar-ho a l’organització o al departament impedeix immediatament crear webhooks entrants i que els existents activin fluxos.",
    },
    "automation.mentionGrantDays": {
      label: "Termini per aprovar mencions al Xat (dies)",
      description: "Dies de validesa de la sol·licitud de consentiment d’una menció nova. Per defecte, 7 dies.",
    },
    "automation.mentionInputHours": {
      label: "Espera de resposta en tasques per mencions del Xat (hores)",
      description: "Temps que la tasca espera que l’autor de la menció respongui a l’agent extern. El comptador de l’agent s’atura. Google Chat no publica cap valor. Aquí s’usen 24 hores per defecte.",
    },
    "automation.mentionTimeoutMs": {
      label: "Límit de temps de les tasques de l’agent extern (ms)",
      description: "Mil·lisegons des de l’enviament de la tasca fins a la resposta final de l’agent extern. Per defecte, 30 segons, com en les connexions externes.",
    },
    "automation.callbackSeconds": {
      label: "Espera màxima d’una crida de retorn (segons)",
      description: "Espera màxima de la crida de retorn del servei extern abans de passar a la branca de temps exhaurit. 86.400 segons són 24 hores. Cada pas pot esperar menys.",
    },
    "automation.connectionsPrivateOnly": {
      label: "Limita els fluxos als serveis propis",
      description: "Per evitar que les dades surtin de l’organització, només es permeten connexions externes marcades com a allotjades en equips propis. Els passos amb altres connexions s’aturen i indiquen aquest ajust.",
    },
    "automation.waitDays": {
      label: "Espera màxima per pas (dies)",
      description: "Màxim de dies que un pas espera una hora, un esdeveniment o una aprovació. Sense esdeveniment o resposta, l’espera caduca. Power Automate limita les execucions i aprovacions a 30 dies.",
    },
    "automation.peopleAddServers": {
      label: "Permet afegir servidors MCP personals",
      description: "A Configuració › Connexions, els membres poden afegir servidors MCP d’ús personal subjectes a la política de dades de l’organització. Els administradors els poden veure i desactivar a Consola d’administració › Connexions › Serveis externs i agents. Desactivat per defecte.",
    },
    "automation.researchWeb": {
      label: "Permet cerques web en la recerca dels fluxos",
      description: "Permet cercar al web a més de consultar el coneixement de l’espai de treball. Si la cerca web està desactivada o sense connectar, l’informe només fa servir aquest coneixement i n’indica el motiu.",
    },
  },
  "it-IT": {
    "automation.aiStepsPerRun": {
      label: "Passaggi IA per esecuzione",
      description: "Massimo di passaggi IA per esecuzione (Chiedi, Estrai, Riassumi, Classifica, Scrivi, Decidi). Non esiste un valore predefinito pubblicato. 50 limita le chiamate al modello per esecuzione.",
    },
    "automation.branchesPerFlow": {
      label: "Rami per flusso",
      description: "Massimo di passaggi con diramazione condizionale (Verifica condizione) per flusso. Il limite di 20 mantiene il flusso contenuto e leggibile.",
    },
    "automation.activeScheduledActionsPerPerson": {
      label: "Azioni pianificate attive dell’assistente per persona",
      description: "Massimo di flussi pianificati attivi contemporaneamente per persona con un passaggio IA o dell’agente dell’area di lavoro. Il valore predefinito di 10 coincide con il limite di Google Workspace.",
    },
    "automation.allowFlows": {
      label: "Consenti ai membri di creare flussi",
      description: "Consente ai membri di creare flussi. I flussi attivi continuano a funzionare. Un amministratore può sospenderli dall’elenco.",
    },
    "automation.blockedModules": {
      label: "Moduli bloccati nei flussi",
      description: "ID dei moduli (mail, chat) di cui i flussi non possono usare attivatori e passaggi. I flussi interessati non superano i controlli finché i moduli non sono riabilitati.",
    },
    "automation.loopItems": {
      label: "Elementi per ciclo",
      description: "Massimo di elementi per ciclo in un’esecuzione. Power Automate limita «Applica a ogni elemento» a 5.000 nel profilo a basse prestazioni.",
    },
    "automation.pauseAfterFailedRuns": {
      label: "Errori consecutivi prima della sospensione",
      description: "Dopo questo numero di errori consecutivi nelle esecuzioni reali il flusso viene sospeso indicando il motivo. Con 0 valgono i giorni indicati sotto.",
    },
    "automation.pauseAfterFailingDays": {
      label: "Giorni di errori prima della sospensione",
      description: "Il flusso viene sospeso dopo questi giorni di errori senza un’esecuzione reale riuscita. Power Automate disattiva i flussi dopo 14 giorni di errori. Con 0 non si sospende in base al tempo.",
    },
    "automation.runsPerDay": {
      label: "Esecuzioni giornaliere di un flusso",
      description: "Massimo di esecuzioni di un flusso in 24 ore. Gli eventi in eccesso vengono registrati senza esecuzione. Power Platform consente 6.000 richieste giornaliere per licenza Microsoft 365.",
    },
    "automation.stepsPerRun": {
      label: "Limite di passaggi per flusso",
      description: "Massimo di passaggi in un flusso e per esecuzione. Microsoft Power Automate consente 500 azioni per flusso di lavoro.",
    },
    "automation.personalConnections.policy": {
      label: "Chi può aggiungere connessioni dati personali",
      description: "Scegli chi può aggiungere connessioni personali a database o API nelle impostazioni. Nessuno, reparti o gruppi selezionati oppure tutti. Configurabile per reparto, per impostazione predefinita tutti in sola lettura.",
      options: { "nobody": "Nessuno", "selected": "Membri selezionati", "everyone": "Tutti" },
    },
    "automation.personalConnections.departmentIds": {
      label: "Reparti autorizzati ad aggiungere connessioni dati personali",
      description: "ID dei reparti che possono aggiungere connessioni personali con il criterio «Membri selezionati».",
    },
    "automation.personalConnections.groupIds": {
      label: "Gruppi autorizzati ad aggiungere connessioni dati personali",
      description: "ID dei gruppi che possono aggiungere connessioni personali con il criterio «Membri selezionati».",
    },
    "automation.personalConnections.outboundWrite": {
      label: "Scrittura esterna tramite connessioni personali",
      description: "Secondo la decisione 0042, scrivere fuori dall’area di lavoro tramite una connessione personale richiede un’approvazione esplicita preventiva (ask_first) oppure è vietato (forbidden). I livelli inferiori non possono allentare la regola.",
      options: { "forbidden": "Vietata", "ask_first": "Chiedi prima" },
    },
    "automation.runDetailsRetentionDays": {
      label: "Conservazione dei dettagli di esecuzione (giorni)",
      description: "Giorni di conservazione degli input e dei campioni di output dei passaggi completati prima dell’eliminazione automatica. Il valore predefinito è 30 giorni, in base alle cronologie di Microsoft Power Automate (28 giorni) e Zapier (30 giorni).",
    },
    "automation.incomingWebhooks.enabled": {
      label: "Webhook in ingresso per i flussi",
      description: "Consente di avviare i flussi tramite richieste HTTP firmate da webhook senza accesso. Disattivare l’opzione per l’organizzazione o il reparto blocca subito la creazione di webhook in ingresso e l’avvio dei flussi da quelli esistenti.",
    },
    "automation.mentionGrantDays": {
      label: "Tempo per approvare le menzioni in Chat (giorni)",
      description: "Giorni di validità della richiesta di consenso per una nuova menzione. Valore predefinito 7 giorni.",
    },
    "automation.mentionInputHours": {
      label: "Attesa di risposta per le attività da menzioni in Chat (ore)",
      description: "Tempo di attesa della risposta dell’autore della menzione all’agente esterno. Il timer dell’agente è sospeso. Google Chat non pubblica un valore. Qui il valore predefinito è 24 ore.",
    },
    "automation.mentionTimeoutMs": {
      label: "Tempo massimo delle attività dell’agente esterno (ms)",
      description: "Millisecondi dall’invio dell’attività alla risposta finale dell’agente esterno. Il limite predefinito è 30 secondi, come per le connessioni esterne.",
    },
    "automation.callbackSeconds": {
      label: "Attesa massima di una callback (secondi)",
      description: "Attesa massima della callback del servizio esterno prima di passare al ramo di timeout. 86.400 secondi equivalgono a 24 ore. Ogni passaggio può attendere meno.",
    },
    "automation.connectionsPrivateOnly": {
      label: "Limita i flussi ai servizi interni",
      description: "Per mantenere i dati nell’organizzazione, sono consentite solo connessioni esterne contrassegnate come ospitate su macchine proprie. Gli altri passaggi si fermano indicando questa impostazione.",
    },
    "automation.waitDays": {
      label: "Attesa massima per passaggio (giorni)",
      description: "Giorni massimi di attesa per un orario, un evento o un’approvazione in un passaggio. Senza evento o risposta l’attesa scade. Power Automate limita esecuzioni e approvazioni a 30 giorni.",
    },
    "automation.peopleAddServers": {
      label: "Consenti di aggiungere server MCP personali",
      description: "In Impostazioni › Connessioni i membri possono aggiungere server MCP per uso personale soggetti alle regole sui dati dell’organizzazione. Gli amministratori possono vederli e disattivarli in Console di amministrazione › Connessioni › Servizi esterni e agenti. Disattivato per impostazione predefinita.",
    },
    "automation.researchWeb": {
      label: "Consenti la ricerca sul Web nelle ricerche dei flussi",
      description: "Permette di cercare sul Web oltre che nelle conoscenze dell’area di lavoro. Se la ricerca Web è disattivata o non collegata, il rapporto usa solo tali conoscenze e indica il motivo.",
    },
  },
  "pt-BR": {
    "automation.aiStepsPerRun": {
      label: "Etapas de IA por execução",
      description: "Máximo de etapas de IA por execução (Perguntar, Extrair, Resumir, Classificar, Escrever, Decidir). Não há padrão publicado. O valor 50 limita as chamadas ao modelo por execução.",
    },
    "automation.branchesPerFlow": {
      label: "Ramificações por fluxo",
      description: "Máximo de etapas de ramificação condicional (Verificar condição) por fluxo. O limite de 20 mantém o fluxo enxuto e legível.",
    },
    "automation.activeScheduledActionsPerPerson": {
      label: "Ações programadas ativas do assistente por pessoa",
      description: "Máximo de fluxos programados ativos ao mesmo tempo por pessoa com etapa de IA ou do agente do espaço de trabalho. O padrão de 10 corresponde ao limite do Google Workspace.",
    },
    "automation.allowFlows": {
      label: "Permitir que os membros criem fluxos",
      description: "Permite aos membros criar fluxos. Os fluxos ativos continuam em execução. Um administrador pode pausá-los na lista.",
    },
    "automation.blockedModules": {
      label: "Módulos bloqueados em fluxos",
      description: "IDs dos módulos (mail, chat) cujos acionadores e etapas não podem ser usados em fluxos. Os fluxos afetados falham na verificação até a liberação dos módulos.",
    },
    "automation.loopItems": {
      label: "Itens por loop",
      description: "Máximo de itens por loop em uma execução. O Power Automate limita “Aplicar a cada” a 5.000 no perfil de baixo desempenho.",
    },
    "automation.pauseAfterFailedRuns": {
      label: "Falhas consecutivas antes da pausa",
      description: "O fluxo é pausado com a indicação do motivo após esse número de falhas consecutivas em execuções reais. Com 0, vale o prazo em dias abaixo.",
    },
    "automation.pauseAfterFailingDays": {
      label: "Dias de falha antes da pausa",
      description: "O fluxo é pausado após esse número de dias de falhas sem nenhuma execução real bem-sucedida. O Power Automate desativa fluxos após 14 dias de falhas. Com 0, nunca há pausa por tempo.",
    },
    "automation.runsPerDay": {
      label: "Execuções de um fluxo por dia",
      description: "Máximo de execuções de um fluxo em 24 horas. Os eventos excedentes são registrados sem execução. O Power Platform permite 6.000 solicitações diárias por licença do Microsoft 365.",
    },
    "automation.stepsPerRun": {
      label: "Limite de etapas por fluxo",
      description: "Máximo de etapas em um fluxo e por execução. O Microsoft Power Automate limita cada fluxo de trabalho a 500 ações.",
    },
    "automation.personalConnections.policy": {
      label: "Quem pode adicionar conexões de dados pessoais",
      description: "Escolha quem pode adicionar conexões pessoais a bancos de dados ou APIs nas configurações. Ninguém, departamentos ou grupos selecionados ou todos. Configurável por departamento, por padrão todos com acesso somente leitura.",
      options: { "nobody": "Ninguém", "selected": "Membros selecionados", "everyone": "Todos" },
    },
    "automation.personalConnections.departmentIds": {
      label: "Departamentos que podem adicionar conexões de dados pessoais",
      description: "IDs dos departamentos que podem adicionar conexões pessoais com a política “Membros selecionados”.",
    },
    "automation.personalConnections.groupIds": {
      label: "Grupos que podem adicionar conexões de dados pessoais",
      description: "IDs dos grupos que podem adicionar conexões pessoais com a política “Membros selecionados”.",
    },
    "automation.personalConnections.outboundWrite": {
      label: "Gravação externa por conexões pessoais",
      description: "Conforme a decisão 0042, gravar fora do espaço de trabalho por conexão pessoal exige aprovação explícita prévia (ask_first) ou é proibido (forbidden). Níveis inferiores não podem flexibilizar a regra.",
      options: { "forbidden": "Proibida", "ask_first": "Perguntar antes" },
    },
    "automation.runDetailsRetentionDays": {
      label: "Retenção dos detalhes de execução (dias)",
      description: "Dias de retenção das entradas e amostras de saída das etapas concluídas antes da exclusão automática. O padrão é 30 dias, com base nos históricos do Microsoft Power Automate (28 dias) e do Zapier (30 dias).",
    },
    "automation.incomingWebhooks.enabled": {
      label: "Webhooks de entrada para fluxos",
      description: "Permite acionar fluxos com solicitações HTTP assinadas de webhook sem login. Desativar na organização ou no departamento impede imediatamente a criação de webhooks de entrada e o acionamento de fluxos pelos existentes.",
    },
    "automation.mentionGrantDays": {
      label: "Prazo para aprovar menções no Chat (dias)",
      description: "Validade do pedido de consentimento de uma nova menção. O padrão é 7 dias.",
    },
    "automation.mentionInputHours": {
      label: "Espera por resposta em tarefas de menções do Chat (horas)",
      description: "Tempo que a tarefa aguarda a resposta do autor da menção ao agente externo. O contador do agente fica pausado. O Google Chat não publica um valor. Aqui o padrão é 24 horas.",
    },
    "automation.mentionTimeoutMs": {
      label: "Tempo limite das tarefas do agente externo (ms)",
      description: "Milissegundos entre o envio da tarefa e a resposta final do agente externo. O padrão é 30 segundos, como nas conexões externas.",
    },
    "automation.callbackSeconds": {
      label: "Espera máxima por retorno de chamada (segundos)",
      description: "Espera máxima pelo retorno do serviço externo antes de seguir pela ramificação de tempo esgotado. 86.400 segundos equivalem a 24 horas. Cada etapa pode esperar menos.",
    },
    "automation.connectionsPrivateOnly": {
      label: "Limitar fluxos a serviços próprios",
      description: "Para manter os dados na organização, só são permitidas conexões externas marcadas como executadas em máquinas próprias. Etapas com outras conexões param e indicam esta configuração.",
    },
    "automation.waitDays": {
      label: "Espera máxima por etapa (dias)",
      description: "Máximo de dias que uma etapa aguarda um horário, evento ou aprovação. Sem evento ou resposta, a espera expira. O Power Automate limita execuções e aprovações a 30 dias.",
    },
    "automation.peopleAddServers": {
      label: "Permitir adicionar servidores MCP pessoais",
      description: "Em Configurações › Conexões, os membros podem adicionar servidores MCP de uso pessoal sujeitos à política de dados da organização. Os administradores podem vê-los e desativá-los em Console do administrador › Conexões › Serviços externos e agentes. Desativado por padrão.",
    },
    "automation.researchWeb": {
      label: "Permitir buscas na Web em pesquisas de fluxos",
      description: "Permite pesquisar na Web além do conhecimento do espaço de trabalho. Se a busca na Web estiver desativada ou desconectada, o relatório usa apenas esse conhecimento e indica o motivo.",
    },
  },
  "ru-RU": {
    "automation.aiStepsPerRun": {
      label: "Шаги ИИ за запуск",
      description: "Максимум шагов ИИ за запуск (Спросить, Извлечь, Составить сводку, Классифицировать, Написать, Принять решение). Опубликованного значения по умолчанию нет. Предел 50 ограничивает число обращений к модели за запуск.",
    },
    "automation.branchesPerFlow": {
      label: "Ветви процесса",
      description: "Максимум шагов условного ветвления («Проверить условие») в процессе. Предел 20 ограничивает размер процесса и сохраняет его понятным.",
    },
    "automation.activeScheduledActionsPerPerson": {
      label: "Активные действия помощника по расписанию на человека",
      description: "Сколько процессов по расписанию с шагом ИИ или агента рабочего пространства один человек может включить одновременно. По умолчанию 10, как для действий по расписанию в Google Workspace.",
    },
    "automation.allowFlows": {
      label: "Разрешить участникам создавать процессы",
      description: "Разрешает участникам организации создавать процессы. Активные процессы продолжают работать. Администратор может приостановить их в списке.",
    },
    "automation.blockedModules": {
      label: "Модули, запрещённые в процессах",
      description: "Идентификаторы модулей (mail, chat), чьи триггеры и шаги запрещены в процессах. Такие процессы не пройдут проверку, пока модули снова не разрешат.",
    },
    "automation.loopItems": {
      label: "Число элементов в цикле",
      description: "Сколько элементов может обработать один цикл за запуск. В Power Automate для действия «Применить к каждому» в профиле низкой производительности предел составляет 5 000.",
    },
    "automation.pauseAfterFailedRuns": {
      label: "Число сбоев подряд до приостановки",
      description: "После этого числа сбоев подряд при реальных запусках процесс приостанавливается с указанием причины. При значении 0 применяется срок в днях ниже.",
    },
    "automation.pauseAfterFailingDays": {
      label: "Число дней со сбоями до приостановки",
      description: "После этого числа дней со сбоями без единого успешного реального запуска процесс приостанавливается. Power Automate отключает процессы после 14 дней сбоев. При 0 срок не учитывается.",
    },
    "automation.runsPerDay": {
      label: "Запуски процесса за день",
      description: "Максимум запусков процесса за 24 часа. Сверх лимита события только регистрируются. В Power Platform на лицензию Microsoft 365 разрешено 6 000 запросов в день.",
    },
    "automation.stepsPerRun": {
      label: "Лимит шагов процесса",
      description: "Предел числа шагов в процессе и за один запуск. В Microsoft Power Automate на один рабочий процесс допускается 500 действий.",
    },
    "automation.personalConnections.policy": {
      label: "Кто может добавлять личные подключения к данным",
      description: "Кто может добавлять личные подключения к базам данных или API в настройках. Никто, выбранные отделы или группы либо все. Настраивается по отделам, по умолчанию все с доступом только для чтения.",
      options: { "nobody": "Никто", "selected": "Выбранные участники", "everyone": "Все" },
    },
    "automation.personalConnections.departmentIds": {
      label: "Отделы с правом добавлять личные подключения к данным",
      description: "Идентификаторы отделов, которым при выборе «Выбранные участники» разрешено добавлять личные подключения к данным.",
    },
    "automation.personalConnections.groupIds": {
      label: "Группы с правом добавлять личные подключения к данным",
      description: "Идентификаторы групп, которым при выборе «Выбранные участники» разрешено добавлять личные подключения к данным.",
    },
    "automation.personalConnections.outboundWrite": {
      label: "Запись за пределы рабочего пространства через личные подключения",
      description: "Согласно решению 0042, запись за пределы рабочего пространства через личное подключение требует явного предварительного одобрения (ask_first) либо запрещена (forbidden). На нижних уровнях нельзя смягчать правило.",
      options: { "forbidden": "Запрещено", "ask_first": "Сначала спросить" },
    },
    "automation.runDetailsRetentionDays": {
      label: "Срок хранения сведений о запусках (дни)",
      description: "Сколько дней до автоудаления хранить входные данные и примеры результатов выполненных шагов. По умолчанию 30 дней с учётом сроков хранения истории запусков в Microsoft Power Automate (28 дней) и Zapier (30 дней).",
    },
    "automation.incomingWebhooks.enabled": {
      label: "Входящие вебхуки для процессов",
      description: "Позволяет запускать процессы подписанными HTTP-запросами вебхуков без входа в аккаунт. Отключение для организации или отдела немедленно запрещает создавать входящие вебхуки и запускать процессы через существующие.",
    },
    "automation.mentionGrantDays": {
      label: "Срок подтверждения упоминания в чате (дни)",
      description: "Сколько дней действует запрос согласия на новое упоминание. По умолчанию 7 дней.",
    },
    "automation.mentionInputHours": {
      label: "Ожидание ответа в задаче по упоминанию в чате (часы)",
      description: "Сколько задача ждёт ответа автора упоминания на вопрос внешнего агента. На это время отсчёт для агента приостанавливается. Google Chat не публикует такое значение. Здесь по умолчанию 24 часа.",
    },
    "automation.mentionTimeoutMs": {
      label: "Лимит времени задачи внешнего агента (мс)",
      description: "Время в миллисекундах от отправки задачи до окончательного ответа внешнего агента. По умолчанию 30 секунд, как для внешних подключений.",
    },
    "automation.callbackSeconds": {
      label: "Предельное ожидание обратного вызова (секунды)",
      description: "Сколько шаг ждёт обратного вызова внешнего сервиса до перехода на ветвь тайм-аута. 86 400 секунд — это 24 часа. Для отдельного шага можно задать меньший срок.",
    },
    "automation.connectionsPrivateOnly": {
      label: "Разрешить процессам только собственные сервисы организации",
      description: "Чтобы данные не покидали организацию, разрешены только внешние подключения с отметкой о работе на её оборудовании. Шаги с другими подключениями останавливаются со ссылкой на эту настройку.",
    },
    "automation.waitDays": {
      label: "Предельное ожидание на шаге (дни)",
      description: "Сколько дней шаг может ждать заданного времени, события или одобрения. Если события или ответа нет, ожидание завершается. В Power Automate срок выполнения и согласования — 30 дней.",
    },
    "automation.peopleAddServers": {
      label: "Разрешить добавлять личные серверы MCP",
      description: "В разделе «Настройки › Подключения» участники могут добавить серверы MCP для личного использования с соблюдением политики данных организации. Администраторы могут просмотреть и отключить их в разделе «Консоль администратора › Подключения › Внешние службы и агенты». По умолчанию отключено.",
    },
    "automation.researchWeb": {
      label: "Разрешить поиск в интернете при исследованиях в процессах",
      description: "Шаг исследования может искать в интернете и базе знаний рабочего пространства. Если веб-поиск отключён или не подключён, отчёт опирается только на базу знаний и указывает причину.",
    },
  },
  "pl-PL": {
    "automation.aiStepsPerRun": {
      label: "Kroki AI na uruchomienie",
      description: "Maksymalna liczba kroków AI na uruchomienie (Zapytaj, Wyodrębnij, Streść, Klasyfikuj, Napisz, Zdecyduj). Nie opublikowano wartości domyślnej. Wartość 50 ogranicza liczbę wywołań modelu.",
    },
    "automation.branchesPerFlow": {
      label: "Gałęzie przepływu",
      description: "Maksymalna liczba kroków rozgałęzienia warunkowego (Sprawdź warunek) w przepływie. Limit 20 ułatwia czytanie i ogranicza wielkość przepływu.",
    },
    "automation.activeScheduledActionsPerPerson": {
      label: "Aktywne zaplanowane działania asystenta na osobę",
      description: "Maksymalna liczba jednocześnie aktywnych zaplanowanych przepływów z krokiem AI lub agenta obszaru roboczego na osobę. Domyślna wartość 10 odpowiada limitowi Google Workspace.",
    },
    "automation.allowFlows": {
      label: "Zezwalaj członkom na tworzenie przepływów",
      description: "Pozwala członkom organizacji tworzyć przepływy. Aktywne przepływy nadal działają. Administrator może je wstrzymać na liście.",
    },
    "automation.blockedModules": {
      label: "Moduły zablokowane w przepływach",
      description: "Identyfikatory modułów (mail, chat), których wyzwalaczy i kroków nie można używać w przepływach. Takie przepływy nie przejdą kontroli do czasu ponownego zezwolenia na moduły.",
    },
    "automation.loopItems": {
      label: "Elementy przetwarzane w pętli",
      description: "Maksymalna liczba elementów jednej pętli w jednym uruchomieniu. Power Automate ogranicza „Zastosuj do każdego” do 5000 w profilu niskiej wydajności.",
    },
    "automation.pauseAfterFailedRuns": {
      label: "Liczba kolejnych niepowodzeń przed wstrzymaniem",
      description: "Po tylu kolejnych nieudanych uruchomieniach produkcyjnych przepływ zostaje wstrzymany z podaniem przyczyny. Przy 0 decyduje liczba dni poniżej.",
    },
    "automation.pauseAfterFailingDays": {
      label: "Dni niepowodzeń przed wstrzymaniem",
      description: "Po tylu dniach niepowodzeń bez udanego uruchomienia produkcyjnego przepływ zostaje wstrzymany. Power Automate wyłącza przepływy po 14 dniach niepowodzeń. Przy 0 nie ma wstrzymania na podstawie czasu.",
    },
    "automation.runsPerDay": {
      label: "Uruchomienia przepływu dziennie",
      description: "Maksymalna liczba uruchomień przepływu w ciągu 24 godzin. Dalsze zdarzenia są tylko rejestrowane. Power Platform pozwala na 6000 żądań dziennie na licencję Microsoft 365.",
    },
    "automation.stepsPerRun": {
      label: "Limit kroków przepływu",
      description: "Maksymalna liczba kroków w przepływie i w jednym uruchomieniu. Microsoft Power Automate pozwala na 500 akcji w przepływie pracy.",
    },
    "automation.personalConnections.policy": {
      label: "Kto może dodawać osobiste połączenia danych",
      description: "Kto może dodawać w ustawieniach osobiste połączenia z bazą danych lub API. Nikt, wybrane działy lub grupy albo wszyscy. Można ustawiać według działu, domyślnie wszyscy tylko do odczytu.",
      options: { "nobody": "Nikt", "selected": "Wybrani członkowie", "everyone": "Wszyscy" },
    },
    "automation.personalConnections.departmentIds": {
      label: "Działy uprawnione do dodawania osobistych połączeń danych",
      description: "Identyfikatory działów, które mogą dodawać osobiste połączenia danych po wybraniu opcji „Wybrani członkowie”.",
    },
    "automation.personalConnections.groupIds": {
      label: "Grupy uprawnione do dodawania osobistych połączeń danych",
      description: "Identyfikatory grup, które mogą dodawać osobiste połączenia danych po wybraniu opcji „Wybrani członkowie”.",
    },
    "automation.personalConnections.outboundWrite": {
      label: "Zapis poza obszarem roboczym przez połączenia osobiste",
      description: "Zgodnie z decyzją 0042 zapis poza obszarem roboczym przez osobiste połączenie wymaga uprzedniej wyraźnej zgody (ask_first) albo jest zabroniony (forbidden). Niższe poziomy nie mogą łagodzić tej zasady.",
      options: { "forbidden": "Zabroniony", "ask_first": "Najpierw zapytaj" },
    },
    "automation.runDetailsRetentionDays": {
      label: "Przechowywanie szczegółów uruchomienia (dni)",
      description: "Liczba dni przechowywania danych wejściowych i próbek wyników zakończonych kroków przed automatycznym usunięciem. Domyślnie 30 dni na podstawie historii uruchomień w Microsoft Power Automate (28 dni) i Zapier (30 dni).",
    },
    "automation.incomingWebhooks.enabled": {
      label: "Przychodzące webhooki dla przepływów",
      description: "Pozwala uruchamiać przepływy podpisanymi żądaniami HTTP webhooka bez logowania. Wyłączenie w organizacji lub dziale natychmiast blokuje tworzenie przychodzących webhooków oraz uruchamianie przepływów przez istniejące.",
    },
    "automation.mentionGrantDays": {
      label: "Czas na zatwierdzenie wzmianki na czacie (dni)",
      description: "Okres ważności prośby o zgodę związanej z nową wzmianką. Domyślnie 7 dni.",
    },
    "automation.mentionInputHours": {
      label: "Czas oczekiwania na odpowiedź w zadaniu ze wzmianki na czacie (godziny)",
      description: "Czas oczekiwania zadania na odpowiedź autora wzmianki na pytanie zewnętrznego agenta. Licznik agenta jest wtedy wstrzymany. Google Chat nie podaje wartości. Tutaj domyślnie 24 godziny.",
    },
    "automation.mentionTimeoutMs": {
      label: "Limit czasu zadania zewnętrznego agenta (ms)",
      description: "Czas w milisekundach od wysłania zadania do ostatecznej odpowiedzi zewnętrznego agenta. Domyślnie 30 sekund jak dla połączeń zewnętrznych.",
    },
    "automation.callbackSeconds": {
      label: "Maksymalny czas oczekiwania na wywołanie zwrotne (sekundy)",
      description: "Maksymalne oczekiwanie na wywołanie zwrotne z usługi zewnętrznej przed przejściem do gałęzi przekroczenia czasu. 86 400 sekund to 24 godziny. Krok może czekać krócej.",
    },
    "automation.connectionsPrivateOnly": {
      label: "Ogranicz przepływy do własnych usług organizacji",
      description: "Aby dane nie opuszczały organizacji, dozwolone są tylko połączenia zewnętrzne oznaczone jako działające na jej sprzęcie. Kroki z innymi połączeniami zatrzymują się ze wskazaniem tego ustawienia.",
    },
    "automation.waitDays": {
      label: "Maksymalny czas oczekiwania na kroku (dni)",
      description: "Ile dni krok może czekać na określony czas, zdarzenie lub zatwierdzenie. Przy braku zdarzenia lub odpowiedzi oczekiwanie wygasa. Power Automate ogranicza wykonania i zatwierdzenia do 30 dni.",
    },
    "automation.peopleAddServers": {
      label: "Zezwalaj na dodawanie osobistych serwerów MCP",
      description: "W sekcji Ustawienia › Połączenia członkowie mogą dodawać serwery MCP na własny użytek zgodnie z zasadami organizacji dotyczącymi danych. Administratorzy mogą je sprawdzać i wyłączać w sekcji Konsola administracyjna › Połączenia › Usługi zewnętrzne i agenci. Domyślnie wyłączone.",
    },
    "automation.researchWeb": {
      label: "Zezwalaj na wyszukiwanie w internecie w badaniach przepływów",
      description: "Krok badania może przeszukiwać internet i wiedzę obszaru roboczego. Gdy wyszukiwarka internetowa jest wyłączona lub niepodłączona, raport opiera się tylko na tej wiedzy i podaje przyczynę.",
    },
  },
  "sk-SK": {
    "automation.aiStepsPerRun": {
      label: "Kroky AI na spustenie",
      description: "Najvyšší počet krokov AI na spustenie (Opýtať sa, Extrahovať, Zhrnúť, Klasifikovať, Napísať, Rozhodnúť). Predvolená hodnota nebola zverejnená. Hodnota 50 obmedzuje počet volaní modelu.",
    },
    "automation.branchesPerFlow": {
      label: "Vetvy toku",
      description: "Najvyšší počet krokov podmieneného vetvenia (Skontrolovať podmienku) v toku. Limit 20 udrží tok prehľadný a primerane veľký.",
    },
    "automation.activeScheduledActionsPerPerson": {
      label: "Aktívne plánované akcie asistenta na osobu",
      description: "Najvyšší počet súčasne aktívnych plánovaných tokov s krokom AI alebo agenta pracovného priestoru na osobu. Predvolená hodnota 10 zodpovedá limitu Google Workspace.",
    },
    "automation.allowFlows": {
      label: "Povoliť členom vytvárať toky",
      description: "Umožní členom organizácie vytvárať toky. Aktívne toky bežia ďalej. Správca ich môže pozastaviť v zozname.",
    },
    "automation.blockedModules": {
      label: "Moduly zakázané v tokoch",
      description: "Identifikátory modulov (mail, chat), ktorých spúšťače a kroky sú v tokoch zakázané. Dotknuté toky neprejdú kontrolou až do opätovného povolenia modulov.",
    },
    "automation.loopItems": {
      label: "Počet položiek v cykle",
      description: "Najvyšší počet položiek jedného cyklu pri jednom spustení. Power Automate obmedzuje operáciu „Použiť na každú položku“ pri nízkom výkone na 5 000.",
    },
    "automation.pauseAfterFailedRuns": {
      label: "Počet zlyhaní za sebou do pozastavenia",
      description: "Po tomto počte zlyhaní ostrých spustení za sebou sa tok pozastaví s uvedením dôvodu. Pri hodnote 0 rozhoduje počet dní nižšie.",
    },
    "automation.pauseAfterFailingDays": {
      label: "Počet dní zlyhávania do pozastavenia",
      description: "Tok sa pozastaví po toľkých dňoch zlyhávania bez úspešného ostrého spustenia. Power Automate vypína toky po 14 dňoch zlyhávania. Pri 0 sa tok podľa času nepozastaví.",
    },
    "automation.runsPerDay": {
      label: "Spustenia toku za deň",
      description: "Najviac spustení toku za 24 hodín. Ďalšie udalosti sa iba zaznamenajú. Power Platform povoľuje 6 000 požiadaviek denne na licenciu Microsoft 365.",
    },
    "automation.stepsPerRun": {
      label: "Limit krokov toku",
      description: "Najvyšší počet krokov v toku aj pri jednom spustení. Microsoft Power Automate povoľuje 500 akcií na pracovný postup.",
    },
    "automation.personalConnections.policy": {
      label: "Kto môže pridávať osobné dátové pripojenia",
      description: "Kto smie v nastaveniach pridať osobné pripojenia k databáze alebo API. Nikto, vybrané oddelenia či skupiny alebo všetci. Možno nastaviť podľa oddelenia, predvolene všetci iba na čítanie.",
      options: { "nobody": "Nikto", "selected": "Vybraní členovia", "everyone": "Všetci" },
    },
    "automation.personalConnections.departmentIds": {
      label: "Oddelenia oprávnené pridávať osobné dátové pripojenia",
      description: "Identifikátory oddelení, ktoré môžu pri voľbe „Vybraní členovia“ pridávať osobné dátové pripojenia.",
    },
    "automation.personalConnections.groupIds": {
      label: "Skupiny oprávnené pridávať osobné dátové pripojenia",
      description: "Identifikátory skupín, ktoré môžu pri voľbe „Vybraní členovia“ pridávať osobné dátové pripojenia.",
    },
    "automation.personalConnections.outboundWrite": {
      label: "Zápis mimo pracovného priestoru cez osobné pripojenia",
      description: "Podľa rozhodnutia 0042 zápis mimo pracovného priestoru cez osobné pripojenie vyžaduje výslovné schválenie vopred (ask_first) alebo je zakázaný (forbidden). Nižšie úrovne nesmú pravidlo zmierniť.",
      options: { "forbidden": "Zakázané", "ask_first": "Najprv sa opýtať" },
    },
    "automation.runDetailsRetentionDays": {
      label: "Uchovávanie podrobností spustenia (dni)",
      description: "Počet dní uchovávania vstupov a vzoriek výstupov dokončených krokov pred automatickým odstránením. Predvolene 30 dní podľa histórie spustení Microsoft Power Automate (28 dní) a Zapier (30 dní).",
    },
    "automation.incomingWebhooks.enabled": {
      label: "Prichádzajúce webhooky pre toky",
      description: "Povolí spúšťať toky podpísanými požiadavkami HTTP webhookov bez prihlásenia. Vypnutie pre organizáciu alebo oddelenie okamžite zablokuje vytváranie prichádzajúcich webhookov aj spúšťanie tokov existujúcimi webhookmi.",
    },
    "automation.mentionGrantDays": {
      label: "Lehota na schválenie zmienky v čete (dni)",
      description: "Platnosť žiadosti o súhlas pri novej zmienke. Predvolene 7 dní.",
    },
    "automation.mentionInputHours": {
      label: "Čakanie na odpoveď pri úlohe zo zmienky v čete (hodiny)",
      description: "Ako dlho úloha čaká na odpoveď autora zmienky na otázku externého agenta. Časovač agenta sa pozastaví. Google Chat hodnotu neuvádza. Tu je predvolených 24 hodín.",
    },
    "automation.mentionTimeoutMs": {
      label: "Časový limit úlohy externého agenta (ms)",
      description: "Čas v milisekundách od odoslania úlohy po konečnú odpoveď externého agenta. Predvolene 30 sekúnd ako pri externých pripojeniach.",
    },
    "automation.callbackSeconds": {
      label: "Najdlhšie čakanie na spätné volanie (sekundy)",
      description: "Najdlhšie čakanie na spätné volanie externej služby pred prechodom na vetvu časového limitu. 86 400 sekúnd je 24 hodín. Krok môže čakať kratšie.",
    },
    "automation.connectionsPrivateOnly": {
      label: "Obmedziť toky na vlastné služby organizácie",
      description: "Aby údaje neopustili organizáciu, povolia sa iba externé pripojenia označené ako prevádzkované na jej zariadeniach. Kroky s iným pripojením sa zastavia a uvedú toto nastavenie.",
    },
    "automation.waitDays": {
      label: "Najdlhšie čakanie v kroku (dni)",
      description: "Najviac dní, ktoré krok čaká na čas, udalosť alebo schválenie. Bez udalosti alebo odpovede čakanie vyprší. Power Automate obmedzuje spustenia a schvaľovanie na 30 dní.",
    },
    "automation.peopleAddServers": {
      label: "Povoliť pridávanie osobných serverov MCP",
      description: "V časti Nastavenia › Pripojenia môžu členovia pridať servery MCP na osobné použitie podľa pravidiel organizácie pre údaje. Správcovia ich môžu zobraziť a vypnúť v časti Správcovská konzola › Pripojenia › Externé služby a agenti. Predvolene vypnuté.",
    },
    "automation.researchWeb": {
      label: "Povoliť webové vyhľadávanie pri prieskume v tokoch",
      description: "Krok prieskumu môže hľadať na webe aj v znalostiach pracovného priestoru. Ak je webové vyhľadávanie vypnuté alebo nepripojené, správa použije iba tieto znalosti a uvedie dôvod.",
    },
  },
  "id-ID": {
    "automation.aiStepsPerRun": {
      label: "Langkah AI per eksekusi",
      description: "Jumlah maksimum langkah AI per eksekusi (Tanya, Ekstrak, Ringkas, Klasifikasikan, Tulis, Putuskan). Tidak ada nilai default yang dipublikasikan. Nilai 50 membatasi panggilan model per eksekusi.",
    },
    "automation.branchesPerFlow": {
      label: "Cabang per alur",
      description: "Maksimum langkah cabang bersyarat (Periksa kondisi) per alur. Batas 20 menjaga alur tetap ringkas dan mudah dibaca.",
    },
    "automation.activeScheduledActionsPerPerson": {
      label: "Tindakan asisten terjadwal aktif per orang",
      description: "Jumlah maksimum alur terjadwal dengan langkah AI atau agen ruang kerja yang dapat diaktifkan sekaligus per orang. Default 10, sesuai batas tindakan terjadwal Google Workspace.",
    },
    "automation.allowFlows": {
      label: "Izinkan anggota membuat alur",
      description: "Mengizinkan anggota organisasi membuat alur. Alur aktif tetap berjalan. Administrator dapat menjedanya dari daftar.",
    },
    "automation.blockedModules": {
      label: "Modul yang diblokir dalam alur",
      description: "ID modul (mail, chat) yang pemicu dan langkahnya tidak boleh digunakan alur. Alur terkait gagal diperiksa sampai modul diizinkan lagi.",
    },
    "automation.loopItems": {
      label: "Item per perulangan",
      description: "Jumlah maksimum item per perulangan dalam satu eksekusi. Power Automate membatasi “Terapkan ke setiap item” hingga 5.000 pada profil performa rendah.",
    },
    "automation.pauseAfterFailedRuns": {
      label: "Jumlah kegagalan beruntun sebelum dijeda",
      description: "Alur dijeda dengan alasan setelah eksekusi nyata gagal berturut-turut sebanyak ini. Nilai 0 mengikuti jumlah hari di bawah.",
    },
    "automation.pauseAfterFailingDays": {
      label: "Jumlah hari gagal sebelum dijeda",
      description: "Alur dijeda setelah gagal selama jumlah hari ini tanpa eksekusi nyata yang berhasil. Power Automate menonaktifkan alur setelah 14 hari gagal. Nilai 0 meniadakan jeda berdasarkan waktu.",
    },
    "automation.runsPerDay": {
      label: "Eksekusi alur per hari",
      description: "Jumlah maksimum eksekusi satu alur dalam 24 jam. Peristiwa selebihnya hanya dicatat. Power Platform mengizinkan 6.000 permintaan per hari per lisensi Microsoft 365.",
    },
    "automation.stepsPerRun": {
      label: "Batas langkah per alur",
      description: "Jumlah maksimum langkah dalam satu alur dan per eksekusi. Microsoft Power Automate membatasi 500 tindakan per alur kerja.",
    },
    "automation.personalConnections.policy": {
      label: "Siapa yang dapat menambahkan koneksi data pribadi",
      description: "Pilih siapa yang dapat menambahkan koneksi pribadi ke database atau API di setelan. Tidak ada, departemen atau grup tertentu, atau semua orang. Dapat diatur per departemen, default semua orang hanya baca.",
      options: { "nobody": "Tidak ada", "selected": "Anggota tertentu", "everyone": "Semua orang" },
    },
    "automation.personalConnections.departmentIds": {
      label: "Departemen yang boleh menambahkan koneksi data pribadi",
      description: "ID departemen yang boleh menambahkan koneksi data pribadi jika kebijakan disetel ke “Anggota tertentu”.",
    },
    "automation.personalConnections.groupIds": {
      label: "Grup yang boleh menambahkan koneksi data pribadi",
      description: "ID grup yang boleh menambahkan koneksi data pribadi jika kebijakan disetel ke “Anggota tertentu”.",
    },
    "automation.personalConnections.outboundWrite": {
      label: "Penulisan ke luar ruang kerja melalui koneksi pribadi",
      description: "Sesuai keputusan 0042, penulisan ke luar ruang kerja melalui koneksi pribadi wajib mendapat persetujuan eksplisit terlebih dahulu (ask_first) atau dilarang (forbidden). Tingkat di bawahnya tidak dapat melonggarkan aturan ini.",
      options: { "forbidden": "Dilarang", "ask_first": "Tanya dahulu" },
    },
    "automation.runDetailsRetentionDays": {
      label: "Retensi detail eksekusi (hari)",
      description: "Jumlah hari penyimpanan input dan sampel output langkah yang selesai sebelum dihapus otomatis. Default 30 hari, mengacu pada retensi histori Microsoft Power Automate (28 hari) dan Zapier (30 hari).",
    },
    "automation.incomingWebhooks.enabled": {
      label: "Webhook masuk untuk alur",
      description: "Mengizinkan alur dipicu oleh permintaan HTTP webhook bertanda tangan tanpa login. Menonaktifkannya di organisasi atau departemen langsung memblokir pembuatan webhook masuk dan mencegah webhook lama memicu alur.",
    },
    "automation.mentionGrantDays": {
      label: "Batas persetujuan sebutan di Chat (hari)",
      description: "Masa berlaku permintaan persetujuan untuk sebutan baru. Default 7 hari.",
    },
    "automation.mentionInputHours": {
      label: "Waktu tunggu jawaban tugas sebutan di Chat (jam)",
      description: "Waktu tunggu tugas hingga pembuat sebutan menjawab pertanyaan agen eksternal. Penghitung waktu agen dijeda selama menunggu. Google Chat tidak menerbitkan angka ini. Default di sini 24 jam.",
    },
    "automation.mentionTimeoutMs": {
      label: "Batas waktu tugas agen eksternal (ms)",
      description: "Milidetik sejak tugas dikirim hingga jawaban akhir agen eksternal diterima. Default 30 detik, sama dengan batas koneksi eksternal.",
    },
    "automation.callbackSeconds": {
      label: "Waktu tunggu maksimum panggilan balik (detik)",
      description: "Waktu tunggu maksimum panggilan balik layanan eksternal sebelum masuk ke cabang batas waktu. 86.400 detik sama dengan 24 jam. Tiap langkah dapat menunggu lebih singkat.",
    },
    "automation.connectionsPrivateOnly": {
      label: "Batasi alur ke layanan milik organisasi",
      description: "Agar data tidak keluar dari organisasi, hanya koneksi eksternal yang ditandai berjalan di mesin organisasi yang diizinkan. Langkah dengan koneksi lain berhenti dan menunjukkan setelan ini.",
    },
    "automation.waitDays": {
      label: "Batas tunggu per langkah (hari)",
      description: "Jumlah hari maksimum satu langkah menunggu waktu, peristiwa, atau persetujuan. Jika tidak ada peristiwa atau jawaban, penantian berakhir. Power Automate membatasi eksekusi dan persetujuan hingga 30 hari.",
    },
    "automation.peopleAddServers": {
      label: "Izinkan penambahan server MCP pribadi",
      description: "Di Setelan › Koneksi, anggota dapat menambahkan server MCP untuk penggunaan pribadi sesuai kebijakan data organisasi. Administrator dapat melihat dan menonaktifkannya di Konsol admin › Koneksi › Layanan eksternal dan agen. Nonaktif secara default.",
    },
    "automation.researchWeb": {
      label: "Izinkan pencarian web dalam riset alur",
      description: "Langkah riset dapat menelusuri web dan pengetahuan ruang kerja. Jika pencarian web nonaktif atau tidak terhubung, laporan hanya memakai pengetahuan ruang kerja dan menyebutkan alasannya.",
    },
  },
  "vi-VN": {
    "automation.aiStepsPerRun": {
      label: "Số bước AI mỗi lần chạy",
      description: "Số bước AI tối đa mỗi lần chạy (Hỏi, Trích xuất, Tóm tắt, Phân loại, Viết, Quyết định). Chưa có mặc định công bố. Đặt 50 để giới hạn số lần gọi mô hình.",
    },
    "automation.branchesPerFlow": {
      label: "Số nhánh mỗi luồng",
      description: "Số bước rẽ nhánh có điều kiện (Kiểm tra điều kiện) tối đa mỗi luồng. Giới hạn 20 giúp luồng gọn và dễ đọc.",
    },
    "automation.activeScheduledActionsPerPerson": {
      label: "Tác vụ trợ lý đã lên lịch đang bật mỗi người",
      description: "Số luồng theo lịch có bước AI hoặc tác nhân không gian làm việc mà mỗi người được bật cùng lúc. Mặc định 10, bằng giới hạn tác vụ theo lịch của Google Workspace.",
    },
    "automation.allowFlows": {
      label: "Cho phép thành viên tạo luồng",
      description: "Cho phép thành viên tổ chức tạo luồng. Các luồng đang bật vẫn chạy. Quản trị viên có thể tạm dừng trong danh sách.",
    },
    "automation.blockedModules": {
      label: "Mô-đun bị chặn trong luồng",
      description: "ID mô-đun (mail, chat) có điều kiện kích hoạt và bước bị cấm trong luồng. Luồng sử dụng chúng không vượt qua kiểm tra cho đến khi mô-đun được phép trở lại.",
    },
    "automation.loopItems": {
      label: "Số mục mỗi vòng lặp",
      description: "Số mục tối đa một vòng lặp xử lý trong mỗi lần chạy. Power Automate giới hạn “Áp dụng cho từng mục” ở 5.000 trong cấu hình hiệu năng thấp.",
    },
    "automation.pauseAfterFailedRuns": {
      label: "Số lần thất bại liên tiếp trước khi tạm dừng",
      description: "Luồng tạm dừng kèm lý do sau số lần chạy thực tế thất bại liên tiếp này. Đặt 0 để áp dụng số ngày bên dưới.",
    },
    "automation.pauseAfterFailingDays": {
      label: "Số ngày thất bại trước khi tạm dừng",
      description: "Luồng tạm dừng sau số ngày thất bại này mà không có lần chạy thực tế nào thành công. Power Automate tắt luồng sau 14 ngày thất bại. Đặt 0 để không tạm dừng theo thời gian.",
    },
    "automation.runsPerDay": {
      label: "Số lần chạy mỗi luồng trong ngày",
      description: "Số lần tối đa một luồng được chạy trong 24 giờ. Sự kiện vượt hạn mức chỉ được ghi lại. Power Platform cho phép 6.000 yêu cầu mỗi ngày trên mỗi giấy phép Microsoft 365.",
    },
    "automation.stepsPerRun": {
      label: "Giới hạn số bước mỗi luồng",
      description: "Số bước tối đa trong một luồng và mỗi lần chạy. Microsoft Power Automate giới hạn 500 hành động cho mỗi quy trình.",
    },
    "automation.personalConnections.policy": {
      label: "Ai có thể thêm kết nối dữ liệu cá nhân",
      description: "Chọn người được thêm kết nối cơ sở dữ liệu hoặc API cá nhân trong cài đặt. Không ai, phòng ban hoặc nhóm được chọn, hay mọi người. Có thể đặt theo phòng ban, mặc định mọi người chỉ có quyền đọc.",
      options: { "nobody": "Không ai", "selected": "Thành viên được chọn", "everyone": "Mọi người" },
    },
    "automation.personalConnections.departmentIds": {
      label: "Phòng ban được thêm kết nối dữ liệu cá nhân",
      description: "ID các phòng ban được thêm kết nối dữ liệu cá nhân khi áp dụng chính sách “Thành viên được chọn”.",
    },
    "automation.personalConnections.groupIds": {
      label: "Nhóm được thêm kết nối dữ liệu cá nhân",
      description: "ID các nhóm được thêm kết nối dữ liệu cá nhân khi áp dụng chính sách “Thành viên được chọn”.",
    },
    "automation.personalConnections.outboundWrite": {
      label: "Ghi ra ngoài không gian làm việc qua kết nối cá nhân",
      description: "Theo quyết định 0042, ghi ra ngoài không gian làm việc qua kết nối cá nhân phải được phê duyệt rõ ràng trước (ask_first) hoặc bị cấm (forbidden). Cấp dưới không thể nới lỏng quy tắc này.",
      options: { "forbidden": "Cấm", "ask_first": "Hỏi trước" },
    },
    "automation.runDetailsRetentionDays": {
      label: "Thời gian lưu chi tiết lần chạy (ngày)",
      description: "Số ngày lưu đầu vào và mẫu đầu ra của các bước đã hoàn thành trước khi tự động xóa. Mặc định 30 ngày, dựa trên thời hạn lưu lịch sử chạy của Microsoft Power Automate (28 ngày) và Zapier (30 ngày).",
    },
    "automation.incomingWebhooks.enabled": {
      label: "Webhook đến cho luồng",
      description: "Cho phép kích hoạt luồng bằng yêu cầu HTTP đã ký qua webhook mà không cần đăng nhập. Tắt ở cấp tổ chức hoặc phòng ban sẽ chặn ngay việc tạo webhook đến và ngăn webhook hiện có kích hoạt luồng.",
    },
    "automation.mentionGrantDays": {
      label: "Thời hạn phê duyệt lượt đề cập trong Trò chuyện (ngày)",
      description: "Số ngày yêu cầu đồng ý từ lượt đề cập mới có hiệu lực. Mặc định 7 ngày.",
    },
    "automation.mentionInputHours": {
      label: "Thời gian chờ trả lời cho nhiệm vụ từ lượt đề cập trong Trò chuyện (giờ)",
      description: "Thời gian nhiệm vụ chờ người tạo lượt đề cập trả lời câu hỏi của tác nhân bên ngoài. Đồng hồ của tác nhân tạm dừng khi chờ. Google Chat không công bố giá trị này. Mặc định ở đây là 24 giờ.",
    },
    "automation.mentionTimeoutMs": {
      label: "Thời hạn nhiệm vụ của tác nhân bên ngoài (ms)",
      description: "Số mili giây từ khi gửi nhiệm vụ đến khi nhận câu trả lời cuối của tác nhân bên ngoài. Mặc định 30 giây, như giới hạn kết nối bên ngoài.",
    },
    "automation.callbackSeconds": {
      label: "Thời gian chờ lệnh gọi lại tối đa (giây)",
      description: "Thời gian tối đa một bước chờ dịch vụ bên ngoài gọi lại trước khi chuyển sang nhánh hết thời gian. 86.400 giây bằng 24 giờ. Từng bước có thể chờ ít hơn.",
    },
    "automation.connectionsPrivateOnly": {
      label: "Giới hạn luồng ở dịch vụ riêng của tổ chức",
      description: "Để dữ liệu không ra khỏi tổ chức, chỉ cho phép kết nối bên ngoài được đánh dấu chạy trên máy của tổ chức. Bước dùng kết nối khác sẽ dừng và nêu cài đặt này.",
    },
    "automation.waitDays": {
      label: "Số ngày chờ tối đa mỗi bước",
      description: "Số ngày tối đa một bước chờ thời điểm, sự kiện hoặc phê duyệt. Hết hạn thì dừng chờ dù chưa có sự kiện hoặc phản hồi. Power Automate giới hạn thời gian chạy và phê duyệt ở 30 ngày.",
    },
    "automation.peopleAddServers": {
      label: "Cho phép thêm máy chủ MCP cá nhân",
      description: "Trong Cài đặt › Kết nối, thành viên có thể thêm máy chủ MCP chỉ cho mình dùng theo chính sách dữ liệu của tổ chức. Quản trị viên có thể xem và tắt chúng trong Bảng điều khiển quản trị › Kết nối › Dịch vụ bên ngoài và tác nhân. Mặc định tắt.",
    },
    "automation.researchWeb": {
      label: "Cho phép tìm kiếm trên web khi nghiên cứu trong luồng",
      description: "Bước nghiên cứu có thể tìm trên web và trong tri thức của không gian làm việc. Khi tìm kiếm web bị tắt hoặc chưa kết nối, báo cáo chỉ dùng tri thức nội bộ và nêu lý do.",
    },
  },
  "ar-SA": {
    "automation.aiStepsPerRun": {
      label: "خطوات الذكاء الاصطناعي لكل تشغيل",
      description: "أقصى عدد لخطوات الذكاء الاصطناعي في التشغيل (طرح سؤال، استخراج، تلخيص، تصنيف، كتابة، اتخاذ قرار). لا توجد قيمة تلقائية منشورة. تحدّ القيمة 50 من استدعاءات النموذج في كل تشغيل.",
    },
    "automation.branchesPerFlow": {
      label: "الفروع في كل تدفّق",
      description: "أقصى عدد خطوات تفرّع شرطي (التحقّق من الشرط) في التدفّق. يحافظ الحد 20 على حجم مناسب وسهولة القراءة.",
    },
    "automation.activeScheduledActionsPerPerson": {
      label: "إجراءات المساعد المجدولة النشطة لكل شخص",
      description: "أقصى عدد تدفّقات مجدولة تتضمن خطوة ذكاء اصطناعي أو وكيل مساحة العمل يمكن لشخص تفعيلها معًا. القيمة التلقائية 10، مثل حد الإجراءات المجدولة في Google Workspace.",
    },
    "automation.allowFlows": {
      label: "السماح للأعضاء بإنشاء تدفّقات",
      description: "يتيح لأعضاء المؤسسة إنشاء تدفّقات. تستمر التدفّقات المفعّلة بالعمل ويمكن للمشرف إيقافها مؤقتًا من القائمة.",
    },
    "automation.blockedModules": {
      label: "الوحدات المحظورة في التدفّقات",
      description: "معرّفات الوحدات (mail، chat) التي يُحظر استخدام مشغّلاتها وخطواتها في التدفّقات. تفشل التدفّقات المتأثرة في الفحص حتى يُسمح بالوحدات مجددًا.",
    },
    "automation.loopItems": {
      label: "العناصر في كل حلقة",
      description: "أقصى عدد عناصر تعالجها حلقة واحدة في كل تشغيل. يحدّد Power Automate سقف «تطبيق على كل عنصر» في ملف الأداء المنخفض بـ 5,000 عنصر.",
    },
    "automation.pauseAfterFailedRuns": {
      label: "مرات الفشل المتتالية قبل الإيقاف المؤقت",
      description: "يتوقف التدفّق مؤقتًا مع ذكر السبب بعد هذا العدد من الإخفاقات المتتالية في التشغيل الفعلي. عند ضبطه على 0 يُعتمد عدد الأيام أدناه.",
    },
    "automation.pauseAfterFailingDays": {
      label: "أيام الفشل قبل الإيقاف المؤقت",
      description: "يتوقف التدفّق مؤقتًا بعد هذا العدد من أيام الفشل دون تشغيل فعلي ناجح. يعطّل Power Automate التدفّق بعد 14 يومًا من الفشل. تلغي القيمة 0 الإيقاف حسب المدة.",
    },
    "automation.runsPerDay": {
      label: "عدد مرات تشغيل التدفّق يوميًا",
      description: "أقصى عدد مرات تشغيل التدفّق خلال 24 ساعة. تُسجّل الأحداث الإضافية دون تشغيل. يسمح Power Platform بعدد 6,000 طلب يوميًا لكل ترخيص Microsoft 365.",
    },
    "automation.stepsPerRun": {
      label: "الحد الأقصى للخطوات في كل تدفّق",
      description: "أقصى عدد خطوات في تدفّق واحد وفي كل تشغيل. يحدّد Microsoft Power Automate سقفًا قدره 500 إجراء لكل سير عمل.",
    },
    "automation.personalConnections.policy": {
      label: "من يمكنه إضافة اتصالات بيانات شخصية",
      description: "حدّد من يمكنه إضافة اتصالات شخصية بقواعد البيانات أو API في الإعدادات. لا أحد أو أقسام ومجموعات محدّدة أو الجميع. يمكن الضبط لكل قسم، والتلقائي هو الجميع للقراءة فقط.",
      options: { "nobody": "لا أحد", "selected": "الأعضاء المحدّدون", "everyone": "الجميع" },
    },
    "automation.personalConnections.departmentIds": {
      label: "الأقسام المسموح لها بإضافة اتصالات بيانات شخصية",
      description: "معرّفات الأقسام التي يمكنها إضافة اتصالات بيانات شخصية عند اختيار «الأعضاء المحدّدون».",
    },
    "automation.personalConnections.groupIds": {
      label: "المجموعات المسموح لها بإضافة اتصالات بيانات شخصية",
      description: "معرّفات المجموعات التي يمكنها إضافة اتصالات بيانات شخصية عند اختيار «الأعضاء المحدّدون».",
    },
    "automation.personalConnections.outboundWrite": {
      label: "الكتابة خارج مساحة العمل عبر الاتصالات الشخصية",
      description: "وفق القرار 0042، تتطلب الكتابة خارج مساحة العمل عبر اتصال شخصي موافقة صريحة مسبقة (ask_first) أو تُحظر (forbidden). لا يمكن للمستويات الأدنى تخفيف هذا القيد.",
      options: { "forbidden": "محظور", "ask_first": "السؤال أولًا" },
    },
    "automation.runDetailsRetentionDays": {
      label: "مدة الاحتفاظ بتفاصيل التشغيل (بالأيام)",
      description: "عدد أيام الاحتفاظ بمدخلات الخطوات المكتملة وعيّنات مخرجاتها قبل الحذف التلقائي. المدة التلقائية 30 يومًا استنادًا إلى سجل التشغيل في Microsoft Power Automate (28 يومًا) وZapier (30 يومًا).",
    },
    "automation.incomingWebhooks.enabled": {
      label: "طلبات Webhook الواردة للتدفّقات",
      description: "يسمح بتشغيل التدفّقات عبر طلبات HTTP موقّعة باستخدام Webhook دون تسجيل دخول. يؤدي إيقافه للمؤسسة أو القسم فورًا إلى منع إنشاء نقاط Webhook واردة جديدة ومنع النقاط الحالية من تشغيل التدفّقات.",
    },
    "automation.mentionGrantDays": {
      label: "مهلة الموافقة على الإشارات في الدردشة (بالأيام)",
      description: "مدة صلاحية طلب الموافقة الناتج عن إشارة جديدة. المدة التلقائية 7 أيام.",
    },
    "automation.mentionInputHours": {
      label: "انتظار الرد في مهام إشارات الدردشة (بالساعات)",
      description: "مدة انتظار المهمة لردّ صاحب الإشارة على سؤال الوكيل الخارجي. يتوقف مؤقّت الوكيل أثناء الانتظار. لا ينشر Google Chat قيمة كهذه والمدة التلقائية هنا 24 ساعة.",
    },
    "automation.mentionTimeoutMs": {
      label: "مهلة مهمة الوكيل الخارجي (مللي ثانية)",
      description: "المهلة بالمللي ثانية من إرسال المهمة إلى الرد النهائي للوكيل الخارجي. المدة التلقائية 30 ثانية مثل مهلة الاتصالات الخارجية.",
    },
    "automation.callbackSeconds": {
      label: "أقصى انتظار للاستدعاء العكسي (بالثواني)",
      description: "أقصى مهلة لانتظار الاستدعاء العكسي من خدمة خارجية قبل الانتقال إلى فرع انتهاء المهلة. تعادل 86,400 ثانية 24 ساعة ويمكن للخطوة اختيار مدة أقصر.",
    },
    "automation.connectionsPrivateOnly": {
      label: "قصر التدفّقات على خدمات المؤسسة الخاصة",
      description: "لإبقاء البيانات داخل المؤسسة لا يُسمح إلا بالاتصالات الخارجية المحدّدة على أنها تعمل على أجهزتها. تتوقف الخطوات التي تستخدم اتصالات أخرى وتشير إلى هذا الإعداد.",
    },
    "automation.waitDays": {
      label: "أقصى مدة انتظار في الخطوة (بالأيام)",
      description: "أقصى عدد أيام تنتظر فيها الخطوة موعدًا أو حدثًا أو موافقة. ينتهي الانتظار بانقضاء المهلة دون حدث أو رد. يحدّد Power Automate مهلة التشغيل والموافقات بـ 30 يومًا.",
    },
    "automation.peopleAddServers": {
      label: "السماح بإضافة خوادم MCP شخصية",
      description: "يمكن للأعضاء إضافة خوادم MCP لاستخدامهم الشخصي من «الإعدادات › الاتصالات» وفق سياسة بيانات المؤسسة. يمكن للمشرفين عرضها وتعطيلها من «وحدة تحكم المشرف › الاتصالات › الخدمات الخارجية والوكلاء». متوقف تلقائيًا.",
    },
    "automation.researchWeb": {
      label: "السماح بالبحث على الويب في أبحاث التدفّقات",
      description: "يتيح لخطوة البحث الاستعانة بالويب ومعارف مساحة العمل. إذا كان بحث الويب معطّلًا أو غير متصل، يقتصر التقرير على معارف مساحة العمل ويذكر السبب.",
    },
  },
  "fa-IR": {
    "automation.aiStepsPerRun": {
      label: "مراحل هوش مصنوعی در هر اجرا",
      description: "حداکثر مراحل هوش مصنوعی در هر اجرا (پرسیدن، استخراج، خلاصه‌سازی، دسته‌بندی، نوشتن، تصمیم‌گیری). پیش‌فرض منتشرشده‌ای وجود ندارد. مقدار 50 تعداد فراخوانی مدل در هر اجرا را محدود می‌کند.",
    },
    "automation.branchesPerFlow": {
      label: "تعداد شاخه‌های هر جریان",
      description: "حداکثر مراحل انشعاب شرطی (بررسی شرط) در هر جریان. سقف 20 اندازهٔ جریان را محدود و آن را خوانا نگه می‌دارد.",
    },
    "automation.activeScheduledActionsPerPerson": {
      label: "اقدام‌های زمان‌بندی‌شدهٔ فعال دستیار برای هر نفر",
      description: "حداکثر جریان‌های زمان‌بندی‌شدهٔ دارای مرحلهٔ هوش مصنوعی یا عامل فضای کاری که هر فرد می‌تواند هم‌زمان فعال کند. پیش‌فرض 10 است، مطابق سقف اقدام‌های زمان‌بندی‌شدهٔ Google Workspace.",
    },
    "automation.allowFlows": {
      label: "اجازهٔ ایجاد جریان به اعضا",
      description: "اعضای سازمان می‌توانند جریان بسازند. جریان‌های فعال همچنان اجرا می‌شوند و مدیر می‌تواند آن‌ها را از فهرست موقتاً متوقف کند.",
    },
    "automation.blockedModules": {
      label: "ماژول‌های ممنوع در جریان‌ها",
      description: "شناسهٔ ماژول‌هایی (mail، chat) که استفاده از فعال‌سازها و مراحلشان در جریان‌ها ممنوع است. جریان‌های مربوط تا مجاز شدن دوبارهٔ ماژول‌ها از بررسی عبور نمی‌کنند.",
    },
    "automation.loopItems": {
      label: "تعداد موارد در هر حلقه",
      description: "حداکثر مواردی که یک حلقه در هر اجرا پردازش می‌کند. سقف «اعمال بر هر مورد» در نمایهٔ کم‌توان Power Automate برابر 5٬000 است.",
    },
    "automation.pauseAfterFailedRuns": {
      label: "تعداد شکست‌های پیاپی پیش از توقف موقت",
      description: "پس از این تعداد شکست پیاپی در اجرای واقعی، جریان با ذکر دلیل موقتاً متوقف می‌شود. مقدار 0 یعنی تعداد روزهای زیر ملاک است.",
    },
    "automation.pauseAfterFailingDays": {
      label: "تعداد روزهای شکست پیش از توقف موقت",
      description: "اگر این تعداد روز اجرای واقعی شکست بخورد و هیچ اجرایی موفق نشود، جریان موقتاً متوقف می‌شود. Power Automate پس از 14 روز شکست جریان را خاموش می‌کند. مقدار 0 توقف بر اساس زمان را لغو می‌کند.",
    },
    "automation.runsPerDay": {
      label: "دفعات اجرای روزانهٔ جریان",
      description: "حداکثر دفعات اجرای جریان در 24 ساعت. رویدادهای اضافی فقط ثبت می‌شوند. سقف روزانهٔ Power Platform برای هر مجوز Microsoft 365 برابر 6٬000 درخواست است.",
    },
    "automation.stepsPerRun": {
      label: "حداکثر مراحل هر جریان",
      description: "حداکثر تعداد مراحل در یک جریان و در هر اجرا. سقف Microsoft Power Automate برای هر گردش کار 500 اقدام است.",
    },
    "automation.personalConnections.policy": {
      label: "افراد مجاز به افزودن اتصال دادهٔ شخصی",
      description: "تعیین کنید چه کسی می‌تواند در تنظیمات اتصال شخصی پایگاه داده یا API اضافه کند. هیچ‌کس، بخش‌ها یا گروه‌های منتخب یا همه. برای هر بخش قابل تنظیم است و پیش‌فرض همه با دسترسی فقط خواندن است.",
      options: { "nobody": "هیچ‌کس", "selected": "اعضای منتخب", "everyone": "همه" },
    },
    "automation.personalConnections.departmentIds": {
      label: "بخش‌های مجاز به افزودن اتصال دادهٔ شخصی",
      description: "شناسهٔ بخش‌هایی که در حالت «اعضای منتخب» می‌توانند اتصال دادهٔ شخصی اضافه کنند.",
    },
    "automation.personalConnections.groupIds": {
      label: "گروه‌های مجاز به افزودن اتصال دادهٔ شخصی",
      description: "شناسهٔ گروه‌هایی که در حالت «اعضای منتخب» می‌توانند اتصال دادهٔ شخصی اضافه کنند.",
    },
    "automation.personalConnections.outboundWrite": {
      label: "نوشتن بیرون از فضای کاری با اتصال‌های شخصی",
      description: "طبق تصمیم 0042، نوشتن بیرون از فضای کاری با اتصال شخصی نیازمند تأیید صریح قبلی (ask_first) یا ممنوع (forbidden) است. سطوح پایین‌تر نمی‌توانند این قاعده را آسان‌تر کنند.",
      options: { "forbidden": "ممنوع", "ask_first": "ابتدا پرسیده شود" },
    },
    "automation.runDetailsRetentionDays": {
      label: "مدت نگهداری جزئیات اجرا (روز)",
      description: "تعداد روزهای نگهداری ورودی‌ها و نمونهٔ خروجی مراحل تمام‌شده پیش از حذف خودکار. پیش‌فرض 30 روز است، بر اساس نگهداری سابقهٔ اجرا در Microsoft Power Automate (28 روز) و Zapier (30 روز).",
    },
    "automation.incomingWebhooks.enabled": {
      label: "وب‌هوک‌های ورودی جریان‌ها",
      description: "جریان‌ها می‌توانند بدون ورود به حساب با درخواست‌های HTTP امضاشدهٔ وب‌هوک آغاز شوند. خاموش کردن در سطح سازمان یا بخش فوراً ایجاد وب‌هوک ورودی جدید و آغاز جریان توسط وب‌هوک‌های موجود را مسدود می‌کند.",
    },
    "automation.mentionGrantDays": {
      label: "مهلت تأیید اشاره در گپ (روز)",
      description: "مدت اعتبار درخواست رضایت برای اشارهٔ جدید. پیش‌فرض 7 روز است.",
    },
    "automation.mentionInputHours": {
      label: "مدت انتظار پاسخ در کار ناشی از اشاره در گپ (ساعت)",
      description: "مدت انتظار کار برای پاسخ نویسندهٔ اشاره به پرسش عامل بیرونی. در زمان انتظار شمارشگر عامل متوقف می‌شود. Google Chat مقداری منتشر نکرده و پیش‌فرض اینجا 24 ساعت است.",
    },
    "automation.mentionTimeoutMs": {
      label: "مهلت کار عامل بیرونی (میلی‌ثانیه)",
      description: "مهلت به میلی‌ثانیه از ارسال کار تا پاسخ نهایی عامل بیرونی. پیش‌فرض 30 ثانیه مانند مهلت اتصال بیرونی است.",
    },
    "automation.callbackSeconds": {
      label: "حداکثر انتظار برای فراخوانی بازگشتی (ثانیه)",
      description: "حداکثر انتظار برای فراخوانی بازگشتی سرویس بیرونی پیش از رفتن به شاخهٔ پایان مهلت. 86٬400 ثانیه برابر 24 ساعت است و هر مرحله می‌تواند کمتر منتظر بماند.",
    },
    "automation.connectionsPrivateOnly": {
      label: "محدودسازی جریان‌ها به سرویس‌های خود سازمان",
      description: "برای جلوگیری از خروج داده، فقط اتصال‌های بیرونی که اجرای آن‌ها روی دستگاه‌های خود سازمان علامت خورده مجازند. مراحل دارای اتصال دیگر متوقف می‌شوند و این تنظیم را نشان می‌دهند.",
    },
    "automation.waitDays": {
      label: "حداکثر انتظار در هر مرحله (روز)",
      description: "حداکثر روزهای انتظار هر مرحله برای زمان مشخص، رویداد یا تأیید. اگر رویداد یا پاسخ نرسد، انتظار با پایان مهلت تمام می‌شود. مهلت اجرا و تأیید در Power Automate برابر 30 روز است.",
    },
    "automation.peopleAddServers": {
      label: "اجازهٔ افزودن سرورهای شخصی MCP",
      description: "اعضا در «تنظیمات › اتصال‌ها» می‌توانند سرورهای MCP را فقط برای خود و طبق سیاست دادهٔ سازمان اضافه کنند. مدیران می‌توانند در «کنسول مدیریت › اتصال‌ها › سرویس‌های خارجی و عامل‌ها» آن‌ها را ببینند و غیرفعال کنند. پیش‌فرض خاموش است.",
    },
    "automation.researchWeb": {
      label: "اجازهٔ جست‌وجوی وب در پژوهش جریان‌ها",
      description: "مرحلهٔ پژوهش می‌تواند افزون بر دانش فضای کاری، وب را جست‌وجو کند. اگر جست‌وجوی وب خاموش یا متصل نباشد، گزارش فقط از دانش فضای کاری استفاده می‌کند و دلیل را می‌گوید.",
    },
  },
} satisfies Record<string, typeof zhCN>;
