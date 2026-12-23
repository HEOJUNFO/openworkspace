import type { SettingTranslation } from "@open-workspace/core/configuration";
import zhCN from "./settings.zh-CN.ts";

export default {
  "zh-CN": zhCN,
  "zh-TW": {
    "mail.external.inbound": {
      label: "外部來信",
      description: "可選擇僅限內部、僅允許回覆已寄出的郵件、允許指定網域或接受所有外部來信。",
      options: { "internal": "僅限內部", "replies": "僅允許回覆", "domains": "指定網域", "all": "所有寄件者" },
    },
    "mail.external.domains": {
      label: "允許的寄件者網域",
      description: "選用指定網域時，來信的寄件者網域須與清單中的網域完全相符。",
    },
    "mail.external.outbound": {
      label: "寄送外部郵件",
      description: "允許此寄件者將郵件寄至組織外部。",
    },
    "mail.selfHosted": {
      label: "自架郵件服務",
      description: "使用組織自有的原生郵件伺服器。關閉後工作區不會連線至此伺服器，成員仍可依政策連結外部信箱。",
    },
    "mail.native.mode": {
      label: "郵件伺服器",
      description: "可關閉服務、在工作區主機上執行僅限 openworkspace.test 示範網域的本機測試（ows add mail --test），或透過 Unix 通訊端、HTTP 或 HTTPS 連線至 open-workspace-mail。",
      options: { "off": "關閉", "test": "本機測試", "connected": "連線至郵件服務" },
    },
    "mail.native.url": {
      label: "郵件伺服器位址",
      description: "工作區連線至 open-workspace-mail 的位址，例如 unix:///var/run/open-workspace-mail.sock、測試用的 http://127.0.0.1:8026 或叢集中的 https://mail-internal.example.com。",
    },
    "mail.native.secret": {
      label: "郵件伺服器內部密鑰",
      description: "用於呼叫 open-workspace-mail 內部 API 的共用 Bearer 密鑰。加密儲存在伺服器上，不會出現在網頁或記錄中。",
    },
    "mail.import.personal": {
      label: "允許成員匯入自己的郵件",
      description: "允許成員登入來源信箱，將郵件複製到組織指派的個人信箱。仍須遵守 IMAP 伺服器許可清單和資料落地政策。",
    },
    "mail.import.url": {
      label: "專用郵件匯入服務",
      description: "此部署信任的郵件移轉服務。匯入時工作區會將信箱憑證交給此服務。非回送位址須使用 HTTPS。",
    },
    "mail.import.secret": {
      label: "郵件匯入服務憑證",
      description: "此部署與專用匯入服務共用的憑證，加密儲存在工作區伺服器上。",
    },
    "mail.sync.mode": {
      label: "同步模式",
      description: "智慧同步會在背景檢查個人工作信箱。隨選同步只會在使用郵件時檢查。",
      options: { "smart": "智慧同步", "onDemand": "視需要同步" },
    },
    "mail.sync.days": {
      label: "快取近期郵件",
      description: "容量有限的記憶體快取只保留近期摘要和開啟過的郵件。仍可搜尋較舊的郵件。",
      options: { "7": "7 天", "30": "30 天", "90": "90 天" },
    },
    "mail.sync.background": {
      label: "關閉「郵件」時仍接收通知",
      description: "關閉郵件後仍可收到新郵件通知，並遵循個人通知偏好設定。",
    },
    "mail.externalAccounts.allowed": {
      label: "允許外部郵件帳戶",
      description: "允許成員連結及同步個人外部信箱（Gmail、Microsoft 365 和 IMAP/SMTP）。關閉後，整個組織都無法新增外部連線，或讀取、同步及寄送外部郵件。",
    },
    "mail.connect.providers": {
      label: "允許連結的信箱類型",
      description: "可選 gmail（Gmail）、microsoft（Microsoft 365）或 imap（透過 IMAP 和 SMTP 連線）。前兩項還須在下方設定組織的應用程式。",
    },
    "mail.imap.preset": {
      label: "建議的郵件伺服器",
      description: "設定郵件時向成員建議的 IMAP 和 SMTP 主機、連接埠與加密方式。兩台伺服器都須在允許清單中。",
    },
    "mail.imap.servers": {
      label: "允許的 IMAP 和 SMTP 伺服器",
      description: "輸入 IMAP 和 SMTP 主機名稱（如 imap.example.com）或網域萬用字元（如 *.example.com）。清單預設為空，未列出的伺服器無法連線。",
    },
    "mail.google.clientId": {
      label: "Google 應用程式用戶端 ID",
      description: "組織在 Google 註冊的內部網頁應用程式的 OAuth 用戶端 ID。內部應用程式無須審查 Gmail 受限制的範圍。請使用「管理控制台 › 應用程式 › 郵件」顯示的重新導向 URI。",
    },
    "mail.google.clientSecret": {
      label: "Google 應用程式用戶端密鑰",
      description: "此應用程式的用戶端密鑰。加密儲存在伺服器上，不會出現在網頁或記錄中。",
    },
    "mail.microsoft.clientId": {
      label: "Microsoft 應用程式用戶端 ID",
      description: "組織在 Microsoft Entra 註冊的應用程式（用戶端）ID。管理員須同意委派權限 Mail.ReadWrite, Mail.Send, Mail.ReadWrite.Shared, Mail.Send.Shared, User.Read。請使用「管理控制台 › 應用程式 › 郵件」顯示的重新導向 URI。",
    },
    "mail.microsoft.tenant": {
      label: "Microsoft 租用戶",
      description: "允許登入的 Microsoft Entra 租用戶 ID 或網域。輸入 organizations 即可允許任何公司帳戶。",
    },
    "mail.microsoft.clientSecret": {
      label: "Microsoft 應用程式用戶端密鑰",
      description: "此應用程式的用戶端密鑰。加密儲存在伺服器上，不會出現在網頁或記錄中。",
    },
    "mail.google.serviceAccount": {
      label: "委派信箱的 Google 服務帳戶金鑰",
      description: "請提供服務帳戶的 JSON 金鑰。Google Workspace 管理員須在安全性設定的 API 控制項中為 https://www.googleapis.com/auth/gmail.modify 授予全網域委派。工作區會向 Google 確認 Gmail 委派已接受，再僅代表該使用者存取信箱。未設定時不提供委派信箱。加密儲存在伺服器上，不會出現在網頁或記錄中。",
    },
    "mail.microsoft.sharedMailboxes": {
      label: "可搜尋的 Microsoft 365 共用信箱",
      description: "輸入地址或「名稱 <地址>」。Microsoft Graph 不提供共用信箱清單，工作區會以成員身分逐一查詢 Microsoft 365，只顯示有權開啟的信箱。未列出的信箱仍可用地址開啟。",
    },
    "mail.imap.oauth.authorizeEndpoint": {
      label: "IMAP 伺服器的 OAuth 登入位址",
      description: "組織的 IMAP 和 SMTP 伺服器使用的 OAuth 2.0 授權端點，例如 https://sso.example.com/oauth2/authorize。搭配權杖位址和用戶端 ID，成員可在此登入，無須應用程式密碼。伺服器登入使用 OAUTHBEARER (RFC 7628) 或 XOAUTH2。請使用 HTTPS 或本機位址。",
    },
    "mail.imap.oauth.tokenEndpoint": {
      label: "IMAP 伺服器的 OAuth 權杖位址",
      description: "同一授權伺服器的 OAuth 2.0 權杖端點。請使用 HTTPS 或本機位址。",
    },
    "mail.imap.oauth.clientId": {
      label: "IMAP 伺服器的 OAuth 用戶端 ID",
      description: "組織在此授權伺服器註冊的應用程式用戶端 ID。請使用「管理控制台 › 應用程式 › 郵件」顯示的重新導向 URI。",
    },
    "mail.imap.oauth.clientSecret": {
      label: "IMAP 伺服器的 OAuth 用戶端密鑰",
      description: "請輸入此應用程式的用戶端密鑰（如有）。加密儲存在伺服器上，不會出現在網頁或記錄中。",
    },
    "mail.imap.oauth.scope": {
      label: "IMAP 伺服器的 OAuth 範圍",
      description: "使用權杖登入 IMAP 和 SMTP 所需的範圍，以空格分隔。例如 Gmail 使用 https://mail.google.com/，Exchange Online 使用 https://outlook.office.com/IMAP.AccessAsUser.All https://outlook.office.com/SMTP.Send offline_access。若伺服器要求明確申請更新權杖，請加入 offline_access。",
    },
    "mail.google.region": {
      label: "Gmail 資料區域",
      description: "請填寫「管理控制台 › 帳戶 › 資料區域」中對應的 Gmail (Google Workspace) 郵件儲存區域。留空代表未聲明，此時限制郵件儲存區域的政策會阻止連線。",
    },
    "mail.microsoft.region": {
      label: "Microsoft 365 資料區域",
      description: "請填寫「管理控制台 › 帳戶 › 資料區域」中對應的 Exchange Online (Microsoft 365) 郵件儲存區域。留空代表未聲明，此時限制郵件儲存區域的政策會阻止連線。",
    },
    "mail.imap.region": {
      label: "IMAP 資料區域",
      description: "請填寫「管理控制台 › 帳戶 › 資料區域」中對應的 IMAP 郵件儲存區域。留空代表未聲明，此時限制郵件儲存區域的政策會阻止連線。",
    },
    "mail.delivery.retentionDays": {
      label: "投遞記錄保留天數",
      description: "保留組織郵件伺服器對每位收件者的投遞結果，預設 90 天，可設為 7 天至 2 年。記錄不含主旨、內文或附件，到期後會隨寄送記錄一起刪除。",
    },
    "mail.imapEnabled": {
      label: "允許外部 IMAP 用戶端",
      description: "允許成員透過 IMAP 外部用戶端（Thunderbird、Apple Mail）存取組織信箱。關閉時不允許存取或核發相關憑證。",
    },
    "mail.popEnabled": {
      label: "允許外部 POP 用戶端",
      description: "允許成員透過 POP3 外部用戶端存取組織信箱。預設關閉。關閉時不允許存取或核發相關憑證。",
    },
    "mail.security.spamFilterEnabled": {
      label: "篩選垃圾郵件",
      description: "依組織的垃圾郵件門檻檢查來信，將標記的郵件移到垃圾郵件匣或隔離區。",
    },
    "mail.security.spamThreshold": {
      label: "垃圾郵件判定門檻（1–20）",
      description: "來信評分達到或超過此值時會標為垃圾郵件。範圍 1 至 20，預設為 5。",
    },
    "mail.security.spamAction": {
      label: "垃圾郵件處理方式",
      description: "將標記的來信移到垃圾郵件匣、隔離或在投遞時拒收。",
      options: { "spam": "傳遞至「垃圾郵件」", "quarantine": "隔離至「垃圾郵件」", "reject": "拒收郵件" },
    },
    "mail.security.virusScanEnabled": {
      label: "封鎖受感染的郵件和附件",
      description: "掃描收發郵件及附件中的惡意軟體特徵（含 EICAR），阻止投遞受感染的郵件。",
    },
    "mail.security.blockExecutableAttachments": {
      label: "封鎖可執行檔附件",
      description: "封鎖收發郵件中副檔名為可執行檔的附件（.exe, .bat, .cmd, .scr, .pif, .com, .vbs）。",
    },
    "mail.legalSignature": {
      label: "強制附加法律聲明",
      description: "自動在所有外寄郵件的純文字和 HTML 內文末尾加入組織的法律聲明。寄件者無法移除。",
    },
    "mail.attachments.maxOutboundBytes": {
      label: "外寄郵件附件大小上限（位元組）",
      description: "每封外寄郵件的附件總大小上限。與 Google Workspace 一樣，預設為 25 MB（26,214,400 位元組）。",
    },
    "mail.attachments.maxInboundBytes": {
      label: "來信附件大小上限（位元組）",
      description: "每封來信的附件總大小上限。與 Google Workspace 一樣，預設為 50 MB（52,428,800 位元組）。",
    },
    "mail.gateway.enabled": {
      label: "組織外寄郵件閘道",
      description: "透過指定的 SMTP 轉送閘道寄送組織郵件。",
    },
    "mail.gateway.relayDomains": {
      label: "透過 SMTP 轉送投遞的託管網域",
      description: "OWS 郵件會透過外寄轉送服務投遞至完全相符的收件者網域，其他託管網域仍在本機投遞。",
    },
    "mail.gateway.host": {
      label: "外寄閘道主機",
      description: "組織 SMTP 轉送閘道的主機名稱，例如 smtp-relay.example.com。",
    },
    "mail.gateway.port": {
      label: "外寄閘道連接埠",
      description: "外寄閘道的 SMTP 連接埠。STARTTLS 使用 587，TLS 使用 465。",
    },
    "mail.gateway.security": {
      label: "外寄閘道安全性",
      description: "外寄 SMTP 閘道可選 STARTTLS 或 TLS。僅限本機回送測試可不加密。",
      options: { "starttls": "STARTTLS", "tls": "TLS", "none": "不加密" },
    },
    "mail.gateway.user": {
      label: "外寄閘道使用者名稱",
      description: "登入外寄 SMTP 閘道的使用者名稱，可留空。",
    },
    "mail.gateway.secret": {
      label: "外寄閘道密碼",
      description: "登入外寄 SMTP 閘道的密碼，可留空。加密儲存在伺服器上。",
    },
    "mail.gateway.from": {
      label: "外寄閘道寄件者地址",
      description: "閘道轉送外部郵件時用於 MAIL FROM 和 From 的已驗證地址（如 no-reply@example.com）。留空則沿用各信箱的地址。",
    },
    "mail.gateway.fromName": {
      label: "外寄閘道寄件者名稱",
      description: "與外寄閘道寄件者地址一同顯示的名稱，可留空。",
    },
    "mail.google.authorizeEndpoint": {
      label: "Google 登入位址",
      description: "Google OAuth 授權端點。僅在使用特定國家或地區的雲端服務或自有轉送服務時變更。",
    },
    "mail.google.tokenEndpoint": {
      label: "Google 權杖位址",
      description: "Google OAuth 權杖端點。僅在使用特定國家或地區的雲端服務或自有轉送服務時變更。",
    },
    "mail.google.revokeEndpoint": {
      label: "Google 權杖撤銷位址",
      description: "Google OAuth 權杖撤銷端點。僅在使用特定國家或地區的雲端服務或自有轉送服務時變更。",
    },
    "mail.google.apiEndpoint": {
      label: "Gmail API 位址",
      description: "Gmail API 的服務端點。僅在使用特定國家或地區的雲端服務或自有轉送服務時變更。",
    },
    "mail.microsoft.loginEndpoint": {
      label: "Microsoft 登入位址",
      description: "Microsoft Entra 登入位址，不含租用戶部分。僅在使用特定國家或地區的雲端服務或自有轉送服務時變更。",
    },
    "mail.microsoft.graphEndpoint": {
      label: "Microsoft Graph 位址",
      description: "Microsoft Graph 的服務端點。僅在使用特定國家或地區的雲端服務或自有轉送服務時變更。",
    },
    "mail.undoSendSeconds": {
      label: "取消傳送郵件的期限",
      description: "郵件送出前的等候時間。成員可自行設定，否則使用此預設值。",
      options: { "5": "5 秒", "10": "10 秒", "15": "15 秒", "20": "20 秒", "30": "30 秒" },
    },
  },
  "zh-HK": {
    "mail.external.inbound": {
      label: "外來電郵",
      description: "可選擇只限內部、只允許回覆已傳送的電郵、允許指定網域或接受所有外來電郵。",
      options: { "internal": "只限內部", "replies": "只允許回覆", "domains": "指定網域", "all": "所有寄件者" },
    },
    "mail.external.domains": {
      label: "允許的寄件者網域",
      description: "選用指定網域時，來信的寄件者網域須與清單中的網域完全相符。",
    },
    "mail.external.outbound": {
      label: "傳送外部電郵",
      description: "允許此寄件者傳送電郵至機構以外。",
    },
    "mail.selfHosted": {
      label: "自託管電郵服務",
      description: "使用機構自設的原生電郵伺服器。關閉後工作區不會連接此伺服器，成員仍可按政策連接外部郵箱。",
    },
    "mail.native.mode": {
      label: "電郵伺服器",
      description: "可關閉服務、在工作區主機上執行只限 openworkspace.test 示範網域的本機測試（ows add mail --test），或透過 Unix 通訊端、HTTP 或 HTTPS 連接 open-workspace-mail。",
      options: { "off": "關閉", "test": "本機測試", "connected": "連接電郵服務" },
    },
    "mail.native.url": {
      label: "電郵伺服器地址",
      description: "工作區連接 open-workspace-mail 的地址，例如 unix:///var/run/open-workspace-mail.sock、測試用的 http://127.0.0.1:8026 或叢集中的 https://mail-internal.example.com。",
    },
    "mail.native.secret": {
      label: "電郵伺服器內部密鑰",
      description: "用於呼叫 open-workspace-mail 內部 API 的共用 Bearer 密鑰。加密儲存在伺服器上，不會出現在網頁或記錄中。",
    },
    "mail.import.personal": {
      label: "允許成員匯入自己的電郵",
      description: "允許成員登入來源郵箱，將電郵複製到機構指派的個人郵箱。仍須遵守 IMAP 伺服器允許清單和資料存放地區政策。",
    },
    "mail.import.url": {
      label: "專用電郵匯入服務",
      description: "此部署信任的電郵遷移服務。匯入時工作區會將郵箱憑證交給此服務。非回送地址須使用 HTTPS。",
    },
    "mail.import.secret": {
      label: "電郵匯入服務憑證",
      description: "此部署與專用匯入服務共用的憑證，加密儲存在工作區伺服器上。",
    },
    "mail.sync.mode": {
      label: "同步模式",
      description: "智能同步會在背景檢查個人工作郵箱。按需同步只會在使用電郵時檢查。",
      options: { "smart": "智能同步", "onDemand": "按需要同步" },
    },
    "mail.sync.days": {
      label: "暫存近期電郵",
      description: "容量有限的記憶體快取只保留近期摘要和開啟過的電郵。仍可搜尋較舊的電郵。",
      options: { "7": "7 天", "30": "30 天", "90": "90 天" },
    },
    "mail.sync.background": {
      label: "關閉「郵件」時仍接收通知",
      description: "關閉電郵後仍可收到新電郵通知，並依照個人通知偏好設定。",
    },
    "mail.externalAccounts.allowed": {
      label: "允許外部電郵帳戶",
      description: "允許成員連接及同步個人外部郵箱（Gmail、Microsoft 365 和 IMAP/SMTP）。關閉後，整個機構均無法新增外部連接，或讀取、同步及傳送外部電郵。",
    },
    "mail.connect.providers": {
      label: "可連接的郵箱類型",
      description: "可選 gmail（Gmail）、microsoft（Microsoft 365）或 imap（透過 IMAP 和 SMTP 連接）。首兩項還須在下方設定機構的應用程式。",
    },
    "mail.imap.preset": {
      label: "建議的電郵伺服器",
      description: "設定電郵時向成員建議的 IMAP 和 SMTP 主機、連接埠及加密方式。兩部伺服器均須在允許清單中。",
    },
    "mail.imap.servers": {
      label: "允許的 IMAP 和 SMTP 伺服器",
      description: "輸入 IMAP 和 SMTP 主機名稱（如 imap.example.com）或網域萬用字元（如 *.example.com）。清單預設為空，未列出的伺服器無法連接。",
    },
    "mail.google.clientId": {
      label: "Google 應用程式用戶端 ID",
      description: "機構在 Google 註冊的內部網頁應用程式的 OAuth 用戶端 ID。內部應用程式毋須審核 Gmail 受限制的範圍。請使用「管理控制台 › 應用程式 › 郵件」顯示的重新導向 URI。",
    },
    "mail.google.clientSecret": {
      label: "Google 應用程式用戶端密鑰",
      description: "此應用程式的用戶端密鑰。加密儲存在伺服器上，不會出現在網頁或記錄中。",
    },
    "mail.microsoft.clientId": {
      label: "Microsoft 應用程式用戶端 ID",
      description: "機構在 Microsoft Entra 註冊的應用程式（用戶端）ID。管理員須同意委派權限 Mail.ReadWrite, Mail.Send, Mail.ReadWrite.Shared, Mail.Send.Shared, User.Read。請使用「管理控制台 › 應用程式 › 郵件」顯示的重新導向 URI。",
    },
    "mail.microsoft.tenant": {
      label: "Microsoft 租用戶",
      description: "允許登入的 Microsoft Entra 租用戶 ID 或網域。輸入 organizations 即可允許任何工作帳戶。",
    },
    "mail.microsoft.clientSecret": {
      label: "Microsoft 應用程式用戶端密鑰",
      description: "此應用程式的用戶端密鑰。加密儲存在伺服器上，不會出現在網頁或記錄中。",
    },
    "mail.google.serviceAccount": {
      label: "委派郵箱的 Google 服務帳戶密鑰",
      description: "請提供服務帳戶的 JSON 密鑰。Google Workspace 管理員須在安全性設定的 API 控制項中為 https://www.googleapis.com/auth/gmail.modify 授予全網域委派。工作區會向 Google 確認 Gmail 委派已獲接受，再只代表該用戶存取郵箱。未設定時不提供委派郵箱。加密儲存在伺服器上，不會出現在網頁或記錄中。",
    },
    "mail.microsoft.sharedMailboxes": {
      label: "可搜尋的 Microsoft 365 共用郵箱",
      description: "輸入地址或「名稱 <地址>」。Microsoft Graph 不提供共用郵箱清單，工作區會以成員身分逐一查詢 Microsoft 365，只顯示有權開啟的郵箱。未列出的郵箱仍可用地址開啟。",
    },
    "mail.imap.oauth.authorizeEndpoint": {
      label: "IMAP 伺服器的 OAuth 登入地址",
      description: "機構的 IMAP 和 SMTP 伺服器使用的 OAuth 2.0 授權端點，例如 https://sso.example.com/oauth2/authorize。配合權杖地址和用戶端 ID，成員可在此登入，毋須應用程式密碼。伺服器登入使用 OAUTHBEARER (RFC 7628) 或 XOAUTH2。請使用 HTTPS 或本機地址。",
    },
    "mail.imap.oauth.tokenEndpoint": {
      label: "IMAP 伺服器的 OAuth 權杖地址",
      description: "同一授權伺服器的 OAuth 2.0 權杖端點。請使用 HTTPS 或本機地址。",
    },
    "mail.imap.oauth.clientId": {
      label: "IMAP 伺服器的 OAuth 用戶端 ID",
      description: "機構在此授權伺服器註冊的應用程式用戶端 ID。請使用「管理控制台 › 應用程式 › 郵件」顯示的重新導向 URI。",
    },
    "mail.imap.oauth.clientSecret": {
      label: "IMAP 伺服器的 OAuth 用戶端密鑰",
      description: "請輸入此應用程式的用戶端密鑰（如有）。加密儲存在伺服器上，不會出現在網頁或記錄中。",
    },
    "mail.imap.oauth.scope": {
      label: "IMAP 伺服器的 OAuth 範圍",
      description: "使用權杖登入 IMAP 和 SMTP 所需的範圍，以空格分隔。例如 Gmail 使用 https://mail.google.com/，Exchange Online 使用 https://outlook.office.com/IMAP.AccessAsUser.All https://outlook.office.com/SMTP.Send offline_access。如伺服器要求明確申請更新權杖，請加入 offline_access。",
    },
    "mail.google.region": {
      label: "Gmail 資料區域",
      description: "請填寫「管理控制台 › 帳戶 › 資料區域」中對應的 Gmail (Google Workspace) 電郵儲存區域。留空表示未申報，此時限制電郵儲存區域的政策會阻止連接。",
    },
    "mail.microsoft.region": {
      label: "Microsoft 365 資料區域",
      description: "請填寫「管理控制台 › 帳戶 › 資料區域」中對應的 Exchange Online (Microsoft 365) 電郵儲存區域。留空表示未申報，此時限制電郵儲存區域的政策會阻止連接。",
    },
    "mail.imap.region": {
      label: "IMAP 資料區域",
      description: "請填寫「管理控制台 › 帳戶 › 資料區域」中對應的 IMAP 電郵儲存區域。留空表示未申報，此時限制電郵儲存區域的政策會阻止連接。",
    },
    "mail.delivery.retentionDays": {
      label: "投遞記錄保留日數",
      description: "保留機構電郵伺服器對每位收件者的投遞結果，預設 90 日，可設為 7 日至 2 年。記錄不含主旨、內文或附件，到期後會隨傳送記錄一併刪除。",
    },
    "mail.imapEnabled": {
      label: "允許外部 IMAP 用戶端",
      description: "允許成員透過 IMAP 外部用戶端（Thunderbird、Apple Mail）存取機構郵箱。關閉時不允許存取或簽發相關憑證。",
    },
    "mail.popEnabled": {
      label: "允許外部 POP 用戶端",
      description: "允許成員透過 POP3 外部用戶端存取機構郵箱。預設關閉。關閉時不允許存取或簽發相關憑證。",
    },
    "mail.security.spamFilterEnabled": {
      label: "篩選垃圾郵件",
      description: "按機構的垃圾電郵門檻檢查來信，將標記的電郵移至垃圾電郵匣或隔離區。",
    },
    "mail.security.spamThreshold": {
      label: "垃圾郵件門檻（1–20）",
      description: "來信評分達到或超過此值時會標記為垃圾電郵。範圍 1 至 20，預設為 5。",
    },
    "mail.security.spamAction": {
      label: "垃圾郵件處理方式",
      description: "將標記的來信移至垃圾電郵匣、隔離或於投遞時拒收。",
      options: { "spam": "傳遞至「垃圾郵件」", "quarantine": "隔離至「垃圾郵件」", "reject": "拒收電郵" },
    },
    "mail.security.virusScanEnabled": {
      label: "封鎖受感染的電郵及附件",
      description: "掃描收發電郵及附件中的惡意軟件特徵（包括 EICAR），阻止投遞受感染的電郵。",
    },
    "mail.security.blockExecutableAttachments": {
      label: "封鎖可執行檔案附件",
      description: "封鎖收發電郵中副檔名為可執行檔案的附件（.exe, .bat, .cmd, .scr, .pif, .com, .vbs）。",
    },
    "mail.legalSignature": {
      label: "強制附加法律聲明",
      description: "自動在所有外發電郵的純文字及 HTML 內文末尾加入機構的法律聲明。寄件者無法移除。",
    },
    "mail.attachments.maxOutboundBytes": {
      label: "外發電郵附件大小上限（位元組）",
      description: "每封外發電郵的附件總大小上限。與 Google Workspace 一樣，預設為 25 MB（26,214,400 位元組）。",
    },
    "mail.attachments.maxInboundBytes": {
      label: "來信附件大小上限（位元組）",
      description: "每封來信的附件總大小上限。與 Google Workspace 一樣，預設為 50 MB（52,428,800 位元組）。",
    },
    "mail.gateway.enabled": {
      label: "機構外發電郵閘道",
      description: "透過指定的 SMTP 轉送閘道傳送機構電郵。",
    },
    "mail.gateway.relayDomains": {
      label: "透過 SMTP 轉送投遞的託管網域",
      description: "OWS 電郵會透過外發轉送服務投遞至完全相符的收件者網域，其他託管網域仍在本機投遞。",
    },
    "mail.gateway.host": {
      label: "外發閘道主機",
      description: "機構 SMTP 轉送閘道的主機名稱，例如 smtp-relay.example.com。",
    },
    "mail.gateway.port": {
      label: "外發閘道連接埠",
      description: "外發閘道的 SMTP 連接埠。STARTTLS 使用 587，TLS 使用 465。",
    },
    "mail.gateway.security": {
      label: "外發閘道保安設定",
      description: "外發 SMTP 閘道可選 STARTTLS 或 TLS。只限本機回送測試可不加密。",
      options: { "starttls": "STARTTLS", "tls": "TLS", "none": "不加密" },
    },
    "mail.gateway.user": {
      label: "外發閘道用戶名稱",
      description: "登入外發 SMTP 閘道的用戶名稱，可留空。",
    },
    "mail.gateway.secret": {
      label: "外發閘道密碼",
      description: "登入外發 SMTP 閘道的密碼，可留空。加密儲存在伺服器上。",
    },
    "mail.gateway.from": {
      label: "外發閘道寄件者地址",
      description: "閘道轉送外部電郵時用於 MAIL FROM 和 From 的已驗證地址（如 no-reply@example.com）。留空則沿用各郵箱的地址。",
    },
    "mail.gateway.fromName": {
      label: "外發閘道寄件者名稱",
      description: "與外發閘道寄件者地址一同顯示的名稱，可留空。",
    },
    "mail.google.authorizeEndpoint": {
      label: "Google 登入地址",
      description: "Google OAuth 授權端點。僅在使用特定國家或地區的雲端服務或自設轉送服務時更改。",
    },
    "mail.google.tokenEndpoint": {
      label: "Google 權杖地址",
      description: "Google OAuth 權杖端點。僅在使用特定國家或地區的雲端服務或自設轉送服務時更改。",
    },
    "mail.google.revokeEndpoint": {
      label: "Google 權杖撤銷地址",
      description: "Google OAuth 權杖撤銷端點。僅在使用特定國家或地區的雲端服務或自設轉送服務時更改。",
    },
    "mail.google.apiEndpoint": {
      label: "Gmail API 地址",
      description: "Gmail API 的服務端點。僅在使用特定國家或地區的雲端服務或自設轉送服務時更改。",
    },
    "mail.microsoft.loginEndpoint": {
      label: "Microsoft 登入地址",
      description: "Microsoft Entra 登入地址，不包括租用戶部分。僅在使用特定國家或地區的雲端服務或自設轉送服務時更改。",
    },
    "mail.microsoft.graphEndpoint": {
      label: "Microsoft Graph 地址",
      description: "Microsoft Graph 的服務端點。僅在使用特定國家或地區的雲端服務或自設轉送服務時更改。",
    },
    "mail.undoSendSeconds": {
      label: "取消傳送電郵的時限",
      description: "電郵送出前的等候時間。成員可自行設定，否則使用此預設值。",
      options: { "5": "5 秒", "10": "10 秒", "15": "15 秒", "20": "20 秒", "30": "30 秒" },
    },
  },
  "ja-JP": {
    "mail.external.inbound": {
      label: "外部からのメール受信",
      description: "組織内のみ、送信済みメールへの返信のみ、指定ドメイン、すべての外部送信者から選びます。",
      options: { "internal": "組織内のみ", "replies": "返信のみ", "domains": "指定ドメイン", "all": "すべての送信者" },
    },
    "mail.external.domains": {
      label: "許可する送信者ドメイン",
      description: "ドメインを指定した場合、受信するメールの送信者ドメインは一覧と完全に一致する必要があります。",
    },
    "mail.external.outbound": {
      label: "外部へのメール送信",
      description: "この送信者に組織外へのメール送信を許可します。",
    },
    "mail.selfHosted": {
      label: "セルフホストのメール",
      description: "組織独自の標準メールサーバーを使用します。オフにすると接続を停止しますが、ポリシーに従い外部メールボックスを引き続き接続できます。",
    },
    "mail.native.mode": {
      label: "メールサーバー",
      description: "オフ、ワークスペースのホストでのデモドメイン openworkspace.test 専用ローカルテスト（ows add mail --test）、または Unix ソケット、HTTP、HTTPS 経由の open-workspace-mail への接続を選びます。",
      options: { "off": "オフ", "test": "ローカルテスト", "connected": "メールサービスに接続" },
    },
    "mail.native.url": {
      label: "メールサーバーのアドレス",
      description: "ワークスペースから open-workspace-mail に接続するアドレスです。例は unix:///var/run/open-workspace-mail.sock、テスト用の http://127.0.0.1:8026、クラスター内の https://mail-internal.example.com です。",
    },
    "mail.native.secret": {
      label: "メールサーバーの内部シークレット",
      description: "open-workspace-mail の内部 API 呼び出し用の共有 Bearer シークレットです。サーバー上で暗号化して保存し、画面やログには表示しません。",
    },
    "mail.import.personal": {
      label: "メンバーによる自分のメールのインポートを許可",
      description: "メンバーが移行元にログインし、組織から割り当てられた個人用メールボックスにメールをコピーできます。IMAP サーバーの許可リストとデータ所在地ポリシーは引き続き適用されます。",
    },
    "mail.import.url": {
      label: "専用メールインポートワーカー",
      description: "この環境で信頼するメール移行ワーカーです。実行時にメールボックスの認証情報が渡されます。ループバック以外では HTTPS が必要です。",
    },
    "mail.import.secret": {
      label: "メールインポートワーカーの認証情報",
      description: "この環境と専用インポートワーカーで共有する認証情報です。ワークスペースのサーバーに暗号化して保存します。",
    },
    "mail.sync.mode": {
      label: "同期モード",
      description: "スマート同期は個人の仕事用受信トレイをバックグラウンドで確認します。オンデマンドではメールの使用中のみ確認します。",
      options: { "smart": "スマート同期", "onDemand": "オンデマンド" },
    },
    "mail.sync.days": {
      label: "最近のメールをキャッシュ",
      description: "容量制限のあるメモリキャッシュに最近の概要と開いたメールだけを保存します。古いメールも検索できます。",
      options: { "7": "7 日", "30": "30 日", "90": "90 日" },
    },
    "mail.sync.background": {
      label: "メールを閉じていても通知する",
      description: "メールを閉じた後も個人の通知設定に従って新着メールを通知します。",
    },
    "mail.externalAccounts.allowed": {
      label: "外部メールアカウントを許可",
      description: "個人の外部メールボックス（Gmail、Microsoft 365、IMAP/SMTP）の接続と同期を許可します。オフにすると組織全体で新規接続と外部メールの閲覧、同期、送信ができなくなります。",
    },
    "mail.connect.providers": {
      label: "接続できるメールボックス",
      description: "gmail (Gmail), microsoft (Microsoft 365), imap (IMAP/SMTP) から選びます。最初の 2 つは以下で組織のアプリの設定も必要です。",
    },
    "mail.imap.preset": {
      label: "推奨メールサーバー",
      description: "メール設定時に提案する IMAP と SMTP のホスト、ポート、暗号化方式です。両サーバーとも許可リストに登録してください。",
    },
    "mail.imap.servers": {
      label: "許可する IMAP と SMTP サーバー",
      description: "IMAP と SMTP のホスト名（imap.example.com など）またはドメイン全体（*.example.com など）を指定します。既定は空で、一覧にないサーバーには接続できません。",
    },
    "mail.google.clientId": {
      label: "Google アプリのクライアント ID",
      description: "組織が Google に登録した内部ウェブアプリの OAuth クライアント ID です。内部アプリなら Gmail の制限付きスコープの審査は不要です。「管理コンソール › アプリ › メール」に表示されるリダイレクト URI を使用してください。",
    },
    "mail.google.clientSecret": {
      label: "Google アプリのクライアントシークレット",
      description: "このアプリのクライアントシークレットです。サーバー上で暗号化して保存し、画面やログには表示しません。",
    },
    "mail.microsoft.clientId": {
      label: "Microsoft アプリのクライアント ID",
      description: "組織が Microsoft Entra に登録したアプリケーション（クライアント）ID です。委任されたアクセス許可 Mail.ReadWrite, Mail.Send, Mail.ReadWrite.Shared, Mail.Send.Shared, User.Read には管理者の同意が必要です。「管理コンソール › アプリ › メール」に表示されるリダイレクト URI を使用してください。",
    },
    "mail.microsoft.tenant": {
      label: "Microsoft テナント",
      description: "ログインを許可する Microsoft Entra テナントの ID またはドメインです。すべての職場アカウントを許可するには organizations を入力します。",
    },
    "mail.microsoft.clientSecret": {
      label: "Microsoft アプリのクライアントシークレット",
      description: "このアプリのクライアントシークレットです。サーバー上で暗号化して保存し、画面やログには表示しません。",
    },
    "mail.google.serviceAccount": {
      label: "委任メールボックス用の Google サービスアカウントキー",
      description: "サービスアカウントの JSON キーです。Google Workspace 管理者がセキュリティの API 制御で https://www.googleapis.com/auth/gmail.modify にドメイン全体の委任を許可する必要があります。Google に Gmail の委任の承認を確認し、本人に代わってのみアクセスします。未設定では委任メールボックスは使えません。サーバー上で暗号化して保存し、画面やログには表示しません。",
    },
    "mail.microsoft.sharedMailboxes": {
      label: "検索可能な Microsoft 365 共有メールボックス",
      description: "アドレスまたは「名前 <アドレス>」を入力します。Microsoft Graph は共有メールボックスを列挙しないため、本人のアカウントで Microsoft 365 に個別に照会し、開けるものだけを表示します。一覧にないものもアドレスで開けます。",
    },
    "mail.imap.oauth.authorizeEndpoint": {
      label: "IMAP サーバーの OAuth ログインアドレス",
      description: "組織の IMAP と SMTP の OAuth 2.0 認可エンドポイント（例 https://sso.example.com/oauth2/authorize）です。トークンのアドレスとクライアント ID を設定すると、アプリパスワードなしでここからログインし、サーバーでは OAUTHBEARER (RFC 7628) または XOAUTH2 を使います。HTTPS またはこのマシンのアドレスを使用します。",
    },
    "mail.imap.oauth.tokenEndpoint": {
      label: "IMAP サーバーの OAuth トークンアドレス",
      description: "同じ認可サーバーの OAuth 2.0 トークンエンドポイントです。HTTPS またはこのマシンのアドレスを使用します。",
    },
    "mail.imap.oauth.clientId": {
      label: "IMAP サーバーの OAuth クライアント ID",
      description: "この認可サーバーに組織が登録したアプリのクライアント ID です。「管理コンソール › アプリ › メール」に表示されるリダイレクト URI を使用してください。",
    },
    "mail.imap.oauth.clientSecret": {
      label: "IMAP サーバーの OAuth クライアントシークレット",
      description: "このアプリにクライアントシークレットがある場合に入力します。サーバー上で暗号化して保存し、画面やログには表示しません。",
    },
    "mail.imap.oauth.scope": {
      label: "IMAP サーバーの OAuth スコープ",
      description: "IMAP と SMTP のトークン認証に必要なスコープをスペースで区切ります。例は Gmail (https://mail.google.com/), Exchange Online (https://outlook.office.com/IMAP.AccessAsUser.All https://outlook.office.com/SMTP.Send offline_access) です。更新トークンの明示的な要求が必要な場合は offline_access を含めます。",
    },
    "mail.google.region": {
      label: "Gmail のデータリージョン",
      description: "「管理コンソール › アカウント › データ リージョン」で Gmail (Google Workspace) のメール保存先に該当するリージョンを指定します。空欄は未申告となり、保存先を制限するポリシーがある場合は接続できません。",
    },
    "mail.microsoft.region": {
      label: "Microsoft 365 のデータリージョン",
      description: "「管理コンソール › アカウント › データ リージョン」で Exchange Online (Microsoft 365) のメール保存先に該当するリージョンを指定します。空欄は未申告となり、保存先を制限するポリシーがある場合は接続できません。",
    },
    "mail.imap.region": {
      label: "IMAP のデータリージョン",
      description: "「管理コンソール › アカウント › データ リージョン」で IMAP のメール保存先に該当するリージョンを指定します。空欄は未申告となり、保存先を制限するポリシーがある場合は接続できません。",
    },
    "mail.delivery.retentionDays": {
      label: "配信記録の保存日数",
      description: "組織のメールサーバーからの宛先ごとの配信結果を保存します。既定は 90 日で、7 日～2 年に設定できます。件名、本文、添付ファイルは含まず、期限後は送信記録とともに削除されます。",
    },
    "mail.imapEnabled": {
      label: "外部 IMAP クライアントを許可",
      description: "外部 IMAP クライアント（Thunderbird、Apple Mail）で組織のメールボックスに接続できます。オフの場合はアクセスも認証情報の発行もできません。",
    },
    "mail.popEnabled": {
      label: "外部 POP クライアントを許可",
      description: "外部 POP3 クライアントで組織のメールボックスに接続できます。既定はオフです。オフの場合はアクセスも認証情報の発行もできません。",
    },
    "mail.security.spamFilterEnabled": {
      label: "迷惑メールをフィルタリング",
      description: "組織の迷惑メール判定基準で受信メールを確認し、該当するメールを迷惑メールフォルダまたは隔離領域に移します。",
    },
    "mail.security.spamThreshold": {
      label: "迷惑メールの判定しきい値（1～20）",
      description: "この値以上のスコアの受信メールを迷惑メールと判定します。1～20 で指定し、既定は 5 です。",
    },
    "mail.security.spamAction": {
      label: "迷惑メールの処理",
      description: "迷惑メールと判定した受信メールを迷惑メールフォルダに移すか、隔離するか、配信時に拒否します。",
      options: { "spam": "迷惑メールに配信", "quarantine": "迷惑メールに隔離", "reject": "メールを拒否" },
    },
    "mail.security.virusScanEnabled": {
      label: "感染したメールと添付ファイルをブロック",
      description: "送受信メールと添付ファイルでマルウェアのシグネチャ（EICAR を含む）を検査し、感染したメールの配信を防ぎます。",
    },
    "mail.security.blockExecutableAttachments": {
      label: "実行可能な添付ファイルをブロック",
      description: "送受信するメールで実行可能な拡張子（.exe, .bat, .cmd, .scr, .pif, .com, .vbs）の添付ファイルをブロックします。",
    },
    "mail.legalSignature": {
      label: "必須の法的通知",
      description: "すべての送信メールのプレーンテキストと HTML の末尾に組織の免責事項を自動追加します。送信者は削除できません。",
    },
    "mail.attachments.maxOutboundBytes": {
      label: "送信メールの添付ファイルの上限（バイト）",
      description: "送信メール 1 通あたりの添付ファイルの合計サイズ上限です。Google Workspace と同じく既定は 25 MB（26,214,400 バイト）です。",
    },
    "mail.attachments.maxInboundBytes": {
      label: "受信メールの添付ファイルの上限（バイト）",
      description: "受信メール 1 通あたりの添付ファイルの合計サイズ上限です。Google Workspace と同じく既定は 50 MB（52,428,800 バイト）です。",
    },
    "mail.gateway.enabled": {
      label: "組織の送信メールゲートウェイ",
      description: "組織の送信メールを設定した SMTP リレーゲートウェイ経由で送信します。",
    },
    "mail.gateway.relayDomains": {
      label: "SMTP リレーで配信するホスト対象ドメイン",
      description: "OWS メールでは受信者のドメインが完全一致する場合に送信リレーを使用します。他のホスト対象ドメインはローカル配信のままです。",
    },
    "mail.gateway.host": {
      label: "送信ゲートウェイのホスト",
      description: "組織の SMTP リレーゲートウェイのホスト名です。例は smtp-relay.example.com です。",
    },
    "mail.gateway.port": {
      label: "送信ゲートウェイのポート",
      description: "送信ゲートウェイの SMTP ポートです。STARTTLS は 587、TLS は 465 を使用します。",
    },
    "mail.gateway.security": {
      label: "送信ゲートウェイのセキュリティ",
      description: "送信 SMTP ゲートウェイには STARTTLS または TLS を選びます。暗号化なしはループバックテスト専用です。",
      options: { "starttls": "STARTTLS", "tls": "TLS", "none": "暗号化なし" },
    },
    "mail.gateway.user": {
      label: "送信ゲートウェイのユーザー名",
      description: "送信 SMTP ゲートウェイで認証するユーザー名です（任意）。",
    },
    "mail.gateway.secret": {
      label: "送信ゲートウェイのパスワード",
      description: "送信 SMTP ゲートウェイで認証するパスワードです（任意）。サーバー上で暗号化して保存します。",
    },
    "mail.gateway.from": {
      label: "送信ゲートウェイの送信元アドレス",
      description: "外部への中継時に MAIL FROM と From に使用する確認済みアドレス（例 no-reply@example.com）です。空欄の場合は各メールボックスのアドレスを維持します。",
    },
    "mail.gateway.fromName": {
      label: "送信ゲートウェイの送信者名",
      description: "送信ゲートウェイの送信元アドレスとともに表示する名前です（任意）。",
    },
    "mail.google.authorizeEndpoint": {
      label: "Google ログインアドレス",
      description: "Google の OAuth 認可エンドポイントです。国別クラウドまたは独自のリレーを使用する場合のみ変更します。",
    },
    "mail.google.tokenEndpoint": {
      label: "Google トークンアドレス",
      description: "Google の OAuth トークンエンドポイントです。国別クラウドまたは独自のリレーを使用する場合のみ変更します。",
    },
    "mail.google.revokeEndpoint": {
      label: "Google トークンの取り消しアドレス",
      description: "Google の OAuth トークン取り消しエンドポイントです。国別クラウドまたは独自のリレーを使用する場合のみ変更します。",
    },
    "mail.google.apiEndpoint": {
      label: "Gmail API のアドレス",
      description: "Gmail API のエンドポイントです。国別クラウドまたは独自のリレーを使用する場合のみ変更します。",
    },
    "mail.microsoft.loginEndpoint": {
      label: "Microsoft ログインアドレス",
      description: "テナント部分を除いた Microsoft Entra のログインアドレスです。国別クラウドまたは独自のリレーを使用する場合のみ変更します。",
    },
    "mail.microsoft.graphEndpoint": {
      label: "Microsoft Graph のアドレス",
      description: "Microsoft Graph のエンドポイントです。国別クラウドまたは独自のリレーを使用する場合のみ変更します。",
    },
    "mail.undoSendSeconds": {
      label: "メール送信を取り消せる時間",
      description: "メールを送信するまでの待ち時間です。各メンバーが自分で設定するまではこの既定値を使います。",
      options: { "5": "5 秒", "10": "10 秒", "15": "15 秒", "20": "20 秒", "30": "30 秒" },
    },
  },
  "ko-KR": {
    "mail.external.inbound": {
      label: "외부 메일 수신",
      description: "내부 메일만, 보낸 메일에 대한 답장만, 지정 도메인 또는 모든 외부 발신자 중에서 선택합니다.",
      options: { "internal": "내부만", "replies": "답장만", "domains": "지정 도메인", "all": "모든 발신자" },
    },
    "mail.external.domains": {
      label: "허용된 발신자 도메인",
      description: "도메인을 지정하면 수신 메일의 발신자 도메인이 목록과 정확히 일치해야 합니다.",
    },
    "mail.external.outbound": {
      label: "외부 메일 발송",
      description: "이 발신자가 조직 외부로 메일을 보내도록 허용합니다.",
    },
    "mail.selfHosted": {
      label: "자체 호스팅 메일",
      description: "조직 자체 메일 서버를 사용합니다. 끄면 워크스페이스는 이 서버에 연결하지 않으며 구성원은 정책에 따라 외부 사서함을 계속 연결할 수 있습니다.",
    },
    "mail.native.mode": {
      label: "메일 서버",
      description: "끄거나 워크스페이스 호스트에서 데모 도메인 openworkspace.test 전용 로컬 테스트(ows add mail --test)를 실행하거나 Unix 소켓, HTTP 또는 HTTPS로 open-workspace-mail에 연결합니다.",
      options: { "off": "사용 안 함", "test": "로컬 테스트", "connected": "메일 서비스에 연결" },
    },
    "mail.native.url": {
      label: "메일 서버 주소",
      description: "워크스페이스가 open-workspace-mail에 연결할 주소입니다. 예를 들어 unix:///var/run/open-workspace-mail.sock, 테스트용 http://127.0.0.1:8026 또는 클러스터용 https://mail-internal.example.com 등을 사용합니다.",
    },
    "mail.native.secret": {
      label: "메일 서버 내부 보안 비밀",
      description: "open-workspace-mail 내부 API 호출에 쓰는 공유 Bearer 비밀 값입니다. 서버에 암호화해 저장하며 페이지나 로그에 노출하지 않습니다.",
    },
    "mail.import.personal": {
      label: "구성원의 본인 메일 가져오기 허용",
      description: "구성원이 원본 계정에 로그인해 조직이 할당한 개인 사서함으로 메일을 복사할 수 있습니다. IMAP 서버 허용 목록과 데이터 저장 위치 정책은 계속 적용됩니다.",
    },
    "mail.import.url": {
      label: "전용 메일 가져오기 작업자",
      description: "이 배포에서 신뢰하는 메일 이전 작업자입니다. 실행 시 워크스페이스가 사서함 인증 정보를 전달합니다. 루프백이 아니면 HTTPS가 필요합니다.",
    },
    "mail.import.secret": {
      label: "메일 가져오기 작업자 인증 정보",
      description: "이 배포와 전용 가져오기 작업자가 공유하는 인증 정보입니다. 워크스페이스 서버에 암호화해 저장합니다.",
    },
    "mail.sync.mode": {
      label: "동기화 모드",
      description: "스마트 동기화는 개인 업무용 받은편지함을 백그라운드에서 확인합니다. 주문형은 메일 사용 중에만 확인합니다.",
      options: { "smart": "스마트 동기화", "onDemand": "필요할 때" },
    },
    "mail.sync.days": {
      label: "최근 메일 캐시",
      description: "용량이 제한된 메모리 캐시에 최근 요약과 열어 본 메일만 저장합니다. 이전 메일도 검색할 수 있습니다.",
      options: { "7": "7일", "30": "30일", "90": "90일" },
    },
    "mail.sync.background": {
      label: "메일이 닫혀 있을 때도 알림 받기",
      description: "메일을 닫은 후에도 개인 알림 설정에 따라 새 메일을 알립니다.",
    },
    "mail.externalAccounts.allowed": {
      label: "외부 메일 계정 허용",
      description: "개인 외부 사서함(Gmail, Microsoft 365, IMAP/SMTP)의 연결과 동기화를 허용합니다. 끄면 조직 전체에서 새 외부 연결과 외부 메일 읽기, 동기화, 전송이 차단됩니다.",
    },
    "mail.connect.providers": {
      label: "연결 가능한 사서함",
      description: "gmail (Gmail), microsoft (Microsoft 365), imap (IMAP/SMTP) 중에서 선택합니다. 앞의 두 서비스는 아래에서 조직 앱도 설정해야 합니다.",
    },
    "mail.imap.preset": {
      label: "추천 메일 서버",
      description: "메일 설정 시 구성원에게 제안하는 IMAP 및 SMTP 호스트, 포트, 암호화 방식입니다. 두 서버 모두 허용 목록에 있어야 합니다.",
    },
    "mail.imap.servers": {
      label: "허용된 IMAP 및 SMTP 서버",
      description: "IMAP 및 SMTP 호스트 이름(예: imap.example.com) 또는 도메인 와일드카드(예: *.example.com)를 입력하세요. 기본 목록은 비어 있으며 목록에 없는 서버에는 연결할 수 없습니다.",
    },
    "mail.google.clientId": {
      label: "Google 앱 클라이언트 ID",
      description: "조직이 Google에 등록한 내부 웹 앱의 OAuth 클라이언트 ID입니다. 내부 앱은 Gmail 제한 범위 검토가 필요 없습니다. 관리 콘솔 › 앱 › 메일에 표시되는 리디렉션 URI를 사용하세요.",
    },
    "mail.google.clientSecret": {
      label: "Google 앱 클라이언트 보안 비밀",
      description: "이 앱의 클라이언트 보안 비밀입니다. 서버에 암호화해 저장하며 페이지나 로그에 노출하지 않습니다.",
    },
    "mail.microsoft.clientId": {
      label: "Microsoft 앱 클라이언트 ID",
      description: "조직이 Microsoft Entra에 등록한 애플리케이션(클라이언트) ID입니다. 위임된 권한 Mail.ReadWrite, Mail.Send, Mail.ReadWrite.Shared, Mail.Send.Shared, User.Read에 관리자가 동의해야 합니다. 관리 콘솔 › 앱 › 메일에 표시되는 리디렉션 URI를 사용하세요.",
    },
    "mail.microsoft.tenant": {
      label: "Microsoft 테넌트",
      description: "로그인을 허용할 Microsoft Entra 테넌트 ID 또는 도메인입니다. 모든 회사 계정을 허용하려면 organizations를 입력하세요.",
    },
    "mail.microsoft.clientSecret": {
      label: "Microsoft 앱 클라이언트 보안 비밀",
      description: "이 앱의 클라이언트 보안 비밀입니다. 서버에 암호화해 저장하며 페이지나 로그에 노출하지 않습니다.",
    },
    "mail.google.serviceAccount": {
      label: "위임된 사서함용 Google 서비스 계정 키",
      description: "서비스 계정의 JSON 키입니다. Google Workspace 관리자가 보안의 API 제어에서 https://www.googleapis.com/auth/gmail.modify 범위에 도메인 전체 위임을 허용해야 합니다. Google에 Gmail 위임 수락 여부를 확인한 뒤 해당 사용자만 대신해 사서함에 접근합니다. 키가 없으면 위임 사서함을 사용할 수 없습니다. 서버에 암호화해 저장하며 페이지나 로그에 노출하지 않습니다.",
    },
    "mail.microsoft.sharedMailboxes": {
      label: "검색 가능한 Microsoft 365 공유 사서함",
      description: "주소 또는 이름 <주소>를 입력하세요. Microsoft Graph에서 공유 사서함 목록을 제공하지 않아 구성원 계정으로 Microsoft 365에 각각 조회하고 열 수 있는 사서함만 표시합니다. 목록에 없어도 주소로 열 수 있습니다.",
    },
    "mail.imap.oauth.authorizeEndpoint": {
      label: "IMAP 서버 OAuth 로그인 주소",
      description: "조직의 IMAP 및 SMTP 서버용 OAuth 2.0 승인 엔드포인트(예: https://sso.example.com/oauth2/authorize)입니다. 토큰 주소와 클라이언트 ID를 설정하면 앱 비밀번호 없이 여기서 로그인하고 서버에는 OAUTHBEARER (RFC 7628) 또는 XOAUTH2로 로그인합니다. HTTPS 또는 이 컴퓨터의 주소를 사용하세요.",
    },
    "mail.imap.oauth.tokenEndpoint": {
      label: "IMAP 서버 OAuth 토큰 주소",
      description: "같은 승인 서버의 OAuth 2.0 토큰 엔드포인트입니다. HTTPS 또는 이 컴퓨터의 주소를 사용하세요.",
    },
    "mail.imap.oauth.clientId": {
      label: "IMAP 서버 OAuth 클라이언트 ID",
      description: "조직이 이 승인 서버에 등록한 앱의 클라이언트 ID입니다. 관리 콘솔 › 앱 › 메일에 표시되는 리디렉션 URI를 사용하세요.",
    },
    "mail.imap.oauth.clientSecret": {
      label: "IMAP 서버 OAuth 클라이언트 보안 비밀",
      description: "앱에 클라이언트 보안 비밀이 있으면 입력하세요. 서버에 암호화해 저장하며 페이지나 로그에 노출하지 않습니다.",
    },
    "mail.imap.oauth.scope": {
      label: "IMAP 서버 OAuth 범위",
      description: "IMAP 및 SMTP 토큰 로그인에 필요한 범위를 공백으로 구분하세요. 예: Gmail (https://mail.google.com/), Exchange Online (https://outlook.office.com/IMAP.AccessAsUser.All https://outlook.office.com/SMTP.Send offline_access). 서버가 갱신 토큰 요청을 명시하도록 요구하면 offline_access를 포함하세요.",
    },
    "mail.google.region": {
      label: "Gmail 데이터 리전",
      description: "관리 콘솔 › 계정 › 데이터 리전에서 Gmail (Google Workspace) 메일을 저장하는 리전을 지정하세요. 비워 두면 미신고로 간주되어 저장 위치 제한 정책이 있을 때 연결이 차단됩니다.",
    },
    "mail.microsoft.region": {
      label: "Microsoft 365 데이터 리전",
      description: "관리 콘솔 › 계정 › 데이터 리전에서 Exchange Online (Microsoft 365) 메일을 저장하는 리전을 지정하세요. 비워 두면 미신고로 간주되어 저장 위치 제한 정책이 있을 때 연결이 차단됩니다.",
    },
    "mail.imap.region": {
      label: "IMAP 데이터 리전",
      description: "관리 콘솔 › 계정 › 데이터 리전에서 IMAP 메일을 저장하는 리전을 지정하세요. 비워 두면 미신고로 간주되어 저장 위치 제한 정책이 있을 때 연결이 차단됩니다.",
    },
    "mail.delivery.retentionDays": {
      label: "배달 기록 보관 일수",
      description: "조직 메일 서버의 수신자별 배달 결과를 보관합니다. 기본 90일이며 7일부터 2년까지 설정할 수 있습니다. 제목, 본문, 첨부파일은 제외되며 만료 시 전송 기록과 함께 삭제됩니다.",
    },
    "mail.imapEnabled": {
      label: "외부 IMAP 클라이언트 허용",
      description: "외부 IMAP 클라이언트(Thunderbird, Apple Mail)로 조직 사서함에 접근할 수 있습니다. 끄면 접근과 인증 정보 발급을 차단합니다.",
    },
    "mail.popEnabled": {
      label: "외부 POP 클라이언트 허용",
      description: "외부 POP3 클라이언트로 조직 사서함에 접근할 수 있습니다. 기본적으로 꺼져 있습니다. 끄면 접근과 인증 정보 발급을 차단합니다.",
    },
    "mail.security.spamFilterEnabled": {
      label: "스팸 메일 필터링",
      description: "조직의 스팸 기준에 따라 수신 메일을 검사하고 표시된 메일을 스팸함이나 격리함으로 옮깁니다.",
    },
    "mail.security.spamThreshold": {
      label: "스팸 기준점(1~20)",
      description: "수신 메일 점수가 이 값 이상이면 스팸으로 표시합니다. 범위는 1~20이고 기본값은 5입니다.",
    },
    "mail.security.spamAction": {
      label: "스팸 처리 방법",
      description: "스팸으로 표시된 수신 메일을 스팸함으로 옮기거나 격리하거나 배달 시 거부합니다.",
      options: { "spam": "스팸함으로 전송", "quarantine": "스팸함에 격리", "reject": "메일 거부" },
    },
    "mail.security.virusScanEnabled": {
      label: "감염된 메일 및 첨부파일 차단",
      description: "송수신 메일과 첨부파일에서 악성코드 시그니처(EICAR 포함)를 검사하고 감염된 메일의 배달을 차단합니다.",
    },
    "mail.security.blockExecutableAttachments": {
      label: "실행 파일 첨부 차단",
      description: "송수신 메일에서 실행 파일 확장자(.exe, .bat, .cmd, .scr, .pif, .com, .vbs)를 가진 첨부파일을 차단합니다.",
    },
    "mail.legalSignature": {
      label: "필수 법적 고지",
      description: "보내는 모든 메일의 일반 텍스트와 HTML 본문 끝에 조직의 법적 고지문을 자동으로 추가합니다. 발신자는 삭제할 수 없습니다.",
    },
    "mail.attachments.maxOutboundBytes": {
      label: "발신 메일 첨부파일 최대 크기(바이트)",
      description: "발신 메일 한 통에 첨부할 수 있는 파일의 총 크기입니다. Google Workspace처럼 기본값은 25 MB(26,214,400바이트)입니다.",
    },
    "mail.attachments.maxInboundBytes": {
      label: "수신 메일 첨부파일 최대 크기(바이트)",
      description: "수신 메일 한 통에 첨부할 수 있는 파일의 총 크기입니다. Google Workspace처럼 기본값은 50 MB(52,428,800바이트)입니다.",
    },
    "mail.gateway.enabled": {
      label: "조직 발신 메일 게이트웨이",
      description: "설정한 SMTP 릴레이 게이트웨이를 통해 조직 메일을 보냅니다.",
    },
    "mail.gateway.relayDomains": {
      label: "SMTP 릴레이로 배달할 호스팅 도메인",
      description: "OWS 메일에서 수신자 도메인이 정확히 일치하면 발신 릴레이로 배달합니다. 그 외 호스팅 도메인은 로컬로 배달합니다.",
    },
    "mail.gateway.host": {
      label: "발신 게이트웨이 호스트",
      description: "조직의 SMTP 릴레이 게이트웨이 호스트 이름입니다. 예: smtp-relay.example.com",
    },
    "mail.gateway.port": {
      label: "발신 게이트웨이 포트",
      description: "발신 게이트웨이의 SMTP 포트입니다. STARTTLS는 587, TLS는 465를 사용합니다.",
    },
    "mail.gateway.security": {
      label: "발신 게이트웨이 보안",
      description: "발신 SMTP 게이트웨이에 STARTTLS 또는 TLS를 선택하세요. 암호화 안 함은 루프백 테스트에서만 허용됩니다.",
      options: { "starttls": "STARTTLS", "tls": "TLS", "none": "암호화 안 함" },
    },
    "mail.gateway.user": {
      label: "발신 게이트웨이 사용자 이름",
      description: "발신 SMTP 게이트웨이 인증에 사용할 사용자 이름입니다(선택 사항).",
    },
    "mail.gateway.secret": {
      label: "발신 게이트웨이 비밀번호",
      description: "발신 SMTP 게이트웨이 인증용 비밀번호입니다(선택 사항). 서버에 암호화해 저장합니다.",
    },
    "mail.gateway.from": {
      label: "발신 게이트웨이 발신자 주소",
      description: "외부 메일 중계 시 MAIL FROM 및 From에 쓰는 확인된 주소입니다(예: no-reply@example.com). 비우면 각 사서함의 주소를 유지합니다.",
    },
    "mail.gateway.fromName": {
      label: "발신 게이트웨이 발신자 이름",
      description: "발신 게이트웨이의 발신자 주소와 함께 표시할 이름입니다(선택 사항).",
    },
    "mail.google.authorizeEndpoint": {
      label: "Google 로그인 주소",
      description: "Google OAuth 승인 엔드포인트입니다. 국가별 클라우드나 자체 릴레이를 사용할 때만 변경하세요.",
    },
    "mail.google.tokenEndpoint": {
      label: "Google 토큰 주소",
      description: "Google OAuth 토큰 엔드포인트입니다. 국가별 클라우드나 자체 릴레이를 사용할 때만 변경하세요.",
    },
    "mail.google.revokeEndpoint": {
      label: "Google 토큰 취소 주소",
      description: "Google OAuth 토큰 취소 엔드포인트입니다. 국가별 클라우드나 자체 릴레이를 사용할 때만 변경하세요.",
    },
    "mail.google.apiEndpoint": {
      label: "Gmail API 주소",
      description: "Gmail API 엔드포인트입니다. 국가별 클라우드나 자체 릴레이를 사용할 때만 변경하세요.",
    },
    "mail.microsoft.loginEndpoint": {
      label: "Microsoft 로그인 주소",
      description: "테넌트 부분을 제외한 Microsoft Entra 로그인 주소입니다. 국가별 클라우드나 자체 릴레이를 사용할 때만 변경하세요.",
    },
    "mail.microsoft.graphEndpoint": {
      label: "Microsoft Graph 주소",
      description: "Microsoft Graph 엔드포인트입니다. 국가별 클라우드나 자체 릴레이를 사용할 때만 변경하세요.",
    },
    "mail.undoSendSeconds": {
      label: "메일 전송 취소 가능 시간",
      description: "메일을 보내기 전 대기 시간입니다. 구성원이 직접 설정하기 전까지 이 기본값을 사용합니다.",
      options: { "5": "5초", "10": "10초", "15": "15초", "20": "20초", "30": "30초" },
    },
  },
  "fr-FR": {
    "mail.external.inbound": {
      label: "Courrier externe entrant",
      description: "Autorisez uniquement le courrier interne, les réponses aux messages envoyés, certains domaines ou tous les expéditeurs externes.",
      options: { "internal": "Interne uniquement", "replies": "Réponses uniquement", "domains": "Domaines sélectionnés", "all": "Tous les expéditeurs" },
    },
    "mail.external.domains": {
      label: "Domaines d’expéditeurs autorisés",
      description: "Si vous sélectionnez des domaines, celui de l’expéditeur doit correspondre exactement à un domaine de la liste.",
    },
    "mail.external.outbound": {
      label: "Envoi de courrier externe",
      description: "Autorisez cet expéditeur à écrire à l’extérieur de l’organisation.",
    },
    "mail.selfHosted": {
      label: "Messagerie auto-hébergée",
      description: "Utilise le serveur de messagerie natif de l’organisation. Si désactivé, l’espace ne s’y connecte pas. Les membres peuvent toujours associer des boîtes externes selon les règles en vigueur.",
    },
    "mail.native.mode": {
      label: "Serveur de messagerie",
      description: "Désactivez le service, testez sur l’hôte de l’espace uniquement pour le domaine de démonstration openworkspace.test (ows add mail --test) ou connectez open-workspace-mail via un socket Unix, HTTP ou HTTPS.",
      options: { "off": "Désactivé", "test": "Test local", "connected": "Connexion au service de messagerie" },
    },
    "mail.native.url": {
      label: "Adresse du serveur de messagerie",
      description: "Adresse d’accès de l’espace à open-workspace-mail, par exemple unix:///var/run/open-workspace-mail.sock, http://127.0.0.1:8026 en test ou https://mail-internal.example.com en grappe.",
    },
    "mail.native.secret": {
      label: "Secret interne du serveur de messagerie",
      description: "Secret Bearer partagé pour les appels à l’API interne de open-workspace-mail. Le serveur chiffre cette valeur sans jamais l’afficher sur la page ni dans les journaux.",
    },
    "mail.import.personal": {
      label: "Autoriser les membres à importer leur courrier",
      description: "Les membres peuvent se connecter à la boîte source et copier les messages dans leur boîte personnelle attribuée par l’organisation. Les restrictions de serveurs IMAP et de résidence des données restent applicables.",
    },
    "mail.import.url": {
      label: "Service privé d’importation du courrier",
      description: "Service de migration approuvé pour ce déploiement. Il reçoit les identifiants de la boîte lors de l’importation. HTTPS est requis hors boucle locale.",
    },
    "mail.import.secret": {
      label: "Identifiant du service d’importation du courrier",
      description: "Identifiant partagé avec le service privé d’importation pour tout le déploiement, chiffré sur le serveur de l’espace.",
    },
    "mail.sync.mode": {
      label: "Mode de synchronisation",
      description: "La synchronisation intelligente vérifie les boîtes professionnelles personnelles en arrière-plan. À la demande, elle ne vérifie que lorsque la messagerie est ouverte.",
      options: { "smart": "Synchronisation intelligente", "onDemand": "À la demande" },
    },
    "mail.sync.days": {
      label: "Mettre en cache les e-mails récents",
      description: "Seuls les résumés récents et les messages ouverts sont conservés dans le cache mémoire limité. Les anciens messages restent recherchables.",
      options: { "7": "7 jours", "30": "30 jours", "90": "90 jours" },
    },
    "mail.sync.background": {
      label: "Recevoir des notifications quand la Messagerie est fermée",
      description: "Signale les nouveaux messages même lorsque la messagerie est fermée, selon les préférences de chaque membre.",
    },
    "mail.externalAccounts.allowed": {
      label: "Autoriser les comptes de messagerie externes",
      description: "Autorise la connexion et la synchronisation des boîtes externes personnelles (Gmail, Microsoft 365 et IMAP/SMTP). Si désactivé, toute l’organisation perd la possibilité de créer des connexions externes, de lire, de synchroniser et d’envoyer du courrier externe.",
    },
    "mail.connect.providers": {
      label: "Boîtes aux lettres autorisées",
      description: "Choix possibles : gmail (Gmail), microsoft (Microsoft 365), imap (IMAP/SMTP). Les deux premiers nécessitent aussi la configuration de l’application de l’organisation ci-dessous.",
    },
    "mail.imap.preset": {
      label: "Serveurs de messagerie suggérés",
      description: "Hôtes, ports et chiffrement IMAP et SMTP proposés lors de la configuration de la messagerie. Les deux serveurs doivent être autorisés.",
    },
    "mail.imap.servers": {
      label: "Serveurs IMAP et SMTP autorisés",
      description: "Indiquez un hôte IMAP et SMTP (imap.example.com) ou tout un domaine (*.example.com). La liste est vide par défaut. Les serveurs absents sont refusés.",
    },
    "mail.google.clientId": {
      label: "ID client de l’application Google",
      description: "ID client OAuth de l’application Web interne de l’organisation chez Google. Une application interne évite l’examen des champs d’accès restreints de Gmail. Utilisez l’URI de redirection affiché dans « Console d’administration › Applications › Messagerie ».",
    },
    "mail.google.clientSecret": {
      label: "Secret client de l’application Google",
      description: "Secret client de cette application. Le serveur chiffre cette valeur sans jamais l’afficher sur la page ni dans les journaux.",
    },
    "mail.microsoft.clientId": {
      label: "ID client de l’application Microsoft",
      description: "ID d’application (client) enregistré par l’organisation dans Microsoft Entra. Un administrateur doit approuver les autorisations déléguées Mail.ReadWrite, Mail.Send, Mail.ReadWrite.Shared, Mail.Send.Shared, User.Read. Utilisez l’URI de redirection affiché dans « Console d’administration › Applications › Messagerie ».",
    },
    "mail.microsoft.tenant": {
      label: "Locataire Microsoft",
      description: "ID ou domaine du locataire Microsoft Entra autorisé à se connecter. Saisissez organizations pour accepter tout compte professionnel.",
    },
    "mail.microsoft.clientSecret": {
      label: "Secret client de l’application Microsoft",
      description: "Secret client de cette application. Le serveur chiffre cette valeur sans jamais l’afficher sur la page ni dans les journaux.",
    },
    "mail.google.serviceAccount": {
      label: "Clé du compte de service Google pour les boîtes déléguées",
      description: "Clé JSON du compte de service auquel les administrateurs Google Workspace ont délégué https://www.googleapis.com/auth/gmail.modify à l’échelle du domaine dans Sécurité › Commandes des API. L’espace vérifie auprès de Google que la délégation Gmail est acceptée et agit uniquement pour la personne concernée. Sans clé, aucune boîte déléguée n’est proposée. Le serveur chiffre cette valeur sans jamais l’afficher sur la page ni dans les journaux.",
    },
    "mail.microsoft.sharedMailboxes": {
      label: "Boîtes partagées Microsoft 365 visibles dans la recherche",
      description: "Indiquez l’adresse ou Nom <adresse>. Microsoft Graph ne listant pas les boîtes partagées, l’espace interroge Microsoft 365 avec le compte du membre pour chacune et ne montre que celles accessibles. Les autres restent accessibles par adresse.",
    },
    "mail.imap.oauth.authorizeEndpoint": {
      label: "Adresse de connexion OAuth des serveurs IMAP",
      description: "Point d’autorisation OAuth 2.0 des serveurs IMAP et SMTP de l’organisation, par exemple https://sso.example.com/oauth2/authorize. Avec l’adresse du jeton et l’ID client, les membres s’y connectent sans mot de passe d’application. Les serveurs utilisent OAUTHBEARER (RFC 7628) ou XOAUTH2. Utilisez HTTPS ou une adresse locale de cette machine.",
    },
    "mail.imap.oauth.tokenEndpoint": {
      label: "Adresse du jeton OAuth des serveurs IMAP",
      description: "Point de terminaison du jeton OAuth 2.0 du même serveur d’autorisation. Utilisez HTTPS ou une adresse locale de cette machine.",
    },
    "mail.imap.oauth.clientId": {
      label: "ID client OAuth des serveurs IMAP",
      description: "ID client de l’application de l’organisation sur ce serveur d’autorisation. Utilisez l’URI de redirection affiché dans « Console d’administration › Applications › Messagerie ».",
    },
    "mail.imap.oauth.clientSecret": {
      label: "Secret client OAuth des serveurs IMAP",
      description: "Secret client de cette application, le cas échéant. Le serveur chiffre cette valeur sans jamais l’afficher sur la page ni dans les journaux.",
    },
    "mail.imap.oauth.scope": {
      label: "Champs d’accès OAuth des serveurs IMAP",
      description: "Séparez par des espaces les champs d’accès par jeton pour IMAP et SMTP, par exemple Gmail (https://mail.google.com/), Exchange Online (https://outlook.office.com/IMAP.AccessAsUser.All https://outlook.office.com/SMTP.Send offline_access). Ajoutez offline_access si le serveur exige une demande explicite du jeton d’actualisation.",
    },
    "mail.google.region": {
      label: "Région des données Gmail",
      description: "Indiquez la région de stockage du courrier Gmail (Google Workspace) selon Console d’administration › Compte › Régions de données. Si elle n’est pas renseignée, toute règle limitant la résidence du courrier bloque la connexion.",
    },
    "mail.microsoft.region": {
      label: "Région des données Microsoft 365",
      description: "Indiquez la région de stockage du courrier Exchange Online (Microsoft 365) selon Console d’administration › Compte › Régions de données. Si elle n’est pas renseignée, toute règle limitant la résidence du courrier bloque la connexion.",
    },
    "mail.imap.region": {
      label: "Région des données IMAP",
      description: "Indiquez la région de stockage du courrier IMAP selon Console d’administration › Compte › Régions de données. Si elle n’est pas renseignée, toute règle limitant la résidence du courrier bloque la connexion.",
    },
    "mail.delivery.retentionDays": {
      label: "Durée de conservation des relevés de distribution",
      description: "Conserve le résultat par destinataire des envois du serveur de l’organisation pendant 90 jours par défaut (7 jours à 2 ans). Sans objet, texte ni pièce jointe, ces données sont supprimées avec le relevé d’envoi à expiration.",
    },
    "mail.imapEnabled": {
      label: "Autoriser les clients IMAP externes",
      description: "Autorise l’accès aux boîtes de l’organisation par des clients IMAP externes (Thunderbird, Apple Mail). La désactivation bloque l’accès et la délivrance d’identifiants.",
    },
    "mail.popEnabled": {
      label: "Autoriser les clients POP externes",
      description: "Autorise l’accès aux boîtes de l’organisation par des clients POP3 externes. Désactivé par défaut. La désactivation bloque l’accès et la délivrance d’identifiants.",
    },
    "mail.security.spamFilterEnabled": {
      label: "Filtrer les spams",
      description: "Évalue les messages entrants selon le seuil de l’organisation et place les messages signalés dans les spams ou en quarantaine.",
    },
    "mail.security.spamThreshold": {
      label: "Seuil de spam (1–20)",
      description: "Les messages dont le score atteint ou dépasse ce seuil sont signalés comme spam. Valeur de 1 à 20, 5 par défaut.",
    },
    "mail.security.spamAction": {
      label: "Traitement du spam",
      description: "Déplace les messages signalés dans les spams, les met en quarantaine ou les refuse à la livraison.",
      options: { "spam": "Distribuer dans le dossier Spam", "quarantine": "Mettre en quarantaine dans le dossier Spam", "reject": "Refuser le message" },
    },
    "mail.security.virusScanEnabled": {
      label: "Bloquer les messages et pièces jointes infectés",
      description: "Recherche les signatures de logiciels malveillants (dont EICAR) dans les messages entrants et sortants et leurs pièces jointes, et bloque les envois infectés.",
    },
    "mail.security.blockExecutableAttachments": {
      label: "Bloquer les pièces jointes exécutables",
      description: "Bloque les pièces jointes avec une extension exécutable (.exe, .bat, .cmd, .scr, .pif, .com, .vbs) à l’envoi et à la réception.",
    },
    "mail.legalSignature": {
      label: "Mentions légales obligatoires",
      description: "Ajoute automatiquement la mention légale de l’organisation à la fin de chaque message sortant en texte brut et en HTML. L’expéditeur ne peut pas la retirer.",
    },
    "mail.attachments.maxOutboundBytes": {
      label: "Taille maximale des pièces jointes du courrier sortant (octets)",
      description: "Taille totale maximale des pièces jointes par message sortant. Par défaut 25 MB (26 214 400 octets), comme dans Google Workspace.",
    },
    "mail.attachments.maxInboundBytes": {
      label: "Taille maximale des pièces jointes du courrier entrant (octets)",
      description: "Taille totale maximale des pièces jointes par message entrant. Par défaut 50 MB (52 428 800 octets), comme dans Google Workspace.",
    },
    "mail.gateway.enabled": {
      label: "Passerelle de courrier sortant de l’organisation",
      description: "Achemine le courrier sortant de l’organisation par la passerelle relais SMTP configurée.",
    },
    "mail.gateway.relayDomains": {
      label: "Domaines hébergés desservis par relais SMTP",
      description: "La messagerie OWS utilise le relais sortant pour les domaines destinataires indiqués à l’identique. Les autres domaines hébergés conservent la distribution locale.",
    },
    "mail.gateway.host": {
      label: "Hôte de la passerelle sortante",
      description: "Nom d’hôte de la passerelle relais SMTP de l’organisation, par exemple smtp-relay.example.com.",
    },
    "mail.gateway.port": {
      label: "Port de la passerelle sortante",
      description: "Port SMTP de la passerelle sortante, 587 pour STARTTLS ou 465 pour TLS.",
    },
    "mail.gateway.security": {
      label: "Sécurité de la passerelle sortante",
      description: "Choisissez STARTTLS ou TLS pour la passerelle SMTP sortante. L’absence de chiffrement est réservée aux tests en boucle locale.",
      options: { "starttls": "STARTTLS", "tls": "TLS", "none": "Sans chiffrement" },
    },
    "mail.gateway.user": {
      label: "Nom d’utilisateur de la passerelle sortante",
      description: "Nom d’utilisateur facultatif pour l’authentification auprès de la passerelle SMTP sortante.",
    },
    "mail.gateway.secret": {
      label: "Mot de passe de la passerelle sortante",
      description: "Mot de passe facultatif de la passerelle SMTP sortante, chiffré sur le serveur.",
    },
    "mail.gateway.from": {
      label: "Adresse d’expéditeur de la passerelle sortante",
      description: "Adresse vérifiée utilisée pour MAIL FROM et From lors du relais externe, par exemple no-reply@example.com. Laissez vide pour conserver l’adresse de chaque boîte.",
    },
    "mail.gateway.fromName": {
      label: "Nom d’expéditeur de la passerelle sortante",
      description: "Nom facultatif affiché avec l’adresse d’expéditeur de la passerelle sortante.",
    },
    "mail.google.authorizeEndpoint": {
      label: "Adresse de connexion Google",
      description: "Point d’autorisation OAuth de Google. À modifier uniquement pour un cloud national ou un relais propre au déploiement.",
    },
    "mail.google.tokenEndpoint": {
      label: "Adresse du jeton Google",
      description: "Point de terminaison du jeton OAuth de Google. À modifier uniquement pour un cloud national ou un relais propre au déploiement.",
    },
    "mail.google.revokeEndpoint": {
      label: "Adresse de révocation des jetons Google",
      description: "Point de révocation des jetons OAuth de Google. À modifier uniquement pour un cloud national ou un relais propre au déploiement.",
    },
    "mail.google.apiEndpoint": {
      label: "Adresse de l’API Gmail",
      description: "Adresse de l’API Gmail. À modifier uniquement pour un cloud national ou un relais propre au déploiement.",
    },
    "mail.microsoft.loginEndpoint": {
      label: "Adresse de connexion Microsoft",
      description: "Adresse de connexion Microsoft Entra sans le locataire. À modifier uniquement pour un cloud national ou un relais propre au déploiement.",
    },
    "mail.microsoft.graphEndpoint": {
      label: "Adresse de Microsoft Graph",
      description: "Adresse de Microsoft Graph. À modifier uniquement pour un cloud national ou un relais propre au déploiement.",
    },
    "mail.undoSendSeconds": {
      label: "Délai d’annulation de l’envoi",
      description: "Délai avant l’envoi d’un message. Il s’applique tant que le membre ne choisit pas son propre délai.",
      options: { "5": "5 secondes", "10": "10 secondes", "15": "15 secondes", "20": "20 secondes", "30": "30 secondes" },
    },
  },
  "de-DE": {
    "mail.external.inbound": {
      label: "Eingehende externe E-Mails",
      description: "Nur interne E-Mails, Antworten auf gesendete Nachrichten, ausgewählte Domains oder alle externen Absender zulassen.",
      options: { "internal": "Nur intern", "replies": "Nur Antworten", "domains": "Ausgewählte Domains", "all": "Alle Absender" },
    },
    "mail.external.domains": {
      label: "Zugelassene Absenderdomains",
      description: "Bei ausgewählten Domains muss die Absenderdomain genau einem Listeneintrag entsprechen.",
    },
    "mail.external.outbound": {
      label: "Externe E-Mails senden",
      description: "Diesem Absender erlauben, E-Mails außerhalb der Organisation zu senden.",
    },
    "mail.selfHosted": {
      label: "Selbst gehosteter E-Mail-Dienst",
      description: "Nutzt den eigenen Mailserver der Organisation. Ist die Option aus, verbindet sich der Arbeitsbereich nicht damit. Externe Postfächer bleiben gemäß Richtlinie nutzbar.",
    },
    "mail.native.mode": {
      label: "Mailserver",
      description: "Ausschalten, auf dem Arbeitsbereichshost nur für die Demodomain openworkspace.test lokal testen (ows add mail --test) oder open-workspace-mail per Unix-Socket, HTTP oder HTTPS verbinden.",
      options: { "off": "Aus", "test": "Lokaler Test", "connected": "Mit Maildienst verbinden" },
    },
    "mail.native.url": {
      label: "Mailserveradresse",
      description: "Adresse für den Zugriff des Arbeitsbereichs auf open-workspace-mail, etwa unix:///var/run/open-workspace-mail.sock, im Test http://127.0.0.1:8026 oder im Cluster https://mail-internal.example.com.",
    },
    "mail.native.secret": {
      label: "Internes Geheimnis des Mailservers",
      description: "Gemeinsames Bearer-Geheimnis für interne API-Aufrufe von open-workspace-mail. Der Server speichert den Wert verschlüsselt und zeigt ihn weder auf der Seite noch im Protokoll an.",
    },
    "mail.import.personal": {
      label: "Mitgliedern den Import eigener E-Mails erlauben",
      description: "Mitglieder können sich am Quellpostfach anmelden und E-Mails in das ihnen von der Organisation zugewiesene Postfach kopieren. Die Liste erlaubter IMAP-Server und die Datenresidenzrichtlinie gelten weiterhin.",
    },
    "mail.import.url": {
      label: "Privater E-Mail-Importdienst",
      description: "Vertrauenswürdiger Migrationsdienst dieser Installation. Er erhält die Postfachzugangsdaten für den Import. Außerhalb der Loopback-Schnittstelle ist HTTPS erforderlich.",
    },
    "mail.import.secret": {
      label: "Zugangsdaten des E-Mail-Importdienstes",
      description: "Installationsweit mit dem privaten Importdienst geteilte Zugangsdaten, verschlüsselt auf dem Arbeitsbereichsserver gespeichert.",
    },
    "mail.sync.mode": {
      label: "Synchronisierungsmodus",
      description: "Die intelligente Synchronisierung prüft persönliche Arbeitspostfächer im Hintergrund. Bei Bedarf werden sie nur während der E-Mail-Nutzung geprüft.",
      options: { "smart": "Intelligente Synchronisierung", "onDemand": "Bei Bedarf" },
    },
    "mail.sync.days": {
      label: "Aktuelle E-Mails zwischenspeichern",
      description: "Nur aktuelle Zusammenfassungen und geöffnete E-Mails kommen in den begrenzten Arbeitsspeicher-Cache. Ältere E-Mails bleiben durchsuchbar.",
      options: { "7": "7 Tage", "30": "30 Tage", "90": "90 Tage" },
    },
    "mail.sync.background": {
      label: "Auch bei geschlossener E-Mail-App benachrichtigen",
      description: "Auch bei geschlossener E-Mail-App gemäß persönlichen Einstellungen über neue Nachrichten informieren.",
    },
    "mail.externalAccounts.allowed": {
      label: "Externe E-Mail-Konten zulassen",
      description: "Erlaubt Mitgliedern, eigene externe Postfächer (Gmail, Microsoft 365 und IMAP/SMTP) zu verbinden und zu synchronisieren. Andernfalls sind neue externe Verbindungen sowie Lesen, Synchronisieren und Senden über externe Postfächer organisationsweit gesperrt.",
    },
    "mail.connect.providers": {
      label: "Verbindbare Postfächer",
      description: "Auswahl aus gmail (Gmail), microsoft (Microsoft 365), imap (IMAP/SMTP). Für die ersten beiden ist unten auch die Anwendung der Organisation einzurichten.",
    },
    "mail.imap.preset": {
      label: "Vorgeschlagene Mailserver",
      description: "Bei der E-Mail-Einrichtung vorgeschlagene Hosts, Ports und Verschlüsselung für IMAP und SMTP. Beide Server müssen zugelassen sein.",
    },
    "mail.imap.servers": {
      label: "Zugelassene IMAP- und SMTP-Server",
      description: "IMAP- und SMTP-Hostnamen wie imap.example.com oder alle Hosts einer Domain wie *.example.com angeben. Die Liste ist anfangs leer. Nicht aufgeführte Server werden abgelehnt.",
    },
    "mail.google.clientId": {
      label: "Client-ID der Google-App",
      description: "OAuth-Client-ID der bei Google registrierten internen Webanwendung der Organisation. Intern erfordern eingeschränkte Gmail-Bereiche keine Prüfung. Nutzen Sie die Weiterleitungs-URI unter „Admin-Konsole › Apps › E-Mail“.",
    },
    "mail.google.clientSecret": {
      label: "Clientschlüssel der Google-App",
      description: "Clientschlüssel dieser Anwendung. Der Server speichert den Wert verschlüsselt und zeigt ihn weder auf der Seite noch im Protokoll an.",
    },
    "mail.microsoft.clientId": {
      label: "Client-ID der Microsoft-App",
      description: "Anwendungs-ID (Client-ID) der Organisation in Microsoft Entra. Ein Administrator muss den delegierten Berechtigungen Mail.ReadWrite, Mail.Send, Mail.ReadWrite.Shared, Mail.Send.Shared, User.Read zustimmen. Nutzen Sie die Weiterleitungs-URI unter „Admin-Konsole › Apps › E-Mail“.",
    },
    "mail.microsoft.tenant": {
      label: "Microsoft-Mandant",
      description: "ID oder Domäne des zugelassenen Microsoft Entra-Mandanten. Mit organizations sind alle Geschäftskonten zugelassen.",
    },
    "mail.microsoft.clientSecret": {
      label: "Clientschlüssel der Microsoft-App",
      description: "Clientschlüssel dieser Anwendung. Der Server speichert den Wert verschlüsselt und zeigt ihn weder auf der Seite noch im Protokoll an.",
    },
    "mail.google.serviceAccount": {
      label: "Google-Dienstkontoschlüssel für delegierte Postfächer",
      description: "JSON-Schlüssel des Dienstkontos mit domainweiter Delegierung für https://www.googleapis.com/auth/gmail.modify durch Google Workspace-Administratoren unter Sicherheit › API-Steuerung. Der Arbeitsbereich prüft bei Google, ob die Gmail-Delegierung angenommen wurde, und handelt nur für diese Person. Ohne Schlüssel sind delegierte Postfächer nicht verfügbar. Der Server speichert den Wert verschlüsselt und zeigt ihn weder auf der Seite noch im Protokoll an.",
    },
    "mail.microsoft.sharedMailboxes": {
      label: "Auffindbare freigegebene Microsoft 365-Postfächer",
      description: "Adresse oder Name <Adresse> angeben. Da Microsoft Graph keine freigegebenen Postfächer auflistet, fragt der Arbeitsbereich jedes mit dem Mitgliedskonto bei Microsoft 365 ab und zeigt nur zugängliche an. Andere lassen sich per Adresse öffnen.",
    },
    "mail.imap.oauth.authorizeEndpoint": {
      label: "OAuth-Anmeldeadresse der IMAP-Server",
      description: "OAuth 2.0-Autorisierungsendpunkt der IMAP- und SMTP-Server, etwa https://sso.example.com/oauth2/authorize. Mit Tokenadresse und Client-ID melden sich Mitglieder dort ohne App-Passwort an. Die Server nutzen OAUTHBEARER (RFC 7628) oder XOAUTH2. HTTPS oder eine Adresse auf diesem Rechner verwenden.",
    },
    "mail.imap.oauth.tokenEndpoint": {
      label: "OAuth-Tokenadresse der IMAP-Server",
      description: "OAuth 2.0-Tokenendpunkt desselben Autorisierungsservers. HTTPS oder eine Adresse auf diesem Rechner verwenden.",
    },
    "mail.imap.oauth.clientId": {
      label: "OAuth-Client-ID der IMAP-Server",
      description: "Client-ID der Anwendung der Organisation auf diesem Autorisierungsserver. Nutzen Sie die Weiterleitungs-URI unter „Admin-Konsole › Apps › E-Mail“.",
    },
    "mail.imap.oauth.clientSecret": {
      label: "OAuth-Clientschlüssel der IMAP-Server",
      description: "Clientschlüssel der Anwendung, falls vorhanden. Der Server speichert den Wert verschlüsselt und zeigt ihn weder auf der Seite noch im Protokoll an.",
    },
    "mail.imap.oauth.scope": {
      label: "OAuth-Bereiche der IMAP-Server",
      description: "Bereiche für die Tokenanmeldung an IMAP und SMTP durch Leerzeichen trennen, etwa Gmail (https://mail.google.com/), Exchange Online (https://outlook.office.com/IMAP.AccessAsUser.All https://outlook.office.com/SMTP.Send offline_access). Für die ausdrückliche Anforderung eines Aktualisierungstokens bei Bedarf offline_access ergänzen.",
    },
    "mail.google.region": {
      label: "Datenregion für Gmail",
      description: "Speicherregion der E-Mails für Gmail (Google Workspace) gemäß Admin-Konsole › Konto › Datenregionen. Ein leeres Feld lässt die Region offen. Bei beschränkter Datenresidenz ist dann keine Verbindung möglich.",
    },
    "mail.microsoft.region": {
      label: "Datenregion für Microsoft 365",
      description: "Speicherregion der E-Mails für Exchange Online (Microsoft 365) gemäß Admin-Konsole › Konto › Datenregionen. Ein leeres Feld lässt die Region offen. Bei beschränkter Datenresidenz ist dann keine Verbindung möglich.",
    },
    "mail.imap.region": {
      label: "Datenregion für IMAP",
      description: "Speicherregion der E-Mails für IMAP gemäß Admin-Konsole › Konto › Datenregionen. Ein leeres Feld lässt die Region offen. Bei beschränkter Datenresidenz ist dann keine Verbindung möglich.",
    },
    "mail.delivery.retentionDays": {
      label: "Aufbewahrungsdauer für Zustellprotokolle",
      description: "Zustellergebnis des Organisationsservers je Empfänger für 7 Tage bis 2 Jahre speichern, standardmäßig 90 Tage. Ohne Betreff, Text oder Anhänge. Nach Ablauf zusammen mit dem Sendeprotokoll gelöscht.",
    },
    "mail.imapEnabled": {
      label: "Externe IMAP-Clients zulassen",
      description: "Erlaubt externen IMAP-Clients (Thunderbird, Apple Mail) den Zugriff auf Organisationspostfächer. Ausgeschaltet sind Zugriff und Ausgabe von Zugangsdaten gesperrt.",
    },
    "mail.popEnabled": {
      label: "Externe POP-Clients zulassen",
      description: "Erlaubt externen POP3-Clients den Zugriff auf Organisationspostfächer. Standardmäßig aus. Ausgeschaltet sind Zugriff und Ausgabe von Zugangsdaten gesperrt.",
    },
    "mail.security.spamFilterEnabled": {
      label: "Spam filtern",
      description: "Eingehende E-Mails anhand des Spamgrenzwerts der Organisation prüfen und markierte Nachrichten in den Spamordner oder in Quarantäne verschieben.",
    },
    "mail.security.spamThreshold": {
      label: "Spam-Schwellenwert (1–20)",
      description: "Eingehende Nachrichten ab diesem Wert als Spam markieren. Bereich 1 bis 20, Standard 5.",
    },
    "mail.security.spamAction": {
      label: "Aktion bei Spam",
      description: "Markierte Nachrichten in den Spamordner verschieben, in Quarantäne stellen oder bei Zustellung ablehnen.",
      options: { "spam": "Im Spamordner zustellen", "quarantine": "Im Spamordner isolieren", "reject": "Nachricht ablehnen" },
    },
    "mail.security.virusScanEnabled": {
      label: "Infizierte E-Mails und Anhänge blockieren",
      description: "Ein- und ausgehende E-Mails und Anhänge auf Schadsoftware-Signaturen (einschließlich EICAR) prüfen und infizierte Zustellungen blockieren.",
    },
    "mail.security.blockExecutableAttachments": {
      label: "Ausführbare Anhänge blockieren",
      description: "Anhänge mit ausführbaren Dateiendungen (.exe, .bat, .cmd, .scr, .pif, .com, .vbs) beim Senden und Empfangen blockieren.",
    },
    "mail.legalSignature": {
      label: "Verbindlicher Rechtshinweis",
      description: "Hängt den rechtlichen Hinweis der Organisation automatisch an jede ausgehende E-Mail in Klartext und HTML an. Absender können ihn nicht entfernen.",
    },
    "mail.attachments.maxOutboundBytes": {
      label: "Maximale Anhangsgröße ausgehender E-Mails (Byte)",
      description: "Maximale Gesamtgröße der Anhänge je ausgehender E-Mail. Wie bei Google Workspace standardmäßig 25 MB (26.214.400 Byte).",
    },
    "mail.attachments.maxInboundBytes": {
      label: "Maximale Anhangsgröße eingehender E-Mails (Byte)",
      description: "Maximale Gesamtgröße der Anhänge je eingehender E-Mail. Wie bei Google Workspace standardmäßig 50 MB (52.428.800 Byte).",
    },
    "mail.gateway.enabled": {
      label: "Postausgangsgateway der Organisation",
      description: "Ausgehende E-Mails der Organisation über das konfigurierte SMTP-Relay-Gateway senden.",
    },
    "mail.gateway.relayDomains": {
      label: "Gehostete Domains mit Zustellung per SMTP-Relay",
      description: "OWS-Mail nutzt bei exakt übereinstimmender Empfängerdomain das Ausgangsrelay. Andere gehostete Domains behalten die lokale Zustellung.",
    },
    "mail.gateway.host": {
      label: "Host des Ausgangsgateways",
      description: "Hostname des SMTP-Relay-Gateways der Organisation, etwa smtp-relay.example.com.",
    },
    "mail.gateway.port": {
      label: "Port des Ausgangsgateways",
      description: "SMTP-Port des Ausgangsgateways, 587 für STARTTLS oder 465 für TLS.",
    },
    "mail.gateway.security": {
      label: "Sicherheit des Ausgangsgateways",
      description: "Für das SMTP-Ausgangsgateway STARTTLS oder TLS wählen. Ohne Verschlüsselung nur für Loopback-Tests.",
      options: { "starttls": "STARTTLS", "tls": "TLS", "none": "Unverschlüsselt" },
    },
    "mail.gateway.user": {
      label: "Benutzername des Ausgangsgateways",
      description: "Optionaler Benutzername zur Anmeldung am SMTP-Ausgangsgateway.",
    },
    "mail.gateway.secret": {
      label: "Passwort des Ausgangsgateways",
      description: "Optionales Passwort für das SMTP-Ausgangsgateway. Wird verschlüsselt auf dem Server gespeichert.",
    },
    "mail.gateway.from": {
      label: "Absenderadresse des Ausgangsgateways",
      description: "Bestätigte Adresse für MAIL FROM und From bei externer Weiterleitung, etwa no-reply@example.com. Leer lassen, um die jeweilige Postfachadresse beizubehalten.",
    },
    "mail.gateway.fromName": {
      label: "Absendername des Ausgangsgateways",
      description: "Optionaler Anzeigename zur Absenderadresse des Ausgangsgateways.",
    },
    "mail.google.authorizeEndpoint": {
      label: "Google-Anmeldeadresse",
      description: "OAuth-Autorisierungsendpunkt von Google. Nur für eine nationale Cloud oder ein eigenes Relay ändern.",
    },
    "mail.google.tokenEndpoint": {
      label: "Google-Tokenadresse",
      description: "OAuth-Tokenendpunkt von Google. Nur für eine nationale Cloud oder ein eigenes Relay ändern.",
    },
    "mail.google.revokeEndpoint": {
      label: "Adresse für den Widerruf von Google-Tokens",
      description: "Endpunkt für den Widerruf von Google-OAuth-Tokens. Nur für eine nationale Cloud oder ein eigenes Relay ändern.",
    },
    "mail.google.apiEndpoint": {
      label: "Adresse für Gmail API",
      description: "Adresse für Gmail API. Nur für eine nationale Cloud oder ein eigenes Relay ändern.",
    },
    "mail.microsoft.loginEndpoint": {
      label: "Microsoft-Anmeldeadresse",
      description: "Microsoft Entra-Anmeldeadresse ohne Mandanten. Nur für eine nationale Cloud oder ein eigenes Relay ändern.",
    },
    "mail.microsoft.graphEndpoint": {
      label: "Adresse für Microsoft Graph",
      description: "Adresse für Microsoft Graph. Nur für eine nationale Cloud oder ein eigenes Relay ändern.",
    },
    "mail.undoSendSeconds": {
      label: "Frist zum Zurückrufen gesendeter E-Mails",
      description: "Wartezeit vor dem Versand einer E-Mail. Dieser Standard gilt, bis Mitglieder eine eigene Frist wählen.",
      options: { "5": "5 Sekunden", "10": "10 Sekunden", "15": "15 Sekunden", "20": "20 Sekunden", "30": "30 Sekunden" },
    },
  },
  "es-ES": {
    "mail.external.inbound": {
      label: "Correo externo entrante",
      description: "Permite solo correo interno, respuestas a mensajes enviados, dominios seleccionados o todos los remitentes externos.",
      options: { "internal": "Solo interno", "replies": "Solo respuestas", "domains": "Dominios seleccionados", "all": "Todos los remitentes" },
    },
    "mail.external.domains": {
      label: "Dominios de remitentes permitidos",
      description: "Si se seleccionan dominios, el del remitente debe coincidir exactamente con uno de la lista.",
    },
    "mail.external.outbound": {
      label: "Enviar correo externo",
      description: "Permite que este remitente envíe mensajes fuera de la organización.",
    },
    "mail.selfHosted": {
      label: "Correo autoalojado",
      description: "Usa el servidor de correo propio de la organización. Si se desactiva, el espacio no se conecta a él. Los miembros aún pueden conectar buzones externos según la política.",
    },
    "mail.native.mode": {
      label: "Servidor de correo",
      description: "Desactiva el servicio, prueba en el equipo del espacio solo para el dominio de demostración openworkspace.test (ows add mail --test) o conecta open-workspace-mail por socket Unix, HTTP o HTTPS.",
      options: { "off": "Desactivado", "test": "Prueba local", "connected": "Conectar al servicio de correo" },
    },
    "mail.native.url": {
      label: "Dirección del servidor de correo",
      description: "Dirección de open-workspace-mail para el espacio, por ejemplo unix:///var/run/open-workspace-mail.sock, http://127.0.0.1:8026 en pruebas o https://mail-internal.example.com en un clúster.",
    },
    "mail.native.secret": {
      label: "Secreto interno del servidor de correo",
      description: "Secreto Bearer compartido para llamadas a la API interna de open-workspace-mail. El servidor cifra este valor y nunca lo muestra en la página ni en los registros.",
    },
    "mail.import.personal": {
      label: "Permitir que los miembros importen su correo",
      description: "Los miembros pueden iniciar sesión en el buzón de origen y copiar mensajes al buzón personal asignado por la organización. Se respetan los servidores IMAP permitidos y la política de residencia de datos.",
    },
    "mail.import.url": {
      label: "Servicio privado de importación de correo",
      description: "Servicio de migración de confianza de la instalación. Recibe las credenciales del buzón durante la importación. Se exige HTTPS fuera de la interfaz de bucle local.",
    },
    "mail.import.secret": {
      label: "Credencial del servicio de importación de correo",
      description: "Credencial compartida por toda la instalación con el servicio privado de importación. Se guarda cifrada en el servidor del espacio.",
    },
    "mail.sync.mode": {
      label: "Modo de sincronización",
      description: "La sincronización inteligente revisa los buzones de trabajo personales en segundo plano. Bajo demanda solo se comprueban al usar el correo.",
      options: { "smart": "Sincronización inteligente", "onDemand": "Bajo demanda" },
    },
    "mail.sync.days": {
      label: "Guardar en caché el correo reciente",
      description: "La caché de memoria limitada solo guarda resúmenes recientes y mensajes abiertos. Los mensajes anteriores siguen disponibles en la búsqueda.",
      options: { "7": "7 días", "30": "30 días", "90": "90 días" },
    },
    "mail.sync.background": {
      label: "Recibir notificaciones con Correo cerrado",
      description: "Avisa del correo nuevo incluso con el correo cerrado, según las preferencias de cada miembro.",
    },
    "mail.externalAccounts.allowed": {
      label: "Permitir cuentas de correo externas",
      description: "Permite conectar y sincronizar buzones externos personales (Gmail, Microsoft 365 e IMAP/SMTP). Si se desactiva, toda la organización pierde la posibilidad de crear conexiones externas y de leer, sincronizar o enviar correo externo.",
    },
    "mail.connect.providers": {
      label: "Buzones que se pueden conectar",
      description: "Elige entre gmail (Gmail), microsoft (Microsoft 365), imap (IMAP/SMTP). Los dos primeros requieren configurar también la aplicación de la organización más abajo.",
    },
    "mail.imap.preset": {
      label: "Servidores de correo sugeridos",
      description: "Hosts, puertos y cifrado IMAP y SMTP sugeridos al configurar el correo. Ambos servidores deben estar permitidos.",
    },
    "mail.imap.servers": {
      label: "Servidores IMAP y SMTP permitidos",
      description: "Indica el host de IMAP y SMTP (imap.example.com) o todo un dominio (*.example.com). La lista está vacía por defecto. Se rechazan los servidores que no figuren en ella.",
    },
    "mail.google.clientId": {
      label: "ID de cliente de la aplicación de Google",
      description: "ID de cliente OAuth de la aplicación web interna de la organización en Google. Las aplicaciones internas no requieren revisión de los permisos restringidos de Gmail. Usa el URI de redirección de «Consola de administración › Aplicaciones › Correo».",
    },
    "mail.google.clientSecret": {
      label: "Secreto de cliente de la aplicación de Google",
      description: "Secreto de cliente de esta aplicación. El servidor cifra este valor y nunca lo muestra en la página ni en los registros.",
    },
    "mail.microsoft.clientId": {
      label: "ID de cliente de la aplicación de Microsoft",
      description: "ID de aplicación (cliente) registrado por la organización en Microsoft Entra. Un administrador debe aprobar los permisos delegados Mail.ReadWrite, Mail.Send, Mail.ReadWrite.Shared, Mail.Send.Shared, User.Read. Usa el URI de redirección de «Consola de administración › Aplicaciones › Correo».",
    },
    "mail.microsoft.tenant": {
      label: "Inquilino de Microsoft",
      description: "ID o dominio del inquilino de Microsoft Entra autorizado. Escribe organizations para permitir cualquier cuenta de trabajo.",
    },
    "mail.microsoft.clientSecret": {
      label: "Secreto de cliente de la aplicación de Microsoft",
      description: "Secreto de cliente de esta aplicación. El servidor cifra este valor y nunca lo muestra en la página ni en los registros.",
    },
    "mail.google.serviceAccount": {
      label: "Clave de cuenta de servicio de Google para buzones delegados",
      description: "Clave JSON de la cuenta de servicio con delegación de dominio para https://www.googleapis.com/auth/gmail.modify otorgada por administradores de Google Workspace en Seguridad › Controles de API. El espacio confirma con Google que se aceptó la delegación de Gmail y actúa solo en nombre de esa persona. Sin la clave no se ofrecen buzones delegados. El servidor cifra este valor y nunca lo muestra en la página ni en los registros.",
    },
    "mail.microsoft.sharedMailboxes": {
      label: "Buzones compartidos de Microsoft 365 que se pueden buscar",
      description: "Indica la dirección o Nombre <dirección>. Microsoft Graph no enumera los buzones compartidos. Se consulta cada uno en Microsoft 365 con la cuenta del miembro y solo se muestran los accesibles. Los demás se pueden abrir por dirección.",
    },
    "mail.imap.oauth.authorizeEndpoint": {
      label: "Dirección de acceso OAuth de los servidores IMAP",
      description: "Punto de autorización OAuth 2.0 de los servidores IMAP y SMTP, como https://sso.example.com/oauth2/authorize. Con la dirección del token y el ID de cliente, los miembros acceden allí sin contraseña de aplicación. Los servidores usan OAUTHBEARER (RFC 7628) o XOAUTH2. Usa HTTPS o una dirección de este equipo.",
    },
    "mail.imap.oauth.tokenEndpoint": {
      label: "Dirección del token OAuth de los servidores IMAP",
      description: "Punto de token OAuth 2.0 del mismo servidor de autorización. Usa HTTPS o una dirección de este equipo.",
    },
    "mail.imap.oauth.clientId": {
      label: "ID de cliente OAuth de los servidores IMAP",
      description: "ID de cliente de la aplicación de la organización en ese servidor de autorización. Usa el URI de redirección de «Consola de administración › Aplicaciones › Correo».",
    },
    "mail.imap.oauth.clientSecret": {
      label: "Secreto de cliente OAuth de los servidores IMAP",
      description: "Secreto de cliente de la aplicación, si lo tiene. El servidor cifra este valor y nunca lo muestra en la página ni en los registros.",
    },
    "mail.imap.oauth.scope": {
      label: "Ámbitos OAuth de los servidores IMAP",
      description: "Separa con espacios los ámbitos de acceso por token a IMAP y SMTP, por ejemplo Gmail (https://mail.google.com/), Exchange Online (https://outlook.office.com/IMAP.AccessAsUser.All https://outlook.office.com/SMTP.Send offline_access). Incluye offline_access si el servidor exige solicitar el token de actualización explícitamente.",
    },
    "mail.google.region": {
      label: "Región de datos de Gmail",
      description: "Indica la región donde se guarda el correo de Gmail (Google Workspace) según Consola de administración › Cuenta › Regiones de datos. Si no se declara, las políticas que limitan la residencia del correo bloquean la conexión.",
    },
    "mail.microsoft.region": {
      label: "Región de datos de Microsoft 365",
      description: "Indica la región donde se guarda el correo de Exchange Online (Microsoft 365) según Consola de administración › Cuenta › Regiones de datos. Si no se declara, las políticas que limitan la residencia del correo bloquean la conexión.",
    },
    "mail.imap.region": {
      label: "Región de datos de IMAP",
      description: "Indica la región donde se guarda el correo de IMAP según Consola de administración › Cuenta › Regiones de datos. Si no se declara, las políticas que limitan la residencia del correo bloquean la conexión.",
    },
    "mail.delivery.retentionDays": {
      label: "Conservación de registros de entrega",
      description: "Guarda el resultado de entrega del servidor de la organización por destinatario durante 90 días por defecto (de 7 días a 2 años). No incluye asunto, texto ni adjuntos. Al vencer se borra junto con el registro de envío.",
    },
    "mail.imapEnabled": {
      label: "Permitir clientes IMAP externos",
      description: "Permite acceder a los buzones de la organización con clientes IMAP externos (Thunderbird, Apple Mail). Al desactivarlo se bloquean el acceso y la emisión de credenciales.",
    },
    "mail.popEnabled": {
      label: "Permitir clientes POP externos",
      description: "Permite acceder a los buzones de la organización con clientes POP3 externos. Desactivado por defecto. Al desactivarlo se bloquean el acceso y la emisión de credenciales.",
    },
    "mail.security.spamFilterEnabled": {
      label: "Filtrar el spam",
      description: "Evalúa el correo entrante según el umbral de la organización y envía los mensajes marcados a Spam o Cuarentena.",
    },
    "mail.security.spamThreshold": {
      label: "Umbral de spam (1–20)",
      description: "Se marca como spam el correo que alcance o supere esta puntuación. De 1 a 20, por defecto 5.",
    },
    "mail.security.spamAction": {
      label: "Acción para el spam",
      description: "Mueve los mensajes marcados a Spam, ponlos en cuarentena o recházalos al entregarlos.",
      options: { "spam": "Entregar en Spam", "quarantine": "Poner en cuarentena en Spam", "reject": "Rechazar mensaje" },
    },
    "mail.security.virusScanEnabled": {
      label: "Bloquear correo y adjuntos infectados",
      description: "Busca firmas de software malicioso (incluido EICAR) en mensajes entrantes y salientes y sus adjuntos, y bloquea las entregas infectadas.",
    },
    "mail.security.blockExecutableAttachments": {
      label: "Bloquear adjuntos ejecutables",
      description: "Bloquea los adjuntos con extensiones ejecutables (.exe, .bat, .cmd, .scr, .pif, .com, .vbs) al enviar y recibir correo.",
    },
    "mail.legalSignature": {
      label: "Aviso legal obligatorio",
      description: "Añade el aviso legal de la organización al final de cada mensaje saliente en texto sin formato y HTML. El remitente no puede quitarlo.",
    },
    "mail.attachments.maxOutboundBytes": {
      label: "Tamaño máximo de adjuntos del correo saliente (bytes)",
      description: "Tamaño total máximo de los adjuntos por mensaje saliente. Por defecto 25 MB (26.214.400 bytes), como en Google Workspace.",
    },
    "mail.attachments.maxInboundBytes": {
      label: "Tamaño máximo de adjuntos del correo entrante (bytes)",
      description: "Tamaño total máximo de los adjuntos por mensaje entrante. Por defecto 50 MB (52.428.800 bytes), como en Google Workspace.",
    },
    "mail.gateway.enabled": {
      label: "Pasarela de correo saliente de la organización",
      description: "Envía el correo saliente de la organización por la pasarela de retransmisión SMTP configurada.",
    },
    "mail.gateway.relayDomains": {
      label: "Dominios alojados con entrega por retransmisión SMTP",
      description: "El correo de OWS usa la retransmisión saliente si el dominio del destinatario coincide exactamente. Los demás dominios alojados mantienen la entrega local.",
    },
    "mail.gateway.host": {
      label: "Host de la pasarela de salida",
      description: "Nombre de host de la pasarela de retransmisión SMTP de la organización, como smtp-relay.example.com.",
    },
    "mail.gateway.port": {
      label: "Puerto de la pasarela de salida",
      description: "Puerto SMTP de la pasarela de salida, 587 para STARTTLS o 465 para TLS.",
    },
    "mail.gateway.security": {
      label: "Seguridad de la pasarela de salida",
      description: "Elige STARTTLS o TLS para la pasarela SMTP de salida. Solo se permite omitir el cifrado en pruebas de bucle local.",
      options: { "starttls": "STARTTLS", "tls": "TLS", "none": "Sin cifrado" },
    },
    "mail.gateway.user": {
      label: "Usuario de la pasarela de salida",
      description: "Usuario opcional para autenticarse en la pasarela SMTP de salida.",
    },
    "mail.gateway.secret": {
      label: "Contraseña de la pasarela de salida",
      description: "Contraseña opcional de la pasarela SMTP de salida. Se guarda cifrada en el servidor.",
    },
    "mail.gateway.from": {
      label: "Dirección del remitente de la pasarela de salida",
      description: "Dirección verificada para MAIL FROM y From al retransmitir correo externo, como no-reply@example.com. Déjala en blanco para conservar la dirección de cada buzón.",
    },
    "mail.gateway.fromName": {
      label: "Nombre del remitente de la pasarela de salida",
      description: "Nombre opcional que se muestra junto a la dirección del remitente de la pasarela de salida.",
    },
    "mail.google.authorizeEndpoint": {
      label: "Dirección de acceso de Google",
      description: "Punto de autorización OAuth de Google. Cámbialo solo si usas una nube nacional o un servicio de retransmisión propio.",
    },
    "mail.google.tokenEndpoint": {
      label: "Dirección del token de Google",
      description: "Punto de token OAuth de Google. Cámbialo solo si usas una nube nacional o un servicio de retransmisión propio.",
    },
    "mail.google.revokeEndpoint": {
      label: "Dirección de revocación de tokens de Google",
      description: "Punto de revocación de tokens OAuth de Google. Cámbialo solo si usas una nube nacional o un servicio de retransmisión propio.",
    },
    "mail.google.apiEndpoint": {
      label: "Dirección de la API de Gmail",
      description: "Dirección de la API de Gmail. Cámbialo solo si usas una nube nacional o un servicio de retransmisión propio.",
    },
    "mail.microsoft.loginEndpoint": {
      label: "Dirección de acceso de Microsoft",
      description: "Dirección de acceso de Microsoft Entra sin el inquilino. Cámbialo solo si usas una nube nacional o un servicio de retransmisión propio.",
    },
    "mail.microsoft.graphEndpoint": {
      label: "Dirección de Microsoft Graph",
      description: "Dirección de Microsoft Graph. Cámbialo solo si usas una nube nacional o un servicio de retransmisión propio.",
    },
    "mail.undoSendSeconds": {
      label: "Plazo para deshacer el envío",
      description: "Tiempo de espera antes de enviar un mensaje. Se aplica hasta que cada miembro elige su propio plazo.",
      options: { "5": "5 segundos", "10": "10 segundos", "15": "15 segundos", "20": "20 segundos", "30": "30 segundos" },
    },
  },
  "ca-ES": {
    "mail.external.inbound": {
      label: "Correu extern entrant",
      description: "Permet només correu intern, respostes a missatges enviats, dominis seleccionats o tots els remitents externs.",
      options: { "internal": "Només intern", "replies": "Només respostes", "domains": "Dominis seleccionats", "all": "Tots els remitents" },
    },
    "mail.external.domains": {
      label: "Dominis de remitent permesos",
      description: "Si se seleccionen dominis, el del remitent ha de coincidir exactament amb un de la llista.",
    },
    "mail.external.outbound": {
      label: "Envia correu extern",
      description: "Permet que aquest remitent enviï missatges fora de l’organització.",
    },
    "mail.selfHosted": {
      label: "Correu autoallotjat",
      description: "Utilitza el servidor de correu propi de l’organització. Si es desactiva, l’espai no s’hi connecta. Els membres encara poden connectar bústies externes segons la política.",
    },
    "mail.native.mode": {
      label: "Servidor de correu",
      description: "Desactiva el servei, fes una prova a l’equip de l’espai només per al domini de demostració openworkspace.test (ows add mail --test) o connecta open-workspace-mail per sòcol Unix, HTTP o HTTPS.",
      options: { "off": "Desactivat", "test": "Prova local", "connected": "Connecta al servei de correu" },
    },
    "mail.native.url": {
      label: "Adreça del servidor de correu",
      description: "Adreça d’open-workspace-mail per a l’espai, per exemple unix:///var/run/open-workspace-mail.sock, http://127.0.0.1:8026 en proves o https://mail-internal.example.com en un clúster.",
    },
    "mail.native.secret": {
      label: "Secret intern del servidor de correu",
      description: "Secret Bearer compartit per a les crides a l’API interna d’open-workspace-mail. El servidor xifra aquest valor i mai no el mostra a la pàgina ni als registres.",
    },
    "mail.import.personal": {
      label: "Permet als membres importar el seu correu",
      description: "Els membres poden accedir a la bústia d’origen i copiar missatges a la bústia personal assignada per l’organització. Es respecten els servidors IMAP permesos i la política de residència de dades.",
    },
    "mail.import.url": {
      label: "Servei privat d’importació de correu",
      description: "Servei de migració de confiança del desplegament. Rep les credencials de la bústia durant la importació. Cal HTTPS fora de la interfície de bucle local.",
    },
    "mail.import.secret": {
      label: "Credencial del servei d’importació de correu",
      description: "Credencial compartida per tot el desplegament amb el servei privat d’importació. Es desa xifrada al servidor de l’espai.",
    },
    "mail.sync.mode": {
      label: "Mode de sincronització",
      description: "La sincronització intel·ligent comprova les bústies de feina personals en segon pla. A demanda només es comproven mentre s’utilitza el correu.",
      options: { "smart": "Sincronització intel·ligent", "onDemand": "Sota demanda" },
    },
    "mail.sync.days": {
      label: "Desa el correu recent a la memòria cau",
      description: "La memòria cau limitada només desa resums recents i missatges oberts. Encara es poden cercar missatges antics.",
      options: { "7": "7 dies", "30": "30 dies", "90": "90 dies" },
    },
    "mail.sync.background": {
      label: "Rep notificacions quan el Correu estigui tancat",
      description: "Avisa de missatges nous fins i tot amb el correu tancat, segons les preferències de cada membre.",
    },
    "mail.externalAccounts.allowed": {
      label: "Permet comptes de correu externs",
      description: "Permet connectar i sincronitzar bústies externes personals (Gmail, Microsoft 365 i IMAP/SMTP). Si es desactiva, es bloquegen les connexions externes noves i la lectura, sincronització i tramesa de correu extern a tota l’organització.",
    },
    "mail.connect.providers": {
      label: "Bústies que es poden connectar",
      description: "Tria entre gmail (Gmail), microsoft (Microsoft 365), imap (IMAP/SMTP). Els dos primers requereixen configurar també l’aplicació de l’organització a continuació.",
    },
    "mail.imap.preset": {
      label: "Servidors de correu suggerits",
      description: "Amfitrions, ports i xifratge IMAP i SMTP suggerits en configurar el correu. Cal permetre tots dos servidors.",
    },
    "mail.imap.servers": {
      label: "Servidors IMAP i SMTP permesos",
      description: "Indica l’amfitrió IMAP i SMTP (imap.example.com) o tot un domini (*.example.com). La llista és buida per defecte. Es rebutgen els servidors que no hi figuren.",
    },
    "mail.google.clientId": {
      label: "ID de client de l’aplicació de Google",
      description: "ID de client OAuth de l’aplicació web interna de l’organització a Google. Les aplicacions internes no requereixen revisió dels permisos restringits de Gmail. Utilitza l’URI de redirecció de «Consola d’administració › Aplicacions › Correu».",
    },
    "mail.google.clientSecret": {
      label: "Secret de client de l’aplicació de Google",
      description: "Secret de client d’aquesta aplicació. El servidor xifra aquest valor i mai no el mostra a la pàgina ni als registres.",
    },
    "mail.microsoft.clientId": {
      label: "ID de client de l’aplicació de Microsoft",
      description: "ID d’aplicació (client) registrat per l’organització a Microsoft Entra. Un administrador ha d’aprovar els permisos delegats Mail.ReadWrite, Mail.Send, Mail.ReadWrite.Shared, Mail.Send.Shared, User.Read. Utilitza l’URI de redirecció de «Consola d’administració › Aplicacions › Correu».",
    },
    "mail.microsoft.tenant": {
      label: "Inquilí de Microsoft",
      description: "ID o domini de l’inquilí de Microsoft Entra autoritzat. Escriu organizations per permetre qualsevol compte de feina.",
    },
    "mail.microsoft.clientSecret": {
      label: "Secret de client de l’aplicació de Microsoft",
      description: "Secret de client d’aquesta aplicació. El servidor xifra aquest valor i mai no el mostra a la pàgina ni als registres.",
    },
    "mail.google.serviceAccount": {
      label: "Clau del compte de servei de Google per a bústies delegades",
      description: "Clau JSON del compte de servei amb delegació de tot el domini per a https://www.googleapis.com/auth/gmail.modify atorgada pels administradors de Google Workspace a Seguretat › Controls d’API. L’espai confirma amb Google que s’ha acceptat la delegació de Gmail i actua només en nom d’aquesta persona. Sense clau no s’ofereixen bústies delegades. El servidor xifra aquest valor i mai no el mostra a la pàgina ni als registres.",
    },
    "mail.microsoft.sharedMailboxes": {
      label: "Bústies compartides de Microsoft 365 que es poden cercar",
      description: "Indica l’adreça o Nom <adreça>. Microsoft Graph no enumera les bústies compartides. Es consulta cadascuna a Microsoft 365 amb el compte del membre i només es mostren les accessibles. Les altres es poden obrir per adreça.",
    },
    "mail.imap.oauth.authorizeEndpoint": {
      label: "Adreça d’accés OAuth dels servidors IMAP",
      description: "Punt d’autorització OAuth 2.0 dels servidors IMAP i SMTP, com ara https://sso.example.com/oauth2/authorize. Amb l’adreça del testimoni i l’ID de client, els membres hi accedeixen sense contrasenya d’aplicació. Els servidors utilitzen OAUTHBEARER (RFC 7628) o XOAUTH2. Utilitza HTTPS o una adreça d’aquest equip.",
    },
    "mail.imap.oauth.tokenEndpoint": {
      label: "Adreça del testimoni OAuth dels servidors IMAP",
      description: "Punt del testimoni OAuth 2.0 del mateix servidor d’autorització. Utilitza HTTPS o una adreça d’aquest equip.",
    },
    "mail.imap.oauth.clientId": {
      label: "ID de client OAuth dels servidors IMAP",
      description: "ID de client de l’aplicació de l’organització en aquest servidor d’autorització. Utilitza l’URI de redirecció de «Consola d’administració › Aplicacions › Correu».",
    },
    "mail.imap.oauth.clientSecret": {
      label: "Secret de client OAuth dels servidors IMAP",
      description: "Secret de client de l’aplicació, si en té. El servidor xifra aquest valor i mai no el mostra a la pàgina ni als registres.",
    },
    "mail.imap.oauth.scope": {
      label: "Àmbits OAuth dels servidors IMAP",
      description: "Separa amb espais els àmbits d’accés per testimoni a IMAP i SMTP, per exemple Gmail (https://mail.google.com/), Exchange Online (https://outlook.office.com/IMAP.AccessAsUser.All https://outlook.office.com/SMTP.Send offline_access). Inclou offline_access si el servidor exigeix sol·licitar el testimoni d’actualització explícitament.",
    },
    "mail.google.region": {
      label: "Regió de dades de Gmail",
      description: "Indica la regió on es desa el correu de Gmail (Google Workspace) segons Consola d’administració › Compte › Regions de dades. Si no es declara, les polítiques que limiten la residència del correu bloquegen la connexió.",
    },
    "mail.microsoft.region": {
      label: "Regió de dades de Microsoft 365",
      description: "Indica la regió on es desa el correu de Exchange Online (Microsoft 365) segons Consola d’administració › Compte › Regions de dades. Si no es declara, les polítiques que limiten la residència del correu bloquegen la connexió.",
    },
    "mail.imap.region": {
      label: "Regió de dades de IMAP",
      description: "Indica la regió on es desa el correu de IMAP segons Consola d’administració › Compte › Regions de dades. Si no es declara, les polítiques que limiten la residència del correu bloquegen la connexió.",
    },
    "mail.delivery.retentionDays": {
      label: "Conservació dels registres de lliurament",
      description: "Desa el resultat del lliurament del servidor de l’organització per destinatari durant 90 dies per defecte (de 7 dies a 2 anys). No inclou assumpte, text ni adjunts. En vèncer s’esborra amb el registre d’enviament.",
    },
    "mail.imapEnabled": {
      label: "Permet clients IMAP externs",
      description: "Permet accedir a les bústies de l’organització amb clients IMAP externs (Thunderbird, Apple Mail). En desactivar-ho es bloquegen l’accés i l’emissió de credencials.",
    },
    "mail.popEnabled": {
      label: "Permet clients POP externs",
      description: "Permet accedir a les bústies de l’organització amb clients POP3 externs. Desactivat per defecte. En desactivar-ho es bloquegen l’accés i l’emissió de credencials.",
    },
    "mail.security.spamFilterEnabled": {
      label: "Filtra el correu brossa",
      description: "Avalua el correu entrant segons el llindar de l’organització i envia els missatges marcats a Correu brossa o Quarantena.",
    },
    "mail.security.spamThreshold": {
      label: "Llindar de correu brossa (1–20)",
      description: "Es marca com a brossa el correu que iguali o superi aquesta puntuació. De 1 a 20, per defecte 5.",
    },
    "mail.security.spamAction": {
      label: "Acció per al correu brossa",
      description: "Mou els missatges marcats a Correu brossa, posa’ls en quarantena o rebutja’ls en lliurar-los.",
      options: { "spam": "Lliura a Correu brossa", "quarantine": "Posa en quarantena a Correu brossa", "reject": "Rebutja el missatge" },
    },
    "mail.security.virusScanEnabled": {
      label: "Bloqueja el correu i els adjunts infectats",
      description: "Cerca signatures de programari maliciós (inclòs EICAR) als missatges entrants i sortints i als adjunts, i bloqueja els lliuraments infectats.",
    },
    "mail.security.blockExecutableAttachments": {
      label: "Bloqueja els adjunts executables",
      description: "Bloqueja els adjunts amb extensions executables (.exe, .bat, .cmd, .scr, .pif, .com, .vbs) en enviar i rebre correu.",
    },
    "mail.legalSignature": {
      label: "Avís legal obligatori",
      description: "Afegeix l’avís legal de l’organització al final de cada missatge sortint en text sense format i HTML. El remitent no el pot treure.",
    },
    "mail.attachments.maxOutboundBytes": {
      label: "Mida màxima dels adjunts del correu sortint (bytes)",
      description: "Mida total màxima dels adjunts per missatge sortint. Per defecte 25 MB (26.214.400 bytes), com a Google Workspace.",
    },
    "mail.attachments.maxInboundBytes": {
      label: "Mida màxima dels adjunts del correu entrant (bytes)",
      description: "Mida total màxima dels adjunts per missatge entrant. Per defecte 50 MB (52.428.800 bytes), com a Google Workspace.",
    },
    "mail.gateway.enabled": {
      label: "Passarel·la de correu sortint de l’organització",
      description: "Envia el correu sortint de l’organització per la passarel·la de retransmissió SMTP configurada.",
    },
    "mail.gateway.relayDomains": {
      label: "Dominis allotjats amb lliurament per retransmissió SMTP",
      description: "El correu d’OWS utilitza la retransmissió de sortida si el domini del destinatari coincideix exactament. Els altres dominis allotjats mantenen el lliurament local.",
    },
    "mail.gateway.host": {
      label: "Amfitrió de la passarel·la de sortida",
      description: "Nom d’amfitrió de la passarel·la de retransmissió SMTP de l’organització, com ara smtp-relay.example.com.",
    },
    "mail.gateway.port": {
      label: "Port de la passarel·la de sortida",
      description: "Port SMTP de la passarel·la de sortida, 587 per a STARTTLS o 465 per a TLS.",
    },
    "mail.gateway.security": {
      label: "Seguretat de la passarel·la de sortida",
      description: "Tria STARTTLS o TLS per a la passarel·la SMTP de sortida. Només es permet ometre el xifratge en proves de bucle local.",
      options: { "starttls": "STARTTLS", "tls": "TLS", "none": "Sense xifratge" },
    },
    "mail.gateway.user": {
      label: "Usuari de la passarel·la de sortida",
      description: "Usuari opcional per autenticar-se a la passarel·la SMTP de sortida.",
    },
    "mail.gateway.secret": {
      label: "Contrasenya de la passarel·la de sortida",
      description: "Contrasenya opcional de la passarel·la SMTP de sortida. Es desa xifrada al servidor.",
    },
    "mail.gateway.from": {
      label: "Adreça del remitent de la passarel·la de sortida",
      description: "Adreça verificada per a MAIL FROM i From en retransmetre correu extern, com ara no-reply@example.com. Deixa-la en blanc per conservar l’adreça de cada bústia.",
    },
    "mail.gateway.fromName": {
      label: "Nom del remitent de la passarel·la de sortida",
      description: "Nom opcional que es mostra amb l’adreça del remitent de la passarel·la de sortida.",
    },
    "mail.google.authorizeEndpoint": {
      label: "Adreça d’accés de Google",
      description: "Punt d’autorització OAuth de Google. Canvia-ho només si utilitzes un núvol nacional o un servei de retransmissió propi.",
    },
    "mail.google.tokenEndpoint": {
      label: "Adreça del testimoni de Google",
      description: "Punt del testimoni OAuth de Google. Canvia-ho només si utilitzes un núvol nacional o un servei de retransmissió propi.",
    },
    "mail.google.revokeEndpoint": {
      label: "Adreça de revocació de testimonis de Google",
      description: "Punt de revocació de testimonis OAuth de Google. Canvia-ho només si utilitzes un núvol nacional o un servei de retransmissió propi.",
    },
    "mail.google.apiEndpoint": {
      label: "Adreça de l’API de Gmail",
      description: "Adreça de l’API de Gmail. Canvia-ho només si utilitzes un núvol nacional o un servei de retransmissió propi.",
    },
    "mail.microsoft.loginEndpoint": {
      label: "Adreça d’accés de Microsoft",
      description: "Adreça d’accés de Microsoft Entra sense l’inquilí. Canvia-ho només si utilitzes un núvol nacional o un servei de retransmissió propi.",
    },
    "mail.microsoft.graphEndpoint": {
      label: "Adreça de Microsoft Graph",
      description: "Adreça de Microsoft Graph. Canvia-ho només si utilitzes un núvol nacional o un servei de retransmissió propi.",
    },
    "mail.undoSendSeconds": {
      label: "Termini per desfer l’enviament",
      description: "Temps d’espera abans d’enviar un missatge. S’aplica fins que cada membre tria el seu propi termini.",
      options: { "5": "5 segons", "10": "10 segons", "15": "15 segons", "20": "20 segons", "30": "30 segons" },
    },
  },
  "it-IT": {
    "mail.external.inbound": {
      label: "Posta esterna in arrivo",
      description: "Consenti solo la posta interna, le risposte ai messaggi inviati, i domini selezionati o tutti i mittenti esterni.",
      options: { "internal": "Solo interna", "replies": "Solo risposte", "domains": "Domini selezionati", "all": "Tutti i mittenti" },
    },
    "mail.external.domains": {
      label: "Domini dei mittenti consentiti",
      description: "Se si selezionano i domini, quello del mittente deve corrispondere esattamente a uno in elenco.",
    },
    "mail.external.outbound": {
      label: "Invia posta esterna",
      description: "Consenti a questo mittente di inviare messaggi fuori dall’organizzazione.",
    },
    "mail.selfHosted": {
      label: "Posta su server proprio",
      description: "Usa il server di posta nativo dell’organizzazione. Se disattivato, l’area non vi si collega. I membri possono ancora collegare caselle esterne secondo i criteri applicabili.",
    },
    "mail.native.mode": {
      label: "Server di posta",
      description: "Disattiva il servizio, esegui un test locale sull’host dell’area solo per il dominio dimostrativo openworkspace.test (ows add mail --test) o collega open-workspace-mail tramite socket Unix, HTTP o HTTPS.",
      options: { "off": "Disattivato", "test": "Test locale", "connected": "Connetti al servizio di posta" },
    },
    "mail.native.url": {
      label: "Indirizzo del server di posta",
      description: "Indirizzo di open-workspace-mail per l’area, ad esempio unix:///var/run/open-workspace-mail.sock, http://127.0.0.1:8026 nei test o https://mail-internal.example.com in un cluster.",
    },
    "mail.native.secret": {
      label: "Segreto interno del server di posta",
      description: "Segreto Bearer condiviso per le chiamate all’API interna di open-workspace-mail. Il server cifra questo valore e non lo mostra mai nella pagina o nei log.",
    },
    "mail.import.personal": {
      label: "Consenti ai membri di importare la propria posta",
      description: "I membri possono accedere alla casella di origine e copiare i messaggi nella casella personale assegnata dall’organizzazione. Restano validi i limiti sui server IMAP e sulla residenza dei dati.",
    },
    "mail.import.url": {
      label: "Servizio privato di importazione della posta",
      description: "Servizio di migrazione attendibile della distribuzione. Riceve le credenziali della casella per l’importazione. Fuori dal loopback è richiesto HTTPS.",
    },
    "mail.import.secret": {
      label: "Credenziale del servizio di importazione della posta",
      description: "Credenziale condivisa con il servizio di importazione privato per l’intera distribuzione, cifrata sul server dell’area.",
    },
    "mail.sync.mode": {
      label: "Modalità di sincronizzazione",
      description: "La sincronizzazione intelligente controlla in background le caselle di lavoro personali. Su richiesta le controlla solo durante l’uso della posta.",
      options: { "smart": "Sincronizzazione intelligente", "onDemand": "Su richiesta" },
    },
    "mail.sync.days": {
      label: "Memorizza nella cache la posta recente",
      description: "La cache limitata in memoria conserva solo i riepiloghi recenti e i messaggi aperti. È ancora possibile cercare i messaggi precedenti.",
      options: { "7": "7 giorni", "30": "30 giorni", "90": "90 giorni" },
    },
    "mail.sync.background": {
      label: "Ricevi notifiche con Posta chiusa",
      description: "Notifica i nuovi messaggi anche a posta chiusa, rispettando le preferenze personali.",
    },
    "mail.externalAccounts.allowed": {
      label: "Consenti account di posta esterni",
      description: "Consente di collegare e sincronizzare caselle esterne personali (Gmail, Microsoft 365 e IMAP/SMTP). Se disattivato, impedisce in tutta l’organizzazione nuove connessioni esterne e la lettura, sincronizzazione e invio di posta esterna.",
    },
    "mail.connect.providers": {
      label: "Caselle di posta collegabili",
      description: "Scegli tra gmail (Gmail), microsoft (Microsoft 365), imap (IMAP/SMTP). Per i primi due configura anche l’applicazione dell’organizzazione qui sotto.",
    },
    "mail.imap.preset": {
      label: "Server di posta suggeriti",
      description: "Host, porte e cifratura IMAP e SMTP suggeriti nella configurazione della posta. Entrambi i server devono essere consentiti.",
    },
    "mail.imap.servers": {
      label: "Server IMAP e SMTP consentiti",
      description: "Indica il nome host IMAP e SMTP (imap.example.com) o un intero dominio (*.example.com). L’elenco è inizialmente vuoto. I server non elencati vengono rifiutati.",
    },
    "mail.google.clientId": {
      label: "ID client dell’applicazione Google",
      description: "ID client OAuth dell’applicazione web interna dell’organizzazione su Google. Le app interne non richiedono la verifica degli ambiti con restrizioni di Gmail. Usa l’URI di reindirizzamento indicato in «Console di amministrazione › App › Posta».",
    },
    "mail.google.clientSecret": {
      label: "Segreto client dell’applicazione Google",
      description: "Segreto client di questa applicazione. Il server cifra questo valore e non lo mostra mai nella pagina o nei log.",
    },
    "mail.microsoft.clientId": {
      label: "ID client dell’applicazione Microsoft",
      description: "ID applicazione (client) registrato dall’organizzazione in Microsoft Entra. Un amministratore deve approvare le autorizzazioni delegate Mail.ReadWrite, Mail.Send, Mail.ReadWrite.Shared, Mail.Send.Shared, User.Read. Usa l’URI di reindirizzamento indicato in «Console di amministrazione › App › Posta».",
    },
    "mail.microsoft.tenant": {
      label: "Tenant Microsoft",
      description: "ID o dominio del tenant Microsoft Entra autorizzato. Inserisci organizations per consentire qualsiasi account di lavoro.",
    },
    "mail.microsoft.clientSecret": {
      label: "Segreto client dell’applicazione Microsoft",
      description: "Segreto client di questa applicazione. Il server cifra questo valore e non lo mostra mai nella pagina o nei log.",
    },
    "mail.google.serviceAccount": {
      label: "Chiave dell’account di servizio Google per le caselle delegate",
      description: "Chiave JSON dell’account di servizio con delega a livello di dominio per https://www.googleapis.com/auth/gmail.modify concessa dagli amministratori Google Workspace in Sicurezza › Controlli API. L’area verifica con Google l’accettazione della delega Gmail e agisce solo per conto della persona interessata. Senza chiave non sono disponibili caselle delegate. Il server cifra questo valore e non lo mostra mai nella pagina o nei log.",
    },
    "mail.microsoft.sharedMailboxes": {
      label: "Caselle condivise Microsoft 365 disponibili nella ricerca",
      description: "Indica l’indirizzo o Nome <indirizzo>. Microsoft Graph non elenca le caselle condivise. L’area interroga Microsoft 365 per ciascuna con l’account del membro e mostra solo quelle accessibili. Le altre si possono aprire per indirizzo.",
    },
    "mail.imap.oauth.authorizeEndpoint": {
      label: "Indirizzo di accesso OAuth dei server IMAP",
      description: "Endpoint di autorizzazione OAuth 2.0 dei server IMAP e SMTP, ad esempio https://sso.example.com/oauth2/authorize. Con l’indirizzo del token e l’ID client, i membri accedono qui senza password dell’app. I server usano OAUTHBEARER (RFC 7628) o XOAUTH2. Usa HTTPS o un indirizzo su questa macchina.",
    },
    "mail.imap.oauth.tokenEndpoint": {
      label: "Indirizzo del token OAuth dei server IMAP",
      description: "Endpoint del token OAuth 2.0 dello stesso server di autorizzazione. Usa HTTPS o un indirizzo su questa macchina.",
    },
    "mail.imap.oauth.clientId": {
      label: "ID client OAuth dei server IMAP",
      description: "ID client dell’applicazione dell’organizzazione su questo server di autorizzazione. Usa l’URI di reindirizzamento indicato in «Console di amministrazione › App › Posta».",
    },
    "mail.imap.oauth.clientSecret": {
      label: "Segreto client OAuth dei server IMAP",
      description: "Segreto client dell’applicazione, se presente. Il server cifra questo valore e non lo mostra mai nella pagina o nei log.",
    },
    "mail.imap.oauth.scope": {
      label: "Ambiti OAuth dei server IMAP",
      description: "Separa con spazi gli ambiti di accesso tramite token a IMAP e SMTP, ad esempio Gmail (https://mail.google.com/), Exchange Online (https://outlook.office.com/IMAP.AccessAsUser.All https://outlook.office.com/SMTP.Send offline_access). Includi offline_access se il server richiede una richiesta esplicita del token di aggiornamento.",
    },
    "mail.google.region": {
      label: "Regione dei dati di Gmail",
      description: "Specifica la regione di archiviazione della posta di Gmail (Google Workspace) come indicato in Console di amministrazione › Account › Regioni dei dati. Se omessa, i criteri che limitano la residenza della posta bloccano la connessione.",
    },
    "mail.microsoft.region": {
      label: "Regione dei dati di Microsoft 365",
      description: "Specifica la regione di archiviazione della posta di Exchange Online (Microsoft 365) come indicato in Console di amministrazione › Account › Regioni dei dati. Se omessa, i criteri che limitano la residenza della posta bloccano la connessione.",
    },
    "mail.imap.region": {
      label: "Regione dei dati di IMAP",
      description: "Specifica la regione di archiviazione della posta di IMAP come indicato in Console di amministrazione › Account › Regioni dei dati. Se omessa, i criteri che limitano la residenza della posta bloccano la connessione.",
    },
    "mail.delivery.retentionDays": {
      label: "Conservazione dei registri di recapito",
      description: "Conserva l’esito di recapito del server dell’organizzazione per destinatario, per 90 giorni di norma (da 7 giorni a 2 anni). Esclude oggetto, testo e allegati. Alla scadenza viene eliminato con il registro di invio.",
    },
    "mail.imapEnabled": {
      label: "Consenti client IMAP esterni",
      description: "Consente l’accesso alle caselle dell’organizzazione con client IMAP esterni (Thunderbird, Apple Mail). La disattivazione blocca l’accesso e il rilascio di credenziali.",
    },
    "mail.popEnabled": {
      label: "Consenti client POP esterni",
      description: "Consente l’accesso alle caselle dell’organizzazione con client POP3 esterni. Disattivato per impostazione predefinita. La disattivazione blocca l’accesso e il rilascio di credenziali.",
    },
    "mail.security.spamFilterEnabled": {
      label: "Filtra i messaggi di spam",
      description: "Controlla la posta in arrivo in base alla soglia dell’organizzazione e sposta i messaggi segnalati in Spam o in quarantena.",
    },
    "mail.security.spamThreshold": {
      label: "Soglia spam (1–20)",
      description: "I messaggi con punteggio pari o superiore alla soglia sono segnalati come spam. Da 1 a 20, valore predefinito 5.",
    },
    "mail.security.spamAction": {
      label: "Azione per lo spam",
      description: "Sposta i messaggi segnalati in Spam, mettili in quarantena o rifiutali alla consegna.",
      options: { "spam": "Recapita in Spam", "quarantine": "Metti in quarantena in Spam", "reject": "Rifiuta messaggio" },
    },
    "mail.security.virusScanEnabled": {
      label: "Blocca messaggi e allegati infetti",
      description: "Cerca firme di malware (incluso EICAR) nei messaggi in entrata e uscita e nei relativi allegati e blocca la consegna di quelli infetti.",
    },
    "mail.security.blockExecutableAttachments": {
      label: "Blocca allegati eseguibili",
      description: "Blocca gli allegati con estensioni eseguibili (.exe, .bat, .cmd, .scr, .pif, .com, .vbs) in entrata e in uscita.",
    },
    "mail.legalSignature": {
      label: "Nota legale obbligatoria",
      description: "Aggiunge automaticamente la nota legale dell’organizzazione alla fine di ogni messaggio in uscita in testo normale e HTML. Il mittente non può rimuoverla.",
    },
    "mail.attachments.maxOutboundBytes": {
      label: "Dimensione massima degli allegati della posta in uscita (byte)",
      description: "Dimensione massima complessiva degli allegati per messaggio in uscita. Come in Google Workspace, il valore predefinito è 25 MB (26.214.400 byte).",
    },
    "mail.attachments.maxInboundBytes": {
      label: "Dimensione massima degli allegati della posta in arrivo (byte)",
      description: "Dimensione massima complessiva degli allegati per messaggio in arrivo. Come in Google Workspace, il valore predefinito è 50 MB (52.428.800 byte).",
    },
    "mail.gateway.enabled": {
      label: "Gateway di posta in uscita dell’organizzazione",
      description: "Instrada la posta in uscita dell’organizzazione tramite il gateway di inoltro SMTP configurato.",
    },
    "mail.gateway.relayDomains": {
      label: "Domini ospitati con recapito tramite inoltro SMTP",
      description: "La posta OWS usa l’inoltro in uscita se il dominio del destinatario coincide esattamente. Gli altri domini ospitati mantengono il recapito locale.",
    },
    "mail.gateway.host": {
      label: "Host del gateway in uscita",
      description: "Nome host del gateway di inoltro SMTP dell’organizzazione, ad esempio smtp-relay.example.com.",
    },
    "mail.gateway.port": {
      label: "Porta del gateway in uscita",
      description: "Porta SMTP del gateway in uscita, 587 per STARTTLS o 465 per TLS.",
    },
    "mail.gateway.security": {
      label: "Sicurezza del gateway in uscita",
      description: "Scegli STARTTLS o TLS per il gateway SMTP in uscita. Nessuna cifratura solo per i test di loopback.",
      options: { "starttls": "STARTTLS", "tls": "TLS", "none": "Senza cifratura" },
    },
    "mail.gateway.user": {
      label: "Nome utente del gateway in uscita",
      description: "Nome utente facoltativo per l’autenticazione sul gateway SMTP in uscita.",
    },
    "mail.gateway.secret": {
      label: "Password del gateway in uscita",
      description: "Password facoltativa per il gateway SMTP in uscita, archiviata in forma cifrata sul server.",
    },
    "mail.gateway.from": {
      label: "Indirizzo del mittente del gateway in uscita",
      description: "Indirizzo verificato per MAIL FROM e From nell’inoltro esterno, ad esempio no-reply@example.com. Lascia vuoto per mantenere l’indirizzo di ogni casella.",
    },
    "mail.gateway.fromName": {
      label: "Nome del mittente del gateway in uscita",
      description: "Nome facoltativo mostrato con l’indirizzo del mittente del gateway in uscita.",
    },
    "mail.google.authorizeEndpoint": {
      label: "Indirizzo di accesso Google",
      description: "Endpoint di autorizzazione OAuth di Google. Modifica solo per un cloud nazionale o un servizio di inoltro proprio.",
    },
    "mail.google.tokenEndpoint": {
      label: "Indirizzo del token Google",
      description: "Endpoint del token OAuth di Google. Modifica solo per un cloud nazionale o un servizio di inoltro proprio.",
    },
    "mail.google.revokeEndpoint": {
      label: "Indirizzo di revoca dei token Google",
      description: "Endpoint di revoca dei token OAuth di Google. Modifica solo per un cloud nazionale o un servizio di inoltro proprio.",
    },
    "mail.google.apiEndpoint": {
      label: "Indirizzo dell’API Gmail",
      description: "Indirizzo dell’API Gmail. Modifica solo per un cloud nazionale o un servizio di inoltro proprio.",
    },
    "mail.microsoft.loginEndpoint": {
      label: "Indirizzo di accesso Microsoft",
      description: "Indirizzo di accesso Microsoft Entra senza tenant. Modifica solo per un cloud nazionale o un servizio di inoltro proprio.",
    },
    "mail.microsoft.graphEndpoint": {
      label: "Indirizzo di Microsoft Graph",
      description: "Indirizzo di Microsoft Graph. Modifica solo per un cloud nazionale o un servizio di inoltro proprio.",
    },
    "mail.undoSendSeconds": {
      label: "Tempo per annullare l’invio",
      description: "Tempo di attesa prima dell’invio di un messaggio. Vale finché il membro non sceglie una durata diversa.",
      options: { "5": "5 secondi", "10": "10 secondi", "15": "15 secondi", "20": "20 secondi", "30": "30 secondi" },
    },
  },
  "pt-BR": {
    "mail.external.inbound": {
      label: "E-mails externos recebidos",
      description: "Permita apenas e-mails internos, respostas a mensagens enviadas, domínios selecionados ou todos os remetentes externos.",
      options: { "internal": "Apenas internos", "replies": "Apenas respostas", "domains": "Domínios selecionados", "all": "Todos os remetentes" },
    },
    "mail.external.domains": {
      label: "Domínios de remetentes permitidos",
      description: "Ao selecionar domínios, o do remetente deve corresponder exatamente a um da lista.",
    },
    "mail.external.outbound": {
      label: "Enviar e-mails externos",
      description: "Permita que este remetente envie mensagens para fora da organização.",
    },
    "mail.selfHosted": {
      label: "E-mail auto-hospedado",
      description: "Usa o servidor de e-mail nativo da organização. Se desativado, o espaço não se conecta a ele. Os membros ainda podem conectar caixas externas conforme a política.",
    },
    "mail.native.mode": {
      label: "Servidor de e-mail",
      description: "Desative o serviço, teste no host do espaço apenas para o domínio de demonstração openworkspace.test (ows add mail --test) ou conecte open-workspace-mail por socket Unix, HTTP ou HTTPS.",
      options: { "off": "Desativado", "test": "Teste local", "connected": "Conectar ao serviço de e-mail" },
    },
    "mail.native.url": {
      label: "Endereço do servidor de e-mail",
      description: "Endereço de acesso do espaço ao open-workspace-mail, como unix:///var/run/open-workspace-mail.sock, http://127.0.0.1:8026 em testes ou https://mail-internal.example.com em um cluster.",
    },
    "mail.native.secret": {
      label: "Segredo interno do servidor de e-mail",
      description: "Segredo Bearer compartilhado para chamadas à API interna do open-workspace-mail. O servidor criptografa esse valor e nunca o exibe na página nem nos registros.",
    },
    "mail.import.personal": {
      label: "Permitir que os membros importem seus e-mails",
      description: "Os membros podem entrar na caixa de origem e copiar mensagens para a caixa pessoal atribuída pela organização. Continuam valendo a lista de servidores IMAP permitidos e a política de residência dos dados.",
    },
    "mail.import.url": {
      label: "Serviço privado de importação de e-mails",
      description: "Serviço de migração confiável desta instalação. Recebe as credenciais da caixa na importação. HTTPS é obrigatório fora da interface de loopback.",
    },
    "mail.import.secret": {
      label: "Credencial do serviço de importação de e-mails",
      description: "Credencial compartilhada pela instalação com o serviço privado de importação, criptografada no servidor do espaço.",
    },
    "mail.sync.mode": {
      label: "Modo de sincronização",
      description: "A sincronização inteligente verifica as caixas de trabalho pessoais em segundo plano. Sob demanda, só verifica durante o uso do e-mail.",
      options: { "smart": "Sincronização inteligente", "onDemand": "Sob demanda" },
    },
    "mail.sync.days": {
      label: "Armazenar e-mails recentes em cache",
      description: "O cache limitado em memória só guarda resumos recentes e mensagens abertas. E-mails antigos continuam disponíveis na pesquisa.",
      options: { "7": "7 dias", "30": "30 dias", "90": "90 dias" },
    },
    "mail.sync.background": {
      label: "Receber notificações com o E-mail fechado",
      description: "Notifica sobre novas mensagens mesmo com o e-mail fechado, conforme as preferências pessoais.",
    },
    "mail.externalAccounts.allowed": {
      label: "Permitir contas de e-mail externas",
      description: "Permite conectar e sincronizar caixas externas pessoais (Gmail, Microsoft 365 e IMAP/SMTP). Desativar bloqueia novas conexões externas e a leitura, sincronização e envio de e-mails externos em toda a organização.",
    },
    "mail.connect.providers": {
      label: "Caixas de e-mail que podem ser conectadas",
      description: "Escolha entre gmail (Gmail), microsoft (Microsoft 365), imap (IMAP/SMTP). Para os dois primeiros, configure também o aplicativo da organização abaixo.",
    },
    "mail.imap.preset": {
      label: "Servidores de e-mail sugeridos",
      description: "Hosts, portas e criptografia IMAP e SMTP sugeridos na configuração do e-mail. Ambos os servidores devem ser permitidos.",
    },
    "mail.imap.servers": {
      label: "Servidores IMAP e SMTP permitidos",
      description: "Informe o host IMAP e SMTP (imap.example.com) ou todo um domínio (*.example.com). A lista começa vazia. Servidores não listados são recusados.",
    },
    "mail.google.clientId": {
      label: "ID do cliente do aplicativo Google",
      description: "ID do cliente OAuth do aplicativo da Web interno da organização no Google. Apps internos dispensam a análise de escopos restritos do Gmail. Use o URI de redirecionamento exibido em “Console do administrador › Apps › E-mail”.",
    },
    "mail.google.clientSecret": {
      label: "Segredo do cliente do aplicativo Google",
      description: "Segredo do cliente deste aplicativo. O servidor criptografa esse valor e nunca o exibe na página nem nos registros.",
    },
    "mail.microsoft.clientId": {
      label: "ID do cliente do aplicativo Microsoft",
      description: "ID do aplicativo (cliente) registrado pela organização no Microsoft Entra. Um administrador deve aprovar as permissões delegadas Mail.ReadWrite, Mail.Send, Mail.ReadWrite.Shared, Mail.Send.Shared, User.Read. Use o URI de redirecionamento exibido em “Console do administrador › Apps › E-mail”.",
    },
    "mail.microsoft.tenant": {
      label: "Locatário da Microsoft",
      description: "ID ou domínio do locatário do Microsoft Entra autorizado. Use organizations para permitir qualquer conta corporativa.",
    },
    "mail.microsoft.clientSecret": {
      label: "Segredo do cliente do aplicativo Microsoft",
      description: "Segredo do cliente deste aplicativo. O servidor criptografa esse valor e nunca o exibe na página nem nos registros.",
    },
    "mail.google.serviceAccount": {
      label: "Chave da conta de serviço Google para caixas delegadas",
      description: "Chave JSON da conta de serviço com delegação em todo o domínio para https://www.googleapis.com/auth/gmail.modify concedida pelos administradores do Google Workspace em Segurança › Controles de API. O espaço confirma com o Google a aceitação da delegação do Gmail e age apenas em nome dessa pessoa. Sem chave, não há caixas delegadas disponíveis. O servidor criptografa esse valor e nunca o exibe na página nem nos registros.",
    },
    "mail.microsoft.sharedMailboxes": {
      label: "Caixas compartilhadas do Microsoft 365 disponíveis na pesquisa",
      description: "Informe o endereço ou Nome <endereço>. Como o Microsoft Graph não lista caixas compartilhadas, o espaço consulta cada uma no Microsoft 365 com a conta do membro e mostra só as acessíveis. As demais podem ser abertas pelo endereço.",
    },
    "mail.imap.oauth.authorizeEndpoint": {
      label: "Endereço de login OAuth dos servidores IMAP",
      description: "Endpoint de autorização OAuth 2.0 dos servidores IMAP e SMTP, como https://sso.example.com/oauth2/authorize. Com o endereço do token e o ID do cliente, os membros entram ali sem senha de app. Os servidores usam OAUTHBEARER (RFC 7628) ou XOAUTH2. Use HTTPS ou um endereço desta máquina.",
    },
    "mail.imap.oauth.tokenEndpoint": {
      label: "Endereço do token OAuth dos servidores IMAP",
      description: "Endpoint do token OAuth 2.0 do mesmo servidor de autorização. Use HTTPS ou um endereço desta máquina.",
    },
    "mail.imap.oauth.clientId": {
      label: "ID do cliente OAuth dos servidores IMAP",
      description: "ID do cliente do aplicativo da organização nesse servidor de autorização. Use o URI de redirecionamento exibido em “Console do administrador › Apps › E-mail”.",
    },
    "mail.imap.oauth.clientSecret": {
      label: "Segredo do cliente OAuth dos servidores IMAP",
      description: "Segredo do cliente do aplicativo, se houver. O servidor criptografa esse valor e nunca o exibe na página nem nos registros.",
    },
    "mail.imap.oauth.scope": {
      label: "Escopos OAuth dos servidores IMAP",
      description: "Separe por espaços os escopos de login por token em IMAP e SMTP, como Gmail (https://mail.google.com/), Exchange Online (https://outlook.office.com/IMAP.AccessAsUser.All https://outlook.office.com/SMTP.Send offline_access). Inclua offline_access se o servidor exigir uma solicitação explícita do token de atualização.",
    },
    "mail.google.region": {
      label: "Região de dados de Gmail",
      description: "Indique onde o e-mail de Gmail (Google Workspace) é armazenado conforme Console do administrador › Conta › Regiões de dados. Sem região declarada, políticas que restringem a residência das mensagens bloqueiam a conexão.",
    },
    "mail.microsoft.region": {
      label: "Região de dados de Microsoft 365",
      description: "Indique onde o e-mail de Exchange Online (Microsoft 365) é armazenado conforme Console do administrador › Conta › Regiões de dados. Sem região declarada, políticas que restringem a residência das mensagens bloqueiam a conexão.",
    },
    "mail.imap.region": {
      label: "Região de dados de IMAP",
      description: "Indique onde o e-mail de IMAP é armazenado conforme Console do administrador › Conta › Regiões de dados. Sem região declarada, políticas que restringem a residência das mensagens bloqueiam a conexão.",
    },
    "mail.delivery.retentionDays": {
      label: "Retenção de registros de entrega",
      description: "Guarda o resultado da entrega do servidor da organização por destinatário por 90 dias por padrão (de 7 dias a 2 anos). Não inclui assunto, texto nem anexos. Ao expirar, é excluído com o registro de envio.",
    },
    "mail.imapEnabled": {
      label: "Permitir clientes IMAP externos",
      description: "Permite acessar as caixas da organização com clientes IMAP externos (Thunderbird, Apple Mail). esativar bloqueia o acesso e a emissão de credenciais.",
    },
    "mail.popEnabled": {
      label: "Permitir clientes POP externos",
      description: "Permite acessar as caixas da organização com clientes POP3 externos. Desativado por padrão. Desativado por padrão. esativar bloqueia o acesso e a emissão de credenciais.",
    },
    "mail.security.spamFilterEnabled": {
      label: "Filtrar spam",
      description: "Verifica os e-mails recebidos pelo limite de spam da organização e move os sinalizados para Spam ou Quarentena.",
    },
    "mail.security.spamThreshold": {
      label: "Limite de spam (1–20)",
      description: "Mensagens com pontuação igual ou superior a esse limite são marcadas como spam. De 1 a 20, padrão 5.",
    },
    "mail.security.spamAction": {
      label: "Ação para spam",
      description: "Mova as mensagens sinalizadas para Spam, coloque em quarentena ou rejeite na entrega.",
      options: { "spam": "Entregar em Spam", "quarantine": "Colocar em quarentena em Spam", "reject": "Recusar mensagem" },
    },
    "mail.security.virusScanEnabled": {
      label: "Bloquear e-mails e anexos infectados",
      description: "Verifica assinaturas de malware (incluindo EICAR) em mensagens recebidas, enviadas e anexos e bloqueia a entrega de mensagens infectadas.",
    },
    "mail.security.blockExecutableAttachments": {
      label: "Bloquear anexos executáveis",
      description: "Bloqueia anexos com extensões executáveis (.exe, .bat, .cmd, .scr, .pif, .com, .vbs) ao enviar e receber e-mails.",
    },
    "mail.legalSignature": {
      label: "Aviso legal obrigatório",
      description: "Adiciona automaticamente o aviso legal da organização ao fim de cada mensagem enviada em texto simples e HTML. O remetente não pode removê-lo.",
    },
    "mail.attachments.maxOutboundBytes": {
      label: "Tamanho máximo dos anexos de e-mail de saída (bytes)",
      description: "Tamanho total máximo dos anexos por e-mail de saída. Como no Google Workspace, o padrão é 25 MB (26.214.400 bytes).",
    },
    "mail.attachments.maxInboundBytes": {
      label: "Tamanho máximo dos anexos de e-mail de entrada (bytes)",
      description: "Tamanho total máximo dos anexos por e-mail de entrada. Como no Google Workspace, o padrão é 50 MB (52.428.800 bytes).",
    },
    "mail.gateway.enabled": {
      label: "Gateway de saída de e-mails da organização",
      description: "Encaminha os e-mails de saída da organização pelo gateway de retransmissão SMTP configurado.",
    },
    "mail.gateway.relayDomains": {
      label: "Domínios hospedados com entrega por retransmissão SMTP",
      description: "O e-mail do OWS usa a retransmissão de saída quando o domínio do destinatário coincide exatamente. Os outros domínios hospedados mantêm a entrega local.",
    },
    "mail.gateway.host": {
      label: "Host do gateway de saída",
      description: "Nome do host do gateway de retransmissão SMTP da organização, como smtp-relay.example.com.",
    },
    "mail.gateway.port": {
      label: "Porta do gateway de saída",
      description: "Porta SMTP do gateway de saída, 587 para STARTTLS ou 465 para TLS.",
    },
    "mail.gateway.security": {
      label: "Segurança do gateway de saída",
      description: "Escolha STARTTLS ou TLS para o gateway SMTP de saída. Sem criptografia apenas em testes de loopback.",
      options: { "starttls": "STARTTLS", "tls": "TLS", "none": "Sem criptografia" },
    },
    "mail.gateway.user": {
      label: "Nome de usuário do gateway de saída",
      description: "Nome de usuário opcional para autenticação no gateway SMTP de saída.",
    },
    "mail.gateway.secret": {
      label: "Senha do gateway de saída",
      description: "Senha opcional do gateway SMTP de saída, armazenada criptografada no servidor.",
    },
    "mail.gateway.from": {
      label: "Endereço do remetente do gateway de saída",
      description: "Endereço verificado para MAIL FROM e From na retransmissão externa, como no-reply@example.com. Deixe em branco para manter o endereço de cada caixa.",
    },
    "mail.gateway.fromName": {
      label: "Nome do remetente do gateway de saída",
      description: "Nome opcional exibido com o endereço do remetente do gateway de saída.",
    },
    "mail.google.authorizeEndpoint": {
      label: "Endereço de login do Google",
      description: "Endpoint de autorização OAuth do Google. Altere apenas para uma nuvem nacional ou um serviço de retransmissão próprio.",
    },
    "mail.google.tokenEndpoint": {
      label: "Endereço do token do Google",
      description: "Endpoint do token OAuth do Google. Altere apenas para uma nuvem nacional ou um serviço de retransmissão próprio.",
    },
    "mail.google.revokeEndpoint": {
      label: "Endereço de revogação de tokens do Google",
      description: "Endpoint de revogação de tokens OAuth do Google. Altere apenas para uma nuvem nacional ou um serviço de retransmissão próprio.",
    },
    "mail.google.apiEndpoint": {
      label: "Endereço da API do Gmail",
      description: "Endereço da API do Gmail. Altere apenas para uma nuvem nacional ou um serviço de retransmissão próprio.",
    },
    "mail.microsoft.loginEndpoint": {
      label: "Endereço de login da Microsoft",
      description: "Endereço de login do Microsoft Entra sem o locatário. Altere apenas para uma nuvem nacional ou um serviço de retransmissão próprio.",
    },
    "mail.microsoft.graphEndpoint": {
      label: "Endereço do Microsoft Graph",
      description: "Endereço do Microsoft Graph. Altere apenas para uma nuvem nacional ou um serviço de retransmissão próprio.",
    },
    "mail.undoSendSeconds": {
      label: "Prazo para desfazer o envio",
      description: "Tempo de espera antes do envio da mensagem. Vale até que cada membro escolha o próprio prazo.",
      options: { "5": "5 segundos", "10": "10 segundos", "15": "15 segundos", "20": "20 segundos", "30": "30 segundos" },
    },
  },
  "ru-RU": {
    "mail.external.inbound": {
      label: "Входящая внешняя почта",
      description: "Разрешите только внутреннюю почту, ответы на отправленные письма, выбранные домены или всех внешних отправителей.",
      options: { "internal": "Только внутри организации", "replies": "Только ответы", "domains": "Выбранные домены", "all": "Все отправители" },
    },
    "mail.external.domains": {
      label: "Разрешённые домены отправителей",
      description: "При выборе доменов домен отправителя должен точно совпадать с одним из указанных в списке.",
    },
    "mail.external.outbound": {
      label: "Отправка внешней почты",
      description: "Разрешить отправителю писать за пределы организации.",
    },
    "mail.selfHosted": {
      label: "Почта на своём сервере",
      description: "Использовать собственный почтовый сервер организации. При отключении рабочая область не подключается к нему. Участники по-прежнему могут подключать внешние ящики согласно правилам.",
    },
    "mail.native.mode": {
      label: "Почтовый сервер",
      description: "Отключите службу, запустите на хосте рабочей области локальный тест только для демонстрационного домена openworkspace.test (ows add mail --test) или подключите open-workspace-mail через сокет Unix, HTTP или HTTPS.",
      options: { "off": "Выключено", "test": "Локальная проверка", "connected": "Подключиться к почтовой службе" },
    },
    "mail.native.url": {
      label: "Адрес почтового сервера",
      description: "Адрес open-workspace-mail для рабочей области, например unix:///var/run/open-workspace-mail.sock, http://127.0.0.1:8026 для теста или https://mail-internal.example.com в кластере.",
    },
    "mail.native.secret": {
      label: "Внутренний секрет почтового сервера",
      description: "Общий секрет Bearer для вызовов внутреннего API open-workspace-mail. Значение хранится на сервере в зашифрованном виде и не попадает на страницу или в журнал.",
    },
    "mail.import.personal": {
      label: "Разрешить участникам импорт своей почты",
      description: "Участники могут войти в исходный ящик и скопировать почту в личный ящик, выделенный организацией. Ограничения на серверы IMAP и размещение данных сохраняются.",
    },
    "mail.import.url": {
      label: "Частная служба импорта почты",
      description: "Доверенная служба переноса почты в этой установке. При импорте ей передаются данные для входа в ящик. Вне петлевого интерфейса требуется HTTPS.",
    },
    "mail.import.secret": {
      label: "Учётные данные службы импорта почты",
      description: "Общие для всей установки данные доступа к частной службе импорта. Хранятся в зашифрованном виде на сервере рабочей области.",
    },
    "mail.sync.mode": {
      label: "Режим синхронизации",
      description: "Умная синхронизация проверяет личные рабочие ящики в фоне. По запросу проверка идёт только во время работы с почтой.",
      options: { "smart": "Умная синхронизация", "onDemand": "По запросу" },
    },
    "mail.sync.days": {
      label: "Кешировать недавние письма",
      description: "В ограниченном кеше памяти сохраняются только недавние сводки и открытые письма. Старые письма доступны для поиска.",
      options: { "7": "7 дней", "30": "30 дней", "90": "90 дней" },
    },
    "mail.sync.background": {
      label: "Уведомлять, даже когда Почта закрыта",
      description: "Уведомляет о новых письмах даже при закрытой почте с учётом личных настроек уведомлений.",
    },
    "mail.externalAccounts.allowed": {
      label: "Разрешить внешние почтовые аккаунты",
      description: "Разрешает подключать и синхронизировать личные внешние ящики (Gmail, Microsoft 365 и IMAP/SMTP). Отключение блокирует новые подключения, чтение, синхронизацию и отправку внешней почты во всей организации.",
    },
    "mail.connect.providers": {
      label: "Доступные для подключения почтовые ящики",
      description: "Варианты подключения — gmail (Gmail), microsoft (Microsoft 365), imap (IMAP/SMTP). Для первых двух также настройте приложение организации ниже.",
    },
    "mail.imap.preset": {
      label: "Рекомендуемые почтовые серверы",
      description: "Хосты, порты и шифрование IMAP и SMTP, предлагаемые при настройке почты. Оба сервера должны быть разрешены.",
    },
    "mail.imap.servers": {
      label: "Разрешённые серверы IMAP и SMTP",
      description: "Укажите имя хоста IMAP и SMTP (imap.example.com) или все хосты домена (*.example.com). По умолчанию список пуст. Серверы вне списка запрещены.",
    },
    "mail.google.clientId": {
      label: "Идентификатор клиента приложения Google",
      description: "Идентификатор клиента OAuth внутреннего веб-приложения организации в Google. Для внутреннего приложения не нужна проверка ограниченных разрешений Gmail. Используйте URI перенаправления из раздела «Консоль администратора › Приложения › Почта».",
    },
    "mail.google.clientSecret": {
      label: "Секрет клиента приложения Google",
      description: "Секрет клиента этого приложения. Значение хранится на сервере в зашифрованном виде и не попадает на страницу или в журнал.",
    },
    "mail.microsoft.clientId": {
      label: "Идентификатор клиента приложения Microsoft",
      description: "Идентификатор приложения (клиента), зарегистрированного организацией в Microsoft Entra. Администратор должен одобрить делегированные разрешения Mail.ReadWrite, Mail.Send, Mail.ReadWrite.Shared, Mail.Send.Shared, User.Read. Используйте URI перенаправления из раздела «Консоль администратора › Приложения › Почта».",
    },
    "mail.microsoft.tenant": {
      label: "Клиент Microsoft",
      description: "Идентификатор или домен клиента Microsoft Entra для входа. Укажите organizations для всех рабочих аккаунтов.",
    },
    "mail.microsoft.clientSecret": {
      label: "Секрет клиента приложения Microsoft",
      description: "Секрет клиента этого приложения. Значение хранится на сервере в зашифрованном виде и не попадает на страницу или в журнал.",
    },
    "mail.google.serviceAccount": {
      label: "Ключ сервисного аккаунта Google для делегированных ящиков",
      description: "Ключ JSON сервисного аккаунта с делегированием для всего домена в области https://www.googleapis.com/auth/gmail.modify, выданным администраторами Google Workspace в разделе «Безопасность › Управление API». Рабочая область проверяет у Google принятие делегирования Gmail и действует только от имени этого пользователя. Без ключа делегированные ящики недоступны. Значение хранится на сервере в зашифрованном виде и не попадает на страницу или в журнал.",
    },
    "mail.microsoft.sharedMailboxes": {
      label: "Общие ящики Microsoft 365, доступные в поиске",
      description: "Укажите адрес или Имя <адрес>. Microsoft Graph не выдаёт список общих ящиков, поэтому каждый проверяется в Microsoft 365 от имени участника. Видны только доступные ящики. Другие можно открыть по адресу.",
    },
    "mail.imap.oauth.authorizeEndpoint": {
      label: "Адрес входа OAuth для серверов IMAP",
      description: "Адрес авторизации OAuth 2.0 серверов IMAP и SMTP, например https://sso.example.com/oauth2/authorize. Если задать адрес токена и идентификатор клиента, участники входят здесь без пароля приложения, а серверы используют OAUTHBEARER (RFC 7628) или XOAUTH2. Используйте HTTPS или адрес на этом компьютере.",
    },
    "mail.imap.oauth.tokenEndpoint": {
      label: "Адрес токена OAuth для серверов IMAP",
      description: "Адрес получения токена OAuth 2.0 того же сервера авторизации. Используйте HTTPS или адрес на этом компьютере.",
    },
    "mail.imap.oauth.clientId": {
      label: "Идентификатор клиента OAuth для серверов IMAP",
      description: "Идентификатор клиента приложения организации на этом сервере авторизации. Используйте URI перенаправления из раздела «Консоль администратора › Приложения › Почта».",
    },
    "mail.imap.oauth.clientSecret": {
      label: "Секрет клиента OAuth для серверов IMAP",
      description: "Секрет клиента приложения, если он есть. Значение хранится на сервере в зашифрованном виде и не попадает на страницу или в журнал.",
    },
    "mail.imap.oauth.scope": {
      label: "Области доступа OAuth для серверов IMAP",
      description: "Перечислите через пробел области доступа для входа по токену на IMAP и SMTP, например Gmail (https://mail.google.com/), Exchange Online (https://outlook.office.com/IMAP.AccessAsUser.All https://outlook.office.com/SMTP.Send offline_access). Добавьте offline_access, если сервер требует явного запроса токена обновления.",
    },
    "mail.google.region": {
      label: "Регион хранения данных Gmail",
      description: "Укажите регион хранения почты Gmail (Google Workspace) из раздела «Консоль администратора › Аккаунт › Регионы хранения данных». Если оставить поле пустым, политика ограничения размещения почты заблокирует подключение.",
    },
    "mail.microsoft.region": {
      label: "Регион хранения данных Microsoft 365",
      description: "Укажите регион хранения почты Exchange Online (Microsoft 365) из раздела «Консоль администратора › Аккаунт › Регионы хранения данных». Если оставить поле пустым, политика ограничения размещения почты заблокирует подключение.",
    },
    "mail.imap.region": {
      label: "Регион хранения данных IMAP",
      description: "Укажите регион хранения почты IMAP из раздела «Консоль администратора › Аккаунт › Регионы хранения данных». Если оставить поле пустым, политика ограничения размещения почты заблокирует подключение.",
    },
    "mail.delivery.retentionDays": {
      label: "Срок хранения записей о доставке",
      description: "Результат доставки с сервера организации каждому получателю хранится от 7 дней до 2 лет, по умолчанию 90 дней. Запись не содержит темы, текста и вложений и по истечении срока удаляется вместе с записью об отправке.",
    },
    "mail.imapEnabled": {
      label: "Разрешить внешние клиенты IMAP",
      description: "Разрешает доступ к ящикам организации через внешние клиенты IMAP (Thunderbird, Apple Mail). Отключение запрещает доступ и выдачу учётных данных.",
    },
    "mail.popEnabled": {
      label: "Разрешить внешние клиенты POP",
      description: "Разрешает доступ к ящикам организации через внешние клиенты POP3. По умолчанию выключено. Отключение запрещает доступ и выдачу учётных данных.",
    },
    "mail.security.spamFilterEnabled": {
      label: "Фильтровать спам",
      description: "Проверяет входящие письма по порогу спама организации и перемещает отмеченные в спам или карантин.",
    },
    "mail.security.spamThreshold": {
      label: "Порог спама (1–20)",
      description: "Входящие письма с оценкой не ниже порога помечаются как спам. От 1 до 20, по умолчанию 5.",
    },
    "mail.security.spamAction": {
      label: "Действие со спамом",
      description: "Переместить отмеченные письма в спам, поместить в карантин или отклонить при доставке.",
      options: { "spam": "Доставить в папку «Спам»", "quarantine": "Поместить в карантин в папке «Спам»", "reject": "Отклонить письмо" },
    },
    "mail.security.virusScanEnabled": {
      label: "Блокировать заражённые письма и вложения",
      description: "Проверяет входящие и исходящие письма и вложения на сигнатуры вредоносных программ (включая EICAR) и блокирует доставку заражённых писем.",
    },
    "mail.security.blockExecutableAttachments": {
      label: "Блокировать исполняемые вложения",
      description: "Блокирует вложения с расширениями исполняемых файлов (.exe, .bat, .cmd, .scr, .pif, .com, .vbs) во входящей и исходящей почте.",
    },
    "mail.legalSignature": {
      label: "Обязательное правовое уведомление",
      description: "Автоматически добавляет правовое уведомление организации в конец всех исходящих писем в обычном тексте и HTML. Отправитель не может его удалить.",
    },
    "mail.attachments.maxOutboundBytes": {
      label: "Максимальный размер вложений исходящего письма в байтах",
      description: "Общий размер вложений одного исходящего письма. Как в Google Workspace, по умолчанию 25 MB (26 214 400 байт).",
    },
    "mail.attachments.maxInboundBytes": {
      label: "Максимальный размер вложений входящего письма в байтах",
      description: "Общий размер вложений одного входящего письма. Как в Google Workspace, по умолчанию 50 MB (52 428 800 байт).",
    },
    "mail.gateway.enabled": {
      label: "Шлюз исходящей почты организации",
      description: "Направляет исходящую почту организации через настроенный шлюз ретрансляции SMTP.",
    },
    "mail.gateway.relayDomains": {
      label: "Обслуживаемые домены с доставкой через ретранслятор SMTP",
      description: "Почта OWS использует исходящий ретранслятор при точном совпадении домена получателя. Для остальных обслуживаемых доменов сохраняется локальная доставка.",
    },
    "mail.gateway.host": {
      label: "Хост исходящего шлюза",
      description: "Имя хоста шлюза ретрансляции SMTP организации, например smtp-relay.example.com.",
    },
    "mail.gateway.port": {
      label: "Порт исходящего шлюза",
      description: "Порт SMTP исходящего шлюза, 587 для STARTTLS или 465 для TLS.",
    },
    "mail.gateway.security": {
      label: "Безопасность исходящего шлюза",
      description: "Выберите STARTTLS или TLS для исходящего шлюза SMTP. Отсутствие шифрования допустимо только для тестов на петлевом интерфейсе.",
      options: { "starttls": "STARTTLS", "tls": "TLS", "none": "Без шифрования" },
    },
    "mail.gateway.user": {
      label: "Имя пользователя исходящего шлюза",
      description: "Необязательное имя пользователя для входа на исходящий шлюз SMTP.",
    },
    "mail.gateway.secret": {
      label: "Пароль исходящего шлюза",
      description: "Необязательный пароль исходящего шлюза SMTP. Хранится на сервере в зашифрованном виде.",
    },
    "mail.gateway.from": {
      label: "Адрес отправителя исходящего шлюза",
      description: "Подтверждённый адрес для MAIL FROM и From при внешней пересылке, например no-reply@example.com. Оставьте пустым, чтобы сохранить адрес каждого ящика.",
    },
    "mail.gateway.fromName": {
      label: "Имя отправителя исходящего шлюза",
      description: "Необязательное имя рядом с адресом отправителя исходящего шлюза.",
    },
    "mail.google.authorizeEndpoint": {
      label: "Адрес входа Google",
      description: "Адрес авторизации OAuth в Google. Меняйте только для национального облака или собственного ретранслятора.",
    },
    "mail.google.tokenEndpoint": {
      label: "Адрес токена Google",
      description: "Адрес получения токена OAuth в Google. Меняйте только для национального облака или собственного ретранслятора.",
    },
    "mail.google.revokeEndpoint": {
      label: "Адрес отзыва токенов Google",
      description: "Адрес отзыва токенов OAuth в Google. Меняйте только для национального облака или собственного ретранслятора.",
    },
    "mail.google.apiEndpoint": {
      label: "Адрес Gmail API",
      description: "Адрес Gmail API. Меняйте только для национального облака или собственного ретранслятора.",
    },
    "mail.microsoft.loginEndpoint": {
      label: "Адрес входа Microsoft",
      description: "Адрес входа Microsoft Entra без части с идентификатором клиента. Меняйте только для национального облака или собственного ретранслятора.",
    },
    "mail.microsoft.graphEndpoint": {
      label: "Адрес Microsoft Graph",
      description: "Адрес Microsoft Graph. Меняйте только для национального облака или собственного ретранслятора.",
    },
    "mail.undoSendSeconds": {
      label: "Время на отмену отправки",
      description: "Задержка перед отправкой письма. Действует, пока участник не выберет своё значение.",
      options: { "5": "5 секунд", "10": "10 секунд", "15": "15 секунд", "20": "20 секунд", "30": "30 секунд" },
    },
  },
  "pl-PL": {
    "mail.external.inbound": {
      label: "Poczta przychodząca z zewnątrz",
      description: "Zezwól tylko na pocztę wewnętrzną, odpowiedzi na wysłane wiadomości, wybrane domeny lub wszystkich nadawców zewnętrznych.",
      options: { "internal": "Tylko wewnętrzna", "replies": "Tylko odpowiedzi", "domains": "Wybrane domeny", "all": "Wszyscy nadawcy" },
    },
    "mail.external.domains": {
      label: "Dozwolone domeny nadawców",
      description: "Po wybraniu domen domena nadawcy musi dokładnie odpowiadać jednej z pozycji na liście.",
    },
    "mail.external.outbound": {
      label: "Wysyłanie poczty na zewnątrz",
      description: "Zezwól temu nadawcy na wysyłanie wiadomości poza organizację.",
    },
    "mail.selfHosted": {
      label: "Poczta na własnym serwerze",
      description: "Używa własnego serwera poczty organizacji. Po wyłączeniu obszar nie łączy się z nim. Członkowie nadal mogą podłączać zewnętrzne skrzynki zgodnie z zasadami.",
    },
    "mail.native.mode": {
      label: "Serwer poczty",
      description: "Wyłącz usługę, uruchom test lokalny na hoście obszaru tylko dla domeny demonstracyjnej openworkspace.test (ows add mail --test) lub połącz open-workspace-mail przez gniazdo Unix, HTTP lub HTTPS.",
      options: { "off": "Wyłączony", "test": "Test lokalny", "connected": "Połącz z usługą pocztową" },
    },
    "mail.native.url": {
      label: "Adres serwera poczty",
      description: "Adres dostępu obszaru do open-workspace-mail, np. unix:///var/run/open-workspace-mail.sock, http://127.0.0.1:8026 w testach albo https://mail-internal.example.com w klastrze.",
    },
    "mail.native.secret": {
      label: "Wewnętrzny sekret serwera poczty",
      description: "Wspólny sekret Bearer do wywołań wewnętrznego API open-workspace-mail. Serwer przechowuje tę wartość w postaci zaszyfrowanej i nie wyświetla jej na stronie ani w dzienniku.",
    },
    "mail.import.personal": {
      label: "Zezwól członkom na import własnej poczty",
      description: "Członkowie mogą zalogować się do skrzynki źródłowej i skopiować pocztę do osobistej skrzynki przydzielonej przez organizację. Nadal obowiązują lista dozwolonych serwerów IMAP i zasady lokalizacji danych.",
    },
    "mail.import.url": {
      label: "Prywatna usługa importu poczty",
      description: "Zaufana usługa migracji w tym wdrożeniu. Na czas importu otrzymuje dane logowania do skrzynki. Poza pętlą zwrotną wymagany jest HTTPS.",
    },
    "mail.import.secret": {
      label: "Dane logowania usługi importu poczty",
      description: "Wspólne dla całego wdrożenia dane dostępu do prywatnej usługi importu, zaszyfrowane na serwerze obszaru.",
    },
    "mail.sync.mode": {
      label: "Tryb synchronizacji",
      description: "Inteligentna synchronizacja sprawdza osobiste skrzynki służbowe w tle. Na żądanie sprawdza je tylko podczas korzystania z poczty.",
      options: { "smart": "Inteligentna synchronizacja", "onDemand": "Na żądanie" },
    },
    "mail.sync.days": {
      label: "Zapisz ostatnie wiadomości w pamięci podręcznej",
      description: "W ograniczonej pamięci podręcznej są tylko ostatnie podsumowania i otwarte wiadomości. Starsze nadal można wyszukać.",
      options: { "7": "7 dni", "30": "30 dni", "90": "90 dni" },
    },
    "mail.sync.background": {
      label: "Powiadamiaj, gdy Poczta jest zamknięta",
      description: "Powiadamiaj o nowych wiadomościach nawet po zamknięciu poczty, zgodnie z osobistymi ustawieniami powiadomień.",
    },
    "mail.externalAccounts.allowed": {
      label: "Zezwól na zewnętrzne konta pocztowe",
      description: "Pozwala łączyć i synchronizować osobiste skrzynki zewnętrzne (Gmail, Microsoft 365 i IMAP/SMTP). Wyłączenie blokuje w całej organizacji nowe połączenia zewnętrzne oraz odczyt, synchronizację i wysyłkę poczty zewnętrznej.",
    },
    "mail.connect.providers": {
      label: "Skrzynki, które można podłączyć",
      description: "Dostępne opcje to gmail (Gmail), microsoft (Microsoft 365), imap (IMAP/SMTP). Dla pierwszych dwóch skonfiguruj też poniżej aplikację organizacji.",
    },
    "mail.imap.preset": {
      label: "Sugerowane serwery pocztowe",
      description: "Hosty, porty i szyfrowanie IMAP i SMTP sugerowane podczas konfiguracji poczty. Oba serwery muszą być dozwolone.",
    },
    "mail.imap.servers": {
      label: "Dozwolone serwery IMAP i SMTP",
      description: "Podaj host IMAP i SMTP (imap.example.com) lub wszystkie hosty domeny (*.example.com). Domyślnie lista jest pusta. Serwery spoza listy są odrzucane.",
    },
    "mail.google.clientId": {
      label: "Identyfikator klienta aplikacji Google",
      description: "Identyfikator klienta OAuth wewnętrznej aplikacji internetowej organizacji w Google. Aplikacje wewnętrzne nie wymagają weryfikacji ograniczonych zakresów Gmail. Użyj identyfikatora URI przekierowania z sekcji „Konsola administracyjna › Aplikacje › Poczta”.",
    },
    "mail.google.clientSecret": {
      label: "Klucz tajny klienta aplikacji Google",
      description: "Klucz tajny klienta tej aplikacji. Serwer przechowuje tę wartość w postaci zaszyfrowanej i nie wyświetla jej na stronie ani w dzienniku.",
    },
    "mail.microsoft.clientId": {
      label: "Identyfikator klienta aplikacji Microsoft",
      description: "Identyfikator aplikacji (klienta) zarejestrowanej przez organizację w Microsoft Entra. Administrator musi zatwierdzić uprawnienia delegowane Mail.ReadWrite, Mail.Send, Mail.ReadWrite.Shared, Mail.Send.Shared, User.Read. Użyj identyfikatora URI przekierowania z sekcji „Konsola administracyjna › Aplikacje › Poczta”.",
    },
    "mail.microsoft.tenant": {
      label: "Dzierżawa Microsoft",
      description: "Identyfikator lub domena dzierżawy Microsoft Entra z dostępem. Wpisz organizations, aby zezwolić na wszystkie konta służbowe.",
    },
    "mail.microsoft.clientSecret": {
      label: "Klucz tajny klienta aplikacji Microsoft",
      description: "Klucz tajny klienta tej aplikacji. Serwer przechowuje tę wartość w postaci zaszyfrowanej i nie wyświetla jej na stronie ani w dzienniku.",
    },
    "mail.google.serviceAccount": {
      label: "Klucz konta usługi Google dla delegowanych skrzynek",
      description: "Klucz JSON konta usługi z dostępem w całej domenie do zakresu https://www.googleapis.com/auth/gmail.modify przyznanym przez administratorów Google Workspace w sekcji Bezpieczeństwo › Kontrola API. Obszar potwierdza w Google przyjęcie delegacji Gmail i działa tylko w imieniu tej osoby. Bez klucza delegowane skrzynki są niedostępne. Serwer przechowuje tę wartość w postaci zaszyfrowanej i nie wyświetla jej na stronie ani w dzienniku.",
    },
    "mail.microsoft.sharedMailboxes": {
      label: "Udostępnione skrzynki Microsoft 365 widoczne w wyszukiwaniu",
      description: "Wpisz adres lub Nazwa <adres>. Microsoft Graph nie podaje listy udostępnionych skrzynek, więc obszar sprawdza każdą w Microsoft 365 na koncie członka i wyświetla tylko dostępne. Inne można otworzyć po adresie.",
    },
    "mail.imap.oauth.authorizeEndpoint": {
      label: "Adres logowania OAuth serwerów IMAP",
      description: "Punkt autoryzacji OAuth 2.0 serwerów IMAP i SMTP, np. https://sso.example.com/oauth2/authorize. Po ustawieniu adresu tokena i identyfikatora klienta członkowie logują się tam bez hasła aplikacji. Serwery używają OAUTHBEARER (RFC 7628) lub XOAUTH2. Użyj HTTPS lub adresu tego komputera.",
    },
    "mail.imap.oauth.tokenEndpoint": {
      label: "Adres tokena OAuth serwerów IMAP",
      description: "Punkt końcowy tokena OAuth 2.0 tego samego serwera autoryzacji. Użyj HTTPS lub adresu tego komputera.",
    },
    "mail.imap.oauth.clientId": {
      label: "Identyfikator klienta OAuth serwerów IMAP",
      description: "Identyfikator klienta aplikacji organizacji na tym serwerze autoryzacji. Użyj identyfikatora URI przekierowania z sekcji „Konsola administracyjna › Aplikacje › Poczta”.",
    },
    "mail.imap.oauth.clientSecret": {
      label: "Klucz tajny klienta OAuth serwerów IMAP",
      description: "Klucz tajny klienta aplikacji, jeśli go ma. Serwer przechowuje tę wartość w postaci zaszyfrowanej i nie wyświetla jej na stronie ani w dzienniku.",
    },
    "mail.imap.oauth.scope": {
      label: "Zakresy OAuth serwerów IMAP",
      description: "Oddziel spacjami zakresy logowania tokenem do IMAP i SMTP, np. Gmail (https://mail.google.com/), Exchange Online (https://outlook.office.com/IMAP.AccessAsUser.All https://outlook.office.com/SMTP.Send offline_access). Dodaj offline_access, jeśli serwer wymaga jawnego żądania tokena odświeżania.",
    },
    "mail.google.region": {
      label: "Region danych Gmail",
      description: "Podaj region przechowywania poczty Gmail (Google Workspace) zgodnie z sekcją Konsola administracyjna › Konto › Regiony danych. Jeśli region nie zostanie podany, zasady ograniczające lokalizację poczty zablokują połączenie.",
    },
    "mail.microsoft.region": {
      label: "Region danych Microsoft 365",
      description: "Podaj region przechowywania poczty Exchange Online (Microsoft 365) zgodnie z sekcją Konsola administracyjna › Konto › Regiony danych. Jeśli region nie zostanie podany, zasady ograniczające lokalizację poczty zablokują połączenie.",
    },
    "mail.imap.region": {
      label: "Region danych IMAP",
      description: "Podaj region przechowywania poczty IMAP zgodnie z sekcją Konsola administracyjna › Konto › Regiony danych. Jeśli region nie zostanie podany, zasady ograniczające lokalizację poczty zablokują połączenie.",
    },
    "mail.delivery.retentionDays": {
      label: "Okres przechowywania rejestru doręczeń",
      description: "Wynik doręczenia z serwera organizacji dla każdego odbiorcy jest przechowywany od 7 dni do 2 lat, domyślnie 90 dni. Nie zawiera tematu, tekstu ani załączników. Po terminie znika razem z wpisem wysyłki.",
    },
    "mail.imapEnabled": {
      label: "Zezwól na zewnętrzne programy IMAP",
      description: "Pozwala na dostęp do skrzynek organizacji przez zewnętrzne klienty IMAP (Thunderbird, Apple Mail). Wyłączenie blokuje dostęp i wydawanie danych logowania.",
    },
    "mail.popEnabled": {
      label: "Zezwól na zewnętrzne klienty POP",
      description: "Pozwala na dostęp do skrzynek organizacji przez zewnętrzne klienty POP3. Domyślnie wyłączone. Wyłączenie blokuje dostęp i wydawanie danych logowania.",
    },
    "mail.security.spamFilterEnabled": {
      label: "Filtruj spam",
      description: "Sprawdza pocztę przychodzącą według progu spamu organizacji i kieruje oznaczone wiadomości do spamu lub kwarantanny.",
    },
    "mail.security.spamThreshold": {
      label: "Próg spamu (1–20)",
      description: "Wiadomości z wynikiem równym lub wyższym są oznaczane jako spam. Od 1 do 20, domyślnie 5.",
    },
    "mail.security.spamAction": {
      label: "Działanie dla spamu",
      description: "Przenieś oznaczone wiadomości do spamu, skieruj do kwarantanny lub odrzuć przy doręczeniu.",
      options: { "spam": "Dostarcz do folderu Spam", "quarantine": "Poddaj kwarantannie w folderze Spam", "reject": "Odrzuć wiadomość" },
    },
    "mail.security.virusScanEnabled": {
      label: "Blokuj zainfekowane wiadomości i załączniki",
      description: "Sprawdza przychodzące i wychodzące wiadomości i załączniki pod kątem sygnatur złośliwego oprogramowania (w tym EICAR) i blokuje doręczenie zainfekowanych wiadomości.",
    },
    "mail.security.blockExecutableAttachments": {
      label: "Blokuj załączniki wykonywalne",
      description: "Blokuje załączniki z rozszerzeniami plików wykonywalnych (.exe, .bat, .cmd, .scr, .pif, .com, .vbs) w poczcie przychodzącej i wychodzącej.",
    },
    "mail.legalSignature": {
      label: "Obowiązkowa klauzula prawna",
      description: "Automatycznie dodaje informację prawną organizacji na końcu każdej wysyłanej wiadomości w zwykłym tekście i HTML. Nadawca nie może jej usunąć.",
    },
    "mail.attachments.maxOutboundBytes": {
      label: "Maksymalny rozmiar załączników poczty wychodzącej w bajtach",
      description: "Limit łącznego rozmiaru załączników jednej wiadomości wychodzącej. Jak w Google Workspace, domyślnie 25 MB (26 214 400 bajtów).",
    },
    "mail.attachments.maxInboundBytes": {
      label: "Maksymalny rozmiar załączników poczty przychodzącej w bajtach",
      description: "Limit łącznego rozmiaru załączników jednej wiadomości przychodzącej. Jak w Google Workspace, domyślnie 50 MB (52 428 800 bajtów).",
    },
    "mail.gateway.enabled": {
      label: "Brama poczty wychodzącej organizacji",
      description: "Kieruje pocztę wychodzącą organizacji przez skonfigurowaną bramę przekazującą SMTP.",
    },
    "mail.gateway.relayDomains": {
      label: "Obsługiwane domeny z doręczeniem przez przekaźnik SMTP",
      description: "Poczta OWS używa przekaźnika wychodzącego przy dokładnym dopasowaniu domeny odbiorcy. Pozostałe obsługiwane domeny zachowują lokalne doręczanie.",
    },
    "mail.gateway.host": {
      label: "Host bramy wychodzącej",
      description: "Nazwa hosta bramy przekazującej SMTP organizacji, np. smtp-relay.example.com.",
    },
    "mail.gateway.port": {
      label: "Port bramy wychodzącej",
      description: "Port SMTP bramy wychodzącej, 587 dla STARTTLS lub 465 dla TLS.",
    },
    "mail.gateway.security": {
      label: "Zabezpieczenia bramy wychodzącej",
      description: "Wybierz STARTTLS lub TLS dla wychodzącej bramy SMTP. Bez szyfrowania tylko w testach pętli zwrotnej.",
      options: { "starttls": "STARTTLS", "tls": "TLS", "none": "Bez szyfrowania" },
    },
    "mail.gateway.user": {
      label: "Nazwa użytkownika bramy wychodzącej",
      description: "Opcjonalna nazwa użytkownika do logowania w wychodzącej bramie SMTP.",
    },
    "mail.gateway.secret": {
      label: "Hasło bramy wychodzącej",
      description: "Opcjonalne hasło wychodzącej bramy SMTP, przechowywane na serwerze w postaci zaszyfrowanej.",
    },
    "mail.gateway.from": {
      label: "Adres nadawcy bramy wychodzącej",
      description: "Zweryfikowany adres dla MAIL FROM i From przy przekazywaniu poczty na zewnątrz, np. no-reply@example.com. Pozostaw puste, aby zachować adres każdej skrzynki.",
    },
    "mail.gateway.fromName": {
      label: "Nazwa nadawcy bramy wychodzącej",
      description: "Opcjonalna nazwa wyświetlana przy adresie nadawcy bramy wychodzącej.",
    },
    "mail.google.authorizeEndpoint": {
      label: "Adres logowania Google",
      description: "Punkt końcowy autoryzacji OAuth Google. Zmień tylko w przypadku chmury krajowej lub własnego przekaźnika.",
    },
    "mail.google.tokenEndpoint": {
      label: "Adres tokena Google",
      description: "Punkt końcowy tokena OAuth Google. Zmień tylko w przypadku chmury krajowej lub własnego przekaźnika.",
    },
    "mail.google.revokeEndpoint": {
      label: "Adres unieważniania tokenów Google",
      description: "Punkt końcowy unieważniania tokenów OAuth Google. Zmień tylko w przypadku chmury krajowej lub własnego przekaźnika.",
    },
    "mail.google.apiEndpoint": {
      label: "Adres Gmail API",
      description: "Adres Gmail API. Zmień tylko w przypadku chmury krajowej lub własnego przekaźnika.",
    },
    "mail.microsoft.loginEndpoint": {
      label: "Adres logowania Microsoft",
      description: "Adres logowania Microsoft Entra bez części dzierżawy. Zmień tylko w przypadku chmury krajowej lub własnego przekaźnika.",
    },
    "mail.microsoft.graphEndpoint": {
      label: "Adres Microsoft Graph",
      description: "Adres Microsoft Graph. Zmień tylko w przypadku chmury krajowej lub własnego przekaźnika.",
    },
    "mail.undoSendSeconds": {
      label: "Czas na cofnięcie wysyłki",
      description: "Czas oczekiwania przed wysłaniem wiadomości. Obowiązuje, dopóki członek nie wybierze własnego czasu.",
      options: { "5": "5 sekund", "10": "10 sekund", "15": "15 sekund", "20": "20 sekund", "30": "30 sekund" },
    },
  },
  "sk-SK": {
    "mail.external.inbound": {
      label: "Prichádzajúca externá pošta",
      description: "Povoľte len internú poštu, odpovede na odoslané správy, vybrané domény alebo všetkých externých odosielateľov.",
      options: { "internal": "Len interná pošta", "replies": "Len odpovede", "domains": "Vybrané domény", "all": "Všetci odosielatelia" },
    },
    "mail.external.domains": {
      label: "Povolené domény odosielateľov",
      description: "Pri výbere domén sa doména odosielateľa musí presne zhodovať s jednou zo zoznamu.",
    },
    "mail.external.outbound": {
      label: "Odosielanie externej pošty",
      description: "Povoľte tomuto odosielateľovi posielať správy mimo organizácie.",
    },
    "mail.selfHosted": {
      label: "Pošta na vlastnom serveri",
      description: "Použije vlastný poštový server organizácie. Po vypnutí sa k nemu pracovný priestor nepripojí. Členovia môžu naďalej pripájať externé schránky podľa pravidiel.",
    },
    "mail.native.mode": {
      label: "Poštový server",
      description: "Vypnite službu, spustite lokálny test na hostiteľovi priestoru len pre ukážkovú doménu openworkspace.test (ows add mail --test) alebo pripojte open-workspace-mail cez soket Unix, HTTP alebo HTTPS.",
      options: { "off": "Vypnuté", "test": "Lokálny test", "connected": "Pripojiť k poštovej službe" },
    },
    "mail.native.url": {
      label: "Adresa poštového servera",
      description: "Adresa na prístup priestoru k open-workspace-mail, napríklad unix:///var/run/open-workspace-mail.sock, http://127.0.0.1:8026 pri teste alebo https://mail-internal.example.com v klastri.",
    },
    "mail.native.secret": {
      label: "Interné tajomstvo poštového servera",
      description: "Zdieľané tajomstvo Bearer na volania interného API open-workspace-mail. Server ukladá túto hodnotu zašifrovanú a nikdy ju nezobrazí na stránke ani v denníku.",
    },
    "mail.import.personal": {
      label: "Povoliť členom importovať vlastnú poštu",
      description: "Členovia sa môžu prihlásiť do zdrojovej schránky a skopírovať poštu do osobnej schránky pridelenej organizáciou. Zoznam povolených serverov IMAP a pravidlá umiestnenia údajov platia naďalej.",
    },
    "mail.import.url": {
      label: "Súkromná služba importu pošty",
      description: "Dôveryhodná migračná služba nasadenia. Pri importe dostane prihlasovacie údaje schránky. Mimo spätnej slučky sa vyžaduje HTTPS.",
    },
    "mail.import.secret": {
      label: "Poverenia služby importu pošty",
      description: "Poverenia zdieľané v celom nasadení so súkromnou službou importu, šifrované na serveri priestoru.",
    },
    "mail.sync.mode": {
      label: "Režim synchronizácie",
      description: "Inteligentná synchronizácia kontroluje osobné pracovné schránky na pozadí. Na požiadanie ich kontroluje len počas používania pošty.",
      options: { "smart": "Inteligentná synchronizácia", "onDemand": "Na vyžiadanie" },
    },
    "mail.sync.days": {
      label: "Ukladať nedávnu poštu do vyrovnávacej pamäte",
      description: "V obmedzenej vyrovnávacej pamäti sú iba nedávne súhrny a otvorené správy. Staršie správy sa dajú naďalej vyhľadať.",
      options: { "7": "7 dní", "30": "30 dní", "90": "90 dní" },
    },
    "mail.sync.background": {
      label: "Upozorňovať aj po zatvorení Pošty",
      description: "Upozorňuje na nové správy aj pri zatvorenej pošte podľa osobných nastavení upozornení.",
    },
    "mail.externalAccounts.allowed": {
      label: "Povoliť externé poštové účty",
      description: "Umožňuje pripojiť a synchronizovať osobné externé schránky (Gmail, Microsoft 365 a IMAP/SMTP). Vypnutím sa v celej organizácii zakážu nové externé pripojenia aj čítanie, synchronizácia a odosielanie externej pošty.",
    },
    "mail.connect.providers": {
      label: "Schránky, ktoré možno pripojiť",
      description: "Možnosti sú gmail (Gmail), microsoft (Microsoft 365), imap (IMAP/SMTP). Pre prvé dve nastavte nižšie aj aplikáciu organizácie.",
    },
    "mail.imap.preset": {
      label: "Navrhované poštové servery",
      description: "Hostitelia, porty a šifrovanie IMAP a SMTP navrhované pri nastavení pošty. Oba servery musia byť povolené.",
    },
    "mail.imap.servers": {
      label: "Povolené servery IMAP a SMTP",
      description: "Zadajte hostiteľa IMAP a SMTP (imap.example.com) alebo celú doménu (*.example.com). Zoznam je predvolene prázdny. Servery mimo zoznamu sú odmietnuté.",
    },
    "mail.google.clientId": {
      label: "ID klienta aplikácie Google",
      description: "ID klienta OAuth internej webovej aplikácie organizácie v Google. Interná aplikácia nepotrebuje kontrolu obmedzených rozsahov Gmail. Použite URI presmerovania zo sekcie „Správcovská konzola › Aplikácie › Pošta“.",
    },
    "mail.google.clientSecret": {
      label: "Tajný kľúč klienta aplikácie Google",
      description: "Tajný kľúč klienta tejto aplikácie. Server ukladá túto hodnotu zašifrovanú a nikdy ju nezobrazí na stránke ani v denníku.",
    },
    "mail.microsoft.clientId": {
      label: "ID klienta aplikácie Microsoft",
      description: "ID aplikácie (klienta) registrovanej organizáciou v Microsoft Entra. Správca musí schváliť delegované povolenia Mail.ReadWrite, Mail.Send, Mail.ReadWrite.Shared, Mail.Send.Shared, User.Read. Použite URI presmerovania zo sekcie „Správcovská konzola › Aplikácie › Pošta“.",
    },
    "mail.microsoft.tenant": {
      label: "Nájomník Microsoft",
      description: "ID alebo doména povoleného nájomníka Microsoft Entra. Pre všetky pracovné účty zadajte organizations.",
    },
    "mail.microsoft.clientSecret": {
      label: "Tajný kľúč klienta aplikácie Microsoft",
      description: "Tajný kľúč klienta tejto aplikácie. Server ukladá túto hodnotu zašifrovanú a nikdy ju nezobrazí na stránke ani v denníku.",
    },
    "mail.google.serviceAccount": {
      label: "Kľúč účtu služby Google pre delegované schránky",
      description: "Kľúč JSON účtu služby s delegovaním v celej doméne pre https://www.googleapis.com/auth/gmail.modify od správcov Google Workspace v časti Zabezpečenie › Ovládanie API. Priestor overí v Google prijatie delegovania Gmail a koná len v mene danej osoby. Bez kľúča nie sú delegované schránky dostupné. Server ukladá túto hodnotu zašifrovanú a nikdy ju nezobrazí na stránke ani v denníku.",
    },
    "mail.microsoft.sharedMailboxes": {
      label: "Zdieľané schránky Microsoft 365 viditeľné vo vyhľadávaní",
      description: "Zadajte adresu alebo Názov <adresa>. Microsoft Graph neuvádza zdieľané schránky, preto priestor overí každú v Microsoft 365 cez účet člena a zobrazí iba dostupné. Ostatné možno otvoriť podľa adresy.",
    },
    "mail.imap.oauth.authorizeEndpoint": {
      label: "Prihlasovacia adresa OAuth serverov IMAP",
      description: "Autorizačný bod OAuth 2.0 serverov IMAP a SMTP, napríklad https://sso.example.com/oauth2/authorize. Po nastavení adresy tokenu a ID klienta sa tu členovia prihlásia bez hesla aplikácie. Servery používajú OAUTHBEARER (RFC 7628) alebo XOAUTH2. Použite HTTPS alebo adresu tohto počítača.",
    },
    "mail.imap.oauth.tokenEndpoint": {
      label: "Adresa tokenu OAuth serverov IMAP",
      description: "Koncový bod tokenu OAuth 2.0 rovnakého autorizačného servera. Použite HTTPS alebo adresu tohto počítača.",
    },
    "mail.imap.oauth.clientId": {
      label: "ID klienta OAuth serverov IMAP",
      description: "ID klienta aplikácie organizácie na tomto autorizačnom serveri. Použite URI presmerovania zo sekcie „Správcovská konzola › Aplikácie › Pošta“.",
    },
    "mail.imap.oauth.clientSecret": {
      label: "Tajný kľúč klienta OAuth serverov IMAP",
      description: "Tajný kľúč klienta aplikácie, ak existuje. Server ukladá túto hodnotu zašifrovanú a nikdy ju nezobrazí na stránke ani v denníku.",
    },
    "mail.imap.oauth.scope": {
      label: "Rozsahy OAuth serverov IMAP",
      description: "Rozsahy prihlásenia tokenom na IMAP a SMTP oddeľte medzerami, napríklad Gmail (https://mail.google.com/), Exchange Online (https://outlook.office.com/IMAP.AccessAsUser.All https://outlook.office.com/SMTP.Send offline_access). Ak server vyžaduje výslovnú žiadosť o obnovovací token, pridajte offline_access.",
    },
    "mail.google.region": {
      label: "Oblasť údajov Gmail",
      description: "Zadajte oblasť uloženia pošty Gmail (Google Workspace) podľa časti Správcovská konzola › Účet › Oblasti údajov. Ak oblasť neuvediete, pravidlá obmedzujúce umiestnenie pošty zablokujú pripojenie.",
    },
    "mail.microsoft.region": {
      label: "Oblasť údajov Microsoft 365",
      description: "Zadajte oblasť uloženia pošty Exchange Online (Microsoft 365) podľa časti Správcovská konzola › Účet › Oblasti údajov. Ak oblasť neuvediete, pravidlá obmedzujúce umiestnenie pošty zablokujú pripojenie.",
    },
    "mail.imap.region": {
      label: "Oblasť údajov IMAP",
      description: "Zadajte oblasť uloženia pošty IMAP podľa časti Správcovská konzola › Účet › Oblasti údajov. Ak oblasť neuvediete, pravidlá obmedzujúce umiestnenie pošty zablokujú pripojenie.",
    },
    "mail.delivery.retentionDays": {
      label: "Uchovávanie záznamov o doručení",
      description: "Výsledok doručenia zo servera organizácie pre každého príjemcu sa uchováva 7 dní až 2 roky, predvolene 90 dní. Neobsahuje predmet, text ani prílohy. Po uplynutí lehoty sa odstráni so záznamom odoslania.",
    },
    "mail.imapEnabled": {
      label: "Povoliť externých klientov IMAP",
      description: "Umožní prístup k schránkam organizácie cez externých klientov IMAP (Thunderbird, Apple Mail). Vypnutie zablokuje prístup aj vydávanie poverení.",
    },
    "mail.popEnabled": {
      label: "Povoliť externých klientov POP",
      description: "Umožní prístup k schránkam organizácie cez externých klientov POP3. Predvolene vypnuté. Vypnutie zablokuje prístup aj vydávanie poverení.",
    },
    "mail.security.spamFilterEnabled": {
      label: "Filtrovať spam",
      description: "Kontroluje prichádzajúcu poštu podľa prahu spamu organizácie a označené správy presúva do spamu alebo karantény.",
    },
    "mail.security.spamThreshold": {
      label: "Prah spamu (1 – 20)",
      description: "Správy s rovnakým alebo vyšším skóre sa označia ako spam. Od 1 do 20, predvolene 5.",
    },
    "mail.security.spamAction": {
      label: "Akcia pri spame",
      description: "Presuňte označené správy do spamu, dajte ich do karantény alebo odmietnite pri doručení.",
      options: { "spam": "Doručiť do priečinka Spam", "quarantine": "Izolovať v priečinku Spam", "reject": "Odmietnuť správu" },
    },
    "mail.security.virusScanEnabled": {
      label: "Blokovať infikované správy a prílohy",
      description: "Kontroluje prichádzajúce aj odchádzajúce správy a prílohy na prítomnosť podpisov malvéru (vrátane EICAR) a blokuje doručenie infikovaných správ.",
    },
    "mail.security.blockExecutableAttachments": {
      label: "Blokovať spustiteľné prílohy",
      description: "Blokuje prílohy s príponami spustiteľných súborov (.exe, .bat, .cmd, .scr, .pif, .com, .vbs) v prichádzajúcej aj odchádzajúcej pošte.",
    },
    "mail.legalSignature": {
      label: "Povinné právne oznámenie",
      description: "Automaticky pridá právne vyhlásenie organizácie na koniec každej odchádzajúcej správy v obyčajnom texte aj HTML. Odosielateľ ho nemôže odstrániť.",
    },
    "mail.attachments.maxOutboundBytes": {
      label: "Maximálna veľkosť príloh odchádzajúcej pošty v bajtoch",
      description: "Limit celkovej veľkosti príloh jednej odchádzajúcej správy. Ako v Google Workspace predvolene 25 MB (26 214 400 bajtov).",
    },
    "mail.attachments.maxInboundBytes": {
      label: "Maximálna veľkosť príloh prichádzajúcej pošty v bajtoch",
      description: "Limit celkovej veľkosti príloh jednej prichádzajúcej správy. Ako v Google Workspace predvolene 50 MB (52 428 800 bajtov).",
    },
    "mail.gateway.enabled": {
      label: "Brána odchádzajúcej pošty organizácie",
      description: "Smeruje odchádzajúcu poštu organizácie cez nastavenú prenosovú bránu SMTP.",
    },
    "mail.gateway.relayDomains": {
      label: "Hosťované domény s doručením cez prenos SMTP",
      description: "Pošta OWS použije odchádzajúci prenos pri presnej zhode domény príjemcu. Ostatné hosťované domény si zachovajú miestne doručovanie.",
    },
    "mail.gateway.host": {
      label: "Hostiteľ odchádzajúcej brány",
      description: "Názov hostiteľa prenosovej brány SMTP organizácie, napríklad smtp-relay.example.com.",
    },
    "mail.gateway.port": {
      label: "Port odchádzajúcej brány",
      description: "Port SMTP odchádzajúcej brány, 587 pre STARTTLS alebo 465 pre TLS.",
    },
    "mail.gateway.security": {
      label: "Zabezpečenie odchádzajúcej brány",
      description: "Pre odchádzajúcu bránu SMTP vyberte STARTTLS alebo TLS. Bez šifrovania len na testovanie spätnej slučky.",
      options: { "starttls": "STARTTLS", "tls": "TLS", "none": "Bez šifrovania" },
    },
    "mail.gateway.user": {
      label: "Používateľské meno odchádzajúcej brány",
      description: "Voliteľné používateľské meno na prihlásenie k odchádzajúcej bráne SMTP.",
    },
    "mail.gateway.secret": {
      label: "Heslo odchádzajúcej brány",
      description: "Voliteľné heslo odchádzajúcej brány SMTP, uložené šifrovane na serveri.",
    },
    "mail.gateway.from": {
      label: "Adresa odosielateľa odchádzajúcej brány",
      description: "Overená adresa pre MAIL FROM a From pri prenose externej pošty, napríklad no-reply@example.com. Prázdne pole zachová adresu každej schránky.",
    },
    "mail.gateway.fromName": {
      label: "Meno odosielateľa odchádzajúcej brány",
      description: "Voliteľné meno zobrazené pri adrese odosielateľa odchádzajúcej brány.",
    },
    "mail.google.authorizeEndpoint": {
      label: "Prihlasovacia adresa Google",
      description: "Autorizačný bod OAuth Google. Zmeňte len pre národný cloud alebo vlastný prenosový server.",
    },
    "mail.google.tokenEndpoint": {
      label: "Adresa tokenu Google",
      description: "Koncový bod tokenu OAuth Google. Zmeňte len pre národný cloud alebo vlastný prenosový server.",
    },
    "mail.google.revokeEndpoint": {
      label: "Adresa zrušenia tokenov Google",
      description: "Koncový bod zrušenia tokenov OAuth Google. Zmeňte len pre národný cloud alebo vlastný prenosový server.",
    },
    "mail.google.apiEndpoint": {
      label: "Adresa Gmail API",
      description: "Adresa Gmail API. Zmeňte len pre národný cloud alebo vlastný prenosový server.",
    },
    "mail.microsoft.loginEndpoint": {
      label: "Prihlasovacia adresa Microsoft",
      description: "Prihlasovacia adresa Microsoft Entra bez nájomníka. Zmeňte len pre národný cloud alebo vlastný prenosový server.",
    },
    "mail.microsoft.graphEndpoint": {
      label: "Adresa Microsoft Graph",
      description: "Adresa Microsoft Graph. Zmeňte len pre národný cloud alebo vlastný prenosový server.",
    },
    "mail.undoSendSeconds": {
      label: "Čas na zrušenie odoslania",
      description: "Čas čakania pred odoslaním správy. Platí, kým si člen nezvolí vlastný čas.",
      options: { "5": "5 sekúnd", "10": "10 sekúnd", "15": "15 sekúnd", "20": "20 sekúnd", "30": "30 sekúnd" },
    },
  },
  "id-ID": {
    "mail.external.inbound": {
      label: "Email masuk dari luar",
      description: "Izinkan hanya email internal, balasan atas pesan terkirim, domain tertentu, atau semua pengirim eksternal.",
      options: { "internal": "Internal saja", "replies": "Balasan saja", "domains": "Domain tertentu", "all": "Semua pengirim" },
    },
    "mail.external.domains": {
      label: "Domain pengirim yang diizinkan",
      description: "Jika domain dipilih, domain pengirim harus sama persis dengan salah satu domain dalam daftar.",
    },
    "mail.external.outbound": {
      label: "Kirim email ke luar",
      description: "Izinkan pengirim ini mengirim pesan ke luar organisasi.",
    },
    "mail.selfHosted": {
      label: "Email yang dihosting sendiri",
      description: "Gunakan server email bawaan organisasi sendiri. Jika nonaktif, ruang kerja tidak terhubung ke server itu. Anggota tetap dapat menghubungkan kotak surat eksternal sesuai kebijakan.",
    },
    "mail.native.mode": {
      label: "Server email",
      description: "Nonaktifkan layanan, uji secara lokal di host ruang kerja khusus untuk domain demo openworkspace.test (ows add mail --test), atau hubungkan open-workspace-mail melalui soket Unix, HTTP, atau HTTPS.",
      options: { "off": "Nonaktif", "test": "Uji lokal", "connected": "Hubungkan ke layanan email" },
    },
    "mail.native.url": {
      label: "Alamat server email",
      description: "Alamat akses ruang kerja ke open-workspace-mail, misalnya unix:///var/run/open-workspace-mail.sock, http://127.0.0.1:8026 saat pengujian, atau https://mail-internal.example.com dalam kluster.",
    },
    "mail.native.secret": {
      label: "Rahasia internal server email",
      description: "Rahasia Bearer bersama untuk panggilan API internal open-workspace-mail. Nilai ini disimpan terenkripsi di server dan tidak pernah muncul di halaman atau log.",
    },
    "mail.import.personal": {
      label: "Izinkan anggota mengimpor email sendiri",
      description: "Anggota dapat login ke kotak surat sumber dan menyalin email ke kotak surat pribadi yang diberikan organisasi. Daftar server IMAP yang diizinkan dan kebijakan residensi data tetap berlaku.",
    },
    "mail.import.url": {
      label: "Layanan impor email privat",
      description: "Layanan migrasi tepercaya instalasi ini. Kredensial kotak surat diberikan saat impor. HTTPS wajib di luar alamat loopback.",
    },
    "mail.import.secret": {
      label: "Kredensial layanan impor email",
      description: "Kredensial bersama seluruh instalasi dengan layanan impor privat, disimpan terenkripsi di server ruang kerja.",
    },
    "mail.sync.mode": {
      label: "Mode sinkronisasi",
      description: "Sinkronisasi cerdas memeriksa kotak masuk kerja pribadi di latar belakang. Sesuai permintaan hanya memeriksa saat email digunakan.",
      options: { "smart": "Sinkronisasi cerdas", "onDemand": "Sesuai permintaan" },
    },
    "mail.sync.days": {
      label: "Simpan email terbaru dalam cache",
      description: "Cache memori terbatas hanya menyimpan ringkasan terbaru dan pesan yang dibuka. Email lama tetap dapat dicari.",
      options: { "7": "7 hari", "30": "30 hari", "90": "90 hari" },
    },
    "mail.sync.background": {
      label: "Beri tahu saat Email ditutup",
      description: "Beri tahu anggota tentang email baru meski aplikasi email ditutup sesuai preferensi notifikasi pribadi.",
    },
    "mail.externalAccounts.allowed": {
      label: "Izinkan akun email eksternal",
      description: "Izinkan anggota menghubungkan dan menyinkronkan kotak surat eksternal pribadi (Gmail, Microsoft 365, dan IMAP/SMTP). Jika nonaktif, seluruh organisasi tidak dapat membuat koneksi eksternal baru, membaca, menyinkronkan, atau mengirim email eksternal.",
    },
    "mail.connect.providers": {
      label: "Kotak surat yang dapat dihubungkan",
      description: "Pilih dari gmail (Gmail), microsoft (Microsoft 365), imap (IMAP/SMTP). Untuk dua opsi pertama, siapkan juga aplikasi organisasi di bawah ini.",
    },
    "mail.imap.preset": {
      label: "Server email yang disarankan",
      description: "Host, port, dan enkripsi IMAP serta SMTP yang disarankan saat penyiapan email. Kedua server harus diizinkan.",
    },
    "mail.imap.servers": {
      label: "Server IMAP dan SMTP yang diizinkan",
      description: "Masukkan nama host IMAP dan SMTP (imap.example.com) atau semua host domain (*.example.com). Daftar awal kosong. Server di luar daftar ditolak.",
    },
    "mail.google.clientId": {
      label: "ID klien aplikasi Google",
      description: "ID klien OAuth aplikasi web internal organisasi di Google. Aplikasi internal tidak memerlukan peninjauan cakupan terbatas Gmail. Gunakan URI pengalihan di “Konsol admin › Aplikasi › Email”.",
    },
    "mail.google.clientSecret": {
      label: "Rahasia klien aplikasi Google",
      description: "Rahasia klien aplikasi ini. Nilai ini disimpan terenkripsi di server dan tidak pernah muncul di halaman atau log.",
    },
    "mail.microsoft.clientId": {
      label: "ID klien aplikasi Microsoft",
      description: "ID aplikasi (klien) yang didaftarkan organisasi di Microsoft Entra. Admin harus menyetujui izin terdelegasi Mail.ReadWrite, Mail.Send, Mail.ReadWrite.Shared, Mail.Send.Shared, User.Read. Gunakan URI pengalihan di “Konsol admin › Aplikasi › Email”.",
    },
    "mail.microsoft.tenant": {
      label: "Penyewa Microsoft",
      description: "ID atau domain penyewa Microsoft Entra yang diizinkan login. Masukkan organizations untuk mengizinkan semua akun kerja.",
    },
    "mail.microsoft.clientSecret": {
      label: "Rahasia klien aplikasi Microsoft",
      description: "Rahasia klien aplikasi ini. Nilai ini disimpan terenkripsi di server dan tidak pernah muncul di halaman atau log.",
    },
    "mail.google.serviceAccount": {
      label: "Kunci akun layanan Google untuk kotak surat yang didelegasikan",
      description: "Kunci JSON akun layanan yang diberi delegasi seluruh domain untuk https://www.googleapis.com/auth/gmail.modify oleh admin Google Workspace di Keamanan › Kontrol API. Ruang kerja mengonfirmasi penerimaan delegasi Gmail dengan Google dan bertindak hanya untuk pengguna tersebut. Tanpa kunci, kotak surat delegasi tidak tersedia. Nilai ini disimpan terenkripsi di server dan tidak pernah muncul di halaman atau log.",
    },
    "mail.microsoft.sharedMailboxes": {
      label: "Kotak surat bersama Microsoft 365 yang dapat ditemukan",
      description: "Masukkan alamat atau Nama <alamat>. Microsoft Graph tidak mencantumkan kotak surat bersama, jadi ruang kerja memeriksa masing-masing di Microsoft 365 memakai akun anggota dan hanya menampilkan yang dapat diakses. Yang lain dapat dibuka lewat alamat.",
    },
    "mail.imap.oauth.authorizeEndpoint": {
      label: "Alamat login OAuth server IMAP",
      description: "Endpoint otorisasi OAuth 2.0 server IMAP dan SMTP, misalnya https://sso.example.com/oauth2/authorize. Jika alamat token dan ID klien diatur, anggota login di sini tanpa sandi aplikasi. Server memakai OAUTHBEARER (RFC 7628) atau XOAUTH2. Gunakan HTTPS atau alamat di mesin ini.",
    },
    "mail.imap.oauth.tokenEndpoint": {
      label: "Alamat token OAuth server IMAP",
      description: "Endpoint token OAuth 2.0 dari server otorisasi yang sama. Gunakan HTTPS atau alamat di mesin ini.",
    },
    "mail.imap.oauth.clientId": {
      label: "ID klien OAuth server IMAP",
      description: "ID klien aplikasi organisasi di server otorisasi tersebut. Gunakan URI pengalihan di “Konsol admin › Aplikasi › Email”.",
    },
    "mail.imap.oauth.clientSecret": {
      label: "Rahasia klien OAuth server IMAP",
      description: "Rahasia klien aplikasi jika ada. Nilai ini disimpan terenkripsi di server dan tidak pernah muncul di halaman atau log.",
    },
    "mail.imap.oauth.scope": {
      label: "Cakupan OAuth server IMAP",
      description: "Pisahkan cakupan login token ke IMAP dan SMTP dengan spasi, misalnya Gmail (https://mail.google.com/), Exchange Online (https://outlook.office.com/IMAP.AccessAsUser.All https://outlook.office.com/SMTP.Send offline_access). Tambahkan offline_access jika server mengharuskan permintaan token penyegaran secara eksplisit.",
    },
    "mail.google.region": {
      label: "Wilayah data Gmail",
      description: "Tentukan wilayah penyimpanan email Gmail (Google Workspace) sesuai Konsol admin › Akun › Wilayah data. Jika kosong, wilayah tidak dinyatakan dan kebijakan pembatasan lokasi email akan memblokir koneksi.",
    },
    "mail.microsoft.region": {
      label: "Wilayah data Microsoft 365",
      description: "Tentukan wilayah penyimpanan email Exchange Online (Microsoft 365) sesuai Konsol admin › Akun › Wilayah data. Jika kosong, wilayah tidak dinyatakan dan kebijakan pembatasan lokasi email akan memblokir koneksi.",
    },
    "mail.imap.region": {
      label: "Wilayah data IMAP",
      description: "Tentukan wilayah penyimpanan email IMAP sesuai Konsol admin › Akun › Wilayah data. Jika kosong, wilayah tidak dinyatakan dan kebijakan pembatasan lokasi email akan memblokir koneksi.",
    },
    "mail.delivery.retentionDays": {
      label: "Retensi catatan pengiriman",
      description: "Simpan hasil pengiriman server organisasi per penerima selama 7 hari hingga 2 tahun, default 90 hari. Catatan tidak memuat subjek, teks, atau lampiran dan dihapus bersama catatan pengiriman saat kedaluwarsa.",
    },
    "mail.imapEnabled": {
      label: "Izinkan klien IMAP eksternal",
      description: "Izinkan akses ke kotak surat organisasi melalui klien IMAP eksternal (Thunderbird, Apple Mail). Jika nonaktif, akses dan penerbitan kredensial diblokir.",
    },
    "mail.popEnabled": {
      label: "Izinkan klien POP eksternal",
      description: "Izinkan akses ke kotak surat organisasi melalui klien POP3 eksternal. Secara default nonaktif. Jika nonaktif, akses dan penerbitan kredensial diblokir.",
    },
    "mail.security.spamFilterEnabled": {
      label: "Filter pesan spam",
      description: "Periksa email masuk berdasarkan ambang spam organisasi dan pindahkan pesan yang ditandai ke Spam atau Karantina.",
    },
    "mail.security.spamThreshold": {
      label: "Ambang spam (1–20)",
      description: "Pesan dengan skor sebesar atau melebihi ambang ini ditandai sebagai spam. Rentang 1 hingga 20, default 5.",
    },
    "mail.security.spamAction": {
      label: "Tindakan untuk spam",
      description: "Pindahkan pesan yang ditandai ke Spam, karantina, atau tolak saat pengiriman.",
      options: { "spam": "Kirim ke Spam", "quarantine": "Karantina di Spam", "reject": "Tolak pesan" },
    },
    "mail.security.virusScanEnabled": {
      label: "Blokir email dan lampiran terinfeksi",
      description: "Pindai tanda tangan malware (termasuk EICAR) pada pesan masuk, pesan keluar, dan lampiran serta blokir pengiriman yang terinfeksi.",
    },
    "mail.security.blockExecutableAttachments": {
      label: "Blokir lampiran yang dapat dieksekusi",
      description: "Blokir lampiran dengan ekstensi berkas yang dapat dieksekusi (.exe, .bat, .cmd, .scr, .pif, .com, .vbs) pada email masuk dan keluar.",
    },
    "mail.legalSignature": {
      label: "Pemberitahuan hukum wajib",
      description: "Tambahkan otomatis pernyataan hukum organisasi di akhir semua pesan keluar dalam teks biasa dan HTML. Pengirim tidak dapat menghapusnya.",
    },
    "mail.attachments.maxOutboundBytes": {
      label: "Ukuran maksimum lampiran email keluar (byte)",
      description: "Batas ukuran total lampiran per email keluar. Seperti Google Workspace, default 25 MB (26.214.400 byte).",
    },
    "mail.attachments.maxInboundBytes": {
      label: "Ukuran maksimum lampiran email masuk (byte)",
      description: "Batas ukuran total lampiran per email masuk. Seperti Google Workspace, default 50 MB (52.428.800 byte).",
    },
    "mail.gateway.enabled": {
      label: "Gateway email keluar organisasi",
      description: "Kirim email keluar organisasi melalui gateway relai SMTP yang dikonfigurasi.",
    },
    "mail.gateway.relayDomains": {
      label: "Domain yang dihosting dengan pengiriman via relai SMTP",
      description: "Email OWS memakai relai keluar jika domain penerima sama persis. Domain lain yang dihosting tetap memakai pengiriman lokal.",
    },
    "mail.gateway.host": {
      label: "Host gateway keluar",
      description: "Nama host gateway relai SMTP organisasi, misalnya smtp-relay.example.com.",
    },
    "mail.gateway.port": {
      label: "Port gateway keluar",
      description: "Port SMTP gateway keluar, 587 untuk STARTTLS atau 465 untuk TLS.",
    },
    "mail.gateway.security": {
      label: "Keamanan gateway keluar",
      description: "Pilih STARTTLS atau TLS untuk gateway SMTP keluar. Tanpa enkripsi hanya untuk uji loopback.",
      options: { "starttls": "STARTTLS", "tls": "TLS", "none": "Tanpa enkripsi" },
    },
    "mail.gateway.user": {
      label: "Nama pengguna gateway keluar",
      description: "Nama pengguna opsional untuk autentikasi ke gateway SMTP keluar.",
    },
    "mail.gateway.secret": {
      label: "Sandi gateway keluar",
      description: "Sandi opsional untuk gateway SMTP keluar. Disimpan terenkripsi di server.",
    },
    "mail.gateway.from": {
      label: "Alamat pengirim gateway keluar",
      description: "Alamat terverifikasi untuk MAIL FROM dan From saat merelai email eksternal, misalnya no-reply@example.com. Kosongkan untuk mempertahankan alamat tiap kotak surat.",
    },
    "mail.gateway.fromName": {
      label: "Nama pengirim gateway keluar",
      description: "Nama opsional yang ditampilkan bersama alamat pengirim gateway keluar.",
    },
    "mail.google.authorizeEndpoint": {
      label: "Alamat login Google",
      description: "Endpoint otorisasi OAuth Google. Ubah hanya untuk cloud nasional atau relai sendiri.",
    },
    "mail.google.tokenEndpoint": {
      label: "Alamat token Google",
      description: "Endpoint token OAuth Google. Ubah hanya untuk cloud nasional atau relai sendiri.",
    },
    "mail.google.revokeEndpoint": {
      label: "Alamat pencabutan token Google",
      description: "Endpoint pencabutan token OAuth Google. Ubah hanya untuk cloud nasional atau relai sendiri.",
    },
    "mail.google.apiEndpoint": {
      label: "Alamat Gmail API",
      description: "Alamat Gmail API. Ubah hanya untuk cloud nasional atau relai sendiri.",
    },
    "mail.microsoft.loginEndpoint": {
      label: "Alamat login Microsoft",
      description: "Alamat login Microsoft Entra tanpa bagian penyewa. Ubah hanya untuk cloud nasional atau relai sendiri.",
    },
    "mail.microsoft.graphEndpoint": {
      label: "Alamat Microsoft Graph",
      description: "Alamat Microsoft Graph. Ubah hanya untuk cloud nasional atau relai sendiri.",
    },
    "mail.undoSendSeconds": {
      label: "Jangka waktu pembatalan pengiriman",
      description: "Waktu tunggu sebelum pesan dikirim. Berlaku sampai anggota memilih durasi sendiri.",
      options: { "5": "5 detik", "10": "10 detik", "15": "15 detik", "20": "20 detik", "30": "30 detik" },
    },
  },
  "vi-VN": {
    "mail.external.inbound": {
      label: "Thư đến từ bên ngoài",
      description: "Cho phép chỉ thư nội bộ, thư trả lời thư đã gửi, miền đã chọn hoặc mọi người gửi bên ngoài.",
      options: { "internal": "Chỉ nội bộ", "replies": "Chỉ thư trả lời", "domains": "Miền đã chọn", "all": "Mọi người gửi" },
    },
    "mail.external.domains": {
      label: "Miền người gửi được phép",
      description: "Khi chọn miền, miền người gửi phải khớp chính xác với một miền trong danh sách.",
    },
    "mail.external.outbound": {
      label: "Gửi thư ra bên ngoài",
      description: "Cho phép người gửi này gửi thư ra ngoài tổ chức.",
    },
    "mail.selfHosted": {
      label: "Thư tự lưu trữ",
      description: "Dùng máy chủ thư riêng của tổ chức. Khi tắt, không gian làm việc không kết nối tới máy chủ đó. Thành viên vẫn có thể kết nối hộp thư ngoài theo chính sách.",
    },
    "mail.native.mode": {
      label: "Máy chủ thư",
      description: "Tắt dịch vụ, thử cục bộ trên máy chủ không gian làm việc chỉ cho miền minh hoạ openworkspace.test (ows add mail --test) hoặc kết nối open-workspace-mail qua socket Unix, HTTP hoặc HTTPS.",
      options: { "off": "Tắt", "test": "Thử cục bộ", "connected": "Kết nối dịch vụ thư" },
    },
    "mail.native.url": {
      label: "Địa chỉ máy chủ thư",
      description: "Địa chỉ không gian làm việc dùng để kết nối open-workspace-mail, như unix:///var/run/open-workspace-mail.sock, http://127.0.0.1:8026 khi thử nghiệm hoặc https://mail-internal.example.com trong cụm.",
    },
    "mail.native.secret": {
      label: "Khoá bí mật nội bộ của máy chủ thư",
      description: "Khoá bí mật Bearer dùng chung để gọi API nội bộ của open-workspace-mail. Giá trị này được mã hoá trên máy chủ và không xuất hiện trên trang hay trong nhật ký.",
    },
    "mail.import.personal": {
      label: "Cho phép thành viên nhập thư của mình",
      description: "Thành viên có thể đăng nhập hộp thư nguồn và sao chép thư vào hộp thư cá nhân do tổ chức cấp. Danh sách máy chủ IMAP được phép và chính sách lưu trú dữ liệu vẫn áp dụng.",
    },
    "mail.import.url": {
      label: "Dịch vụ nhập thư riêng",
      description: "Dịch vụ di chuyển thư được bản triển khai này tin cậy. Dịch vụ nhận thông tin xác thực hộp thư khi nhập. Phải dùng HTTPS ngoài địa chỉ vòng lặp.",
    },
    "mail.import.secret": {
      label: "Thông tin xác thực dịch vụ nhập thư",
      description: "Thông tin xác thực dùng chung với dịch vụ nhập riêng trên toàn bản triển khai, được mã hoá trên máy chủ không gian làm việc.",
    },
    "mail.sync.mode": {
      label: "Chế độ đồng bộ hóa",
      description: "Đồng bộ thông minh kiểm tra hộp thư công việc cá nhân trong nền. Chế độ theo yêu cầu chỉ kiểm tra khi đang dùng thư.",
      options: { "smart": "Đồng bộ hóa thông minh", "onDemand": "Theo yêu cầu" },
    },
    "mail.sync.days": {
      label: "Lưu thư gần đây vào bộ nhớ đệm",
      description: "Bộ nhớ đệm có giới hạn chỉ lưu tóm tắt gần đây và thư đã mở. Vẫn có thể tìm thư cũ.",
      options: { "7": "7 ngày", "30": "30 ngày", "90": "90 ngày" },
    },
    "mail.sync.background": {
      label: "Thông báo khi Thư đang đóng",
      description: "Thông báo thư mới ngay cả khi đã đóng ứng dụng thư, theo tuỳ chọn thông báo cá nhân.",
    },
    "mail.externalAccounts.allowed": {
      label: "Cho phép tài khoản thư bên ngoài",
      description: "Cho phép thành viên kết nối và đồng bộ hộp thư cá nhân bên ngoài (Gmail, Microsoft 365 và IMAP/SMTP). Khi tắt, cả tổ chức không thể tạo kết nối ngoài mới, đọc, đồng bộ hay gửi thư bên ngoài.",
    },
    "mail.connect.providers": {
      label: "Hộp thư được phép kết nối",
      description: "Chọn trong các loại gmail (Gmail), microsoft (Microsoft 365), imap (IMAP/SMTP). Hai loại đầu cần cấu hình thêm ứng dụng của tổ chức bên dưới.",
    },
    "mail.imap.preset": {
      label: "Máy chủ thư được đề xuất",
      description: "Máy chủ, cổng và phương thức mã hoá IMAP và SMTP được gợi ý khi thiết lập thư. Cả hai máy chủ phải được cho phép.",
    },
    "mail.imap.servers": {
      label: "Máy chủ IMAP và SMTP được phép",
      description: "Nhập tên máy chủ IMAP và SMTP (imap.example.com) hoặc toàn bộ miền (*.example.com). Danh sách mặc định trống. Máy chủ ngoài danh sách bị từ chối.",
    },
    "mail.google.clientId": {
      label: "Mã ứng dụng khách Google",
      description: "Mã ứng dụng khách OAuth của ứng dụng web nội bộ mà tổ chức đăng ký với Google. Ứng dụng nội bộ không cần xét duyệt phạm vi hạn chế của Gmail. Dùng URI chuyển hướng trong “Bảng điều khiển quản trị › Ứng dụng › Thư”.",
    },
    "mail.google.clientSecret": {
      label: "Khoá bí mật của ứng dụng khách Google",
      description: "Khoá bí mật của ứng dụng khách này. Giá trị này được mã hoá trên máy chủ và không xuất hiện trên trang hay trong nhật ký.",
    },
    "mail.microsoft.clientId": {
      label: "Mã ứng dụng khách Microsoft",
      description: "ID ứng dụng (máy khách) do tổ chức đăng ký trong Microsoft Entra. Quản trị viên phải chấp thuận các quyền được uỷ quyền Mail.ReadWrite, Mail.Send, Mail.ReadWrite.Shared, Mail.Send.Shared, User.Read. Dùng URI chuyển hướng trong “Bảng điều khiển quản trị › Ứng dụng › Thư”.",
    },
    "mail.microsoft.tenant": {
      label: "Đối tượng thuê Microsoft",
      description: "ID hoặc miền đối tượng thuê Microsoft Entra được phép đăng nhập. Nhập organizations để cho phép mọi tài khoản công việc.",
    },
    "mail.microsoft.clientSecret": {
      label: "Khoá bí mật của ứng dụng khách Microsoft",
      description: "Khoá bí mật của ứng dụng khách này. Giá trị này được mã hoá trên máy chủ và không xuất hiện trên trang hay trong nhật ký.",
    },
    "mail.google.serviceAccount": {
      label: "Khoá tài khoản dịch vụ Google cho hộp thư được uỷ quyền",
      description: "Khoá JSON của tài khoản dịch vụ được quản trị viên Google Workspace uỷ quyền toàn miền cho https://www.googleapis.com/auth/gmail.modify trong Bảo mật › Kiểm soát API. Không gian làm việc xác nhận với Google rằng người dùng đã chấp nhận uỷ quyền Gmail rồi chỉ thay mặt người đó truy cập hộp thư. Không có khoá thì không có hộp thư uỷ quyền. Giá trị này được mã hoá trên máy chủ và không xuất hiện trên trang hay trong nhật ký.",
    },
    "mail.microsoft.sharedMailboxes": {
      label: "Hộp thư chung Microsoft 365 có thể tìm thấy",
      description: "Nhập địa chỉ hoặc Tên <địa chỉ>. Microsoft Graph không liệt kê hộp thư chung nên không gian làm việc dùng tài khoản thành viên để kiểm tra từng hộp thư trong Microsoft 365 và chỉ hiện hộp thư được phép mở. Vẫn có thể mở hộp thư khác bằng địa chỉ.",
    },
    "mail.imap.oauth.authorizeEndpoint": {
      label: "Địa chỉ đăng nhập OAuth của máy chủ IMAP",
      description: "Điểm cuối uỷ quyền OAuth 2.0 của máy chủ IMAP và SMTP, ví dụ https://sso.example.com/oauth2/authorize. Khi có địa chỉ mã thông báo và ID ứng dụng khách, thành viên đăng nhập tại đây mà không cần mật khẩu ứng dụng. Máy chủ dùng OAUTHBEARER (RFC 7628) hoặc XOAUTH2. Dùng HTTPS hoặc địa chỉ trên máy này.",
    },
    "mail.imap.oauth.tokenEndpoint": {
      label: "Địa chỉ mã thông báo OAuth của máy chủ IMAP",
      description: "Điểm cuối mã thông báo OAuth 2.0 trên cùng máy chủ uỷ quyền. Dùng HTTPS hoặc địa chỉ trên máy này.",
    },
    "mail.imap.oauth.clientId": {
      label: "ID ứng dụng khách OAuth của máy chủ IMAP",
      description: "ID ứng dụng khách của tổ chức trên máy chủ uỷ quyền đó. Dùng URI chuyển hướng trong “Bảng điều khiển quản trị › Ứng dụng › Thư”.",
    },
    "mail.imap.oauth.clientSecret": {
      label: "Khoá bí mật của ứng dụng khách OAuth cho máy chủ IMAP",
      description: "Khoá bí mật của ứng dụng khách nếu có. Giá trị này được mã hoá trên máy chủ và không xuất hiện trên trang hay trong nhật ký.",
    },
    "mail.imap.oauth.scope": {
      label: "Phạm vi OAuth của máy chủ IMAP",
      description: "Phân tách bằng dấu cách các phạm vi đăng nhập IMAP và SMTP bằng mã thông báo, ví dụ Gmail (https://mail.google.com/), Exchange Online (https://outlook.office.com/IMAP.AccessAsUser.All https://outlook.office.com/SMTP.Send offline_access). Thêm offline_access nếu máy chủ yêu cầu chỉ rõ việc xin mã làm mới.",
    },
    "mail.google.region": {
      label: "Khu vực dữ liệu Gmail",
      description: "Nhập khu vực lưu thư Gmail (Google Workspace) theo Bảng điều khiển quản trị › Tài khoản › Khu vực dữ liệu. Nếu để trống thì khu vực chưa được khai báo và chính sách hạn chế nơi lưu thư sẽ chặn kết nối.",
    },
    "mail.microsoft.region": {
      label: "Khu vực dữ liệu Microsoft 365",
      description: "Nhập khu vực lưu thư Exchange Online (Microsoft 365) theo Bảng điều khiển quản trị › Tài khoản › Khu vực dữ liệu. Nếu để trống thì khu vực chưa được khai báo và chính sách hạn chế nơi lưu thư sẽ chặn kết nối.",
    },
    "mail.imap.region": {
      label: "Khu vực dữ liệu IMAP",
      description: "Nhập khu vực lưu thư IMAP theo Bảng điều khiển quản trị › Tài khoản › Khu vực dữ liệu. Nếu để trống thì khu vực chưa được khai báo và chính sách hạn chế nơi lưu thư sẽ chặn kết nối.",
    },
    "mail.delivery.retentionDays": {
      label: "Thời hạn lưu nhật ký chuyển thư",
      description: "Lưu kết quả chuyển thư từ máy chủ tổ chức cho từng người nhận từ 7 ngày đến 2 năm, mặc định 90 ngày. Bản ghi không chứa tiêu đề, nội dung hay tệp đính kèm và bị xoá cùng nhật ký gửi khi hết hạn.",
    },
    "mail.imapEnabled": {
      label: "Cho phép ứng dụng IMAP bên ngoài",
      description: "Cho phép truy cập hộp thư tổ chức bằng ứng dụng IMAP bên ngoài (Thunderbird, Apple Mail). Khi tắt, chặn truy cập và cấp thông tin xác thực.",
    },
    "mail.popEnabled": {
      label: "Cho phép ứng dụng POP bên ngoài",
      description: "Cho phép truy cập hộp thư tổ chức bằng ứng dụng POP3 bên ngoài. Mặc định tắt. Khi tắt, chặn truy cập và cấp thông tin xác thực.",
    },
    "mail.security.spamFilterEnabled": {
      label: "Lọc thư rác",
      description: "Kiểm tra thư đến theo ngưỡng thư rác của tổ chức và chuyển thư bị đánh dấu vào Thư rác hoặc vùng cách ly.",
    },
    "mail.security.spamThreshold": {
      label: "Ngưỡng thư rác (1–20)",
      description: "Thư có điểm bằng hoặc cao hơn ngưỡng này sẽ bị đánh dấu là thư rác. Từ 1 đến 20, mặc định là 5.",
    },
    "mail.security.spamAction": {
      label: "Cách xử lý thư rác",
      description: "Chuyển thư bị đánh dấu vào Thư rác, cách ly hoặc từ chối khi chuyển phát.",
      options: { "spam": "Chuyển vào Thư rác", "quarantine": "Cách ly trong Thư rác", "reject": "Từ chối thư" },
    },
    "mail.security.virusScanEnabled": {
      label: "Chặn thư và tệp đính kèm bị nhiễm mã độc",
      description: "Quét dấu hiệu phần mềm độc hại (kể cả EICAR) trong thư đến, thư đi và tệp đính kèm, rồi chặn chuyển thư bị nhiễm.",
    },
    "mail.security.blockExecutableAttachments": {
      label: "Chặn tệp thực thi đính kèm",
      description: "Chặn tệp đính kèm có phần mở rộng thực thi (.exe, .bat, .cmd, .scr, .pif, .com, .vbs) trong thư đến và thư đi.",
    },
    "mail.legalSignature": {
      label: "Thông báo pháp lý bắt buộc",
      description: "Tự động thêm tuyên bố pháp lý của tổ chức vào cuối mọi thư đi ở cả dạng văn bản thuần và HTML. Người gửi không thể xoá.",
    },
    "mail.attachments.maxOutboundBytes": {
      label: "Dung lượng tối đa của tệp đính kèm thư đi (byte)",
      description: "Tổng dung lượng tệp đính kèm tối đa mỗi thư đi. Mặc định 25 MB (26.214.400 byte) như Google Workspace.",
    },
    "mail.attachments.maxInboundBytes": {
      label: "Dung lượng tối đa của tệp đính kèm thư đến (byte)",
      description: "Tổng dung lượng tệp đính kèm tối đa mỗi thư đến. Mặc định 50 MB (52.428.800 byte) như Google Workspace.",
    },
    "mail.gateway.enabled": {
      label: "Cổng thư đi của tổ chức",
      description: "Chuyển thư đi của tổ chức qua cổng chuyển tiếp SMTP đã cấu hình.",
    },
    "mail.gateway.relayDomains": {
      label: "Miền được lưu trữ nhận thư qua chuyển tiếp SMTP",
      description: "Thư OWS dùng chuyển tiếp đi nếu miền người nhận khớp chính xác. Các miền được lưu trữ khác vẫn được chuyển cục bộ.",
    },
    "mail.gateway.host": {
      label: "Máy chủ cổng thư đi",
      description: "Tên máy chủ của cổng chuyển tiếp SMTP của tổ chức, ví dụ smtp-relay.example.com.",
    },
    "mail.gateway.port": {
      label: "Cổng kết nối của cổng thư đi",
      description: "Cổng SMTP của cổng thư đi, 587 cho STARTTLS hoặc 465 cho TLS.",
    },
    "mail.gateway.security": {
      label: "Bảo mật cổng thư đi",
      description: "Chọn STARTTLS hoặc TLS cho cổng SMTP đi. Chỉ được bỏ mã hoá khi thử qua địa chỉ vòng lặp.",
      options: { "starttls": "STARTTLS", "tls": "TLS", "none": "Không mã hoá" },
    },
    "mail.gateway.user": {
      label: "Tên người dùng cổng thư đi",
      description: "Tên người dùng không bắt buộc để xác thực với cổng SMTP đi.",
    },
    "mail.gateway.secret": {
      label: "Mật khẩu cổng thư đi",
      description: "Mật khẩu tuỳ chọn cho cổng SMTP đi, được mã hoá trên máy chủ.",
    },
    "mail.gateway.from": {
      label: "Địa chỉ người gửi của cổng thư đi",
      description: "Địa chỉ đã xác minh cho MAIL FROM và From khi chuyển tiếp thư ra ngoài, ví dụ no-reply@example.com. Để trống để giữ địa chỉ của từng hộp thư.",
    },
    "mail.gateway.fromName": {
      label: "Tên người gửi của cổng thư đi",
      description: "Tên tuỳ chọn hiển thị cùng địa chỉ người gửi của cổng thư đi.",
    },
    "mail.google.authorizeEndpoint": {
      label: "Địa chỉ đăng nhập Google",
      description: "Điểm cuối uỷ quyền OAuth của Google. Chỉ thay đổi khi dùng đám mây quốc gia hoặc dịch vụ chuyển tiếp riêng.",
    },
    "mail.google.tokenEndpoint": {
      label: "Địa chỉ mã thông báo Google",
      description: "Điểm cuối mã thông báo OAuth của Google. Chỉ thay đổi khi dùng đám mây quốc gia hoặc dịch vụ chuyển tiếp riêng.",
    },
    "mail.google.revokeEndpoint": {
      label: "Địa chỉ thu hồi mã thông báo Google",
      description: "Điểm cuối thu hồi mã thông báo OAuth của Google. Chỉ thay đổi khi dùng đám mây quốc gia hoặc dịch vụ chuyển tiếp riêng.",
    },
    "mail.google.apiEndpoint": {
      label: "Địa chỉ Gmail API",
      description: "Địa chỉ Gmail API. Chỉ thay đổi khi dùng đám mây quốc gia hoặc dịch vụ chuyển tiếp riêng.",
    },
    "mail.microsoft.loginEndpoint": {
      label: "Địa chỉ đăng nhập Microsoft",
      description: "Địa chỉ đăng nhập Microsoft Entra không gồm phần đối tượng thuê. Chỉ thay đổi khi dùng đám mây quốc gia hoặc dịch vụ chuyển tiếp riêng.",
    },
    "mail.microsoft.graphEndpoint": {
      label: "Địa chỉ Microsoft Graph",
      description: "Địa chỉ Microsoft Graph. Chỉ thay đổi khi dùng đám mây quốc gia hoặc dịch vụ chuyển tiếp riêng.",
    },
    "mail.undoSendSeconds": {
      label: "Thời gian huỷ gửi thư",
      description: "Thời gian chờ trước khi gửi thư. Áp dụng cho đến khi thành viên chọn thời gian riêng.",
      options: { "5": "5 giây", "10": "10 giây", "15": "15 giây", "20": "20 giây", "30": "30 giây" },
    },
  },
  "ar-SA": {
    "mail.external.inbound": {
      label: "البريد الوارد من خارج المؤسسة",
      description: "اسمح بالبريد الداخلي فقط أو بالردود على الرسائل المرسلة أو بنطاقات محددة أو بكل المرسلين الخارجيين.",
      options: { "internal": "داخلي فقط", "replies": "الردود فقط", "domains": "نطاقات محددة", "all": "كل المرسلين" },
    },
    "mail.external.domains": {
      label: "نطاقات المرسلين المسموح بها",
      description: "عند تحديد نطاقات، يجب أن يطابق نطاق المرسل أحد نطاقات القائمة تمامًا.",
    },
    "mail.external.outbound": {
      label: "إرسال بريد خارجي",
      description: "السماح لهذا المرسل بإرسال رسائل خارج المؤسسة.",
    },
    "mail.selfHosted": {
      label: "بريد مستضاف ذاتيًا",
      description: "استخدام خادم البريد الأصلي للمؤسسة. عند الإيقاف لا تتصل به مساحة العمل، ويظل بإمكان الأعضاء ربط صناديق بريد خارجية وفق السياسة.",
    },
    "mail.native.mode": {
      label: "خادم البريد",
      description: "أوقف الخدمة أو اختبرها محليًا على جهاز مساحة العمل لنطاق العرض openworkspace.test فقط (ows add mail --test) أو اتصل بخدمة open-workspace-mail عبر مقبس Unix أو HTTP أو HTTPS.",
      options: { "off": "إيقاف", "test": "اختبار محلي", "connected": "الاتصال بخدمة البريد" },
    },
    "mail.native.url": {
      label: "عنوان خادم البريد",
      description: "عنوان اتصال مساحة العمل بخدمة open-workspace-mail مثل unix:///var/run/open-workspace-mail.sock أو http://127.0.0.1:8026 للاختبار أو https://mail-internal.example.com في عنقود.",
    },
    "mail.native.secret": {
      label: "سر خادم البريد الداخلي",
      description: "سر Bearer مشترك لاستدعاءات API الداخلية في open-workspace-mail. تُحفظ القيمة مشفّرة على الخادم ولا تظهر على الصفحة أو في السجلات.",
    },
    "mail.import.personal": {
      label: "السماح للأعضاء باستيراد بريدهم",
      description: "يمكن للأعضاء الدخول إلى الصندوق المصدر ونسخ البريد إلى الصندوق الشخصي الذي خصصته المؤسسة. تظل قائمة خوادم IMAP المسموح بها وسياسة إقامة البيانات ساريتين.",
    },
    "mail.import.url": {
      label: "خدمة استيراد البريد الخاصة",
      description: "خدمة ترحيل البريد الموثوقة لهذا النشر. تتلقى بيانات اعتماد صندوق البريد عند الاستيراد. يلزم HTTPS خارج واجهة الاسترجاع المحلي.",
    },
    "mail.import.secret": {
      label: "بيانات اعتماد خدمة استيراد البريد",
      description: "بيانات اعتماد مشتركة مع خدمة الاستيراد الخاصة على مستوى النشر، تُحفظ مشفّرة على خادم مساحة العمل.",
    },
    "mail.sync.mode": {
      label: "وضع المزامنة",
      description: "تفحص المزامنة الذكية صناديق العمل الشخصية في الخلفية. عند الطلب، يقتصر الفحص على وقت استخدام البريد.",
      options: { "smart": "المزامنة الذكية", "onDemand": "عند الطلب" },
    },
    "mail.sync.days": {
      label: "تخزين البريد الحديث مؤقتًا",
      description: "تحتفظ الذاكرة المؤقتة المحدودة بالملخصات الحديثة والرسائل المفتوحة فقط. يظل البحث في البريد الأقدم متاحًا.",
      options: { "7": "٧ أيام", "30": "٣٠ يومًا", "90": "٩٠ يومًا" },
    },
    "mail.sync.background": {
      label: "تلقّي إشعارات عند إغلاق البريد الإلكتروني",
      description: "ينبّه إلى الرسائل الجديدة حتى عند إغلاق البريد وفق تفضيلات الإشعارات الشخصية.",
    },
    "mail.externalAccounts.allowed": {
      label: "السماح بحسابات البريد الخارجية",
      description: "يسمح بربط صناديق البريد الخارجية الشخصية ومزامنتها (Gmail وMicrosoft 365 وIMAP/SMTP). عند الإيقاف تُحظر الاتصالات الخارجية الجديدة وقراءة البريد الخارجي ومزامنته وإرساله في المؤسسة بأكملها.",
    },
    "mail.connect.providers": {
      label: "صناديق البريد المسموح بربطها",
      description: "اختر من بين gmail ‏(Gmail) أو microsoft ‏(Microsoft 365) أو imap ‏(IMAP/SMTP). يتطلب الخياران الأولان إعداد تطبيق المؤسسة أدناه أيضًا.",
    },
    "mail.imap.preset": {
      label: "خوادم البريد المقترحة",
      description: "المضيفون والمنافذ والتشفير المقترحون لخادمي IMAP وSMTP عند إعداد البريد. يجب السماح بكلا الخادمين.",
    },
    "mail.imap.servers": {
      label: "خوادم IMAP وSMTP المسموح بها",
      description: "أدخل اسم مضيف IMAP وSMTP ‏(imap.example.com) أو كل مضيفي النطاق (*.example.com). القائمة فارغة تلقائيًا وتُرفض الخوادم غير المدرجة.",
    },
    "mail.google.clientId": {
      label: "معرّف عميل تطبيق Google",
      description: "معرّف عميل OAuth لتطبيق الويب الداخلي للمؤسسة لدى Google. لا تحتاج التطبيقات الداخلية إلى مراجعة نطاقات Gmail المقيّدة. استخدم URI إعادة التوجيه الظاهر في «وحدة تحكم المشرف › التطبيقات › البريد».",
    },
    "mail.google.clientSecret": {
      label: "سر عميل تطبيق Google",
      description: "سر العميل لهذا التطبيق. تُحفظ القيمة مشفّرة على الخادم ولا تظهر على الصفحة أو في السجلات.",
    },
    "mail.microsoft.clientId": {
      label: "معرّف عميل تطبيق Microsoft",
      description: "معرّف التطبيق (العميل) الذي سجلته المؤسسة في Microsoft Entra. يجب أن يوافق المشرف على الأذونات المفوّضة Mail.ReadWrite, Mail.Send, Mail.ReadWrite.Shared, Mail.Send.Shared, User.Read. استخدم URI إعادة التوجيه الظاهر في «وحدة تحكم المشرف › التطبيقات › البريد».",
    },
    "mail.microsoft.tenant": {
      label: "مستأجر Microsoft",
      description: "معرّف مستأجر Microsoft Entra أو نطاقه المسموح بالدخول منه. أدخل organizations للسماح بأي حساب عمل.",
    },
    "mail.microsoft.clientSecret": {
      label: "سر عميل تطبيق Microsoft",
      description: "سر العميل لهذا التطبيق. تُحفظ القيمة مشفّرة على الخادم ولا تظهر على الصفحة أو في السجلات.",
    },
    "mail.google.serviceAccount": {
      label: "مفتاح حساب خدمة Google لصناديق البريد المفوّضة",
      description: "مفتاح JSON لحساب خدمة منحه مشرفو Google Workspace تفويضًا على مستوى النطاق لصلاحية https://www.googleapis.com/auth/gmail.modify ضمن الأمان › عناصر تحكم API. تتحقق مساحة العمل من قبول تفويض Gmail لدى Google وتعمل نيابة عن ذلك الشخص وحده. لا تتوفر الصناديق المفوّضة دون المفتاح. تُحفظ القيمة مشفّرة على الخادم ولا تظهر على الصفحة أو في السجلات.",
    },
    "mail.microsoft.sharedMailboxes": {
      label: "صناديق بريد Microsoft 365 المشتركة القابلة للبحث",
      description: "أدخل العنوان أو الاسم <العنوان>. لا يسرد Microsoft Graph الصناديق المشتركة، فتتحقق مساحة العمل من كل صندوق في Microsoft 365 بحساب العضو ولا تعرض إلا ما يمكنه فتحه. يمكن فتح الصناديق الأخرى بالعنوان.",
    },
    "mail.imap.oauth.authorizeEndpoint": {
      label: "عنوان تسجيل الدخول عبر OAuth لخوادم IMAP",
      description: "نقطة تفويض OAuth 2.0 لخوادم IMAP وSMTP مثل https://sso.example.com/oauth2/authorize. بعد ضبط عنوان الرمز ومعرّف العميل يدخل الأعضاء هنا دون كلمة مرور تطبيق، ويُستخدم OAUTHBEARER (RFC 7628) أو XOAUTH2 للدخول إلى الخوادم. استخدم HTTPS أو عنوانًا على هذا الجهاز.",
    },
    "mail.imap.oauth.tokenEndpoint": {
      label: "عنوان رمز OAuth لخوادم IMAP",
      description: "نقطة إصدار رمز OAuth 2.0 على خادم التفويض نفسه. استخدم HTTPS أو عنوانًا على هذا الجهاز.",
    },
    "mail.imap.oauth.clientId": {
      label: "معرّف عميل OAuth لخوادم IMAP",
      description: "معرّف عميل تطبيق المؤسسة على خادم التفويض هذا. استخدم URI إعادة التوجيه الظاهر في «وحدة تحكم المشرف › التطبيقات › البريد».",
    },
    "mail.imap.oauth.clientSecret": {
      label: "سر عميل OAuth لخوادم IMAP",
      description: "سر عميل التطبيق، إن وُجد. تُحفظ القيمة مشفّرة على الخادم ولا تظهر على الصفحة أو في السجلات.",
    },
    "mail.imap.oauth.scope": {
      label: "نطاقات OAuth لخوادم IMAP",
      description: "افصل بمسافات نطاقات الدخول بالرمز إلى IMAP وSMTP، مثل Gmail (https://mail.google.com/), Exchange Online (https://outlook.office.com/IMAP.AccessAsUser.All https://outlook.office.com/SMTP.Send offline_access). أضف offline_access إذا كان الخادم يشترط طلب رمز التحديث صراحةً.",
    },
    "mail.google.region": {
      label: "منطقة بيانات Gmail",
      description: "حدّد منطقة تخزين بريد Gmail (Google Workspace) كما تظهر في وحدة تحكم المشرف › الحساب › مناطق البيانات. تركها فارغة يعني عدم تحديدها، فتمنع سياسات تقييد موقع البريد الاتصال.",
    },
    "mail.microsoft.region": {
      label: "منطقة بيانات Microsoft 365",
      description: "حدّد منطقة تخزين بريد Exchange Online (Microsoft 365) كما تظهر في وحدة تحكم المشرف › الحساب › مناطق البيانات. تركها فارغة يعني عدم تحديدها، فتمنع سياسات تقييد موقع البريد الاتصال.",
    },
    "mail.imap.region": {
      label: "منطقة بيانات IMAP",
      description: "حدّد منطقة تخزين بريد IMAP كما تظهر في وحدة تحكم المشرف › الحساب › مناطق البيانات. تركها فارغة يعني عدم تحديدها، فتمنع سياسات تقييد موقع البريد الاتصال.",
    },
    "mail.delivery.retentionDays": {
      label: "مدة الاحتفاظ بسجلات التسليم",
      description: "تُحفظ نتيجة التسليم من خادم المؤسسة لكل مستلم من 7 أيام إلى سنتين، والمدة التلقائية 90 يومًا. لا تُحفظ العناوين أو النصوص أو المرفقات وتُحذف النتائج مع سجل الإرسال عند انتهاء المدة.",
    },
    "mail.imapEnabled": {
      label: "السماح ببرامج IMAP الخارجية",
      description: "يسمح بالوصول إلى صناديق المؤسسة عبر برامج IMAP خارجية (Thunderbird, Apple Mail). عند الإيقاف يُمنع الوصول وإصدار بيانات الاعتماد.",
    },
    "mail.popEnabled": {
      label: "السماح ببرامج POP الخارجية",
      description: "يسمح بالوصول إلى صناديق المؤسسة عبر برامج POP3 خارجية. متوقف تلقائيًا. عند الإيقاف يُمنع الوصول وإصدار بيانات الاعتماد.",
    },
    "mail.security.spamFilterEnabled": {
      label: "فلترة الرسائل غير المرغوب فيها",
      description: "يفحص البريد الوارد وفق حد الرسائل غير المرغوب فيها للمؤسسة وينقل الرسائل المحددة إلى مجلد البريد غير المرغوب فيه أو العزل.",
    },
    "mail.security.spamThreshold": {
      label: "حدّ تصنيف الرسائل غير المرغوب فيها (1–20)",
      description: "تُصنّف الرسائل التي تبلغ درجتها هذا الحد أو تتجاوزه كرسائل غير مرغوب فيها. النطاق من 1 إلى 20 والقيمة التلقائية 5.",
    },
    "mail.security.spamAction": {
      label: "إجراء الرسائل غير المرغوب فيها",
      description: "انقل الرسائل المحددة إلى البريد غير المرغوب فيه أو اعزلها أو ارفضها عند التسليم.",
      options: { "spam": "التسليم إلى مجلد الرسائل غير المرغوب فيها", "quarantine": "العزل في مجلد الرسائل غير المرغوب فيها", "reject": "رفض الرسالة" },
    },
    "mail.security.virusScanEnabled": {
      label: "حظر البريد والمرفقات المصابة",
      description: "يفحص البريد الوارد والصادر والمرفقات بحثًا عن تواقيع البرمجيات الضارة (بما فيها EICAR) ويمنع تسليم الرسائل المصابة.",
    },
    "mail.security.blockExecutableAttachments": {
      label: "حظر المرفقات التنفيذية",
      description: "يحظر المرفقات ذات الامتدادات التنفيذية (.exe, .bat, .cmd, .scr, .pif, .com, .vbs) في البريد الوارد والصادر.",
    },
    "mail.legalSignature": {
      label: "الإشعار القانوني الإلزامي",
      description: "يضيف تلقائيًا الإشعار القانوني للمؤسسة إلى نهاية كل رسالة صادرة بالنص العادي وHTML. لا يمكن للمرسل إزالته.",
    },
    "mail.attachments.maxOutboundBytes": {
      label: "الحد الأقصى لحجم مرفقات الرسائل الصادرة بالبايت",
      description: "الحد الأقصى لإجمالي حجم المرفقات في الرسالة الصادرة الواحدة. القيمة التلقائية 25 MB ‏(٢٦٬٢١٤٬٤٠٠ بايت) كما في Google Workspace.",
    },
    "mail.attachments.maxInboundBytes": {
      label: "الحد الأقصى لحجم مرفقات الرسائل الواردة بالبايت",
      description: "الحد الأقصى لإجمالي حجم المرفقات في الرسالة الواردة الواحدة. القيمة التلقائية 50 MB ‏(٥٢٬٤٢٨٬٨٠٠ بايت) كما في Google Workspace.",
    },
    "mail.gateway.enabled": {
      label: "بوابة البريد الصادر للمؤسسة",
      description: "يوجّه بريد المؤسسة الصادر عبر بوابة ترحيل SMTP المضبوطة.",
    },
    "mail.gateway.relayDomains": {
      label: "نطاقات مستضافة يصلها البريد عبر ترحيل SMTP",
      description: "يستخدم بريد OWS الترحيل الصادر عند تطابق نطاق المستلم تمامًا. يبقى التسليم محليًا للنطاقات المستضافة الأخرى.",
    },
    "mail.gateway.host": {
      label: "مضيف بوابة البريد الصادر",
      description: "اسم مضيف بوابة ترحيل SMTP للمؤسسة، مثل smtp-relay.example.com.",
    },
    "mail.gateway.port": {
      label: "منفذ بوابة البريد الصادر",
      description: "منفذ SMTP للبوابة الصادرة، 587 مع STARTTLS أو 465 مع TLS.",
    },
    "mail.gateway.security": {
      label: "أمان بوابة البريد الصادر",
      description: "اختر STARTTLS أو TLS لبوابة SMTP الصادرة. لا يُسمح بإلغاء التشفير إلا لاختبار الاسترجاع المحلي.",
      options: { "starttls": "STARTTLS", "tls": "TLS", "none": "بلا تشفير" },
    },
    "mail.gateway.user": {
      label: "اسم مستخدم بوابة البريد الصادر",
      description: "اسم مستخدم اختياري للمصادقة لدى بوابة SMTP الصادرة.",
    },
    "mail.gateway.secret": {
      label: "كلمة مرور بوابة البريد الصادر",
      description: "كلمة مرور اختيارية لبوابة SMTP الصادرة، تُحفظ مشفّرة على الخادم.",
    },
    "mail.gateway.from": {
      label: "عنوان المرسل لبوابة البريد الصادر",
      description: "عنوان موثّق يُستخدم في MAIL FROM وFrom عند ترحيل البريد الخارجي، مثل no-reply@example.com. اتركه فارغًا للاحتفاظ بعنوان كل صندوق.",
    },
    "mail.gateway.fromName": {
      label: "اسم المرسل لبوابة البريد الصادر",
      description: "اسم اختياري يظهر مع عنوان المرسل لبوابة البريد الصادر.",
    },
    "mail.google.authorizeEndpoint": {
      label: "عنوان تسجيل الدخول إلى Google",
      description: "نقطة تفويض OAuth لدى Google. لا تغيّر العنوان إلا لسحابة وطنية أو مرحّل خاص بالنشر.",
    },
    "mail.google.tokenEndpoint": {
      label: "عنوان رمز Google",
      description: "نقطة إصدار رمز OAuth لدى Google. لا تغيّر العنوان إلا لسحابة وطنية أو مرحّل خاص بالنشر.",
    },
    "mail.google.revokeEndpoint": {
      label: "عنوان إبطال رموز Google",
      description: "نقطة إبطال رموز OAuth لدى Google. لا تغيّر العنوان إلا لسحابة وطنية أو مرحّل خاص بالنشر.",
    },
    "mail.google.apiEndpoint": {
      label: "عنوان Gmail API",
      description: "عنوان Gmail API. لا تغيّر العنوان إلا لسحابة وطنية أو مرحّل خاص بالنشر.",
    },
    "mail.microsoft.loginEndpoint": {
      label: "عنوان تسجيل الدخول إلى Microsoft",
      description: "عنوان تسجيل الدخول إلى Microsoft Entra دون جزء المستأجر. لا تغيّر العنوان إلا لسحابة وطنية أو مرحّل خاص بالنشر.",
    },
    "mail.microsoft.graphEndpoint": {
      label: "عنوان Microsoft Graph",
      description: "عنوان Microsoft Graph. لا تغيّر العنوان إلا لسحابة وطنية أو مرحّل خاص بالنشر.",
    },
    "mail.undoSendSeconds": {
      label: "مهلة التراجع عن الإرسال",
      description: "مدة الانتظار قبل إرسال الرسالة. تسري حتى يختار العضو مهلة خاصة به.",
      options: { "5": "٥ ثوانٍ", "10": "١٠ ثوانٍ", "15": "١٥ ثانية", "20": "٢٠ ثانية", "30": "٣٠ ثانية" },
    },
  },
  "fa-IR": {
    "mail.external.inbound": {
      label: "ایمیل ورودی از خارج سازمان",
      description: "فقط ایمیل داخلی، پاسخ به پیام‌های ارسالی، دامنه‌های منتخب یا همهٔ فرستندگان خارجی را مجاز کنید.",
      options: { "internal": "فقط داخلی", "replies": "فقط پاسخ‌ها", "domains": "دامنه‌های منتخب", "all": "همهٔ فرستندگان" },
    },
    "mail.external.domains": {
      label: "دامنه‌های مجاز فرستنده",
      description: "در صورت انتخاب دامنه‌ها، دامنهٔ فرستنده باید دقیقاً با یکی از دامنه‌های فهرست مطابقت داشته باشد.",
    },
    "mail.external.outbound": {
      label: "ارسال ایمیل به خارج سازمان",
      description: "اجازه به این فرستنده برای ارسال پیام به خارج سازمان.",
    },
    "mail.selfHosted": {
      label: "ایمیل خودمیزبان",
      description: "از سرور ایمیل خود سازمان استفاده می‌شود. با خاموش کردن، فضای کاری به آن متصل نمی‌شود. اعضا همچنان طبق سیاست می‌توانند صندوق‌های بیرونی را متصل کنند.",
    },
    "mail.native.mode": {
      label: "سرور ایمیل",
      description: "سرویس را خاموش کنید، روی میزبان فضای کاری فقط برای دامنهٔ نمایشی openworkspace.test آزمایش محلی انجام دهید (ows add mail --test) یا از طریق سوکت Unix، HTTP یا HTTPS به open-workspace-mail متصل شوید.",
      options: { "off": "خاموش", "test": "آزمایش محلی", "connected": "اتصال به سرویس ایمیل" },
    },
    "mail.native.url": {
      label: "نشانی سرور ایمیل",
      description: "نشانی اتصال فضای کاری به open-workspace-mail مانند unix:///var/run/open-workspace-mail.sock، برای آزمایش http://127.0.0.1:8026 یا در خوشه https://mail-internal.example.com.",
    },
    "mail.native.secret": {
      label: "رمز داخلی سرور ایمیل",
      description: "رمز مشترک Bearer برای فراخوانی API داخلی open-workspace-mail. این مقدار به‌صورت رمزگذاری‌شده روی سرور نگهداری می‌شود و در صفحه یا گزارش‌ها نمایش داده نمی‌شود.",
    },
    "mail.import.personal": {
      label: "اجازه به اعضا برای وارد کردن ایمیل‌های خود",
      description: "اعضا می‌توانند به صندوق مبدأ وارد شوند و ایمیل‌ها را به صندوق شخصی اختصاص‌یافته از سوی سازمان کپی کنند. فهرست سرورهای مجاز IMAP و سیاست محل نگهداری داده همچنان اعمال می‌شوند.",
    },
    "mail.import.url": {
      label: "سرویس خصوصی وارد کردن ایمیل",
      description: "سرویس مهاجرت ایمیل مورد اعتماد این استقرار. هنگام وارد کردن، اطلاعات ورود صندوق را دریافت می‌کند. بیرون از رابط حلقهٔ محلی HTTPS الزامی است.",
    },
    "mail.import.secret": {
      label: "اطلاعات ورود سرویس وارد کردن ایمیل",
      description: "اطلاعات ورود مشترک با سرویس خصوصی وارد کردن در کل استقرار، به‌صورت رمزگذاری‌شده روی سرور فضای کاری ذخیره می‌شود.",
    },
    "mail.sync.mode": {
      label: "حالت همگام‌سازی",
      description: "همگام‌سازی هوشمند صندوق کاری افراد را در پس‌زمینه بررسی می‌کند. حالت درخواستی فقط هنگام استفاده از ایمیل بررسی می‌کند.",
      options: { "smart": "همگام‌سازی هوشمند", "onDemand": "بنا به درخواست" },
    },
    "mail.sync.days": {
      label: "ذخیرهٔ ایمیل‌های اخیر در حافظهٔ نهان",
      description: "حافظهٔ نهان محدود فقط خلاصه‌های اخیر و پیام‌های بازشده را نگه می‌دارد. ایمیل‌های قدیمی همچنان قابل جست‌وجو هستند.",
      options: { "7": "۷ روز", "30": "۳۰ روز", "90": "۹۰ روز" },
    },
    "mail.sync.background": {
      label: "دریافت اعلان حتی وقتی ایمیل بسته است",
      description: "حتی وقتی ایمیل بسته است، طبق تنظیمات شخصی اعلان‌ها از پیام‌های تازه خبر می‌دهد.",
    },
    "mail.externalAccounts.allowed": {
      label: "مجاز کردن حساب‌های ایمیل خارجی",
      description: "اجازهٔ اتصال و همگام‌سازی صندوق‌های خارجی شخصی (Gmail، Microsoft 365 و IMAP/SMTP). با خاموش کردن، اتصال خارجی جدید و خواندن، همگام‌سازی و ارسال ایمیل خارجی در سراسر سازمان مسدود می‌شود.",
    },
    "mail.connect.providers": {
      label: "صندوق‌های قابل اتصال",
      description: "گزینه‌ها شامل gmail ‏(Gmail)، microsoft ‏(Microsoft 365) و imap ‏(IMAP/SMTP) هستند. برای دو مورد اول برنامهٔ سازمان را نیز در پایین تنظیم کنید.",
    },
    "mail.imap.preset": {
      label: "سرورهای ایمیل پیشنهادی",
      description: "میزبان‌ها، درگاه‌ها و رمزگذاری پیشنهادی IMAP و SMTP هنگام تنظیم ایمیل. هر دو سرور باید مجاز باشند.",
    },
    "mail.imap.servers": {
      label: "سرورهای مجاز IMAP و SMTP",
      description: "نام میزبان IMAP و SMTP ‏(imap.example.com) یا همهٔ میزبان‌های دامنه (*.example.com) را وارد کنید. فهرست در ابتدا خالی است و سرورهای خارج از آن رد می‌شوند.",
    },
    "mail.google.clientId": {
      label: "شناسهٔ کلاینت برنامهٔ Google",
      description: "شناسهٔ کلاینت OAuth برنامهٔ وب داخلی سازمان در Google. برنامهٔ داخلی نیازمند بررسی دامنه‌های محدود Gmail نیست. از URI تغییرمسیر نمایش‌داده‌شده در «کنسول مدیریت › برنامه‌ها › ایمیل» استفاده کنید.",
    },
    "mail.google.clientSecret": {
      label: "رمز کلاینت برنامهٔ Google",
      description: "رمز کلاینت این برنامه. این مقدار به‌صورت رمزگذاری‌شده روی سرور نگهداری می‌شود و در صفحه یا گزارش‌ها نمایش داده نمی‌شود.",
    },
    "mail.microsoft.clientId": {
      label: "شناسهٔ کلاینت برنامهٔ Microsoft",
      description: "شناسهٔ برنامه (کلاینت) ثبت‌شدهٔ سازمان در Microsoft Entra. مدیر باید مجوزهای تفویض‌شدهٔ Mail.ReadWrite, Mail.Send, Mail.ReadWrite.Shared, Mail.Send.Shared, User.Read را تأیید کند. از URI تغییرمسیر نمایش‌داده‌شده در «کنسول مدیریت › برنامه‌ها › ایمیل» استفاده کنید.",
    },
    "mail.microsoft.tenant": {
      label: "مستأجر Microsoft",
      description: "شناسه یا دامنهٔ مستأجر Microsoft Entra مجاز برای ورود. برای اجازه به همهٔ حساب‌های کاری organizations را وارد کنید.",
    },
    "mail.microsoft.clientSecret": {
      label: "رمز کلاینت برنامهٔ Microsoft",
      description: "رمز کلاینت این برنامه. این مقدار به‌صورت رمزگذاری‌شده روی سرور نگهداری می‌شود و در صفحه یا گزارش‌ها نمایش داده نمی‌شود.",
    },
    "mail.google.serviceAccount": {
      label: "کلید حساب سرویس Google برای صندوق‌های واگذارشده",
      description: "کلید JSON حساب سرویسی که مدیران Google Workspace در امنیت › کنترل‌های API برای https://www.googleapis.com/auth/gmail.modify در کل دامنه به آن اختیار داده‌اند. فضای کاری پذیرش واگذاری Gmail را از Google بررسی می‌کند و تنها به نمایندگی از همان فرد عمل می‌کند. بدون کلید، صندوق واگذارشده در دسترس نیست. این مقدار به‌صورت رمزگذاری‌شده روی سرور نگهداری می‌شود و در صفحه یا گزارش‌ها نمایش داده نمی‌شود.",
    },
    "mail.microsoft.sharedMailboxes": {
      label: "صندوق‌های مشترک قابل جست‌وجوی Microsoft 365",
      description: "نشانی یا نام <نشانی> را وارد کنید. Microsoft Graph صندوق‌های مشترک را فهرست نمی‌کند، پس فضای کاری هرکدام را در Microsoft 365 با حساب عضو بررسی می‌کند و فقط موارد قابل دسترس را نشان می‌دهد. دیگر صندوق‌ها را می‌توان با نشانی باز کرد.",
    },
    "mail.imap.oauth.authorizeEndpoint": {
      label: "نشانی ورود OAuth سرورهای IMAP",
      description: "نقطهٔ پایانی مجوز OAuth 2.0 سرورهای IMAP و SMTP مانند https://sso.example.com/oauth2/authorize. با تنظیم نشانی توکن و شناسهٔ کلاینت، اعضا بدون گذرواژهٔ برنامه اینجا وارد می‌شوند. ورود به سرورها با OAUTHBEARER (RFC 7628) یا XOAUTH2 انجام می‌شود. از HTTPS یا نشانی روی همین دستگاه استفاده کنید.",
    },
    "mail.imap.oauth.tokenEndpoint": {
      label: "نشانی توکن OAuth سرورهای IMAP",
      description: "نقطهٔ پایانی توکن OAuth 2.0 همان سرور مجوزدهی. از HTTPS یا نشانی روی همین دستگاه استفاده کنید.",
    },
    "mail.imap.oauth.clientId": {
      label: "شناسهٔ کلاینت OAuth سرورهای IMAP",
      description: "شناسهٔ کلاینت برنامهٔ سازمان در همان سرور مجوزدهی. از URI تغییرمسیر نمایش‌داده‌شده در «کنسول مدیریت › برنامه‌ها › ایمیل» استفاده کنید.",
    },
    "mail.imap.oauth.clientSecret": {
      label: "رمز کلاینت OAuth سرورهای IMAP",
      description: "رمز کلاینت برنامه، در صورت وجود. این مقدار به‌صورت رمزگذاری‌شده روی سرور نگهداری می‌شود و در صفحه یا گزارش‌ها نمایش داده نمی‌شود.",
    },
    "mail.imap.oauth.scope": {
      label: "دامنه‌های دسترسی OAuth سرورهای IMAP",
      description: "دامنه‌های ورود با توکن به IMAP و SMTP را با فاصله جدا کنید، مانند Gmail (https://mail.google.com/), Exchange Online (https://outlook.office.com/IMAP.AccessAsUser.All https://outlook.office.com/SMTP.Send offline_access). اگر سرور درخواست صریح توکن نوسازی را لازم می‌داند، offline_access را اضافه کنید.",
    },
    "mail.google.region": {
      label: "منطقهٔ داده‌های Gmail",
      description: "منطقهٔ ذخیرهٔ ایمیل Gmail (Google Workspace) را مطابق کنسول مدیریت › حساب › مناطق داده وارد کنید. در صورت خالی بودن، منطقه اعلام‌نشده است و سیاست محدودیت محل ایمیل مانع اتصال می‌شود.",
    },
    "mail.microsoft.region": {
      label: "منطقهٔ داده‌های Microsoft 365",
      description: "منطقهٔ ذخیرهٔ ایمیل Exchange Online (Microsoft 365) را مطابق کنسول مدیریت › حساب › مناطق داده وارد کنید. در صورت خالی بودن، منطقه اعلام‌نشده است و سیاست محدودیت محل ایمیل مانع اتصال می‌شود.",
    },
    "mail.imap.region": {
      label: "منطقهٔ داده‌های IMAP",
      description: "منطقهٔ ذخیرهٔ ایمیل IMAP را مطابق کنسول مدیریت › حساب › مناطق داده وارد کنید. در صورت خالی بودن، منطقه اعلام‌نشده است و سیاست محدودیت محل ایمیل مانع اتصال می‌شود.",
    },
    "mail.delivery.retentionDays": {
      label: "مدت نگهداری سوابق تحویل",
      description: "نتیجهٔ تحویل از سرور سازمان برای هر گیرنده از 7 روز تا 2 سال با پیش‌فرض 90 روز نگهداری می‌شود. شامل موضوع، متن یا پیوست نیست و پس از انقضا همراه سابقهٔ ارسال حذف می‌شود.",
    },
    "mail.imapEnabled": {
      label: "اجازه به کلاینت‌های بیرونی IMAP",
      description: "اجازهٔ دسترسی به صندوق سازمان با کلاینت خارجی IMAP (Thunderbird, Apple Mail). با خاموش کردن، دسترسی و صدور اطلاعات ورود مسدود می‌شود.",
    },
    "mail.popEnabled": {
      label: "اجازه به کلاینت‌های خارجی POP",
      description: "اجازهٔ دسترسی به صندوق سازمان با کلاینت خارجی POP3. پیش‌فرض خاموش است. با خاموش کردن، دسترسی و صدور اطلاعات ورود مسدود می‌شود.",
    },
    "mail.security.spamFilterEnabled": {
      label: "فیلتر هرزنامه‌ها",
      description: "ایمیل ورودی را با آستانهٔ هرزنامهٔ سازمان می‌سنجد و پیام‌های علامت‌خورده را به هرزنامه یا قرنطینه می‌فرستد.",
    },
    "mail.security.spamThreshold": {
      label: "آستانهٔ هرزنامه (۱ تا ۲۰)",
      description: "پیام‌هایی با امتیاز برابر یا بیشتر از این آستانه هرزنامه شمرده می‌شوند. از 1 تا 20 با پیش‌فرض 5.",
    },
    "mail.security.spamAction": {
      label: "اقدام برای هرزنامه",
      description: "پیام‌های علامت‌خورده را به هرزنامه ببرید، قرنطینه کنید یا هنگام تحویل رد کنید.",
      options: { "spam": "تحویل به پوشهٔ هرزنامه", "quarantine": "قرنطینه در پوشهٔ هرزنامه", "reject": "رد پیام" },
    },
    "mail.security.virusScanEnabled": {
      label: "مسدود کردن ایمیل‌ها و پیوست‌های آلوده",
      description: "پیام‌های ورودی، خروجی و پیوست‌ها را برای امضای بدافزار (از جمله EICAR) بررسی و از تحویل پیام‌های آلوده جلوگیری می‌کند.",
    },
    "mail.security.blockExecutableAttachments": {
      label: "مسدود کردن پیوست‌های اجرایی",
      description: "پیوست‌های دارای پسوند اجرایی (.exe, .bat, .cmd, .scr, .pif, .com, .vbs) را در ایمیل ورودی و خروجی مسدود می‌کند.",
    },
    "mail.legalSignature": {
      label: "اطلاعیهٔ حقوقی الزامی",
      description: "اطلاعیهٔ حقوقی سازمان را خودکار به انتهای همهٔ پیام‌های خروجی در متن ساده و HTML اضافه می‌کند. فرستنده نمی‌تواند آن را حذف کند.",
    },
    "mail.attachments.maxOutboundBytes": {
      label: "حداکثر اندازهٔ پیوست ایمیل خروجی به بایت",
      description: "حداکثر اندازهٔ مجموع پیوست‌ها در هر ایمیل خروجی. مانند Google Workspace، پیش‌فرض 25 MB ‏(۲۶٬۲۱۴٬۴۰۰ بایت) است.",
    },
    "mail.attachments.maxInboundBytes": {
      label: "حداکثر اندازهٔ پیوست ایمیل ورودی به بایت",
      description: "حداکثر اندازهٔ مجموع پیوست‌ها در هر ایمیل ورودی. مانند Google Workspace، پیش‌فرض 50 MB ‏(۵۲٬۴۲۸٬۸۰۰ بایت) است.",
    },
    "mail.gateway.enabled": {
      label: "دروازهٔ ایمیل خروجی سازمان",
      description: "ایمیل خروجی سازمان را از دروازهٔ رلهٔ SMTP پیکربندی‌شده می‌فرستد.",
    },
    "mail.gateway.relayDomains": {
      label: "دامنه‌های میزبانی‌شده با تحویل از طریق رلهٔ SMTP",
      description: "ایمیل OWS در صورت تطابق دقیق دامنهٔ گیرنده از رلهٔ خروجی استفاده می‌کند. تحویل سایر دامنه‌های میزبانی‌شده محلی می‌ماند.",
    },
    "mail.gateway.host": {
      label: "میزبان دروازهٔ خروجی",
      description: "نام میزبان دروازهٔ رلهٔ SMTP سازمان، مانند smtp-relay.example.com.",
    },
    "mail.gateway.port": {
      label: "درگاه دروازهٔ خروجی",
      description: "درگاه SMTP دروازهٔ خروجی، 587 برای STARTTLS یا 465 برای TLS.",
    },
    "mail.gateway.security": {
      label: "امنیت دروازهٔ خروجی",
      description: "برای دروازهٔ خروجی SMTP از STARTTLS یا TLS استفاده کنید. حالت بدون رمزگذاری فقط برای آزمایش حلقهٔ محلی است.",
      options: { "starttls": "STARTTLS", "tls": "TLS", "none": "بدون رمزگذاری" },
    },
    "mail.gateway.user": {
      label: "نام کاربری دروازهٔ خروجی",
      description: "نام کاربری اختیاری برای احراز هویت در دروازهٔ خروجی SMTP.",
    },
    "mail.gateway.secret": {
      label: "گذرواژهٔ دروازهٔ خروجی",
      description: "گذرواژهٔ اختیاری دروازهٔ خروجی SMTP که به‌صورت رمزگذاری‌شده روی سرور ذخیره می‌شود.",
    },
    "mail.gateway.from": {
      label: "نشانی فرستندهٔ دروازهٔ خروجی",
      description: "نشانی تأییدشده برای MAIL FROM و From هنگام رلهٔ ایمیل خارجی، مانند no-reply@example.com. برای حفظ نشانی هر صندوق خالی بگذارید.",
    },
    "mail.gateway.fromName": {
      label: "نام فرستندهٔ دروازهٔ خروجی",
      description: "نام اختیاری کنار نشانی فرستندهٔ دروازهٔ خروجی.",
    },
    "mail.google.authorizeEndpoint": {
      label: "نشانی ورود Google",
      description: "نقطهٔ پایانی مجوز OAuth در Google. فقط برای ابر ملی یا رلهٔ اختصاصی تغییر دهید.",
    },
    "mail.google.tokenEndpoint": {
      label: "نشانی توکن Google",
      description: "نقطهٔ پایانی توکن OAuth در Google. فقط برای ابر ملی یا رلهٔ اختصاصی تغییر دهید.",
    },
    "mail.google.revokeEndpoint": {
      label: "نشانی لغو توکن Google",
      description: "نقطهٔ پایانی لغو توکن OAuth در Google. فقط برای ابر ملی یا رلهٔ اختصاصی تغییر دهید.",
    },
    "mail.google.apiEndpoint": {
      label: "نشانی Gmail API",
      description: "نشانی Gmail API. فقط برای ابر ملی یا رلهٔ اختصاصی تغییر دهید.",
    },
    "mail.microsoft.loginEndpoint": {
      label: "نشانی ورود Microsoft",
      description: "نشانی ورود Microsoft Entra بدون بخش مستأجر. فقط برای ابر ملی یا رلهٔ اختصاصی تغییر دهید.",
    },
    "mail.microsoft.graphEndpoint": {
      label: "نشانی Microsoft Graph",
      description: "نشانی Microsoft Graph. فقط برای ابر ملی یا رلهٔ اختصاصی تغییر دهید.",
    },
    "mail.undoSendSeconds": {
      label: "مهلت لغو ارسال",
      description: "زمان انتظار پیش از ارسال ایمیل. تا وقتی عضو مهلت دلخواه خود را تعیین نکرده، این مقدار به‌کار می‌رود.",
      options: { "5": "5 ثانیه", "10": "10 ثانیه", "15": "15 ثانیه", "20": "20 ثانیه", "30": "30 ثانیه" },
    },
  },
} satisfies Record<string, Record<string, SettingTranslation>>;
