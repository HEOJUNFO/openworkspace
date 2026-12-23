import zhCN from "./settings.zh-CN.ts";

export default {
  "zh-CN": zhCN,
  "zh-TW": {
    "notifications.apns.endpoint": {
      label: "APNs 位址",
      description: "Apple 推播服務的位址。僅在透過本部署自己的轉送服務連線時才需變更。",
    },
    "notifications.apns.key": {
      label: "APNs 金鑰",
      description: ".p8 金鑰檔案內容，須允許通話使用 VoIP 推播。",
    },
    "notifications.apns.keyId": {
      label: "APNs 金鑰 ID",
      description: "iOS 應用程式團隊建立的 Apple Push Notifications 金鑰（.p8）的 10 字元 ID。",
    },
    "notifications.apns.sandboxEndpoint": {
      label: "APNs 沙箱位址",
      description: "開發版本使用的 Apple 推播服務位址。僅在透過本部署自己的轉送服務連線時才需變更。",
    },
    "notifications.apns.teamId": {
      label: "Apple 團隊 ID",
      description: "iOS 應用程式所屬的 Apple 開發者團隊 ID。",
    },
    "notifications.attention.cardsEnabled": {
      label: "提醒卡片",
      description: "在頁面右下角以卡片顯示相關事項。關閉後全組織都不會看到卡片，但鈴鐺清單、數量與手機通知不變。個人也可以在設定中關閉特定類型的卡片。",
    },
    "notifications.attention.cardCollapseSeconds": {
      label: "提醒卡片自動收合（秒）",
      description: "右下角未操作的 P1 或 P2 卡片收回鈴鐺清單前的秒數，收合後仍為未讀。P0 永不自動收合。預設 30 秒，參考 Material/WCAG 非阻斷式提示指引。",
    },
    "notifications.attention.kindOverrides": {
      label: "依提醒類型自訂優先順序與升級時間",
      description: "組織可用 `<kind>:<level>[:<escalationMinutes>]`（例如 `approvals.request.pending:P1:15`）依類型調整預設優先順序及 P0 升級時間。",
    },
    "notifications.attention.p0DailyCap": {
      label: "P0 每日彈出提醒上限",
      description: "每人每天即時彈出 P0 提醒的上限。超出的項目僅保留在鈴鐺清單中，並通知管理員調整設定。預設為 5，參考 PagerDuty 減少警示疲勞的建議。",
    },
    "notifications.attention.p0EscalationMinutes": {
      label: "P0 升級間隔（分鐘）",
      description: "工作時間內，未處理的 P0 等待此分鐘數後再推播到手機，再等相同時間後轉交日曆代理人或下一位負責人。依 ITIL 和 PagerDuty 慣例預設為 30。",
    },
    "notifications.fcm.endpoint": {
      label: "FCM 位址",
      description: "Firebase Cloud Messaging 的服務位址。僅在透過本部署自己的轉送服務連線時才需變更。",
    },
    "notifications.fcm.serviceAccount": {
      label: "FCM 服務帳戶",
      description: "Android 應用程式 Firebase 專案中具備傳送訊息權限的服務帳戶 JSON 金鑰檔案。",
    },
    "notifications.fcm.tokenEndpoint": {
      label: "Google 權杖位址",
      description: "取得 Google 權杖的端點位址。僅在透過本部署自己的轉送服務連線時才需變更。",
    },
    "notifications.honor.appId": {
      label: "Honor 應用程式 ID",
      description: "Honor 開發者網站上的應用程式 ID。",
    },
    "notifications.honor.clientId": {
      label: "Honor 用戶端 ID",
      description: "Honor 開發者網站上該應用程式推播服務的用戶端 ID。",
    },
    "notifications.honor.clientSecret": {
      label: "Honor 用戶端密鑰",
      description: "Honor 開發者網站上該應用程式推播服務的用戶端密鑰。",
    },
    "notifications.honor.endpoint": {
      label: "Honor 推播位址",
      description: "Honor 推播服務的位址。僅在透過本部署自己的轉送服務連線時才需變更。",
    },
    "notifications.honor.tokenEndpoint": {
      label: "Honor 權杖位址",
      description: "取得 Honor 權杖的端點位址。僅在透過本部署自己的轉送服務連線時才需變更。",
    },
    "notifications.huawei.appId": {
      label: "Huawei 應用程式 ID",
      description: "AppGallery Connect 中的應用程式 ID，也是 OAuth 用戶端 ID。",
    },
    "notifications.huawei.appSecret": {
      label: "Huawei 應用程式密鑰",
      description: "AppGallery Connect 中的應用程式密鑰。",
    },
    "notifications.huawei.endpoint": {
      label: "Huawei 推播位址",
      description: "Huawei Push Kit 的服務位址。僅在透過本部署自己的轉送服務連線時才需變更。",
    },
    "notifications.huawei.tokenEndpoint": {
      label: "Huawei 權杖位址",
      description: "取得 Huawei 權杖的端點位址。僅在透過本部署自己的轉送服務連線時才需變更。",
    },
    "notifications.oppo.appKey": {
      label: "OPPO 應用程式金鑰",
      description: "應用程式在 OPPO 開放平台上的 AppKey。",
    },
    "notifications.oppo.endpoint": {
      label: "OPPO 推播位址",
      description: "OPPO 推播服務的位址。僅在透過本部署自己的轉送服務連線時才需變更。",
    },
    "notifications.oppo.masterSecret": {
      label: "OPPO 主密鑰",
      description: "應用程式在 OPPO 開放平台上的 MasterSecret。",
    },
    "notifications.push.enabled": {
      label: "推播通知",
      description: "是否將通知傳送到手機。關閉後仍會在網頁顯示通知。",
    },
    "notifications.push.ttlSeconds": {
      label: "推播通知有效期",
      description: "手機無法連線時，推播服務保留通知的秒數。Firebase Cloud Messaging 的預設值和上限都是四週。",
    },
    "notifications.mention.delaySeconds": {
      label: "提及通知延遲（秒）",
      description: "提及某人後等待幾秒再通知對方。期間撤銷或刪除提及就不會通知。0 表示立即通知。預設 5 秒、上限 30 秒，參考 Gmail 的取消傳送時限（5、10、20 或 30 秒，blog.google, “How to undo send in Gmail for up to 30 seconds”, support.google.com/mail/answer/2645922）。",
    },
    "notifications.retentionDays": {
      label: "通知保留天數",
      description: "通知保留在個人清單中的天數。Microsoft Teams 的活動摘要保留 30 天，Google 未公布通知清單的保留期限。",
    },
    "notifications.vivo.appId": {
      label: "vivo 應用程式 ID",
      description: "應用程式在 vivo 開放平台上的 AppID。",
    },
    "notifications.vivo.appKey": {
      label: "vivo 應用程式金鑰",
      description: "應用程式在 vivo 開放平台上的 AppKey。",
    },
    "notifications.vivo.appSecret": {
      label: "vivo 應用程式密鑰",
      description: "應用程式在 vivo 開放平台上的 AppSecret。",
    },
    "notifications.vivo.endpoint": {
      label: "vivo 推播位址",
      description: "vivo 推播服務的位址。僅在透過本部署自己的轉送服務連線時才需變更。",
    },
    "notifications.xiaomi.appSecret": {
      label: "Xiaomi 應用程式密鑰",
      description: "Xiaomi 開發者網站上的應用程式 AppSecret，用於授權 Mi Push。",
    },
    "notifications.xiaomi.endpoint": {
      label: "Xiaomi 推播位址",
      description: "Xiaomi Mi Push 的服務位址。僅在透過本部署自己的轉送服務連線時才需變更。",
    },
    "outbound.from.address": {
      label: "寄件者地址",
      description: "工作區的寄件者地址。留空時使用組織主網域（最先驗證的網域）的 no-reply。請使用已驗證的網域，並設定本頁列出的 DNS 記錄。",
    },
    "outbound.from.name": {
      label: "寄件者名稱",
      description: "郵件軟體顯示的寄件者名稱。留空時使用組織名稱。",
    },
    "outbound.route": {
      label: "工作區寄件方式",
      description: "設定邀請、通知和公告等工作區自動郵件的寄送方式。off 不寄送，server 使用「郵件」應用程式執行的組織郵件伺服器，smtp 則使用下方設定的外部 SMTP 轉送服務。",
      options: { "off": "不寄送", "server": "組織自己的郵件伺服器", "smtp": "SMTP 轉送服務" },
    },
    "outbound.smtp.host": {
      label: "SMTP 轉送服務主機",
      description: "接收工作區郵件的 SMTP 轉送主機，例如 Google Workspace 的 smtp-relay.gmail.com 或 Microsoft 365 的 smtp.office365.com。",
    },
    "outbound.smtp.password": {
      label: "SMTP 轉送服務密碼",
      description: "此帳戶的密碼或應用程式專用密碼。加密儲存在伺服器上，絕不會出現在網頁或記錄中。",
    },
    "outbound.smtp.port": {
      label: "SMTP 轉送服務連接埠",
      description: "使用 STARTTLS 提交時為 587，從一開始就使用 TLS 時為 465（RFC 8314）。",
    },
    "outbound.smtp.security": {
      label: "SMTP 轉送服務安全性",
      description: "starttls 會在連線建立後加密（連接埠 587），tls 則從一開始就加密（連接埠 465）。none 會以明文傳送密碼，僅可用於與工作區在同一台機器上的轉送服務。",
      options: { "none": "無", "starttls": "STARTTLS", "tls": "TLS" },
    },
    "outbound.smtp.user": {
      label: "SMTP 轉送服務使用者名稱",
      description: "工作區登入轉送服務時使用的帳戶，通常是電子郵件地址。若轉送服務依伺服器位址收件，可留空以略過登入。",
    },
    "notifications.mail.enabled": {
      label: "電子郵件通知",
      description: "是否將日曆邀請等應用程式通知寄到信箱。關閉後仍會顯示在清單和手機上。Google Calendar 也以電子郵件傳送邀請。",
    },
    "notifications.oemCalls.enabled": {
      label: "Android 廠商專用通話閘道",
      description: "透過部署的閘道將 Huawei、Honor、Xiaomi、OPPO 和 vivo 的來電與取消通知導向核准的原生通話管道。",
    },
    "notifications.oemCalls.endpoint": {
      label: "廠商通話閘道網址",
      description: "部署的原生通話介面卡 HTTPS 位址。每次邀請時會收到裝置權杖、來電者和到期時間。",
    },
    "notifications.oemCalls.token": {
      label: "廠商通話閘道 Bearer 權杖",
      description: "此組織使用的閘道憑證。",
    },
  },
  "zh-HK": {
    "notifications.apns.endpoint": {
      label: "APNs 位址",
      description: "Apple 推送服務的位址。只在透過此部署的自有轉送服務連線時才需更改。",
    },
    "notifications.apns.key": {
      label: "APNs 密鑰",
      description: ".p8 密鑰檔案內容，須允許通話使用 VoIP 推送。",
    },
    "notifications.apns.keyId": {
      label: "APNs 密鑰 ID",
      description: "iOS 應用程式團隊建立的 Apple Push Notifications 密鑰（.p8）的 10 個字元 ID。",
    },
    "notifications.apns.sandboxEndpoint": {
      label: "APNs 沙箱位址",
      description: "開發版本使用的 Apple 推送服務位址。只在透過此部署的自有轉送服務連線時才需更改。",
    },
    "notifications.apns.teamId": {
      label: "Apple 團隊 ID",
      description: "iOS 應用程式所屬的 Apple 開發者團隊 ID。",
    },
    "notifications.attention.cardsEnabled": {
      label: "提示卡",
      description: "在頁面右下角以提示卡顯示相關事項。停用後全機構均不會看到提示卡，但鈴鐺清單、數量和手機通知不變。個人也可在設定中關閉指定類型的提示卡。",
    },
    "notifications.attention.cardCollapseSeconds": {
      label: "提示卡自動收合（秒）",
      description: "右下角未操作的 P1 或 P2 提示卡收回鈴鐺清單前的秒數，收合後仍為未讀。P0 永不自動收合。預設 30 秒，參考 Material/WCAG 非阻斷式提示指引。",
    },
    "notifications.attention.kindOverrides": {
      label: "按提示類型自訂優先次序和升級時間",
      description: "機構可用 `<kind>:<level>[:<escalationMinutes>]`（例如 `approvals.request.pending:P1:15`）按類型調整預設優先次序和 P0 升級時間。",
    },
    "notifications.attention.p0DailyCap": {
      label: "P0 每日彈出提示上限",
      description: "每人每日即時彈出 P0 提示的上限。超出的項目只保留在鈴鐺清單中，並通知管理員調整設定。預設為 5，參考 PagerDuty 減少警報疲勞的建議。",
    },
    "notifications.attention.p0EscalationMinutes": {
      label: "P0 升級間隔（分鐘）",
      description: "辦公時間內，未處理的 P0 等候此分鐘數後再次推送至手機，再等相同時間後轉交日曆代理人或下一位負責人。按 ITIL 和 PagerDuty 慣例預設為 30。",
    },
    "notifications.fcm.endpoint": {
      label: "FCM 位址",
      description: "Firebase Cloud Messaging 的服務位址。只在透過此部署的自有轉送服務連線時才需更改。",
    },
    "notifications.fcm.serviceAccount": {
      label: "FCM 服務帳戶",
      description: "Android 應用程式 Firebase 專案中獲准傳送訊息的服務帳戶 JSON 密鑰檔案。",
    },
    "notifications.fcm.tokenEndpoint": {
      label: "Google 令牌位址",
      description: "取得 Google 令牌的端點位址。只在透過此部署的自有轉送服務連線時才需更改。",
    },
    "notifications.honor.appId": {
      label: "Honor 應用程式 ID",
      description: "Honor 開發者網站上的應用程式 ID。",
    },
    "notifications.honor.clientId": {
      label: "Honor 用戶端 ID",
      description: "Honor 開發者網站上該應用程式推送服務的用戶端 ID。",
    },
    "notifications.honor.clientSecret": {
      label: "Honor 用戶端密鑰",
      description: "Honor 開發者網站上該應用程式推送服務的用戶端密鑰。",
    },
    "notifications.honor.endpoint": {
      label: "Honor 推送位址",
      description: "Honor 推送服務的位址。只在透過此部署的自有轉送服務連線時才需更改。",
    },
    "notifications.honor.tokenEndpoint": {
      label: "Honor 令牌位址",
      description: "取得 Honor 令牌的端點位址。只在透過此部署的自有轉送服務連線時才需更改。",
    },
    "notifications.huawei.appId": {
      label: "Huawei 應用程式 ID",
      description: "AppGallery Connect 中的應用程式 ID，也是 OAuth 用戶端 ID。",
    },
    "notifications.huawei.appSecret": {
      label: "Huawei 應用程式密鑰",
      description: "AppGallery Connect 中的應用程式密鑰。",
    },
    "notifications.huawei.endpoint": {
      label: "Huawei 推送位址",
      description: "Huawei Push Kit 的服務位址。只在透過此部署的自有轉送服務連線時才需更改。",
    },
    "notifications.huawei.tokenEndpoint": {
      label: "Huawei 令牌位址",
      description: "取得 Huawei 令牌的端點位址。只在透過此部署的自有轉送服務連線時才需更改。",
    },
    "notifications.oppo.appKey": {
      label: "OPPO 應用程式金鑰",
      description: "應用程式在 OPPO 開放平台上的 AppKey。",
    },
    "notifications.oppo.endpoint": {
      label: "OPPO 推送位址",
      description: "OPPO 推送服務的位址。只在透過此部署的自有轉送服務連線時才需更改。",
    },
    "notifications.oppo.masterSecret": {
      label: "OPPO 主密鑰",
      description: "應用程式在 OPPO 開放平台上的 MasterSecret。",
    },
    "notifications.push.enabled": {
      label: "推送通知",
      description: "是否將通知傳送至手機。停用後仍會在網頁顯示通知。",
    },
    "notifications.push.ttlSeconds": {
      label: "推送通知有效期",
      description: "手機無法連線時，推送服務保留通知的秒數。Firebase Cloud Messaging 的預設值和上限都是四星期。",
    },
    "notifications.mention.delaySeconds": {
      label: "提及通知延遲（秒）",
      description: "提及某人後等候幾秒才通知對方。期間復原或移除提及便會取消通知。0 表示即時通知。預設 5 秒、上限 30 秒，參考 Gmail 的取消傳送時限（5、10、20 或 30 秒，blog.google, “How to undo send in Gmail for up to 30 seconds”, support.google.com/mail/answer/2645922）。",
    },
    "notifications.retentionDays": {
      label: "通知保留日數",
      description: "通知留在個人清單中的日數。Microsoft Teams 的活動摘要保留 30 日，Google 未有公佈通知清單的保留期限。",
    },
    "notifications.vivo.appId": {
      label: "vivo 應用程式 ID",
      description: "應用程式在 vivo 開放平台上的 AppID。",
    },
    "notifications.vivo.appKey": {
      label: "vivo 應用程式金鑰",
      description: "應用程式在 vivo 開放平台上的 AppKey。",
    },
    "notifications.vivo.appSecret": {
      label: "vivo 應用程式密鑰",
      description: "應用程式在 vivo 開放平台上的 AppSecret。",
    },
    "notifications.vivo.endpoint": {
      label: "vivo 推送位址",
      description: "vivo 推送服務的位址。只在透過此部署的自有轉送服務連線時才需更改。",
    },
    "notifications.xiaomi.appSecret": {
      label: "Xiaomi 應用程式密鑰",
      description: "Xiaomi 開發者網站上的應用程式 AppSecret，用於授權 Mi Push。",
    },
    "notifications.xiaomi.endpoint": {
      label: "Xiaomi 推送位址",
      description: "Xiaomi Mi Push 的服務位址。只在透過此部署的自有轉送服務連線時才需更改。",
    },
    "outbound.from.address": {
      label: "寄件人地址",
      description: "工作區的寄件人地址。留空時使用機構主網域（最先驗證的網域）的 no-reply。請使用已驗證的網域，並設定本頁列出的 DNS 記錄。",
    },
    "outbound.from.name": {
      label: "寄件人名稱",
      description: "電郵程式顯示的寄件人名稱。留空時使用機構名稱。",
    },
    "outbound.route": {
      label: "工作區傳送電郵的方式",
      description: "設定工作區自動傳送邀請、通知和公告等電郵的方式。off 不傳送，server 使用「郵件」應用程式運行的機構郵件伺服器，smtp 則使用下方設定的外部 SMTP 轉送服務。",
      options: { "off": "不傳送", "server": "機構自己的郵件伺服器", "smtp": "SMTP 轉送服務" },
    },
    "outbound.smtp.host": {
      label: "SMTP 轉送服務主機",
      description: "接收工作區電郵的 SMTP 轉送主機，例如 Google Workspace 的 smtp-relay.gmail.com 或 Microsoft 365 的 smtp.office365.com。",
    },
    "outbound.smtp.password": {
      label: "SMTP 轉送服務密碼",
      description: "此帳戶的密碼或應用程式專用密碼。加密儲存在伺服器上，絕不會出現在網頁或記錄中。",
    },
    "outbound.smtp.port": {
      label: "SMTP 轉送服務連接埠",
      description: "使用 STARTTLS 提交時為 587，從一開始就使用 TLS 時為 465（RFC 8314）。",
    },
    "outbound.smtp.security": {
      label: "SMTP 轉送服務安全性",
      description: "starttls 會在建立連線後加密（連接埠 587），tls 則從一開始就加密（連接埠 465）。none 會以明文傳送密碼，只可用於與工作區在同一部機器上的轉送服務。",
      options: { "none": "無", "starttls": "STARTTLS", "tls": "TLS" },
    },
    "outbound.smtp.user": {
      label: "SMTP 轉送服務用戶名稱",
      description: "工作區登入轉送服務時使用的帳戶，通常是電郵地址。如轉送服務按伺服器位址收件，可留空以略過登入。",
    },
    "notifications.mail.enabled": {
      label: "電郵通知",
      description: "是否將日曆邀請等應用程式通知寄到郵箱。停用後仍會顯示在清單和手機上。Google Calendar 也會透過電郵發出邀請。",
    },
    "notifications.oemCalls.enabled": {
      label: "Android 廠商專用通話閘道",
      description: "透過部署的閘道將 Huawei、Honor、Xiaomi、OPPO 和 vivo 的來電和取消通知轉至已核准的原生通話渠道。",
    },
    "notifications.oemCalls.endpoint": {
      label: "廠商通話閘道網址",
      description: "部署的原生通話配接器 HTTPS 位址。每次邀請時會收到裝置令牌、來電者和到期時間。",
    },
    "notifications.oemCalls.token": {
      label: "廠商通話閘道 Bearer 令牌",
      description: "此機構使用的閘道憑證。",
    },
  },
  "ja-JP": {
    "notifications.apns.endpoint": {
      label: "APNs のアドレス",
      description: "Apple のプッシュ通知サービスのアドレスです。この環境独自のリレーを経由する場合にのみ変更します。",
    },
    "notifications.apns.key": {
      label: "APNs キー",
      description: "通話用の VoIP プッシュ通知が許可された .p8 キーファイルの内容です。",
    },
    "notifications.apns.keyId": {
      label: "APNs キー ID",
      description: "iOS アプリのチームが作成した Apple Push Notifications キー（.p8）の 10 文字の ID です。",
    },
    "notifications.apns.sandboxEndpoint": {
      label: "APNs サンドボックスのアドレス",
      description: "開発ビルド用の Apple プッシュ通知サービスのアドレスです。この環境独自のリレーを経由する場合にのみ変更します。",
    },
    "notifications.apns.teamId": {
      label: "Apple チーム ID",
      description: "iOS アプリが所属する Apple 開発者チームの ID です。",
    },
    "notifications.attention.cardsEnabled": {
      label: "通知カード",
      description: "関係する項目を画面右下にカードで表示します。オフにすると組織全体で非表示になりますが、ベルの一覧と件数、スマートフォンへの通知は変わりません。個人設定で種類ごとにカードをオフにできます。",
    },
    "notifications.attention.cardCollapseSeconds": {
      label: "通知カードを自動で閉じる時間（秒）",
      description: "右下の P1、P2 カードを未操作のままベルに戻すまでの秒数です。既読にはなりません。P0 は自動で閉じません。Material/WCAG の非ブロッキング通知指針に従い既定は 30 秒です。",
    },
    "notifications.attention.kindOverrides": {
      label: "通知種別ごとの優先度とエスカレーションの設定",
      description: "組織は通知種別ごとに既定の優先度と P0 の引き継ぎ時間を `<kind>:<level>[:<escalationMinutes>]` で変更できます。例: `approvals.request.pending:P1:15`。",
    },
    "notifications.attention.p0DailyCap": {
      label: "P0 ポップアップの 1 日の上限",
      description: "1 人 1 日あたりの P0 即時ポップアップ数の上限です。超過分はベルの一覧に残し、管理者に調整を促します。既定の 5 件は PagerDuty のアラート疲れ対策に基づきます。",
    },
    "notifications.attention.p0EscalationMinutes": {
      label: "P0 エスカレーション間隔（分）",
      description: "勤務時間中に未対応の P0 をスマートフォンに再通知するまでの分数です。さらに同じ時間後にカレンダーの代理人か次の担当者に引き継ぎます。ITIL と PagerDuty に従い既定は 30 分です。",
    },
    "notifications.fcm.endpoint": {
      label: "FCM のアドレス",
      description: "Firebase Cloud Messaging のサービスアドレスです。この環境独自のリレーを経由する場合にのみ変更します。",
    },
    "notifications.fcm.serviceAccount": {
      label: "FCM サービスアカウント",
      description: "Android アプリの Firebase プロジェクトでメッセージ送信を許可したサービスアカウントの JSON キーファイルです。",
    },
    "notifications.fcm.tokenEndpoint": {
      label: "Google のトークン取得先",
      description: "Google のトークンエンドポイントのアドレスです。この環境独自のリレーを経由する場合にのみ変更します。",
    },
    "notifications.honor.appId": {
      label: "Honor アプリ ID",
      description: "Honor の開発者サイトでのアプリ ID です。",
    },
    "notifications.honor.clientId": {
      label: "Honor クライアント ID",
      description: "Honor の開発者サイトにあるアプリのプッシュ通知サービスのクライアント ID です。",
    },
    "notifications.honor.clientSecret": {
      label: "Honor クライアントシークレット",
      description: "Honor の開発者サイトにあるアプリのプッシュ通知サービスのクライアントシークレットです。",
    },
    "notifications.honor.endpoint": {
      label: "Honor のプッシュ通知アドレス",
      description: "Honor のプッシュ通知サービスのアドレスです。この環境独自のリレーを経由する場合にのみ変更します。",
    },
    "notifications.honor.tokenEndpoint": {
      label: "Honor のトークン取得先",
      description: "Honor のトークンエンドポイントのアドレスです。この環境独自のリレーを経由する場合にのみ変更します。",
    },
    "notifications.huawei.appId": {
      label: "Huawei アプリ ID",
      description: "AppGallery Connect のアプリ ID です。OAuth クライアント ID と共通です。",
    },
    "notifications.huawei.appSecret": {
      label: "Huawei アプリシークレット",
      description: "AppGallery Connect のアプリシークレットです。",
    },
    "notifications.huawei.endpoint": {
      label: "Huawei のプッシュ通知アドレス",
      description: "Huawei Push Kit のサービスアドレスです。この環境独自のリレーを経由する場合にのみ変更します。",
    },
    "notifications.huawei.tokenEndpoint": {
      label: "Huawei のトークン取得先",
      description: "Huawei のトークンエンドポイントのアドレスです。この環境独自のリレーを経由する場合にのみ変更します。",
    },
    "notifications.oppo.appKey": {
      label: "OPPO アプリキー",
      description: "OPPO オープンプラットフォームでのアプリの AppKey です。",
    },
    "notifications.oppo.endpoint": {
      label: "OPPO のプッシュ通知アドレス",
      description: "OPPO のプッシュ通知サービスのアドレスです。この環境独自のリレーを経由する場合にのみ変更します。",
    },
    "notifications.oppo.masterSecret": {
      label: "OPPO マスターシークレット",
      description: "OPPO オープンプラットフォームでのアプリの MasterSecret です。",
    },
    "notifications.push.enabled": {
      label: "プッシュ通知",
      description: "スマートフォンに通知を送るかどうかを設定します。オフでもページ上に通知が表示されます。",
    },
    "notifications.push.ttlSeconds": {
      label: "プッシュ通知の有効期間",
      description: "スマートフォンに届かない通知をサービスが保持する秒数です。Firebase Cloud Messaging の既定値と上限はともに 4 週間です。",
    },
    "notifications.mention.delaySeconds": {
      label: "メンション通知までの待ち時間（秒）",
      description: "メンションから通知までの秒数です。その間に取り消すか削除すると通知しません。0 は即時通知です。既定の 5 秒と上限 30 秒は Gmail の送信取り消し（5、10、20、30 秒）に基づきます（blog.google, “How to undo send in Gmail for up to 30 seconds”, support.google.com/mail/answer/2645922）。",
    },
    "notifications.retentionDays": {
      label: "通知の保持日数",
      description: "個人の通知一覧に残す日数です。Microsoft Teams のアクティビティフィードは 30 日間です。Google は通知一覧の保持期間を公表していません。",
    },
    "notifications.vivo.appId": {
      label: "vivo アプリ ID",
      description: "vivo オープンプラットフォームでのアプリの AppID です。",
    },
    "notifications.vivo.appKey": {
      label: "vivo アプリキー",
      description: "vivo オープンプラットフォームでのアプリの AppKey です。",
    },
    "notifications.vivo.appSecret": {
      label: "vivo アプリシークレット",
      description: "vivo オープンプラットフォームでのアプリの AppSecret です。",
    },
    "notifications.vivo.endpoint": {
      label: "vivo のプッシュ通知アドレス",
      description: "vivo のプッシュ通知サービスのアドレスです。この環境独自のリレーを経由する場合にのみ変更します。",
    },
    "notifications.xiaomi.appSecret": {
      label: "Xiaomi アプリシークレット",
      description: "Mi Push の認証に使う Xiaomi 開発者サイトの AppSecret です。",
    },
    "notifications.xiaomi.endpoint": {
      label: "Xiaomi のプッシュ通知アドレス",
      description: "Xiaomi Mi Push のサービスアドレスです。この環境独自のリレーを経由する場合にのみ変更します。",
    },
    "outbound.from.address": {
      label: "送信元アドレス",
      description: "空欄の場合、組織が最初に確認したメインドメインの no-reply から送信します。このページの DNS レコードを設定した確認済みドメインのアドレスを使ってください。",
    },
    "outbound.from.name": {
      label: "送信者名",
      description: "メールソフトに表示される送信者名です。空欄の場合は組織名を使います。",
    },
    "outbound.route": {
      label: "ワークスペースのメール送信方法",
      description: "招待、通知、お知らせの自動メールをどう送るか指定します。off は送信せず、server はメールアプリが運用する組織のサーバー、smtp は下で設定する外部 SMTP リレーを使います。",
      options: { "off": "送信しない", "server": "組織独自のメールサーバー", "smtp": "SMTP リレー" },
    },
    "outbound.smtp.host": {
      label: "SMTP リレーのホスト",
      description: "メールを引き渡す SMTP リレーです。Google Workspace なら smtp-relay.gmail.com、Microsoft 365 なら smtp.office365.com です。",
    },
    "outbound.smtp.password": {
      label: "SMTP リレーのパスワード",
      description: "このアカウントのパスワードまたはアプリパスワードです。サーバー上で暗号化して保存し、画面やログには一切出しません。",
    },
    "outbound.smtp.port": {
      label: "SMTP リレーのポート",
      description: "STARTTLS での送信は 587、接続時から TLS を使う場合は 465 です（RFC 8314）。",
    },
    "outbound.smtp.security": {
      label: "SMTP リレーのセキュリティ",
      description: "starttls は接続後（ポート 587）、tls は最初から（ポート 465）暗号化します。none はパスワードを平文で送るため、同じマシン上のリレーにのみ使えます。",
      options: { "none": "なし", "starttls": "STARTTLS", "tls": "TLS" },
    },
    "outbound.smtp.user": {
      label: "SMTP リレーのユーザー名",
      description: "リレーへのログインに使うアカウントです。通常はメールアドレスです。サーバーのアドレスで受け付けるリレーなら空欄にするとログインしません。",
    },
    "notifications.mail.enabled": {
      label: "メール通知",
      description: "カレンダーの招待などアプリの通知をメールでも届けます。オフでも一覧とスマートフォンには届きます。Google Calendar も招待をメールで送信します。",
    },
    "notifications.oemCalls.enabled": {
      label: "Android メーカー専用通話ゲートウェイ",
      description: "Huawei、Honor、Xiaomi、OPPO、vivo の着信と取り消しを、承認済みのネイティブ通話チャネル用に設置したゲートウェイに送ります。",
    },
    "notifications.oemCalls.endpoint": {
      label: "メーカー通話ゲートウェイ URL",
      description: "この環境のネイティブ通話アダプタの HTTPS アドレスです。招待ごとに端末トークン、発信者、有効期限を受け取ります。",
    },
    "notifications.oemCalls.token": {
      label: "メーカー通話ゲートウェイの Bearer トークン",
      description: "この組織のゲートウェイ認証情報です。",
    },
  },
  "ko-KR": {
    "notifications.apns.endpoint": {
      label: "APNs 주소",
      description: "Apple 푸시 서비스 주소입니다. 이 배포의 자체 릴레이를 거칠 때만 변경하세요.",
    },
    "notifications.apns.key": {
      label: "APNs 키",
      description: "통화용 VoIP 푸시가 허용된 .p8 키 파일 내용입니다.",
    },
    "notifications.apns.keyId": {
      label: "APNs 키 ID",
      description: "iOS 앱 팀이 만든 Apple Push Notifications 키(.p8)의 10자 ID입니다.",
    },
    "notifications.apns.sandboxEndpoint": {
      label: "APNs 샌드박스 주소",
      description: "개발 빌드용 Apple 푸시 서비스 주소입니다. 이 배포의 자체 릴레이를 거칠 때만 변경하세요.",
    },
    "notifications.apns.teamId": {
      label: "Apple 팀 ID",
      description: "iOS 앱이 속한 Apple 개발자 팀 ID입니다.",
    },
    "notifications.attention.cardsEnabled": {
      label: "알림 카드",
      description: "관련 항목을 오른쪽 아래 카드로 표시합니다. 끄면 조직 전체에 카드가 표시되지 않지만 알림 목록과 개수, 휴대전화 알림은 유지됩니다. 개인 설정에서 유형별로 끌 수도 있습니다.",
    },
    "notifications.attention.cardCollapseSeconds": {
      label: "알림 카드 자동 접기(초)",
      description: "오른쪽 아래 P1, P2 카드를 조작하지 않으면 읽지 않은 상태로 알림 목록에 접기까지의 초 단위 시간입니다. P0는 자동으로 접히지 않습니다. Material/WCAG 비차단 알림 지침에 따라 기본값은 30초입니다.",
    },
    "notifications.attention.kindOverrides": {
      label: "알림 유형별 우선순위 및 에스컬레이션 재정의",
      description: "조직에서 `<kind>:<level>[:<escalationMinutes>]` 형식(예: `approvals.request.pending:P1:15`)으로 유형별 기본 우선순위와 P0 에스컬레이션 시간을 조정할 수 있습니다.",
    },
    "notifications.attention.p0DailyCap": {
      label: "일일 P0 팝업 한도",
      description: "1인당 하루 즉시 표시할 P0 팝업 수입니다. 초과 항목은 알림 목록에만 남고 관리자에게 조정 알림을 보냅니다. 기본값 5는 PagerDuty의 알림 피로 방지 지침에 따릅니다.",
    },
    "notifications.attention.p0EscalationMinutes": {
      label: "P0 에스컬레이션 간격(분)",
      description: "근무 시간에 미처리 P0를 휴대전화로 다시 보내기 전 대기 시간입니다. 같은 시간 후 캘린더 대리인 또는 다음 담당자에게 넘깁니다. ITIL 및 PagerDuty 관행에 따라 기본값은 30분입니다.",
    },
    "notifications.fcm.endpoint": {
      label: "FCM 주소",
      description: "Firebase Cloud Messaging 서비스 주소입니다. 이 배포의 자체 릴레이를 거칠 때만 변경하세요.",
    },
    "notifications.fcm.serviceAccount": {
      label: "FCM 서비스 계정",
      description: "Android 앱 Firebase 프로젝트에서 메시지 전송이 허용된 서비스 계정의 JSON 키 파일입니다.",
    },
    "notifications.fcm.tokenEndpoint": {
      label: "Google 토큰 주소",
      description: "Google 토큰 엔드포인트 주소입니다. 이 배포의 자체 릴레이를 거칠 때만 변경하세요.",
    },
    "notifications.honor.appId": {
      label: "Honor 앱 ID",
      description: "Honor 개발자 사이트의 앱 ID입니다.",
    },
    "notifications.honor.clientId": {
      label: "Honor 클라이언트 ID",
      description: "Honor 개발자 사이트에 있는 앱 푸시 서비스의 클라이언트 ID입니다.",
    },
    "notifications.honor.clientSecret": {
      label: "Honor 클라이언트 보안 비밀",
      description: "Honor 개발자 사이트에 있는 앱 푸시 서비스의 클라이언트 보안 비밀입니다.",
    },
    "notifications.honor.endpoint": {
      label: "Honor 푸시 주소",
      description: "Honor 푸시 서비스 주소입니다. 이 배포의 자체 릴레이를 거칠 때만 변경하세요.",
    },
    "notifications.honor.tokenEndpoint": {
      label: "Honor 토큰 주소",
      description: "Honor 토큰 엔드포인트 주소입니다. 이 배포의 자체 릴레이를 거칠 때만 변경하세요.",
    },
    "notifications.huawei.appId": {
      label: "Huawei 앱 ID",
      description: "AppGallery Connect의 앱 ID이며 OAuth 클라이언트 ID로도 사용됩니다.",
    },
    "notifications.huawei.appSecret": {
      label: "Huawei 앱 보안 비밀",
      description: "AppGallery Connect의 앱 보안 비밀입니다.",
    },
    "notifications.huawei.endpoint": {
      label: "Huawei 푸시 주소",
      description: "Huawei Push Kit 서비스 주소입니다. 이 배포의 자체 릴레이를 거칠 때만 변경하세요.",
    },
    "notifications.huawei.tokenEndpoint": {
      label: "Huawei 토큰 주소",
      description: "Huawei 토큰 엔드포인트 주소입니다. 이 배포의 자체 릴레이를 거칠 때만 변경하세요.",
    },
    "notifications.oppo.appKey": {
      label: "OPPO 앱 키",
      description: "OPPO 오픈 플랫폼에 있는 앱의 AppKey입니다.",
    },
    "notifications.oppo.endpoint": {
      label: "OPPO 푸시 주소",
      description: "OPPO 푸시 서비스 주소입니다. 이 배포의 자체 릴레이를 거칠 때만 변경하세요.",
    },
    "notifications.oppo.masterSecret": {
      label: "OPPO 마스터 시크릿",
      description: "OPPO 오픈 플랫폼에 있는 앱의 MasterSecret입니다.",
    },
    "notifications.push.enabled": {
      label: "푸시 알림",
      description: "휴대전화로 알림을 보낼지 설정합니다. 사용 중지해도 페이지에는 표시됩니다.",
    },
    "notifications.push.ttlSeconds": {
      label: "푸시 알림 유효 기간",
      description: "휴대전화에 연결할 수 없을 때 푸시 서비스가 알림을 보관하는 초 단위 시간입니다. Firebase Cloud Messaging의 기본값과 최댓값은 모두 4주입니다.",
    },
    "notifications.mention.delaySeconds": {
      label: "멘션 알림 지연 시간(초)",
      description: "멘션 후 알림까지 기다리는 초 단위 시간입니다. 그 전에 실행 취소하거나 멘션을 삭제하면 알림이 취소됩니다. 0은 즉시 알립니다. 기본 5초, 최대 30초는 Gmail 전송 취소 시간(5, 10, 20, 30초)을 따릅니다(blog.google, “How to undo send in Gmail for up to 30 seconds”, support.google.com/mail/answer/2645922).",
    },
    "notifications.retentionDays": {
      label: "알림 보관 일수",
      description: "개인 목록에 알림을 보관하는 일수입니다. Microsoft Teams 활동 피드는 30일이며 Google은 알림 목록 보관 기간을 공개하지 않습니다.",
    },
    "notifications.vivo.appId": {
      label: "vivo 앱 ID",
      description: "vivo 오픈 플랫폼에 있는 앱의 AppID입니다.",
    },
    "notifications.vivo.appKey": {
      label: "vivo 앱 키",
      description: "vivo 오픈 플랫폼에 있는 앱의 AppKey입니다.",
    },
    "notifications.vivo.appSecret": {
      label: "vivo 앱 보안 비밀",
      description: "vivo 오픈 플랫폼에 있는 앱의 AppSecret입니다.",
    },
    "notifications.vivo.endpoint": {
      label: "vivo 푸시 주소",
      description: "vivo 푸시 서비스 주소입니다. 이 배포의 자체 릴레이를 거칠 때만 변경하세요.",
    },
    "notifications.xiaomi.appSecret": {
      label: "Xiaomi 앱 보안 비밀",
      description: "Mi Push 인증에 사용하는 Xiaomi 개발자 사이트의 앱 AppSecret입니다.",
    },
    "notifications.xiaomi.endpoint": {
      label: "Xiaomi 푸시 주소",
      description: "Xiaomi Mi Push 서비스 주소입니다. 이 배포의 자체 릴레이를 거칠 때만 변경하세요.",
    },
    "outbound.from.address": {
      label: "발신자 주소",
      description: "비워 두면 조직에서 처음 인증한 기본 도메인의 no-reply 주소로 보냅니다. 이 페이지의 DNS 레코드가 설정된 인증 도메인 주소를 사용하세요.",
    },
    "outbound.from.name": {
      label: "발신자 이름",
      description: "메일 프로그램에 표시할 발신자 이름입니다. 비워 두면 조직 이름을 사용합니다.",
    },
    "outbound.route": {
      label: "워크스페이스 메일 전송 방식",
      description: "초대, 알림, 공지 등 자동 메일 전송 방법입니다. off는 전송하지 않고 server는 메일 앱에서 운영하는 조직 메일 서버를, smtp는 아래에 설정한 외부 SMTP 릴레이를 사용합니다.",
      options: { "off": "전송 안 함", "server": "조직 자체 메일 서버", "smtp": "SMTP 릴레이" },
    },
    "outbound.smtp.host": {
      label: "SMTP 릴레이 호스트",
      description: "메일을 넘길 SMTP 릴레이입니다. Google Workspace는 smtp-relay.gmail.com, Microsoft 365는 smtp.office365.com입니다.",
    },
    "outbound.smtp.password": {
      label: "SMTP 릴레이 비밀번호",
      description: "이 계정의 비밀번호 또는 앱 비밀번호입니다. 서버에 암호화해 저장하며 페이지나 로그에 노출하지 않습니다.",
    },
    "outbound.smtp.port": {
      label: "SMTP 릴레이 포트",
      description: "STARTTLS 전송은 587, 처음부터 TLS를 사용하면 465입니다(RFC 8314).",
    },
    "outbound.smtp.security": {
      label: "SMTP 릴레이 보안",
      description: "starttls는 연결 후(포트 587), tls는 처음부터(포트 465) 암호화합니다. none은 비밀번호를 평문으로 전송하므로 워크스페이스와 같은 머신의 릴레이에만 허용됩니다.",
      options: { "none": "없음", "starttls": "STARTTLS", "tls": "TLS" },
    },
    "outbound.smtp.user": {
      label: "SMTP 릴레이 사용자 이름",
      description: "릴레이 로그인 계정으로, 보통 이메일 주소입니다. 서버 주소로 메일을 받는 릴레이라면 비워 두어 로그인을 생략합니다.",
    },
    "notifications.mail.enabled": {
      label: "이메일 알림",
      description: "캘린더 초대 같은 앱 알림을 이메일로 보냅니다. 꺼도 목록과 휴대전화에는 표시됩니다. Google Calendar도 초대를 이메일로 보냅니다.",
    },
    "notifications.oemCalls.enabled": {
      label: "Android 제조사 전용 통화 게이트웨이",
      description: "Huawei, Honor, Xiaomi, OPPO, vivo 기기의 수신 전화 및 취소 알림을 승인된 기본 통화 채널용 배포 게이트웨이로 보냅니다.",
    },
    "notifications.oemCalls.endpoint": {
      label: "제조사 통화 게이트웨이 URL",
      description: "이 배포의 기본 통화 어댑터 HTTPS 주소입니다. 초대마다 기기 토큰, 발신자, 만료 시간을 받습니다.",
    },
    "notifications.oemCalls.token": {
      label: "제조사 통화 게이트웨이 Bearer 토큰",
      description: "이 조직의 게이트웨이 인증 정보입니다.",
    },
  },
  "fr-FR": {
    "notifications.apns.endpoint": {
      label: "Adresse APNs",
      description: "Adresse du service de notifications push Apple. À modifier uniquement pour passer par le relais propre à ce déploiement.",
    },
    "notifications.apns.key": {
      label: "Clé APNs",
      description: "Contenu du fichier de clé .p8 autorisant les notifications push VoIP pour les appels.",
    },
    "notifications.apns.keyId": {
      label: "ID de clé APNs",
      description: "ID à 10 caractères de la clé Apple Push Notifications (.p8) créée par l’équipe de l’application iOS.",
    },
    "notifications.apns.sandboxEndpoint": {
      label: "Adresse du bac à sable APNs",
      description: "Adresse du service push Apple pour les versions de développement. À modifier uniquement pour passer par le relais propre à ce déploiement.",
    },
    "notifications.apns.teamId": {
      label: "ID d’équipe Apple",
      description: "ID de l’équipe de développement Apple dont relève l’application iOS.",
    },
    "notifications.attention.cardsEnabled": {
      label: "Cartes d’attention",
      description: "Afficher les éléments pertinents en bas à droite. Désactiver masque les cartes pour toute l’organisation sans modifier la liste ni le compteur de la cloche ou les alertes mobiles. Chacun peut masquer certains types dans ses réglages.",
    },
    "notifications.attention.cardCollapseSeconds": {
      label: "Réduction automatique des cartes d’attention (secondes)",
      description: "Secondes avant de ranger sous la cloche une carte P1 ou P2 en bas à droite sans interaction ni marquage comme lue. Jamais pour P0. Par défaut 30 selon les recommandations Material/WCAG sur les notifications non bloquantes.",
    },
    "notifications.attention.kindOverrides": {
      label: "Priorité et escalade par type d’alerte",
      description: "L’organisation peut ajuster la priorité par défaut et le délai d’escalade P0 par type avec `<kind>:<level>[:<escalationMinutes>]`, par exemple `approvals.request.pending:P1:15`.",
    },
    "notifications.attention.p0DailyCap": {
      label: "Limite quotidienne de fenêtres P0",
      description: "Maximum de fenêtres P0 immédiates par personne et par jour. Au-delà, les alertes restent sous la cloche sans fenêtre et l’administrateur est invité à ajuster le seuil. Valeur par défaut de 5 selon PagerDuty pour éviter la fatigue liée aux alertes.",
    },
    "notifications.attention.p0EscalationMinutes": {
      label: "Intervalle d’escalade P0 (minutes)",
      description: "Minutes ouvrées avant de renvoyer un P0 sans réponse sur mobile, puis même délai avant de le confier au délégué de l’agenda ou au responsable suivant. Par défaut 30 selon ITIL et PagerDuty.",
    },
    "notifications.fcm.endpoint": {
      label: "Adresse FCM",
      description: "Adresse du service Firebase Cloud Messaging. À modifier uniquement pour passer par le relais propre à ce déploiement.",
    },
    "notifications.fcm.serviceAccount": {
      label: "Compte de service FCM",
      description: "Fichier de clé JSON d’un compte de service autorisé à envoyer des messages dans le projet Firebase de l’application Android.",
    },
    "notifications.fcm.tokenEndpoint": {
      label: "Adresse des jetons Google",
      description: "Adresse du point de terminaison des jetons Google. À modifier uniquement pour passer par le relais propre à ce déploiement.",
    },
    "notifications.honor.appId": {
      label: "ID d’application Honor",
      description: "ID de l’application sur le site développeur Honor.",
    },
    "notifications.honor.clientId": {
      label: "ID client Honor",
      description: "ID client du service push de l’application sur le site développeur Honor.",
    },
    "notifications.honor.clientSecret": {
      label: "Secret client Honor",
      description: "Secret client du service push de l’application sur le site développeur Honor.",
    },
    "notifications.honor.endpoint": {
      label: "Adresse des notifications push Honor",
      description: "Adresse du service de notifications push Honor. À modifier uniquement pour passer par le relais propre à ce déploiement.",
    },
    "notifications.honor.tokenEndpoint": {
      label: "Adresse des jetons Honor",
      description: "Adresse du point de terminaison des jetons Honor. À modifier uniquement pour passer par le relais propre à ce déploiement.",
    },
    "notifications.huawei.appId": {
      label: "ID d’application Huawei",
      description: "ID de l’application dans AppGallery Connect, également utilisé comme ID client OAuth.",
    },
    "notifications.huawei.appSecret": {
      label: "Secret d’application Huawei",
      description: "Secret de l’application dans AppGallery Connect.",
    },
    "notifications.huawei.endpoint": {
      label: "Adresse des notifications push Huawei",
      description: "Adresse du service Huawei Push Kit. À modifier uniquement pour passer par le relais propre à ce déploiement.",
    },
    "notifications.huawei.tokenEndpoint": {
      label: "Adresse des jetons Huawei",
      description: "Adresse du point de terminaison des jetons Huawei. À modifier uniquement pour passer par le relais propre à ce déploiement.",
    },
    "notifications.oppo.appKey": {
      label: "Clé d’application OPPO",
      description: "AppKey de l’application sur la plateforme ouverte OPPO.",
    },
    "notifications.oppo.endpoint": {
      label: "Adresse des notifications push OPPO",
      description: "Adresse du service de notifications push OPPO. À modifier uniquement pour passer par le relais propre à ce déploiement.",
    },
    "notifications.oppo.masterSecret": {
      label: "Secret principal OPPO",
      description: "MasterSecret de l’application sur la plateforme ouverte OPPO.",
    },
    "notifications.push.enabled": {
      label: "Notifications push",
      description: "Envoyer les notifications sur les téléphones. Si désactivé, elles restent visibles sur la page.",
    },
    "notifications.push.ttlSeconds": {
      label: "Durée de validité d’une notification push",
      description: "Durée en secondes de conservation si le téléphone est injoignable. Pour Firebase Cloud Messaging, la valeur par défaut et le maximum sont de quatre semaines.",
    },
    "notifications.mention.delaySeconds": {
      label: "Délai de notification d’une mention (secondes)",
      description: "Secondes avant de signaler une mention. L’annuler ou la retirer entre-temps annule l’avis. 0 prévient immédiatement. Valeur par défaut 5 et maximum 30 selon l’annulation d’envoi de Gmail (5, 10, 20 ou 30 s, blog.google, “How to undo send in Gmail for up to 30 seconds”, support.google.com/mail/answer/2645922).",
    },
    "notifications.retentionDays": {
      label: "Conservation des notifications en jours",
      description: "Nombre de jours dans la liste personnelle. Microsoft Teams conserve son flux d’activité 30 jours. Google ne publie aucune durée pour ses listes de notifications.",
    },
    "notifications.vivo.appId": {
      label: "ID d’application vivo",
      description: "AppID de l’application sur la plateforme ouverte vivo.",
    },
    "notifications.vivo.appKey": {
      label: "Clé d’application vivo",
      description: "AppKey de l’application sur la plateforme ouverte vivo.",
    },
    "notifications.vivo.appSecret": {
      label: "Secret d’application vivo",
      description: "AppSecret de l’application sur la plateforme ouverte vivo.",
    },
    "notifications.vivo.endpoint": {
      label: "Adresse des notifications push vivo",
      description: "Adresse du service de notifications push vivo. À modifier uniquement pour passer par le relais propre à ce déploiement.",
    },
    "notifications.xiaomi.appSecret": {
      label: "Secret d’application Xiaomi",
      description: "AppSecret de l’application sur le site développeur Xiaomi pour autoriser Mi Push.",
    },
    "notifications.xiaomi.endpoint": {
      label: "Adresse des notifications push Xiaomi",
      description: "Adresse du service Xiaomi Mi Push. À modifier uniquement pour passer par le relais propre à ce déploiement.",
    },
    "outbound.from.address": {
      label: "Adresse de l’expéditeur",
      description: "Adresse d’envoi. Par défaut, no-reply sur le domaine principal, le premier validé par l’organisation. Utilisez un domaine validé avec les enregistrements DNS indiqués ici.",
    },
    "outbound.from.name": {
      label: "Nom de l’expéditeur",
      description: "Nom affiché par les logiciels de messagerie. À défaut, celui de l’organisation.",
    },
    "outbound.route": {
      label: "Envoi des e-mails de l’espace de travail",
      description: "Envoi automatique des invitations, notifications et annonces. off désactive l’envoi, server utilise le serveur de l’organisation géré par l’application de messagerie et smtp le relais SMTP externe défini ci-dessous.",
      options: { "off": "Ne rien envoyer", "server": "Serveur de messagerie de votre organisation", "smtp": "Relais SMTP" },
    },
    "outbound.smtp.host": {
      label: "Hôte du relais SMTP",
      description: "Relais SMTP auquel transmettre les e-mails, par exemple smtp-relay.gmail.com pour Google Workspace ou smtp.office365.com pour Microsoft 365.",
    },
    "outbound.smtp.password": {
      label: "Mot de passe du relais SMTP",
      description: "Mot de passe du compte ou de l’application. Conservé chiffré sur le serveur, il n’apparaît jamais sur la page ni dans les journaux.",
    },
    "outbound.smtp.port": {
      label: "Port du relais SMTP",
      description: "587 pour l’envoi avec STARTTLS, 465 pour TLS dès la connexion (RFC 8314).",
    },
    "outbound.smtp.security": {
      label: "Sécurité du relais SMTP",
      description: "starttls chiffre après connexion (port 587), tls dès le début (port 465). Avec none, le mot de passe circule en clair. Seul un relais sur la machine de l’espace de travail accepte ce mode.",
      options: { "none": "Aucun", "starttls": "STARTTLS", "tls": "TLS" },
    },
    "outbound.smtp.user": {
      label: "Nom d’utilisateur du relais SMTP",
      description: "Compte de connexion au relais, généralement une adresse e-mail. Laissez vide pour ne pas vous connecter si le relais accepte le courrier selon l’adresse du serveur.",
    },
    "notifications.mail.enabled": {
      label: "Notifications par e-mail",
      description: "Recevoir par e-mail les notifications des applications comme les invitations. Sinon elles restent dans la liste et sur le téléphone. Google Calendar envoie aussi ses invitations par e-mail.",
    },
    "notifications.oemCalls.enabled": {
      label: "Passerelle d’appels dédiée aux fabricants Android",
      description: "Acheminer les appels entrants et annulations sur Huawei, Honor, Xiaomi, OPPO et vivo vers la passerelle du déploiement pour les canaux d’appel natifs approuvés.",
    },
    "notifications.oemCalls.endpoint": {
      label: "URL de la passerelle d’appels du fabricant",
      description: "Adresse HTTPS de l’adaptateur d’appels natifs. Il reçoit le jeton de l’appareil, l’appelant et l’expiration de chaque invitation.",
    },
    "notifications.oemCalls.token": {
      label: "Jeton Bearer de la passerelle d’appels du fabricant",
      description: "Identifiant de la passerelle pour cette organisation.",
    },
  },
  "de-DE": {
    "notifications.apns.endpoint": {
      label: "APNs-Adresse",
      description: "Adresse des Push-Dienstes von Apple. Nur für den Zugriff über ein eigenes Relay dieser Installation ändern.",
    },
    "notifications.apns.key": {
      label: "APNs-Schlüssel",
      description: "Inhalt der .p8-Schlüsseldatei mit Freigabe für VoIP-Push-Nachrichten für Anrufe.",
    },
    "notifications.apns.keyId": {
      label: "APNs-Schlüssel-ID",
      description: "10-stellige ID des vom iOS-App-Team erstellten Schlüssels für Apple Push Notifications (.p8).",
    },
    "notifications.apns.sandboxEndpoint": {
      label: "APNs-Sandbox-Adresse",
      description: "Adresse des Apple-Push-Dienstes für Entwicklungsversionen. Nur für den Zugriff über ein eigenes Relay dieser Installation ändern.",
    },
    "notifications.apns.teamId": {
      label: "Apple-Team-ID",
      description: "ID des Apple-Entwicklerteams, dem die iOS-App gehört.",
    },
    "notifications.attention.cardsEnabled": {
      label: "Hinweiskarten",
      description: "Relevante Hinweise unten rechts als Karten anzeigen. Deaktivieren blendet sie für die ganze Organisation aus. Liste und Zähler unter der Glocke sowie Smartphone-Hinweise bleiben. Einzelne Arten lassen sich persönlich ausblenden.",
    },
    "notifications.attention.cardCollapseSeconds": {
      label: "Hinweiskarten automatisch einklappen (Sekunden)",
      description: "Sekunden, bis unberührte P1- oder P2-Karten unten rechts ungelesen unter die Glocke wandern. P0 bleibt offen. Standard 30 gemäß Material/WCAG für nicht blockierende Hinweise.",
    },
    "notifications.attention.kindOverrides": {
      label: "Priorität und Eskalation je Hinweisart anpassen",
      description: "Die Organisation kann Standardpriorität und P0-Eskalationszeit je Art mit `<kind>:<level>[:<escalationMinutes>]` anpassen, etwa `approvals.request.pending:P1:15`.",
    },
    "notifications.attention.p0DailyCap": {
      label: "Tägliches Limit für P0-Pop-ups",
      description: "Maximale sofortige P0-Pop-ups pro Person und Tag. Weitere Einträge bleiben ohne Pop-up unter der Glocke. Die Administration erhält einen Hinweis zur Anpassung. Standardwert 5 nach PagerDuty zur Vermeidung von Alarmmüdigkeit.",
    },
    "notifications.attention.p0EscalationMinutes": {
      label: "P0-Eskalationsintervall (Minuten)",
      description: "Arbeitsminuten bis zur erneuten mobilen Meldung eines offenen P0 und nochmals bis zur Weitergabe an die Kalendervertretung oder nächste zuständige Person. Standard 30 nach ITIL und PagerDuty.",
    },
    "notifications.fcm.endpoint": {
      label: "FCM-Adresse",
      description: "Adresse des Dienstes Firebase Cloud Messaging. Nur für den Zugriff über ein eigenes Relay dieser Installation ändern.",
    },
    "notifications.fcm.serviceAccount": {
      label: "FCM-Dienstkonto",
      description: "JSON-Schlüsseldatei eines zum Nachrichtenversand berechtigten Dienstkontos im Firebase-Projekt der Android-App.",
    },
    "notifications.fcm.tokenEndpoint": {
      label: "Token-Adresse von Google",
      description: "Adresse des Token-Endpunkts von Google. Nur für den Zugriff über ein eigenes Relay dieser Installation ändern.",
    },
    "notifications.honor.appId": {
      label: "App-ID für Honor",
      description: "App-ID auf der Entwicklerseite von Honor.",
    },
    "notifications.honor.clientId": {
      label: "Honor-Client-ID",
      description: "Client-ID des Push-Dienstes der App auf der Entwicklerseite von Honor.",
    },
    "notifications.honor.clientSecret": {
      label: "Honor-Clientgeheimnis",
      description: "Clientgeheimnis des Push-Dienstes der App auf der Entwicklerseite von Honor.",
    },
    "notifications.honor.endpoint": {
      label: "Push-Adresse von Honor",
      description: "Adresse des Push-Dienstes von Honor. Nur für den Zugriff über ein eigenes Relay dieser Installation ändern.",
    },
    "notifications.honor.tokenEndpoint": {
      label: "Token-Adresse von Honor",
      description: "Adresse des Token-Endpunkts von Honor. Nur für den Zugriff über ein eigenes Relay dieser Installation ändern.",
    },
    "notifications.huawei.appId": {
      label: "App-ID für Huawei",
      description: "App-ID in AppGallery Connect, zugleich die OAuth-Client-ID.",
    },
    "notifications.huawei.appSecret": {
      label: "App-Geheimnis für Huawei",
      description: "App-Geheimnis in AppGallery Connect.",
    },
    "notifications.huawei.endpoint": {
      label: "Push-Adresse von Huawei",
      description: "Adresse des Dienstes Huawei Push Kit. Nur für den Zugriff über ein eigenes Relay dieser Installation ändern.",
    },
    "notifications.huawei.tokenEndpoint": {
      label: "Token-Adresse von Huawei",
      description: "Adresse des Token-Endpunkts von Huawei. Nur für den Zugriff über ein eigenes Relay dieser Installation ändern.",
    },
    "notifications.oppo.appKey": {
      label: "App-Schlüssel für OPPO",
      description: "AppKey der App auf der offenen Plattform von OPPO.",
    },
    "notifications.oppo.endpoint": {
      label: "Push-Adresse von OPPO",
      description: "Adresse des Push-Dienstes von OPPO. Nur für den Zugriff über ein eigenes Relay dieser Installation ändern.",
    },
    "notifications.oppo.masterSecret": {
      label: "Hauptgeheimnis für OPPO",
      description: "MasterSecret der App auf der offenen Plattform von OPPO.",
    },
    "notifications.push.enabled": {
      label: "Push-Benachrichtigungen",
      description: "Benachrichtigungen an Smartphones senden. Auch bei deaktivierter Option bleiben sie auf der Seite sichtbar.",
    },
    "notifications.push.ttlSeconds": {
      label: "Gültigkeitsdauer einer Push-Nachricht",
      description: "Aufbewahrung in Sekunden bei nicht erreichbarem Telefon. Bei Firebase Cloud Messaging sind vier Wochen Standard und Höchstwert.",
    },
    "notifications.mention.delaySeconds": {
      label: "Verzögerung bei Erwähnungen in Sekunden",
      description: "Sekunden bis zur Meldung einer Erwähnung. Vorheriges Rückgängigmachen oder Entfernen verhindert sie. 0 meldet sofort. Standard 5, maximal 30 wie beim Rückruf in Gmail (5, 10, 20 oder 30 Sekunden, blog.google, “How to undo send in Gmail for up to 30 seconds”, support.google.com/mail/answer/2645922).",
    },
    "notifications.retentionDays": {
      label: "Aufbewahrungsdauer von Benachrichtigungen in Tagen",
      description: "Tage in der persönlichen Liste. Microsoft Teams bewahrt den Aktivitätsfeed 30 Tage auf. Google nennt für Benachrichtigungslisten keine Frist.",
    },
    "notifications.vivo.appId": {
      label: "App-ID für vivo",
      description: "AppID der App auf der offenen Plattform von vivo.",
    },
    "notifications.vivo.appKey": {
      label: "App-Schlüssel für vivo",
      description: "AppKey der App auf der offenen Plattform von vivo.",
    },
    "notifications.vivo.appSecret": {
      label: "App-Geheimnis für vivo",
      description: "AppSecret der App auf der offenen Plattform von vivo.",
    },
    "notifications.vivo.endpoint": {
      label: "Push-Adresse von vivo",
      description: "Adresse des Push-Dienstes von vivo. Nur für den Zugriff über ein eigenes Relay dieser Installation ändern.",
    },
    "notifications.xiaomi.appSecret": {
      label: "App-Geheimnis für Xiaomi",
      description: "AppSecret der App auf der Xiaomi-Entwicklerseite für die Autorisierung von Mi Push.",
    },
    "notifications.xiaomi.endpoint": {
      label: "Push-Adresse von Xiaomi",
      description: "Adresse des Dienstes Xiaomi Mi Push. Nur für den Zugriff über ein eigenes Relay dieser Installation ändern.",
    },
    "outbound.from.address": {
      label: "Absenderadresse",
      description: "Ohne Angabe wird no-reply auf der zuerst bestätigten Hauptdomain der Organisation verwendet. Nutzen Sie eine bestätigte Domain mit den hier angegebenen DNS-Einträgen.",
    },
    "outbound.from.name": {
      label: "Absendername",
      description: "In Mailprogrammen angezeigter Name. Ohne Angabe erscheint der Organisationsname.",
    },
    "outbound.route": {
      label: "Mailversand des Arbeitsbereichs",
      description: "Automatischer Versand von Einladungen, Benachrichtigungen und Mitteilungen. off sendet nichts, server nutzt den von der Mail-App betriebenen eigenen Mailserver, smtp das unten konfigurierte externe SMTP-Relay.",
      options: { "off": "Nicht senden", "server": "Eigener Mailserver der Organisation", "smtp": "SMTP-Relay" },
    },
    "outbound.smtp.host": {
      label: "Host des SMTP-Relays",
      description: "SMTP-Relay für ausgehende E-Mails, etwa smtp-relay.gmail.com für Google Workspace oder smtp.office365.com für Microsoft 365.",
    },
    "outbound.smtp.password": {
      label: "Passwort des SMTP-Relays",
      description: "Passwort oder App-Passwort des Kontos. Es bleibt verschlüsselt auf dem Server und gelangt weder auf die Seite noch ins Protokoll.",
    },
    "outbound.smtp.port": {
      label: "Port des SMTP-Relays",
      description: "587 für den Versand mit STARTTLS, 465 für TLS ab Verbindungsaufbau (RFC 8314).",
    },
    "outbound.smtp.security": {
      label: "Sicherheit des SMTP-Relays",
      description: "starttls verschlüsselt nach dem Aufbau (Port 587), tls von Anfang an (Port 465). Da none das Passwort im Klartext überträgt, ist es nur für Relays auf demselben Rechner zulässig.",
      options: { "none": "Keine", "starttls": "STARTTLS", "tls": "TLS" },
    },
    "outbound.smtp.user": {
      label: "Benutzername des SMTP-Relays",
      description: "Konto für die Anmeldung am Relay, meist eine E-Mail-Adresse. Leer lassen, um die Anmeldung zu überspringen, wenn das Relay die Serveradresse prüft.",
    },
    "notifications.mail.enabled": {
      label: "E-Mail-Benachrichtigungen",
      description: "App-Benachrichtigungen wie Termineinladungen per E-Mail zustellen. Ohne E-Mail bleiben sie in der Liste und auf dem Smartphone. Auch Google Calendar verschickt Einladungen per E-Mail.",
    },
    "notifications.oemCalls.enabled": {
      label: "Eigenes Anruf-Gateway für Android-Hersteller",
      description: "Eingehende Anrufe und Rücknahmen für Huawei, Honor, Xiaomi, OPPO und vivo über das Gateway der Installation an genehmigte native Anrufkanäle leiten.",
    },
    "notifications.oemCalls.endpoint": {
      label: "URL des Hersteller-Gateways für Anrufe",
      description: "HTTPS-Adresse des Adapters für native Anrufe. Er erhält für jede Einladung Gerätetoken, Anrufer und Ablaufzeit.",
    },
    "notifications.oemCalls.token": {
      label: "Bearer-Token des Hersteller-Gateways für Anrufe",
      description: "Zugangsdaten der Organisation für das Gateway.",
    },
  },
  "es-ES": {
    "notifications.apns.endpoint": {
      label: "Dirección de APNs",
      description: "Dirección del servicio de notificaciones push de Apple. Cámbiala solo para usar un relay propio de este despliegue.",
    },
    "notifications.apns.key": {
      label: "Clave de APNs",
      description: "Contenido del archivo de clave .p8 con notificaciones push VoIP permitidas para llamadas.",
    },
    "notifications.apns.keyId": {
      label: "ID de clave de APNs",
      description: "ID de 10 caracteres de la clave de Apple Push Notifications (.p8) creada por el equipo de la app de iOS.",
    },
    "notifications.apns.sandboxEndpoint": {
      label: "Dirección del entorno de pruebas de APNs",
      description: "Dirección del servicio push de Apple para versiones de desarrollo. Cámbiala solo para usar un relay propio de este despliegue.",
    },
    "notifications.apns.teamId": {
      label: "ID de equipo de Apple",
      description: "ID del equipo de desarrollo de Apple al que pertenece la app de iOS.",
    },
    "notifications.attention.cardsEnabled": {
      label: "Tarjetas de atención",
      description: "Mostrar asuntos relevantes en tarjetas abajo a la derecha. Al desactivarlo se ocultan para toda la organización, pero se mantienen la lista y el contador de la campana y las alertas móviles. Cada persona puede ocultar tipos concretos.",
    },
    "notifications.attention.cardCollapseSeconds": {
      label: "Contraer tarjetas de atención (segundos)",
      description: "Segundos antes de que una tarjeta P1 o P2 sin tocar abajo a la derecha vuelva sin leer a la campana. Las P0 no se contraen solas. Por defecto 30 según Material/WCAG para avisos no bloqueantes.",
    },
    "notifications.attention.kindOverrides": {
      label: "Prioridad y escalado por tipo de aviso",
      description: "La organización puede ajustar la prioridad predeterminada y el tiempo de escalado P0 por tipo con `<kind>:<level>[:<escalationMinutes>]`, por ejemplo `approvals.request.pending:P1:15`.",
    },
    "notifications.attention.p0DailyCap": {
      label: "Límite diario de avisos emergentes P0",
      description: "Máximo de avisos P0 inmediatos por persona y día. Los demás quedan en la campana sin ventana y se avisa al administrador para ajustar el límite. El valor predeterminado de 5 sigue las recomendaciones de PagerDuty contra la fatiga por alertas.",
    },
    "notifications.attention.p0EscalationMinutes": {
      label: "Intervalo de escalado de P0 (minutos)",
      description: "Minutos laborables antes de reenviar al móvil un P0 sin atender y, tras el mismo intervalo, pasarlo al delegado del calendario o al siguiente responsable. Por defecto 30 según ITIL y PagerDuty.",
    },
    "notifications.fcm.endpoint": {
      label: "Dirección de FCM",
      description: "Dirección del servicio Firebase Cloud Messaging. Cámbiala solo para usar un relay propio de este despliegue.",
    },
    "notifications.fcm.serviceAccount": {
      label: "Cuenta de servicio de FCM",
      description: "Archivo de clave JSON de una cuenta de servicio del proyecto de Firebase de la app Android con permiso para enviar mensajes.",
    },
    "notifications.fcm.tokenEndpoint": {
      label: "Dirección de tokens de Google",
      description: "Dirección del punto de conexión de tokens de Google. Cámbiala solo para usar un relay propio de este despliegue.",
    },
    "notifications.honor.appId": {
      label: "ID de aplicación de Honor",
      description: "ID de la app en el sitio para desarrolladores de Honor.",
    },
    "notifications.honor.clientId": {
      label: "ID de cliente de Honor",
      description: "ID de cliente del servicio push de la app en el sitio para desarrolladores de Honor.",
    },
    "notifications.honor.clientSecret": {
      label: "Secreto de cliente de Honor",
      description: "Secreto de cliente del servicio push de la app en el sitio para desarrolladores de Honor.",
    },
    "notifications.honor.endpoint": {
      label: "Dirección de notificaciones push de Honor",
      description: "Dirección del servicio de notificaciones push de Honor. Cámbiala solo para usar un relay propio de este despliegue.",
    },
    "notifications.honor.tokenEndpoint": {
      label: "Dirección de tokens de Honor",
      description: "Dirección del punto de conexión de tokens de Honor. Cámbiala solo para usar un relay propio de este despliegue.",
    },
    "notifications.huawei.appId": {
      label: "ID de aplicación de Huawei",
      description: "ID de la app en AppGallery Connect, que también es su ID de cliente OAuth.",
    },
    "notifications.huawei.appSecret": {
      label: "Secreto de aplicación de Huawei",
      description: "Secreto de la aplicación en AppGallery Connect.",
    },
    "notifications.huawei.endpoint": {
      label: "Dirección de notificaciones push de Huawei",
      description: "Dirección del servicio Huawei Push Kit. Cámbiala solo para usar un relay propio de este despliegue.",
    },
    "notifications.huawei.tokenEndpoint": {
      label: "Dirección de tokens de Huawei",
      description: "Dirección del punto de conexión de tokens de Huawei. Cámbiala solo para usar un relay propio de este despliegue.",
    },
    "notifications.oppo.appKey": {
      label: "Clave de aplicación de OPPO",
      description: "AppKey de la aplicación en la plataforma abierta de OPPO.",
    },
    "notifications.oppo.endpoint": {
      label: "Dirección de notificaciones push de OPPO",
      description: "Dirección del servicio de notificaciones push de OPPO. Cámbiala solo para usar un relay propio de este despliegue.",
    },
    "notifications.oppo.masterSecret": {
      label: "Secreto maestro de OPPO",
      description: "MasterSecret de la aplicación en la plataforma abierta de OPPO.",
    },
    "notifications.push.enabled": {
      label: "Notificaciones push",
      description: "Enviar notificaciones a los móviles. Si se desactiva, seguirán apareciendo en la página.",
    },
    "notifications.push.ttlSeconds": {
      label: "Vigencia de una notificación push",
      description: "Segundos que se conserva una notificación si el móvil no está disponible. En Firebase Cloud Messaging, cuatro semanas es el valor predeterminado y el máximo.",
    },
    "notifications.mention.delaySeconds": {
      label: "Retraso del aviso de mención (segundos)",
      description: "Segundos hasta avisar de una mención. Si se deshace o elimina antes, se cancela el aviso. 0 avisa al instante. Por defecto 5 y máximo 30 según Deshacer envío de Gmail (5, 10, 20 o 30 s, blog.google, “How to undo send in Gmail for up to 30 seconds”, support.google.com/mail/answer/2645922).",
    },
    "notifications.retentionDays": {
      label: "Días de conservación de notificaciones",
      description: "Días en la lista personal. Microsoft Teams conserva la actividad 30 días. Google no publica un plazo para sus listas de notificaciones.",
    },
    "notifications.vivo.appId": {
      label: "ID de aplicación de vivo",
      description: "AppID de la aplicación en la plataforma abierta de vivo.",
    },
    "notifications.vivo.appKey": {
      label: "Clave de aplicación de vivo",
      description: "AppKey de la aplicación en la plataforma abierta de vivo.",
    },
    "notifications.vivo.appSecret": {
      label: "Secreto de aplicación de vivo",
      description: "AppSecret de la aplicación en la plataforma abierta de vivo.",
    },
    "notifications.vivo.endpoint": {
      label: "Dirección de notificaciones push de vivo",
      description: "Dirección del servicio de notificaciones push de vivo. Cámbiala solo para usar un relay propio de este despliegue.",
    },
    "notifications.xiaomi.appSecret": {
      label: "Secreto de aplicación de Xiaomi",
      description: "AppSecret de la app en el sitio para desarrolladores de Xiaomi que autoriza Mi Push.",
    },
    "notifications.xiaomi.endpoint": {
      label: "Dirección de notificaciones push de Xiaomi",
      description: "Dirección del servicio Xiaomi Mi Push. Cámbiala solo para usar un relay propio de este despliegue.",
    },
    "outbound.from.address": {
      label: "Dirección del remitente",
      description: "Si se deja en blanco, se usa no-reply en el dominio principal, el primero verificado. Usa un dominio verificado con los registros DNS indicados aquí.",
    },
    "outbound.from.name": {
      label: "Nombre del remitente",
      description: "Nombre que muestran los programas de correo. Si se deja en blanco, se usa el de la organización.",
    },
    "outbound.route": {
      label: "Envío de correo del espacio de trabajo",
      description: "Envío automático de invitaciones, notificaciones y avisos. off no envía nada, server usa el servidor de la organización gestionado por Correo y smtp usa el relay SMTP externo configurado abajo.",
      options: { "off": "No enviar", "server": "Servidor de correo de tu organización", "smtp": "Relay SMTP" },
    },
    "outbound.smtp.host": {
      label: "Host del relay SMTP",
      description: "Relay SMTP al que se entrega el correo, por ejemplo smtp-relay.gmail.com para Google Workspace o smtp.office365.com para Microsoft 365.",
    },
    "outbound.smtp.password": {
      label: "Contraseña del relay SMTP",
      description: "Contraseña de la cuenta o de aplicación. Se guarda cifrada en el servidor y nunca llega a la página ni al registro.",
    },
    "outbound.smtp.port": {
      label: "Puerto del relay SMTP",
      description: "587 para enviar con STARTTLS, 465 para TLS desde el inicio (RFC 8314).",
    },
    "outbound.smtp.security": {
      label: "Seguridad del relay SMTP",
      description: "starttls cifra tras la conexión (puerto 587), tls desde el inicio (puerto 465). none envía la contraseña sin cifrar y solo se admite en un relay del mismo equipo.",
      options: { "none": "Ninguno", "starttls": "STARTTLS", "tls": "TLS" },
    },
    "outbound.smtp.user": {
      label: "Nombre de usuario del relay SMTP",
      description: "Cuenta de acceso al relay, normalmente un correo. Deja en blanco para omitir el inicio de sesión si el relay acepta correo según la dirección del servidor.",
    },
    "notifications.mail.enabled": {
      label: "Notificaciones por correo",
      description: "Enviar avisos de las aplicaciones, como invitaciones, por correo. Si se desactiva, siguen en la lista y en el móvil. Google Calendar también envía invitaciones por correo.",
    },
    "notifications.oemCalls.enabled": {
      label: "Pasarela de llamadas para fabricantes de Android",
      description: "Enviar llamadas entrantes y cancelaciones de Huawei, Honor, Xiaomi, OPPO y vivo a la pasarela del despliegue para canales nativos autorizados.",
    },
    "notifications.oemCalls.endpoint": {
      label: "URL de la pasarela de llamadas del fabricante",
      description: "Dirección HTTPS del adaptador de llamadas nativas. Recibe el token del dispositivo, quién llama y la caducidad de cada invitación.",
    },
    "notifications.oemCalls.token": {
      label: "Token Bearer de la pasarela de llamadas del fabricante",
      description: "Credencial de la pasarela para esta organización.",
    },
  },
  "ca-ES": {
    "notifications.apns.endpoint": {
      label: "Adreça de APNs",
      description: "Adreça del servei de notificacions push de Apple. Canvia-la només per fer servir un retransmissor propi del desplegament.",
    },
    "notifications.apns.key": {
      label: "Clau d’APNs",
      description: "Contingut del fitxer de clau .p8 amb notificacions push VoIP permeses per a trucades.",
    },
    "notifications.apns.keyId": {
      label: "ID de clau d’APNs",
      description: "ID de 10 caràcters de la clau d’Apple Push Notifications (.p8) creada per l’equip de l’aplicació iOS.",
    },
    "notifications.apns.sandboxEndpoint": {
      label: "Adreça de l’entorn de proves d’APNs",
      description: "Adreça del servei push d’Apple per a versions de desenvolupament. Canvia-la només per fer servir un retransmissor propi del desplegament.",
    },
    "notifications.apns.teamId": {
      label: "ID d’equip d’Apple",
      description: "ID de l’equip de desenvolupament d’Apple al qual pertany l’aplicació iOS.",
    },
    "notifications.attention.cardsEnabled": {
      label: "Targetes d’atenció",
      description: "Mostra els assumptes rellevants en targetes a baix a la dreta. En desactivar-ho s’amaguen a tota l’organització, però es mantenen la llista i el comptador de la campana i els avisos al mòbil. Cadascú pot amagar tipus concrets.",
    },
    "notifications.attention.cardCollapseSeconds": {
      label: "Contreu les targetes d’atenció (segons)",
      description: "Segons fins que una targeta P1 o P2 sense tocar a baix a la dreta torni sense llegir a la campana. Les P0 no es contreuen soles. Per defecte 30 segons Material/WCAG per a avisos no blocadors.",
    },
    "notifications.attention.kindOverrides": {
      label: "Prioritat i escalat per tipus d’avís",
      description: "L’organització pot ajustar la prioritat per defecte i el temps d’escalat P0 per tipus amb `<kind>:<level>[:<escalationMinutes>]`, per exemple `approvals.request.pending:P1:15`.",
    },
    "notifications.attention.p0DailyCap": {
      label: "Límit diari d’avisos emergents P0",
      description: "Màxim d’avisos P0 immediats per persona i dia. Els altres queden a la campana sense finestra i s’avisa l’administrador per ajustar el límit. El valor per defecte de 5 segueix les recomanacions de PagerDuty contra la fatiga per alertes.",
    },
    "notifications.attention.p0EscalationMinutes": {
      label: "Interval d’escalat de P0 (minuts)",
      description: "Minuts laborables abans de reenviar al mòbil un P0 pendent i, després del mateix interval, passar-lo al delegat del calendari o al responsable següent. Per defecte 30 segons ITIL i PagerDuty.",
    },
    "notifications.fcm.endpoint": {
      label: "Adreça de FCM",
      description: "Adreça del servei Firebase Cloud Messaging. Canvia-la només per fer servir un retransmissor propi del desplegament.",
    },
    "notifications.fcm.serviceAccount": {
      label: "Compte de servei de FCM",
      description: "Fitxer de clau JSON d’un compte de servei del projecte de Firebase de l’aplicació Android amb permís per enviar missatges.",
    },
    "notifications.fcm.tokenEndpoint": {
      label: "Adreça de testimonis de Google",
      description: "Adreça del punt d’accés als testimonis de Google. Canvia-la només per fer servir un retransmissor propi del desplegament.",
    },
    "notifications.honor.appId": {
      label: "ID d’aplicació de Honor",
      description: "ID de l’aplicació al web per a desenvolupadors d’Honor.",
    },
    "notifications.honor.clientId": {
      label: "ID de client d’Honor",
      description: "ID de client del servei push de l’aplicació al web per a desenvolupadors d’Honor.",
    },
    "notifications.honor.clientSecret": {
      label: "Secret de client d’Honor",
      description: "Secret de client del servei push de l’aplicació al web per a desenvolupadors d’Honor.",
    },
    "notifications.honor.endpoint": {
      label: "Adreça de notificacions push de Honor",
      description: "Adreça del servei de notificacions push de Honor. Canvia-la només per fer servir un retransmissor propi del desplegament.",
    },
    "notifications.honor.tokenEndpoint": {
      label: "Adreça de testimonis de Honor",
      description: "Adreça del punt d’accés als testimonis de Honor. Canvia-la només per fer servir un retransmissor propi del desplegament.",
    },
    "notifications.huawei.appId": {
      label: "ID d’aplicació de Huawei",
      description: "ID de l’aplicació a AppGallery Connect, també utilitzat com a ID de client OAuth.",
    },
    "notifications.huawei.appSecret": {
      label: "Secret d’aplicació de Huawei",
      description: "Secret de l’aplicació a AppGallery Connect.",
    },
    "notifications.huawei.endpoint": {
      label: "Adreça de notificacions push de Huawei",
      description: "Adreça del servei Huawei Push Kit. Canvia-la només per fer servir un retransmissor propi del desplegament.",
    },
    "notifications.huawei.tokenEndpoint": {
      label: "Adreça de testimonis de Huawei",
      description: "Adreça del punt d’accés als testimonis de Huawei. Canvia-la només per fer servir un retransmissor propi del desplegament.",
    },
    "notifications.oppo.appKey": {
      label: "Clau d’aplicació de OPPO",
      description: "AppKey de l’aplicació a la plataforma oberta de OPPO.",
    },
    "notifications.oppo.endpoint": {
      label: "Adreça de notificacions push de OPPO",
      description: "Adreça del servei de notificacions push de OPPO. Canvia-la només per fer servir un retransmissor propi del desplegament.",
    },
    "notifications.oppo.masterSecret": {
      label: "Secret mestre d’OPPO",
      description: "MasterSecret de l’aplicació a la plataforma oberta de OPPO.",
    },
    "notifications.push.enabled": {
      label: "Notificacions push",
      description: "Envia notificacions als mòbils. Si es desactiva, es continuaran mostrant a la pàgina.",
    },
    "notifications.push.ttlSeconds": {
      label: "Vigència d’una notificació push",
      description: "Segons que es conserva una notificació si no es pot contactar amb el mòbil. A Firebase Cloud Messaging, quatre setmanes és el valor per defecte i el màxim.",
    },
    "notifications.mention.delaySeconds": {
      label: "Retard de l’avís de menció (segons)",
      description: "Segons fins a l’avís d’una menció. Desfer-la o eliminar-la abans cancel·la l’avís. 0 avisa a l’instant. Per defecte 5 i màxim 30 segons l’opció de desfer l’enviament de Gmail (5, 10, 20 o 30 s, blog.google, “How to undo send in Gmail for up to 30 seconds”, support.google.com/mail/answer/2645922).",
    },
    "notifications.retentionDays": {
      label: "Dies de conservació de notificacions",
      description: "Dies a la llista personal. Microsoft Teams conserva l’activitat 30 dies. Google no publica cap termini per a les llistes de notificacions.",
    },
    "notifications.vivo.appId": {
      label: "ID d’aplicació de vivo",
      description: "AppID de l’aplicació a la plataforma oberta de vivo.",
    },
    "notifications.vivo.appKey": {
      label: "Clau d’aplicació de vivo",
      description: "AppKey de l’aplicació a la plataforma oberta de vivo.",
    },
    "notifications.vivo.appSecret": {
      label: "Secret d’aplicació de vivo",
      description: "AppSecret de l’aplicació a la plataforma oberta de vivo.",
    },
    "notifications.vivo.endpoint": {
      label: "Adreça de notificacions push de vivo",
      description: "Adreça del servei de notificacions push de vivo. Canvia-la només per fer servir un retransmissor propi del desplegament.",
    },
    "notifications.xiaomi.appSecret": {
      label: "Secret d’aplicació de Xiaomi",
      description: "AppSecret de l’aplicació al web per a desenvolupadors de Xiaomi que autoritza Mi Push.",
    },
    "notifications.xiaomi.endpoint": {
      label: "Adreça de notificacions push de Xiaomi",
      description: "Adreça del servei Xiaomi Mi Push. Canvia-la només per fer servir un retransmissor propi del desplegament.",
    },
    "outbound.from.address": {
      label: "Adreça del remitent",
      description: "Si ho deixes en blanc, s’utilitza no-reply al domini principal, el primer verificat. Fes servir un domini verificat amb els registres DNS indicats aquí.",
    },
    "outbound.from.name": {
      label: "Nom del remitent",
      description: "Nom que mostren els programes de correu. Si es deixa en blanc, s’utilitza el de l’organització.",
    },
    "outbound.route": {
      label: "Enviament de correu de l’espai de treball",
      description: "Enviament automàtic d’invitacions, notificacions i avisos. off no envia res, server utilitza el servidor de l’organització gestionat per Correu i smtp el retransmissor SMTP extern configurat a sota.",
      options: { "off": "No enviïs res", "server": "Servidor de correu de l’organització", "smtp": "Retransmissor SMTP" },
    },
    "outbound.smtp.host": {
      label: "Amfitrió del retransmissor SMTP",
      description: "Servidor de retransmissió SMTP, com smtp-relay.gmail.com per a Google Workspace o smtp.office365.com per a Microsoft 365.",
    },
    "outbound.smtp.password": {
      label: "Contrasenya del retransmissor SMTP",
      description: "Contrasenya del compte o d’aplicació. Es desa xifrada al servidor i mai no arriba a la pàgina ni als registres.",
    },
    "outbound.smtp.port": {
      label: "Port del retransmissor SMTP",
      description: "587 per enviar amb STARTTLS, 465 per a TLS des de l’inici (RFC 8314).",
    },
    "outbound.smtp.security": {
      label: "Seguretat del retransmissor SMTP",
      description: "starttls xifra després de connectar (port 587), tls des de l’inici (port 465). none envia la contrasenya sense xifrar i només s’admet en un retransmissor del mateix equip.",
      options: { "none": "Cap", "starttls": "STARTTLS", "tls": "TLS" },
    },
    "outbound.smtp.user": {
      label: "Nom d’usuari del retransmissor SMTP",
      description: "Compte d’accés al retransmissor, normalment una adreça de correu. Deixa’l buit per ometre l’accés si accepta correu segons l’adreça del servidor.",
    },
    "notifications.mail.enabled": {
      label: "Notificacions per correu",
      description: "Envia avisos de les aplicacions, com ara invitacions, per correu. Si es desactiva, es mantenen a la llista i al mòbil. Google Calendar també envia invitacions per correu.",
    },
    "notifications.oemCalls.enabled": {
      label: "Passarel·la de trucades per a fabricants Android",
      description: "Envia les trucades entrants i les cancel·lacions de Huawei, Honor, Xiaomi, OPPO i vivo a la passarel·la del desplegament per als canals natius aprovats.",
    },
    "notifications.oemCalls.endpoint": {
      label: "URL de la passarel·la de trucades del fabricant",
      description: "Adreça HTTPS de l’adaptador de trucades natives. Rep el testimoni del dispositiu, qui truca i la caducitat de cada invitació.",
    },
    "notifications.oemCalls.token": {
      label: "Testimoni Bearer de la passarel·la de trucades del fabricant",
      description: "Credencial de la passarel·la per a aquesta organització.",
    },
  },
  "it-IT": {
    "notifications.apns.endpoint": {
      label: "Indirizzo di APNs",
      description: "Indirizzo del servizio di notifiche push Apple. Modifica solo per passare da un relay di questa installazione.",
    },
    "notifications.apns.key": {
      label: "Chiave APNs",
      description: "Contenuto del file di chiave .p8 con notifiche push VoIP abilitate per le chiamate.",
    },
    "notifications.apns.keyId": {
      label: "ID chiave APNs",
      description: "ID di 10 caratteri della chiave Apple Push Notifications (.p8) creata dal team dell’app iOS.",
    },
    "notifications.apns.sandboxEndpoint": {
      label: "Indirizzo sandbox APNs",
      description: "Indirizzo del servizio push Apple per le build di sviluppo. Modifica solo per passare da un relay di questa installazione.",
    },
    "notifications.apns.teamId": {
      label: "ID team Apple",
      description: "ID del team di sviluppo Apple a cui appartiene l’app iOS.",
    },
    "notifications.attention.cardsEnabled": {
      label: "Schede di attenzione",
      description: "Mostra gli elementi pertinenti in schede in basso a destra. Disattivando l’opzione le nascondi per tutti, senza modificare elenco e contatore della campanella o avvisi sul telefono. Ognuno può nascondere tipi specifici.",
    },
    "notifications.attention.cardCollapseSeconds": {
      label: "Chiusura automatica schede di attenzione (secondi)",
      description: "Secondi prima di riporre nella campanella le schede P1 o P2 in basso a destra non toccate, senza segnarle come lette. Le P0 restano aperte. Di norma 30 secondo Material/WCAG per gli avvisi non bloccanti.",
    },
    "notifications.attention.kindOverrides": {
      label: "Priorità ed escalation per tipo di avviso",
      description: "L’organizzazione può regolare priorità predefinita e tempi di escalation P0 per tipo con `<kind>:<level>[:<escalationMinutes>]`, ad esempio `approvals.request.pending:P1:15`.",
    },
    "notifications.attention.p0DailyCap": {
      label: "Limite giornaliero di avvisi P0 a comparsa",
      description: "Numero massimo di popup P0 immediati al giorno per persona. Gli altri restano nella campanella senza popup e l’amministratore riceve un avviso per regolare la soglia. Il valore predefinito di 5 segue le indicazioni di PagerDuty contro il sovraccarico di avvisi.",
    },
    "notifications.attention.p0EscalationMinutes": {
      label: "Intervallo di escalation P0 (minuti)",
      description: "Minuti lavorativi prima di reinviare al telefono un P0 non gestito e, dopo un altro intervallo uguale, passarlo al delegato del calendario o al responsabile successivo. Di norma 30 secondo ITIL e PagerDuty.",
    },
    "notifications.fcm.endpoint": {
      label: "Indirizzo di FCM",
      description: "Indirizzo del servizio Firebase Cloud Messaging. Modifica solo per passare da un relay di questa installazione.",
    },
    "notifications.fcm.serviceAccount": {
      label: "Account di servizio FCM",
      description: "File di chiave JSON di un account di servizio del progetto Firebase dell’app Android autorizzato a inviare messaggi.",
    },
    "notifications.fcm.tokenEndpoint": {
      label: "Indirizzo dei token Google",
      description: "Indirizzo dell’endpoint dei token Google. Modifica solo per passare da un relay di questa installazione.",
    },
    "notifications.honor.appId": {
      label: "ID app Honor",
      description: "ID dell’app sul sito sviluppatori Honor.",
    },
    "notifications.honor.clientId": {
      label: "ID client Honor",
      description: "ID client del servizio push dell’app sul sito sviluppatori Honor.",
    },
    "notifications.honor.clientSecret": {
      label: "Segreto client Honor",
      description: "Segreto client del servizio push dell’app sul sito sviluppatori Honor.",
    },
    "notifications.honor.endpoint": {
      label: "Indirizzo delle notifiche push Honor",
      description: "Indirizzo del servizio di notifiche push Honor. Modifica solo per passare da un relay di questa installazione.",
    },
    "notifications.honor.tokenEndpoint": {
      label: "Indirizzo dei token Honor",
      description: "Indirizzo dell’endpoint dei token Honor. Modifica solo per passare da un relay di questa installazione.",
    },
    "notifications.huawei.appId": {
      label: "ID app Huawei",
      description: "ID dell’app in AppGallery Connect, usato anche come ID client OAuth.",
    },
    "notifications.huawei.appSecret": {
      label: "Segreto app Huawei",
      description: "Segreto dell’app in AppGallery Connect.",
    },
    "notifications.huawei.endpoint": {
      label: "Indirizzo delle notifiche push Huawei",
      description: "Indirizzo del servizio Huawei Push Kit. Modifica solo per passare da un relay di questa installazione.",
    },
    "notifications.huawei.tokenEndpoint": {
      label: "Indirizzo dei token Huawei",
      description: "Indirizzo dell’endpoint dei token Huawei. Modifica solo per passare da un relay di questa installazione.",
    },
    "notifications.oppo.appKey": {
      label: "Chiave app OPPO",
      description: "AppKey dell’app sulla piattaforma aperta OPPO.",
    },
    "notifications.oppo.endpoint": {
      label: "Indirizzo delle notifiche push OPPO",
      description: "Indirizzo del servizio di notifiche push OPPO. Modifica solo per passare da un relay di questa installazione.",
    },
    "notifications.oppo.masterSecret": {
      label: "Segreto principale OPPO",
      description: "MasterSecret dell’app sulla piattaforma aperta OPPO.",
    },
    "notifications.push.enabled": {
      label: "Notifiche push",
      description: "Invia notifiche ai telefoni. Se disattivato, restano visibili nella pagina.",
    },
    "notifications.push.ttlSeconds": {
      label: "Validità di una notifica push",
      description: "Secondi di conservazione quando il telefono non è raggiungibile. Per Firebase Cloud Messaging quattro settimane sono il valore predefinito e massimo.",
    },
    "notifications.mention.delaySeconds": {
      label: "Ritardo della notifica di menzione (secondi)",
      description: "Secondi prima di notificare una menzione. Annullarla o rimuoverla prima evita l’avviso. 0 avvisa subito. Valore predefinito 5 e massimo 30 come in Annulla invio di Gmail (5, 10, 20 o 30 s, blog.google, “How to undo send in Gmail for up to 30 seconds”, support.google.com/mail/answer/2645922).",
    },
    "notifications.retentionDays": {
      label: "Giorni di conservazione delle notifiche",
      description: "Giorni nell’elenco personale. Microsoft Teams conserva il feed attività per 30 giorni. Google non pubblica una durata per gli elenchi di notifiche.",
    },
    "notifications.vivo.appId": {
      label: "ID app vivo",
      description: "AppID dell’app sulla piattaforma aperta vivo.",
    },
    "notifications.vivo.appKey": {
      label: "Chiave app vivo",
      description: "AppKey dell’app sulla piattaforma aperta vivo.",
    },
    "notifications.vivo.appSecret": {
      label: "Segreto app vivo",
      description: "AppSecret dell’app sulla piattaforma aperta vivo.",
    },
    "notifications.vivo.endpoint": {
      label: "Indirizzo delle notifiche push vivo",
      description: "Indirizzo del servizio di notifiche push vivo. Modifica solo per passare da un relay di questa installazione.",
    },
    "notifications.xiaomi.appSecret": {
      label: "Segreto app Xiaomi",
      description: "AppSecret dell’app sul sito sviluppatori Xiaomi per autorizzare Mi Push.",
    },
    "notifications.xiaomi.endpoint": {
      label: "Indirizzo delle notifiche push Xiaomi",
      description: "Indirizzo del servizio Xiaomi Mi Push. Modifica solo per passare da un relay di questa installazione.",
    },
    "outbound.from.address": {
      label: "Indirizzo del mittente",
      description: "Se vuoto, viene usato no-reply sul dominio principale, il primo verificato. Usa un dominio verificato con i record DNS elencati qui.",
    },
    "outbound.from.name": {
      label: "Nome del mittente",
      description: "Nome mostrato dai programmi di posta. Se vuoto, si usa quello dell’organizzazione.",
    },
    "outbound.route": {
      label: "Invio di posta dello spazio di lavoro",
      description: "Invio automatico di inviti, notifiche e avvisi. off non invia nulla, server usa il server dell’organizzazione gestito dall’app Posta e smtp il relay SMTP esterno configurato sotto.",
      options: { "off": "Non inviare", "server": "Server di posta dell’organizzazione", "smtp": "Relay SMTP" },
    },
    "outbound.smtp.host": {
      label: "Host del relay SMTP",
      description: "Relay SMTP a cui affidare la posta, ad esempio smtp-relay.gmail.com per Google Workspace o smtp.office365.com per Microsoft 365.",
    },
    "outbound.smtp.password": {
      label: "Password del relay SMTP",
      description: "Password dell’account o dell’app. Rimane cifrata sul server e non compare mai nella pagina né nei log.",
    },
    "outbound.smtp.port": {
      label: "Porta del relay SMTP",
      description: "587 per l’invio con STARTTLS, 465 per TLS fin dall’inizio (RFC 8314).",
    },
    "outbound.smtp.security": {
      label: "Sicurezza del relay SMTP",
      description: "starttls cifra dopo la connessione (porta 587), tls fin dall’inizio (porta 465). none trasmette la password in chiaro ed è ammesso solo per un relay sulla stessa macchina.",
      options: { "none": "Nessuno", "starttls": "STARTTLS", "tls": "TLS" },
    },
    "outbound.smtp.user": {
      label: "Nome utente del relay SMTP",
      description: "Account per accedere al relay, di solito un indirizzo email. Lascia vuoto per evitare l’accesso se il relay accetta la posta in base all’indirizzo del server.",
    },
    "notifications.mail.enabled": {
      label: "Notifiche email",
      description: "Recapita via email le notifiche delle app come gli inviti. Se disattivato, restano nell’elenco e sul telefono. Anche Google Calendar invia gli inviti via email.",
    },
    "notifications.oemCalls.enabled": {
      label: "Gateway chiamate dedicato ai produttori Android",
      description: "Instrada chiamate in arrivo e annullamenti su Huawei, Honor, Xiaomi, OPPO e vivo verso il gateway dell’installazione per i canali nativi approvati.",
    },
    "notifications.oemCalls.endpoint": {
      label: "URL del gateway chiamate del produttore",
      description: "Indirizzo HTTPS dell’adattatore per chiamate native. Riceve token del dispositivo, chiamante e scadenza per ogni invito.",
    },
    "notifications.oemCalls.token": {
      label: "Token Bearer del gateway chiamate del produttore",
      description: "Credenziale del gateway per questa organizzazione.",
    },
  },
  "pt-BR": {
    "notifications.apns.endpoint": {
      label: "Endereço do APNs",
      description: "Endereço do serviço de notificações push da Apple. Altere apenas para usar um relay próprio desta implantação.",
    },
    "notifications.apns.key": {
      label: "Chave APNs",
      description: "Conteúdo do arquivo de chave .p8 com permissão de push VoIP para chamadas.",
    },
    "notifications.apns.keyId": {
      label: "ID da chave APNs",
      description: "ID de 10 caracteres da chave do Apple Push Notifications (.p8) criada pela equipe do app iOS.",
    },
    "notifications.apns.sandboxEndpoint": {
      label: "Endereço de testes do APNs",
      description: "Endereço do serviço de push da Apple para versões de desenvolvimento. Altere apenas para usar um relay próprio desta implantação.",
    },
    "notifications.apns.teamId": {
      label: "ID da equipe Apple",
      description: "ID da equipe de desenvolvimento da Apple à qual o app iOS pertence.",
    },
    "notifications.attention.cardsEnabled": {
      label: "Cartões de atenção",
      description: "Mostrar itens relevantes em cartões no canto inferior direito. Desativar oculta os cartões para toda a organização, mantendo a lista e a contagem no sino e os alertas no celular. Cada pessoa pode ocultar tipos específicos.",
    },
    "notifications.attention.cardCollapseSeconds": {
      label: "Recolher cartões de atenção (segundos)",
      description: "Segundos até um cartão P1 ou P2 intocado no canto inferior direito voltar ao sino sem ser marcado como lido. P0 nunca recolhe sozinho. Padrão de 30 conforme Material/WCAG para avisos não bloqueantes.",
    },
    "notifications.attention.kindOverrides": {
      label: "Prioridade e escalonamento por tipo de alerta",
      description: "A organização pode ajustar a prioridade padrão e o prazo de escalonamento P0 por tipo com `<kind>:<level>[:<escalationMinutes>]`, por exemplo `approvals.request.pending:P1:15`.",
    },
    "notifications.attention.p0DailyCap": {
      label: "Limite diário de pop-ups P0",
      description: "Máximo de pop-ups P0 imediatos por pessoa por dia. Os demais ficam no sino sem pop-up e o administrador recebe um aviso para ajustar o limite. O padrão de 5 segue a orientação do PagerDuty para evitar fadiga de alertas.",
    },
    "notifications.attention.p0EscalationMinutes": {
      label: "Intervalo de escalonamento P0 (minutos)",
      description: "Minutos úteis até reenviar ao celular um P0 pendente e, após o mesmo intervalo, encaminhá-lo ao delegado da agenda ou próximo responsável. Padrão de 30 conforme ITIL e PagerDuty.",
    },
    "notifications.fcm.endpoint": {
      label: "Endereço do FCM",
      description: "Endereço do serviço Firebase Cloud Messaging. Altere apenas para usar um relay próprio desta implantação.",
    },
    "notifications.fcm.serviceAccount": {
      label: "Conta de serviço FCM",
      description: "Arquivo de chave JSON de uma conta de serviço do projeto Firebase do app Android com permissão para enviar mensagens.",
    },
    "notifications.fcm.tokenEndpoint": {
      label: "Endereço de tokens do Google",
      description: "Endereço do endpoint de tokens de Google. Altere apenas para usar um relay próprio desta implantação.",
    },
    "notifications.honor.appId": {
      label: "ID do app Honor",
      description: "ID do app no site de desenvolvedores da Honor.",
    },
    "notifications.honor.clientId": {
      label: "ID do cliente Honor",
      description: "ID do cliente do serviço de push do app no site de desenvolvedores da Honor.",
    },
    "notifications.honor.clientSecret": {
      label: "Segredo do cliente Honor",
      description: "Segredo do cliente do serviço de push do app no site de desenvolvedores da Honor.",
    },
    "notifications.honor.endpoint": {
      label: "Endereço de push da Honor",
      description: "Endereço do serviço de notificações push da Honor. Altere apenas para usar um relay próprio desta implantação.",
    },
    "notifications.honor.tokenEndpoint": {
      label: "Endereço de tokens da Honor",
      description: "Endereço do endpoint de tokens de Honor. Altere apenas para usar um relay próprio desta implantação.",
    },
    "notifications.huawei.appId": {
      label: "ID do app Huawei",
      description: "ID do app no AppGallery Connect, também usado como ID de cliente OAuth.",
    },
    "notifications.huawei.appSecret": {
      label: "Segredo do app Huawei",
      description: "Segredo do app no AppGallery Connect.",
    },
    "notifications.huawei.endpoint": {
      label: "Endereço de push da Huawei",
      description: "Endereço do serviço Huawei Push Kit. Altere apenas para usar um relay próprio desta implantação.",
    },
    "notifications.huawei.tokenEndpoint": {
      label: "Endereço de tokens da Huawei",
      description: "Endereço do endpoint de tokens de Huawei. Altere apenas para usar um relay próprio desta implantação.",
    },
    "notifications.oppo.appKey": {
      label: "Chave do app OPPO",
      description: "AppKey do app na plataforma aberta da OPPO.",
    },
    "notifications.oppo.endpoint": {
      label: "Endereço de push da OPPO",
      description: "Endereço do serviço de notificações push da OPPO. Altere apenas para usar um relay próprio desta implantação.",
    },
    "notifications.oppo.masterSecret": {
      label: "Segredo mestre OPPO",
      description: "MasterSecret do app na plataforma aberta da OPPO.",
    },
    "notifications.push.enabled": {
      label: "Notificações push",
      description: "Enviar notificações aos celulares. Se desativado, elas ainda aparecem na página.",
    },
    "notifications.push.ttlSeconds": {
      label: "Validade da notificação push",
      description: "Segundos de retenção quando o celular está inacessível. No Firebase Cloud Messaging, quatro semanas é o valor padrão e máximo.",
    },
    "notifications.mention.delaySeconds": {
      label: "Atraso do aviso de menção (segundos)",
      description: "Segundos até notificar uma menção. Desfazer ou remover antes cancela o aviso. 0 avisa na hora. Padrão 5 e máximo 30 conforme Desfazer envio do Gmail (5, 10, 20 ou 30 s, blog.google, “How to undo send in Gmail for up to 30 seconds”, support.google.com/mail/answer/2645922).",
    },
    "notifications.retentionDays": {
      label: "Dias de retenção das notificações",
      description: "Dias na lista pessoal. O Microsoft Teams mantém o feed de atividades por 30 dias. O Google não divulga um prazo para as listas de notificações.",
    },
    "notifications.vivo.appId": {
      label: "ID do app vivo",
      description: "AppID do app na plataforma aberta da vivo.",
    },
    "notifications.vivo.appKey": {
      label: "Chave do app vivo",
      description: "AppKey do app na plataforma aberta da vivo.",
    },
    "notifications.vivo.appSecret": {
      label: "Segredo do app vivo",
      description: "AppSecret do app na plataforma aberta da vivo.",
    },
    "notifications.vivo.endpoint": {
      label: "Endereço de push da vivo",
      description: "Endereço do serviço de notificações push da vivo. Altere apenas para usar um relay próprio desta implantação.",
    },
    "notifications.xiaomi.appSecret": {
      label: "Segredo do app Xiaomi",
      description: "AppSecret do app no site de desenvolvedores da Xiaomi para autorizar o Mi Push.",
    },
    "notifications.xiaomi.endpoint": {
      label: "Endereço de push da Xiaomi",
      description: "Endereço do serviço Xiaomi Mi Push. Altere apenas para usar um relay próprio desta implantação.",
    },
    "outbound.from.address": {
      label: "Endereço do remetente",
      description: "Se ficar em branco, será usado no-reply no domínio principal, o primeiro verificado. Use um domínio verificado com os registros DNS indicados nesta página.",
    },
    "outbound.from.name": {
      label: "Nome do remetente",
      description: "Nome exibido nos aplicativos de e-mail. Se ficar em branco, será usado o da organização.",
    },
    "outbound.route": {
      label: "Envio de e-mails do espaço de trabalho",
      description: "Envio automático de convites, notificações e avisos. off não envia nada, server usa o servidor da organização operado pelo app de e-mail e smtp usa o relay SMTP externo configurado abaixo.",
      options: { "off": "Não enviar", "server": "Servidor de e-mail da organização", "smtp": "Relay SMTP" },
    },
    "outbound.smtp.host": {
      label: "Host do relay SMTP",
      description: "Relay SMTP que recebe os e-mails, como smtp-relay.gmail.com para Google Workspace ou smtp.office365.com para Microsoft 365.",
    },
    "outbound.smtp.password": {
      label: "Senha do relay SMTP",
      description: "Senha da conta ou de app. Fica criptografada no servidor e nunca chega à página ou aos registros.",
    },
    "outbound.smtp.port": {
      label: "Porta do relay SMTP",
      description: "587 para envio com STARTTLS, 465 para TLS desde o início (RFC 8314).",
    },
    "outbound.smtp.security": {
      label: "Segurança do relay SMTP",
      description: "starttls criptografa após conectar (porta 587), tls desde o início (porta 465). none envia a senha sem criptografia e só é permitido para um relay na mesma máquina.",
      options: { "none": "Nenhum", "starttls": "STARTTLS", "tls": "TLS" },
    },
    "outbound.smtp.user": {
      label: "Nome de usuário do relay SMTP",
      description: "Conta de login no relay, geralmente um endereço de e-mail. Deixe em branco para pular o login se o relay aceitar e-mails pelo endereço do servidor.",
    },
    "notifications.mail.enabled": {
      label: "Notificações por e-mail",
      description: "Enviar notificações dos apps, como convites, por e-mail. Se desativado, elas continuam na lista e no celular. O Google Calendar também envia convites por e-mail.",
    },
    "notifications.oemCalls.enabled": {
      label: "Gateway de chamadas dedicado a fabricantes Android",
      description: "Encaminhar chamadas recebidas e cancelamentos em Huawei, Honor, Xiaomi, OPPO e vivo ao gateway da implantação para canais nativos aprovados.",
    },
    "notifications.oemCalls.endpoint": {
      label: "URL do gateway de chamadas do fabricante",
      description: "Endereço HTTPS do adaptador de chamadas nativas. Recebe o token do dispositivo, quem ligou e o prazo de cada convite.",
    },
    "notifications.oemCalls.token": {
      label: "Token Bearer do gateway de chamadas do fabricante",
      description: "Credencial do gateway para esta organização.",
    },
  },
  "ru-RU": {
    "notifications.apns.endpoint": {
      label: "Адрес APNs",
      description: "Адрес службы push-уведомлений Apple. Меняйте только для подключения через собственный ретранслятор этой установки.",
    },
    "notifications.apns.key": {
      label: "Ключ APNs",
      description: "Содержимое файла ключа .p8 с разрешением push-уведомлений VoIP для вызовов.",
    },
    "notifications.apns.keyId": {
      label: "ID ключа APNs",
      description: "ID из 10 символов для ключа Apple Push Notifications (.p8), созданного командой приложения iOS.",
    },
    "notifications.apns.sandboxEndpoint": {
      label: "Адрес песочницы APNs",
      description: "Адрес службы push-уведомлений Apple для сборок разработки. Меняйте только для подключения через собственный ретранслятор этой установки.",
    },
    "notifications.apns.teamId": {
      label: "ID команды Apple",
      description: "ID команды разработчиков Apple, которой принадлежит приложение iOS.",
    },
    "notifications.attention.cardsEnabled": {
      label: "Карточки уведомлений",
      description: "Показывать важные для человека события на карточках справа внизу. Отключение скрывает карточки для всей организации, сохраняя список и счётчик под колокольчиком и оповещения на телефоне. В личных настройках можно скрыть отдельные типы.",
    },
    "notifications.attention.cardCollapseSeconds": {
      label: "Автосворачивание карточек в секундах",
      description: "Через сколько секунд нетронутая карточка P1 или P2 справа внизу вернётся под колокольчик непрочитанной. P0 не сворачивается. По умолчанию 30 по рекомендации Material/WCAG для неблокирующих уведомлений.",
    },
    "notifications.attention.kindOverrides": {
      label: "Приоритет и эскалация по типам уведомлений",
      description: "Организация может изменить приоритет по умолчанию и время эскалации P0 по типам. Формат `<kind>:<level>[:<escalationMinutes>]`, например `approvals.request.pending:P1:15`.",
    },
    "notifications.attention.p0DailyCap": {
      label: "Дневной лимит всплывающих уведомлений P0",
      description: "Лимит мгновенных всплывающих уведомлений P0 на человека в день. Остальные остаются под колокольчиком без всплывающего окна, администратор получает предложение изменить порог. По умолчанию 5 согласно рекомендациям PagerDuty против усталости от оповещений.",
    },
    "notifications.attention.p0EscalationMinutes": {
      label: "Интервал эскалации P0 в минутах",
      description: "Через сколько рабочих минут повторить P0 на телефоне. Ещё через такой же срок передать его заместителю по календарю или следующему ответственному. По умолчанию 30 по практике ITIL и PagerDuty.",
    },
    "notifications.fcm.endpoint": {
      label: "Адрес FCM",
      description: "Адрес службы Firebase Cloud Messaging. Меняйте только для подключения через собственный ретранслятор этой установки.",
    },
    "notifications.fcm.serviceAccount": {
      label: "Сервисный аккаунт FCM",
      description: "Файл ключа JSON сервисного аккаунта проекта Firebase приложения Android с правом отправки сообщений.",
    },
    "notifications.fcm.tokenEndpoint": {
      label: "Адрес токенов Google",
      description: "Адрес конечной точки выдачи токенов Google. Меняйте только для подключения через собственный ретранслятор этой установки.",
    },
    "notifications.honor.appId": {
      label: "ID приложения Honor",
      description: "ID приложения на сайте разработчиков Honor.",
    },
    "notifications.honor.clientId": {
      label: "ID клиента Honor",
      description: "ID клиента службы push-уведомлений приложения на сайте разработчиков Honor.",
    },
    "notifications.honor.clientSecret": {
      label: "Секрет клиента Honor",
      description: "Секрет клиента службы push-уведомлений приложения на сайте разработчиков Honor.",
    },
    "notifications.honor.endpoint": {
      label: "Адрес push-уведомлений Honor",
      description: "Адрес службы push-уведомлений Honor. Меняйте только для подключения через собственный ретранслятор этой установки.",
    },
    "notifications.honor.tokenEndpoint": {
      label: "Адрес токенов Honor",
      description: "Адрес конечной точки выдачи токенов Honor. Меняйте только для подключения через собственный ретранслятор этой установки.",
    },
    "notifications.huawei.appId": {
      label: "ID приложения Huawei",
      description: "ID приложения в AppGallery Connect. Также используется как ID клиента OAuth.",
    },
    "notifications.huawei.appSecret": {
      label: "Секрет приложения Huawei",
      description: "Секрет приложения в AppGallery Connect.",
    },
    "notifications.huawei.endpoint": {
      label: "Адрес push-уведомлений Huawei",
      description: "Адрес службы Huawei Push Kit. Меняйте только для подключения через собственный ретранслятор этой установки.",
    },
    "notifications.huawei.tokenEndpoint": {
      label: "Адрес токенов Huawei",
      description: "Адрес конечной точки выдачи токенов Huawei. Меняйте только для подключения через собственный ретранслятор этой установки.",
    },
    "notifications.oppo.appKey": {
      label: "Ключ приложения OPPO",
      description: "AppKey приложения на открытой платформе OPPO.",
    },
    "notifications.oppo.endpoint": {
      label: "Адрес push-уведомлений OPPO",
      description: "Адрес службы push-уведомлений OPPO. Меняйте только для подключения через собственный ретранслятор этой установки.",
    },
    "notifications.oppo.masterSecret": {
      label: "Главный секрет OPPO",
      description: "MasterSecret приложения на открытой платформе OPPO.",
    },
    "notifications.push.enabled": {
      label: "Push-уведомления",
      description: "Отправлять уведомления на телефоны. При отключении они по-прежнему видны на странице.",
    },
    "notifications.push.ttlSeconds": {
      label: "Срок действия push-уведомления",
      description: "Сколько секунд хранить уведомление, если телефон недоступен. В Firebase Cloud Messaging значение по умолчанию и максимум — четыре недели.",
    },
    "notifications.mention.delaySeconds": {
      label: "Задержка уведомления об упоминании в секундах",
      description: "Сколько секунд ждать до уведомления. Отмена или удаление упоминания за это время отменяет уведомление. 0 — сразу. По умолчанию 5, максимум 30, как для отмены отправки Gmail (5, 10, 20 или 30 с, blog.google, “How to undo send in Gmail for up to 30 seconds”, support.google.com/mail/answer/2645922).",
    },
    "notifications.retentionDays": {
      label: "Срок хранения уведомлений в днях",
      description: "Число дней в личном списке. Microsoft Teams хранит ленту активности 30 дней. Google не публикует срок для списков уведомлений.",
    },
    "notifications.vivo.appId": {
      label: "ID приложения vivo",
      description: "AppID приложения на открытой платформе vivo.",
    },
    "notifications.vivo.appKey": {
      label: "Ключ приложения vivo",
      description: "AppKey приложения на открытой платформе vivo.",
    },
    "notifications.vivo.appSecret": {
      label: "Секрет приложения vivo",
      description: "AppSecret приложения на открытой платформе vivo.",
    },
    "notifications.vivo.endpoint": {
      label: "Адрес push-уведомлений vivo",
      description: "Адрес службы push-уведомлений vivo. Меняйте только для подключения через собственный ретранслятор этой установки.",
    },
    "notifications.xiaomi.appSecret": {
      label: "Секрет приложения Xiaomi",
      description: "AppSecret приложения с сайта разработчиков Xiaomi для авторизации Mi Push.",
    },
    "notifications.xiaomi.endpoint": {
      label: "Адрес push-уведомлений Xiaomi",
      description: "Адрес службы Xiaomi Mi Push. Меняйте только для подключения через собственный ретранслятор этой установки.",
    },
    "outbound.from.address": {
      label: "Адрес отправителя",
      description: "По умолчанию используется no-reply в основном домене, который организация подтвердила первым. Выберите подтверждённый домен с указанными здесь записями DNS.",
    },
    "outbound.from.name": {
      label: "Имя отправителя",
      description: "Имя в почтовых программах. По умолчанию — название организации.",
    },
    "outbound.route": {
      label: "Отправка почты рабочего пространства",
      description: "Отправка приглашений, уведомлений и объявлений. off отключает отправку, server использует сервер организации под управлением приложения «Почта», smtp — внешний ретранслятор SMTP, указанный ниже.",
      options: { "off": "Не отправлять", "server": "Собственный почтовый сервер организации", "smtp": "Ретранслятор SMTP" },
    },
    "outbound.smtp.host": {
      label: "Узел ретранслятора SMTP",
      description: "Ретранслятор SMTP, например smtp-relay.gmail.com для Google Workspace или smtp.office365.com для Microsoft 365.",
    },
    "outbound.smtp.password": {
      label: "Пароль ретранслятора SMTP",
      description: "Пароль аккаунта или приложения хранится на сервере в зашифрованном виде и никогда не попадает на страницу или в журнал.",
    },
    "outbound.smtp.port": {
      label: "Порт ретранслятора SMTP",
      description: "587 для отправки с STARTTLS, 465 для TLS с начала соединения (RFC 8314).",
    },
    "outbound.smtp.security": {
      label: "Защита ретранслятора SMTP",
      description: "starttls включает шифрование после соединения (порт 587), tls — сразу (порт 465). При none пароль передаётся открыто, поэтому режим разрешён только для ретранслятора на том же компьютере.",
      options: { "none": "Нет", "starttls": "STARTTLS", "tls": "TLS" },
    },
    "outbound.smtp.user": {
      label: "Имя пользователя ретранслятора SMTP",
      description: "Учётная запись для входа на ретранслятор, обычно адрес почты. Оставьте пустым для работы без входа, если почта принимается по адресу сервера.",
    },
    "notifications.mail.enabled": {
      label: "Уведомления по почте",
      description: "Отправлять по почте уведомления приложений, например приглашения календаря. При отключении они остаются в списке и на телефоне. Google Calendar тоже присылает приглашения по почте.",
    },
    "notifications.oemCalls.enabled": {
      label: "Шлюз вызовов для производителей Android-устройств",
      description: "Направлять входящие вызовы и их отмену на устройствах Huawei, Honor, Xiaomi, OPPO и vivo через шлюз развёртывания для одобренных системных каналов вызова.",
    },
    "notifications.oemCalls.endpoint": {
      label: "URL шлюза вызовов производителя",
      description: "HTTPS-адрес адаптера системных вызовов. Для каждого приглашения получает токен устройства, данные звонящего и срок действия.",
    },
    "notifications.oemCalls.token": {
      label: "Токен Bearer шлюза вызовов производителя",
      description: "Данные доступа этой организации к шлюзу.",
    },
  },
  "pl-PL": {
    "notifications.apns.endpoint": {
      label: "Adres APNs",
      description: "Adres usługi powiadomień push Apple. Zmień tylko w przypadku korzystania z własnego przekaźnika tego wdrożenia.",
    },
    "notifications.apns.key": {
      label: "Klucz APNs",
      description: "Zawartość pliku klucza .p8 z uprawnieniem do powiadomień push VoIP dla połączeń.",
    },
    "notifications.apns.keyId": {
      label: "Identyfikator klucza APNs",
      description: "10-znakowy identyfikator klucza Apple Push Notifications (.p8) utworzonego przez zespół aplikacji iOS.",
    },
    "notifications.apns.sandboxEndpoint": {
      label: "Adres środowiska testowego APNs",
      description: "Adres usługi push Apple dla wersji deweloperskich. Zmień tylko w przypadku korzystania z własnego przekaźnika tego wdrożenia.",
    },
    "notifications.apns.teamId": {
      label: "Identyfikator zespołu Apple",
      description: "Identyfikator zespołu programistów Apple, do którego należy aplikacja iOS.",
    },
    "notifications.attention.cardsEnabled": {
      label: "Karty powiadomień",
      description: "Pokazuj istotne sprawy na kartach w prawym dolnym rogu. Wyłączenie ukrywa je w całej organizacji, pozostawiając listę i licznik pod dzwonkiem oraz alerty na telefonie. Każdy może ukryć wybrane typy w swoich ustawieniach.",
    },
    "notifications.attention.cardCollapseSeconds": {
      label: "Automatyczne zwijanie kart powiadomień (sekundy)",
      description: "Po ilu sekundach nieużywana karta P1 lub P2 w prawym dolnym rogu wraca pod dzwonek jako nieprzeczytana. P0 nie zwija się samo. Domyślnie 30 według Material/WCAG dla powiadomień nieblokujących.",
    },
    "notifications.attention.kindOverrides": {
      label: "Priorytet i eskalacja według typu alertu",
      description: "Organizacja może dostosować domyślny priorytet i czas eskalacji P0 według typu w formacie `<kind>:<level>[:<escalationMinutes>]`, np. `approvals.request.pending:P1:15`.",
    },
    "notifications.attention.p0DailyCap": {
      label: "Dzienny limit wyskakujących alertów P0",
      description: "Maksymalna liczba natychmiastowych okien P0 na osobę dziennie. Kolejne alerty zostają pod dzwonkiem bez okna, a administrator otrzymuje monit o dostosowanie limitu. Domyślnie 5 zgodnie z zaleceniami PagerDuty dotyczącymi zmęczenia alertami.",
    },
    "notifications.attention.p0EscalationMinutes": {
      label: "Odstęp eskalacji P0 (minuty)",
      description: "Minuty pracy do ponownej wysyłki nieobsłużonego P0 na telefon i tyle samo do przekazania zastępcy z kalendarza lub kolejnej osobie. Domyślnie 30 według ITIL i PagerDuty.",
    },
    "notifications.fcm.endpoint": {
      label: "Adres FCM",
      description: "Adres usługi Firebase Cloud Messaging. Zmień tylko w przypadku korzystania z własnego przekaźnika tego wdrożenia.",
    },
    "notifications.fcm.serviceAccount": {
      label: "Konto usługi FCM",
      description: "Plik klucza JSON konta usługi w projekcie Firebase aplikacji Android z prawem wysyłania wiadomości.",
    },
    "notifications.fcm.tokenEndpoint": {
      label: "Adres tokenów Google",
      description: "Adres punktu końcowego tokenów Google. Zmień tylko w przypadku korzystania z własnego przekaźnika tego wdrożenia.",
    },
    "notifications.honor.appId": {
      label: "ID aplikacji Honor",
      description: "ID aplikacji w portalu dla deweloperów Honor.",
    },
    "notifications.honor.clientId": {
      label: "ID klienta Honor",
      description: "ID klienta usługi push aplikacji w portalu dla deweloperów Honor.",
    },
    "notifications.honor.clientSecret": {
      label: "Klucz tajny klienta Honor",
      description: "Klucz tajny klienta usługi push aplikacji w portalu dla deweloperów Honor.",
    },
    "notifications.honor.endpoint": {
      label: "Adres powiadomień push Honor",
      description: "Adres usługi powiadomień push Honor. Zmień tylko w przypadku korzystania z własnego przekaźnika tego wdrożenia.",
    },
    "notifications.honor.tokenEndpoint": {
      label: "Adres tokenów Honor",
      description: "Adres punktu końcowego tokenów Honor. Zmień tylko w przypadku korzystania z własnego przekaźnika tego wdrożenia.",
    },
    "notifications.huawei.appId": {
      label: "ID aplikacji Huawei",
      description: "ID aplikacji w AppGallery Connect, będący również ID klienta OAuth.",
    },
    "notifications.huawei.appSecret": {
      label: "Klucz tajny aplikacji Huawei",
      description: "Klucz tajny aplikacji w AppGallery Connect.",
    },
    "notifications.huawei.endpoint": {
      label: "Adres powiadomień push Huawei",
      description: "Adres usługi Huawei Push Kit. Zmień tylko w przypadku korzystania z własnego przekaźnika tego wdrożenia.",
    },
    "notifications.huawei.tokenEndpoint": {
      label: "Adres tokenów Huawei",
      description: "Adres punktu końcowego tokenów Huawei. Zmień tylko w przypadku korzystania z własnego przekaźnika tego wdrożenia.",
    },
    "notifications.oppo.appKey": {
      label: "Klucz aplikacji OPPO",
      description: "AppKey aplikacji na otwartej platformie OPPO.",
    },
    "notifications.oppo.endpoint": {
      label: "Adres powiadomień push OPPO",
      description: "Adres usługi powiadomień push OPPO. Zmień tylko w przypadku korzystania z własnego przekaźnika tego wdrożenia.",
    },
    "notifications.oppo.masterSecret": {
      label: "Główny klucz tajny OPPO",
      description: "MasterSecret aplikacji na otwartej platformie OPPO.",
    },
    "notifications.push.enabled": {
      label: "Powiadomienia push",
      description: "Wysyłaj powiadomienia na telefony. Po wyłączeniu nadal będą widoczne na stronie.",
    },
    "notifications.push.ttlSeconds": {
      label: "Czas ważności powiadomienia push",
      description: "Ile sekund przechowywać powiadomienie, gdy telefon jest niedostępny. W Firebase Cloud Messaging domyślny i maksymalny czas to cztery tygodnie.",
    },
    "notifications.mention.delaySeconds": {
      label: "Opóźnienie powiadomienia o wzmiance w sekundach",
      description: "Sekundy do wysłania powiadomienia. Cofnięcie lub usunięcie wzmianki w tym czasie anuluje powiadomienie. 0 oznacza natychmiast. Domyślnie 5, maksymalnie 30 jak przy cofnięciu wysyłki w Gmail (5, 10, 20 lub 30 s, blog.google, “How to undo send in Gmail for up to 30 seconds”, support.google.com/mail/answer/2645922).",
    },
    "notifications.retentionDays": {
      label: "Dni przechowywania powiadomień",
      description: "Liczba dni na liście użytkownika. Microsoft Teams przechowuje kanał aktywności przez 30 dni. Google nie podaje okresu dla list powiadomień.",
    },
    "notifications.vivo.appId": {
      label: "ID aplikacji vivo",
      description: "AppID aplikacji na otwartej platformie vivo.",
    },
    "notifications.vivo.appKey": {
      label: "Klucz aplikacji vivo",
      description: "AppKey aplikacji na otwartej platformie vivo.",
    },
    "notifications.vivo.appSecret": {
      label: "Klucz tajny aplikacji vivo",
      description: "AppSecret aplikacji na otwartej platformie vivo.",
    },
    "notifications.vivo.endpoint": {
      label: "Adres powiadomień push vivo",
      description: "Adres usługi powiadomień push vivo. Zmień tylko w przypadku korzystania z własnego przekaźnika tego wdrożenia.",
    },
    "notifications.xiaomi.appSecret": {
      label: "Klucz tajny aplikacji Xiaomi",
      description: "AppSecret aplikacji z portalu dla deweloperów Xiaomi do autoryzacji Mi Push.",
    },
    "notifications.xiaomi.endpoint": {
      label: "Adres powiadomień push Xiaomi",
      description: "Adres usługi Xiaomi Mi Push. Zmień tylko w przypadku korzystania z własnego przekaźnika tego wdrożenia.",
    },
    "outbound.from.address": {
      label: "Adres nadawcy",
      description: "Puste pole oznacza no-reply w domenie głównej, czyli pierwszej zweryfikowanej przez organizację. Użyj zweryfikowanej domeny z podanymi tu rekordami DNS.",
    },
    "outbound.from.name": {
      label: "Nazwa nadawcy",
      description: "Nazwa wyświetlana w programach pocztowych. Puste pole oznacza nazwę organizacji.",
    },
    "outbound.route": {
      label: "Sposób wysyłania poczty obszaru roboczego",
      description: "Automatyczne wysyłanie zaproszeń, powiadomień i ogłoszeń. off wyłącza wysyłkę, server używa serwera organizacji obsługiwanego przez aplikację Poczta, a smtp zewnętrznego przekaźnika SMTP ustawionego poniżej.",
      options: { "off": "Nie wysyłaj", "server": "Własny serwer poczty organizacji", "smtp": "Przekaźnik SMTP" },
    },
    "outbound.smtp.host": {
      label: "Host przekaźnika SMTP",
      description: "Przekaźnik SMTP odbierający pocztę, np. smtp-relay.gmail.com dla Google Workspace lub smtp.office365.com dla Microsoft 365.",
    },
    "outbound.smtp.password": {
      label: "Hasło przekaźnika SMTP",
      description: "Hasło konta lub aplikacji. Jest zaszyfrowane na serwerze i nigdy nie trafia na stronę ani do dziennika.",
    },
    "outbound.smtp.port": {
      label: "Port przekaźnika SMTP",
      description: "587 do wysyłania przez STARTTLS, 465 dla TLS od początku połączenia (RFC 8314).",
    },
    "outbound.smtp.security": {
      label: "Zabezpieczenia przekaźnika SMTP",
      description: "starttls szyfruje po nawiązaniu połączenia (port 587), tls od początku (port 465). none przesyła hasło jawnie, więc jest dozwolone tylko dla przekaźnika na tym samym komputerze.",
      options: { "none": "Brak", "starttls": "STARTTLS", "tls": "TLS" },
    },
    "outbound.smtp.user": {
      label: "Nazwa użytkownika przekaźnika SMTP",
      description: "Konto do logowania na przekaźniku, zwykle adres e-mail. Zostaw puste, by pominąć logowanie, jeśli poczta jest przyjmowana według adresu serwera.",
    },
    "notifications.mail.enabled": {
      label: "Powiadomienia e-mail",
      description: "Wysyłaj e-mailem powiadomienia aplikacji, np. zaproszenia. Po wyłączeniu pozostaną na liście i w telefonie. Google Calendar także wysyła zaproszenia e-mailem.",
    },
    "notifications.oemCalls.enabled": {
      label: "Dedykowana brama połączeń producentów urządzeń Android",
      description: "Przekazuj połączenia przychodzące i anulowania na urządzeniach Huawei, Honor, Xiaomi, OPPO i vivo do bramy wdrożenia dla zatwierdzonych kanałów natywnych.",
    },
    "notifications.oemCalls.endpoint": {
      label: "URL bramy połączeń producenta",
      description: "Adres HTTPS adaptera połączeń natywnych. Dla każdego zaproszenia otrzymuje token urządzenia, dane dzwoniącego i termin ważności.",
    },
    "notifications.oemCalls.token": {
      label: "Token Bearer bramy połączeń producenta",
      description: "Dane uwierzytelniające tej organizacji w bramie.",
    },
  },
  "sk-SK": {
    "notifications.apns.endpoint": {
      label: "Adresa APNs",
      description: "Adresa služby push oznámení Apple. Zmeňte len pri prístupe cez vlastný prenosový server tohto nasadenia.",
    },
    "notifications.apns.key": {
      label: "Kľúč APNs",
      description: "Obsah súboru kľúča .p8 s povolením push oznámení VoIP pre hovory.",
    },
    "notifications.apns.keyId": {
      label: "ID kľúča APNs",
      description: "10-znakové ID kľúča Apple Push Notifications (.p8) vytvoreného tímom aplikácie iOS.",
    },
    "notifications.apns.sandboxEndpoint": {
      label: "Adresa testovacieho prostredia APNs",
      description: "Adresa služby push Apple pre vývojové verzie. Zmeňte len pri prístupe cez vlastný prenosový server tohto nasadenia.",
    },
    "notifications.apns.teamId": {
      label: "ID tímu Apple",
      description: "ID vývojárskeho tímu Apple, ktorému patrí aplikácia iOS.",
    },
    "notifications.attention.cardsEnabled": {
      label: "Karty upozornení",
      description: "Zobrazovať príslušné položky ako karty vpravo dolu. Vypnutím sa skryjú celej organizácii, zoznam a počet pod zvončekom aj oznámenia v telefóne zostanú. Každý si môže skryť konkrétne typy.",
    },
    "notifications.attention.cardCollapseSeconds": {
      label: "Automatické zbalenie kariet upozornení (sekundy)",
      description: "Sekundy, po ktorých sa nedotknutá karta P1 alebo P2 vpravo dolu vráti pod zvonček ako neprečítaná. P0 sa automaticky nezbalí. Predvolene 30 podľa Material/WCAG pre neblokujúce upozornenia.",
    },
    "notifications.attention.kindOverrides": {
      label: "Priorita a eskalácia podľa typu upozornenia",
      description: "Organizácia môže upraviť predvolenú prioritu a čas eskalácie P0 podľa typu vo formáte `<kind>:<level>[:<escalationMinutes>]`, napríklad `approvals.request.pending:P1:15`.",
    },
    "notifications.attention.p0DailyCap": {
      label: "Denný limit kontextových upozornení P0",
      description: "Najviac okamžitých okien P0 na osobu a deň. Ďalšie položky zostanú pod zvončekom bez okna a správca dostane výzvu upraviť limit. Predvolene 5 podľa odporúčania PagerDuty proti únave z upozornení.",
    },
    "notifications.attention.p0EscalationMinutes": {
      label: "Interval eskalácie P0 (minúty)",
      description: "Pracovné minúty do opakovania nevyriešeného P0 na telefóne a rovnaký čas do odovzdania zástupcovi v kalendári alebo ďalšej zodpovednej osobe. Predvolene 30 podľa ITIL a PagerDuty.",
    },
    "notifications.fcm.endpoint": {
      label: "Adresa FCM",
      description: "Adresa služby Firebase Cloud Messaging. Zmeňte len pri prístupe cez vlastný prenosový server tohto nasadenia.",
    },
    "notifications.fcm.serviceAccount": {
      label: "Účet služby FCM",
      description: "Súbor kľúča JSON účtu služby v projekte Firebase aplikácie Android s právom odosielať správy.",
    },
    "notifications.fcm.tokenEndpoint": {
      label: "Adresa tokenov Google",
      description: "Adresa koncového bodu tokenov Google. Zmeňte len pri prístupe cez vlastný prenosový server tohto nasadenia.",
    },
    "notifications.honor.appId": {
      label: "ID aplikácie Honor",
      description: "ID aplikácie na webe pre vývojárov Honor.",
    },
    "notifications.honor.clientId": {
      label: "ID klienta Honor",
      description: "ID klienta služby push aplikácie na webe pre vývojárov Honor.",
    },
    "notifications.honor.clientSecret": {
      label: "Tajný kód klienta Honor",
      description: "Tajný kód klienta služby push aplikácie na webe pre vývojárov Honor.",
    },
    "notifications.honor.endpoint": {
      label: "Adresa push oznámení Honor",
      description: "Adresa služby push oznámení Honor. Zmeňte len pri prístupe cez vlastný prenosový server tohto nasadenia.",
    },
    "notifications.honor.tokenEndpoint": {
      label: "Adresa tokenov Honor",
      description: "Adresa koncového bodu tokenov Honor. Zmeňte len pri prístupe cez vlastný prenosový server tohto nasadenia.",
    },
    "notifications.huawei.appId": {
      label: "ID aplikácie Huawei",
      description: "ID aplikácie v AppGallery Connect, ktoré je aj ID klienta OAuth.",
    },
    "notifications.huawei.appSecret": {
      label: "Tajný kód aplikácie Huawei",
      description: "Tajný kód aplikácie v AppGallery Connect.",
    },
    "notifications.huawei.endpoint": {
      label: "Adresa push oznámení Huawei",
      description: "Adresa služby Huawei Push Kit. Zmeňte len pri prístupe cez vlastný prenosový server tohto nasadenia.",
    },
    "notifications.huawei.tokenEndpoint": {
      label: "Adresa tokenov Huawei",
      description: "Adresa koncového bodu tokenov Huawei. Zmeňte len pri prístupe cez vlastný prenosový server tohto nasadenia.",
    },
    "notifications.oppo.appKey": {
      label: "Kľúč aplikácie OPPO",
      description: "AppKey aplikácie na otvorenej platforme OPPO.",
    },
    "notifications.oppo.endpoint": {
      label: "Adresa push oznámení OPPO",
      description: "Adresa služby push oznámení OPPO. Zmeňte len pri prístupe cez vlastný prenosový server tohto nasadenia.",
    },
    "notifications.oppo.masterSecret": {
      label: "Hlavný tajný kód OPPO",
      description: "MasterSecret aplikácie na otvorenej platforme OPPO.",
    },
    "notifications.push.enabled": {
      label: "Push oznámenia",
      description: "Odosielať oznámenia do telefónov. Po vypnutí zostanú viditeľné na stránke.",
    },
    "notifications.push.ttlSeconds": {
      label: "Platnosť push oznámenia",
      description: "Počet sekúnd uchovávania oznámenia pri nedostupnom telefóne. Firebase Cloud Messaging používa ako predvolenú aj maximálnu dobu štyri týždne.",
    },
    "notifications.mention.delaySeconds": {
      label: "Oneskorenie oznámenia o zmienke v sekundách",
      description: "Sekundy do oznámenia zmienky. Vrátením alebo odstránením zmienky dovtedy oznámenie zrušíte. 0 oznámi ihneď. Predvolene 5, najviac 30 podľa zrušenia odoslania v Gmail (5, 10, 20 alebo 30 s, blog.google, “How to undo send in Gmail for up to 30 seconds”, support.google.com/mail/answer/2645922).",
    },
    "notifications.retentionDays": {
      label: "Počet dní uchovávania oznámení",
      description: "Počet dní v osobnom zozname. Microsoft Teams uchováva prehľad aktivít 30 dní. Google dobu pre zoznamy oznámení neuvádza.",
    },
    "notifications.vivo.appId": {
      label: "ID aplikácie vivo",
      description: "AppID aplikácie na otvorenej platforme vivo.",
    },
    "notifications.vivo.appKey": {
      label: "Kľúč aplikácie vivo",
      description: "AppKey aplikácie na otvorenej platforme vivo.",
    },
    "notifications.vivo.appSecret": {
      label: "Tajný kód aplikácie vivo",
      description: "AppSecret aplikácie na otvorenej platforme vivo.",
    },
    "notifications.vivo.endpoint": {
      label: "Adresa push oznámení vivo",
      description: "Adresa služby push oznámení vivo. Zmeňte len pri prístupe cez vlastný prenosový server tohto nasadenia.",
    },
    "notifications.xiaomi.appSecret": {
      label: "Tajný kód aplikácie Xiaomi",
      description: "AppSecret aplikácie na webe pre vývojárov Xiaomi na autorizáciu Mi Push.",
    },
    "notifications.xiaomi.endpoint": {
      label: "Adresa push oznámení Xiaomi",
      description: "Adresa služby Xiaomi Mi Push. Zmeňte len pri prístupe cez vlastný prenosový server tohto nasadenia.",
    },
    "outbound.from.address": {
      label: "Adresa odosielateľa",
      description: "Prázdna hodnota znamená no-reply v hlavnej doméne, ktorú organizácia overila ako prvú. Použite overenú doménu s uvedenými záznamami DNS.",
    },
    "outbound.from.name": {
      label: "Meno odosielateľa",
      description: "Meno v poštových programoch. Prázdne pole znamená názov organizácie.",
    },
    "outbound.route": {
      label: "Odosielanie pošty pracovného priestoru",
      description: "Automatické odosielanie pozvánok, upozornení a oznamov. off vypne odosielanie, server použije server organizácie spravovaný aplikáciou Pošta a smtp externý prenosový server SMTP nastavený nižšie.",
      options: { "off": "Neodosielať", "server": "Vlastný poštový server organizácie", "smtp": "Prenosový server SMTP" },
    },
    "outbound.smtp.host": {
      label: "Hostiteľ prenosového servera SMTP",
      description: "Server SMTP na odovzdanie pošty, napríklad smtp-relay.gmail.com pre Google Workspace alebo smtp.office365.com pre Microsoft 365.",
    },
    "outbound.smtp.password": {
      label: "Heslo prenosového servera SMTP",
      description: "Heslo účtu alebo aplikácie. Na serveri je zašifrované a nikdy sa nedostane na stránku ani do denníka.",
    },
    "outbound.smtp.port": {
      label: "Port prenosového servera SMTP",
      description: "587 na odosielanie cez STARTTLS, 465 pre TLS od začiatku pripojenia (RFC 8314).",
    },
    "outbound.smtp.security": {
      label: "Zabezpečenie prenosového servera SMTP",
      description: "starttls šifruje po pripojení (port 587), tls od začiatku (port 465). none prenáša heslo nezašifrované, preto je povolené len pre prenosový server na rovnakom počítači.",
      options: { "none": "Žiadne", "starttls": "STARTTLS", "tls": "TLS" },
    },
    "outbound.smtp.user": {
      label: "Používateľské meno prenosového servera SMTP",
      description: "Účet na prihlásenie k prenosovému serveru, zvyčajne e-mailová adresa. Ak prijíma poštu podľa adresy servera, nechajte prázdne a prihlásenie sa vynechá.",
    },
    "notifications.mail.enabled": {
      label: "E-mailové oznámenia",
      description: "Odosielať oznámenia aplikácií, napríklad pozvánky, e-mailom. Po vypnutí zostanú v zozname a na telefóne. Aj Google Calendar posiela pozvánky e-mailom.",
    },
    "notifications.oemCalls.enabled": {
      label: "Vyhradená brána hovorov pre výrobcov zariadení Android",
      description: "Smerovať prichádzajúce hovory a ich zrušenia na zariadeniach Huawei, Honor, Xiaomi, OPPO a vivo na bránu nasadenia pre schválené natívne kanály.",
    },
    "notifications.oemCalls.endpoint": {
      label: "URL brány hovorov výrobcu",
      description: "Adresa HTTPS adaptéra natívnych hovorov. Pre každú pozvánku dostane token zariadenia, volajúceho a čas vypršania.",
    },
    "notifications.oemCalls.token": {
      label: "Token Bearer brány hovorov výrobcu",
      description: "Poverenie organizácie pre túto bránu.",
    },
  },
  "id-ID": {
    "notifications.apns.endpoint": {
      label: "Alamat APNs",
      description: "Alamat layanan push Apple. Ubah hanya untuk akses melalui relai milik penerapan ini.",
    },
    "notifications.apns.key": {
      label: "Kunci APNs",
      description: "Isi file kunci .p8 dengan izin push VoIP untuk panggilan.",
    },
    "notifications.apns.keyId": {
      label: "ID kunci APNs",
      description: "ID 10 karakter kunci Apple Push Notifications (.p8) buatan tim aplikasi iOS.",
    },
    "notifications.apns.sandboxEndpoint": {
      label: "Alamat sandbox APNs",
      description: "Alamat layanan push Apple untuk build pengembangan. Ubah hanya untuk akses melalui relai milik penerapan ini.",
    },
    "notifications.apns.teamId": {
      label: "ID tim Apple",
      description: "ID tim pengembang Apple pemilik aplikasi iOS.",
    },
    "notifications.attention.cardsEnabled": {
      label: "Kartu perhatian",
      description: "Tampilkan hal terkait di kartu kanan bawah. Jika nonaktif, kartu hilang untuk seluruh organisasi, tetapi daftar dan jumlah di lonceng serta notifikasi ponsel tetap ada. Setiap orang dapat menyembunyikan jenis tertentu di setelan pribadi.",
    },
    "notifications.attention.cardCollapseSeconds": {
      label: "Ciutkan kartu perhatian otomatis (detik)",
      description: "Detik sebelum kartu P1 atau P2 yang tidak disentuh di kanan bawah kembali ke lonceng tanpa ditandai dibaca. P0 tidak pernah otomatis diciutkan. Default 30 menurut Material/WCAG untuk notifikasi yang tidak memblokir.",
    },
    "notifications.attention.kindOverrides": {
      label: "Penyesuaian prioritas dan eskalasi per jenis notifikasi",
      description: "Organisasi dapat menyesuaikan prioritas default dan waktu eskalasi P0 per jenis dengan `<kind>:<level>[:<escalationMinutes>]`, misalnya `approvals.request.pending:P1:15`.",
    },
    "notifications.attention.p0DailyCap": {
      label: "Batas pop-up P0 harian",
      description: "Maksimum pop-up P0 langsung per orang per hari. Selebihnya tetap di lonceng tanpa pop-up dan admin diberi peringatan untuk menyesuaikan batas. Default 5 mengikuti panduan PagerDuty untuk mengurangi kelelahan akibat peringatan.",
    },
    "notifications.attention.p0EscalationMinutes": {
      label: "Interval eskalasi P0 (menit)",
      description: "Menit kerja sebelum P0 yang belum ditangani dikirim ulang ke ponsel. Setelah durasi yang sama, P0 diteruskan ke delegasi kalender atau penanggung jawab berikutnya. Default 30 menurut ITIL dan PagerDuty.",
    },
    "notifications.fcm.endpoint": {
      label: "Alamat FCM",
      description: "Alamat layanan Firebase Cloud Messaging. Ubah hanya untuk akses melalui relai milik penerapan ini.",
    },
    "notifications.fcm.serviceAccount": {
      label: "Akun layanan FCM",
      description: "File kunci JSON akun layanan proyek Firebase aplikasi Android yang diizinkan mengirim pesan.",
    },
    "notifications.fcm.tokenEndpoint": {
      label: "Alamat token Google",
      description: "Alamat endpoint token Google. Ubah hanya untuk akses melalui relai milik penerapan ini.",
    },
    "notifications.honor.appId": {
      label: "ID aplikasi Honor",
      description: "ID aplikasi di situs pengembang Honor.",
    },
    "notifications.honor.clientId": {
      label: "ID klien Honor",
      description: "ID klien layanan push aplikasi di situs pengembang Honor.",
    },
    "notifications.honor.clientSecret": {
      label: "Rahasia klien Honor",
      description: "Rahasia klien layanan push aplikasi di situs pengembang Honor.",
    },
    "notifications.honor.endpoint": {
      label: "Alamat push Honor",
      description: "Alamat layanan push Honor. Ubah hanya untuk akses melalui relai milik penerapan ini.",
    },
    "notifications.honor.tokenEndpoint": {
      label: "Alamat token Honor",
      description: "Alamat endpoint token Honor. Ubah hanya untuk akses melalui relai milik penerapan ini.",
    },
    "notifications.huawei.appId": {
      label: "ID aplikasi Huawei",
      description: "ID aplikasi di AppGallery Connect, sekaligus ID klien OAuth.",
    },
    "notifications.huawei.appSecret": {
      label: "Rahasia aplikasi Huawei",
      description: "Rahasia aplikasi di AppGallery Connect.",
    },
    "notifications.huawei.endpoint": {
      label: "Alamat push Huawei",
      description: "Alamat layanan Huawei Push Kit. Ubah hanya untuk akses melalui relai milik penerapan ini.",
    },
    "notifications.huawei.tokenEndpoint": {
      label: "Alamat token Huawei",
      description: "Alamat endpoint token Huawei. Ubah hanya untuk akses melalui relai milik penerapan ini.",
    },
    "notifications.oppo.appKey": {
      label: "Kunci aplikasi OPPO",
      description: "AppKey aplikasi di platform terbuka OPPO.",
    },
    "notifications.oppo.endpoint": {
      label: "Alamat push OPPO",
      description: "Alamat layanan push OPPO. Ubah hanya untuk akses melalui relai milik penerapan ini.",
    },
    "notifications.oppo.masterSecret": {
      label: "Rahasia utama OPPO",
      description: "MasterSecret aplikasi di platform terbuka OPPO.",
    },
    "notifications.push.enabled": {
      label: "Notifikasi push",
      description: "Kirim notifikasi ke ponsel. Jika nonaktif, notifikasi tetap tampil di halaman.",
    },
    "notifications.push.ttlSeconds": {
      label: "Masa berlaku notifikasi push",
      description: "Lama penyimpanan notifikasi dalam detik jika ponsel tidak terjangkau. Nilai default dan maksimum Firebase Cloud Messaging adalah empat minggu.",
    },
    "notifications.mention.delaySeconds": {
      label: "Jeda notifikasi sebutan (detik)",
      description: "Detik sebelum sebutan diberitahukan. Mengurungkan atau menghapus sebutan sebelumnya membatalkan notifikasi. 0 langsung memberi tahu. Default 5 dan maksimum 30 mengikuti Urungkan Kirim Gmail (5, 10, 20, atau 30 detik, blog.google, “How to undo send in Gmail for up to 30 seconds”, support.google.com/mail/answer/2645922).",
    },
    "notifications.retentionDays": {
      label: "Hari penyimpanan notifikasi",
      description: "Jumlah hari notifikasi tersimpan di daftar pribadi. Microsoft Teams menyimpan umpan aktivitas 30 hari. Google tidak memublikasikan durasi untuk daftar notifikasi.",
    },
    "notifications.vivo.appId": {
      label: "ID aplikasi vivo",
      description: "AppID aplikasi di platform terbuka vivo.",
    },
    "notifications.vivo.appKey": {
      label: "Kunci aplikasi vivo",
      description: "AppKey aplikasi di platform terbuka vivo.",
    },
    "notifications.vivo.appSecret": {
      label: "Rahasia aplikasi vivo",
      description: "AppSecret aplikasi di platform terbuka vivo.",
    },
    "notifications.vivo.endpoint": {
      label: "Alamat push vivo",
      description: "Alamat layanan push vivo. Ubah hanya untuk akses melalui relai milik penerapan ini.",
    },
    "notifications.xiaomi.appSecret": {
      label: "Rahasia aplikasi Xiaomi",
      description: "AppSecret aplikasi di situs pengembang Xiaomi untuk otorisasi Mi Push.",
    },
    "notifications.xiaomi.endpoint": {
      label: "Alamat push Xiaomi",
      description: "Alamat layanan Xiaomi Mi Push. Ubah hanya untuk akses melalui relai milik penerapan ini.",
    },
    "outbound.from.address": {
      label: "Alamat pengirim",
      description: "Jika kosong, digunakan no-reply di domain utama yang pertama diverifikasi organisasi. Gunakan domain terverifikasi dengan data DNS yang tercantum di sini.",
    },
    "outbound.from.name": {
      label: "Nama pengirim",
      description: "Nama yang tampil di aplikasi email. Jika kosong, nama organisasi digunakan.",
    },
    "outbound.route": {
      label: "Cara ruang kerja mengirim email",
      description: "Pengiriman otomatis undangan, notifikasi, dan pengumuman. off tidak mengirim, server memakai server organisasi yang dijalankan aplikasi Email, dan smtp memakai relai SMTP eksternal di bawah.",
      options: { "off": "Jangan kirim", "server": "Server email milik organisasi", "smtp": "Relai SMTP" },
    },
    "outbound.smtp.host": {
      label: "Host relai SMTP",
      description: "Relai SMTP yang menerima email dari ruang kerja, misalnya smtp-relay.gmail.com untuk Google Workspace atau smtp.office365.com untuk Microsoft 365.",
    },
    "outbound.smtp.password": {
      label: "Sandi relai SMTP",
      description: "Sandi akun atau sandi aplikasi. Disimpan terenkripsi di server dan tidak pernah masuk ke halaman atau log.",
    },
    "outbound.smtp.port": {
      label: "Port relai SMTP",
      description: "587 untuk pengiriman dengan STARTTLS, 465 untuk TLS sejak awal (RFC 8314).",
    },
    "outbound.smtp.security": {
      label: "Keamanan relai SMTP",
      description: "starttls mengenkripsi setelah terhubung (port 587), tls sejak awal (port 465). none mengirim sandi tanpa enkripsi sehingga hanya diizinkan untuk relai pada mesin yang sama.",
      options: { "none": "Tidak ada", "starttls": "STARTTLS", "tls": "TLS" },
    },
    "outbound.smtp.user": {
      label: "Nama pengguna relai SMTP",
      description: "Akun untuk login ke relai, biasanya alamat email. Kosongkan untuk melewati login jika relai menerima email berdasarkan alamat server.",
    },
    "notifications.mail.enabled": {
      label: "Notifikasi email",
      description: "Kirim notifikasi aplikasi seperti undangan kalender lewat email. Jika nonaktif, tetap tampil di daftar dan ponsel. Google Calendar juga mengirim undangan lewat email.",
    },
    "notifications.oemCalls.enabled": {
      label: "Gateway panggilan khusus produsen Android",
      description: "Arahkan panggilan masuk dan pembatalannya di Huawei, Honor, Xiaomi, OPPO, dan vivo ke gateway penerapan untuk saluran panggilan bawaan yang disetujui.",
    },
    "notifications.oemCalls.endpoint": {
      label: "URL gateway panggilan produsen",
      description: "Alamat HTTPS adaptor panggilan bawaan. Adaptor menerima token perangkat, penelepon, dan waktu kedaluwarsa setiap undangan.",
    },
    "notifications.oemCalls.token": {
      label: "Token Bearer gateway panggilan produsen",
      description: "Kredensial gateway untuk organisasi ini.",
    },
  },
  "vi-VN": {
    "notifications.apns.endpoint": {
      label: "Địa chỉ APNs",
      description: "Địa chỉ dịch vụ thông báo đẩy Apple. Chỉ thay đổi khi truy cập qua máy chuyển tiếp riêng của bản triển khai này.",
    },
    "notifications.apns.key": {
      label: "Khóa APNs",
      description: "Nội dung tệp khóa .p8 cho phép thông báo đẩy VoIP cho cuộc gọi.",
    },
    "notifications.apns.keyId": {
      label: "ID khóa APNs",
      description: "ID 10 ký tự của khóa Apple Push Notifications (.p8) do nhóm ứng dụng iOS tạo.",
    },
    "notifications.apns.sandboxEndpoint": {
      label: "Địa chỉ thử nghiệm APNs",
      description: "Địa chỉ dịch vụ thông báo đẩy Apple cho bản dựng phát triển. Chỉ thay đổi khi truy cập qua máy chuyển tiếp riêng của bản triển khai này.",
    },
    "notifications.apns.teamId": {
      label: "ID nhóm Apple",
      description: "ID nhóm nhà phát triển Apple sở hữu ứng dụng iOS.",
    },
    "notifications.attention.cardsEnabled": {
      label: "Thẻ chú ý",
      description: "Hiện mục liên quan trên thẻ ở góc dưới bên phải. Tắt sẽ ẩn thẻ cho cả tổ chức nhưng vẫn giữ danh sách, số đếm ở chuông và thông báo điện thoại. Mỗi người có thể ẩn từng loại trong cài đặt riêng.",
    },
    "notifications.attention.cardCollapseSeconds": {
      label: "Tự thu gọn thẻ chú ý (giây)",
      description: "Số giây trước khi thẻ P1 hoặc P2 chưa chạm ở góc dưới phải trở về chuông mà không đánh dấu đã đọc. P0 không tự thu gọn. Mặc định 30 theo Material/WCAG về thông báo không chặn.",
    },
    "notifications.attention.kindOverrides": {
      label: "Tùy chỉnh ưu tiên và chuyển cấp theo loại thông báo",
      description: "Tổ chức có thể chỉnh mức ưu tiên mặc định và thời gian chuyển cấp P0 theo loại bằng `<kind>:<level>[:<escalationMinutes>]`, ví dụ `approvals.request.pending:P1:15`.",
    },
    "notifications.attention.p0DailyCap": {
      label: "Giới hạn cửa sổ bật lên P0 mỗi ngày",
      description: "Số cửa sổ P0 hiện ngay tối đa mỗi người mỗi ngày. Mục vượt mức chỉ nằm trong chuông và quản trị viên được nhắc điều chỉnh. Mặc định 5 theo hướng dẫn của PagerDuty về giảm quá tải cảnh báo.",
    },
    "notifications.attention.p0EscalationMinutes": {
      label: "Khoảng thời gian chuyển cấp P0 (phút)",
      description: "Số phút làm việc trước khi gửi lại P0 chưa xử lý tới điện thoại. Sau cùng khoảng thời gian, chuyển cho người được ủy quyền lịch hoặc người phụ trách kế tiếp. Mặc định 30 theo ITIL và PagerDuty.",
    },
    "notifications.fcm.endpoint": {
      label: "Địa chỉ FCM",
      description: "Địa chỉ dịch vụ Firebase Cloud Messaging. Chỉ thay đổi khi truy cập qua máy chuyển tiếp riêng của bản triển khai này.",
    },
    "notifications.fcm.serviceAccount": {
      label: "Tài khoản dịch vụ FCM",
      description: "Tệp khóa JSON của tài khoản dịch vụ có quyền gửi tin nhắn trong dự án Firebase của ứng dụng Android.",
    },
    "notifications.fcm.tokenEndpoint": {
      label: "Địa chỉ mã thông báo Google",
      description: "Địa chỉ điểm cuối cấp mã thông báo Google. Chỉ thay đổi khi truy cập qua máy chuyển tiếp riêng của bản triển khai này.",
    },
    "notifications.honor.appId": {
      label: "ID ứng dụng Honor",
      description: "ID ứng dụng trên trang dành cho nhà phát triển Honor.",
    },
    "notifications.honor.clientId": {
      label: "ID ứng dụng khách Honor",
      description: "ID ứng dụng khách của dịch vụ thông báo đẩy trên trang dành cho nhà phát triển Honor.",
    },
    "notifications.honor.clientSecret": {
      label: "Mã bí mật ứng dụng khách Honor",
      description: "Mã bí mật ứng dụng khách của dịch vụ thông báo đẩy trên trang dành cho nhà phát triển Honor.",
    },
    "notifications.honor.endpoint": {
      label: "Địa chỉ thông báo đẩy Honor",
      description: "Địa chỉ dịch vụ thông báo đẩy Honor. Chỉ thay đổi khi truy cập qua máy chuyển tiếp riêng của bản triển khai này.",
    },
    "notifications.honor.tokenEndpoint": {
      label: "Địa chỉ mã thông báo Honor",
      description: "Địa chỉ điểm cuối cấp mã thông báo Honor. Chỉ thay đổi khi truy cập qua máy chuyển tiếp riêng của bản triển khai này.",
    },
    "notifications.huawei.appId": {
      label: "ID ứng dụng Huawei",
      description: "ID ứng dụng trong AppGallery Connect, cũng là ID ứng dụng khách OAuth.",
    },
    "notifications.huawei.appSecret": {
      label: "Mã bí mật ứng dụng Huawei",
      description: "Mã bí mật của ứng dụng trong AppGallery Connect.",
    },
    "notifications.huawei.endpoint": {
      label: "Địa chỉ thông báo đẩy Huawei",
      description: "Địa chỉ dịch vụ Huawei Push Kit. Chỉ thay đổi khi truy cập qua máy chuyển tiếp riêng của bản triển khai này.",
    },
    "notifications.huawei.tokenEndpoint": {
      label: "Địa chỉ mã thông báo Huawei",
      description: "Địa chỉ điểm cuối cấp mã thông báo Huawei. Chỉ thay đổi khi truy cập qua máy chuyển tiếp riêng của bản triển khai này.",
    },
    "notifications.oppo.appKey": {
      label: "Khóa ứng dụng OPPO",
      description: "AppKey của ứng dụng trên nền tảng mở OPPO.",
    },
    "notifications.oppo.endpoint": {
      label: "Địa chỉ thông báo đẩy OPPO",
      description: "Địa chỉ dịch vụ thông báo đẩy OPPO. Chỉ thay đổi khi truy cập qua máy chuyển tiếp riêng của bản triển khai này.",
    },
    "notifications.oppo.masterSecret": {
      label: "Mã bí mật chính OPPO",
      description: "MasterSecret của ứng dụng trên nền tảng mở OPPO.",
    },
    "notifications.push.enabled": {
      label: "Thông báo đẩy",
      description: "Gửi thông báo đến điện thoại. Khi tắt, thông báo vẫn hiện trên trang.",
    },
    "notifications.push.ttlSeconds": {
      label: "Thời hạn thông báo đẩy",
      description: "Số giây giữ thông báo khi không kết nối được điện thoại. Giá trị mặc định và tối đa của Firebase Cloud Messaging là bốn tuần.",
    },
    "notifications.mention.delaySeconds": {
      label: "Độ trễ thông báo lượt nhắc (giây)",
      description: "Số giây chờ trước khi báo lượt nhắc. Hoàn tác hoặc xóa lượt nhắc trong thời gian này sẽ hủy thông báo. 0 báo ngay. Mặc định 5, tối đa 30 theo thời gian hoàn tác gửi của Gmail (5, 10, 20 hoặc 30 giây, blog.google, “How to undo send in Gmail for up to 30 seconds”, support.google.com/mail/answer/2645922).",
    },
    "notifications.retentionDays": {
      label: "Số ngày lưu thông báo",
      description: "Số ngày lưu trong danh sách cá nhân. Microsoft Teams giữ nguồn cấp hoạt động 30 ngày. Google không công bố thời hạn cho danh sách thông báo.",
    },
    "notifications.vivo.appId": {
      label: "ID ứng dụng vivo",
      description: "AppID của ứng dụng trên nền tảng mở vivo.",
    },
    "notifications.vivo.appKey": {
      label: "Khóa ứng dụng vivo",
      description: "AppKey của ứng dụng trên nền tảng mở vivo.",
    },
    "notifications.vivo.appSecret": {
      label: "Mã bí mật ứng dụng vivo",
      description: "AppSecret của ứng dụng trên nền tảng mở vivo.",
    },
    "notifications.vivo.endpoint": {
      label: "Địa chỉ thông báo đẩy vivo",
      description: "Địa chỉ dịch vụ thông báo đẩy vivo. Chỉ thay đổi khi truy cập qua máy chuyển tiếp riêng của bản triển khai này.",
    },
    "notifications.xiaomi.appSecret": {
      label: "Mã bí mật ứng dụng Xiaomi",
      description: "AppSecret của ứng dụng trên trang dành cho nhà phát triển Xiaomi để cấp quyền cho Mi Push.",
    },
    "notifications.xiaomi.endpoint": {
      label: "Địa chỉ thông báo đẩy Xiaomi",
      description: "Địa chỉ dịch vụ Xiaomi Mi Push. Chỉ thay đổi khi truy cập qua máy chuyển tiếp riêng của bản triển khai này.",
    },
    "outbound.from.address": {
      label: "Địa chỉ người gửi",
      description: "Nếu để trống, dùng no-reply tại miền chính được tổ chức xác minh đầu tiên. Hãy dùng miền đã xác minh có các bản ghi DNS nêu ở đây.",
    },
    "outbound.from.name": {
      label: "Tên người gửi",
      description: "Tên hiện trong ứng dụng thư. Nếu để trống, dùng tên tổ chức.",
    },
    "outbound.route": {
      label: "Cách không gian làm việc gửi thư",
      description: "Cách tự động gửi lời mời, thông báo và bản tin. off tắt gửi thư, server dùng máy chủ tổ chức do ứng dụng Thư vận hành, smtp dùng máy chuyển tiếp SMTP bên ngoài đặt bên dưới.",
      options: { "off": "Không gửi", "server": "Máy chủ thư riêng của tổ chức", "smtp": "Máy chuyển tiếp SMTP" },
    },
    "outbound.smtp.host": {
      label: "Máy chủ chuyển tiếp SMTP",
      description: "Máy chuyển tiếp SMTP nhận thư từ không gian làm việc, như smtp-relay.gmail.com cho Google Workspace hoặc smtp.office365.com cho Microsoft 365.",
    },
    "outbound.smtp.password": {
      label: "Mật khẩu máy chuyển tiếp SMTP",
      description: "Mật khẩu tài khoản hoặc mật khẩu ứng dụng. Được mã hóa trên máy chủ và không bao giờ xuất hiện trên trang hay trong nhật ký.",
    },
    "outbound.smtp.port": {
      label: "Cổng máy chuyển tiếp SMTP",
      description: "587 để gửi qua STARTTLS, 465 nếu dùng TLS ngay từ đầu (RFC 8314).",
    },
    "outbound.smtp.security": {
      label: "Bảo mật máy chuyển tiếp SMTP",
      description: "starttls mã hóa sau khi kết nối (cổng 587), tls ngay từ đầu (cổng 465). none gửi mật khẩu dưới dạng văn bản thuần nên chỉ dùng được cho máy chuyển tiếp trên cùng máy chạy không gian làm việc.",
      options: { "none": "Không có", "starttls": "STARTTLS", "tls": "TLS" },
    },
    "outbound.smtp.user": {
      label: "Tên người dùng máy chuyển tiếp SMTP",
      description: "Tài khoản đăng nhập máy chuyển tiếp, thường là địa chỉ email. Để trống để bỏ qua đăng nhập nếu máy chuyển tiếp nhận thư dựa trên địa chỉ máy chủ.",
    },
    "notifications.mail.enabled": {
      label: "Thông báo qua email",
      description: "Gửi thông báo ứng dụng như lời mời lịch qua email. Khi tắt, thông báo vẫn có trong danh sách và trên điện thoại. Google Calendar cũng gửi lời mời qua email.",
    },
    "notifications.oemCalls.enabled": {
      label: "Cổng cuộc gọi riêng của nhà sản xuất Android",
      description: "Chuyển cuộc gọi đến và thông báo hủy trên Huawei, Honor, Xiaomi, OPPO và vivo tới cổng của bản triển khai cho các kênh gọi gốc đã duyệt.",
    },
    "notifications.oemCalls.endpoint": {
      label: "URL cổng cuộc gọi của nhà sản xuất",
      description: "Địa chỉ HTTPS của bộ điều hợp cuộc gọi gốc. Mỗi lời mời gửi tới đây mã thiết bị, người gọi và thời hạn.",
    },
    "notifications.oemCalls.token": {
      label: "Mã Bearer của cổng cuộc gọi nhà sản xuất",
      description: "Thông tin xác thực cổng cho tổ chức này.",
    },
  },
  "ar-SA": {
    "notifications.apns.endpoint": {
      label: "عنوان APNs",
      description: "عنوان خدمة الإشعارات الفورية من Apple. لا تغيّره إلا للاتصال عبر مرحّل خاص بهذا النشر.",
    },
    "notifications.apns.key": {
      label: "مفتاح APNs",
      description: "محتوى ملف المفتاح ‎.p8‎ مع السماح بإشعارات VoIP الفورية للمكالمات.",
    },
    "notifications.apns.keyId": {
      label: "معرّف مفتاح APNs",
      description: "معرّف من 10 محارف لمفتاح Apple Push Notifications ‏(.p8) الذي أنشأه فريق تطبيق iOS.",
    },
    "notifications.apns.sandboxEndpoint": {
      label: "عنوان بيئة اختبار APNs",
      description: "عنوان خدمة الإشعارات الفورية من Apple لإصدارات التطوير. لا تغيّره إلا للاتصال عبر مرحّل خاص بهذا النشر.",
    },
    "notifications.apns.teamId": {
      label: "معرّف فريق Apple",
      description: "معرّف فريق مطوّري Apple الذي يتبعه تطبيق iOS.",
    },
    "notifications.attention.cardsEnabled": {
      label: "بطاقات التنبيه",
      description: "عرض ما يهم الشخص في بطاقات أسفل اليمين. يعطّل الإيقاف البطاقات للمؤسسة كلها مع بقاء القائمة والعدد في الجرس وإشعارات الهاتف. يمكن لكل شخص إخفاء أنواع محدّدة من إعداداته.",
    },
    "notifications.attention.cardCollapseSeconds": {
      label: "طي بطاقات التنبيه تلقائيًا بالثواني",
      description: "عدد الثواني قبل عودة بطاقة P1 أو P2 أسفل اليمين إلى الجرس دون وسمها كمقروءة إذا لم تُلمس. لا تُطوى P0 تلقائيًا. القيمة التلقائية 30 وفق إرشادات Material/WCAG للتنبيهات غير المعيقة.",
    },
    "notifications.attention.kindOverrides": {
      label: "تخصيص الأولوية والتصعيد حسب نوع التنبيه",
      description: "يمكن للمؤسسة تعديل الأولوية التلقائية وتوقيت تصعيد P0 لكل نوع بالصيغة ‎`<kind>:<level>[:<escalationMinutes>]`‎، مثل ‎`approvals.request.pending:P1:15`‎.",
    },
    "notifications.attention.p0DailyCap": {
      label: "الحد اليومي لتنبيهات P0 المنبثقة",
      description: "أقصى عدد من تنبيهات P0 المنبثقة فورًا لكل شخص يوميًا. تبقى الزيادة في الجرس بلا نوافذ ويُنبّه المشرف لضبط الحد. القيمة التلقائية 5 وفق إرشادات PagerDuty لتجنّب إرهاق التنبيهات.",
    },
    "notifications.attention.p0EscalationMinutes": {
      label: "فاصل تصعيد P0 بالدقائق",
      description: "دقائق العمل قبل إعادة إرسال P0 غير المعالج للهاتف، ثم المدة نفسها قبل إحالته إلى مفوّض التقويم أو المسؤول التالي. القيمة التلقائية 30 وفق ITIL وPagerDuty.",
    },
    "notifications.fcm.endpoint": {
      label: "عنوان FCM",
      description: "عنوان خدمة Firebase Cloud Messaging. لا تغيّره إلا للاتصال عبر مرحّل خاص بهذا النشر.",
    },
    "notifications.fcm.serviceAccount": {
      label: "حساب خدمة FCM",
      description: "ملف مفتاح JSON لحساب خدمة في مشروع Firebase لتطبيق Android يُسمح له بإرسال الرسائل.",
    },
    "notifications.fcm.tokenEndpoint": {
      label: "عنوان رموز Google",
      description: "عنوان نقطة إصدار رموز Google. لا تغيّره إلا للاتصال عبر مرحّل خاص بهذا النشر.",
    },
    "notifications.honor.appId": {
      label: "معرّف تطبيق Honor",
      description: "معرّف التطبيق على موقع مطوّري Honor.",
    },
    "notifications.honor.clientId": {
      label: "معرّف عميل Honor",
      description: "معرّف عميل خدمة الإشعارات الفورية للتطبيق على موقع مطوّري Honor.",
    },
    "notifications.honor.clientSecret": {
      label: "سر عميل Honor",
      description: "سر عميل خدمة الإشعارات الفورية للتطبيق على موقع مطوّري Honor.",
    },
    "notifications.honor.endpoint": {
      label: "عنوان الإشعارات الفورية من Honor",
      description: "عنوان خدمة الإشعارات الفورية من Honor. لا تغيّره إلا للاتصال عبر مرحّل خاص بهذا النشر.",
    },
    "notifications.honor.tokenEndpoint": {
      label: "عنوان رموز Honor",
      description: "عنوان نقطة إصدار رموز Honor. لا تغيّره إلا للاتصال عبر مرحّل خاص بهذا النشر.",
    },
    "notifications.huawei.appId": {
      label: "معرّف تطبيق Huawei",
      description: "معرّف التطبيق في AppGallery Connect، وهو أيضًا معرّف عميل OAuth.",
    },
    "notifications.huawei.appSecret": {
      label: "سر تطبيق Huawei",
      description: "سر التطبيق في AppGallery Connect.",
    },
    "notifications.huawei.endpoint": {
      label: "عنوان الإشعارات الفورية من Huawei",
      description: "عنوان خدمة Huawei Push Kit. لا تغيّره إلا للاتصال عبر مرحّل خاص بهذا النشر.",
    },
    "notifications.huawei.tokenEndpoint": {
      label: "عنوان رموز Huawei",
      description: "عنوان نقطة إصدار رموز Huawei. لا تغيّره إلا للاتصال عبر مرحّل خاص بهذا النشر.",
    },
    "notifications.oppo.appKey": {
      label: "مفتاح تطبيق OPPO",
      description: "قيمة AppKey للتطبيق على منصة OPPO المفتوحة.",
    },
    "notifications.oppo.endpoint": {
      label: "عنوان الإشعارات الفورية من OPPO",
      description: "عنوان خدمة الإشعارات الفورية من OPPO. لا تغيّره إلا للاتصال عبر مرحّل خاص بهذا النشر.",
    },
    "notifications.oppo.masterSecret": {
      label: "السر الرئيسي لتطبيق OPPO",
      description: "قيمة MasterSecret للتطبيق على منصة OPPO المفتوحة.",
    },
    "notifications.push.enabled": {
      label: "الإشعارات الفورية",
      description: "إرسال الإشعارات إلى الهواتف. تظل ظاهرة على الصفحة عند إيقاف الخيار.",
    },
    "notifications.push.ttlSeconds": {
      label: "مدة صلاحية الإشعار الفوري",
      description: "عدد ثواني الاحتفاظ بالإشعار عند تعذّر الوصول إلى الهاتف. المدة التلقائية والقصوى في Firebase Cloud Messaging أربعة أسابيع.",
    },
    "notifications.mention.delaySeconds": {
      label: "تأخير إشعار الإشارة بالثواني",
      description: "عدد الثواني قبل إرسال إشعار الإشارة. يُلغى الإشعار عند التراجع عن الإشارة أو حذفها قبلها. 0 للإرسال الفوري. المدة التلقائية 5 والقصوى 30 كما في تراجع Gmail عن الإرسال (5 أو 10 أو 20 أو 30 ثانية، ‎blog.google, “How to undo send in Gmail for up to 30 seconds”, support.google.com/mail/answer/2645922‎).",
    },
    "notifications.retentionDays": {
      label: "أيام الاحتفاظ بالإشعارات",
      description: "عدد أيام بقاء الإشعارات في قائمة المستخدم. يحتفظ Microsoft Teams بموجز النشاط 30 يومًا، ولا تنشر Google مدة لقوائم الإشعارات.",
    },
    "notifications.vivo.appId": {
      label: "معرّف تطبيق vivo",
      description: "قيمة AppID للتطبيق على منصة vivo المفتوحة.",
    },
    "notifications.vivo.appKey": {
      label: "مفتاح تطبيق vivo",
      description: "قيمة AppKey للتطبيق على منصة vivo المفتوحة.",
    },
    "notifications.vivo.appSecret": {
      label: "سر تطبيق vivo",
      description: "قيمة AppSecret للتطبيق على منصة vivo المفتوحة.",
    },
    "notifications.vivo.endpoint": {
      label: "عنوان الإشعارات الفورية من vivo",
      description: "عنوان خدمة الإشعارات الفورية من vivo. لا تغيّره إلا للاتصال عبر مرحّل خاص بهذا النشر.",
    },
    "notifications.xiaomi.appSecret": {
      label: "سر تطبيق Xiaomi",
      description: "قيمة AppSecret للتطبيق على موقع مطوّري Xiaomi لتفويض Mi Push.",
    },
    "notifications.xiaomi.endpoint": {
      label: "عنوان الإشعارات الفورية من Xiaomi",
      description: "عنوان خدمة Xiaomi Mi Push. لا تغيّره إلا للاتصال عبر مرحّل خاص بهذا النشر.",
    },
    "outbound.from.address": {
      label: "عنوان المُرسِل",
      description: "عند تركه فارغًا، يُستخدم no-reply على النطاق الرئيسي، وهو أول نطاق تحقّقت منه المؤسسة. استخدم نطاقًا تم التحقّق منه مع سجلات DNS المعروضة هنا.",
    },
    "outbound.from.name": {
      label: "اسم المُرسِل",
      description: "الاسم الذي تعرضه برامج البريد. عند تركه فارغًا يُستخدم اسم المؤسسة.",
    },
    "outbound.route": {
      label: "طريقة إرسال البريد من مساحة العمل",
      description: "إرسال الدعوات والإشعارات والإعلانات تلقائيًا. يوقف off الإرسال، ويستخدم server خادم المؤسسة الذي يديره تطبيق البريد، ويستخدم smtp مرحّل SMTP الخارجي المضبوط أدناه.",
      options: { "off": "عدم الإرسال", "server": "خادم البريد الخاص بمؤسستك", "smtp": "مرحّل SMTP" },
    },
    "outbound.smtp.host": {
      label: "مضيف مرحّل SMTP",
      description: "مرحّل SMTP الذي يتسلّم البريد، مثل ‎smtp-relay.gmail.com‎ لخدمة ‎Google Workspace‎ أو ‎smtp.office365.com‎ لخدمة ‎Microsoft 365‎.",
    },
    "outbound.smtp.password": {
      label: "كلمة مرور مرحّل SMTP",
      description: "كلمة مرور الحساب أو التطبيق. تُحفظ مشفّرة على الخادم ولا تصل أبدًا إلى الصفحة أو السجل.",
    },
    "outbound.smtp.port": {
      label: "منفذ مرحّل SMTP",
      description: "587 للإرسال عبر STARTTLS و465 لاستخدام TLS من البداية (RFC 8314).",
    },
    "outbound.smtp.security": {
      label: "أمان مرحّل SMTP",
      description: "يشفّر starttls بعد فتح الاتصال (المنفذ 587)، وtls من البداية (المنفذ 465). يرسل none كلمة المرور دون تشفير، لذا لا يُسمح به إلا لمرحّل على جهاز مساحة العمل نفسه.",
      options: { "none": "بلا", "starttls": "STARTTLS", "tls": "TLS" },
    },
    "outbound.smtp.user": {
      label: "اسم مستخدم مرحّل SMTP",
      description: "حساب الدخول إلى المرحّل، وهو عادةً عنوان بريد. اتركه فارغًا لتخطّي تسجيل الدخول إذا كان المرحّل يقبل البريد حسب عنوان الخادم.",
    },
    "notifications.mail.enabled": {
      label: "إشعارات البريد الإلكتروني",
      description: "إرسال إشعارات التطبيقات كدعوات التقويم بالبريد. عند الإيقاف تظل في القائمة وعلى الهاتف. يرسل Google Calendar الدعوات بالبريد أيضًا.",
    },
    "notifications.oemCalls.enabled": {
      label: "بوابة مكالمات مخصّصة لمصنّعي أجهزة Android",
      description: "توجيه المكالمات الواردة وإلغائها على أجهزة Huawei وHonor وXiaomi وOPPO وvivo إلى بوابة النشر لقنوات الاتصال الأصلية المعتمدة.",
    },
    "notifications.oemCalls.endpoint": {
      label: "عنوان URL لبوابة مكالمات الشركة المصنّعة",
      description: "عنوان HTTPS لمحوّل المكالمات الأصلي. يتلقّى رمز الجهاز وهوية المتصل ووقت انتهاء كل دعوة.",
    },
    "notifications.oemCalls.token": {
      label: "رمز Bearer لبوابة مكالمات الشركة المصنّعة",
      description: "بيانات اعتماد البوابة لهذه المؤسسة.",
    },
  },
  "fa-IR": {
    "notifications.apns.endpoint": {
      label: "نشانی APNs",
      description: "نشانی سرویس اعلان فشاری Apple. فقط برای دسترسی از طریق رلهٔ اختصاصی این استقرار تغییر دهید.",
    },
    "notifications.apns.key": {
      label: "کلید APNs",
      description: "محتوای فایل کلید ‎.p8‎ با مجوز اعلان فشاری VoIP برای تماس‌ها.",
    },
    "notifications.apns.keyId": {
      label: "شناسهٔ کلید APNs",
      description: "شناسهٔ ۱۰ نویسه‌ای کلید Apple Push Notifications ‏(.p8) که تیم برنامهٔ iOS ساخته است.",
    },
    "notifications.apns.sandboxEndpoint": {
      label: "نشانی محیط آزمایشی APNs",
      description: "نشانی سرویس اعلان Apple برای نسخه‌های توسعه. فقط برای دسترسی از طریق رلهٔ اختصاصی این استقرار تغییر دهید.",
    },
    "notifications.apns.teamId": {
      label: "شناسهٔ تیم Apple",
      description: "شناسهٔ تیم توسعه‌دهندهٔ Apple که برنامهٔ iOS به آن تعلق دارد.",
    },
    "notifications.attention.cardsEnabled": {
      label: "کارت‌های توجه",
      description: "موارد مرتبط را در کارت‌هایی پایین سمت راست نشان دهید. خاموش کردن کارت‌ها برای همهٔ سازمان فهرست و شمارندهٔ زنگ و اعلان‌های تلفن را تغییر نمی‌دهد. هر شخص می‌تواند در تنظیماتش انواعی از کارت را پنهان کند.",
    },
    "notifications.attention.cardCollapseSeconds": {
      label: "زمان جمع شدن خودکار کارت‌های توجه به ثانیه",
      description: "ثانیه‌ها تا بازگشت کارت دست‌نخوردهٔ P1 یا P2 پایین سمت راست به زنگ بدون علامت خوانده‌شدن. P0 هرگز خودکار جمع نمی‌شود. پیش‌فرض ۳۰ طبق راهنمای Material/WCAG برای اعلان‌های غیرمسدودکننده است.",
    },
    "notifications.attention.kindOverrides": {
      label: "تنظیم اولویت و ارجاع بر اساس نوع اعلان",
      description: "سازمان می‌تواند اولویت پیش‌فرض و زمان ارجاع P0 را برای هر نوع با قالب ‎`<kind>:<level>[:<escalationMinutes>]`‎ تغییر دهد، مانند ‎`approvals.request.pending:P1:15`‎.",
    },
    "notifications.attention.p0DailyCap": {
      label: "سقف روزانهٔ اعلان‌های بازشوندهٔ P0",
      description: "حداکثر پنجره‌های فوری P0 برای هر نفر در روز. موارد اضافی بدون پنجره زیر زنگ می‌مانند و مدیر برای تنظیم سقف هشدار می‌گیرد. پیش‌فرض ۵ مطابق راهنمای PagerDuty برای پیشگیری از خستگی ناشی از هشدارهاست.",
    },
    "notifications.attention.p0EscalationMinutes": {
      label: "فاصلهٔ ارجاع P0 به دقیقه",
      description: "دقایق کاری تا ارسال دوبارهٔ P0 رسیدگی‌نشده به تلفن و سپس همان مدت تا ارجاع به نمایندهٔ تقویم یا مسئول بعدی. پیش‌فرض ۳۰ مطابق رویهٔ ITIL و PagerDuty است.",
    },
    "notifications.fcm.endpoint": {
      label: "نشانی FCM",
      description: "نشانی سرویس Firebase Cloud Messaging. فقط برای دسترسی از طریق رلهٔ اختصاصی این استقرار تغییر دهید.",
    },
    "notifications.fcm.serviceAccount": {
      label: "حساب سرویس FCM",
      description: "فایل کلید JSON حساب سرویسی در پروژهٔ Firebase برنامهٔ Android که مجاز به ارسال پیام است.",
    },
    "notifications.fcm.tokenEndpoint": {
      label: "نشانی توکن Google",
      description: "نشانی نقطهٔ پایانی صدور توکن Google. فقط برای دسترسی از طریق رلهٔ اختصاصی این استقرار تغییر دهید.",
    },
    "notifications.honor.appId": {
      label: "شناسهٔ برنامهٔ Honor",
      description: "شناسهٔ برنامه در وب‌سایت توسعه‌دهندگان Honor.",
    },
    "notifications.honor.clientId": {
      label: "شناسهٔ کارخواه Honor",
      description: "شناسهٔ کارخواه سرویس اعلان برنامه در وب‌سایت توسعه‌دهندگان Honor.",
    },
    "notifications.honor.clientSecret": {
      label: "رمز کارخواه Honor",
      description: "رمز کارخواه سرویس اعلان برنامه در وب‌سایت توسعه‌دهندگان Honor.",
    },
    "notifications.honor.endpoint": {
      label: "نشانی اعلان فشاری Honor",
      description: "نشانی سرویس اعلان فشاری Honor. فقط برای دسترسی از طریق رلهٔ اختصاصی این استقرار تغییر دهید.",
    },
    "notifications.honor.tokenEndpoint": {
      label: "نشانی توکن Honor",
      description: "نشانی نقطهٔ پایانی صدور توکن Honor. فقط برای دسترسی از طریق رلهٔ اختصاصی این استقرار تغییر دهید.",
    },
    "notifications.huawei.appId": {
      label: "شناسهٔ برنامهٔ Huawei",
      description: "شناسهٔ برنامه در AppGallery Connect که شناسهٔ کارخواه OAuth آن هم هست.",
    },
    "notifications.huawei.appSecret": {
      label: "رمز برنامهٔ Huawei",
      description: "رمز برنامه در AppGallery Connect.",
    },
    "notifications.huawei.endpoint": {
      label: "نشانی اعلان فشاری Huawei",
      description: "نشانی سرویس Huawei Push Kit. فقط برای دسترسی از طریق رلهٔ اختصاصی این استقرار تغییر دهید.",
    },
    "notifications.huawei.tokenEndpoint": {
      label: "نشانی توکن Huawei",
      description: "نشانی نقطهٔ پایانی صدور توکن Huawei. فقط برای دسترسی از طریق رلهٔ اختصاصی این استقرار تغییر دهید.",
    },
    "notifications.oppo.appKey": {
      label: "کلید برنامهٔ OPPO",
      description: "مقدار AppKey برنامه در پلتفرم باز OPPO.",
    },
    "notifications.oppo.endpoint": {
      label: "نشانی اعلان فشاری OPPO",
      description: "نشانی سرویس اعلان فشاری OPPO. فقط برای دسترسی از طریق رلهٔ اختصاصی این استقرار تغییر دهید.",
    },
    "notifications.oppo.masterSecret": {
      label: "رمز اصلی OPPO",
      description: "مقدار MasterSecret برنامه در پلتفرم باز OPPO.",
    },
    "notifications.push.enabled": {
      label: "اعلان‌های فشاری",
      description: "ارسال اعلان به تلفن‌ها. با خاموش کردن، اعلان‌ها همچنان در صفحه نمایش داده می‌شوند.",
    },
    "notifications.push.ttlSeconds": {
      label: "مدت اعتبار اعلان فشاری",
      description: "مدت نگهداری اعلان به ثانیه وقتی تلفن در دسترس نیست. پیش‌فرض و حداکثر این مدت در Firebase Cloud Messaging چهار هفته است.",
    },
    "notifications.mention.delaySeconds": {
      label: "تأخیر اعلان اشاره به ثانیه",
      description: "زمان انتظار به ثانیه تا اعلان اشاره. واگرد یا حذف اشاره در این مدت اعلان را لغو می‌کند. ۰ یعنی فوری. پیش‌فرض ۵ و حداکثر ۳۰ مطابق فرصت لغو ارسال Gmail است (۵، ۱۰، ۲۰ یا ۳۰ ثانیه، ‎blog.google, “How to undo send in Gmail for up to 30 seconds”, support.google.com/mail/answer/2645922‎).",
    },
    "notifications.retentionDays": {
      label: "روزهای نگهداری اعلان‌ها",
      description: "تعداد روزهای ماندن در فهرست شخصی. Microsoft Teams فعالیت‌ها را ۳۰ روز نگه می‌دارد. Google مدتی برای فهرست اعلان‌ها اعلام نکرده است.",
    },
    "notifications.vivo.appId": {
      label: "شناسهٔ برنامهٔ vivo",
      description: "مقدار AppID برنامه در پلتفرم باز vivo.",
    },
    "notifications.vivo.appKey": {
      label: "کلید برنامهٔ vivo",
      description: "مقدار AppKey برنامه در پلتفرم باز vivo.",
    },
    "notifications.vivo.appSecret": {
      label: "رمز برنامهٔ vivo",
      description: "مقدار AppSecret برنامه در پلتفرم باز vivo.",
    },
    "notifications.vivo.endpoint": {
      label: "نشانی اعلان فشاری vivo",
      description: "نشانی سرویس اعلان فشاری vivo. فقط برای دسترسی از طریق رلهٔ اختصاصی این استقرار تغییر دهید.",
    },
    "notifications.xiaomi.appSecret": {
      label: "رمز برنامهٔ Xiaomi",
      description: "مقدار AppSecret برنامه در وب‌سایت توسعه‌دهندگان Xiaomi برای مجوز Mi Push.",
    },
    "notifications.xiaomi.endpoint": {
      label: "نشانی اعلان فشاری Xiaomi",
      description: "نشانی سرویس Xiaomi Mi Push. فقط برای دسترسی از طریق رلهٔ اختصاصی این استقرار تغییر دهید.",
    },
    "outbound.from.address": {
      label: "نشانی فرستنده",
      description: "اگر خالی باشد، از no-reply در دامنهٔ اصلی، نخستین دامنهٔ تأییدشدهٔ سازمان، استفاده می‌شود. دامنه‌ای تأییدشده با رکوردهای DNS این صفحه انتخاب کنید.",
    },
    "outbound.from.name": {
      label: "نام فرستنده",
      description: "نامی که برنامه‌های ایمیل نمایش می‌دهند. اگر خالی باشد، نام سازمان به کار می‌رود.",
    },
    "outbound.route": {
      label: "روش ارسال ایمیل فضای کار",
      description: "ارسال خودکار دعوت‌ها، اعلان‌ها و اطلاعیه‌ها. با off ایمیلی ارسال نمی‌شود، server از سرور سازمان تحت مدیریت برنامهٔ ایمیل استفاده می‌کند و smtp از رلهٔ SMTP بیرونی تنظیم‌شده در زیر.",
      options: { "off": "ارسال نشود", "server": "سرور ایمیل اختصاصی سازمان", "smtp": "رلهٔ SMTP" },
    },
    "outbound.smtp.host": {
      label: "میزبان رلهٔ SMTP",
      description: "رلهٔ SMTP که ایمیل‌ها را دریافت می‌کند، مانند ‎smtp-relay.gmail.com‎ برای ‎Google Workspace‎ یا ‎smtp.office365.com‎ برای ‎Microsoft 365‎.",
    },
    "outbound.smtp.password": {
      label: "گذرواژهٔ رلهٔ SMTP",
      description: "گذرواژهٔ حساب یا برنامه. به‌صورت رمزگذاری‌شده روی سرور نگهداری می‌شود و هرگز به صفحه یا گزارش راه نمی‌یابد.",
    },
    "outbound.smtp.port": {
      label: "درگاه رلهٔ SMTP",
      description: "برای ارسال با STARTTLS از 587 و برای TLS از ابتدای اتصال از 465 استفاده کنید (RFC 8314).",
    },
    "outbound.smtp.security": {
      label: "امنیت رلهٔ SMTP",
      description: "با starttls رمزگذاری پس از اتصال (درگاه 587) و با tls از ابتدا (درگاه 465) انجام می‌شود. چون none گذرواژه را آشکار می‌فرستد، فقط برای رله‌ای روی همان دستگاه مجاز است.",
      options: { "none": "هیچ‌کدام", "starttls": "STARTTLS", "tls": "TLS" },
    },
    "outbound.smtp.user": {
      label: "نام کاربری رلهٔ SMTP",
      description: "حساب ورود به رله که معمولاً نشانی ایمیل است. اگر رله بر اساس نشانی سرور ایمیل می‌پذیرد، برای رد شدن از ورود خالی بگذارید.",
    },
    "notifications.mail.enabled": {
      label: "اعلان‌های ایمیلی",
      description: "ارسال اعلان برنامه‌ها مانند دعوت تقویم با ایمیل. اگر خاموش شود، در فهرست و تلفن باقی می‌مانند. Google Calendar هم دعوت را ایمیل می‌کند.",
    },
    "notifications.oemCalls.enabled": {
      label: "دروازهٔ تماس اختصاصی سازندگان دستگاه‌های Android",
      description: "تماس‌های ورودی و لغو آن‌ها در دستگاه‌های Huawei، Honor، Xiaomi، OPPO و vivo را به دروازهٔ استقرار برای کانال‌های تماس بومی تأییدشده بفرستید.",
    },
    "notifications.oemCalls.endpoint": {
      label: "نشانی دروازهٔ تماس سازنده",
      description: "نشانی HTTPS رابط تماس بومی. برای هر دعوت، توکن دستگاه، تماس‌گیرنده و زمان انقضا را دریافت می‌کند.",
    },
    "notifications.oemCalls.token": {
      label: "توکن Bearer دروازهٔ تماس سازنده",
      description: "اطلاعات ورود این سازمان به دروازه.",
    },
  },
} satisfies Record<string, typeof zhCN>;
