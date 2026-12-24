import zhCN from "./settings.zh-CN.ts";

export default {
  "zh-CN": zhCN,
  "zh-TW": {
    "workspace.phoneBinary": {
      label: "電話服務執行檔",
      description: "OWS Phone 原生服務的執行檔路徑（選填）。",
    },
    "workspace.phoneSipBind": {
      label: "SIP 接聽位址",
      description: "供受信任的 SIP 連線使用的本機 UDP 位址和連接埠。",
    },
    "workspace.phoneTlsBind": {
      label: "安全 SIP 接聽位址",
      description: "接收透過 TLS 傳送的 SIP 訊號所用的本機位址和連接埠（選填）。",
    },
    "workspace.phoneTlsCert": {
      label: "SIP 憑證",
      description: "安全 SIP 接聽程式使用的 PEM 憑證鏈路徑。",
    },
    "workspace.phoneTlsKey": {
      label: "SIP 私密金鑰檔案",
      description: "安全 SIP 接聽程式使用的 PEM 私密金鑰本機路徑。",
    },
    "workspace.phoneTlsCa": {
      label: "受信任的 SIP 憑證授權單位",
      description: "受信任的 PEM 憑證組合檔路徑（選填）。指定後將取代預設根憑證。",
    },
    "workspace.phonePublicIp": {
      label: "電話服務公用 IP",
      description: "向通話對端通告的 IP 位址。",
    },
    "workspace.phoneHosts": {
      label: "SIP 目標主機",
      description: "允許的 SIP 主機名稱，可附上連接埠號碼。請以半形逗號分隔。",
    },
    "workspace.phoneSources": {
      label: "SIP 來電網路",
      description: "以 CIDR 標記法指定受信任的信令網路，並以半形逗號分隔。",
    },
    "workspace.phoneMedia": {
      label: "電話媒體網路",
      description: "以 CIDR 標記法指定允許的 RTP 網路，並以半形逗號分隔。",
    },
    "workspace.phonePorts": {
      label: "電話服務 UDP 連接埠",
      description: "媒體傳輸使用的 UDP 連接埠範圍（選填）。請以連字號分隔起始和結束連接埠號碼。",
    },
    "workspace.androidApps": {
      label: "Android 應用程式",
      description: "開啟工作區連結的 Android 應用程式。每項由套件名稱和簽署憑證的 SHA-256 指紋組成，例如 com.example.workspace@AB:CD:…。",
    },
    "workspace.appleApps": {
      label: "iOS 應用程式",
      description: "開啟工作區連結的 iOS 應用程式。每項由團隊 ID 和套件 ID 組成，例如 ABCDE12345.com.example.workspace。",
    },
    "workspace.auth": {
      label: "登入方式",
      description: "個人工作區使用 local，公司身分識別提供者登入使用 oidc，工作區自行管理的帳戶使用 accounts。",
      options: { "local": "個人工作區", "oidc": "公司登入服務（OIDC）", "accounts": "工作區帳戶" },
    },
    "workspace.brand.color": {
      label: "品牌顏色",
      description: "以 #rrggbb 指定組織的介面主色，系統會據此產生較淺和較深的色階。若文字使用此色或以此色為背景時對比不足，系統會拒絕並顯示實測對比度（4.5:1，WCAG 2.2）。未設定時沿用原色。",
    },
    "workspace.brand.font": {
      label: "字型",
      description: "default 保留介面字型，system 使用裝置字型，serif 使用裝置上的襯線字型。絕不從其他網站下載字型。",
      options: { "default": "介面預設值", "system": "裝置字型", "serif": "襯線字型" },
    },
    "workspace.brand.imageHeight": {
      label: "品牌圖片高度上限",
      description: "組織標誌或小型標誌的高度上限（像素）。預設為 132，與 Google Workspace 顯示自訂標誌時相同。",
    },
    "workspace.brand.imageKilobytes": {
      label: "品牌圖片大小上限",
      description: "組織標誌或小型標誌的大小上限（KB）。預設為 10，與 Microsoft 365 的組織標誌限制相同。Google Workspace 未公布此限制。",
    },
    "workspace.brand.imageWidth": {
      label: "品牌圖片寬度上限",
      description: "組織標誌或小型標誌的寬度上限（像素）。預設為 320，與 Google Workspace 顯示自訂標誌時相同。",
    },
    "workspace.brand.sharedLogo": {
      label: "淺色主題標誌",
      description: "瀏覽器分頁、登入頁、頁首及小型標誌的預設圖片。預設組織的共用標誌會公開顯示。",
    },
    "workspace.brand.sharedLogoDark": {
      label: "深色主題標誌",
      description: "深色模式的共用標誌。若只上傳一張，兩種主題都會使用該圖。預設組織的共用標誌會公開顯示。",
    },
    "workspace.brand.logoDark": {
      label: "深色主題頁首標誌",
      description: "深色模式的頁首標誌。未設定時沿用一般標誌。",
    },
    "workspace.brand.markDark": {
      label: "深色主題小型標誌",
      description: "深色模式的小型標誌。未設定時沿用一般小型標誌。",
    },
    "workspace.brand.favicon": {
      label: "瀏覽器分頁圖示",
      description: "瀏覽器分頁上的圖示。預設組織的設定也適用於公開登入頁。",
    },
    "workspace.brand.signInLogo": {
      label: "登入頁面標誌",
      description: "入口頁面的標誌。預設組織的設定也適用於公開登入頁。",
    },
    "workspace.brand.signInLogoDark": {
      label: "深色主題登入頁面標誌",
      description: "深色模式下入口頁面的標誌。預設組織的設定也適用於公開登入頁。",
    },
    "workspace.brand.productName": {
      label: "產品名稱",
      description: "顯示在網頁標題及入口頁面的產品名稱。預設組織的設定也適用於公開登入頁。",
    },
    "workspace.brand.logo": {
      label: "頁首標誌",
      description: "顯示在各頁首帳戶旁的組織標誌。admin.brand.image.set 會寫入工作區儲存的點陣圖參照（靜態 SVG 上傳後轉為 PNG），並套用下列限制。無法透過部署環境變數設定。",
    },
    "workspace.brand.mark": {
      label: "小型標誌",
      description: "標誌放不下時（如手機頁首）顯示的近方形小圖。儲存方式和限制與標誌相同。",
    },
    "workspace.brand.name": {
      label: "品牌名稱",
      description: "顯示在標誌旁的組織名稱，沒有標誌時會取代標誌。最多 200 個字元。未設定時只顯示工作區本身的名稱。",
    },
    "workspace.brand.navigation": {
      label: "導覽連結",
      description: "依序列出組織要加入應用程式啟動器的連結，每項使用標籤、直線及網址（如 Intranet|https://intranet.example）。可使用工作區頁面（#/…）或 https 網址，最多 12 個。",
    },
    "workspace.brand.shape": {
      label: "邊角形狀",
      description: "default 保留介面原有的邊角，soft 讓每個角稍微變圓，square 使用直角。人物相片保持圓形。",
      options: { "default": "介面預設值", "soft": "小圓角", "square": "直角" },
    },
    "workspace.desktopPackages": {
      label: "電腦版應用程式",
      description: "工作區自行發布電腦版應用程式時，存放 desktop.json、其簽章和安裝套件的資料夾。未設定時，會從專案的發布位置取得與此版本對應的應用程式。",
    },
    "workspace.interface.pack": {
      label: "介面套件",
      description: "組織全體成員使用的版面配置及外觀（例如 google 或 slack）。為讓協作者使用一致的版面，群組或個人無法覆寫此設定。",
    },
    "workspace.interface.theme": {
      label: "外觀主題",
      description: "個人的色彩偏好。system 跟隨裝置，light 固定淺色，dark 固定深色。",
      options: { "system": "跟隨系統", "light": "淺色", "dark": "深色" },
    },
    "workspace.interface.palette": {
      label: "調色盤",
      description: "目前介面套件的配色（例如 blue, slate, emerald, plum）。組織管理員可設定預設值，也可鎖定以防成員變更。",
    },
    "workspace.interface.layout": {
      label: "個人介面配置",
      description: "以介面套件 ID 為索引鍵的 JSON，記錄個人配置偏好，例如在導覽列釘選或取消釘選的應用程式。",
    },
    "workspace.bus": {
      label: "訊息匯流排",
      description: "單機預設使用記憶體。叢集請共用 Redis 或相容的 Valkey，位址以 redis:// 或 rediss:// 開頭。多個節點以逗號分隔。位址可能包含密碼。",
    },
    "workspace.chatBatchReads": {
      label: "批次處理即時通訊已讀標記",
      description: "在同一筆 PostgreSQL 交易中批次處理彼此獨立的已讀標記。此功能仍在實驗階段。",
    },
    "workspace.chatWriters": {
      label: "即時通訊寫入程序數",
      description: "以一致性雜湊分配對話寫入的 API 程序數。指定偏好節點時預設為 1，否則使用一般輪詢。",
    },
    "workspace.chatWriterNode": {
      label: "即時通訊寫入偏好節點",
      description: "優先處理對話寫入的叢集節點 ID。無法使用時，閘道會改用其他就緒的 API 程序。",
    },
    "workspace.liveDedicated": {
      label: "專用即時推送程序",
      description: "僅允許專用即時推送程序處理 WebSocket 連線，不回退至 API 程序。",
    },
    "workspace.liveDirect": {
      label: "直接即時傳送",
      description: "將私人事件和雙人訊息傳送至收件者的頻道。請在所有叢集程序升級後再開啟。",
    },
    "workspace.liveRouter": {
      label: "即時訂閱索引",
      description: "受信任的 ows_live.wasm 檔案路徑。留空時由 API 程序直接掃描訂閱。",
    },
    "workspace.configFile": {
      label: "部署檔案",
      description: "以索引鍵列出設定的 JSON 檔案。系統會先讀取此檔案，再以環境變數覆寫對應設定。",
    },
    "workspace.coversUrl": {
      label: "封面服務位址",
      description: "選用服務，根據已儲存的內容繪製檔案封面，並為程式產生圖片檔。",
    },
    "workspace.coversDebounceSeconds": {
      label: "重繪封面前的等待時間（秒）",
      description: "連續編輯暫停幾秒後在背景重繪現有檔案封面。範圍 0 到 300 秒。",
    },
    "workspace.data": {
      label: "資料目錄",
      description: "伺服器存放上傳檔案、轉換後的檔案和 SQLite 資料庫（如有）的位置。",
    },
    "workspace.dataSync.sqliteDirs": {
      label: "SQLite 資料同步目錄",
      description: "允許組織和部門的 SQLite 資料同步連線開啟的目錄清單，可不設定。一律禁止開啟工作區資料目錄。",
    },
    "workspace.database": {
      label: "資料庫",
      description: "用來儲存工作區資料的資料庫。",
      options: { "sqlite": "SQLite", "postgres": "PostgreSQL" },
    },
    "workspace.ocrPort": {
      label: "本機 OCR 連接埠",
      description: "選用的 OCR 服務會在本機回送位址上監聽此連接埠。",
    },
    "workspace.ocrRegion": {
      label: "本機 OCR 處理區域",
      description: "本機服務處理上傳圖片和掃描頁面的區域。",
    },
    "workspace.searchEngine": {
      label: "關鍵字搜尋",
      description: "使用內建 Tantivy 索引、直接搜尋工作區資料庫，或將查詢傳送至專用搜尋節點。",
      options: { "tantivy": "內建 Tantivy 索引", "database": "工作區資料庫", "replicas": "專用搜尋節點" },
    },
    "workspace.databaseFailoverWait": {
      label: "容錯移轉等待時間",
      description: "PostgreSQL 容錯移轉時，呼叫等候主資料庫的秒數。逾時後拒絕呼叫並允許重試。",
    },
    "workspace.databasePool": {
      label: "PostgreSQL 連線數",
      description: "每個處理程序最多維持的 PostgreSQL 連線數。",
    },
    "workspace.databaseReplicaUrl": {
      label: "PostgreSQL 複本位址",
      description: "用於報表及其他可容許些許延遲之查詢的 PostgreSQL 唯讀複本位址。其中包含密碼。",
    },
    "workspace.databaseUrl": {
      label: "PostgreSQL 位址",
      description: "PostgreSQL 資料庫的位址。其中包含密碼。",
    },
    "workspace.feedbackIssueToken": {
      label: "意見回饋議題權杖",
      description: "同步產品意見至 WORKSPACE_FEEDBACK_ISSUE_URL 時附加的選用 Bearer 權杖。絕不寫入記錄或傳回用戶端。",
    },
    "workspace.feedbackIssueUrl": {
      label: "意見回饋議題 Webhook",
      description: "接收已去除敏感資訊之產品意見摘要的選用 HTTP 或 HTTPS Webhook。未設定時仍會在本機儲存所有意見。",
    },
    "workspace.drainSeconds": {
      label: "停止前的等待時間",
      description: "程序收到停止要求後，等待現有請求和工作完成的秒數。逾時後，剩餘工作交由其他背景程序處理。",
    },
    "workspace.embedOrigins": {
      label: "嵌入式入口網站來源",
      description: "允許嵌入此組織檔案選擇器和編輯器的完整 HTTPS 來源。本機開發伺服器可使用回送 HTTP 來源。",
    },
    "workspace.events.storageDays": {
      label: "工作活動保留期限",
      description: "控制工作台歷程範圍及已分派事件的保留期限。縮短後，下次清理會永久刪除逾期事件，延長期限也無法復原。稽核記錄及訂閱重播另有規則。",
      options: { "30": "30 天", "90": "90 天", "180": "180 天", "365": "365 天" },
    },
    "workspace.events.retentionDays": {
      label: "事件回讀天數",
      description: "應用程式或管理員可從游標位置回讀幾天內的組織事件，以補上訂閱遺漏的事件。",
    },
    "workspace.gateway.tlsCertificate": {
      label: "閘道憑證",
      description: "閘道提供 TLS 的憑證 PEM 檔案。未提供憑證及金鑰時，在處理 TLS 的元件後方使用純 HTTP。",
    },
    "workspace.gateway.tlsKey": {
      label: "閘道金鑰",
      description: "閘道私密金鑰的 PEM 檔案。",
    },
    "workspace.journal": {
      label: "撤銷日誌",
      description: "每次撤銷及其稽核記錄會立即另存於主機外的另一個磁碟區目錄、syslog://host:514 或 s3://bucket/prefix。還原時會重新套用比備份新的撤銷記錄。企業部署必填。",
    },
    "workspace.log": {
      label: "記錄格式",
      description: "text 以便於閱讀的文字行記錄。json 每行一個物件，包含時間、層級、訊息、主機、角色和要求 ID，供記錄收集器使用。",
      options: { "json": "JSON", "text": "純文字" },
    },
    "workspace.logLevel": {
      label: "記錄層級",
      description: "記錄保留的最低嚴重性層級，可選 error、warn、info 或 debug。",
      options: { "error": "錯誤", "warn": "警告", "info": "資訊", "debug": "偵錯" },
    },
    "workspace.mailBackupDir": {
      label: "郵件封存目錄",
      description: "選用的郵件封存或備份目錄。線上備份會包含此目錄，並隨工作區資料一併還原。",
    },
    "workspace.mcpAdministration": {
      label: "透過 MCP 管理",
      description: "允許已取得管理權限的應用程式透過 MCP 變更組織設定、成員及應用程式權限。關閉時，不向 MCP 用戶端提供任何管理功能。",
    },
    "workspace.metrics": {
      label: "Prometheus 指標",
      description: "此程序透過獨立監聽器的 /metrics 回應 Prometheus。請填寫 host:port，例如 127.0.0.1:9464。入口不會轉送至此。預設關閉。",
    },
    "workspace.modelProxies": {
      label: "模型 Proxy 設定檔",
      description: "核准的模型 Proxy 名稱與 HTTP、HTTPS 或 SOCKS5 網址的 JSON 對應表。憑證只保留在伺服器上。",
    },
    "workspace.metricsToken": {
      label: "指標權杖",
      description: "Prometheus 讀取指標時提供的 Bearer 權杖。未設定時，任何能連線至監聽器的人都可讀取指標。",
    },
    "workspace.modules": {
      label: "模組",
      description: "此伺服器載入的模組。未設定時全部載入，設為 none 則不載入任何模組。",
    },
    "workspace.nativeMail.clamavAddr": {
      label: "ClamAV 位址",
      description: "供 `open-workspace-mail` 使用的選用 ClamAV 輔助服務 TCP 或通訊端位址。",
    },
    "workspace.nativeMail.endpoint": {
      label: "原生郵件端點",
      description: "工作區連線至 `open-workspace-mail` 的位址（`unix:///...`, `http://...`, `https://...`）。",
    },
    "workspace.nativeMail.engine": {
      label: "郵件引擎",
      description: "自架郵件引擎 `native`（`open-workspace-mail`）。",
      options: { "native": "原生引擎" },
    },
    "workspace.nativeMail.gatewayUrl": {
      label: "原生郵件閘道回呼網址",
      description: "`open-workspace-mail` 回呼 `/internal/mail-gateway/v1/*` 時使用的基礎 URL。",
    },
    "workspace.nativeMail.imapBind": {
      label: "郵件 IMAP 監聽位址",
      description: "`open-workspace-mail` 監聽 IMAP 連線的位址。",
    },
    "workspace.nativeMail.internalSecret": {
      label: "原生郵件內部密鑰",
      description: "API 伺服器與 `open-workspace-mail` 共用的 Bearer 密鑰。",
    },
    "workspace.nativeMail.proxyProtocol": {
      label: "郵件 PROXY 通訊協定",
      description: "`open-workspace-mail` 的外部監聽器是否預期收到 HAProxy PROXY 通訊協定標頭。",
    },
    "workspace.nativeMail.rspamdFailMode": {
      label: "Rspamd 故障處理方式",
      description: "無法連線至選用的 Rspamd 輔助服務時，如何處理郵件。",
      options: { "open": "放行", "closed": "拒收" },
    },
    "workspace.nativeMail.rspamdUrl": {
      label: "Rspamd 位址",
      description: "供 `open-workspace-mail` 使用的選用 Rspamd 輔助服務 URL。",
    },
    "workspace.nativeMail.smtpBind": {
      label: "入站 SMTP 監聽位址",
      description: "`open-workspace-mail` 監聽入站 SMTP 郵件的位址。",
    },
    "workspace.nativeMail.submissionBind": {
      label: "郵件提交監聽位址",
      description: "`open-workspace-mail` 監聽已驗證 SMTP 郵件提交的位址。",
    },
    "workspace.nativeMail.testPeerAddr": {
      label: "郵件測試對端位址",
      description: "僅限回送位址。在測試模式下覆寫對端位址以模擬遠端投遞。",
    },
    "workspace.nativeMail.tlsCert": {
      label: "郵件 TLS 憑證",
      description: "`open-workspace-mail` 監聽器使用的 PEM 格式 TLS 憑證路徑。",
    },
    "workspace.nativeMail.tlsKey": {
      label: "郵件 TLS 私密金鑰",
      description: "`open-workspace-mail` 監聽器使用的 PEM 格式 TLS 私密金鑰路徑。",
    },
    "workspace.oidc.clientId": {
      label: "用戶端 ID",
      description: "工作區在身分識別提供者註冊的 ID。",
    },
    "workspace.oidc.clientSecret": {
      label: "用戶端密鑰",
      description: "工作區在身分識別提供者取得的密鑰。",
    },
    "workspace.oidc.domains": {
      label: "允許的網域",
      description: "僅允許電子郵件地址已驗證且屬於這些網域的使用者登入。",
    },
    "workspace.oidc.issuer": {
      label: "OpenID Connect 身分識別提供者",
      description: "使用者登入時使用的身分識別提供者。",
    },
    "workspace.oidc.name": {
      label: "身分識別提供者名稱",
      description: "登入按鈕上顯示的提供者名稱。",
    },
    "workspace.renderPage": {
      label: "算繪頁面",
      description: "用來繪製檔案封面的已建置頁面。",
    },
    "workspace.requestLifeDays": {
      label: "申請有效天數",
      description: "授權、確認、存取或例外申請等待決策的天數。逾期後轉交下一批決策者或失效。此期限與申請內容的有效期限無關（AGP-032）。",
    },
    "workspace.roles": {
      label: "角色",
      description: "可任意組合 api、collab 和 worker，或單獨執行 gateway、live、search 或 exchange。專用 exchange 節點負責 Office 匯入與匯出。未指定時沿用加入叢集時的角色，或執行前三項。使用 ows start --roles 設定。",
    },
    "workspace.s3.accessKeyId": {
      label: "存取金鑰 ID",
      description: "工作區存取物件儲存服務的金鑰 ID。未指定時使用 AWS 工具找到的預設憑證。",
    },
    "workspace.s3.bucket": {
      label: "儲存貯體",
      description: "用於存放檔案內容的現有儲存貯體。",
    },
    "workspace.s3.endpoint": {
      label: "物件儲存服務位址",
      description: "相容 S3 的儲存服務位址，例如 http://seaweedfs:8333。使用 Amazon S3 時請留空。",
    },
    "workspace.s3.pathStyle": {
      label: "在路徑中指定儲存貯體",
      description: "將儲存貯體名稱放在 URL 路徑中。指定儲存服務位址時預設開啟。",
    },
    "workspace.s3.prefix": {
      label: "物件鍵前置詞",
      description: "在工作區寫入的每個物件鍵前加上此前置詞，讓多個工作區共用儲存貯體。",
    },
    "workspace.s3.region": {
      label: "物件儲存區域",
      description: "儲存貯體所在的區域。",
    },
    "workspace.s3.secretAccessKey": {
      label: "秘密存取金鑰",
      description: "上述存取金鑰組的秘密金鑰。",
    },
    "workspace.secretKey": {
      label: "秘密金鑰",
      description: "用於加密機密資料的金鑰，長度為 32 位元組，以 Base64 編碼。若未設定，伺服器會在資料目錄中保存一把金鑰。",
    },
    "workspace.service.lanHttps": {
      label: "區域網路 HTTPS",
      description: "使用已登錄的私人 IPv4 位址啟動已安裝系統服務的 HTTPS 監聽器。",
    },
    "workspace.servicesOff": {
      label: "停用的服務",
      description: "以模組 ID（例如 chat）指定停用的服務。成員無法再使用相關功能，啟動器會移除應用程式，工作也會停止。管理控制台總覽列出其他服務依賴而無法停用的服務。",
    },
    "workspace.startPage": {
      label: "起始頁",
      description: "登入後開啟的應用程式 ID（drive, chat, mail, calendar, tasks, meet, sites 等）或公司首頁（company）。留空時，若已指定並發布公司首頁且開啟 sites.home.landing，就開啟公司首頁，否則開啟雲端硬碟。",
    },
    "workspace.startPage.personal": {
      label: "允許成員自行選擇起始頁",
      description: "允許成員在「設定 › 一般」中選擇起始頁。關閉後，一律使用組織或群組的起始頁。",
    },
    "workspace.storage": {
      label: "儲存空間",
      description: "檔案內容可存放在本機資料目錄，或由多台主機共用的 S3 相容物件儲存空間。",
      options: { "local": "本機儲存空間", "s3": "S3 物件儲存空間" },
    },
    "workspace.testing": {
      label: "測試",
      description: "加入端對端測試所需的功能。其他情況下請勿設定。",
    },
    "workspace.trustedOrigins": {
      label: "受信任的工作區網址",
      description: "可使用此工作區的其他完整 HTTP 或 HTTPS 來源。連結和回呼仍使用主要網址。",
    },
    "workspace.trustedProxies": {
      label: "受信任的 Proxy",
      description: "檢查加密連線時，信任其 X-Forwarded-Proto 標頭的反向 Proxy IP 位址或 CIDR 範圍（例如 127.0.0.1, 10.0.0.0/8）。留空時不信任任何轉送標頭。",
    },
    "workspace.url": {
      label: "地址",
      description: "使用者開啟工作區的網址。",
    },
    "workspace.webRoot": {
      label: "網頁",
      description: "伺服器提供給瀏覽器的已建置網頁。未設定時只提供 API。",
    },
    "workspace.webhooks.privateAddresses": {
      label: "投遞至私人網路",
      description: "允許外部訂閱和回呼投遞至公司私人網路（10.0.0.0/8, 172.16.0.0/12, 192.168.0.0/16, fc00::/7）。關閉時僅限公用網際網路。一律禁止回送位址及雲端中繼資料服務使用的連結本機位址。",
    },
    "workspace.worker": {
      label: "背景工作程序",
      description: "背景程序負責傳送事件和執行工作。embedded 與 API 一起執行，off 僅執行 API，only 僅執行背景工作。多個程序共用佇列。",
      options: { "embedded": "與 API 同程序執行", "off": "僅執行 API", "only": "僅執行背景工作程序" },
    },
    "workspace.workerInterval": {
      label: "背景工作輪詢間隔",
      description: "未收到通知時，背景程序每隔幾毫秒檢查一次待處理工作。",
    },
  },
  "zh-HK": {
    "workspace.phoneBinary": {
      label: "電話服務執行檔",
      description: "OWS Phone 原生服務的執行檔路徑（選填）。",
    },
    "workspace.phoneSipBind": {
      label: "SIP 監聽地址",
      description: "供受信任的 SIP 連線使用的本機 UDP 地址和連接埠。",
    },
    "workspace.phoneTlsBind": {
      label: "安全 SIP 監聽地址",
      description: "接收透過 TLS 傳送的 SIP 訊號所用的本機地址和連接埠（選填）。",
    },
    "workspace.phoneTlsCert": {
      label: "SIP 憑證",
      description: "安全 SIP 監聽程式使用的 PEM 憑證鏈路徑。",
    },
    "workspace.phoneTlsKey": {
      label: "SIP 私鑰檔案",
      description: "安全 SIP 監聽程式使用的 PEM 私鑰本機路徑。",
    },
    "workspace.phoneTlsCa": {
      label: "受信任的 SIP 憑證頒發機構",
      description: "受信任的 PEM 憑證套件路徑（選填）。指定後會取代預設根憑證。",
    },
    "workspace.phonePublicIp": {
      label: "電話服務公用 IP",
      description: "向通話對端公布的 IP 地址。",
    },
    "workspace.phoneHosts": {
      label: "SIP 目標主機",
      description: "允許的 SIP 主機名稱，可附上連接埠號碼。請以半形逗號分隔。",
    },
    "workspace.phoneSources": {
      label: "SIP 來電網絡",
      description: "以 CIDR 表示法指定受信任的信令網絡，並以半形逗號分隔。",
    },
    "workspace.phoneMedia": {
      label: "電話媒體網絡",
      description: "以 CIDR 表示法指定允許的 RTP 網絡，並以半形逗號分隔。",
    },
    "workspace.phonePorts": {
      label: "電話服務 UDP 連接埠",
      description: "媒體傳輸使用的 UDP 連接埠範圍（選填）。請以連字號分隔起始和結束連接埠號碼。",
    },
    "workspace.androidApps": {
      label: "Android 應用程式",
      description: "開啟工作區連結的 Android 應用程式。每項由套件名稱和簽署憑證的 SHA-256 指紋組成，例如 com.example.workspace@AB:CD:…。",
    },
    "workspace.appleApps": {
      label: "iOS 應用程式",
      description: "開啟工作區連結的 iOS 應用程式。每項由團隊 ID 和套件 ID 組成，例如 ABCDE12345.com.example.workspace。",
    },
    "workspace.auth": {
      label: "登入方式",
      description: "個人工作區使用 local，公司身分識別供應商登入使用 oidc，工作區自行管理的帳戶使用 accounts。",
      options: { "local": "個人工作區", "oidc": "公司登入服務（OIDC）", "accounts": "工作區帳戶" },
    },
    "workspace.brand.color": {
      label: "品牌顏色",
      description: "以 #rrggbb 指定機構的介面主色，系統會據此產生較淺及較深的色階。如文字使用此色或以此色為背景時對比不足，系統會拒絕並顯示實測對比度（4.5:1，WCAG 2.2）。未設定時沿用原色。",
    },
    "workspace.brand.font": {
      label: "字型",
      description: "default 保留介面字體，system 使用裝置字體，serif 使用裝置上的襯線字體。絕不從其他網站下載字體。",
      options: { "default": "介面預設值", "system": "裝置字型", "serif": "襯線字型" },
    },
    "workspace.brand.imageHeight": {
      label: "品牌圖片高度上限",
      description: "機構標誌或小型標誌的高度上限（像素）。預設為 132，與 Google Workspace 顯示自訂標誌時相同。",
    },
    "workspace.brand.imageKilobytes": {
      label: "品牌圖片大小上限",
      description: "機構標誌或小型標誌的大小上限（KB）。預設為 10，與 Microsoft 365 的機構標誌限制相同。Google Workspace 未公佈此限制。",
    },
    "workspace.brand.imageWidth": {
      label: "品牌圖片寬度上限",
      description: "機構標誌或小型標誌的寬度上限（像素）。預設為 320，與 Google Workspace 顯示自訂標誌時相同。",
    },
    "workspace.brand.sharedLogo": {
      label: "淺色模式標誌",
      description: "瀏覽器分頁、登入頁、頁首及小型標誌的預設圖片。預設機構的共用標誌會公開顯示。",
    },
    "workspace.brand.sharedLogoDark": {
      label: "深色模式標誌",
      description: "深色模式的共用標誌。如只上載一張，兩種主題均會使用該圖。預設機構的共用標誌會公開顯示。",
    },
    "workspace.brand.logoDark": {
      label: "深色模式頁首標誌",
      description: "深色模式的頁首標誌。未設定時沿用一般標誌。",
    },
    "workspace.brand.markDark": {
      label: "深色模式小型標誌",
      description: "深色模式的小型標誌。未設定時沿用一般小型標誌。",
    },
    "workspace.brand.favicon": {
      label: "瀏覽器分頁圖示",
      description: "瀏覽器分頁上的圖示。預設機構的設定亦適用於公開登入頁。",
    },
    "workspace.brand.signInLogo": {
      label: "登入頁面標誌",
      description: "入口頁面的標誌。預設機構的設定亦適用於公開登入頁。",
    },
    "workspace.brand.signInLogoDark": {
      label: "深色模式登入頁面標誌",
      description: "深色模式下入口頁面的標誌。預設機構的設定亦適用於公開登入頁。",
    },
    "workspace.brand.productName": {
      label: "產品名稱",
      description: "顯示在網頁標題及入口頁面的產品名稱。預設機構的設定亦適用於公開登入頁。",
    },
    "workspace.brand.logo": {
      label: "頁首標誌",
      description: "顯示在各頁首帳戶旁的機構標誌。admin.brand.image.set 會寫入工作區儲存的點陣圖參照（靜態 SVG 上載後轉為 PNG），並套用以下限制。無法透過部署環境變數設定。",
    },
    "workspace.brand.mark": {
      label: "小型標誌",
      description: "標誌放不下時（如手機頁首）顯示的近方形小圖。儲存方式及限制與標誌相同。",
    },
    "workspace.brand.name": {
      label: "品牌名稱",
      description: "顯示於標誌旁的機構名稱，沒有標誌時會取代標誌。最多 200 個字元。未設定時只顯示工作區本身的名稱。",
    },
    "workspace.brand.navigation": {
      label: "導覽連結",
      description: "依序列出機構要加入應用程式啟動器的連結，每項使用標籤、直線及網址（如 Intranet|https://intranet.example）。可使用工作區頁面（#/…）或 https 網址，最多 12 個。",
    },
    "workspace.brand.shape": {
      label: "邊角形狀",
      description: "default 保留介面原有的邊角，soft 讓每個角稍微變圓，square 使用直角。人物相片保持圓形。",
      options: { "default": "介面預設值", "soft": "小圓角", "square": "直角" },
    },
    "workspace.desktopPackages": {
      label: "桌面應用程式",
      description: "工作區自行分發桌面應用程式時，存放 desktop.json、其簽署和安裝套件的資料夾。未設定時，會從項目的發佈位置取得與此版本對應的應用程式。",
    },
    "workspace.interface.pack": {
      label: "介面套件",
      description: "機構所有成員使用的版面配置及外觀（例如 google 或 slack）。為讓協作者使用一致的版面，群組或個人無法覆寫此設定。",
    },
    "workspace.interface.theme": {
      label: "外觀主題",
      description: "個人的色彩偏好。system 跟隨裝置，light 固定淺色，dark 固定深色。",
      options: { "system": "跟隨系統", "light": "淺色", "dark": "深色" },
    },
    "workspace.interface.palette": {
      label: "色彩組合",
      description: "目前介面套件的配色（例如 blue, slate, emerald, plum）。機構管理員可設定預設值，也可鎖定以防成員更改。",
    },
    "workspace.interface.layout": {
      label: "個人介面佈局",
      description: "以介面套件 ID 為鍵的 JSON，記錄個人佈局偏好，例如在導覽列固定或取消固定的應用程式。",
    },
    "workspace.bus": {
      label: "訊息總線",
      description: "單機預設使用記憶體。叢集請共用 Redis 或兼容的 Valkey，地址以 redis:// 或 rediss:// 開頭。多個節點以逗號分隔。地址可能包含密碼。",
    },
    "workspace.chatBatchReads": {
      label: "批次處理即時通訊已讀標記",
      description: "在同一個 PostgreSQL 交易中批次處理互相獨立的已讀標記。此功能仍在試驗階段。",
    },
    "workspace.chatWriters": {
      label: "即時通訊寫入程序數",
      description: "以一致性雜湊分配對話寫入的 API 程序數。指定首選節點時預設為 1，否則採用一般輪詢。",
    },
    "workspace.chatWriterNode": {
      label: "即時通訊寫入首選節點",
      description: "優先處理對話寫入的叢集節點 ID。無法使用時，閘道會改用其他已就緒的 API 程序。",
    },
    "workspace.liveDedicated": {
      label: "專用即時推送程序",
      description: "只允許專用即時推送程序處理 WebSocket 連接，不會改用 API 程序。",
    },
    "workspace.liveDirect": {
      label: "直接即時傳送",
      description: "將私人事件和雙人訊息傳送至收件者的頻道。請在所有叢集程序升級後才開啟。",
    },
    "workspace.liveRouter": {
      label: "即時訂閱索引",
      description: "可信的 ows_live.wasm 檔案路徑。留空時由 API 程序直接掃描訂閱。",
    },
    "workspace.configFile": {
      label: "部署檔案",
      description: "按鍵名列出設定的 JSON 檔案。系統會先讀取此檔案，再以環境變數覆寫相應設定。",
    },
    "workspace.coversUrl": {
      label: "封面服務地址",
      description: "可選服務，根據已儲存的內容繪製檔案封面，並為程式產生圖片檔案。",
    },
    "workspace.coversDebounceSeconds": {
      label: "重繪封面前的等候時間（秒）",
      description: "連續編輯暫停多少秒後在背景重繪現有檔案封面。範圍 0 至 300 秒。",
    },
    "workspace.data": {
      label: "資料目錄",
      description: "伺服器存放上載檔案、轉換後的檔案和 SQLite 資料庫（如有）的位置。",
    },
    "workspace.dataSync.sqliteDirs": {
      label: "SQLite 資料同步目錄",
      description: "允許機構和部門的 SQLite 資料同步連接開啟的目錄清單，可不設定。一律禁止開啟工作區資料目錄。",
    },
    "workspace.database": {
      label: "資料庫",
      description: "用來儲存工作區資料的資料庫。",
      options: { "sqlite": "SQLite", "postgres": "PostgreSQL" },
    },
    "workspace.ocrPort": {
      label: "本機 OCR 連接埠",
      description: "可選的 OCR 服務會在本機回送地址上監聽此連接埠。",
    },
    "workspace.ocrRegion": {
      label: "本機 OCR 處理區域",
      description: "本機服務處理上載圖片及掃描頁面的區域。",
    },
    "workspace.searchEngine": {
      label: "關鍵字搜尋",
      description: "使用內置 Tantivy 索引、直接搜尋工作區資料庫，或將查詢傳送至專用搜尋節點。",
      options: { "tantivy": "內置 Tantivy 索引", "database": "工作區資料庫", "replicas": "專用搜尋節點" },
    },
    "workspace.databaseFailoverWait": {
      label: "故障轉移等候時間",
      description: "PostgreSQL 故障轉移期間，呼叫等候主資料庫的秒數。逾時後拒絕呼叫並允許重試。",
    },
    "workspace.databasePool": {
      label: "PostgreSQL 連接數",
      description: "每個處理程序最多維持的 PostgreSQL 連接數。",
    },
    "workspace.databaseReplicaUrl": {
      label: "PostgreSQL 複本地址",
      description: "用於報表及其他可接受輕微延遲的查詢的 PostgreSQL 唯讀複本地址。其中包含密碼。",
    },
    "workspace.databaseUrl": {
      label: "PostgreSQL 地址",
      description: "PostgreSQL 資料庫的地址。其中包含密碼。",
    },
    "workspace.feedbackIssueToken": {
      label: "意見反映議題權杖",
      description: "同步產品意見至 WORKSPACE_FEEDBACK_ISSUE_URL 時附加的可選 Bearer 權杖。絕不寫入日誌或傳回用戶端。",
    },
    "workspace.feedbackIssueUrl": {
      label: "意見反映議題 Webhook",
      description: "接收已移除敏感資料的產品意見摘要的可選 HTTP 或 HTTPS Webhook。未設定時仍會在本機儲存所有意見。",
    },
    "workspace.drainSeconds": {
      label: "停止前的等候時間",
      description: "程序收到停止要求後，等候現有請求和工作完成的秒數。逾時後，剩餘工作交由其他背景程序處理。",
    },
    "workspace.embedOrigins": {
      label: "嵌入式入口網站來源",
      description: "允許嵌入此機構檔案選擇器及編輯器的完整 HTTPS 來源。本機開發伺服器可使用回送 HTTP 來源。",
    },
    "workspace.events.storageDays": {
      label: "工作活動保留期限",
      description: "控制工作台歷史範圍及已發送事件的保留期限。縮短後，下次清理會永久刪除逾期事件，延長期限亦無法復原。審計記錄及訂閱重播另有規則。",
      options: { "30": "30 天", "90": "90 天", "180": "180 天", "365": "365 天" },
    },
    "workspace.events.retentionDays": {
      label: "事件回讀日數",
      description: "應用程式或管理員可從游標位置回讀多少日內的機構事件，以補回訂閱遺漏的事件。",
    },
    "workspace.gateway.tlsCertificate": {
      label: "閘道證書",
      description: "閘道提供 TLS 的證書 PEM 檔案。未提供證書及密鑰時，在處理 TLS 的組件後方使用純 HTTP。",
    },
    "workspace.gateway.tlsKey": {
      label: "閘道密鑰",
      description: "閘道私鑰的 PEM 檔案。",
    },
    "workspace.journal": {
      label: "撤銷日誌",
      description: "每次撤銷及其審計記錄會即時另存於主機以外的另一個磁碟區目錄、syslog://host:514 或 s3://bucket/prefix。還原時會重新套用比備份新的撤銷記錄。企業部署必填。",
    },
    "workspace.log": {
      label: "日誌格式",
      description: "text 以方便閱讀的文字行記錄。json 每行一個物件，包含時間、級別、訊息、主機、角色及請求 ID，供日誌收集器使用。",
      options: { "json": "JSON", "text": "純文字" },
    },
    "workspace.logLevel": {
      label: "日誌級別",
      description: "日誌保留的最低嚴重性級別，可選 error、warn、info 或 debug。",
      options: { "error": "錯誤", "warn": "警告", "info": "資訊", "debug": "除錯" },
    },
    "workspace.mailBackupDir": {
      label: "電郵封存目錄",
      description: "可選的電郵封存或備份目錄。網上備份會包括此目錄，並隨工作區資料一併還原。",
    },
    "workspace.mcpAdministration": {
      label: "透過 MCP 管理",
      description: "允許已獲管理權限的應用程式透過 MCP 更改機構設定、成員及應用程式權限。關閉時，不向 MCP 用戶端提供任何管理功能。",
    },
    "workspace.metrics": {
      label: "Prometheus 指標",
      description: "此程序透過獨立監聽器的 /metrics 回應 Prometheus。請填寫 host:port，例如 127.0.0.1:9464。入口不會轉送到此處。預設關閉。",
    },
    "workspace.modelProxies": {
      label: "模型代理設定檔",
      description: "已批准的模型代理名稱與 HTTP、HTTPS 或 SOCKS5 網址的 JSON 對照表。憑證只保留在伺服器上。",
    },
    "workspace.metricsToken": {
      label: "指標權杖",
      description: "Prometheus 讀取指標時提供的 Bearer 權杖。未設定時，任何可連接監聽器的人都可讀取指標。",
    },
    "workspace.modules": {
      label: "模組",
      description: "此伺服器載入的模組。未設定時全部載入，設為 none 則不載入任何模組。",
    },
    "workspace.nativeMail.clamavAddr": {
      label: "ClamAV 地址",
      description: "供 `open-workspace-mail` 使用的可選 ClamAV 輔助服務 TCP 或通訊端地址。",
    },
    "workspace.nativeMail.endpoint": {
      label: "原生電郵端點",
      description: "工作區連接 `open-workspace-mail` 的地址（`unix:///...`, `http://...`, `https://...`）。",
    },
    "workspace.nativeMail.engine": {
      label: "電郵引擎",
      description: "自託管電郵引擎 `native`（`open-workspace-mail`）。",
      options: { "native": "原生引擎" },
    },
    "workspace.nativeMail.gatewayUrl": {
      label: "原生電郵閘道回調網址",
      description: "`open-workspace-mail` 回調 `/internal/mail-gateway/v1/*` 時使用的基本 URL。",
    },
    "workspace.nativeMail.imapBind": {
      label: "電郵 IMAP 監聽地址",
      description: "`open-workspace-mail` 監聽 IMAP 連接的地址。",
    },
    "workspace.nativeMail.internalSecret": {
      label: "原生電郵內部密鑰",
      description: "API 伺服器與 `open-workspace-mail` 共用的 Bearer 密鑰。",
    },
    "workspace.nativeMail.proxyProtocol": {
      label: "電郵 PROXY 通訊協定",
      description: "`open-workspace-mail` 的外部監聽器是否預期收到 HAProxy PROXY 通訊協定標頭。",
    },
    "workspace.nativeMail.rspamdFailMode": {
      label: "Rspamd 故障處理方式",
      description: "無法連接可選的 Rspamd 輔助服務時，如何處理電郵。",
      options: { "open": "放行", "closed": "拒收" },
    },
    "workspace.nativeMail.rspamdUrl": {
      label: "Rspamd 地址",
      description: "供 `open-workspace-mail` 使用的可選 Rspamd 輔助服務 URL。",
    },
    "workspace.nativeMail.smtpBind": {
      label: "入站 SMTP 監聽地址",
      description: "`open-workspace-mail` 監聽入站 SMTP 電郵的地址。",
    },
    "workspace.nativeMail.submissionBind": {
      label: "電郵提交監聽地址",
      description: "`open-workspace-mail` 監聽已驗證 SMTP 電郵提交的地址。",
    },
    "workspace.nativeMail.testPeerAddr": {
      label: "電郵測試對端地址",
      description: "只限回送地址。在測試模式下覆寫對端地址以模擬遠端投遞。",
    },
    "workspace.nativeMail.tlsCert": {
      label: "電郵 TLS 證書",
      description: "`open-workspace-mail` 監聽器使用的 PEM 格式 TLS 證書路徑。",
    },
    "workspace.nativeMail.tlsKey": {
      label: "電郵 TLS 私鑰",
      description: "`open-workspace-mail` 監聽器使用的 PEM 格式 TLS 私鑰路徑。",
    },
    "workspace.oidc.clientId": {
      label: "用戶端 ID",
      description: "工作區在身分識別供應商註冊的 ID。",
    },
    "workspace.oidc.clientSecret": {
      label: "用戶端密鑰",
      description: "工作區在身分識別供應商取得的密鑰。",
    },
    "workspace.oidc.domains": {
      label: "允許的網域",
      description: "只允許電郵地址已驗證且屬於這些網域的用戶登入。",
    },
    "workspace.oidc.issuer": {
      label: "OpenID Connect 身分識別供應商",
      description: "用戶登入時使用的身分識別供應商。",
    },
    "workspace.oidc.name": {
      label: "身分識別供應商名稱",
      description: "登入按鈕上顯示的供應商名稱。",
    },
    "workspace.renderPage": {
      label: "繪製頁面",
      description: "用於繪製檔案封面的已建置頁面。",
    },
    "workspace.requestLifeDays": {
      label: "申請有效日數",
      description: "授權、確認、存取或例外申請等候決定的日數。逾期後轉交下一批決策者或失效。此期限與申請內容的有效期無關（AGP-032）。",
    },
    "workspace.roles": {
      label: "角色",
      description: "可任意組合 api、collab 和 worker，或單獨執行 gateway、live、search 或 exchange。專用 exchange 節點負責 Office 匯入及匯出。未指定時沿用加入叢集時的角色，或執行首三項。使用 ows start --roles 設定。",
    },
    "workspace.s3.accessKeyId": {
      label: "存取密鑰 ID",
      description: "工作區存取物件儲存服務的密鑰 ID。未指定時使用 AWS 工具找到的預設憑證。",
    },
    "workspace.s3.bucket": {
      label: "儲存桶",
      description: "用於儲存檔案內容的現有儲存桶。",
    },
    "workspace.s3.endpoint": {
      label: "物件儲存服務地址",
      description: "兼容 S3 的儲存服務地址，例如 http://seaweedfs:8333。使用 Amazon S3 時請留空。",
    },
    "workspace.s3.pathStyle": {
      label: "在路徑中指定儲存桶",
      description: "將儲存桶名稱放在 URL 路徑中。指定儲存服務地址時預設開啟。",
    },
    "workspace.s3.prefix": {
      label: "物件鍵前綴",
      description: "在工作區寫入的每個物件鍵前加上此前綴，讓多個工作區共用儲存桶。",
    },
    "workspace.s3.region": {
      label: "物件儲存區域",
      description: "儲存桶所在的區域。",
    },
    "workspace.s3.secretAccessKey": {
      label: "秘密存取密鑰",
      description: "上述存取密鑰對的秘密密鑰。",
    },
    "workspace.secretKey": {
      label: "秘密密鑰",
      description: "用於加密機密資料的密鑰，長度為 32 位元組，以 Base64 編碼。如未設定，伺服器會在資料目錄中保存一把密鑰。",
    },
    "workspace.service.lanHttps": {
      label: "區域網絡 HTTPS",
      description: "使用已登記的私人 IPv4 地址啟動已安裝系統服務的 HTTPS 接聽器。",
    },
    "workspace.servicesOff": {
      label: "已停用的服務",
      description: "以模組 ID（例如 chat）指定停用的服務。成員無法再使用相關功能，啟動器會移除應用程式，工作亦會停止。管理控制台概覽列出其他服務依賴而無法停用的服務。",
    },
    "workspace.startPage": {
      label: "首頁",
      description: "登入後開啟的應用程式 ID（drive, chat, mail, calendar, tasks, meet, sites 等）或公司首頁（company）。留空時，如已指定並發佈公司首頁且開啟 sites.home.landing，便會開啟公司首頁，否則開啟雲端硬碟。",
    },
    "workspace.startPage.personal": {
      label: "允許成員自行選擇首頁",
      description: "允許成員在「設定 › 一般」中選擇起始頁。關閉後，一律使用機構或群組的起始頁。",
    },
    "workspace.storage": {
      label: "儲存空間",
      description: "檔案內容可儲存在本機資料目錄，或由多部主機共用的 S3 兼容物件儲存空間。",
      options: { "local": "本機儲存空間", "s3": "S3 物件儲存空間" },
    },
    "workspace.testing": {
      label: "測試",
      description: "加入端對端測試所需的功能。其他情況下切勿設定。",
    },
    "workspace.trustedOrigins": {
      label: "受信任的工作區網址",
      description: "可使用此工作區的其他完整 HTTP 或 HTTPS 來源。連結及回調仍使用主要網址。",
    },
    "workspace.trustedProxies": {
      label: "受信任的代理",
      description: "檢查加密連接時，信任其 X-Forwarded-Proto 標頭的反向代理 IP 地址或 CIDR 範圍（例如 127.0.0.1, 10.0.0.0/8）。留空時不信任任何轉送標頭。",
    },
    "workspace.url": {
      label: "地址",
      description: "用戶開啟工作區的網址。",
    },
    "workspace.webRoot": {
      label: "網頁",
      description: "伺服器提供給瀏覽器的已建置網頁。未設定時只提供 API。",
    },
    "workspace.webhooks.privateAddresses": {
      label: "傳送至私人網絡",
      description: "允許外部訂閱及回調傳送至公司私人網絡（10.0.0.0/8, 172.16.0.0/12, 192.168.0.0/16, fc00::/7）。關閉時只限公開互聯網。一律禁止回送地址及雲端元資料服務使用的鏈路本地地址。",
    },
    "workspace.worker": {
      label: "背景工作程序",
      description: "背景程序負責傳送事件及執行工作。embedded 與 API 一起執行，off 只執行 API，only 只執行背景工作。多個程序共用佇列。",
      options: { "embedded": "與 API 同程序執行", "off": "只執行 API", "only": "只執行背景工作程序" },
    },
    "workspace.workerInterval": {
      label: "背景工作輪詢間隔",
      description: "未收到通知時，背景程序每隔多少毫秒檢查一次待處理工作。",
    },
  },
  "ja-JP": {
    "workspace.phoneBinary": {
      label: "電話サービスの実行ファイル",
      description: "ネイティブサービス OWS Phone の実行ファイルのパス（省略可）。",
    },
    "workspace.phoneSipBind": {
      label: "SIP 待ち受けアドレス",
      description: "信頼済みの SIP 接続に使用するローカル UDP アドレスとポートです。",
    },
    "workspace.phoneTlsBind": {
      label: "セキュア SIP 待ち受けアドレス",
      description: "TLS 経由の SIP 着信に使用するローカルアドレスとポート（省略可）。",
    },
    "workspace.phoneTlsCert": {
      label: "SIP 証明書",
      description: "セキュア SIP の待ち受けに使用する PEM 形式の証明書チェーンのパスです。",
    },
    "workspace.phoneTlsKey": {
      label: "SIP 秘密鍵ファイル",
      description: "セキュア SIP の待ち受けに使用する PEM 形式の秘密鍵のローカルパスです。",
    },
    "workspace.phoneTlsCa": {
      label: "信頼できる SIP 認証局",
      description: "既定のルート証明書の代わりに使用する、信頼済み証明書をまとめた PEM ファイルのパス（省略可）。",
    },
    "workspace.phonePublicIp": {
      label: "電話サービスのパブリック IP",
      description: "通話相手のシステムに通知する IP アドレスです。",
    },
    "workspace.phoneHosts": {
      label: "SIP 接続先",
      description: "許可する SIP ホスト名を半角カンマで区切って指定します。ポート番号は省略できます。",
    },
    "workspace.phoneSources": {
      label: "SIP 着信元ネットワーク",
      description: "信頼するシグナリングネットワークを CIDR 表記で指定し、半角カンマで区切ります。",
    },
    "workspace.phoneMedia": {
      label: "通話メディアネットワーク",
      description: "許可する RTP ネットワークを CIDR 表記で指定し、半角カンマで区切ります。",
    },
    "workspace.phonePorts": {
      label: "電話サービスの UDP ポート",
      description: "メディア用 UDP ポート範囲の開始番号と終了番号をハイフンで区切って指定します（省略可）。",
    },
    "workspace.androidApps": {
      label: "Android アプリ",
      description: "ワークスペースのリンクを開く Android アプリです。パッケージ名と署名証明書の SHA-256 フィンガープリントを com.example.workspace@AB:CD:… のように指定します。",
    },
    "workspace.appleApps": {
      label: "iOS アプリ",
      description: "ワークスペースのリンクを開く iOS アプリです。チーム ID とバンドル ID を ABCDE12345.com.example.workspace のように指定します。",
    },
    "workspace.auth": {
      label: "ログイン方法",
      description: "個人用ワークスペースは local、会社の認証プロバイダーでログインする場合は oidc、ワークスペースが管理するアカウントは accounts を使います。",
      options: { "local": "個人用ワークスペース", "oidc": "会社のログインサービス（OIDC）", "accounts": "ワークスペースのアカウント" },
    },
    "workspace.brand.color": {
      label: "ブランドカラー",
      description: "組織のメインカラーを #rrggbb で指定します。明暗の階調は自動生成されます。文字色または背景色として読みづらい場合は拒否し、実測コントラストを表示します（4.5:1、WCAG 2.2）。空欄では元の色を使います。",
    },
    "workspace.brand.font": {
      label: "フォント",
      description: "default は元のフォント、system は端末のフォント、serif は端末のセリフ体を使用します。他サイトからフォントを取得することはありません。",
      options: { "default": "画面の既定値", "system": "端末のフォント", "serif": "明朝体（セリフ）" },
    },
    "workspace.brand.imageHeight": {
      label: "ブランド画像の最大高さ",
      description: "組織のロゴやマークの最大高さ（ピクセル）です。既定は Google Workspace のカスタムロゴの表示と同じ 132 です。",
    },
    "workspace.brand.imageKilobytes": {
      label: "ブランド画像の最大サイズ",
      description: "組織のロゴやマークの上限（KB）です。既定は Microsoft 365 の組織ロゴと同じ 10 です。Google Workspace では上限が公開されていません。",
    },
    "workspace.brand.imageWidth": {
      label: "ブランド画像の最大幅",
      description: "組織のロゴやマークの最大幅（ピクセル）です。既定は Google Workspace のカスタムロゴの表示と同じ 320 です。",
    },
    "workspace.brand.sharedLogo": {
      label: "ライトテーマのロゴ",
      description: "ブラウザのタブ、ログインページ、ヘッダー、小型マークの既定画像です。既定の組織の共通ロゴは一般公開されます。",
    },
    "workspace.brand.sharedLogoDark": {
      label: "ダークテーマのロゴ",
      description: "ダークモードの共通ロゴです。画像が 1 つだけなら両方のテーマで使います。既定の組織の共通ロゴは一般公開されます。",
    },
    "workspace.brand.logoDark": {
      label: "ダークテーマのヘッダーのロゴ",
      description: "ダークテーマのヘッダーロゴです。未設定時は通常のロゴを使用します。",
    },
    "workspace.brand.markDark": {
      label: "ダークテーマの小型ロゴ",
      description: "ダークテーマの小型マークです。未設定時は通常のマークを使用します。",
    },
    "workspace.brand.favicon": {
      label: "ブラウザタブのアイコン",
      description: "ブラウザのタブのアイコンです。既定の組織の設定は公開ログインページにも適用されます。",
    },
    "workspace.brand.signInLogo": {
      label: "ログイン画面のロゴ",
      description: "入口ページのロゴです。既定の組織の設定は公開ログインページにも適用されます。",
    },
    "workspace.brand.signInLogoDark": {
      label: "ダークテーマのログイン画面のロゴ",
      description: "ダークテーマの入口ページのロゴです。既定の組織の設定は公開ログインページにも適用されます。",
    },
    "workspace.brand.productName": {
      label: "製品名",
      description: "ページタイトルと入口ページに表示する製品名です。既定の組織の設定は公開ログインページにも適用されます。",
    },
    "workspace.brand.logo": {
      label: "ヘッダーのロゴ",
      description: "各ヘッダーのアカウント横に表示する組織のロゴです。admin.brand.image.set が保存済みのラスター画像への参照を書き込みます。静的 SVG は PNG に変換され、以下の制限が適用されます。環境変数では設定できません。",
    },
    "workspace.brand.mark": {
      label: "小型ロゴ",
      description: "スマートフォンのヘッダーなどロゴが収まらない場所に表示する、ほぼ正方形の小さな画像です。保存方法と制限はロゴと同じです。",
    },
    "workspace.brand.name": {
      label: "ブランド名",
      description: "ロゴの横、ロゴがない場合はその位置に表示する組織名です。最大 200 文字。未設定の場合はワークスペースの名前のみ表示します。",
    },
    "workspace.brand.navigation": {
      label: "ナビゲーションリンク",
      description: "アプリランチャーに追加するリンクを表示順に、ラベル、縦棒、アドレスの形式（Intranet|https://intranet.example）で指定します。ワークスペースのページ（#/…）または https アドレスを最大 12 件追加できます。",
    },
    "workspace.brand.shape": {
      label: "角の形",
      description: "default は元の角の形、soft はすべての角を少し丸く、square は直角にします。人物写真は円形のままです。",
      options: { "default": "画面の既定値", "soft": "少し丸める", "square": "直角" },
    },
    "workspace.desktopPackages": {
      label: "デスクトップ アプリ",
      description: "ワークスペースがデスクトップ アプリを自ら配布する場合に、desktop.json とその署名、インストール パッケージを置くフォルダです。未指定の場合は、このリリースに対応するアプリをプロジェクトの公開元から入手します。",
    },
    "workspace.interface.pack": {
      label: "インターフェースパック",
      description: "組織全体で使うレイアウトと外観（例 google、slack）です。共同作業者が同じレイアウトを使えるよう、グループや個人では変更できません。",
    },
    "workspace.interface.theme": {
      label: "外観テーマ",
      description: "個人の配色設定です。system は端末に合わせ、light はライト、dark はダークに固定します。",
      options: { "system": "システムに合わせる", "light": "ライト", "dark": "ダーク" },
    },
    "workspace.interface.palette": {
      label: "カラーパレット",
      description: "使用中のインターフェースパックの配色（例 blue, slate, emerald, plum）です。組織の管理者が既定値を設定し、変更を禁止できます。",
    },
    "workspace.interface.layout": {
      label: "個人の画面レイアウト",
      description: "ナビゲーションバーでのアプリの固定や解除など、個人のレイアウト設定をインターフェースパック ID ごとに保存する JSON です。",
    },
    "workspace.bus": {
      label: "メッセージバス",
      description: "単一マシンでは既定でメモリを使います。クラスターでは redis:// または rediss:// で始まる共有 Redis または互換 Valkey のアドレスを指定します。ノードはカンマで区切ります。アドレスにはパスワードが含まれる場合があります。",
    },
    "workspace.chatBatchReads": {
      label: "チャットの既読を一括処理",
      description: "独立した既読記録を 1 つの PostgreSQL トランザクションでまとめて処理する試験機能です。",
    },
    "workspace.chatWriters": {
      label: "チャット書き込みプロセス数",
      description: "コンシステントハッシュで会話の書き込みを分担する API プロセス数です。優先ノードがあれば既定は 1、なければ通常のラウンドロビンです。",
    },
    "workspace.chatWriterNode": {
      label: "チャット書き込みの優先ノード",
      description: "会話の書き込みを優先するクラスターノードの ID です。利用できない場合は他の準備済み API プロセスに切り替わります。",
    },
    "workspace.liveDedicated": {
      label: "専用リアルタイムプロセス",
      description: "WebSocket 接続には専用のリアルタイムプロセスのみを使います。API プロセスには切り替えません。",
    },
    "workspace.liveDirect": {
      label: "リアルタイム直接配信",
      description: "プライベートイベントと 1 対 1 のメッセージを受信者のチャンネルに送ります。クラスター内の全プロセスのアップグレード後にのみ有効にしてください。",
    },
    "workspace.liveRouter": {
      label: "リアルタイム購読インデックス",
      description: "信頼できる ows_live.wasm のパスです。空欄の場合は API プロセスで購読を直接スキャンします。",
    },
    "workspace.configFile": {
      label: "デプロイファイル",
      description: "キーごとに設定を記述する JSON ファイルです。先に読み込まれ、環境変数で上書きされます。",
    },
    "workspace.coversUrl": {
      label: "表紙生成サービスのアドレス",
      description: "保存した内容からファイルの表紙を作成し、プログラム向けに画像ファイルを生成するオプションのサービスです。",
    },
    "workspace.coversDebounceSeconds": {
      label: "表紙を再描画するまでの待機時間（秒）",
      description: "連続した編集が止まってから既存の表紙をバックグラウンドで再描画するまでの秒数（0～300）です。",
    },
    "workspace.data": {
      label: "データディレクトリ",
      description: "サーバーがアップロードファイル、変換後のファイル、SQLite 利用時のデータベースを保存する場所です。",
    },
    "workspace.dataSync.sqliteDirs": {
      label: "SQLite データ同期ディレクトリ",
      description: "組織と部門の SQLite データ同期接続に許可するディレクトリの一覧です（任意）。ワークスペースのデータディレクトリは常に拒否されます。",
    },
    "workspace.database": {
      label: "データベース",
      description: "ワークスペースのデータを保存するデータベースです。",
      options: { "sqlite": "SQLite", "postgres": "PostgreSQL" },
    },
    "workspace.ocrPort": {
      label: "ローカル OCR ポート",
      description: "オプションの OCR サービスがこのマシンのループバックアドレスで待ち受けるポートです。",
    },
    "workspace.ocrRegion": {
      label: "ローカル OCR の処理リージョン",
      description: "ローカルサービスがアップロード画像やスキャンしたページを処理するリージョンです。",
    },
    "workspace.searchEngine": {
      label: "キーワード検索",
      description: "組み込みの Tantivy を使うか、データベースを直接検索するか、専用の検索ノードにクエリを送信します。",
      options: { "tantivy": "組み込みの Tantivy インデックス", "database": "ワークスペースのデータベース", "replicas": "専用検索ノード" },
    },
    "workspace.databaseFailoverWait": {
      label: "フェイルオーバーの待機時間",
      description: "フェイルオーバー中に PostgreSQL のプライマリを待つ秒数です。時間を超えた呼び出しは再試行可能なエラーになります。",
    },
    "workspace.databasePool": {
      label: "PostgreSQL 接続数",
      description: "各プロセスが維持する PostgreSQL 接続の最大数です。",
    },
    "workspace.databaseReplicaUrl": {
      label: "PostgreSQL レプリカのアドレス",
      description: "レポートなど多少の遅延を許容できる読み取り用の PostgreSQL レプリカのアドレスです。パスワードが含まれます。",
    },
    "workspace.databaseUrl": {
      label: "PostgreSQL のアドレス",
      description: "PostgreSQL データベースのアドレスです。パスワードが含まれます。",
    },
    "workspace.feedbackIssueToken": {
      label: "フィードバック課題のトークン",
      description: "製品フィードバックの転送時に WORKSPACE_FEEDBACK_ISSUE_URL に送信する任意の Bearer トークンです。ログに残さず、クライアントにも返しません。",
    },
    "workspace.feedbackIssueUrl": {
      label: "フィードバック課題の Webhook",
      description: "機密情報を除いた製品フィードバックの概要を受け取る任意の HTTP または HTTPS Webhook です。未設定でもすべての投稿をローカルに保存します。",
    },
    "workspace.drainSeconds": {
      label: "停止時の猶予時間",
      description: "停止要求後に処理中のリクエストとタスクの完了を待つ秒数です。残ったタスクは他のワーカーに戻します。",
    },
    "workspace.embedOrigins": {
      label: "埋め込みポータルのオリジン",
      description: "組織のファイル選択画面とエディターを埋め込める HTTPS オリジンを完全一致で指定します。ローカル開発では HTTP のループバックを使用できます。",
    },
    "workspace.events.storageDays": {
      label: "作業履歴の保存期間",
      description: "ワークベンチの履歴と配信済みイベントの保存期間です。短縮すると次回の整理時に期限切れのイベントが完全に削除され、延長しても復元できません。監査記録と購読の再生には別のルールが適用されます。",
      options: { "30": "30 日", "90": "90 日", "180": "180 日", "365": "365 日" },
    },
    "workspace.events.retentionDays": {
      label: "イベントを再取得できる日数",
      description: "購読で取り逃した組織のイベントを、アプリや管理者がカーソルからさかのぼって取得できる日数です。",
    },
    "workspace.gateway.tlsCertificate": {
      label: "ゲートウェイ証明書",
      description: "ゲートウェイの TLS 証明書の PEM ファイルです。証明書と鍵がない場合は TLS を処理する機器の背後で平文 HTTP を使います。",
    },
    "workspace.gateway.tlsKey": {
      label: "ゲートウェイの鍵",
      description: "ゲートウェイの秘密鍵の PEM ファイルです。",
    },
    "workspace.journal": {
      label: "取り消しジャーナル",
      description: "取り消しと監査記録を発生時に別ボリュームのディレクトリ、syslog://host:514 または s3://bucket/prefix にも保存します。復元時はバックアップ以降の取り消しを再適用します。企業向け環境では必須です。",
    },
    "workspace.log": {
      label: "ログ形式",
      description: "text は読みやすいテキスト行、json は収集用に時刻、レベル、メッセージ、マシン、役割、リクエスト ID を含むオブジェクトを 1 行ずつ出力します。",
      options: { "json": "JSON", "text": "テキスト" },
    },
    "workspace.logLevel": {
      label: "ログレベル",
      description: "記録する最低レベルを error、warn、info、debug から選択します。",
      options: { "error": "エラー", "warn": "警告", "info": "情報", "debug": "デバッグ" },
    },
    "workspace.mailBackupDir": {
      label: "メールアーカイブのディレクトリ",
      description: "オンラインバックアップに含め、ワークスペースのデータとともに復元するメールのアーカイブまたはバックアップ用ディレクトリです（任意）。",
    },
    "workspace.mcpAdministration": {
      label: "MCP 経由の管理",
      description: "管理権限のあるアプリが MCP 経由で組織の設定、メンバー、アプリの権限を変更できます。オフの場合、MCP クライアントに管理機能を一切提供しません。",
    },
    "workspace.metrics": {
      label: "Prometheus メトリクス",
      description: "Prometheus に /metrics で応答する専用リスナーの host:port（例 127.0.0.1:9464）です。入口からはアクセスできません。既定はオフです。",
    },
    "workspace.modelProxies": {
      label: "モデルプロキシのプロファイル",
      description: "承認済みモデルプロキシ名と HTTP、HTTPS、SOCKS5 の URL を対応付ける JSON です。認証情報はサーバーにのみ保存します。",
    },
    "workspace.metricsToken": {
      label: "メトリクストークン",
      description: "Prometheus がメトリクスの取得に使う Bearer トークンです。未設定の場合、リスナーに接続できる人は誰でも読み取れます。",
    },
    "workspace.modules": {
      label: "モジュール",
      description: "サーバーが読み込むモジュールです。未設定ならすべて、none なら何も読み込みません。",
    },
    "workspace.nativeMail.clamavAddr": {
      label: "ClamAV のアドレス",
      description: "`open-workspace-mail` が使用する任意の ClamAV 補助サービスの TCP またはソケットアドレスです。",
    },
    "workspace.nativeMail.endpoint": {
      label: "ネイティブメールのエンドポイント",
      description: "ワークスペースから `open-workspace-mail` に接続するアドレス（`unix:///...`, `http://...`, `https://...`）です。",
    },
    "workspace.nativeMail.engine": {
      label: "メールエンジン",
      description: "セルフホストのメールエンジン `native`（`open-workspace-mail`）です。",
      options: { "native": "ネイティブエンジン" },
    },
    "workspace.nativeMail.gatewayUrl": {
      label: "ネイティブメールゲートウェイのコールバック URL",
      description: "`open-workspace-mail` が `/internal/mail-gateway/v1/*` をコールバックする際のベース URL です。",
    },
    "workspace.nativeMail.imapBind": {
      label: "メールの IMAP 待受アドレス",
      description: "`open-workspace-mail` が IMAP 接続を待ち受けるアドレスです。",
    },
    "workspace.nativeMail.internalSecret": {
      label: "ネイティブメールの内部シークレット",
      description: "API サーバーと `open-workspace-mail` で共有する Bearer シークレットです。",
    },
    "workspace.nativeMail.proxyProtocol": {
      label: "メールの PROXY プロトコル",
      description: "`open-workspace-mail` の外部リスナーで HAProxy PROXY プロトコルのヘッダーを想定するかを指定します。",
    },
    "workspace.nativeMail.rspamdFailMode": {
      label: "Rspamd 障害時の動作",
      description: "任意の Rspamd 補助サービスに接続できない場合のメールの扱いです。",
      options: { "open": "許可", "closed": "拒否" },
    },
    "workspace.nativeMail.rspamdUrl": {
      label: "Rspamd のアドレス",
      description: "`open-workspace-mail` が使用する任意の Rspamd 補助サービスの URL です。",
    },
    "workspace.nativeMail.smtpBind": {
      label: "受信 SMTP の待受アドレス",
      description: "`open-workspace-mail` が SMTP でメールを受信するアドレスです。",
    },
    "workspace.nativeMail.submissionBind": {
      label: "メール送信の待受アドレス",
      description: "`open-workspace-mail` が認証付き SMTP 送信を待ち受けるアドレスです。",
    },
    "workspace.nativeMail.testPeerAddr": {
      label: "メールテスト用の接続先アドレス",
      description: "テストモードでリモート配信を模擬するための接続先の上書きです。ループバックのみ指定できます。",
    },
    "workspace.nativeMail.tlsCert": {
      label: "メールの TLS 証明書",
      description: "`open-workspace-mail` のリスナーが使用する PEM 形式の TLS 証明書のパスです。",
    },
    "workspace.nativeMail.tlsKey": {
      label: "メールの TLS 秘密鍵",
      description: "`open-workspace-mail` のリスナーが使用する PEM 形式の TLS 秘密鍵のパスです。",
    },
    "workspace.oidc.clientId": {
      label: "クライアント ID",
      description: "プロバイダーに登録したワークスペースの ID です。",
    },
    "workspace.oidc.clientSecret": {
      label: "クライアントシークレット",
      description: "プロバイダーが発行したワークスペースのシークレットです。",
    },
    "workspace.oidc.domains": {
      label: "許可するドメイン",
      description: "これらのドメインの確認済みメールアドレスを持つユーザーのみログインできます。",
    },
    "workspace.oidc.issuer": {
      label: "OpenID Connect プロバイダー",
      description: "ログインに使用する ID プロバイダーです。",
    },
    "workspace.oidc.name": {
      label: "プロバイダー名",
      description: "ログインボタンに表示するプロバイダー名です。",
    },
    "workspace.renderPage": {
      label: "描画ページ",
      description: "ファイルの表紙を描画するビルド済みのページです。",
    },
    "workspace.requestLifeDays": {
      label: "申請の有効日数",
      description: "権限付与、確認、アクセス、例外の申請が決定を待つ日数です。期限後は次の決定者に回るか失効します。申請対象の有効期間とは別です（AGP-032）。",
    },
    "workspace.roles": {
      label: "役割",
      description: "api, collab, worker は任意の組み合わせ、gateway, live, search, exchange はそれぞれ単独で実行します。専用の exchange ノードは Office の入出力を処理します。未指定ならクラスター参加時の役割または最初の 3 つを使います。ows start --roles で設定します。",
    },
    "workspace.s3.accessKeyId": {
      label: "アクセスキー ID",
      description: "ストレージへのアクセスに使うキーの ID です。未指定の場合は AWS ツールが検出する認証情報を使用します。",
    },
    "workspace.s3.bucket": {
      label: "バケット",
      description: "ファイルの内容を保存する既存のバケットです。",
    },
    "workspace.s3.endpoint": {
      label: "オブジェクトストレージのアドレス",
      description: "S3 互換ストレージのアドレス（例 http://seaweedfs:8333）です。Amazon S3 の場合は空欄にします。",
    },
    "workspace.s3.pathStyle": {
      label: "パスでバケットを指定",
      description: "URL のパスにバケット名を含めます。ストレージのアドレスを指定すると既定でオンになります。",
    },
    "workspace.s3.prefix": {
      label: "キーのプレフィックス",
      description: "書き込むすべてのキーの先頭に付け、複数のワークスペースでバケットを共有できるようにします。",
    },
    "workspace.s3.region": {
      label: "オブジェクトストレージのリージョン",
      description: "バケットのあるリージョンです。",
    },
    "workspace.s3.secretAccessKey": {
      label: "シークレットアクセスキー",
      description: "上記のアクセスキーペアのシークレットです。",
    },
    "workspace.secretKey": {
      label: "秘密鍵",
      description: "機密情報の暗号化に使う Base64 エンコード済みの 32 バイトの鍵です。未設定の場合はサーバーがデータディレクトリに鍵を保存します。",
    },
    "workspace.service.lanHttps": {
      label: "ローカルネットワークの HTTPS",
      description: "インストール済みのシステムサービスを、登録済みプライベート IPv4 アドレスの HTTPS リスナーで起動します。",
    },
    "workspace.servicesOff": {
      label: "無効なサービス",
      description: "停止するサービスをモジュール ID（例 chat）で指定します。機能へのアクセスが拒否され、アプリがランチャーから消え、タスクが停止します。他の全サービスが依存し停止できないものは管理コンソールの概要に表示されます。",
    },
    "workspace.startPage": {
      label: "スタートページ",
      description: "ログイン後に開くアプリの ID（drive, chat, mail, calendar, tasks, meet, sites など）または会社のホーム（company）を指定します。未設定の場合、会社のホームが指定・公開済みで sites.home.landing がオンならそのホーム、それ以外はドライブを開きます。",
    },
    "workspace.startPage.personal": {
      label: "メンバーがスタートページを選択できるようにする",
      description: "「設定 › 全般」で各自がスタートページを選べます。オフにすると全員が組織またはグループの設定に従います。",
    },
    "workspace.storage": {
      label: "ストレージ",
      description: "ファイルの内容をローカルのデータディレクトリまたは複数のマシンで共有する S3 互換オブジェクトストレージに保存します。",
      options: { "local": "ローカルストレージ", "s3": "S3 オブジェクトストレージ" },
    },
    "workspace.testing": {
      label: "テスト",
      description: "エンドツーエンドテストに必要な機能を追加します。それ以外では絶対に設定しないでください。",
    },
    "workspace.trustedOrigins": {
      label: "信頼済みワークスペースアドレス",
      description: "このワークスペースを利用できる追加の HTTP または HTTPS オリジンを完全一致で指定します。リンクとコールバックにはメインアドレスを使います。",
    },
    "workspace.trustedProxies": {
      label: "信頼済みプロキシ",
      description: "暗号化接続の確認時に X-Forwarded-Proto を信頼するリバースプロキシの IP アドレスまたは CIDR 範囲（例 127.0.0.1, 10.0.0.0/8）です。空欄では転送ヘッダーを信頼しません。",
    },
    "workspace.url": {
      label: "アドレス",
      description: "ユーザーがワークスペースを開くアドレスです。",
    },
    "workspace.webRoot": {
      label: "ウェブページ",
      description: "ブラウザーに配信するビルド済みページです。未指定ならサーバーは API のみ提供します。",
    },
    "workspace.webhooks.privateAddresses": {
      label: "プライベートネットワークへの配信",
      description: "外部の購読とコールバックから社内のプライベートネットワーク（10.0.0.0/8, 172.16.0.0/12, 192.168.0.0/16, fc00::/7）への配信を許可します。オフでは公開アドレスのみです。ループバックとクラウドのメタデータサービスが使うリンクローカルは常に拒否します。",
    },
    "workspace.worker": {
      label: "ワーカープロセス",
      description: "イベントの配信とタスク実行を担当します。embedded は API と同時に、off は API のみ、only はワーカーのみを実行します。キューは複数のプロセスで共有します。",
      options: { "embedded": "API と同じプロセスで実行", "off": "API のみ", "only": "ワーカーのみ" },
    },
    "workspace.workerInterval": {
      label: "ワーカーのポーリング間隔",
      description: "通知がないときにワーカーがタスクを探す間隔（ミリ秒）です。",
    },
  },
  "ko-KR": {
    "workspace.phoneBinary": {
      label: "전화 서비스 실행 파일",
      description: "OWS Phone 네이티브 서비스의 실행 파일 경로입니다. 선택 사항입니다.",
    },
    "workspace.phoneSipBind": {
      label: "SIP 수신 대기 주소",
      description: "신뢰할 수 있는 SIP 연결에 사용할 로컬 UDP 주소와 포트입니다.",
    },
    "workspace.phoneTlsBind": {
      label: "보안 SIP 수신 대기 주소",
      description: "TLS를 통한 SIP 수신에 사용할 로컬 주소와 포트입니다. 선택 사항입니다.",
    },
    "workspace.phoneTlsCert": {
      label: "SIP 인증서",
      description: "보안 SIP 수신기에 사용하는 PEM 인증서 체인의 경로입니다.",
    },
    "workspace.phoneTlsKey": {
      label: "SIP 개인 키 파일",
      description: "보안 SIP 수신기에 사용하는 PEM 개인 키의 로컬 경로입니다.",
    },
    "workspace.phoneTlsCa": {
      label: "신뢰할 수 있는 SIP 인증 기관",
      description: "기본 루트 인증서 대신 사용할 신뢰할 수 있는 PEM 인증서 묶음의 경로입니다. 선택 사항입니다.",
    },
    "workspace.phonePublicIp": {
      label: "전화 서비스 공인 IP",
      description: "통화 상대 시스템에 알리는 IP 주소입니다.",
    },
    "workspace.phoneHosts": {
      label: "SIP 대상 호스트",
      description: "허용할 SIP 호스트 이름을 쉼표로 구분해 입력합니다. 포트 번호는 생략할 수 있습니다.",
    },
    "workspace.phoneSources": {
      label: "SIP 수신 네트워크",
      description: "신뢰할 수 있는 시그널링 네트워크를 CIDR 표기법으로 입력하고 쉼표로 구분합니다.",
    },
    "workspace.phoneMedia": {
      label: "통화 미디어 네트워크",
      description: "허용할 RTP 네트워크를 CIDR 표기법으로 입력하고 쉼표로 구분합니다.",
    },
    "workspace.phonePorts": {
      label: "전화 서비스 UDP 포트",
      description: "미디어용 UDP 포트 범위의 시작 번호와 끝 번호를 하이픈으로 구분해 입력합니다. 선택 사항입니다.",
    },
    "workspace.androidApps": {
      label: "Android 앱",
      description: "워크스페이스 링크를 여는 Android 앱입니다. 패키지 이름과 서명 인증서의 SHA-256 지문을 com.example.workspace@AB:CD:… 형식으로 입력하세요.",
    },
    "workspace.appleApps": {
      label: "iOS 앱",
      description: "워크스페이스 링크를 여는 iOS 앱입니다. 팀 ID와 번들 ID를 ABCDE12345.com.example.workspace 형식으로 입력하세요.",
    },
    "workspace.auth": {
      label: "로그인 방식",
      description: "개인 워크스페이스는 local, 회사 ID 공급자 로그인은 oidc, 워크스페이스에서 관리하는 계정은 accounts를 사용합니다.",
      options: { "local": "개인 워크스페이스", "oidc": "회사 로그인 서비스(OIDC)", "accounts": "워크스페이스 계정" },
    },
    "workspace.brand.color": {
      label: "브랜드 색상",
      description: "조직의 기본 색상을 #rrggbb 형식으로 지정합니다. 밝고 어두운 단계는 자동 생성됩니다. 글자색이나 배경색으로 쓸 때 읽기 어려우면 거부하고 측정된 대비를 표시합니다(4.5:1, WCAG 2.2). 비우면 원래 색상을 유지합니다.",
    },
    "workspace.brand.font": {
      label: "글꼴",
      description: "default는 기존 글꼴, system은 기기 글꼴, serif는 기기의 세리프 글꼴을 사용합니다. 다른 사이트에서 글꼴을 가져오지 않습니다.",
      options: { "default": "인터페이스 기본값", "system": "기기 글꼴", "serif": "명조체" },
    },
    "workspace.brand.imageHeight": {
      label: "브랜드 이미지 최대 높이",
      description: "조직 로고나 아이콘의 최대 높이(픽셀)입니다. 기본값은 Google Workspace의 맞춤 로고 표시 기준과 같은 132입니다.",
    },
    "workspace.brand.imageKilobytes": {
      label: "브랜드 이미지 최대 크기",
      description: "조직 로고나 아이콘의 최대 크기(KB)입니다. 기본값은 Microsoft 365의 조직 로고 한도와 같은 10입니다. Google Workspace는 이 한도를 공개하지 않습니다.",
    },
    "workspace.brand.imageWidth": {
      label: "브랜드 이미지 최대 너비",
      description: "조직 로고나 아이콘의 최대 너비(픽셀)입니다. 기본값은 Google Workspace의 맞춤 로고 표시 기준과 같은 320입니다.",
    },
    "workspace.brand.sharedLogo": {
      label: "라이트 테마 로고",
      description: "브라우저 탭, 로그인 페이지, 헤더, 작은 아이콘에 쓰는 기본 로고입니다. 기본 조직의 공용 로고는 공개됩니다.",
    },
    "workspace.brand.sharedLogoDark": {
      label: "다크 테마 로고",
      description: "어두운 모드의 공용 로고입니다. 하나만 올리면 두 테마에 모두 사용합니다. 기본 조직의 공용 로고는 공개됩니다.",
    },
    "workspace.brand.logoDark": {
      label: "다크 테마 헤더 로고",
      description: "어두운 테마의 헤더 로고입니다. 비우면 일반 로고를 사용합니다.",
    },
    "workspace.brand.markDark": {
      label: "다크 테마 소형 로고",
      description: "어두운 테마의 작은 아이콘입니다. 비우면 일반 아이콘을 사용합니다.",
    },
    "workspace.brand.favicon": {
      label: "브라우저 탭 아이콘",
      description: "브라우저 탭 아이콘입니다. 기본 조직 설정은 공개 로그인 페이지에도 적용됩니다.",
    },
    "workspace.brand.signInLogo": {
      label: "로그인 로고",
      description: "시작 화면의 로고입니다. 기본 조직 설정은 공개 로그인 페이지에도 적용됩니다.",
    },
    "workspace.brand.signInLogoDark": {
      label: "다크 테마 로그인 로고",
      description: "어두운 테마의 시작 화면 로고입니다. 기본 조직 설정은 공개 로그인 페이지에도 적용됩니다.",
    },
    "workspace.brand.productName": {
      label: "제품 이름",
      description: "페이지 제목과 시작 화면에 표시할 제품 이름입니다. 기본 조직 설정은 공개 로그인 페이지에도 적용됩니다.",
    },
    "workspace.brand.logo": {
      label: "헤더 로고",
      description: "각 헤더의 계정 옆에 표시할 조직 로고입니다. admin.brand.image.set 명령이 워크스페이스에 저장된 비트맵 참조를 기록합니다. 정적 SVG는 PNG로 변환되며 아래 제한이 적용됩니다. 환경 변수로는 설정할 수 없습니다.",
    },
    "workspace.brand.mark": {
      label: "소형 로고",
      description: "휴대전화 헤더처럼 로고가 들어가지 않는 곳에 표시할 작은 정사각형 모양의 이미지입니다. 저장 방식과 제한은 로고와 같습니다.",
    },
    "workspace.brand.name": {
      label: "브랜드 이름",
      description: "로고 옆이나 로고가 없을 때 그 자리에 표시할 조직 이름입니다. 최대 200자이며 비우면 워크스페이스 자체 이름만 표시됩니다.",
    },
    "workspace.brand.navigation": {
      label: "탐색 링크",
      description: "앱 런처에 추가할 링크를 표시 순서대로 이름, 세로줄, 주소 형식(Intranet|https://intranet.example)으로 입력하세요. 워크스페이스 페이지(#/…) 또는 https 주소를 최대 12개까지 추가할 수 있습니다.",
    },
    "workspace.brand.shape": {
      label: "모서리 모양",
      description: "default는 원래 모양을 유지하고 soft는 모서리를 약간 둥글게, square는 직각으로 만듭니다. 인물 사진은 원형으로 유지됩니다.",
      options: { "default": "인터페이스 기본값", "soft": "약간 둥글게", "square": "직각" },
    },
    "workspace.desktopPackages": {
      label: "데스크톱 앱",
      description: "워크스페이스에서 데스크톱 앱을 직접 배포할 때 desktop.json과 서명, 설치 패키지를 두는 폴더입니다. 설정하지 않으면 이 릴리스에 맞는 앱을 프로젝트가 게시한 위치에서 받습니다.",
    },
    "workspace.interface.pack": {
      label: "인터페이스 팩",
      description: "조직 전체에 적용되는 레이아웃과 디자인입니다(예: google, slack). 공동작업자가 같은 레이아웃을 사용하도록 그룹이나 개인이 재정의할 수 없습니다.",
    },
    "workspace.interface.theme": {
      label: "화면 테마",
      description: "개인 색상 설정입니다. system은 기기를 따르고 light는 밝게, dark는 어둡게 유지합니다.",
      options: { "system": "시스템 설정 따르기", "light": "밝게", "dark": "어둡게" },
    },
    "workspace.interface.palette": {
      label: "색상 팔레트",
      description: "현재 인터페이스 팩의 팔레트입니다(예: blue, slate, emerald, plum). 조직 관리자가 기본값을 설정하고 구성원이 변경하지 못하게 잠글 수 있습니다.",
    },
    "workspace.interface.layout": {
      label: "개인 인터페이스 레이아웃",
      description: "탐색 막대에 고정하거나 해제한 앱 등 개인 레이아웃 설정을 인터페이스 팩 ID별로 저장하는 JSON입니다.",
    },
    "workspace.bus": {
      label: "메시지 버스",
      description: "단일 컴퓨터에서는 기본적으로 메모리를 사용합니다. 클러스터에서는 redis:// 또는 rediss://로 시작하는 공유 Redis 또는 호환 Valkey 주소를 사용하세요. 노드는 쉼표로 구분합니다. 주소에 비밀번호가 포함될 수 있습니다.",
    },
    "workspace.chatBatchReads": {
      label: "채팅 읽음 표시 일괄 처리",
      description: "독립적인 읽음 표시를 하나의 PostgreSQL 트랜잭션에서 처리하는 실험적 기능입니다.",
    },
    "workspace.chatWriters": {
      label: "채팅 쓰기 프로세스 수",
      description: "일관적 해싱으로 대화 쓰기를 분담하는 API 프로세스 수입니다. 선호 노드가 있으면 기본값은 1이며 없으면 일반 순환 방식을 사용합니다.",
    },
    "workspace.chatWriterNode": {
      label: "선호하는 채팅 쓰기 노드",
      description: "대화 쓰기를 우선 처리할 클러스터 노드 ID입니다. 사용할 수 없으면 게이트웨이가 준비된 다른 API 프로세스를 사용합니다.",
    },
    "workspace.liveDedicated": {
      label: "실시간 전용 프로세스",
      description: "WebSocket 연결에 실시간 전용 프로세스만 사용합니다. API 프로세스로 대체하지 않습니다.",
    },
    "workspace.liveDirect": {
      label: "실시간 직접 전달",
      description: "비공개 이벤트와 일대일 메시지를 수신자 채널로 보냅니다. 모든 클러스터 프로세스를 업그레이드한 후에만 켜세요.",
    },
    "workspace.liveRouter": {
      label: "실시간 구독 색인",
      description: "신뢰할 수 있는 ows_live.wasm 파일 경로입니다. 비우면 API 프로세스에서 구독을 직접 검사합니다.",
    },
    "workspace.configFile": {
      label: "배포 파일",
      description: "키별 설정이 담긴 JSON 파일입니다. 이 파일을 먼저 읽고 환경 변수로 덮어씁니다.",
    },
    "workspace.coversUrl": {
      label: "표지 서비스 주소",
      description: "저장된 내용으로 파일 표지를 만들고 프로그램용 이미지 파일을 생성하는 선택적 서비스입니다.",
    },
    "workspace.coversDebounceSeconds": {
      label: "표지 다시 그리기 대기 시간(초)",
      description: "연속 편집을 멈춘 뒤 백그라운드에서 기존 파일 표지를 다시 그리기까지 기다리는 시간입니다(0~300초).",
    },
    "workspace.data": {
      label: "데이터 디렉터리",
      description: "서버가 업로드 파일, 변환된 파일 및 SQLite 사용 시 데이터베이스를 저장하는 위치입니다.",
    },
    "workspace.dataSync.sqliteDirs": {
      label: "SQLite 데이터 동기화 디렉터리",
      description: "조직 및 부서의 SQLite 데이터 동기화 연결에서 열 수 있는 디렉터리 목록입니다(선택 사항). 워크스페이스 데이터 디렉터리는 항상 차단됩니다.",
    },
    "workspace.database": {
      label: "데이터베이스",
      description: "워크스페이스 데이터를 저장하는 데이터베이스입니다.",
      options: { "sqlite": "SQLite", "postgres": "PostgreSQL" },
    },
    "workspace.ocrPort": {
      label: "로컬 OCR 포트",
      description: "선택적 OCR 서비스가 이 컴퓨터의 루프백 주소에서 수신 대기하는 포트입니다.",
    },
    "workspace.ocrRegion": {
      label: "로컬 OCR 처리 리전",
      description: "로컬 서비스가 업로드한 이미지와 스캔한 페이지를 처리하는 리전입니다.",
    },
    "workspace.searchEngine": {
      label: "키워드 검색",
      description: "내장 Tantivy를 사용하거나 데이터베이스를 직접 검색하거나 전용 검색 노드로 쿼리를 보냅니다.",
      options: { "tantivy": "내장 Tantivy 색인", "database": "워크스페이스 데이터베이스", "replicas": "전용 검색 노드" },
    },
    "workspace.databaseFailoverWait": {
      label: "장애 조치 대기 시간",
      description: "장애 조치 중 PostgreSQL 기본 서버를 기다리는 시간(초)입니다. 시간이 지나면 호출이 거부되며 재시도할 수 있습니다.",
    },
    "workspace.databasePool": {
      label: "PostgreSQL 연결 수",
      description: "각 프로세스가 유지하는 최대 PostgreSQL 연결 수입니다.",
    },
    "workspace.databaseReplicaUrl": {
      label: "PostgreSQL 복제본 주소",
      description: "보고서 등 약간의 지연을 허용하는 조회용 PostgreSQL 읽기 복제본 주소입니다. 비밀번호가 포함됩니다.",
    },
    "workspace.databaseUrl": {
      label: "PostgreSQL 주소",
      description: "PostgreSQL 데이터베이스 주소입니다. 비밀번호가 포함됩니다.",
    },
    "workspace.feedbackIssueToken": {
      label: "피드백 이슈 토큰",
      description: "제품 피드백을 복제할 때 WORKSPACE_FEEDBACK_ISSUE_URL로 보내는 선택적 Bearer 토큰입니다. 로그에 기록하거나 클라이언트에 반환하지 않습니다.",
    },
    "workspace.feedbackIssueUrl": {
      label: "피드백 이슈 웹훅",
      description: "민감한 정보를 제거한 제품 피드백 요약을 받는 선택적 HTTP 또는 HTTPS 웹훅입니다. 설정하지 않아도 제출 내용은 모두 로컬에 저장됩니다.",
    },
    "workspace.drainSeconds": {
      label: "종료 대기 시간",
      description: "중지 요청 후 진행 중인 요청과 작업이 끝날 때까지 기다리는 시간(초)입니다. 남은 작업은 다른 작업자에게 넘깁니다.",
    },
    "workspace.embedOrigins": {
      label: "임베드 포털 출처",
      description: "조직의 파일 선택기와 편집기를 삽입할 수 있는 정확한 HTTPS 출처입니다. 로컬 개발 서버는 HTTP 루프백 출처를 사용할 수 있습니다.",
    },
    "workspace.events.storageDays": {
      label: "작업 활동 보관 기간",
      description: "업무 홈 기록과 전달된 이벤트의 보관 기간입니다. 단축하면 다음 정리 때 오래된 이벤트가 영구 삭제되며 연장해도 복구되지 않습니다. 감사 기록과 구독 재생에는 별도 규칙이 적용됩니다.",
      options: { "30": "30일", "90": "90일", "180": "180일", "365": "365일" },
    },
    "workspace.events.retentionDays": {
      label: "이벤트 다시 읽기 가능 일수",
      description: "구독에서 누락된 조직 이벤트를 앱이나 관리자가 커서부터 다시 읽을 수 있는 일수입니다.",
    },
    "workspace.gateway.tlsCertificate": {
      label: "게이트웨이 인증서",
      description: "게이트웨이 TLS 인증서의 PEM 파일입니다. 인증서와 키가 없으면 TLS를 처리하는 구성 요소 뒤에서 일반 HTTP를 사용합니다.",
    },
    "workspace.gateway.tlsKey": {
      label: "게이트웨이 키",
      description: "게이트웨이 개인 키의 PEM 파일입니다.",
    },
    "workspace.journal": {
      label: "취소 저널",
      description: "취소와 감사 기록을 즉시 컴퓨터 외부의 다른 볼륨 디렉터리, syslog://host:514 또는 s3://bucket/prefix에도 저장합니다. 복원 시 백업 이후의 취소를 다시 적용합니다. 엔터프라이즈 배포에 필수입니다.",
    },
    "workspace.log": {
      label: "로그 형식",
      description: "text는 사람이 읽기 쉬운 줄로 기록하고 json은 수집기용으로 시간, 수준, 메시지, 컴퓨터, 역할, 요청 ID가 포함된 객체를 한 줄에 하나씩 기록합니다.",
      options: { "json": "JSON", "text": "텍스트" },
    },
    "workspace.logLevel": {
      label: "로그 수준",
      description: "로그에 남길 최소 수준을 error, warn, info, debug 중에서 선택합니다.",
      options: { "error": "오류", "warn": "경고", "info": "정보", "debug": "디버그" },
    },
    "workspace.mailBackupDir": {
      label: "메일 보관 디렉터리",
      description: "온라인 백업에 포함되고 워크스페이스 데이터와 함께 복원되는 선택적 메일 보관 또는 백업 디렉터리입니다.",
    },
    "workspace.mcpAdministration": {
      label: "MCP를 통한 관리",
      description: "관리 권한을 받은 앱이 MCP로 조직 설정, 구성원 및 앱 권한을 변경하도록 허용합니다. 끄면 MCP 클라이언트에 관리 기능을 제공하지 않습니다.",
    },
    "workspace.metrics": {
      label: "Prometheus 측정항목",
      description: "Prometheus에 /metrics로 응답하는 별도 수신기의 host:port입니다(예: 127.0.0.1:9464). 외부 진입점에서 접근할 수 없습니다. 기본적으로 꺼져 있습니다.",
    },
    "workspace.modelProxies": {
      label: "모델 프록시 프로필",
      description: "승인된 모델 프록시 이름과 HTTP, HTTPS 또는 SOCKS5 URL을 매핑하는 JSON입니다. 인증 정보는 서버에만 보관합니다.",
    },
    "workspace.metricsToken": {
      label: "측정항목 토큰",
      description: "Prometheus가 측정항목을 읽을 때 사용하는 Bearer 토큰입니다. 설정하지 않으면 수신기에 접근할 수 있는 누구나 읽을 수 있습니다.",
    },
    "workspace.modules": {
      label: "모듈",
      description: "서버에서 로드할 모듈입니다. 설정하지 않으면 모두 로드하고 none이면 아무것도 로드하지 않습니다.",
    },
    "workspace.nativeMail.clamavAddr": {
      label: "ClamAV 주소",
      description: "`open-workspace-mail`에서 사용하는 선택적 ClamAV 보조 서비스의 TCP 또는 소켓 주소입니다.",
    },
    "workspace.nativeMail.endpoint": {
      label: "네이티브 메일 엔드포인트",
      description: "워크스페이스가 `open-workspace-mail`에 연결할 주소입니다(`unix:///...`, `http://...`, `https://...`).",
    },
    "workspace.nativeMail.engine": {
      label: "메일 엔진",
      description: "자체 호스팅 메일 엔진 `native`(`open-workspace-mail`)입니다.",
      options: { "native": "네이티브 엔진" },
    },
    "workspace.nativeMail.gatewayUrl": {
      label: "네이티브 메일 게이트웨이 콜백 URL",
      description: "`open-workspace-mail`이 `/internal/mail-gateway/v1/*`에 콜백할 때 사용하는 기본 URL입니다.",
    },
    "workspace.nativeMail.imapBind": {
      label: "메일 IMAP 수신 대기 주소",
      description: "`open-workspace-mail`에서 IMAP 연결을 수신하는 주소입니다.",
    },
    "workspace.nativeMail.internalSecret": {
      label: "네이티브 메일 내부 보안 비밀",
      description: "API 서버와 `open-workspace-mail`이 공유하는 Bearer 비밀 값입니다.",
    },
    "workspace.nativeMail.proxyProtocol": {
      label: "메일 PROXY 프로토콜",
      description: "`open-workspace-mail` 외부 수신기에서 HAProxy PROXY 프로토콜 헤더를 기대할지 정합니다.",
    },
    "workspace.nativeMail.rspamdFailMode": {
      label: "Rspamd 장애 처리 방식",
      description: "선택적 Rspamd 보조 서비스에 연결할 수 없을 때 메일 처리 방식입니다.",
      options: { "open": "허용", "closed": "거부" },
    },
    "workspace.nativeMail.rspamdUrl": {
      label: "Rspamd 주소",
      description: "`open-workspace-mail`에서 사용하는 선택적 Rspamd 보조 서비스 URL입니다.",
    },
    "workspace.nativeMail.smtpBind": {
      label: "수신 SMTP 바인딩 주소",
      description: "`open-workspace-mail`에서 수신 SMTP 메일을 받는 주소입니다.",
    },
    "workspace.nativeMail.submissionBind": {
      label: "메일 제출 수신 대기 주소",
      description: "`open-workspace-mail`에서 인증된 SMTP 메일 제출을 수신하는 주소입니다.",
    },
    "workspace.nativeMail.testPeerAddr": {
      label: "메일 테스트 상대 주소",
      description: "테스트 모드에서 원격 배달을 시뮬레이션할 대체 상대 주소입니다. 루프백만 허용됩니다.",
    },
    "workspace.nativeMail.tlsCert": {
      label: "메일 TLS 인증서",
      description: "`open-workspace-mail` 수신기가 사용하는 PEM 형식 TLS 인증서 경로입니다.",
    },
    "workspace.nativeMail.tlsKey": {
      label: "메일 TLS 개인 키",
      description: "`open-workspace-mail` 수신기가 사용하는 PEM 형식 TLS 개인 키 경로입니다.",
    },
    "workspace.oidc.clientId": {
      label: "클라이언트 ID",
      description: "공급자에 등록한 워크스페이스의 ID입니다.",
    },
    "workspace.oidc.clientSecret": {
      label: "클라이언트 보안 비밀",
      description: "공급자에서 발급한 워크스페이스 보안 비밀입니다.",
    },
    "workspace.oidc.domains": {
      label: "허용된 도메인",
      description: "이 도메인 중 하나에서 확인된 이메일 주소가 있는 사용자만 로그인할 수 있습니다.",
    },
    "workspace.oidc.issuer": {
      label: "OpenID Connect 공급자",
      description: "사용자가 로그인할 때 사용하는 ID 공급자입니다.",
    },
    "workspace.oidc.name": {
      label: "공급자 이름",
      description: "로그인 버튼에 표시할 공급자 이름입니다.",
    },
    "workspace.renderPage": {
      label: "렌더링 페이지",
      description: "파일 표지를 그리는 빌드된 페이지입니다.",
    },
    "workspace.requestLifeDays": {
      label: "요청 유효 기간(일)",
      description: "승인, 확인, 액세스 또는 예외 요청이 결정을 기다리는 일수입니다. 이후 다음 결정권자에게 넘어가거나 만료됩니다. 요청 대상의 유효 기간과 별개입니다(AGP-032).",
    },
    "workspace.roles": {
      label: "역할",
      description: "api, collab, worker는 조합할 수 있고 gateway, live, search, exchange는 각각 단독 실행합니다. 전용 exchange 노드가 Office 가져오기와 내보내기를 처리합니다. 설정하지 않으면 클러스터 참여 시 역할이나 첫 세 역할을 사용합니다. ows start --roles 명령으로 설정하세요.",
    },
    "workspace.s3.accessKeyId": {
      label: "액세스 키 ID",
      description: "스토리지에 접근할 키의 ID입니다. 비워 두면 AWS 도구가 찾은 기본 인증 정보를 사용합니다.",
    },
    "workspace.s3.bucket": {
      label: "버킷",
      description: "파일 내용을 저장할 기존 버킷입니다.",
    },
    "workspace.s3.endpoint": {
      label: "객체 스토리지 주소",
      description: "S3 호환 스토리지 주소입니다(예: http://seaweedfs:8333). Amazon S3는 비워 두세요.",
    },
    "workspace.s3.pathStyle": {
      label: "경로에 버킷 지정",
      description: "URL 경로에 버킷 이름을 넣습니다. 스토리지 주소를 지정하면 기본적으로 켜집니다.",
    },
    "workspace.s3.prefix": {
      label: "키 접두사",
      description: "워크스페이스가 쓰는 모든 키 앞에 추가하여 여러 워크스페이스가 버킷을 공유할 수 있게 합니다.",
    },
    "workspace.s3.region": {
      label: "객체 스토리지 리전",
      description: "버킷이 위치한 리전입니다.",
    },
    "workspace.s3.secretAccessKey": {
      label: "보안 액세스 키",
      description: "위 액세스 키 쌍의 비밀 키입니다.",
    },
    "workspace.secretKey": {
      label: "비밀 키",
      description: "비밀 정보를 암호화하는 Base64 인코딩된 32바이트 키입니다. 설정하지 않으면 서버가 데이터 디렉터리에 키를 저장합니다.",
    },
    "workspace.service.lanHttps": {
      label: "로컬 네트워크 HTTPS",
      description: "등록한 사설 IPv4 주소의 HTTPS 수신기로 설치된 시스템 서비스를 시작합니다.",
    },
    "workspace.servicesOff": {
      label: "사용 중지된 서비스",
      description: "모듈 ID(예: chat)로 사용 중지할 서비스를 지정하세요. 기능은 차단되고 런처에서 앱이 사라지며 작업이 중지됩니다. 다른 모든 서비스에 필요한 서비스는 중지할 수 없으며 관리 콘솔 개요에 표시됩니다.",
    },
    "workspace.startPage": {
      label: "시작 페이지",
      description: "로그인 후 열 앱 ID(예: drive, chat, mail, calendar, tasks, meet, sites) 또는 회사 홈(company)을 지정합니다. 비워 두면 회사 홈이 지정 및 게시되고 sites.home.landing이 켜진 경우 회사 홈을, 그 외에는 드라이브를 엽니다.",
    },
    "workspace.startPage.personal": {
      label: "멤버의 시작 페이지 선택 허용",
      description: "설정 › 일반에서 각자 시작 페이지를 선택할 수 있습니다. 끄면 모두 조직 또는 그룹의 시작 페이지를 사용합니다.",
    },
    "workspace.storage": {
      label: "저장용량",
      description: "파일 내용을 로컬 데이터 디렉터리 또는 여러 컴퓨터가 공유하는 S3 호환 객체 스토리지에 저장합니다.",
      options: { "local": "로컬 스토리지", "s3": "S3 객체 스토리지" },
    },
    "workspace.testing": {
      label: "테스트",
      description: "엔드 투 엔드 테스트에 필요한 기능을 추가합니다. 그 외에는 절대 설정하지 마세요.",
    },
    "workspace.trustedOrigins": {
      label: "신뢰할 수 있는 워크스페이스 주소",
      description: "워크스페이스에 접근할 수 있는 추가 HTTP 또는 HTTPS 출처를 정확히 지정하세요. 링크와 콜백은 기본 주소를 사용합니다.",
    },
    "workspace.trustedProxies": {
      label: "신뢰할 수 있는 프록시",
      description: "암호화 연결 확인 시 X-Forwarded-Proto 헤더를 신뢰할 역방향 프록시 IP 주소 또는 CIDR 범위입니다(예: 127.0.0.1, 10.0.0.0/8). 비우면 전달 헤더를 신뢰하지 않습니다.",
    },
    "workspace.url": {
      label: "주소",
      description: "사용자가 워크스페이스를 여는 주소입니다.",
    },
    "workspace.webRoot": {
      label: "웹페이지",
      description: "서버가 브라우저에 제공하는 빌드된 페이지입니다. 설정하지 않으면 API만 제공합니다.",
    },
    "workspace.webhooks.privateAddresses": {
      label: "사설 네트워크로 전달",
      description: "외부 구독과 콜백을 회사 사설망(10.0.0.0/8, 172.16.0.0/12, 192.168.0.0/16, fc00::/7)으로 전달하도록 허용합니다. 끄면 공용 인터넷으로만 전달합니다. 루프백 주소와 클라우드 메타데이터 서비스가 사용하는 링크 로컬 주소는 항상 차단합니다.",
    },
    "workspace.worker": {
      label: "백그라운드 작업자",
      description: "이벤트를 전달하고 작업을 실행합니다. embedded는 API와 함께, off는 API만, only는 작업자만 실행합니다. 여러 프로세스가 대기열을 공유합니다.",
      options: { "embedded": "API와 같은 프로세스에서 실행", "off": "API만", "only": "작업자만" },
    },
    "workspace.workerInterval": {
      label: "작업자 폴링 간격",
      description: "알림이 없을 때 작업자가 대기 중인 작업을 확인하는 간격(밀리초)입니다.",
    },
  },
  "fr-FR": {
    "workspace.phoneBinary": {
      label: "Exécutable du service téléphonique",
      description: "Chemin facultatif de l’exécutable du service natif OWS Phone.",
    },
    "workspace.phoneSipBind": {
      label: "Adresse d’écoute SIP",
      description: "Adresse et port UDP locaux pour les connexions SIP de confiance.",
    },
    "workspace.phoneTlsBind": {
      label: "Adresse d’écoute SIP sécurisée",
      description: "Adresse et port locaux facultatifs pour les connexions SIP entrantes via TLS.",
    },
    "workspace.phoneTlsCert": {
      label: "Certificat SIP",
      description: "Chemin de la chaîne de certificats au format PEM pour l’écoute SIP sécurisée.",
    },
    "workspace.phoneTlsKey": {
      label: "Fichier de clé privée SIP",
      description: "Chemin local de la clé privée au format PEM pour l’écoute SIP sécurisée.",
    },
    "workspace.phoneTlsCa": {
      label: "Autorités de certification SIP de confiance",
      description: "Chemin facultatif du fichier PEM de certificats de confiance à utiliser à la place des certificats racines par défaut.",
    },
    "workspace.phonePublicIp": {
      label: "IP publique du service téléphonique",
      description: "Adresse IP annoncée aux autres systèmes téléphoniques.",
    },
    "workspace.phoneHosts": {
      label: "Destinations SIP",
      description: "Noms d’hôtes SIP autorisés, séparés par des virgules. Les ports sont facultatifs.",
    },
    "workspace.phoneSources": {
      label: "Réseaux SIP entrants",
      description: "Réseaux de signalisation de confiance en notation CIDR, séparés par des virgules.",
    },
    "workspace.phoneMedia": {
      label: "Réseaux de médias téléphoniques",
      description: "Réseaux RTP autorisés en notation CIDR, séparés par des virgules.",
    },
    "workspace.phonePorts": {
      label: "Ports UDP du service téléphonique",
      description: "Plage facultative de ports UDP pour les médias. Séparez le premier et le dernier numéro de port par un trait d’union.",
    },
    "workspace.androidApps": {
      label: "Applications Android",
      description: "Applications Android qui ouvrent les liens de l’espace. Indiquez le nom du paquet et l’empreinte SHA-256 du certificat de signature, par exemple com.example.workspace@AB:CD:….",
    },
    "workspace.appleApps": {
      label: "Applications iOS",
      description: "Applications iOS qui ouvrent les liens de l’espace. Indiquez pour chacune l’ID d’équipe et l’ID de bundle, par exemple ABCDE12345.com.example.workspace.",
    },
    "workspace.auth": {
      label: "Mode de connexion",
      description: "Utilisez local pour un espace personnel, oidc pour le fournisseur d’identité de l’entreprise ou accounts pour les comptes gérés par l’espace.",
      options: { "local": "Espace personnel", "oidc": "Connexion d’entreprise (OIDC)", "accounts": "Comptes de l’espace de travail" },
    },
    "workspace.brand.color": {
      label: "Couleur de la marque",
      description: "Couleur principale de l’organisation en #rrggbb. Les nuances claires et foncées en découlent. Si le texte est illisible dans cette couleur ou sur celle-ci, elle est refusée et le contraste mesuré s’affiche (4.5:1, WCAG 2.2). À défaut, la couleur d’origine reste active.",
    },
    "workspace.brand.font": {
      label: "Police",
      description: "default conserve la police de l’interface, system utilise celle de l’appareil et serif une police locale à empattements. Aucune police ne vient d’un site externe.",
      options: { "default": "Valeur par défaut de l’interface", "system": "Police de l’appareil", "serif": "Avec empattements" },
    },
    "workspace.brand.imageHeight": {
      label: "Hauteur maximale des images de marque",
      description: "Hauteur maximale du logo ou de l’icône en pixels. Par défaut 132, comme pour l’affichage des logos personnalisés dans Google Workspace.",
    },
    "workspace.brand.imageKilobytes": {
      label: "Taille maximale des images de marque",
      description: "Taille maximale du logo ou de l’icône en Ko. La valeur par défaut de 10 reprend la limite de Microsoft 365 pour les logos d’organisation. Google Workspace ne publie pas de limite.",
    },
    "workspace.brand.imageWidth": {
      label: "Largeur maximale des images de marque",
      description: "Largeur maximale du logo ou de l’icône en pixels. Par défaut 320, comme pour l’affichage des logos personnalisés dans Google Workspace.",
    },
    "workspace.brand.sharedLogo": {
      label: "Logo du thème clair",
      description: "Logo par défaut des onglets, pages de connexion, en-têtes et petites icônes. Les logos partagés de l’organisation par défaut sont publics.",
    },
    "workspace.brand.sharedLogoDark": {
      label: "Logo du thème sombre",
      description: "Logo partagé du mode sombre. Un logo unique sert aux deux thèmes. Les logos partagés de l’organisation par défaut sont publics.",
    },
    "workspace.brand.logoDark": {
      label: "Logo d’en-tête du thème sombre",
      description: "Logo d’en-tête du thème sombre. À défaut, le logo habituel est utilisé.",
    },
    "workspace.brand.markDark": {
      label: "Logo compact du thème sombre",
      description: "Petite icône du thème sombre. À défaut, l’icône habituelle est utilisée.",
    },
    "workspace.brand.favicon": {
      label: "Icône de l’onglet du navigateur",
      description: "Icône des onglets du navigateur. Les paramètres de l’organisation par défaut s’appliquent aussi à la page de connexion publique.",
    },
    "workspace.brand.signInLogo": {
      label: "Logo de connexion",
      description: "Logo des pages d’entrée. Les paramètres de l’organisation par défaut s’appliquent aussi à la page de connexion publique.",
    },
    "workspace.brand.signInLogoDark": {
      label: "Logo de connexion du thème sombre",
      description: "Logo des pages d’entrée en mode sombre. Les paramètres de l’organisation par défaut s’appliquent aussi à la page de connexion publique.",
    },
    "workspace.brand.productName": {
      label: "Nom du produit",
      description: "Nom du produit dans les titres et les pages d’entrée. Les paramètres de l’organisation par défaut s’appliquent aussi à la page de connexion publique.",
    },
    "workspace.brand.logo": {
      label: "Logo d’en-tête",
      description: "Logo de l’organisation à côté du compte dans chaque en-tête. admin.brand.image.set enregistre la référence à une image matricielle de l’espace, soumise aux limites ci-dessous. Les SVG statiques sont convertis en PNG. Aucun réglage par variable d’environnement.",
    },
    "workspace.brand.mark": {
      label: "Logo compact",
      description: "Petite image presque carrée remplaçant le logo faute de place, par exemple sur mobile. Même stockage et mêmes limites que le logo.",
    },
    "workspace.brand.name": {
      label: "Nom de la marque",
      description: "Nom de l’organisation affiché à côté du logo ou à sa place en son absence. Maximum 200 caractères. Si vide, seuls les noms de l’espace s’affichent.",
    },
    "workspace.brand.navigation": {
      label: "Liens de navigation",
      description: "Liens ajoutés au lanceur dans l’ordre, avec libellé, barre verticale et adresse (Intranet|https://intranet.example). Jusqu’à 12 pages de l’espace (#/…) ou adresses https.",
    },
    "workspace.brand.shape": {
      label: "Forme des angles",
      description: "default conserve les angles de l’interface, soft les arrondit légèrement et square les rend droits. Les portraits restent ronds.",
      options: { "default": "Valeur par défaut de l’interface", "soft": "Légèrement arrondis", "square": "Droits" },
    },
    "workspace.desktopPackages": {
      label: "Application de bureau",
      description: "Dossier contenant desktop.json, sa signature et les paquets d’installation de l’application de bureau, si l’espace les distribue lui-même. Sans ce dossier, l’application correspondant à cette version est récupérée là où le projet la publie.",
    },
    "workspace.interface.pack": {
      label: "Pack d’interface",
      description: "Mise en page et habillage communs à l’organisation (par exemple google ou slack). Les groupes et les membres ne peuvent pas les remplacer afin de conserver une disposition commune.",
    },
    "workspace.interface.theme": {
      label: "Thème d’apparence",
      description: "Préférence personnelle de couleurs. system suit l’appareil, light garde le mode clair et dark le mode sombre.",
      options: { "system": "Selon le système", "light": "Clair", "dark": "Sombre" },
    },
    "workspace.interface.palette": {
      label: "Palette de couleurs",
      description: "Palette du pack d’interface actif (par exemple blue, slate, emerald, plum). Les administrateurs peuvent définir la valeur par défaut et la verrouiller pour les membres.",
    },
    "workspace.interface.layout": {
      label: "Disposition personnelle de l’interface",
      description: "Préférences personnelles au format JSON par ID de pack, comme les applications épinglées ou détachées de la barre de navigation.",
    },
    "workspace.bus": {
      label: "Bus de messages",
      description: "Une machine seule utilise par défaut la mémoire. Pour un cluster, partagez une adresse Redis ou Valkey compatible en redis:// ou rediss://. Séparez les nœuds par des virgules. L’adresse peut contenir un mot de passe.",
    },
    "workspace.chatBatchReads": {
      label: "Regrouper les marques de lecture du chat",
      description: "Fonction expérimentale regroupant des marques de lecture indépendantes dans une même transaction PostgreSQL.",
    },
    "workspace.chatWriters": {
      label: "Processus d’écriture du chat",
      description: "Nombre de processus API répartissant les écritures par conversation avec un hachage cohérent. Par défaut, un seul si un nœud est privilégié, sinon rotation habituelle.",
    },
    "workspace.chatWriterNode": {
      label: "Nœud privilégié pour les écritures du chat",
      description: "ID du nœud privilégié pour écrire les conversations. S’il est indisponible, la passerelle utilise d’autres processus API prêts.",
    },
    "workspace.liveDedicated": {
      label: "Processus temps réel dédiés",
      description: "Réserve les connexions WebSocket aux processus temps réel dédiés, sans repli sur les processus API.",
    },
    "workspace.liveDirect": {
      label: "Distribution directe en temps réel",
      description: "Achemine les événements privés et les messages individuels vers les canaux des destinataires. Activez uniquement après la mise à niveau de tous les processus du cluster.",
    },
    "workspace.liveRouter": {
      label: "Index des abonnements en temps réel",
      description: "Chemin du fichier ows_live.wasm de confiance. Laissez vide pour analyser les abonnements dans le processus API.",
    },
    "workspace.configFile": {
      label: "Fichier de déploiement",
      description: "Fichier JSON des paramètres par clé, lu avant les variables d’environnement qui ont priorité.",
    },
    "workspace.coversUrl": {
      label: "Adresse du service de couvertures",
      description: "Service facultatif qui crée les couvertures à partir du contenu enregistré et produit des images pour les programmes.",
    },
    "workspace.coversDebounceSeconds": {
      label: "Délai de mise à jour de la couverture (secondes)",
      description: "Secondes d’inactivité après des modifications continues avant de recréer la couverture existante en arrière-plan (0 à 300).",
    },
    "workspace.data": {
      label: "Répertoire des données",
      description: "Emplacement des fichiers importés et convertis sur le serveur, ainsi que des bases de données si SQLite est utilisé.",
    },
    "workspace.dataSync.sqliteDirs": {
      label: "Répertoires de synchronisation SQLite",
      description: "Liste facultative des répertoires autorisés pour les connexions de synchronisation SQLite de l’organisation et des services. Le répertoire des données de l’espace est toujours interdit.",
    },
    "workspace.database": {
      label: "Base de données",
      description: "Base de données qui contient les données de l’espace de travail.",
      options: { "sqlite": "SQLite", "postgres": "PostgreSQL" },
    },
    "workspace.ocrPort": {
      label: "Port OCR local",
      description: "Le service OCR facultatif écoute sur ce port à l’adresse de bouclage de cette machine.",
    },
    "workspace.ocrRegion": {
      label: "Région du service OCR local",
      description: "Région où le service local traite les images importées et les pages numérisées.",
    },
    "workspace.searchEngine": {
      label: "Recherche par mots-clés",
      description: "Utilisez l’index Tantivy intégré, interrogez directement la base de données ou envoyez les requêtes à des nœuds de recherche dédiés.",
      options: { "tantivy": "Index Tantivy intégré", "database": "Base de données de l’espace de travail", "replicas": "Nœuds de recherche dédiés" },
    },
    "workspace.databaseFailoverWait": {
      label: "Délai d’attente du basculement",
      description: "Secondes d’attente du serveur principal PostgreSQL lors d’un basculement avant que l’appel soit refusé avec possibilité de réessayer.",
    },
    "workspace.databasePool": {
      label: "Connexions PostgreSQL",
      description: "Nombre maximal de connexions PostgreSQL conservées par processus.",
    },
    "workspace.databaseReplicaUrl": {
      label: "Adresse du réplica PostgreSQL",
      description: "Adresse du réplica de lecture PostgreSQL pour les rapports et autres lectures tolérant un léger décalage. Elle contient un mot de passe.",
    },
    "workspace.databaseUrl": {
      label: "Adresse PostgreSQL",
      description: "Adresse de la base de données PostgreSQL. Elle contient un mot de passe.",
    },
    "workspace.feedbackIssueToken": {
      label: "Jeton des tickets de retour",
      description: "Jeton Bearer facultatif envoyé à WORKSPACE_FEEDBACK_ISSUE_URL lors de la copie des retours produit. Jamais journalisé ni renvoyé aux clients.",
    },
    "workspace.feedbackIssueUrl": {
      label: "Webhook des tickets de retour",
      description: "Webhook HTTP ou HTTPS facultatif recevant des résumés des retours produit sans données sensibles. Tous les envois sont conservés localement même sans webhook.",
    },
    "workspace.drainSeconds": {
      label: "Délai avant arrêt",
      description: "Secondes accordées à un processus en cours d’arrêt pour finir les requêtes et tâches avant de rendre les tâches restantes aux autres processus de traitement.",
    },
    "workspace.embedOrigins": {
      label: "Origines des portails d’intégration",
      description: "Origines HTTPS exactes autorisées à intégrer le sélecteur et l’éditeur de l’organisation. En développement local, une origine HTTP de bouclage est admise.",
    },
    "workspace.events.storageDays": {
      label: "Conservation de l’activité professionnelle",
      description: "Définit l’historique du tableau de bord et la durée de vie des événements distribués. Réduire la durée supprime définitivement les anciens événements au prochain nettoyage. La prolonger ne les restaure pas. L’audit et la relecture des abonnements ont leurs propres règles.",
      options: { "30": "30 jours", "90": "90 jours", "180": "180 jours", "365": "365 jours" },
    },
    "workspace.events.retentionDays": {
      label: "Durée de relecture des événements",
      description: "Nombre de jours pendant lesquels une application ou un administrateur peut relire les événements de l’organisation à partir d’un curseur pour récupérer ceux manqués par un abonnement.",
    },
    "workspace.gateway.tlsCertificate": {
      label: "Certificat de la passerelle",
      description: "Fichier PEM du certificat TLS de la passerelle. Sans certificat ni clé, utilisez HTTP en clair derrière un service assurant TLS.",
    },
    "workspace.gateway.tlsKey": {
      label: "Clé de la passerelle",
      description: "Fichier PEM de la clé privée de la passerelle.",
    },
    "workspace.journal": {
      label: "Journal des révocations",
      description: "Chaque révocation et sa trace d’audit sont aussitôt copiées hors machine dans un dossier d’un autre volume, syslog://host:514 ou s3://bucket/prefix. La restauration réapplique les révocations postérieures à la sauvegarde. Obligatoire en entreprise.",
    },
    "workspace.log": {
      label: "Format des journaux",
      description: "Le format text produit des lignes lisibles. Le format json fournit au collecteur un objet par ligne avec heure, niveau, message, machine, rôles et ID de requête.",
      options: { "json": "JSON", "text": "Texte" },
    },
    "workspace.logLevel": {
      label: "Niveau de journalisation",
      description: "Niveau minimal conservé dans le journal (error, warn, info, debug).",
      options: { "error": "Erreur", "warn": "Avertissement", "info": "Information", "debug": "Débogage" },
    },
    "workspace.mailBackupDir": {
      label: "Répertoire d’archivage du courrier",
      description: "Répertoire d’archives ou de sauvegarde du courrier facultatif, inclus dans les sauvegardes en ligne et restauré avec les données de l’espace.",
    },
    "workspace.mcpAdministration": {
      label: "Administration via MCP",
      description: "Autorise les applications habilitées à gérer par MCP les paramètres de l’organisation, ses membres et les droits des applications. Si désactivé, aucune fonction d’administration n’est proposée aux clients MCP.",
    },
    "workspace.metrics": {
      label: "Métriques Prometheus",
      description: "Adresse host:port de l’interface dédiée qui répond à Prometheus sur /metrics, par exemple 127.0.0.1:9464. Inaccessible depuis le point d’entrée. Désactivé par défaut.",
    },
    "workspace.modelProxies": {
      label: "Profils de proxy des modèles",
      description: "Table JSON associant les noms des proxys de modèles autorisés à des URL HTTP, HTTPS ou SOCKS5. Les identifiants restent sur le serveur.",
    },
    "workspace.metricsToken": {
      label: "Jeton des métriques",
      description: "Jeton Bearer transmis par Prometheus pour lire les métriques. Sans jeton, toute personne pouvant joindre l’interface peut les lire.",
    },
    "workspace.modules": {
      label: "Modules",
      description: "Modules chargés par ce serveur. Sans valeur, tous sont chargés. Avec none, aucun.",
    },
    "workspace.nativeMail.clamavAddr": {
      label: "Adresse de ClamAV",
      description: "Adresse TCP ou socket facultative du service auxiliaire ClamAV utilisé par `open-workspace-mail`.",
    },
    "workspace.nativeMail.endpoint": {
      label: "Point de terminaison de la messagerie native",
      description: "Adresse de connexion de l’espace à `open-workspace-mail` (`unix:///...`, `http://...`, `https://...`).",
    },
    "workspace.nativeMail.engine": {
      label: "Moteur de messagerie",
      description: "Moteur de messagerie auto-hébergé `native` (`open-workspace-mail`).",
      options: { "native": "Moteur natif" },
    },
    "workspace.nativeMail.gatewayUrl": {
      label: "URL de rappel de la passerelle de messagerie native",
      description: "URL de base utilisée par `open-workspace-mail` pour les rappels vers `/internal/mail-gateway/v1/*`.",
    },
    "workspace.nativeMail.imapBind": {
      label: "Adresse d’écoute IMAP du courrier",
      description: "Adresse d’écoute de `open-workspace-mail` pour les connexions IMAP.",
    },
    "workspace.nativeMail.internalSecret": {
      label: "Secret interne de la messagerie native",
      description: "Secret Bearer partagé entre le serveur API et `open-workspace-mail`.",
    },
    "workspace.nativeMail.proxyProtocol": {
      label: "Protocole PROXY du courrier",
      description: "Indique si `open-workspace-mail` attend des en-têtes du protocole HAProxy PROXY sur les interfaces d’écoute externes.",
    },
    "workspace.nativeMail.rspamdFailMode": {
      label: "En cas de panne de Rspamd",
      description: "Traitement du courrier lorsque le service auxiliaire facultatif Rspamd est inaccessible.",
      options: { "open": "Accepter", "closed": "Refuser" },
    },
    "workspace.nativeMail.rspamdUrl": {
      label: "Adresse de Rspamd",
      description: "URL facultative du service auxiliaire Rspamd utilisé par `open-workspace-mail`.",
    },
    "workspace.nativeMail.smtpBind": {
      label: "Adresse d’écoute SMTP entrante",
      description: "Adresse sur laquelle `open-workspace-mail` reçoit les messages SMTP entrants.",
    },
    "workspace.nativeMail.submissionBind": {
      label: "Adresse d’écoute pour la soumission de messages",
      description: "Adresse d’écoute de `open-workspace-mail` pour l’envoi SMTP authentifié.",
    },
    "workspace.nativeMail.testPeerAddr": {
      label: "Adresse du pair de test de messagerie",
      description: "Remplace l’adresse du pair en mode test pour simuler une livraison distante. Boucle locale uniquement.",
    },
    "workspace.nativeMail.tlsCert": {
      label: "Certificat TLS de messagerie",
      description: "Chemin du certificat TLS au format PEM utilisé par les interfaces d’écoute de `open-workspace-mail`.",
    },
    "workspace.nativeMail.tlsKey": {
      label: "Clé privée TLS de messagerie",
      description: "Chemin de la clé privée TLS au format PEM utilisée par les interfaces d’écoute de `open-workspace-mail`.",
    },
    "workspace.oidc.clientId": {
      label: "ID client",
      description: "ID de l’espace de travail chez le fournisseur.",
    },
    "workspace.oidc.clientSecret": {
      label: "Secret client",
      description: "Secret de l’espace de travail chez le fournisseur.",
    },
    "workspace.oidc.domains": {
      label: "Domaines autorisés",
      description: "Seules les personnes ayant une adresse e-mail vérifiée sur l’un de ces domaines peuvent se connecter.",
    },
    "workspace.oidc.issuer": {
      label: "Fournisseur OpenID Connect",
      description: "Fournisseur d’identité utilisé pour la connexion.",
    },
    "workspace.oidc.name": {
      label: "Nom du fournisseur",
      description: "Nom du fournisseur affiché sur le bouton de connexion.",
    },
    "workspace.renderPage": {
      label: "Page de rendu",
      description: "Page compilée qui génère les couvertures des fichiers.",
    },
    "workspace.requestLifeDays": {
      label: "Durée de validité des demandes",
      description: "Jours d’attente d’une décision pour une autorisation, une confirmation, un accès ou une exception avant transfert aux décideurs suivants ou expiration. Indépendant de la durée demandée (AGP-032).",
    },
    "workspace.roles": {
      label: "Rôles",
      description: "Combinez api, collab, worker ou exécutez un seul rôle parmi gateway, live, search, exchange. Le nœud exchange dédié gère les imports et exports Office. Par défaut, les rôles choisis à l’entrée dans le cluster ou les trois premiers sont utilisés. Réglez avec ows start --roles.",
    },
    "workspace.s3.accessKeyId": {
      label: "ID de clé d’accès",
      description: "ID de la clé d’accès au stockage. Si absent, les identifiants détectés par les outils AWS sont utilisés.",
    },
    "workspace.s3.bucket": {
      label: "Compartiment",
      description: "Compartiment existant où stocker le contenu des fichiers.",
    },
    "workspace.s3.endpoint": {
      label: "Adresse du stockage d’objets",
      description: "Adresse du stockage compatible S3, par exemple http://seaweedfs:8333. Laissez vide pour Amazon S3.",
    },
    "workspace.s3.pathStyle": {
      label: "Compartiment dans le chemin",
      description: "Place le nom du compartiment dans le chemin de l’URL. Activé par défaut si une adresse de stockage est fournie.",
    },
    "workspace.s3.prefix": {
      label: "Préfixe de clé",
      description: "Ajouté devant chaque clé écrite par l’espace de travail pour permettre le partage du compartiment.",
    },
    "workspace.s3.region": {
      label: "Région du stockage d’objets",
      description: "Région où se trouve le compartiment.",
    },
    "workspace.s3.secretAccessKey": {
      label: "Clé d’accès secrète",
      description: "Composant secret de cette paire de clés d’accès.",
    },
    "workspace.secretKey": {
      label: "Clé secrète",
      description: "Clé de 32 octets encodée en Base64 pour chiffrer les secrets. À défaut, le serveur en conserve une dans le répertoire des données.",
    },
    "workspace.service.lanHttps": {
      label: "HTTPS sur le réseau local",
      description: "Démarre le service système installé avec son écouteur HTTPS sur l’adresse IPv4 privée enregistrée.",
    },
    "workspace.servicesOff": {
      label: "Services désactivés",
      description: "Indiquez les services désactivés par ID de module, par exemple chat. Leurs fonctions sont bloquées, leurs applications retirées du lanceur et leurs tâches arrêtées. La vue d’ensemble de la console indique les services indispensables qui ne peuvent pas être désactivés.",
    },
    "workspace.startPage": {
      label: "Page de démarrage",
      description: "ID de l’application à ouvrir après connexion (drive, chat, mail, calendar, tasks, meet, sites) ou company pour l’accueil de l’entreprise. Par défaut, cet accueil s’ouvre s’il est défini et publié avec sites.home.landing activé, sinon Drive.",
    },
    "workspace.startPage.personal": {
      label: "Autoriser les membres à choisir leur page de démarrage",
      description: "Permet de choisir sa page de démarrage dans Paramètres › Général. Si désactivé, celle de l’organisation ou du groupe s’applique à tous.",
    },
    "workspace.storage": {
      label: "Espace de stockage",
      description: "Conserve les fichiers dans le répertoire local des données ou dans un stockage d’objets compatible S3 partagé entre plusieurs machines.",
      options: { "local": "Stockage local", "s3": "Stockage d’objets S3" },
    },
    "workspace.testing": {
      label: "Tests",
      description: "Ajoute les fonctions requises pour les tests de bout en bout. Ne jamais activer dans un autre contexte.",
    },
    "workspace.trustedOrigins": {
      label: "Adresses de confiance de l’espace de travail",
      description: "Origines HTTP ou HTTPS supplémentaires exactes donnant accès à cet espace. Les liens et les rappels utilisent l’adresse principale.",
    },
    "workspace.trustedProxies": {
      label: "Proxys de confiance",
      description: "Adresses IP ou plages CIDR des proxys inverses dont l’en-tête X-Forwarded-Proto est fiable pour vérifier le chiffrement (par exemple 127.0.0.1, 10.0.0.0/8). Si vide, aucun en-tête transféré n’est accepté.",
    },
    "workspace.url": {
      label: "Adresse",
      description: "Adresse utilisée pour ouvrir l’espace de travail.",
    },
    "workspace.webRoot": {
      label: "Page Web",
      description: "Page compilée fournie aux navigateurs par le serveur. Sans elle, seule l’API est accessible.",
    },
    "workspace.webhooks.privateAddresses": {
      label: "Distribution vers des réseaux privés",
      description: "Autorise les abonnements externes et rappels vers les réseaux privés de l’entreprise (10.0.0.0/8, 172.16.0.0/12, 192.168.0.0/16, fc00::/7). Sinon, seul Internet public est accessible. Les adresses de bouclage et de liaison locale utilisées pour les métadonnées cloud sont toujours exclues.",
    },
    "workspace.worker": {
      label: "Processus de traitement",
      description: "Distribue les événements et exécute les tâches. Utilisez embedded avec l’API, off pour l’API seule ou only pour le traitement seul. Les processus partagent les files.",
      options: { "embedded": "Dans le même processus que l’API", "off": "API seule", "only": "Traitement seul" },
    },
    "workspace.workerInterval": {
      label: "Intervalle d’interrogation du processus de traitement",
      description: "Intervalle en millisecondes entre les recherches de tâches en l’absence de notification.",
    },
  },
  "de-DE": {
    "workspace.phoneBinary": {
      label: "Programmdatei des Telefondienstes",
      description: "Optionaler Pfad zur Programmdatei des nativen Dienstes OWS Phone.",
    },
    "workspace.phoneSipBind": {
      label: "SIP-Lauschadresse",
      description: "Lokale UDP-Adresse und Port für vertrauenswürdige SIP-Verbindungen.",
    },
    "workspace.phoneTlsBind": {
      label: "Sichere SIP-Lauschadresse",
      description: "Optionale lokale Adresse und Port für eingehende SIP-Verbindungen über TLS.",
    },
    "workspace.phoneTlsCert": {
      label: "SIP-Zertifikat",
      description: "Pfad zur Zertifikatskette im PEM-Format für den sicheren SIP-Listener.",
    },
    "workspace.phoneTlsKey": {
      label: "Datei mit privatem SIP-Schlüssel",
      description: "Lokaler Pfad zum privaten Schlüssel im PEM-Format für den sicheren SIP-Listener.",
    },
    "workspace.phoneTlsCa": {
      label: "Vertrauenswürdige SIP-Zertifizierungsstellen",
      description: "Optionaler Pfad zum PEM-Bündel vertrauenswürdiger Zertifikate, das die Standard-Stammzertifikate ersetzt.",
    },
    "workspace.phonePublicIp": {
      label: "Öffentliche IP des Telefondienstes",
      description: "IP-Adresse, die den Telefonie-Gegenstellen mitgeteilt wird.",
    },
    "workspace.phoneHosts": {
      label: "SIP-Ziele",
      description: "Zulässige SIP-Hostnamen mit optionalen Portangaben, durch Kommas getrennt.",
    },
    "workspace.phoneSources": {
      label: "Netze für eingehende SIP-Verbindungen",
      description: "Vertrauenswürdige Signalisierungsnetze in CIDR-Notation, durch Kommas getrennt.",
    },
    "workspace.phoneMedia": {
      label: "Mediennetze für Telefonie",
      description: "Zulässige RTP-Netze in CIDR-Notation, durch Kommas getrennt.",
    },
    "workspace.phonePorts": {
      label: "UDP-Ports für Telefonie",
      description: "Optionaler Bereich der UDP-Ports für Medien. Trenne die erste und letzte Portnummer durch einen Bindestrich.",
    },
    "workspace.androidApps": {
      label: "Android-Apps",
      description: "Android-Apps, die Links zum Arbeitsbereich öffnen. Paketname und SHA-256-Fingerabdruck des Signaturzertifikats angeben, etwa com.example.workspace@AB:CD:….",
    },
    "workspace.appleApps": {
      label: "iOS-Apps",
      description: "iOS-Apps, die Links zum Arbeitsbereich öffnen. Jeweils Team-ID und Bundle-ID angeben, etwa ABCDE12345.com.example.workspace.",
    },
    "workspace.auth": {
      label: "Anmeldeverfahren",
      description: "local für einen persönlichen Arbeitsbereich, oidc für die Anmeldung über den Identitätsanbieter der Firma oder accounts für vom Arbeitsbereich verwaltete Konten.",
      options: { "local": "Persönlicher Arbeitsbereich", "oidc": "Unternehmensanmeldung (OIDC)", "accounts": "Arbeitsbereichskonten" },
    },
    "workspace.brand.color": {
      label: "Markenfarbe",
      description: "Hauptfarbe der Organisation als #rrggbb. Hellere und dunklere Abstufungen werden berechnet. Ist Text in oder auf der Farbe schlecht lesbar, wird sie abgelehnt und der gemessene Kontrast angezeigt (4.5:1, WCAG 2.2). Ohne Angabe bleibt die ursprüngliche Farbe.",
    },
    "workspace.brand.font": {
      label: "Schriftart",
      description: "default behält die Oberflächenschrift, system nutzt die Geräteschrift und serif eine lokale Serifenschrift. Schriften werden nie von anderen Websites geladen.",
      options: { "default": "Standard der Oberfläche", "system": "Geräteschrift", "serif": "Serifenschrift" },
    },
    "workspace.brand.imageHeight": {
      label: "Maximale Höhe für Markenbilder",
      description: "Maximale Höhe des Logos oder Symbols in Pixeln. Standardmäßig 132 wie bei der Anzeige eigener Logos in Google Workspace.",
    },
    "workspace.brand.imageKilobytes": {
      label: "Maximale Dateigröße für Markenbilder",
      description: "Höchstgröße von Logo oder Symbol in KB. Standardmäßig 10 wie bei Organisationslogos in Microsoft 365. Google Workspace veröffentlicht keinen Grenzwert.",
    },
    "workspace.brand.imageWidth": {
      label: "Maximale Breite für Markenbilder",
      description: "Maximale Breite des Logos oder Symbols in Pixeln. Standardmäßig 320 wie bei der Anzeige eigener Logos in Google Workspace.",
    },
    "workspace.brand.sharedLogo": {
      label: "Logo für das helle Design",
      description: "Standardlogo für Browsertabs, Anmeldeseiten, Kopfzeilen und kleine Symbole. Die gemeinsamen Logos der Standardorganisation sind öffentlich.",
    },
    "workspace.brand.sharedLogoDark": {
      label: "Logo für das dunkle Design",
      description: "Gemeinsames Logo für den dunklen Modus. Ein einzelnes Logo gilt für beide Designs. Die gemeinsamen Logos der Standardorganisation sind öffentlich.",
    },
    "workspace.brand.logoDark": {
      label: "Kopfzeilenlogo für das dunkle Design",
      description: "Kopfzeilenlogo im dunklen Design. Standardmäßig gilt das normale Logo.",
    },
    "workspace.brand.markDark": {
      label: "Kompaktes Logo für das dunkle Design",
      description: "Kleines Symbol im dunklen Design. Standardmäßig gilt das normale Symbol.",
    },
    "workspace.brand.favicon": {
      label: "Symbol für den Browser-Tab",
      description: "Symbol der Browsertabs. Die Einstellung der Standardorganisation gilt auch für die öffentliche Anmeldeseite.",
    },
    "workspace.brand.signInLogo": {
      label: "Logo für die Anmeldung",
      description: "Logo auf Einstiegsseiten. Die Einstellung der Standardorganisation gilt auch für die öffentliche Anmeldeseite.",
    },
    "workspace.brand.signInLogoDark": {
      label: "Anmeldelogo für das dunkle Design",
      description: "Logo auf Einstiegsseiten im dunklen Modus. Die Einstellung der Standardorganisation gilt auch für die öffentliche Anmeldeseite.",
    },
    "workspace.brand.productName": {
      label: "Produktname",
      description: "Produktname in Seitentiteln und auf Einstiegsseiten. Die Einstellung der Standardorganisation gilt auch für die öffentliche Anmeldeseite.",
    },
    "workspace.brand.logo": {
      label: "Logo für die Kopfzeile",
      description: "Organisationslogo neben dem Konto in jeder Kopfzeile. admin.brand.image.set speichert den Verweis auf eine Rastergrafik im Arbeitsbereich. Statische SVG werden in PNG umgewandelt. Die folgenden Grenzen gelten. Nicht per Umgebungsvariable einstellbar.",
    },
    "workspace.brand.mark": {
      label: "Kompaktes Logo",
      description: "Kleines, fast quadratisches Bild, wenn das Logo etwa im mobilen Kopfbereich nicht passt. Speicherung und Grenzen wie beim Logo.",
    },
    "workspace.brand.name": {
      label: "Markenname",
      description: "Organisationsname neben dem Logo oder an dessen Stelle, wenn es fehlt. Höchstens 200 Zeichen. Ohne Angabe erscheinen nur die Namen des Arbeitsbereichs.",
    },
    "workspace.brand.navigation": {
      label: "Navigationslinks",
      description: "Bis zu 12 Links für den App-Starter in der gewünschten Reihenfolge. Beschriftung und Adresse mit einem senkrechten Strich trennen (Intranet|https://intranet.example). Möglich sind Arbeitsbereichsseiten (#/…) oder https-Adressen.",
    },
    "workspace.brand.shape": {
      label: "Eckenform",
      description: "default behält die Ecken der Oberfläche, soft rundet alle leicht ab und square lässt sie eckig. Personenbilder bleiben rund.",
      options: { "default": "Standard der Oberfläche", "soft": "Leicht abgerundet", "square": "Rechtwinklig" },
    },
    "workspace.desktopPackages": {
      label: "Desktop-App",
      description: "Ordner mit desktop.json, der zugehörigen Signatur und den Installationspaketen der Desktop-App, wenn der Arbeitsbereich sie selbst bereitstellt. Ohne ihn wird die zu dieser Version passende App dort bezogen, wo das Projekt sie veröffentlicht.",
    },
    "workspace.interface.pack": {
      label: "Oberflächenpaket",
      description: "Layout und Gestaltung für die gesamte Organisation (etwa google oder slack). Gruppen und Einzelpersonen können sie nicht ändern, damit alle im gleichen Layout arbeiten.",
    },
    "workspace.interface.theme": {
      label: "Erscheinungsbild",
      description: "Persönliches Farbschema. system folgt dem Gerät, light bleibt hell und dark bleibt dunkel.",
      options: { "system": "Systemeinstellung", "light": "Hell", "dark": "Dunkel" },
    },
    "workspace.interface.palette": {
      label: "Farbpalette",
      description: "Farbpalette des aktiven Oberflächenpakets (etwa blue, slate, emerald, plum). Administratoren können den Standard festlegen und für Mitglieder sperren.",
    },
    "workspace.interface.layout": {
      label: "Persönliches Oberflächenlayout",
      description: "Persönliche Layouteinstellungen als JSON je Paket-ID, etwa in der Navigationsleiste angeheftete oder gelöste Apps.",
    },
    "workspace.bus": {
      label: "Nachrichtenbus",
      description: "Einzelrechner nutzen standardmäßig den Arbeitsspeicher. Im Cluster eine gemeinsame Redis- oder kompatible Valkey-Adresse mit redis:// oder rediss:// nutzen. Knoten durch Kommas trennen. Die Adresse kann ein Passwort enthalten.",
    },
    "workspace.chatBatchReads": {
      label: "Lesemarkierungen im Chat bündeln",
      description: "Experimentelle Funktion, die unabhängige Lesemarkierungen in einer PostgreSQL-Transaktion zusammenfasst.",
    },
    "workspace.chatWriters": {
      label: "Schreibprozesse für den Chat",
      description: "Anzahl der API-Prozesse, auf die Schreibvorgänge je Unterhaltung per konsistentem Hashing verteilt werden. Mit bevorzugtem Knoten standardmäßig einer, sonst regulärer Wechsel.",
    },
    "workspace.chatWriterNode": {
      label: "Bevorzugter Chat-Schreibknoten",
      description: "ID des bevorzugten Clusterknotens für Schreibvorgänge in Unterhaltungen. Bei Ausfall nutzt das Gateway andere bereite API-Prozesse.",
    },
    "workspace.liveDedicated": {
      label: "Dedizierte Echtzeitprozesse",
      description: "WebSocket-Verbindungen erfordern eigene Echtzeitprozesse. Kein Ausweichen auf API-Prozesse.",
    },
    "workspace.liveDirect": {
      label: "Direkte Echtzeitzustellung",
      description: "Private Ereignisse und Direktnachrichten an Empfängerkanäle leiten. Erst nach dem Upgrade aller Clusterprozesse aktivieren.",
    },
    "workspace.liveRouter": {
      label: "Index der Echtzeitabonnements",
      description: "Pfad zur vertrauenswürdigen Datei ows_live.wasm. Leer lassen, um Abonnements im API-Prozess zu durchsuchen.",
    },
    "workspace.configFile": {
      label: "Bereitstellungsdatei",
      description: "JSON-Datei mit Einstellungen nach Schlüssel. Sie wird zuerst gelesen und durch Umgebungsvariablen überschrieben.",
    },
    "workspace.coversUrl": {
      label: "Adresse des Titelbilddienstes",
      description: "Optionaler Dienst für Titelbilder aus gespeicherten Inhalten und Bilddateien für Programme.",
    },
    "workspace.coversDebounceSeconds": {
      label: "Wartezeit bis zur Aktualisierung des Titelbilds (Sekunden)",
      description: "Sekunden nach der letzten Änderung bis zur Neuberechnung des vorhandenen Titelbilds im Hintergrund (0 bis 300).",
    },
    "workspace.data": {
      label: "Datenverzeichnis",
      description: "Speicherort für hochgeladene und konvertierte Dateien sowie bei SQLite für die Datenbanken des Servers.",
    },
    "workspace.dataSync.sqliteDirs": {
      label: "Verzeichnisse für die SQLite-Datensynchronisierung",
      description: "Optionale Liste erlaubter Verzeichnisse für die SQLite-Synchronisierung der Organisation und ihrer Abteilungen. Das Datenverzeichnis des Arbeitsbereichs bleibt immer gesperrt.",
    },
    "workspace.database": {
      label: "Datenbank",
      description: "Datenbank für die Daten des Arbeitsbereichs.",
      options: { "sqlite": "SQLite", "postgres": "PostgreSQL" },
    },
    "workspace.ocrPort": {
      label: "Lokaler OCR-Port",
      description: "Der optionale OCR-Dienst lauscht an diesem Port der lokalen Loopback-Adresse.",
    },
    "workspace.ocrRegion": {
      label: "Region des lokalen OCR-Dienstes",
      description: "Region, in der der lokale Dienst hochgeladene Bilder und gescannte Seiten verarbeitet.",
    },
    "workspace.searchEngine": {
      label: "Stichwortsuche",
      description: "Den integrierten Tantivy-Index nutzen, die Datenbank direkt durchsuchen oder Anfragen an eigene Suchknoten senden.",
      options: { "tantivy": "Integrierter Tantivy-Index", "database": "Arbeitsbereichsdatenbank", "replicas": "Dedizierte Suchknoten" },
    },
    "workspace.databaseFailoverWait": {
      label: "Wartezeit bei Ausfallsicherung",
      description: "Wartezeit in Sekunden auf den primären PostgreSQL-Server beim Failover. Danach wird der Aufruf mit Wiederholungsmöglichkeit abgelehnt.",
    },
    "workspace.databasePool": {
      label: "PostgreSQL-Verbindungen",
      description: "Maximale Anzahl offener PostgreSQL-Verbindungen pro Prozess.",
    },
    "workspace.databaseReplicaUrl": {
      label: "Adresse des PostgreSQL-Replikats",
      description: "Adresse des PostgreSQL-Lesereplikats für Berichte und andere Abfragen, die leichte Verzögerungen zulassen. Sie enthält ein Passwort.",
    },
    "workspace.databaseUrl": {
      label: "PostgreSQL-Adresse",
      description: "Adresse der PostgreSQL-Datenbank. Sie enthält ein Passwort.",
    },
    "workspace.feedbackIssueToken": {
      label: "Token für Feedback-Tickets",
      description: "Optionales Bearer-Token für WORKSPACE_FEEDBACK_ISSUE_URL beim Spiegeln des Produktfeedbacks. Wird nie protokolliert oder an Clients zurückgegeben.",
    },
    "workspace.feedbackIssueUrl": {
      label: "Webhook für Feedback-Tickets",
      description: "Optionaler HTTP- oder HTTPS-Webhook für von sensiblen Daten bereinigte Zusammenfassungen des Produktfeedbacks. Alle Meldungen werden auch ohne Webhook lokal gespeichert.",
    },
    "workspace.drainSeconds": {
      label: "Wartezeit beim Beenden",
      description: "Sekunden, die ein Prozess beim Beenden auf laufende Anfragen und Aufgaben wartet, bevor er übrige Aufgaben an andere Hintergrundprozesse abgibt.",
    },
    "workspace.embedOrigins": {
      label: "Ursprünge für eingebettete Portale",
      description: "Exakte HTTPS-Ursprünge, die Dateiauswahl und Editor der Organisation einbetten dürfen. Lokale Entwicklungsserver dürfen HTTP über Loopback nutzen.",
    },
    "workspace.events.storageDays": {
      label: "Aufbewahrung der Arbeitsaktivitäten",
      description: "Bestimmt den Verlauf in der Arbeitsübersicht und die Aufbewahrung zugestellter Ereignisse. Eine Verkürzung löscht ältere Ereignisse bei der nächsten Bereinigung endgültig. Eine Verlängerung stellt sie nicht wieder her. Für Prüfprotokolle und die Wiedergabe von Abonnements gelten eigene Regeln.",
      options: { "30": "30 Tage", "90": "90 Tage", "180": "180 Tage", "365": "365 Tage" },
    },
    "workspace.events.retentionDays": {
      label: "Abruffrist für vergangene Ereignisse",
      description: "Tage, in denen Apps oder Administratoren verpasste Organisationsereignisse eines Abonnements ab einem Cursor erneut abrufen können.",
    },
    "workspace.gateway.tlsCertificate": {
      label: "Gateway-Zertifikat",
      description: "PEM-Datei des TLS-Zertifikats des Gateways. Ohne Zertifikat und Schlüssel wird unverschlüsseltes HTTP hinter einem TLS-Dienst verwendet.",
    },
    "workspace.gateway.tlsKey": {
      label: "Gateway-Schlüssel",
      description: "PEM-Datei mit dem privaten Schlüssel des Gateways.",
    },
    "workspace.journal": {
      label: "Widerrufsprotokoll",
      description: "Jeder Widerruf und sein Prüfprotokoll werden sofort extern in einem Verzeichnis auf einem anderen Volume, unter syslog://host:514 oder s3://bucket/prefix gespeichert. Beim Wiederherstellen werden neuere Widerrufe als die Sicherung erneut angewendet. Für Unternehmensinstallationen erforderlich.",
    },
    "workspace.log": {
      label: "Protokollformat",
      description: "text erzeugt lesbare Zeilen. json schreibt für die Protokollsammlung ein Objekt je Zeile mit Zeit, Stufe, Meldung, Rechner, Rollen und Anfrage-ID.",
      options: { "json": "JSON", "text": "Text" },
    },
    "workspace.logLevel": {
      label: "Protokollstufe",
      description: "Niedrigste protokollierte Stufe (error, warn, info, debug).",
      options: { "error": "Fehler", "warn": "Warnung", "info": "Information", "debug": "Fehlersuche" },
    },
    "workspace.mailBackupDir": {
      label: "Verzeichnis des E-Mail-Archivs",
      description: "Optionales E-Mail-Archiv- oder Sicherungsverzeichnis für Online-Sicherungen und die gemeinsame Wiederherstellung mit den Arbeitsbereichsdaten.",
    },
    "workspace.mcpAdministration": {
      label: "Verwaltung über MCP",
      description: "Berechtigte Apps dürfen über MCP Organisationseinstellungen, Mitglieder und App-Rechte ändern. Bei Deaktivierung stehen MCP-Clients keine Verwaltungsfunktionen zur Verfügung.",
    },
    "workspace.metrics": {
      label: "Prometheus-Metriken",
      description: "Adresse host:port des eigenen Listeners für Prometheus unter /metrics, etwa 127.0.0.1:9464. Über den Eingang nicht erreichbar. Standardmäßig aus.",
    },
    "workspace.modelProxies": {
      label: "Proxyprofile für Modelle",
      description: "JSON-Zuordnung genehmigter Modellproxy-Namen zu HTTP-, HTTPS- oder SOCKS5-URLs. Zugangsdaten verbleiben auf dem Server.",
    },
    "workspace.metricsToken": {
      label: "Metrik-Token",
      description: "Bearer-Token, mit dem Prometheus Metriken liest. Ohne Token können alle mit Zugriff auf den Listener die Metriken lesen.",
    },
    "workspace.modules": {
      label: "Module",
      description: "Module, die der Server lädt. Ohne Angabe alle, mit none keine.",
    },
    "workspace.nativeMail.clamavAddr": {
      label: "ClamAV-Adresse",
      description: "Optionale TCP- oder Socket-Adresse des ClamAV-Begleitdienstes für `open-workspace-mail`.",
    },
    "workspace.nativeMail.endpoint": {
      label: "Endpunkt des nativen Maildienstes",
      description: "Adresse für den Zugriff des Arbeitsbereichs auf `open-workspace-mail` (`unix:///...`, `http://...`, `https://...`).",
    },
    "workspace.nativeMail.engine": {
      label: "E-Mail-Engine",
      description: "Selbst gehostete E-Mail-Engine `native` (`open-workspace-mail`).",
      options: { "native": "Native Engine" },
    },
    "workspace.nativeMail.gatewayUrl": {
      label: "Rückruf-URL des nativen Mailgateways",
      description: "Basis-URL für Rückrufe von `open-workspace-mail` an `/internal/mail-gateway/v1/*`.",
    },
    "workspace.nativeMail.imapBind": {
      label: "IMAP-Lauschadresse für E-Mail",
      description: "Adresse, an der `open-workspace-mail` auf IMAP-Verbindungen wartet.",
    },
    "workspace.nativeMail.internalSecret": {
      label: "Internes Geheimnis des nativen Maildienstes",
      description: "Gemeinsames Bearer-Geheimnis von API-Server und `open-workspace-mail`.",
    },
    "workspace.nativeMail.proxyProtocol": {
      label: "PROXY-Protokoll für E-Mail",
      description: "Legt fest, ob `open-workspace-mail` an externen Listenern Header des HAProxy PROXY-Protokolls erwartet.",
    },
    "workspace.nativeMail.rspamdFailMode": {
      label: "Verhalten bei Rspamd-Ausfall",
      description: "Umgang mit E-Mails, wenn der optionale Rspamd-Begleitdienst nicht erreichbar ist.",
      options: { "open": "Zulassen", "closed": "Ablehnen" },
    },
    "workspace.nativeMail.rspamdUrl": {
      label: "Rspamd-Adresse",
      description: "Optionale URL des Rspamd-Begleitdienstes für `open-workspace-mail`.",
    },
    "workspace.nativeMail.smtpBind": {
      label: "Lauschadresse für eingehendes SMTP",
      description: "Adresse, an der `open-workspace-mail` eingehende SMTP-Nachrichten annimmt.",
    },
    "workspace.nativeMail.submissionBind": {
      label: "Lauschadresse für die E-Mail-Einlieferung",
      description: "Adresse für die authentifizierte SMTP-Einlieferung bei `open-workspace-mail`.",
    },
    "workspace.nativeMail.testPeerAddr": {
      label: "Gegenstellenadresse für E-Mail-Tests",
      description: "Überschreibt im Testmodus die Gegenstelle zur Simulation einer externen Zustellung. Nur Loopback-Adressen.",
    },
    "workspace.nativeMail.tlsCert": {
      label: "TLS-Zertifikat für E-Mail",
      description: "Pfad zum TLS-Zertifikat im PEM-Format für die Listener von `open-workspace-mail`.",
    },
    "workspace.nativeMail.tlsKey": {
      label: "Privater TLS-Schlüssel für E-Mail",
      description: "Pfad zum privaten TLS-Schlüssel im PEM-Format für die Listener von `open-workspace-mail`.",
    },
    "workspace.oidc.clientId": {
      label: "Client-ID",
      description: "ID des Arbeitsbereichs beim Anbieter.",
    },
    "workspace.oidc.clientSecret": {
      label: "Clientschlüssel",
      description: "Geheimer Schlüssel des Arbeitsbereichs beim Anbieter.",
    },
    "workspace.oidc.domains": {
      label: "Zugelassene Domains",
      description: "Nur Personen mit bestätigter E-Mail-Adresse einer dieser Domains können sich anmelden.",
    },
    "workspace.oidc.issuer": {
      label: "OpenID Connect-Anbieter",
      description: "Identitätsanbieter für die Anmeldung.",
    },
    "workspace.oidc.name": {
      label: "Anbietername",
      description: "Anbietername auf der Anmeldeschaltfläche.",
    },
    "workspace.renderPage": {
      label: "Renderseite",
      description: "Erstellte Seite zum Zeichnen der Dateititelbilder.",
    },
    "workspace.requestLifeDays": {
      label: "Gültigkeitsdauer von Anträgen",
      description: "Tage bis zur Weitergabe eines Antrags auf Berechtigung, Bestätigung, Zugriff oder Ausnahme an die nächsten Entscheider oder bis zum Verfall. Unabhängig von der beantragten Dauer (AGP-032).",
    },
    "workspace.roles": {
      label: "Rollen",
      description: "api, collab, worker beliebig kombinieren oder genau eine Rolle aus gateway, live, search, exchange ausführen. Der exchange-Knoten übernimmt Office-Importe und -Exporte. Standard sind die Rollen beim Clusterbeitritt oder die ersten drei. Einstellung über ows start --roles.",
    },
    "workspace.s3.accessKeyId": {
      label: "Zugriffsschlüssel-ID",
      description: "ID des Schlüssels für den Speicherzugriff. Ohne Angabe werden die von AWS-Tools gefundenen Zugangsdaten verwendet.",
    },
    "workspace.s3.bucket": {
      label: "Bucket",
      description: "Vorhandener Bucket für die Dateiinhalte.",
    },
    "workspace.s3.endpoint": {
      label: "Adresse des Objektspeichers",
      description: "Adresse des S3-kompatiblen Speichers, etwa http://seaweedfs:8333. Für Amazon S3 leer lassen.",
    },
    "workspace.s3.pathStyle": {
      label: "Bucket im Pfad",
      description: "Setzt den Bucket-Namen in den URL-Pfad. Bei angegebener Speicheradresse standardmäßig ein.",
    },
    "workspace.s3.prefix": {
      label: "Schlüsselpräfix",
      description: "Wird allen geschriebenen Schlüsseln vorangestellt, damit mehrere Arbeitsbereiche einen Bucket teilen können.",
    },
    "workspace.s3.region": {
      label: "Region des Objektspeichers",
      description: "Region, in der sich der Bucket befindet.",
    },
    "workspace.s3.secretAccessKey": {
      label: "Geheimer Zugriffsschlüssel",
      description: "Geheimer Teil dieses Zugriffsschlüsselpaars.",
    },
    "workspace.secretKey": {
      label: "Geheimer Schlüssel",
      description: "Base64-kodierter Schlüssel mit 32 Byte zum Verschlüsseln von Geheimnissen. Ohne Angabe speichert der Server einen im Datenverzeichnis.",
    },
    "workspace.service.lanHttps": {
      label: "HTTPS im lokalen Netzwerk",
      description: "Installierten Systemdienst mit HTTPS-Listener an der registrierten privaten IPv4-Adresse starten.",
    },
    "workspace.servicesOff": {
      label: "Deaktivierte Dienste",
      description: "Deaktivierte Dienste per Modul-ID wie chat angeben. Funktionen werden gesperrt, Apps aus dem Starter entfernt und Aufgaben angehalten. Die Admin-Übersicht nennt die für alle anderen nötigen Dienste, die nicht deaktiviert werden können.",
    },
    "workspace.startPage": {
      label: "Startseite",
      description: "App-ID für den Start nach der Anmeldung (drive, chat, mail, calendar, tasks, meet, sites) oder company für die Firmenstartseite. Ohne Angabe gilt die festgelegte und veröffentlichte Firmenstartseite bei aktivem sites.home.landing, sonst Drive.",
    },
    "workspace.startPage.personal": {
      label: "Mitglieder dürfen ihre Startseite selbst wählen",
      description: "Erlaubt die persönliche Startseitenwahl unter Einstellungen › Allgemein. Sonst gilt für alle die Startseite der Organisation oder Gruppe.",
    },
    "workspace.storage": {
      label: "Speicherplatz",
      description: "Dateiinhalte im lokalen Datenverzeichnis oder in einem von mehreren Rechnern genutzten S3-kompatiblen Objektspeicher ablegen.",
      options: { "local": "Lokaler Speicher", "s3": "S3-Objektspeicher" },
    },
    "workspace.testing": {
      label: "Testbetrieb",
      description: "Ergänzt die für End-to-End-Tests benötigten Funktionen. Niemals außerhalb dieser Tests aktivieren.",
    },
    "workspace.trustedOrigins": {
      label: "Vertrauenswürdige Arbeitsbereichsadressen",
      description: "Weitere genaue HTTP- oder HTTPS-Ursprünge für den Zugriff auf diesen Arbeitsbereich. Links und Rückrufe nutzen die Hauptadresse.",
    },
    "workspace.trustedProxies": {
      label: "Vertrauenswürdige Proxys",
      description: "IP-Adressen oder CIDR-Bereiche von Reverse-Proxys, deren X-Forwarded-Proto bei der Verschlüsselungsprüfung vertraut wird (etwa 127.0.0.1, 10.0.0.0/8). Leer sind keine weitergeleiteten Header vertrauenswürdig.",
    },
    "workspace.url": {
      label: "Adresse",
      description: "Adresse zum Öffnen des Arbeitsbereichs.",
    },
    "workspace.webRoot": {
      label: "Webseite",
      description: "Erstellte Seite, die der Server an Browser ausliefert. Ohne sie steht nur die API bereit.",
    },
    "workspace.webhooks.privateAddresses": {
      label: "Zustellung an private Netze",
      description: "Erlaubt externen Abonnements und Rückrufen die Zustellung an private Firmennetze (10.0.0.0/8, 172.16.0.0/12, 192.168.0.0/16, fc00::/7). Sonst ist nur das öffentliche Internet erreichbar. Loopback- und Link-Local-Adressen für Cloud-Metadaten sind stets gesperrt.",
    },
    "workspace.worker": {
      label: "Hintergrundprozess",
      description: "Stellt Ereignisse zu und führt Aufgaben aus. embedded läuft mit der API, off startet nur die API, only nur den Hintergrundprozess. Die Prozesse teilen sich die Warteschlangen.",
      options: { "embedded": "Im selben Prozess wie die API", "off": "Nur API", "only": "Nur Hintergrundprozess" },
    },
    "workspace.workerInterval": {
      label: "Abfrageintervall des Hintergrundprozesses",
      description: "Intervall in Millisekunden für die Suche nach Aufgaben ohne Benachrichtigung.",
    },
  },
  "es-ES": {
    "workspace.phoneBinary": {
      label: "Ejecutable del servicio telefónico",
      description: "Ruta opcional al ejecutable del servicio nativo OWS Phone.",
    },
    "workspace.phoneSipBind": {
      label: "Dirección de escucha SIP",
      description: "Dirección y puerto UDP locales para conexiones SIP de confianza.",
    },
    "workspace.phoneTlsBind": {
      label: "Dirección de escucha SIP segura",
      description: "Dirección y puerto locales opcionales para conexiones SIP entrantes a través de TLS.",
    },
    "workspace.phoneTlsCert": {
      label: "Certificado SIP",
      description: "Ruta de la cadena de certificados PEM para la escucha SIP segura.",
    },
    "workspace.phoneTlsKey": {
      label: "Archivo de clave privada SIP",
      description: "Ruta local de la clave privada PEM para la escucha SIP segura.",
    },
    "workspace.phoneTlsCa": {
      label: "Entidades de certificación SIP de confianza",
      description: "Ruta opcional del paquete de certificados de confianza PEM que sustituye a los certificados raíz predeterminados.",
    },
    "workspace.phonePublicIp": {
      label: "IP pública del servicio telefónico",
      description: "Dirección IP que se anuncia a los sistemas telefónicos remotos.",
    },
    "workspace.phoneHosts": {
      label: "Destinos SIP",
      description: "Nombres de host SIP permitidos con puertos opcionales, separados por comas.",
    },
    "workspace.phoneSources": {
      label: "Redes SIP entrantes",
      description: "Redes de señalización de confianza en notación CIDR, separadas por comas.",
    },
    "workspace.phoneMedia": {
      label: "Redes de medios de telefonía",
      description: "Redes RTP permitidas en notación CIDR, separadas por comas.",
    },
    "workspace.phonePorts": {
      label: "Puertos UDP de telefonía",
      description: "Intervalo opcional de puertos UDP para medios. Separa los puertos inicial y final con un guion.",
    },
    "workspace.androidApps": {
      label: "Aplicaciones Android",
      description: "Aplicaciones Android que abren enlaces del espacio. Indica el paquete y la huella SHA-256 del certificado de firma, por ejemplo com.example.workspace@AB:CD:….",
    },
    "workspace.appleApps": {
      label: "Aplicaciones iOS",
      description: "Aplicaciones iOS que abren enlaces del espacio. Indica el ID de equipo y el ID del paquete, por ejemplo ABCDE12345.com.example.workspace.",
    },
    "workspace.auth": {
      label: "Método de acceso",
      description: "Usa local para un espacio personal, oidc para el proveedor de identidad de la empresa o accounts para cuentas gestionadas por el espacio.",
      options: { "local": "Espacio personal", "oidc": "Acceso de empresa (OIDC)", "accounts": "Cuentas del espacio de trabajo" },
    },
    "workspace.brand.color": {
      label: "Color de la marca",
      description: "Color principal de la organización en #rrggbb. Se calculan tonos más claros y oscuros. Si dificulta la lectura como texto o fondo, se rechaza y se muestra el contraste medido (4.5:1, WCAG 2.2). En blanco conserva el color original.",
    },
    "workspace.brand.font": {
      label: "Fuente",
      description: "default conserva la fuente de la interfaz, system usa la del dispositivo y serif una con remates del dispositivo. Nunca se descargan fuentes de otros sitios.",
      options: { "default": "Predeterminado de la interfaz", "system": "Fuente del dispositivo", "serif": "Con serifa" },
    },
    "workspace.brand.imageHeight": {
      label: "Altura máxima de imagen de marca",
      description: "Altura máxima del logotipo o icono en píxeles. Por defecto 132, como al mostrar logotipos personalizados en Google Workspace.",
    },
    "workspace.brand.imageKilobytes": {
      label: "Tamaño máximo de imagen de marca",
      description: "Tamaño máximo del logotipo o icono en KB. El valor predeterminado de 10 sigue el límite de Microsoft 365 para logotipos de organización. Google Workspace no publica un límite.",
    },
    "workspace.brand.imageWidth": {
      label: "Ancho máximo de imagen de marca",
      description: "Ancho máximo del logotipo o icono en píxeles. Por defecto 320, como al mostrar logotipos personalizados en Google Workspace.",
    },
    "workspace.brand.sharedLogo": {
      label: "Logotipo del tema claro",
      description: "Logotipo predeterminado para pestañas, páginas de acceso, encabezados e iconos pequeños. Los logotipos compartidos de la organización predeterminada son públicos.",
    },
    "workspace.brand.sharedLogoDark": {
      label: "Logotipo del tema oscuro",
      description: "Logotipo compartido del modo oscuro. Si solo hay uno, se usa en ambos temas. Los logotipos compartidos de la organización predeterminada son públicos.",
    },
    "workspace.brand.logoDark": {
      label: "Logotipo de la cabecera del tema oscuro",
      description: "Logotipo de encabezado del tema oscuro. Por defecto se usa el habitual.",
    },
    "workspace.brand.markDark": {
      label: "Logotipo compacto del tema oscuro",
      description: "Icono pequeño del tema oscuro. Por defecto se usa el habitual.",
    },
    "workspace.brand.favicon": {
      label: "Icono de la pestaña del navegador",
      description: "Icono de las pestañas del navegador. El ajuste de la organización predeterminada también se aplica al acceso público.",
    },
    "workspace.brand.signInLogo": {
      label: "Logotipo de inicio de sesión",
      description: "Logotipo de las páginas de entrada. El ajuste de la organización predeterminada también se aplica al acceso público.",
    },
    "workspace.brand.signInLogoDark": {
      label: "Logotipo de inicio de sesión del tema oscuro",
      description: "Logotipo de las páginas de entrada en modo oscuro. El ajuste de la organización predeterminada también se aplica al acceso público.",
    },
    "workspace.brand.productName": {
      label: "Nombre del producto",
      description: "Nombre del producto en títulos y páginas de entrada. El ajuste de la organización predeterminada también se aplica al acceso público.",
    },
    "workspace.brand.logo": {
      label: "Logotipo de la cabecera",
      description: "Logotipo junto a la cuenta en cada encabezado. admin.brand.image.set guarda la referencia a una imagen de mapa de bits del espacio sujeta a los límites siguientes. Los SVG estáticos se convierten a PNG. No se configura mediante variables de entorno.",
    },
    "workspace.brand.mark": {
      label: "Logotipo compacto",
      description: "Imagen pequeña casi cuadrada para donde no cabe el logotipo, como el encabezado móvil. Mismo almacenamiento y límites que el logotipo.",
    },
    "workspace.brand.name": {
      label: "Nombre de la marca",
      description: "Nombre de la organización junto al logotipo o en su lugar si no lo hay. Máximo 200 caracteres. Si se omite, solo aparecen los nombres del espacio.",
    },
    "workspace.brand.navigation": {
      label: "Enlaces de navegación",
      description: "Enlaces del lanzador en orden, con etiqueta, barra vertical y dirección (Intranet|https://intranet.example). Hasta 12 páginas del espacio (#/…) o direcciones https.",
    },
    "workspace.brand.shape": {
      label: "Forma de las esquinas",
      description: "default conserva las esquinas de la interfaz, soft las redondea ligeramente y square las deja rectas. Los retratos siguen siendo circulares.",
      options: { "default": "Predeterminado de la interfaz", "soft": "Ligeramente redondeadas", "square": "Rectas" },
    },
    "workspace.desktopPackages": {
      label: "Aplicación de escritorio",
      description: "Carpeta con desktop.json, su firma y los paquetes de instalación de la aplicación de escritorio, si el espacio los distribuye por su cuenta. Sin ella, la aplicación correspondiente a esta versión se obtiene de donde la publica el proyecto.",
    },
    "workspace.interface.pack": {
      label: "Paquete de interfaz",
      description: "Diseño y apariencia de toda la organización (por ejemplo, google o slack). Grupos y personas no pueden cambiarlos para que todos compartan el mismo diseño.",
    },
    "workspace.interface.theme": {
      label: "Tema de apariencia",
      description: "Preferencia de color personal. system sigue al dispositivo, light mantiene el modo claro y dark el oscuro.",
      options: { "system": "Según el sistema", "light": "Claro", "dark": "Oscuro" },
    },
    "workspace.interface.palette": {
      label: "Paleta de colores",
      description: "Paleta del paquete de interfaz activo (como blue, slate, emerald, plum). Los administradores pueden fijar el valor predeterminado y bloquearlo para los miembros.",
    },
    "workspace.interface.layout": {
      label: "Diseño personal de la interfaz",
      description: "Preferencias de diseño en JSON por ID de paquete, como las apps fijadas o retiradas de la barra de navegación.",
    },
    "workspace.bus": {
      label: "Bus de mensajes",
      description: "En un equipo se usa la memoria por defecto. En un clúster usa una dirección compartida de Redis o Valkey compatible con redis:// o rediss://. Separa los nodos con comas. La dirección puede incluir una contraseña.",
    },
    "workspace.chatBatchReads": {
      label: "Agrupar marcas de lectura del chat",
      description: "Función experimental que agrupa marcas de lectura independientes en una sola transacción de PostgreSQL.",
    },
    "workspace.chatWriters": {
      label: "Procesos de escritura del chat",
      description: "Número de procesos de API que distribuyen escrituras por conversación mediante hash coherente. Por defecto, uno si hay nodo preferido y rotación normal en caso contrario.",
    },
    "workspace.chatWriterNode": {
      label: "Nodo preferido de escritura del chat",
      description: "ID del nodo del clúster preferido para escribir conversaciones. Si no está disponible, la pasarela usa otros procesos de API preparados.",
    },
    "workspace.liveDedicated": {
      label: "Procesos de tiempo real dedicados",
      description: "Exige procesos dedicados en tiempo real para WebSocket, sin recurrir a procesos de API.",
    },
    "workspace.liveDirect": {
      label: "Entrega directa en tiempo real",
      description: "Dirige los eventos privados y mensajes entre dos personas a los canales de los destinatarios. Actívalo solo tras actualizar todos los procesos del clúster.",
    },
    "workspace.liveRouter": {
      label: "Índice de suscripciones en tiempo real",
      description: "Ruta de un archivo ows_live.wasm de confianza. Déjala en blanco para examinar las suscripciones en el proceso de API.",
    },
    "workspace.configFile": {
      label: "Archivo de implementación",
      description: "Archivo JSON con ajustes por clave. Se lee antes de las variables de entorno, que tienen prioridad.",
    },
    "workspace.coversUrl": {
      label: "Dirección del servicio de portadas",
      description: "Servicio opcional que genera portadas a partir del contenido guardado y archivos de imagen para programas.",
    },
    "workspace.coversDebounceSeconds": {
      label: "Espera para actualizar la portada (segundos)",
      description: "Segundos de pausa en la edición continua antes de regenerar la portada existente en segundo plano (0 a 300).",
    },
    "workspace.data": {
      label: "Directorio de datos",
      description: "Ubicación en el servidor de los archivos subidos y convertidos y, si se usa SQLite, las bases de datos.",
    },
    "workspace.dataSync.sqliteDirs": {
      label: "Directorios de sincronización de datos SQLite",
      description: "Lista opcional de directorios permitidos para la sincronización SQLite de la organización y los departamentos. El directorio de datos del espacio siempre está bloqueado.",
    },
    "workspace.database": {
      label: "Base de datos",
      description: "Base de datos que almacena los datos del espacio de trabajo.",
      options: { "sqlite": "SQLite", "postgres": "PostgreSQL" },
    },
    "workspace.ocrPort": {
      label: "Puerto OCR local",
      description: "El servicio OCR opcional escucha en este puerto de la dirección de bucle local del equipo.",
    },
    "workspace.ocrRegion": {
      label: "Región del OCR local",
      description: "Región donde el servicio local procesa las imágenes subidas y las páginas escaneadas.",
    },
    "workspace.searchEngine": {
      label: "Búsqueda por palabras clave",
      description: "Usa el índice integrado de Tantivy, busca directamente en la base de datos o envía consultas a nodos de búsqueda dedicados.",
      options: { "tantivy": "Índice integrado de Tantivy", "database": "Base de datos del espacio de trabajo", "replicas": "Nodos de búsqueda dedicados" },
    },
    "workspace.databaseFailoverWait": {
      label: "Espera en la conmutación por error",
      description: "Segundos de espera del servidor principal de PostgreSQL durante la conmutación antes de rechazar la llamada con opción de reintento.",
    },
    "workspace.databasePool": {
      label: "Conexiones de PostgreSQL",
      description: "Máximo de conexiones a PostgreSQL que mantiene cada proceso.",
    },
    "workspace.databaseReplicaUrl": {
      label: "Dirección de réplica de PostgreSQL",
      description: "Dirección de la réplica de lectura de PostgreSQL para informes y otras consultas que admiten un ligero retraso. Contiene una contraseña.",
    },
    "workspace.databaseUrl": {
      label: "Dirección de PostgreSQL",
      description: "Dirección de la base de datos PostgreSQL. Contiene una contraseña.",
    },
    "workspace.feedbackIssueToken": {
      label: "Token de incidencias de comentarios",
      description: "Token Bearer opcional enviado a WORKSPACE_FEEDBACK_ISSUE_URL al replicar comentarios del producto. Nunca se registra ni se devuelve a los clientes.",
    },
    "workspace.feedbackIssueUrl": {
      label: "Webhook de incidencias de comentarios",
      description: "Webhook HTTP o HTTPS opcional que recibe resúmenes de comentarios del producto sin datos sensibles. Todos los envíos se guardan localmente aunque no se configure.",
    },
    "workspace.drainSeconds": {
      label: "Espera antes de detener el proceso",
      description: "Segundos de espera al detener el proceso para terminar solicitudes y tareas en curso antes de devolver las restantes a otros procesos.",
    },
    "workspace.embedOrigins": {
      label: "Orígenes de portales de inserción",
      description: "Orígenes HTTPS exactos donde se permite insertar el selector y el editor de la organización. En desarrollo local se admite HTTP de bucle local.",
    },
    "workspace.events.storageDays": {
      label: "Conservación de la actividad de trabajo",
      description: "Define el historial del panel de trabajo y la duración de los eventos distribuidos. Acortar el plazo elimina de forma permanente los eventos antiguos en la próxima limpieza. Ampliarlo no los recupera. La auditoría y la reproducción de suscripciones tienen reglas propias.",
      options: { "30": "30 días", "90": "90 días", "180": "180 días", "365": "365 días" },
    },
    "workspace.events.retentionDays": {
      label: "Días para volver a leer eventos",
      description: "Días en que una app o un administrador puede releer eventos de la organización desde un cursor para recuperar los omitidos por una suscripción.",
    },
    "workspace.gateway.tlsCertificate": {
      label: "Certificado de la pasarela",
      description: "Archivo PEM del certificado TLS de la pasarela. Sin certificado ni clave, usa HTTP sin cifrar detrás de un servicio que gestione TLS.",
    },
    "workspace.gateway.tlsKey": {
      label: "Clave de la pasarela",
      description: "Archivo PEM de la clave privada de la pasarela.",
    },
    "workspace.journal": {
      label: "Registro de revocaciones",
      description: "Cada revocación y su registro de auditoría se copian al instante fuera del equipo, en un directorio de otro volumen, syslog://host:514 o s3://bucket/prefix. Al restaurar se reaplican las revocaciones posteriores a la copia. Obligatorio en instalaciones empresariales.",
    },
    "workspace.log": {
      label: "Formato del registro",
      description: "text genera líneas legibles. json escribe para el recopilador un objeto por línea con hora, nivel, mensaje, equipo, roles e ID de solicitud.",
      options: { "json": "JSON", "text": "Texto" },
    },
    "workspace.logLevel": {
      label: "Nivel de registro",
      description: "Nivel mínimo que conserva el registro (error, warn, info, debug).",
      options: { "error": "Error", "warn": "Advertencia", "info": "Información", "debug": "Depuración" },
    },
    "workspace.mailBackupDir": {
      label: "Directorio del archivo de correo",
      description: "Directorio opcional de archivo o copia de correo incluido en copias en línea y restaurado con los datos del espacio.",
    },
    "workspace.mcpAdministration": {
      label: "Administración por MCP",
      description: "Permite a las apps autorizadas cambiar por MCP los ajustes de la organización, sus miembros y los permisos de las apps. Si se desactiva, los clientes MCP no disponen de funciones administrativas.",
    },
    "workspace.metrics": {
      label: "Métricas de Prometheus",
      description: "Dirección host:port de la interfaz dedicada que responde a Prometheus en /metrics, como 127.0.0.1:9464. No es accesible por el punto de entrada. Desactivado por defecto.",
    },
    "workspace.modelProxies": {
      label: "Perfiles de proxy de modelos",
      description: "Mapa JSON de nombres de proxies de modelos aprobados a URL HTTP, HTTPS o SOCKS5. Las credenciales permanecen en el servidor.",
    },
    "workspace.metricsToken": {
      label: "Token de métricas",
      description: "Token Bearer que usa Prometheus para leer métricas. Sin él, cualquiera con acceso a la interfaz puede leerlas.",
    },
    "workspace.modules": {
      label: "Módulos",
      description: "Módulos que carga este servidor. Si se omite, carga todos. Con none no carga ninguno.",
    },
    "workspace.nativeMail.clamavAddr": {
      label: "Dirección de ClamAV",
      description: "Dirección TCP o de socket opcional del servicio auxiliar ClamAV que usa `open-workspace-mail`.",
    },
    "workspace.nativeMail.endpoint": {
      label: "Punto de conexión del correo nativo",
      description: "Dirección de conexión del espacio a `open-workspace-mail` (`unix:///...`, `http://...`, `https://...`).",
    },
    "workspace.nativeMail.engine": {
      label: "Motor de correo",
      description: "Motor de correo autoalojado `native` (`open-workspace-mail`).",
      options: { "native": "Motor nativo" },
    },
    "workspace.nativeMail.gatewayUrl": {
      label: "URL de retorno de la pasarela de correo nativo",
      description: "URL base de las llamadas de retorno de `open-workspace-mail` a `/internal/mail-gateway/v1/*`.",
    },
    "workspace.nativeMail.imapBind": {
      label: "Dirección de escucha IMAP del correo",
      description: "Dirección en la que `open-workspace-mail` escucha conexiones IMAP.",
    },
    "workspace.nativeMail.internalSecret": {
      label: "Secreto interno del correo nativo",
      description: "Secreto Bearer compartido por el servidor de API y `open-workspace-mail`.",
    },
    "workspace.nativeMail.proxyProtocol": {
      label: "Protocolo PROXY de correo",
      description: "Indica si `open-workspace-mail` espera cabeceras del protocolo HAProxy PROXY en las interfaces de escucha externas.",
    },
    "workspace.nativeMail.rspamdFailMode": {
      label: "Acción si falla Rspamd",
      description: "Tratamiento del correo cuando el servicio auxiliar opcional Rspamd no está disponible.",
      options: { "open": "Aceptar", "closed": "Rechazar" },
    },
    "workspace.nativeMail.rspamdUrl": {
      label: "Dirección de Rspamd",
      description: "URL opcional del servicio auxiliar Rspamd que usa `open-workspace-mail`.",
    },
    "workspace.nativeMail.smtpBind": {
      label: "Dirección de escucha SMTP entrante",
      description: "Dirección donde `open-workspace-mail` recibe el correo SMTP entrante.",
    },
    "workspace.nativeMail.submissionBind": {
      label: "Dirección de escucha para el envío de correo",
      description: "Dirección donde `open-workspace-mail` escucha envíos SMTP autenticados.",
    },
    "workspace.nativeMail.testPeerAddr": {
      label: "Dirección del par de prueba de correo",
      description: "Sustituye el par en modo de prueba para simular entregas remotas. Solo se admite bucle local.",
    },
    "workspace.nativeMail.tlsCert": {
      label: "Certificado TLS de correo",
      description: "Ruta del certificado TLS en formato PEM de las interfaces de escucha de `open-workspace-mail`.",
    },
    "workspace.nativeMail.tlsKey": {
      label: "Clave privada TLS de correo",
      description: "Ruta de la clave privada TLS en formato PEM de las interfaces de escucha de `open-workspace-mail`.",
    },
    "workspace.oidc.clientId": {
      label: "ID de cliente",
      description: "ID del espacio de trabajo en el proveedor.",
    },
    "workspace.oidc.clientSecret": {
      label: "Secreto de cliente",
      description: "Secreto del espacio de trabajo en el proveedor.",
    },
    "workspace.oidc.domains": {
      label: "Dominios permitidos",
      description: "Solo pueden iniciar sesión quienes tengan un correo verificado en uno de estos dominios.",
    },
    "workspace.oidc.issuer": {
      label: "Proveedor de OpenID Connect",
      description: "Proveedor de identidad que se usa para iniciar sesión.",
    },
    "workspace.oidc.name": {
      label: "Nombre del proveedor",
      description: "Nombre del proveedor que aparece en el botón de acceso.",
    },
    "workspace.renderPage": {
      label: "Página de renderizado",
      description: "Página compilada que genera las portadas de los archivos.",
    },
    "workspace.requestLifeDays": {
      label: "Vigencia de las solicitudes",
      description: "Días que una solicitud de autorización, confirmación, acceso o excepción espera una decisión antes de pasar a los siguientes responsables o caducar. Es independiente del plazo solicitado (AGP-032).",
    },
    "workspace.roles": {
      label: "Roles",
      description: "Combina api, collab, worker o ejecuta un solo rol entre gateway, live, search, exchange. El nodo exchange se dedica a importar y exportar archivos de Office. Por defecto se usan los roles asignados al unirse al clúster o los tres primeros. Configura con ows start --roles.",
    },
    "workspace.s3.accessKeyId": {
      label: "ID de clave de acceso",
      description: "ID de la clave de acceso al almacenamiento. Si se omite, se usan las credenciales que detectan las herramientas de AWS.",
    },
    "workspace.s3.bucket": {
      label: "Bucket",
      description: "Bucket existente donde guardar el contenido de los archivos.",
    },
    "workspace.s3.endpoint": {
      label: "Dirección del almacenamiento de objetos",
      description: "Dirección del almacenamiento compatible con S3, como http://seaweedfs:8333. Déjala en blanco para Amazon S3.",
    },
    "workspace.s3.pathStyle": {
      label: "Bucket en la ruta",
      description: "Incluye el nombre del bucket en la ruta de la URL. Se activa por defecto al indicar una dirección de almacenamiento.",
    },
    "workspace.s3.prefix": {
      label: "Prefijo de clave",
      description: "Se añade a cada clave que escribe el espacio de trabajo para poder compartir el bucket.",
    },
    "workspace.s3.region": {
      label: "Región del almacenamiento de objetos",
      description: "Región donde se encuentra el bucket.",
    },
    "workspace.s3.secretAccessKey": {
      label: "Clave de acceso secreta",
      description: "Parte secreta de ese par de claves de acceso.",
    },
    "workspace.secretKey": {
      label: "Clave secreta",
      description: "Clave de 32 bytes codificada en Base64 para cifrar secretos. Si se omite, el servidor guarda una en el directorio de datos.",
    },
    "workspace.service.lanHttps": {
      label: "HTTPS en la red local",
      description: "Inicia el servicio del sistema instalado con escucha HTTPS en la dirección IPv4 privada registrada.",
    },
    "workspace.servicesOff": {
      label: "Servicios desactivados",
      description: "Indica los servicios desactivados por ID de módulo, como chat. Se bloquean sus funciones, se quitan sus apps del lanzador y se detienen sus tareas. El resumen de administración identifica los servicios esenciales que no se pueden desactivar.",
    },
    "workspace.startPage": {
      label: "Página de inicio",
      description: "ID de la app que se abre al iniciar sesión (drive, chat, mail, calendar, tasks, meet, sites) o company para la página de empresa. De forma predeterminada se abre esa página si está designada y publicada con sites.home.landing activo. Si no, se abre Drive.",
    },
    "workspace.startPage.personal": {
      label: "Permitir a los miembros elegir su página de inicio",
      description: "Permite elegir una página de inicio en Configuración › General. Si se desactiva, todos usan la de la organización o el grupo.",
    },
    "workspace.storage": {
      label: "Almacenamiento",
      description: "Guarda los archivos en el directorio local de datos o en un almacenamiento de objetos compatible con S3 compartido por varios equipos.",
      options: { "local": "Almacenamiento local", "s3": "Almacenamiento de objetos S3" },
    },
    "workspace.testing": {
      label: "Pruebas",
      description: "Añade lo necesario para las pruebas de extremo a extremo. Nunca lo actives en otro contexto.",
    },
    "workspace.trustedOrigins": {
      label: "Direcciones de confianza del espacio de trabajo",
      description: "Orígenes HTTP o HTTPS adicionales exactos para acceder al espacio. Los enlaces y las llamadas de retorno usan la dirección principal.",
    },
    "workspace.trustedProxies": {
      label: "Proxies de confianza",
      description: "Direcciones IP o rangos CIDR de proxies inversos cuya cabecera X-Forwarded-Proto se acepta al verificar el cifrado (p. ej., 127.0.0.1, 10.0.0.0/8). En blanco, no se confía en ninguna cabecera reenviada.",
    },
    "workspace.url": {
      label: "Dirección",
      description: "Dirección para abrir el espacio de trabajo.",
    },
    "workspace.webRoot": {
      label: "Página web",
      description: "Página compilada que el servidor entrega a los navegadores. Sin ella, solo ofrece la API.",
    },
    "workspace.webhooks.privateAddresses": {
      label: "Entregas a redes privadas",
      description: "Permite suscripciones externas y llamadas de retorno a redes privadas de la empresa (10.0.0.0/8, 172.16.0.0/12, 192.168.0.0/16, fc00::/7). Desactivado, solo se llega a Internet pública. Se excluyen siempre las direcciones de bucle local y de enlace local usadas para metadatos de la nube.",
    },
    "workspace.worker": {
      label: "Proceso en segundo plano",
      description: "Entrega eventos y ejecuta tareas. Usa embedded junto a la API, off solo para la API u only solo para el proceso de tareas. Los procesos comparten las colas.",
      options: { "embedded": "En el mismo proceso que la API", "off": "Solo API", "only": "Solo proceso en segundo plano" },
    },
    "workspace.workerInterval": {
      label: "Intervalo de consulta del proceso en segundo plano",
      description: "Intervalo en milisegundos para buscar tareas cuando no se reciben avisos.",
    },
  },
  "ca-ES": {
    "workspace.phoneBinary": {
      label: "Executable del servei telefònic",
      description: "Camí opcional de l’executable del servei natiu OWS Phone.",
    },
    "workspace.phoneSipBind": {
      label: "Adreça d’escolta SIP",
      description: "Adreça i port UDP locals per a connexions SIP de confiança.",
    },
    "workspace.phoneTlsBind": {
      label: "Adreça d’escolta SIP segura",
      description: "Adreça i port locals opcionals per a connexions SIP entrants a través de TLS.",
    },
    "workspace.phoneTlsCert": {
      label: "Certificat SIP",
      description: "Camí de la cadena de certificats PEM per a l’escolta SIP segura.",
    },
    "workspace.phoneTlsKey": {
      label: "Fitxer de clau privada SIP",
      description: "Camí local de la clau privada PEM per a l’escolta SIP segura.",
    },
    "workspace.phoneTlsCa": {
      label: "Entitats de certificació SIP de confiança",
      description: "Camí opcional del paquet de certificats de confiança PEM que substitueix els certificats arrel predeterminats.",
    },
    "workspace.phonePublicIp": {
      label: "IP pública del servei telefònic",
      description: "Adreça IP que s’anuncia als sistemes telefònics remots.",
    },
    "workspace.phoneHosts": {
      label: "Destinacions SIP",
      description: "Noms d’amfitrió SIP permesos amb ports opcionals, separats per comes.",
    },
    "workspace.phoneSources": {
      label: "Xarxes SIP entrants",
      description: "Xarxes de senyalització de confiança en notació CIDR, separades per comes.",
    },
    "workspace.phoneMedia": {
      label: "Xarxes multimèdia de telefonia",
      description: "Xarxes RTP permeses en notació CIDR, separades per comes.",
    },
    "workspace.phonePorts": {
      label: "Ports UDP de telefonia",
      description: "Interval opcional de ports UDP per a contingut multimèdia. Separa els ports inicial i final amb un guionet.",
    },
    "workspace.androidApps": {
      label: "Aplicacions Android",
      description: "Aplicacions Android que obren enllaços de l’espai. Indica el paquet i l’empremta SHA-256 del certificat de signatura, per exemple com.example.workspace@AB:CD:….",
    },
    "workspace.appleApps": {
      label: "Aplicacions iOS",
      description: "Aplicacions iOS que obren enllaços de l’espai. Indica l’ID d’equip i l’ID del paquet, per exemple ABCDE12345.com.example.workspace.",
    },
    "workspace.auth": {
      label: "Mètode d’accés",
      description: "Utilitza local per a un espai personal, oidc per al proveïdor d’identitat de l’empresa o accounts per als comptes gestionats per l’espai.",
      options: { "local": "Espai personal", "oidc": "Accés d’empresa (OIDC)", "accounts": "Comptes de l’espai de treball" },
    },
    "workspace.brand.color": {
      label: "Color de la marca",
      description: "Color principal de l’organització en #rrggbb. Se’n calculen tons més clars i foscos. Si dificulta la lectura com a text o fons, es rebutja i es mostra el contrast mesurat (4.5:1, WCAG 2.2). En blanc conserva el color original.",
    },
    "workspace.brand.font": {
      label: "Tipus de lletra",
      description: "default manté el tipus de lletra de la interfície, system usa el del dispositiu i serif un amb serifes del dispositiu. No es baixen mai tipus de lletra d’altres llocs.",
      options: { "default": "Per defecte de la interfície", "system": "Tipus de lletra del dispositiu", "serif": "Amb serifa" },
    },
    "workspace.brand.imageHeight": {
      label: "Alçada màxima d’imatge de marca",
      description: "Alçada màxima del logotip o la icona en píxels. Per defecte 132, com en mostrar logotips personalitzats a Google Workspace.",
    },
    "workspace.brand.imageKilobytes": {
      label: "Mida màxima d’imatge de marca",
      description: "Mida màxima del logotip o la icona en KB. El valor per defecte de 10 segueix el límit de Microsoft 365 per als logotips d’organització. Google Workspace no publica cap límit.",
    },
    "workspace.brand.imageWidth": {
      label: "Amplada màxima d’imatge de marca",
      description: "Amplada màxima del logotip o la icona en píxels. Per defecte 320, com en mostrar logotips personalitzats a Google Workspace.",
    },
    "workspace.brand.sharedLogo": {
      label: "Logotip del tema clar",
      description: "Logotip predeterminat per a pestanyes, pàgines d’accés, capçaleres i icones petites. Els logotips compartits de l’organització predeterminada són públics.",
    },
    "workspace.brand.sharedLogoDark": {
      label: "Logotip del tema fosc",
      description: "Logotip compartit del mode fosc. Si només n’hi ha un, s’utilitza en tots dos temes. Els logotips compartits de l’organització predeterminada són públics.",
    },
    "workspace.brand.logoDark": {
      label: "Logotip de la capçalera del tema fosc",
      description: "Logotip de capçalera del tema fosc. Per defecte s’utilitza l’habitual.",
    },
    "workspace.brand.markDark": {
      label: "Logotip compacte del tema fosc",
      description: "Icona petita del tema fosc. Per defecte s’utilitza l’habitual.",
    },
    "workspace.brand.favicon": {
      label: "Icona de la pestanya del navegador",
      description: "Icona de les pestanyes del navegador. La configuració de l’organització predeterminada també s’aplica a la pàgina d’accés pública.",
    },
    "workspace.brand.signInLogo": {
      label: "Logotip d’inici de sessió",
      description: "Logotip de les pàgines d’entrada. La configuració de l’organització predeterminada també s’aplica a la pàgina d’accés pública.",
    },
    "workspace.brand.signInLogoDark": {
      label: "Logotip d’inici de sessió del tema fosc",
      description: "Logotip de les pàgines d’entrada en mode fosc. La configuració de l’organització predeterminada també s’aplica a la pàgina d’accés pública.",
    },
    "workspace.brand.productName": {
      label: "Nom del producte",
      description: "Nom del producte als títols i les pàgines d’entrada. La configuració de l’organització predeterminada també s’aplica a la pàgina d’accés pública.",
    },
    "workspace.brand.logo": {
      label: "Logotip de la capçalera",
      description: "Logotip al costat del compte a cada capçalera. admin.brand.image.set desa la referència a una imatge de mapa de bits de l’espai amb els límits següents. Els SVG estàtics es converteixen a PNG. No es configura amb variables d’entorn.",
    },
    "workspace.brand.mark": {
      label: "Logotip compacte",
      description: "Imatge petita gairebé quadrada quan no hi cap el logotip, com a la capçalera del mòbil. Mateix emmagatzematge i límits que el logotip.",
    },
    "workspace.brand.name": {
      label: "Nom de la marca",
      description: "Nom de l’organització al costat del logotip o al seu lloc si no n’hi ha. Màxim 200 caràcters. Si s’omet, només apareixen els noms de l’espai.",
    },
    "workspace.brand.navigation": {
      label: "Enllaços de navegació",
      description: "Enllaços del llançador en ordre, amb etiqueta, barra vertical i adreça (Intranet|https://intranet.example). Fins a 12 pàgines de l’espai (#/…) o adreces https.",
    },
    "workspace.brand.shape": {
      label: "Forma de les cantonades",
      description: "default conserva les cantonades de la interfície, soft les arrodoneix lleugerament i square les deixa rectes. Els retrats continuen sent circulars.",
      options: { "default": "Per defecte de la interfície", "soft": "Lleugerament arrodonides", "square": "Rectes" },
    },
    "workspace.desktopPackages": {
      label: "Aplicació d’escriptori",
      description: "Carpeta amb desktop.json, la seva signatura i els paquets d’instal·lació de l’aplicació d’escriptori, si l’espai els distribueix pel seu compte. Sense aquesta carpeta, l’aplicació corresponent a aquesta versió s’obté d’on la publica el projecte.",
    },
    "workspace.interface.pack": {
      label: "Paquet d’interfície",
      description: "Disseny i aparença de tota l’organització (per exemple, google o slack). Els grups i les persones no els poden canviar perquè tothom comparteixi el mateix disseny.",
    },
    "workspace.interface.theme": {
      label: "Tema d’aparença",
      description: "Preferència de color personal. system segueix el dispositiu, light manté el mode clar i dark el fosc.",
      options: { "system": "Segons el sistema", "light": "Clar", "dark": "Fosc" },
    },
    "workspace.interface.palette": {
      label: "Paleta de colors",
      description: "Paleta del paquet d’interfície actiu (com ara blue, slate, emerald, plum). Els administradors poden fixar el valor per defecte i bloquejar-lo per als membres.",
    },
    "workspace.interface.layout": {
      label: "Disseny personal de la interfície",
      description: "Preferències de disseny en JSON per ID de paquet, com ara les aplicacions fixades o retirades de la barra de navegació.",
    },
    "workspace.bus": {
      label: "Bus de missatges",
      description: "En un equip s’utilitza la memòria per defecte. En un clúster utilitza una adreça compartida de Redis o Valkey compatible amb redis:// o rediss://. Separa els nodes amb comes. L’adreça pot incloure una contrasenya.",
    },
    "workspace.chatBatchReads": {
      label: "Agrupa les marques de lectura del xat",
      description: "Funció experimental que agrupa marques de lectura independents en una sola transacció de PostgreSQL.",
    },
    "workspace.chatWriters": {
      label: "Processos d’escriptura del xat",
      description: "Nombre de processos d’API que reparteixen les escriptures per conversa amb hash coherent. Per defecte, un si hi ha un node preferit i rotació habitual en cas contrari.",
    },
    "workspace.chatWriterNode": {
      label: "Node preferit d’escriptura del xat",
      description: "ID del node del clúster preferit per escriure converses. Si no està disponible, la passarel·la usa altres processos d’API preparats.",
    },
    "workspace.liveDedicated": {
      label: "Processos de temps real dedicats",
      description: "Exigeix processos dedicats en temps real per a WebSocket, sense recórrer als processos d’API.",
    },
    "workspace.liveDirect": {
      label: "Lliurament directe en temps real",
      description: "Dirigeix els esdeveniments privats i els missatges entre dues persones als canals dels destinataris. Activa-ho només després d’actualitzar tots els processos del clúster.",
    },
    "workspace.liveRouter": {
      label: "Índex de subscripcions en temps real",
      description: "Camí d’un fitxer ows_live.wasm de confiança. Deixa’l en blanc per examinar les subscripcions al procés d’API.",
    },
    "workspace.configFile": {
      label: "Fitxer de desplegament",
      description: "Fitxer JSON amb paràmetres per clau. Es llegeix abans de les variables d’entorn, que tenen prioritat.",
    },
    "workspace.coversUrl": {
      label: "Adreça del servei de portades",
      description: "Servei opcional que genera portades a partir del contingut desat i fitxers d’imatge per a programes.",
    },
    "workspace.coversDebounceSeconds": {
      label: "Espera per actualitzar la portada (segons)",
      description: "Segons de pausa en l’edició contínua abans de regenerar la portada existent en segon pla (0 a 300).",
    },
    "workspace.data": {
      label: "Directori de dades",
      description: "Ubicació al servidor dels fitxers pujats i convertits i, si s’utilitza SQLite, de les bases de dades.",
    },
    "workspace.dataSync.sqliteDirs": {
      label: "Directoris de sincronització de dades SQLite",
      description: "Llista opcional de directoris permesos per a la sincronització SQLite de l’organització i els departaments. El directori de dades de l’espai sempre està bloquejat.",
    },
    "workspace.database": {
      label: "Base de dades",
      description: "Base de dades que desa les dades de l’espai de treball.",
      options: { "sqlite": "SQLite", "postgres": "PostgreSQL" },
    },
    "workspace.ocrPort": {
      label: "Port OCR local",
      description: "El servei OCR opcional escolta en aquest port de l’adreça de bucle local de l’equip.",
    },
    "workspace.ocrRegion": {
      label: "Regió de l’OCR local",
      description: "Regió on el servei local processa les imatges pujades i les pàgines escanejades.",
    },
    "workspace.searchEngine": {
      label: "Cerca per paraules clau",
      description: "Utilitza l’índex integrat de Tantivy, cerca directament a la base de dades o envia consultes a nodes de cerca dedicats.",
      options: { "tantivy": "Índex integrat de Tantivy", "database": "Base de dades de l’espai de treball", "replicas": "Nodes de cerca dedicats" },
    },
    "workspace.databaseFailoverWait": {
      label: "Espera en la commutació per error",
      description: "Segons d’espera del servidor principal de PostgreSQL durant la commutació abans de rebutjar la crida amb opció de reintent.",
    },
    "workspace.databasePool": {
      label: "Connexions de PostgreSQL",
      description: "Màxim de connexions a PostgreSQL que manté cada procés.",
    },
    "workspace.databaseReplicaUrl": {
      label: "Adreça de la rèplica de PostgreSQL",
      description: "Adreça de la rèplica de lectura de PostgreSQL per a informes i altres consultes que admeten un petit retard. Conté una contrasenya.",
    },
    "workspace.databaseUrl": {
      label: "Adreça de PostgreSQL",
      description: "Adreça de la base de dades PostgreSQL. Conté una contrasenya.",
    },
    "workspace.feedbackIssueToken": {
      label: "Testimoni d’incidències de comentaris",
      description: "Testimoni Bearer opcional enviat a WORKSPACE_FEEDBACK_ISSUE_URL en replicar comentaris del producte. No es registra ni es retorna mai als clients.",
    },
    "workspace.feedbackIssueUrl": {
      label: "Webhook d’incidències de comentaris",
      description: "Webhook HTTP o HTTPS opcional que rep resums de comentaris del producte sense dades sensibles. Tots els enviaments es desen localment encara que no es configuri.",
    },
    "workspace.drainSeconds": {
      label: "Espera abans d’aturar el procés",
      description: "Segons d’espera en aturar el procés per acabar sol·licituds i tasques en curs abans de retornar les pendents a altres processos.",
    },
    "workspace.embedOrigins": {
      label: "Orígens de portals d’inserció",
      description: "Orígens HTTPS exactes on es permet inserir el selector i l’editor de l’organització. En desenvolupament local s’admet HTTP de bucle local.",
    },
    "workspace.events.storageDays": {
      label: "Conservació de l’activitat de treball",
      description: "Defineix l’historial de l’espai de treball i la durada dels esdeveniments distribuïts. Escurçar el termini elimina definitivament els antics en la propera neteja. Ampliar-lo no els recupera. L’auditoria i la reproducció de subscripcions tenen regles pròpies.",
      options: { "30": "30 dies", "90": "90 dies", "180": "180 dies", "365": "365 dies" },
    },
    "workspace.events.retentionDays": {
      label: "Dies per tornar a llegir esdeveniments",
      description: "Dies en què una aplicació o un administrador pot rellegir esdeveniments de l’organització des d’un cursor per recuperar els omesos per una subscripció.",
    },
    "workspace.gateway.tlsCertificate": {
      label: "Certificat de la passarel·la",
      description: "Fitxer PEM del certificat TLS de la passarel·la. Sense certificat ni clau, utilitza HTTP sense xifrar darrere d’un servei que gestioni TLS.",
    },
    "workspace.gateway.tlsKey": {
      label: "Clau de la passarel·la",
      description: "Fitxer PEM de la clau privada de la passarel·la.",
    },
    "workspace.journal": {
      label: "Registre de revocacions",
      description: "Cada revocació i el seu registre d’auditoria es copien immediatament fora de l’equip, en un directori d’un altre volum, syslog://host:514 o s3://bucket/prefix. En restaurar es tornen a aplicar les revocacions posteriors a la còpia. Obligatori en desplegaments empresarials.",
    },
    "workspace.log": {
      label: "Format del registre",
      description: "text genera línies llegibles. json escriu per al recopilador un objecte per línia amb hora, nivell, missatge, equip, rols i ID de sol·licitud.",
      options: { "json": "JSON", "text": "Text" },
    },
    "workspace.logLevel": {
      label: "Nivell de registre",
      description: "Nivell mínim que conserva el registre (error, warn, info, debug).",
      options: { "error": "Error", "warn": "Avís", "info": "Informació", "debug": "Depuració" },
    },
    "workspace.mailBackupDir": {
      label: "Directori de l’arxiu de correu",
      description: "Directori opcional d’arxiu o còpia del correu inclòs en les còpies en línia i restaurat amb les dades de l’espai.",
    },
    "workspace.mcpAdministration": {
      label: "Administració per MCP",
      description: "Permet a les aplicacions autoritzades canviar per MCP la configuració de l’organització, els membres i els permisos de les aplicacions. Si es desactiva, els clients MCP no disposen de funcions administratives.",
    },
    "workspace.metrics": {
      label: "Mètriques de Prometheus",
      description: "Adreça host:port de la interfície dedicada que respon a Prometheus a /metrics, com ara 127.0.0.1:9464. No és accessible pel punt d’entrada. Desactivat per defecte.",
    },
    "workspace.modelProxies": {
      label: "Perfils de servidor intermediari dels models",
      description: "Mapa JSON dels noms de servidors intermediaris de models aprovats a URL HTTP, HTTPS o SOCKS5. Les credencials es queden al servidor.",
    },
    "workspace.metricsToken": {
      label: "Testimoni de mètriques",
      description: "Testimoni Bearer que utilitza Prometheus per llegir mètriques. Sense aquest, qualsevol persona amb accés a la interfície les pot llegir.",
    },
    "workspace.modules": {
      label: "Mòduls",
      description: "Mòduls que carrega aquest servidor. Si s’omet, els carrega tots. Amb none no en carrega cap.",
    },
    "workspace.nativeMail.clamavAddr": {
      label: "Adreça de ClamAV",
      description: "Adreça TCP o de sòcol opcional del servei auxiliar ClamAV que utilitza `open-workspace-mail`.",
    },
    "workspace.nativeMail.endpoint": {
      label: "Punt de connexió del correu natiu",
      description: "Adreça de connexió de l’espai a `open-workspace-mail` (`unix:///...`, `http://...`, `https://...`).",
    },
    "workspace.nativeMail.engine": {
      label: "Motor de correu",
      description: "Motor de correu autoallotjat `native` (`open-workspace-mail`).",
      options: { "native": "Motor natiu" },
    },
    "workspace.nativeMail.gatewayUrl": {
      label: "URL de retorn de la passarel·la de correu natiu",
      description: "URL base de les crides de retorn de `open-workspace-mail` a `/internal/mail-gateway/v1/*`.",
    },
    "workspace.nativeMail.imapBind": {
      label: "Adreça d’escolta IMAP del correu",
      description: "Adreça on `open-workspace-mail` escolta les connexions IMAP.",
    },
    "workspace.nativeMail.internalSecret": {
      label: "Secret intern del correu natiu",
      description: "Secret Bearer compartit pel servidor d’API i `open-workspace-mail`.",
    },
    "workspace.nativeMail.proxyProtocol": {
      label: "Protocol PROXY de correu",
      description: "Indica si `open-workspace-mail` espera capçaleres del protocol HAProxy PROXY a les interfícies d’escolta externes.",
    },
    "workspace.nativeMail.rspamdFailMode": {
      label: "Acció si falla Rspamd",
      description: "Tractament del correu quan el servei auxiliar opcional Rspamd no està disponible.",
      options: { "open": "Accepta", "closed": "Rebutja" },
    },
    "workspace.nativeMail.rspamdUrl": {
      label: "Adreça de Rspamd",
      description: "URL opcional del servei auxiliar Rspamd que utilitza `open-workspace-mail`.",
    },
    "workspace.nativeMail.smtpBind": {
      label: "Adreça d’escolta SMTP entrant",
      description: "Adreça on `open-workspace-mail` rep el correu SMTP entrant.",
    },
    "workspace.nativeMail.submissionBind": {
      label: "Adreça d’escolta per a l’enviament de correu",
      description: "Adreça on `open-workspace-mail` escolta enviaments SMTP autenticats.",
    },
    "workspace.nativeMail.testPeerAddr": {
      label: "Adreça del parell de prova de correu",
      description: "Substitueix el parell en mode de prova per simular lliuraments remots. Només s’admet el bucle local.",
    },
    "workspace.nativeMail.tlsCert": {
      label: "Certificat TLS de correu",
      description: "Camí del certificat TLS en format PEM de les interfícies d’escolta de `open-workspace-mail`.",
    },
    "workspace.nativeMail.tlsKey": {
      label: "Clau privada TLS de correu",
      description: "Camí de la clau privada TLS en format PEM de les interfícies d’escolta de `open-workspace-mail`.",
    },
    "workspace.oidc.clientId": {
      label: "ID de client",
      description: "ID de l’espai de treball al proveïdor.",
    },
    "workspace.oidc.clientSecret": {
      label: "Secret de client",
      description: "Secret de l’espai de treball al proveïdor.",
    },
    "workspace.oidc.domains": {
      label: "Dominis permesos",
      description: "Només poden iniciar la sessió les persones amb una adreça verificada en un d’aquests dominis.",
    },
    "workspace.oidc.issuer": {
      label: "Proveïdor d’OpenID Connect",
      description: "Proveïdor d’identitat que s’utilitza per iniciar la sessió.",
    },
    "workspace.oidc.name": {
      label: "Nom del proveïdor",
      description: "Nom del proveïdor que es mostra al botó d’inici de sessió.",
    },
    "workspace.renderPage": {
      label: "Pàgina de renderització",
      description: "Pàgina compilada que genera les portades dels fitxers.",
    },
    "workspace.requestLifeDays": {
      label: "Vigència de les sol·licituds",
      description: "Dies que una sol·licitud d’autorització, confirmació, accés o excepció espera una decisió abans de passar als responsables següents o caducar. És independent del termini sol·licitat (AGP-032).",
    },
    "workspace.roles": {
      label: "Rols",
      description: "Combina api, collab, worker o executa un sol rol entre gateway, live, search, exchange. El node exchange s’encarrega d’importar i exportar fitxers d’Office. Per defecte s’utilitzen els rols assignats en unir-se al clúster o els tres primers. Configura-ho amb ows start --roles.",
    },
    "workspace.s3.accessKeyId": {
      label: "ID de clau d’accés",
      description: "ID de la clau d’accés a l’emmagatzematge. Si s’omet, s’utilitzen les credencials detectades per les eines d’AWS.",
    },
    "workspace.s3.bucket": {
      label: "Contenidor",
      description: "Contenidor existent on desar el contingut dels fitxers.",
    },
    "workspace.s3.endpoint": {
      label: "Adreça de l’emmagatzematge d’objectes",
      description: "Adreça de l’emmagatzematge compatible amb S3, com ara http://seaweedfs:8333. Deixa-la en blanc per a Amazon S3.",
    },
    "workspace.s3.pathStyle": {
      label: "Contenidor al camí",
      description: "Inclou el nom del contenidor al camí de l’URL. S’activa per defecte si s’indica una adreça d’emmagatzematge.",
    },
    "workspace.s3.prefix": {
      label: "Prefix de clau",
      description: "S’afegeix al davant de cada clau que escriu l’espai de treball per poder compartir el contenidor.",
    },
    "workspace.s3.region": {
      label: "Regió de l’emmagatzematge d’objectes",
      description: "Regió on es troba el contenidor.",
    },
    "workspace.s3.secretAccessKey": {
      label: "Clau d’accés secreta",
      description: "Part secreta d’aquest parell de claus d’accés.",
    },
    "workspace.secretKey": {
      label: "Clau secreta",
      description: "Clau de 32 bytes codificada en Base64 per xifrar secrets. Si s’omet, el servidor en desa una al directori de dades.",
    },
    "workspace.service.lanHttps": {
      label: "HTTPS a la xarxa local",
      description: "Inicia el servei del sistema instal·lat amb escolta HTTPS a l’adreça IPv4 privada registrada.",
    },
    "workspace.servicesOff": {
      label: "Serveis desactivats",
      description: "Indica els serveis desactivats per ID de mòdul, com ara chat. Se’n bloquegen les funcions, se’n retiren les aplicacions del llançador i se n’aturen les tasques. El resum d’administració indica els serveis essencials que no es poden desactivar.",
    },
    "workspace.startPage": {
      label: "Pàgina d’inici",
      description: "ID de l’aplicació que s’obre en iniciar la sessió (drive, chat, mail, calendar, tasks, meet, sites) o company per a la pàgina d’empresa. Per defecte s’obre aquesta pàgina si està designada i publicada amb sites.home.landing actiu. Si no, s’obre Drive.",
    },
    "workspace.startPage.personal": {
      label: "Permet que els membres triïn la pàgina d’inici",
      description: "Permet triar una pàgina d’inici a Configuració › General. Si es desactiva, tothom utilitza la de l’organització o del grup.",
    },
    "workspace.storage": {
      label: "Emmagatzematge",
      description: "Desa els fitxers al directori local de dades o en un emmagatzematge d’objectes compatible amb S3 compartit entre diversos equips.",
      options: { "local": "Emmagatzematge local", "s3": "Emmagatzematge d’objectes S3" },
    },
    "workspace.testing": {
      label: "Proves",
      description: "Afegeix el necessari per a les proves d’extrem a extrem. No ho activis mai en cap altre context.",
    },
    "workspace.trustedOrigins": {
      label: "Adreces de confiança de l’espai de treball",
      description: "Orígens HTTP o HTTPS addicionals exactes per accedir a l’espai. Els enllaços i les crides de retorn usen l’adreça principal.",
    },
    "workspace.trustedProxies": {
      label: "Servidors intermediaris de confiança",
      description: "Adreces IP o intervals CIDR de servidors intermediaris inversos amb capçalera X-Forwarded-Proto fiable per comprovar el xifratge (p. ex., 127.0.0.1, 10.0.0.0/8). En blanc, no es confia en cap capçalera reenviada.",
    },
    "workspace.url": {
      label: "Adreça",
      description: "Adreça per obrir l’espai de treball.",
    },
    "workspace.webRoot": {
      label: "Pàgina web",
      description: "Pàgina compilada que el servidor envia als navegadors. Sense ella, només ofereix l’API.",
    },
    "workspace.webhooks.privateAddresses": {
      label: "Lliuraments a xarxes privades",
      description: "Permet subscripcions externes i crides de retorn a xarxes privades de l’empresa (10.0.0.0/8, 172.16.0.0/12, 192.168.0.0/16, fc00::/7). Si es desactiva, només s’accedeix a Internet pública. Sempre s’exclouen les adreces de bucle local i d’enllaç local usades per a metadades del núvol.",
    },
    "workspace.worker": {
      label: "Procés en segon pla",
      description: "Lliura esdeveniments i executa tasques. Usa embedded amb l’API, off només per a l’API o only només per al procés de tasques. Els processos comparteixen les cues.",
      options: { "embedded": "En el mateix procés que l’API", "off": "Només API", "only": "Només procés en segon pla" },
    },
    "workspace.workerInterval": {
      label: "Interval de consulta del procés en segon pla",
      description: "Interval en mil·lisegons per cercar tasques quan no es reben avisos.",
    },
  },
  "it-IT": {
    "workspace.phoneBinary": {
      label: "Eseguibile del servizio telefonico",
      description: "Percorso facoltativo dell’eseguibile del servizio nativo OWS Phone.",
    },
    "workspace.phoneSipBind": {
      label: "Indirizzo di ascolto SIP",
      description: "Indirizzo e porta UDP locali per le connessioni SIP attendibili.",
    },
    "workspace.phoneTlsBind": {
      label: "Indirizzo di ascolto SIP sicuro",
      description: "Indirizzo e porta locali facoltativi per le connessioni SIP in entrata tramite TLS.",
    },
    "workspace.phoneTlsCert": {
      label: "Certificato SIP",
      description: "Percorso della catena di certificati PEM per il servizio di ascolto SIP sicuro.",
    },
    "workspace.phoneTlsKey": {
      label: "File della chiave privata SIP",
      description: "Percorso locale della chiave privata PEM per il servizio di ascolto SIP sicuro.",
    },
    "workspace.phoneTlsCa": {
      label: "Autorità di certificazione SIP attendibili",
      description: "Percorso facoltativo del pacchetto di certificati attendibili PEM da usare al posto dei certificati radice predefiniti.",
    },
    "workspace.phonePublicIp": {
      label: "IP pubblico del servizio telefonico",
      description: "Indirizzo IP comunicato ai sistemi telefonici remoti.",
    },
    "workspace.phoneHosts": {
      label: "Destinazioni SIP",
      description: "Nomi host SIP consentiti con porte facoltative, separati da virgole.",
    },
    "workspace.phoneSources": {
      label: "Reti SIP in entrata",
      description: "Reti di segnalazione attendibili in notazione CIDR, separate da virgole.",
    },
    "workspace.phoneMedia": {
      label: "Reti multimediali per la telefonia",
      description: "Reti RTP consentite in notazione CIDR, separate da virgole.",
    },
    "workspace.phonePorts": {
      label: "Porte UDP per la telefonia",
      description: "Intervallo facoltativo di porte UDP per i flussi multimediali. Separa la prima e l’ultima porta con un trattino.",
    },
    "workspace.androidApps": {
      label: "App Android",
      description: "App Android che aprono i link dell’area. Specifica il pacchetto e l’impronta SHA-256 del certificato di firma, ad esempio com.example.workspace@AB:CD:….",
    },
    "workspace.appleApps": {
      label: "App iOS",
      description: "App iOS che aprono i link dell’area. Specifica ID team e ID bundle, ad esempio ABCDE12345.com.example.workspace.",
    },
    "workspace.auth": {
      label: "Metodo di accesso",
      description: "Usa local per un’area personale, oidc per il provider di identità aziendale o accounts per gli account gestiti dall’area.",
      options: { "local": "Area personale", "oidc": "Accesso aziendale (OIDC)", "accounts": "Account dell’area di lavoro" },
    },
    "workspace.brand.color": {
      label: "Colore del marchio",
      description: "Colore principale dell’organizzazione in #rrggbb. Le tonalità chiare e scure sono calcolate automaticamente. Se come testo o sfondo ostacola la lettura, viene rifiutato mostrando il contrasto misurato (4.5:1, WCAG 2.2). Se vuoto, resta il colore originale.",
    },
    "workspace.brand.font": {
      label: "Carattere",
      description: "default mantiene il carattere dell’interfaccia, system usa quello del dispositivo e serif un carattere locale con grazie. Nessun carattere viene scaricato da altri siti.",
      options: { "default": "Predefinito dell’interfaccia", "system": "Carattere del dispositivo", "serif": "Con grazie" },
    },
    "workspace.brand.imageHeight": {
      label: "Altezza massima dell’immagine del brand",
      description: "Altezza massima del logo o dell’icona in pixel. Il valore predefinito è 132, come per i loghi personalizzati in Google Workspace.",
    },
    "workspace.brand.imageKilobytes": {
      label: "Dimensione massima dell’immagine del brand",
      description: "Dimensione massima di logo o icona in KB. Il valore predefinito di 10 segue il limite di Microsoft 365 per i loghi aziendali. Google Workspace non pubblica un limite.",
    },
    "workspace.brand.imageWidth": {
      label: "Larghezza massima dell’immagine del brand",
      description: "Larghezza massima del logo o dell’icona in pixel. Il valore predefinito è 320, come per i loghi personalizzati in Google Workspace.",
    },
    "workspace.brand.sharedLogo": {
      label: "Logo del tema chiaro",
      description: "Logo predefinito per schede del browser, pagine di accesso, intestazioni e icone piccole. I loghi condivisi dell’organizzazione predefinita sono pubblici.",
    },
    "workspace.brand.sharedLogoDark": {
      label: "Logo del tema scuro",
      description: "Logo condiviso per la modalità scura. Se ce n’è uno solo, vale per entrambi i temi. I loghi condivisi dell’organizzazione predefinita sono pubblici.",
    },
    "workspace.brand.logoDark": {
      label: "Logo dell’intestazione del tema scuro",
      description: "Logo dell’intestazione per il tema scuro. Se assente, si usa quello normale.",
    },
    "workspace.brand.markDark": {
      label: "Logo compatto del tema scuro",
      description: "Icona compatta per il tema scuro. Se assente, si usa quella normale.",
    },
    "workspace.brand.favicon": {
      label: "Icona della scheda del browser",
      description: "Icona delle schede del browser. L’impostazione dell’organizzazione predefinita vale anche per la pagina di accesso pubblica.",
    },
    "workspace.brand.signInLogo": {
      label: "Logo di accesso",
      description: "Logo delle pagine di accesso. L’impostazione dell’organizzazione predefinita vale anche per la pagina di accesso pubblica.",
    },
    "workspace.brand.signInLogoDark": {
      label: "Logo di accesso del tema scuro",
      description: "Logo delle pagine di accesso in modalità scura. L’impostazione dell’organizzazione predefinita vale anche per la pagina di accesso pubblica.",
    },
    "workspace.brand.productName": {
      label: "Nome del prodotto",
      description: "Nome del prodotto nei titoli e nelle pagine di accesso. L’impostazione dell’organizzazione predefinita vale anche per la pagina di accesso pubblica.",
    },
    "workspace.brand.logo": {
      label: "Logo dell’intestazione",
      description: "Logo dell’organizzazione accanto all’account in ogni intestazione. admin.brand.image.set salva il riferimento a un’immagine raster dell’area, soggetta ai limiti seguenti. Gli SVG statici sono convertiti in PNG. Non configurabile con variabili d’ambiente.",
    },
    "workspace.brand.mark": {
      label: "Logo compatto",
      description: "Piccola immagine quasi quadrata per spazi ridotti, come l’intestazione sul telefono. Stessa archiviazione e limiti del logo.",
    },
    "workspace.brand.name": {
      label: "Nome del marchio",
      description: "Nome dell’organizzazione accanto al logo o al suo posto se manca. Massimo 200 caratteri. Se vuoto, vengono mostrati solo i nomi dell’area.",
    },
    "workspace.brand.navigation": {
      label: "Link di navigazione",
      description: "Link aggiunti all’avvio delle app in ordine, con etichetta, barra verticale e indirizzo (Intranet|https://intranet.example). Fino a 12 pagine dell’area (#/…) o indirizzi https.",
    },
    "workspace.brand.shape": {
      label: "Forma degli angoli",
      description: "default mantiene gli angoli dell’interfaccia, soft li arrotonda leggermente e square li rende retti. I ritratti restano circolari.",
      options: { "default": "Predefinito dell’interfaccia", "soft": "Leggermente arrotondati", "square": "Retti" },
    },
    "workspace.desktopPackages": {
      label: "App desktop",
      description: "Cartella con desktop.json, la relativa firma e i pacchetti di installazione dell’app desktop, se è l’area a distribuirli. Senza di essa, l’app corrispondente a questa versione viene scaricata da dove la pubblica il progetto.",
    },
    "workspace.interface.pack": {
      label: "Pacchetto dell’interfaccia",
      description: "Layout e aspetto comuni all’organizzazione (ad esempio google o slack). Gruppi e persone non possono modificarli per garantire un layout condiviso.",
    },
    "workspace.interface.theme": {
      label: "Tema dell’interfaccia",
      description: "Preferenza di colore personale. system segue il dispositivo, light mantiene il tema chiaro e dark quello scuro.",
      options: { "system": "Segui il sistema", "light": "Chiaro", "dark": "Scuro" },
    },
    "workspace.interface.palette": {
      label: "Tavolozza dei colori",
      description: "Tavolozza del pacchetto di interfaccia attivo (ad esempio blue, slate, emerald, plum). Gli amministratori possono impostare il valore predefinito e bloccarlo per i membri.",
    },
    "workspace.interface.layout": {
      label: "Layout personale dell’interfaccia",
      description: "Preferenze personali di layout in JSON per ID pacchetto, come le app fissate o rimosse dalla barra di navigazione.",
    },
    "workspace.bus": {
      label: "Bus di messaggi",
      description: "Su una sola macchina si usa la memoria per impostazione predefinita. Per un cluster usa un indirizzo condiviso Redis o Valkey compatibile con redis:// o rediss://. Separa i nodi con virgole. L’indirizzo può contenere una password.",
    },
    "workspace.chatBatchReads": {
      label: "Raggruppa le conferme di lettura della chat",
      description: "Funzione sperimentale che riunisce conferme di lettura indipendenti in una transazione PostgreSQL.",
    },
    "workspace.chatWriters": {
      label: "Processi di scrittura della chat",
      description: "Numero di processi API che ripartiscono le scritture per conversazione con hashing coerente. Con un nodo preferito il valore predefinito è uno, altrimenti si usa la rotazione normale.",
    },
    "workspace.chatWriterNode": {
      label: "Nodo preferito per la scrittura della chat",
      description: "ID del nodo del cluster preferito per scrivere conversazioni. Se non disponibile, il gateway usa altri processi API pronti.",
    },
    "workspace.liveDedicated": {
      label: "Processi dedicati in tempo reale",
      description: "Richiede processi dedicati in tempo reale per WebSocket, senza ricorrere ai processi API.",
    },
    "workspace.liveDirect": {
      label: "Consegna diretta in tempo reale",
      description: "Indirizza eventi privati e messaggi tra due persone ai canali dei destinatari. Attiva solo dopo aver aggiornato tutti i processi del cluster.",
    },
    "workspace.liveRouter": {
      label: "Indice delle sottoscrizioni in tempo reale",
      description: "Percorso di un file ows_live.wasm attendibile. Lascia vuoto per esaminare le sottoscrizioni nel processo API.",
    },
    "workspace.configFile": {
      label: "File di distribuzione",
      description: "File JSON delle impostazioni per chiave. Viene letto prima delle variabili d’ambiente, che hanno la precedenza.",
    },
    "workspace.coversUrl": {
      label: "Indirizzo del servizio copertine",
      description: "Servizio facoltativo che crea copertine dal contenuto salvato e file immagine per i programmi.",
    },
    "workspace.coversDebounceSeconds": {
      label: "Attesa per aggiornare la copertina (secondi)",
      description: "Secondi di pausa dalle modifiche continue prima di rigenerare la copertina esistente in background (da 0 a 300).",
    },
    "workspace.data": {
      label: "Directory dei dati",
      description: "Posizione sul server dei file caricati e convertiti e, se si usa SQLite, dei database.",
    },
    "workspace.dataSync.sqliteDirs": {
      label: "Directory di sincronizzazione dati SQLite",
      description: "Elenco facoltativo di directory consentite per la sincronizzazione SQLite di organizzazione e reparti. La directory dei dati dell’area è sempre vietata.",
    },
    "workspace.database": {
      label: "Database",
      description: "Database che conserva i dati dell’area di lavoro.",
      options: { "sqlite": "SQLite", "postgres": "PostgreSQL" },
    },
    "workspace.ocrPort": {
      label: "Porta OCR locale",
      description: "Il servizio OCR facoltativo ascolta su questa porta all’indirizzo di loopback del computer.",
    },
    "workspace.ocrRegion": {
      label: "Regione del servizio OCR locale",
      description: "Regione in cui il servizio locale elabora le immagini caricate e le pagine scansionate.",
    },
    "workspace.searchEngine": {
      label: "Ricerca per parole chiave",
      description: "Usa l’indice Tantivy integrato, cerca direttamente nel database o invia le query a nodi di ricerca dedicati.",
      options: { "tantivy": "Indice Tantivy integrato", "database": "Database dell’area di lavoro", "replicas": "Nodi di ricerca dedicati" },
    },
    "workspace.databaseFailoverWait": {
      label: "Attesa per il failover",
      description: "Secondi di attesa del server primario PostgreSQL durante il failover prima di rifiutare la chiamata con possibilità di riprovare.",
    },
    "workspace.databasePool": {
      label: "Connessioni PostgreSQL",
      description: "Numero massimo di connessioni PostgreSQL mantenute da ciascun processo.",
    },
    "workspace.databaseReplicaUrl": {
      label: "Indirizzo della replica PostgreSQL",
      description: "Indirizzo della replica di lettura PostgreSQL per report e altre letture che ammettono un lieve ritardo. Contiene una password.",
    },
    "workspace.databaseUrl": {
      label: "Indirizzo PostgreSQL",
      description: "Indirizzo del database PostgreSQL. Contiene una password.",
    },
    "workspace.feedbackIssueToken": {
      label: "Token per le segnalazioni",
      description: "Token Bearer facoltativo inviato a WORKSPACE_FEEDBACK_ISSUE_URL quando si replicano i feedback sul prodotto. Non viene mai registrato né restituito ai client.",
    },
    "workspace.feedbackIssueUrl": {
      label: "Webhook per le segnalazioni",
      description: "Webhook HTTP o HTTPS facoltativo per ricevere riepiloghi dei feedback sul prodotto privi di dati sensibili. Ogni invio viene salvato localmente anche senza webhook.",
    },
    "workspace.drainSeconds": {
      label: "Attesa prima dell’arresto",
      description: "Secondi di attesa all’arresto per completare richieste e attività in corso prima di riassegnare le restanti ad altri processi.",
    },
    "workspace.embedOrigins": {
      label: "Origini dei portali di incorporamento",
      description: "Origini HTTPS esatte in cui incorporare il selettore e l’editor dell’organizzazione. Per lo sviluppo locale è ammesso HTTP su loopback.",
    },
    "workspace.events.storageDays": {
      label: "Conservazione dell’attività lavorativa",
      description: "Definisce la cronologia dell’area di lavoro e la durata degli eventi distribuiti. Riducendola si eliminano definitivamente gli eventi meno recenti alla prossima pulizia. Estenderla non li recupera. Audit e riproduzione delle sottoscrizioni hanno regole proprie.",
      options: { "30": "30 giorni", "90": "90 giorni", "180": "180 giorni", "365": "365 giorni" },
    },
    "workspace.events.retentionDays": {
      label: "Giorni per rileggere gli eventi",
      description: "Giorni in cui un’app o un amministratore può rileggere gli eventi dell’organizzazione da un cursore per recuperare quelli persi da una sottoscrizione.",
    },
    "workspace.gateway.tlsCertificate": {
      label: "Certificato del gateway",
      description: "File PEM del certificato TLS del gateway. Senza certificato e chiave si usa HTTP in chiaro dietro un servizio che gestisce TLS.",
    },
    "workspace.gateway.tlsKey": {
      label: "Chiave del gateway",
      description: "File PEM della chiave privata del gateway.",
    },
    "workspace.journal": {
      label: "Registro delle revoche",
      description: "Ogni revoca e il relativo record di audit vengono copiati subito fuori dalla macchina, in una directory su un altro volume, syslog://host:514 o s3://bucket/prefix. Il ripristino riapplica le revoche successive al backup. Obbligatorio nelle installazioni aziendali.",
    },
    "workspace.log": {
      label: "Formato del registro",
      description: "text produce righe leggibili. json scrive per il raccoglitore un oggetto per riga con ora, livello, messaggio, macchina, ruoli e ID richiesta.",
      options: { "json": "JSON", "text": "Testo" },
    },
    "workspace.logLevel": {
      label: "Livello di registrazione",
      description: "Livello minimo conservato nel registro (error, warn, info, debug).",
      options: { "error": "Errore", "warn": "Avviso", "info": "Informazioni", "debug": "Debug" },
    },
    "workspace.mailBackupDir": {
      label: "Directory dell’archivio di posta",
      description: "Directory facoltativa di archivio o backup della posta, inclusa nei backup online e ripristinata con i dati dell’area.",
    },
    "workspace.mcpAdministration": {
      label: "Amministrazione tramite MCP",
      description: "Consente alle app autorizzate di modificare tramite MCP le impostazioni dell’organizzazione, i membri e i permessi delle app. Se disattivata, nessuna funzione amministrativa è disponibile ai client MCP.",
    },
    "workspace.metrics": {
      label: "Metriche per Prometheus",
      description: "Indirizzo host:port del listener dedicato che risponde a Prometheus su /metrics, ad esempio 127.0.0.1:9464. Non raggiungibile dal punto di ingresso. Disattivato per impostazione predefinita.",
    },
    "workspace.modelProxies": {
      label: "Profili proxy dei modelli",
      description: "Mappa JSON dei nomi dei proxy dei modelli approvati e dei rispettivi URL HTTP, HTTPS o SOCKS5. Le credenziali restano sul server.",
    },
    "workspace.metricsToken": {
      label: "Token delle metriche",
      description: "Token Bearer usato da Prometheus per leggere le metriche. In sua assenza chiunque raggiunga il listener può leggerle.",
    },
    "workspace.modules": {
      label: "Moduli",
      description: "Moduli caricati dal server. Se omesso, li carica tutti. Con none non ne carica nessuno.",
    },
    "workspace.nativeMail.clamavAddr": {
      label: "Indirizzo di ClamAV",
      description: "Indirizzo TCP o socket facoltativo del servizio ausiliario ClamAV usato da `open-workspace-mail`.",
    },
    "workspace.nativeMail.endpoint": {
      label: "Endpoint della posta nativa",
      description: "Indirizzo di connessione dell’area a `open-workspace-mail` (`unix:///...`, `http://...`, `https://...`).",
    },
    "workspace.nativeMail.engine": {
      label: "Motore di posta",
      description: "Motore di posta su server proprio `native` (`open-workspace-mail`).",
      options: { "native": "Motore nativo" },
    },
    "workspace.nativeMail.gatewayUrl": {
      label: "URL di callback del gateway di posta nativa",
      description: "URL di base per le chiamate di ritorno di `open-workspace-mail` a `/internal/mail-gateway/v1/*`.",
    },
    "workspace.nativeMail.imapBind": {
      label: "Indirizzo di ascolto IMAP della posta",
      description: "Indirizzo su cui `open-workspace-mail` resta in ascolto per le connessioni IMAP.",
    },
    "workspace.nativeMail.internalSecret": {
      label: "Segreto interno della posta nativa",
      description: "Segreto Bearer condiviso dal server API e da `open-workspace-mail`.",
    },
    "workspace.nativeMail.proxyProtocol": {
      label: "Protocollo PROXY della posta",
      description: "Indica se `open-workspace-mail` attende intestazioni del protocollo HAProxy PROXY sui listener esterni.",
    },
    "workspace.nativeMail.rspamdFailMode": {
      label: "Gestione degli errori di Rspamd",
      description: "Gestione della posta se il servizio ausiliario facoltativo Rspamd non è raggiungibile.",
      options: { "open": "Accetta", "closed": "Rifiuta" },
    },
    "workspace.nativeMail.rspamdUrl": {
      label: "Indirizzo di Rspamd",
      description: "URL facoltativo del servizio ausiliario Rspamd usato da `open-workspace-mail`.",
    },
    "workspace.nativeMail.smtpBind": {
      label: "Indirizzo di ascolto SMTP in entrata",
      description: "Indirizzo su cui `open-workspace-mail` riceve la posta SMTP in entrata.",
    },
    "workspace.nativeMail.submissionBind": {
      label: "Indirizzo di ascolto per l’invio di posta",
      description: "Indirizzo di ascolto di `open-workspace-mail` per l’invio SMTP autenticato.",
    },
    "workspace.nativeMail.testPeerAddr": {
      label: "Indirizzo del nodo di test della posta",
      description: "Sostituisce il nodo in modalità test per simulare il recapito remoto. Solo indirizzi di loopback.",
    },
    "workspace.nativeMail.tlsCert": {
      label: "Certificato TLS della posta",
      description: "Percorso del certificato TLS in formato PEM usato dai listener di `open-workspace-mail`.",
    },
    "workspace.nativeMail.tlsKey": {
      label: "Chiave privata TLS della posta",
      description: "Percorso della chiave privata TLS in formato PEM usata dai listener di `open-workspace-mail`.",
    },
    "workspace.oidc.clientId": {
      label: "ID client",
      description: "ID dell’area di lavoro presso il provider.",
    },
    "workspace.oidc.clientSecret": {
      label: "Segreto client",
      description: "Segreto dell’area di lavoro presso il provider.",
    },
    "workspace.oidc.domains": {
      label: "Domini consentiti",
      description: "Possono accedere solo le persone con un indirizzo email verificato in uno di questi domini.",
    },
    "workspace.oidc.issuer": {
      label: "Provider OpenID Connect",
      description: "Provider di identità usato per l’accesso.",
    },
    "workspace.oidc.name": {
      label: "Nome del provider",
      description: "Nome del provider mostrato sul pulsante di accesso.",
    },
    "workspace.renderPage": {
      label: "Pagina di rendering",
      description: "Pagina compilata che genera le copertine dei file.",
    },
    "workspace.requestLifeDays": {
      label: "Durata delle richieste",
      description: "Giorni di attesa per autorizzazioni, conferme, accessi o eccezioni prima di passare ai decisori successivi o scadere. Il termine è indipendente dalla durata richiesta (AGP-032).",
    },
    "workspace.roles": {
      label: "Ruoli",
      description: "Combina api, collab, worker o esegui un solo ruolo tra gateway, live, search, exchange. Il nodo exchange dedicato gestisce importazioni ed esportazioni Office. Per impostazione predefinita valgono i ruoli scelti all’ingresso nel cluster o i primi tre. Configura con ows start --roles.",
    },
    "workspace.s3.accessKeyId": {
      label: "ID chiave di accesso",
      description: "ID della chiave di accesso all’archivio. Se omesso, si usano le credenziali rilevate dagli strumenti AWS.",
    },
    "workspace.s3.bucket": {
      label: "Bucket",
      description: "Bucket esistente in cui salvare il contenuto dei file.",
    },
    "workspace.s3.endpoint": {
      label: "Indirizzo dell’archivio di oggetti",
      description: "Indirizzo dell’archivio compatibile con S3, ad esempio http://seaweedfs:8333. Lascia vuoto per Amazon S3.",
    },
    "workspace.s3.pathStyle": {
      label: "Bucket nel percorso",
      description: "Inserisce il nome del bucket nel percorso dell’URL. Attivo per impostazione predefinita se si specifica l’indirizzo dell’archivio.",
    },
    "workspace.s3.prefix": {
      label: "Prefisso della chiave",
      description: "Si antepone a ogni chiave scritta dall’area di lavoro per consentire la condivisione del bucket.",
    },
    "workspace.s3.region": {
      label: "Regione dell’archivio di oggetti",
      description: "Regione in cui si trova il bucket.",
    },
    "workspace.s3.secretAccessKey": {
      label: "Chiave di accesso segreta",
      description: "Parte segreta della coppia di chiavi di accesso.",
    },
    "workspace.secretKey": {
      label: "Chiave segreta",
      description: "Chiave di 32 byte codificata in Base64 per cifrare i segreti. Se omessa, il server ne conserva una nella directory dei dati.",
    },
    "workspace.service.lanHttps": {
      label: "HTTPS nella rete locale",
      description: "Avvia il servizio di sistema installato con il listener HTTPS sull’indirizzo IPv4 privato registrato.",
    },
    "workspace.servicesOff": {
      label: "Servizi disattivati",
      description: "Indica i servizi disattivati per ID modulo, ad esempio chat. Le funzioni sono bloccate, le app rimosse dall’avvio e le attività interrotte. La panoramica di amministrazione indica i servizi essenziali che non si possono disattivare.",
    },
    "workspace.startPage": {
      label: "Pagina iniziale",
      description: "ID dell’app da aprire all’accesso (drive, chat, mail, calendar, tasks, meet, sites) o company per la home aziendale. Per impostazione predefinita si apre la home se designata e pubblicata con sites.home.landing attivo, altrimenti Drive.",
    },
    "workspace.startPage.personal": {
      label: "Consenti ai membri di scegliere la pagina iniziale",
      description: "Consente di scegliere la pagina iniziale in Impostazioni › Generali. Se disattivato, tutti usano quella dell’organizzazione o del gruppo.",
    },
    "workspace.storage": {
      label: "Spazio di archiviazione",
      description: "Salva i file nella directory dei dati locale o in un archivio di oggetti compatibile con S3 condiviso tra più macchine.",
      options: { "local": "Archiviazione locale", "s3": "Archiviazione oggetti S3" },
    },
    "workspace.testing": {
      label: "Test",
      description: "Aggiunge le funzioni necessarie ai test end-to-end. Non attivare mai in altri contesti.",
    },
    "workspace.trustedOrigins": {
      label: "Indirizzi attendibili dell’area di lavoro",
      description: "Origini HTTP o HTTPS aggiuntive esatte per accedere all’area. Link e callback usano l’indirizzo principale.",
    },
    "workspace.trustedProxies": {
      label: "Proxy attendibili",
      description: "Indirizzi IP o intervalli CIDR dei proxy inversi di cui si accetta l’intestazione X-Forwarded-Proto per verificare la cifratura (ad esempio 127.0.0.1, 10.0.0.0/8). Se vuoto, nessuna intestazione inoltrata è attendibile.",
    },
    "workspace.url": {
      label: "Indirizzo",
      description: "Indirizzo per aprire l’area di lavoro.",
    },
    "workspace.webRoot": {
      label: "Pagina web",
      description: "Pagina compilata fornita dal server ai browser. Senza di essa è disponibile solo l’API.",
    },
    "workspace.webhooks.privateAddresses": {
      label: "Consegne a reti private",
      description: "Consente sottoscrizioni esterne e callback verso reti private aziendali (10.0.0.0/8, 172.16.0.0/12, 192.168.0.0/16, fc00::/7). Se disattivato, si raggiunge solo Internet pubblica. Gli indirizzi di loopback e link-local usati per i metadati cloud sono sempre esclusi.",
    },
    "workspace.worker": {
      label: "Processo in background",
      description: "Distribuisce eventi ed esegue attività. Usa embedded insieme all’API, off per la sola API o only per il solo processo in background. I processi condividono le code.",
      options: { "embedded": "Nello stesso processo dell’API", "off": "Solo API", "only": "Solo processo in background" },
    },
    "workspace.workerInterval": {
      label: "Intervallo di controllo del processo in background",
      description: "Intervallo in millisecondi per cercare attività in assenza di notifiche.",
    },
  },
  "pt-BR": {
    "workspace.phoneBinary": {
      label: "Executável do serviço de telefonia",
      description: "Caminho opcional para o executável do serviço nativo OWS Phone.",
    },
    "workspace.phoneSipBind": {
      label: "Endereço de escuta SIP",
      description: "Endereço e porta UDP locais para conexões SIP confiáveis.",
    },
    "workspace.phoneTlsBind": {
      label: "Endereço de escuta SIP segura",
      description: "Endereço e porta locais opcionais para conexões SIP de entrada via TLS.",
    },
    "workspace.phoneTlsCert": {
      label: "Certificado SIP",
      description: "Caminho da cadeia de certificados PEM para a escuta SIP segura.",
    },
    "workspace.phoneTlsKey": {
      label: "Arquivo de chave privada SIP",
      description: "Caminho local da chave privada PEM para a escuta SIP segura.",
    },
    "workspace.phoneTlsCa": {
      label: "Autoridades de certificação SIP confiáveis",
      description: "Caminho opcional do pacote de certificados confiáveis em PEM que substitui os certificados raiz padrão.",
    },
    "workspace.phonePublicIp": {
      label: "IP público do serviço de telefonia",
      description: "Endereço IP anunciado aos sistemas de telefonia remotos.",
    },
    "workspace.phoneHosts": {
      label: "Destinos SIP",
      description: "Nomes de host SIP permitidos com portas opcionais, separados por vírgulas.",
    },
    "workspace.phoneSources": {
      label: "Redes SIP de entrada",
      description: "Redes de sinalização confiáveis em notação CIDR, separadas por vírgulas.",
    },
    "workspace.phoneMedia": {
      label: "Redes de mídia de telefonia",
      description: "Redes RTP permitidas em notação CIDR, separadas por vírgulas.",
    },
    "workspace.phonePorts": {
      label: "Portas UDP de telefonia",
      description: "Intervalo opcional de portas UDP para mídia. Separe as portas inicial e final com um hífen.",
    },
    "workspace.androidApps": {
      label: "Apps Android",
      description: "Apps Android que abrem links do espaço. Informe o pacote e a impressão digital SHA-256 do certificado de assinatura, como com.example.workspace@AB:CD:….",
    },
    "workspace.appleApps": {
      label: "Apps iOS",
      description: "Apps iOS que abrem links do espaço. Informe o ID da equipe e o ID do pacote, como ABCDE12345.com.example.workspace.",
    },
    "workspace.auth": {
      label: "Método de login",
      description: "Use local para um espaço pessoal, oidc para o provedor de identidade da empresa ou accounts para contas gerenciadas pelo espaço.",
      options: { "local": "Espaço pessoal", "oidc": "Login corporativo (OIDC)", "accounts": "Contas do espaço de trabalho" },
    },
    "workspace.brand.color": {
      label: "Cor da marca",
      description: "Cor principal da organização em #rrggbb. Os tons claros e escuros são calculados a partir dela. Se dificultar a leitura como texto ou fundo, a cor é recusada e o contraste medido é exibido (4.5:1, WCAG 2.2). Em branco, mantém a cor original.",
    },
    "workspace.brand.font": {
      label: "Fonte",
      description: "default mantém a fonte da interface, system usa a do dispositivo e serif uma fonte local com serifa. Nunca são baixadas fontes de outros sites.",
      options: { "default": "Padrão da interface", "system": "Fonte do dispositivo", "serif": "Com serifa" },
    },
    "workspace.brand.imageHeight": {
      label: "Altura máxima da imagem da marca",
      description: "Altura máxima do logotipo ou ícone em pixels. Por padrão 132, como na exibição de logotipos personalizados no Google Workspace.",
    },
    "workspace.brand.imageKilobytes": {
      label: "Tamanho máximo da imagem da marca",
      description: "Tamanho máximo do logotipo ou ícone em KB. O padrão de 10 segue o limite do Microsoft 365 para logotipos de organização. O Google Workspace não publica esse limite.",
    },
    "workspace.brand.imageWidth": {
      label: "Largura máxima da imagem da marca",
      description: "Largura máxima do logotipo ou ícone em pixels. Por padrão 320, como na exibição de logotipos personalizados no Google Workspace.",
    },
    "workspace.brand.sharedLogo": {
      label: "Logotipo do tema claro",
      description: "Logotipo padrão para guias do navegador, páginas de login, cabeçalhos e ícones pequenos. Os logotipos compartilhados da organização padrão são públicos.",
    },
    "workspace.brand.sharedLogoDark": {
      label: "Logotipo do tema escuro",
      description: "Logotipo compartilhado do modo escuro. Um único logotipo serve aos dois temas. Os logotipos compartilhados da organização padrão são públicos.",
    },
    "workspace.brand.logoDark": {
      label: "Logotipo do cabeçalho do tema escuro",
      description: "Logotipo do cabeçalho no tema escuro. Por padrão, usa o logotipo normal.",
    },
    "workspace.brand.markDark": {
      label: "Logotipo compacto do tema escuro",
      description: "Ícone compacto no tema escuro. Por padrão, usa o ícone normal.",
    },
    "workspace.brand.favicon": {
      label: "Ícone da guia do navegador",
      description: "Ícone das guias do navegador. A configuração da organização padrão também vale para a página pública de login.",
    },
    "workspace.brand.signInLogo": {
      label: "Logotipo de login",
      description: "Logotipo das páginas de entrada. A configuração da organização padrão também vale para a página pública de login.",
    },
    "workspace.brand.signInLogoDark": {
      label: "Logotipo de login do tema escuro",
      description: "Logotipo das páginas de entrada no modo escuro. A configuração da organização padrão também vale para a página pública de login.",
    },
    "workspace.brand.productName": {
      label: "Nome do produto",
      description: "Nome do produto nos títulos e nas páginas de entrada. A configuração da organização padrão também vale para a página pública de login.",
    },
    "workspace.brand.logo": {
      label: "Logotipo do cabeçalho",
      description: "Logotipo ao lado da conta em cada cabeçalho. admin.brand.image.set grava a referência a uma imagem raster do espaço com os limites abaixo. Arquivos SVG estáticos são convertidos em PNG. Não pode ser definido por variável de ambiente.",
    },
    "workspace.brand.mark": {
      label: "Logotipo compacto",
      description: "Imagem pequena quase quadrada para quando o logotipo não cabe, como no cabeçalho do celular. Mesmo armazenamento e limites do logotipo.",
    },
    "workspace.brand.name": {
      label: "Nome da marca",
      description: "Nome da organização ao lado do logotipo ou no lugar dele se não houver um. Até 200 caracteres. Se vazio, aparecem apenas os nomes do espaço.",
    },
    "workspace.brand.navigation": {
      label: "Links de navegação",
      description: "Links do inicializador em ordem, com rótulo, barra vertical e endereço (Intranet|https://intranet.example). Até 12 páginas do espaço (#/…) ou endereços https.",
    },
    "workspace.brand.shape": {
      label: "Forma dos cantos",
      description: "default mantém os cantos da interface, soft arredonda todos levemente e square mantém ângulos retos. Os retratos continuam circulares.",
      options: { "default": "Padrão da interface", "soft": "Levemente arredondados", "square": "Retos" },
    },
    "workspace.desktopPackages": {
      label: "App para computador",
      description: "Pasta com desktop.json, a assinatura dele e os pacotes de instalação do app para computador, quando o próprio espaço faz a distribuição. Sem ela, o app correspondente a esta versão é baixado de onde o projeto o publica.",
    },
    "workspace.interface.pack": {
      label: "Pacote de interface",
      description: "Layout e aparência de toda a organização (como google ou slack). Grupos e pessoas não podem alterá-los para que todos usem o mesmo layout.",
    },
    "workspace.interface.theme": {
      label: "Tema de aparência",
      description: "Preferência pessoal de cores. system segue o dispositivo, light mantém o modo claro e dark o escuro.",
      options: { "system": "Seguir o sistema", "light": "Claro", "dark": "Escuro" },
    },
    "workspace.interface.palette": {
      label: "Paleta de cores",
      description: "Paleta do pacote de interface ativo (como blue, slate, emerald, plum). Os administradores podem definir o padrão e bloquear mudanças por membros.",
    },
    "workspace.interface.layout": {
      label: "Layout pessoal da interface",
      description: "Preferências de layout em JSON por ID de pacote, como apps fixados ou desafixados na barra de navegação.",
    },
    "workspace.bus": {
      label: "Barramento de mensagens",
      description: "Em uma máquina, usa a memória por padrão. Em um cluster, use um endereço compartilhado do Redis ou do Valkey compatível com redis:// ou rediss://. Separe nós com vírgulas. O endereço pode incluir uma senha.",
    },
    "workspace.chatBatchReads": {
      label: "Agrupar marcações de leitura do chat",
      description: "Recurso experimental que agrupa marcações de leitura independentes em uma transação do PostgreSQL.",
    },
    "workspace.chatWriters": {
      label: "Processos de gravação do chat",
      description: "Número de processos de API que distribuem gravações por conversa com hash consistente. Por padrão, um se houver nó preferencial. Caso contrário, usa a rotação normal.",
    },
    "workspace.chatWriterNode": {
      label: "Nó preferencial de gravação do chat",
      description: "ID do nó preferencial do cluster para gravar conversas. Se indisponível, o gateway usa outros processos de API prontos.",
    },
    "workspace.liveDedicated": {
      label: "Processos dedicados em tempo real",
      description: "Exige processos dedicados em tempo real para WebSocket, sem recorrer aos processos de API.",
    },
    "workspace.liveDirect": {
      label: "Entrega direta em tempo real",
      description: "Envia eventos privados e mensagens entre duas pessoas aos canais dos destinatários. Ative somente após atualizar todos os processos do cluster.",
    },
    "workspace.liveRouter": {
      label: "Índice de assinaturas em tempo real",
      description: "Caminho de um arquivo ows_live.wasm confiável. Deixe em branco para verificar assinaturas no processo de API.",
    },
    "workspace.configFile": {
      label: "Arquivo de implantação",
      description: "Arquivo JSON com configurações por chave. É lido antes das variáveis de ambiente, que têm prioridade.",
    },
    "workspace.coversUrl": {
      label: "Endereço do serviço de capas",
      description: "Serviço opcional que cria capas a partir do conteúdo salvo e arquivos de imagem para programas.",
    },
    "workspace.coversDebounceSeconds": {
      label: "Espera para atualizar a capa (segundos)",
      description: "Segundos de pausa nas edições contínuas antes de recriar a capa existente em segundo plano (0 a 300).",
    },
    "workspace.data": {
      label: "Diretório de dados",
      description: "Local em que o servidor armazena os arquivos enviados e convertidos e, com SQLite, os bancos de dados.",
    },
    "workspace.dataSync.sqliteDirs": {
      label: "Diretórios de sincronização de dados SQLite",
      description: "Lista opcional de diretórios permitidos para sincronização SQLite da organização e dos departamentos. O diretório de dados do espaço é sempre bloqueado.",
    },
    "workspace.database": {
      label: "Banco de dados",
      description: "Banco de dados que armazena os dados do espaço de trabalho.",
      options: { "sqlite": "SQLite", "postgres": "PostgreSQL" },
    },
    "workspace.ocrPort": {
      label: "Porta OCR local",
      description: "O serviço OCR opcional escuta nesta porta no endereço de loopback da máquina.",
    },
    "workspace.ocrRegion": {
      label: "Região do OCR local",
      description: "Região onde o serviço local processa as imagens enviadas e as páginas digitalizadas.",
    },
    "workspace.searchEngine": {
      label: "Pesquisa por palavras-chave",
      description: "Use o índice Tantivy integrado, pesquise diretamente no banco de dados ou envie consultas a nós de pesquisa dedicados.",
      options: { "tantivy": "Índice Tantivy integrado", "database": "Banco de dados do espaço de trabalho", "replicas": "Nós de pesquisa dedicados" },
    },
    "workspace.databaseFailoverWait": {
      label: "Espera de failover",
      description: "Segundos de espera pelo servidor primário do PostgreSQL no failover antes de recusar a chamada com opção de tentar novamente.",
    },
    "workspace.databasePool": {
      label: "Conexões do PostgreSQL",
      description: "Máximo de conexões com o PostgreSQL mantidas por processo.",
    },
    "workspace.databaseReplicaUrl": {
      label: "Endereço da réplica do PostgreSQL",
      description: "Endereço da réplica de leitura do PostgreSQL para relatórios e outras consultas que toleram um pequeno atraso. Contém uma senha.",
    },
    "workspace.databaseUrl": {
      label: "Endereço do PostgreSQL",
      description: "Endereço do banco de dados PostgreSQL. Contém uma senha.",
    },
    "workspace.feedbackIssueToken": {
      label: "Token de solicitações de feedback",
      description: "Token Bearer opcional enviado a WORKSPACE_FEEDBACK_ISSUE_URL ao replicar feedback do produto. Nunca é registrado nem devolvido aos clientes.",
    },
    "workspace.feedbackIssueUrl": {
      label: "Webhook de solicitações de feedback",
      description: "Webhook HTTP ou HTTPS opcional para receber resumos de feedback do produto sem dados confidenciais. Tudo é salvo localmente mesmo sem configurar o webhook.",
    },
    "workspace.drainSeconds": {
      label: "Espera antes da parada",
      description: "Segundos de espera na parada para concluir solicitações e tarefas em andamento antes de devolver as restantes a outros processos.",
    },
    "workspace.embedOrigins": {
      label: "Origens de portais incorporados",
      description: "Origens HTTPS exatas autorizadas a incorporar o seletor e o editor da organização. No desenvolvimento local, aceita HTTP em loopback.",
    },
    "workspace.events.storageDays": {
      label: "Retenção de atividades de trabalho",
      description: "Define o histórico do painel de trabalho e a duração dos eventos distribuídos. Reduzir o prazo exclui permanentemente os eventos antigos na próxima limpeza. Ampliá-lo não os recupera. A auditoria e a reprodução de assinaturas têm regras próprias.",
      options: { "30": "30 dias", "90": "90 dias", "180": "180 dias", "365": "365 dias" },
    },
    "workspace.events.retentionDays": {
      label: "Dias para reler eventos",
      description: "Dias em que um app ou administrador pode reler eventos da organização a partir de um cursor para recuperar os perdidos por uma assinatura.",
    },
    "workspace.gateway.tlsCertificate": {
      label: "Certificado do gateway",
      description: "Arquivo PEM do certificado TLS do gateway. Sem certificado e chave, use HTTP sem criptografia atrás de um serviço que forneça TLS.",
    },
    "workspace.gateway.tlsKey": {
      label: "Chave do gateway",
      description: "Arquivo PEM da chave privada do gateway.",
    },
    "workspace.journal": {
      label: "Diário de revogações",
      description: "Cada revogação e seu registro de auditoria são copiados na hora para fora da máquina, em um diretório de outro volume, syslog://host:514 ou s3://bucket/prefix. A restauração reaplica revogações posteriores ao backup. Obrigatório em implantações empresariais.",
    },
    "workspace.log": {
      label: "Formato do registro",
      description: "text gera linhas legíveis. json grava para o coletor um objeto por linha com hora, nível, mensagem, máquina, funções e ID da solicitação.",
      options: { "json": "JSON", "text": "Texto" },
    },
    "workspace.logLevel": {
      label: "Nível de registro",
      description: "Nível mínimo mantido no registro (error, warn, info, debug).",
      options: { "error": "Erro", "warn": "Aviso", "info": "Informações", "debug": "Depuração" },
    },
    "workspace.mailBackupDir": {
      label: "Diretório de arquivamento de e-mail",
      description: "Diretório opcional de arquivo ou backup de e-mail incluído nos backups online e restaurado com os dados do espaço.",
    },
    "workspace.mcpAdministration": {
      label: "Administração via MCP",
      description: "Permite que apps autorizados alterem via MCP as configurações da organização, os membros e as permissões dos apps. Se desativada, os clientes MCP não recebem funções administrativas.",
    },
    "workspace.metrics": {
      label: "Métricas do Prometheus",
      description: "Endereço host:port da interface exclusiva que responde ao Prometheus em /metrics, como 127.0.0.1:9464. Inacessível pelo ponto de entrada. Desativado por padrão.",
    },
    "workspace.modelProxies": {
      label: "Perfis de proxy dos modelos",
      description: "Mapa JSON de nomes de proxies de modelos aprovados para URLs HTTP, HTTPS ou SOCKS5. As credenciais permanecem no servidor.",
    },
    "workspace.metricsToken": {
      label: "Token de métricas",
      description: "Token Bearer usado pelo Prometheus para ler métricas. Sem ele, qualquer pessoa com acesso à interface pode lê-las.",
    },
    "workspace.modules": {
      label: "Módulos",
      description: "Módulos carregados pelo servidor. Se omitido, carrega todos. Com none, nenhum.",
    },
    "workspace.nativeMail.clamavAddr": {
      label: "Endereço do ClamAV",
      description: "Endereço TCP ou de socket opcional do serviço auxiliar ClamAV usado por `open-workspace-mail`.",
    },
    "workspace.nativeMail.endpoint": {
      label: "Endpoint do e-mail nativo",
      description: "Endereço de conexão do espaço ao `open-workspace-mail` (`unix:///...`, `http://...`, `https://...`).",
    },
    "workspace.nativeMail.engine": {
      label: "Mecanismo de e-mail",
      description: "Mecanismo de e-mail auto-hospedado `native` (`open-workspace-mail`).",
      options: { "native": "Mecanismo nativo" },
    },
    "workspace.nativeMail.gatewayUrl": {
      label: "URL de retorno do gateway de e-mail nativo",
      description: "URL base das chamadas de retorno de `open-workspace-mail` para `/internal/mail-gateway/v1/*`.",
    },
    "workspace.nativeMail.imapBind": {
      label: "Endereço de escuta IMAP do e-mail",
      description: "Endereço em que `open-workspace-mail` escuta conexões IMAP.",
    },
    "workspace.nativeMail.internalSecret": {
      label: "Segredo interno do e-mail nativo",
      description: "Segredo Bearer compartilhado pelo servidor de API e `open-workspace-mail`.",
    },
    "workspace.nativeMail.proxyProtocol": {
      label: "Protocolo PROXY de e-mail",
      description: "Indica se `open-workspace-mail` espera cabeçalhos do protocolo HAProxy PROXY nas interfaces de escuta externas.",
    },
    "workspace.nativeMail.rspamdFailMode": {
      label: "Ação em caso de falha do Rspamd",
      description: "Como tratar e-mails quando o serviço auxiliar opcional Rspamd está inacessível.",
      options: { "open": "Aceitar", "closed": "Rejeitar" },
    },
    "workspace.nativeMail.rspamdUrl": {
      label: "Endereço do Rspamd",
      description: "URL opcional do serviço auxiliar Rspamd usado por `open-workspace-mail`.",
    },
    "workspace.nativeMail.smtpBind": {
      label: "Endereço de escuta SMTP de entrada",
      description: "Endereço em que `open-workspace-mail` recebe os e-mails SMTP de entrada.",
    },
    "workspace.nativeMail.submissionBind": {
      label: "Endereço de escuta para envio de e-mail",
      description: "Endereço de escuta do `open-workspace-mail` para envio SMTP autenticado.",
    },
    "workspace.nativeMail.testPeerAddr": {
      label: "Endereço do par de teste de e-mail",
      description: "Substitui o endereço do par no modo de teste para simular a entrega remota. Somente loopback.",
    },
    "workspace.nativeMail.tlsCert": {
      label: "Certificado TLS de e-mail",
      description: "Caminho do certificado TLS em formato PEM usado pelas interfaces de escuta de `open-workspace-mail`.",
    },
    "workspace.nativeMail.tlsKey": {
      label: "Chave privada TLS de e-mail",
      description: "Caminho da chave privada TLS em formato PEM usada pelas interfaces de escuta de `open-workspace-mail`.",
    },
    "workspace.oidc.clientId": {
      label: "ID do cliente",
      description: "ID do espaço de trabalho no provedor.",
    },
    "workspace.oidc.clientSecret": {
      label: "Segredo do cliente",
      description: "Segredo do espaço de trabalho no provedor.",
    },
    "workspace.oidc.domains": {
      label: "Domínios permitidos",
      description: "Só podem entrar pessoas com e-mail verificado em um desses domínios.",
    },
    "workspace.oidc.issuer": {
      label: "Provedor OpenID Connect",
      description: "Provedor de identidade usado para login.",
    },
    "workspace.oidc.name": {
      label: "Nome do provedor",
      description: "Nome do provedor exibido no botão de login.",
    },
    "workspace.renderPage": {
      label: "Página de renderização",
      description: "Página compilada que gera as capas dos arquivos.",
    },
    "workspace.requestLifeDays": {
      label: "Validade das solicitações",
      description: "Dias de espera por decisão sobre autorização, confirmação, acesso ou exceção antes de passar aos próximos responsáveis ou expirar. Independe do prazo solicitado (AGP-032).",
    },
    "workspace.roles": {
      label: "Funções",
      description: "Combine api, collab, worker ou execute apenas uma função entre gateway, live, search, exchange. O nó exchange dedicado importa e exporta arquivos do Office. Por padrão, são usadas as funções de entrada no cluster ou as três primeiras. Configure com ows start --roles.",
    },
    "workspace.s3.accessKeyId": {
      label: "ID da chave de acesso",
      description: "ID da chave de acesso ao armazenamento. Se omitido, são usadas as credenciais encontradas pelas ferramentas da AWS.",
    },
    "workspace.s3.bucket": {
      label: "Bucket",
      description: "Bucket existente para armazenar o conteúdo dos arquivos.",
    },
    "workspace.s3.endpoint": {
      label: "Endereço do armazenamento de objetos",
      description: "Endereço do armazenamento compatível com S3, como http://seaweedfs:8333. Para Amazon S3, deixe em branco.",
    },
    "workspace.s3.pathStyle": {
      label: "Bucket no caminho",
      description: "Inclui o nome do bucket no caminho do URL. Ativado por padrão quando se informa o endereço do armazenamento.",
    },
    "workspace.s3.prefix": {
      label: "Prefixo de chave",
      description: "Adicionado antes de cada chave gravada pelo espaço de trabalho para permitir o compartilhamento do bucket.",
    },
    "workspace.s3.region": {
      label: "Região do armazenamento de objetos",
      description: "Região onde está o bucket.",
    },
    "workspace.s3.secretAccessKey": {
      label: "Chave de acesso secreta",
      description: "Parte secreta desse par de chaves de acesso.",
    },
    "workspace.secretKey": {
      label: "Chave secreta",
      description: "Chave de 32 bytes codificada em Base64 para criptografar segredos. Se omitida, o servidor mantém uma no diretório de dados.",
    },
    "workspace.service.lanHttps": {
      label: "HTTPS na rede local",
      description: "Inicia o serviço de sistema instalado com escuta HTTPS no endereço IPv4 privado registrado.",
    },
    "workspace.servicesOff": {
      label: "Serviços desativados",
      description: "Informe os serviços desativados por ID de módulo, como chat. As funções são bloqueadas, os apps saem do inicializador e as tarefas param. A visão geral da administração indica os serviços essenciais que não podem ser desativados.",
    },
    "workspace.startPage": {
      label: "Página inicial",
      description: "ID do app aberto após o login (drive, chat, mail, calendar, tasks, meet, sites) ou company para a página inicial da empresa. Por padrão, essa página é aberta se definida e publicada com sites.home.landing ativado. Caso contrário, abre o Drive.",
    },
    "workspace.startPage.personal": {
      label: "Permitir que os membros escolham a página inicial",
      description: "Permite escolher a página inicial em Configurações › Geral. Se desativado, todos usam a página da organização ou do grupo.",
    },
    "workspace.storage": {
      label: "Armazenamento",
      description: "Armazena arquivos no diretório local de dados ou em um armazenamento de objetos compatível com S3 compartilhado entre máquinas.",
      options: { "local": "Armazenamento local", "s3": "Armazenamento de objetos S3" },
    },
    "workspace.testing": {
      label: "Testes",
      description: "Adiciona recursos para testes de ponta a ponta. Nunca ative em outros contextos.",
    },
    "workspace.trustedOrigins": {
      label: "Endereços confiáveis do espaço de trabalho",
      description: "Origens HTTP ou HTTPS adicionais exatas para acessar o espaço. Links e chamadas de retorno usam o endereço principal.",
    },
    "workspace.trustedProxies": {
      label: "Proxies confiáveis",
      description: "Endereços IP ou faixas CIDR de proxies reversos cujo cabeçalho X-Forwarded-Proto é confiável para verificar a criptografia (como 127.0.0.1, 10.0.0.0/8). Em branco, nenhum cabeçalho encaminhado é confiável.",
    },
    "workspace.url": {
      label: "Endereço",
      description: "Endereço para abrir o espaço de trabalho.",
    },
    "workspace.webRoot": {
      label: "Página da Web",
      description: "Página compilada que o servidor entrega aos navegadores. Sem ela, só a API fica disponível.",
    },
    "workspace.webhooks.privateAddresses": {
      label: "Entregas a redes privadas",
      description: "Permite entregas de assinaturas externas e chamadas de retorno a redes privadas da empresa (10.0.0.0/8, 172.16.0.0/12, 192.168.0.0/16, fc00::/7). Se desativado, só a internet pública é acessada. Endereços de loopback e de link local usados para metadados da nuvem são sempre bloqueados.",
    },
    "workspace.worker": {
      label: "Processo em segundo plano",
      description: "Entrega eventos e executa tarefas. Use embedded junto à API, off só para a API ou only só para o processo em segundo plano. Os processos compartilham as filas.",
      options: { "embedded": "No mesmo processo da API", "off": "Somente API", "only": "Apenas processo em segundo plano" },
    },
    "workspace.workerInterval": {
      label: "Intervalo de consulta do processo em segundo plano",
      description: "Intervalo em milissegundos para procurar tarefas sem receber notificações.",
    },
  },
  "ru-RU": {
    "workspace.phoneBinary": {
      label: "Исполняемый файл службы телефонии",
      description: "Необязательный путь к исполняемому файлу нативной службы OWS Phone.",
    },
    "workspace.phoneSipBind": {
      label: "Адрес прослушивания SIP",
      description: "Локальный адрес и порт UDP для доверенных подключений SIP.",
    },
    "workspace.phoneTlsBind": {
      label: "Адрес прослушивания защищённых подключений SIP",
      description: "Необязательные локальный адрес и порт для входящих подключений SIP через TLS.",
    },
    "workspace.phoneTlsCert": {
      label: "Сертификат SIP",
      description: "Путь к цепочке сертификатов в формате PEM для приёма защищённых подключений SIP.",
    },
    "workspace.phoneTlsKey": {
      label: "Файл закрытого ключа SIP",
      description: "Локальный путь к закрытому ключу в формате PEM для приёма защищённых подключений SIP.",
    },
    "workspace.phoneTlsCa": {
      label: "Доверенные центры сертификации SIP",
      description: "Необязательный путь к набору доверенных сертификатов PEM для замены стандартных корневых сертификатов.",
    },
    "workspace.phonePublicIp": {
      label: "Публичный IP-адрес службы телефонии",
      description: "IP-адрес, передаваемый другим узлам телефонной сети.",
    },
    "workspace.phoneHosts": {
      label: "Адресаты SIP",
      description: "Разрешённые имена узлов SIP через запятую. Для каждого узла можно указать порт.",
    },
    "workspace.phoneSources": {
      label: "Сети для входящих подключений SIP",
      description: "Доверенные сети сигнализации в формате CIDR через запятую.",
    },
    "workspace.phoneMedia": {
      label: "Сети передачи медиаданных телефонии",
      description: "Разрешённые сети RTP в формате CIDR через запятую.",
    },
    "workspace.phonePorts": {
      label: "Порты UDP для телефонии",
      description: "Необязательный диапазон портов UDP для медиаданных. Укажите начальный и конечный порты через дефис.",
    },
    "workspace.androidApps": {
      label: "Приложения Android",
      description: "Приложения Android, открывающие ссылки рабочей области. Укажите пакет и отпечаток SHA-256 сертификата подписи, например com.example.workspace@AB:CD:….",
    },
    "workspace.appleApps": {
      label: "Приложения iOS",
      description: "Приложения iOS, открывающие ссылки рабочей области. Укажите идентификаторы команды и пакета, например ABCDE12345.com.example.workspace.",
    },
    "workspace.auth": {
      label: "Способ входа",
      description: "Выберите local для личной рабочей области, oidc для входа через корпоративного поставщика удостоверений или accounts для аккаунтов самой рабочей области.",
      options: { "local": "Личная рабочая область", "oidc": "Корпоративный вход (OIDC)", "accounts": "Аккаунты рабочей области" },
    },
    "workspace.brand.color": {
      label: "Фирменный цвет",
      description: "Основной цвет организации в формате #rrggbb. Светлые и тёмные оттенки вычисляются автоматически. Если текст такого цвета или на таком фоне плохо читается, цвет отклоняется с указанием контраста (4.5:1, WCAG 2.2). Если пусто, сохраняется исходный цвет.",
    },
    "workspace.brand.font": {
      label: "Шрифт",
      description: "default сохраняет шрифт интерфейса, system использует системный шрифт устройства, serif — местный шрифт с засечками. Шрифты с других сайтов не загружаются.",
      options: { "default": "Как в интерфейсе", "system": "Шрифт устройства", "serif": "С засечками" },
    },
    "workspace.brand.imageHeight": {
      label: "Максимальная высота фирменного изображения",
      description: "Максимальная высота логотипа или значка в пикселях. По умолчанию 132, как при показе своего логотипа в Google Workspace.",
    },
    "workspace.brand.imageKilobytes": {
      label: "Максимальный размер фирменного изображения",
      description: "Предельный размер логотипа или значка в КБ. По умолчанию 10, как для логотипа организации в Microsoft 365. Google Workspace не публикует лимит.",
    },
    "workspace.brand.imageWidth": {
      label: "Максимальная ширина фирменного изображения",
      description: "Максимальная ширина логотипа или значка в пикселях. По умолчанию 320, как при показе своего логотипа в Google Workspace.",
    },
    "workspace.brand.sharedLogo": {
      label: "Логотип светлой темы",
      description: "Логотип по умолчанию для вкладок, страниц входа, заголовков и небольших значков. Общие логотипы организации по умолчанию видны всем.",
    },
    "workspace.brand.sharedLogoDark": {
      label: "Логотип тёмной темы",
      description: "Общий логотип для тёмной темы. Если он один, его используют обе темы. Общие логотипы организации по умолчанию видны всем.",
    },
    "workspace.brand.logoDark": {
      label: "Логотип в шапке для тёмной темы",
      description: "Логотип заголовка для тёмной темы. По умолчанию используется обычный логотип.",
    },
    "workspace.brand.markDark": {
      label: "Компактный логотип для тёмной темы",
      description: "Малый значок для тёмной темы. По умолчанию используется обычный значок.",
    },
    "workspace.brand.favicon": {
      label: "Значок вкладки браузера",
      description: "Значок вкладок браузера. Настройка организации по умолчанию применяется и на общедоступной странице входа.",
    },
    "workspace.brand.signInLogo": {
      label: "Логотип страницы входа",
      description: "Логотип страниц входа. Настройка организации по умолчанию применяется и на общедоступной странице входа.",
    },
    "workspace.brand.signInLogoDark": {
      label: "Логотип страницы входа для тёмной темы",
      description: "Логотип страниц входа в тёмной теме. Настройка организации по умолчанию применяется и на общедоступной странице входа.",
    },
    "workspace.brand.productName": {
      label: "Название продукта",
      description: "Название продукта в заголовках и на страницах входа. Настройка организации по умолчанию применяется и на общедоступной странице входа.",
    },
    "workspace.brand.logo": {
      label: "Логотип в шапке",
      description: "Логотип организации рядом с аккаунтом в каждом заголовке. admin.brand.image.set записывает ссылку на растровое изображение в рабочей области с указанными ниже ограничениями. Статические SVG преобразуются в PNG. Задать через переменную окружения нельзя.",
    },
    "workspace.brand.mark": {
      label: "Компактный логотип",
      description: "Небольшой почти квадратный значок вместо логотипа там, где мало места, например на телефоне. Хранение и ограничения те же, что для логотипа.",
    },
    "workspace.brand.name": {
      label: "Название бренда",
      description: "Название организации рядом с логотипом или вместо него, если логотипа нет. До 200 символов. Без настройки видны только названия рабочей области.",
    },
    "workspace.brand.navigation": {
      label: "Ссылки навигации",
      description: "Ссылки в меню приложений по порядку. Отделите название от адреса вертикальной чертой (Intranet|https://intranet.example). До 12 страниц рабочей области (#/…) или адресов https.",
    },
    "workspace.brand.shape": {
      label: "Форма углов",
      description: "default сохраняет исходные углы, soft слегка скругляет все углы, square делает их прямыми. Фотографии людей остаются круглыми.",
      options: { "default": "Как в интерфейсе", "soft": "Слегка скруглённые", "square": "Прямые" },
    },
    "workspace.desktopPackages": {
      label: "Приложение для компьютера",
      description: "Папка с файлом desktop.json, его подписью и установочными пакетами приложения для компьютера, если рабочая область распространяет их сама. Без неё приложение, соответствующее этому выпуску, загружается оттуда, где его публикует проект.",
    },
    "workspace.interface.pack": {
      label: "Пакет интерфейса",
      description: "Макет и оформление для всей организации (например, google или slack). Группы и пользователи не могут менять их, чтобы все работали в одном макете.",
    },
    "workspace.interface.theme": {
      label: "Тема оформления",
      description: "Личная цветовая схема. system следует настройкам устройства, light включает светлую тему, dark — тёмную.",
      options: { "system": "Как в системе", "light": "Светлая", "dark": "Тёмная" },
    },
    "workspace.interface.palette": {
      label: "Цветовая палитра",
      description: "Палитра активного пакета интерфейса (например, blue, slate, emerald, plum). Администраторы могут задать палитру по умолчанию и запретить её изменение.",
    },
    "workspace.interface.layout": {
      label: "Личный макет интерфейса",
      description: "Личные настройки макета в JSON по идентификатору пакета, например закрепление и открепление приложений на панели навигации.",
    },
    "workspace.bus": {
      label: "Шина сообщений",
      description: "На одной машине по умолчанию используется память. Для кластера укажите общий адрес Redis или совместимого Valkey с redis:// или rediss://. Разделяйте узлы запятыми. Адрес может содержать пароль.",
    },
    "workspace.chatBatchReads": {
      label: "Группировать отметки о прочтении в чате",
      description: "Экспериментальная группировка независимых отметок о прочтении в одной транзакции PostgreSQL.",
    },
    "workspace.chatWriters": {
      label: "Процессы записи чата",
      description: "Число процессов API, между которыми запись диалогов распределяется согласованным хешированием. По умолчанию один при наличии предпочтительного узла, иначе обычное чередование.",
    },
    "workspace.chatWriterNode": {
      label: "Предпочтительный узел записи чата",
      description: "Идентификатор узла кластера для приоритетной записи диалогов. Если он недоступен, шлюз использует другие готовые процессы API.",
    },
    "workspace.liveDedicated": {
      label: "Выделенные процессы реального времени",
      description: "Соединения WebSocket обслуживаются только выделенными процессами реального времени без перехода на процессы API.",
    },
    "workspace.liveDirect": {
      label: "Прямая доставка в реальном времени",
      description: "Направляет личные события и сообщения между двумя людьми в каналы получателей. Включайте только после обновления всех процессов кластера.",
    },
    "workspace.liveRouter": {
      label: "Индекс подписок реального времени",
      description: "Путь к доверенному файлу ows_live.wasm. Если не задан, подписки просматривает процесс API.",
    },
    "workspace.configFile": {
      label: "Файл развёртывания",
      description: "Файл JSON с настройками по ключам. Читается первым, затем значения переопределяются переменными окружения.",
    },
    "workspace.coversUrl": {
      label: "Адрес службы обложек",
      description: "Необязательная служба, создающая обложки файлов из сохранённого содержимого и изображения для программ.",
    },
    "workspace.coversDebounceSeconds": {
      label: "Задержка обновления обложки в секундах",
      description: "Сколько секунд ждать после прекращения правок перед фоновым обновлением обложки файла (от 0 до 300).",
    },
    "workspace.data": {
      label: "Каталог данных",
      description: "Где сервер хранит загруженные и преобразованные файлы, а при использовании SQLite также базы данных.",
    },
    "workspace.dataSync.sqliteDirs": {
      label: "Каталоги синхронизации данных SQLite",
      description: "Необязательный список каталогов, разрешённых для синхронизации SQLite организации и отделов. Доступ к каталогу данных рабочей области всегда запрещён.",
    },
    "workspace.database": {
      label: "База данных",
      description: "База данных для хранения данных рабочей области.",
      options: { "sqlite": "SQLite", "postgres": "PostgreSQL" },
    },
    "workspace.ocrPort": {
      label: "Локальный порт OCR",
      description: "Необязательная служба OCR прослушивает этот порт на петлевом адресе компьютера.",
    },
    "workspace.ocrRegion": {
      label: "Регион локальной службы OCR",
      description: "Регион обработки загруженных изображений и отсканированных страниц локальной службой.",
    },
    "workspace.searchEngine": {
      label: "Поиск по ключевым словам",
      description: "Используйте встроенный индекс Tantivy, ищите напрямую в базе данных или отправляйте запросы выделенным узлам поиска.",
      options: { "tantivy": "Встроенный индекс Tantivy", "database": "База данных рабочей области", "replicas": "Выделенные узлы поиска" },
    },
    "workspace.databaseFailoverWait": {
      label: "Ожидание переключения при сбое",
      description: "Сколько секунд ждать основной сервер PostgreSQL при переключении. Затем вызов отклоняется с возможностью повтора.",
    },
    "workspace.databasePool": {
      label: "Подключения PostgreSQL",
      description: "Максимальное число подключений PostgreSQL, поддерживаемых каждым процессом.",
    },
    "workspace.databaseReplicaUrl": {
      label: "Адрес реплики PostgreSQL",
      description: "Адрес реплики PostgreSQL для отчётов и других запросов, допускающих небольшую задержку. Содержит пароль.",
    },
    "workspace.databaseUrl": {
      label: "Адрес PostgreSQL",
      description: "Адрес базы данных PostgreSQL. Содержит пароль.",
    },
    "workspace.feedbackIssueToken": {
      label: "Токен для обращений с отзывами",
      description: "Необязательный токен Bearer, передаваемый на WORKSPACE_FEEDBACK_ISSUE_URL при копировании отзывов о продукте. Не попадает в журнал и не возвращается клиентам.",
    },
    "workspace.feedbackIssueUrl": {
      label: "Вебхук для обращений с отзывами",
      description: "Необязательный вебхук HTTP или HTTPS для сводок отзывов о продукте без конфиденциальных данных. Все отзывы сохраняются локально даже без вебхука.",
    },
    "workspace.drainSeconds": {
      label: "Ожидание при остановке",
      description: "Сколько секунд при остановке ждать завершения запросов и задач перед передачей оставшихся задач другим обработчикам.",
    },
    "workspace.embedOrigins": {
      label: "Источники порталов для встраивания",
      description: "Точные источники HTTPS, которым разрешено встраивать выбор файлов и редактор организации. Для локальной разработки допустим HTTP на петлевом адресе.",
    },
    "workspace.events.storageDays": {
      label: "Срок хранения рабочих действий",
      description: "Задаёт глубину истории рабочей области и срок хранения отправленных событий. При сокращении срока старые события безвозвратно удаляются при следующей очистке. Продление их не вернёт. Для аудита и повторной доставки по подписке действуют отдельные правила.",
      options: { "30": "30 дней", "90": "90 дней", "180": "180 дней", "365": "365 дней" },
    },
    "workspace.events.retentionDays": {
      label: "Срок повторного чтения событий в днях",
      description: "Сколько дней приложение или администратор может повторно читать события организации от курсора, чтобы получить пропущенные подпиской события.",
    },
    "workspace.gateway.tlsCertificate": {
      label: "Сертификат шлюза",
      description: "Файл PEM с сертификатом TLS шлюза. Без сертификата и ключа используется обычный HTTP за службой, обеспечивающей TLS.",
    },
    "workspace.gateway.tlsKey": {
      label: "Ключ шлюза",
      description: "Файл PEM с закрытым ключом шлюза.",
    },
    "workspace.journal": {
      label: "Журнал отзывов доступа",
      description: "Каждый отзыв и запись аудита сразу дублируются вне машины в каталоге на другом томе, syslog://host:514 или s3://bucket/prefix. При восстановлении повторно применяются отзывы, сделанные после резервного копирования. Обязательно для корпоративных установок.",
    },
    "workspace.log": {
      label: "Формат журнала",
      description: "Формат text выводит читаемые строки. Формат json записывает для сборщика по объекту на строку со временем, уровнем, сообщением, машиной, ролями и идентификатором запроса.",
      options: { "json": "JSON", "text": "Текст" },
    },
    "workspace.logLevel": {
      label: "Уровень журнала",
      description: "Минимальный уровень записей журнала (error, warn, info, debug).",
      options: { "error": "Ошибка", "warn": "Предупреждение", "info": "Информация", "debug": "Отладка" },
    },
    "workspace.mailBackupDir": {
      label: "Каталог архива почты",
      description: "Необязательный каталог архива или резервных копий почты. Включается в резервные копии без остановки сервера и восстанавливается с данными рабочей области.",
    },
    "workspace.mcpAdministration": {
      label: "Управление через MCP",
      description: "Разрешает приложениям с правами управления менять через MCP настройки организации, состав участников и права приложений. При отключении функции управления недоступны клиентам MCP.",
    },
    "workspace.metrics": {
      label: "Метрики Prometheus",
      description: "Адрес host:port отдельного обработчика для Prometheus по пути /metrics, например 127.0.0.1:9464. Через точку входа он недоступен. По умолчанию выключено.",
    },
    "workspace.modelProxies": {
      label: "Профили прокси моделей",
      description: "Сопоставление имён разрешённых прокси моделей с адресами HTTP, HTTPS или SOCKS5 в формате JSON. Учётные данные остаются на сервере.",
    },
    "workspace.metricsToken": {
      label: "Токен метрик",
      description: "Токен Bearer для чтения метрик через Prometheus. Без него метрики доступны всем, кто может подключиться к обработчику.",
    },
    "workspace.modules": {
      label: "Модули",
      description: "Модули, загружаемые сервером. По умолчанию загружаются все, при значении none — ни одного.",
    },
    "workspace.nativeMail.clamavAddr": {
      label: "Адрес ClamAV",
      description: "Необязательный адрес TCP или сокета вспомогательной службы ClamAV для `open-workspace-mail`.",
    },
    "workspace.nativeMail.endpoint": {
      label: "Адрес встроенной почтовой службы",
      description: "Адрес для подключения рабочей области к `open-workspace-mail` (`unix:///...`, `http://...`, `https://...`).",
    },
    "workspace.nativeMail.engine": {
      label: "Почтовый движок",
      description: "Почтовый движок `native` (`open-workspace-mail`) на собственном сервере.",
      options: { "native": "Встроенный движок" },
    },
    "workspace.nativeMail.gatewayUrl": {
      label: "URL обратного вызова шлюза встроенной почты",
      description: "Базовый URL для обратных вызовов `open-workspace-mail` по пути `/internal/mail-gateway/v1/*`.",
    },
    "workspace.nativeMail.imapBind": {
      label: "Адрес прослушивания IMAP для почты",
      description: "Адрес, на котором `open-workspace-mail` ожидает подключения IMAP.",
    },
    "workspace.nativeMail.internalSecret": {
      label: "Внутренний секрет встроенной почты",
      description: "Общий секрет Bearer для сервера API и `open-workspace-mail`.",
    },
    "workspace.nativeMail.proxyProtocol": {
      label: "Протокол PROXY для почты",
      description: "Ожидать ли заголовки протокола HAProxy PROXY на внешних портах `open-workspace-mail`.",
    },
    "workspace.nativeMail.rspamdFailMode": {
      label: "Действие при сбое Rspamd",
      description: "Как обрабатывать почту, если дополнительная служба Rspamd недоступна.",
      options: { "open": "Пропустить", "closed": "Отклонить" },
    },
    "workspace.nativeMail.rspamdUrl": {
      label: "Адрес Rspamd",
      description: "Необязательный URL вспомогательной службы Rspamd для `open-workspace-mail`.",
    },
    "workspace.nativeMail.smtpBind": {
      label: "Адрес приёма входящей почты SMTP",
      description: "Адрес, по которому `open-workspace-mail` принимает входящую почту по SMTP.",
    },
    "workspace.nativeMail.submissionBind": {
      label: "Адрес приёма исходящей почты",
      description: "Адрес, где `open-workspace-mail` принимает почту по SMTP с аутентификацией.",
    },
    "workspace.nativeMail.testPeerAddr": {
      label: "Адрес тестового узла почты",
      description: "Подмена адреса узла для имитации удалённой доставки в тестовом режиме. Только петлевые адреса.",
    },
    "workspace.nativeMail.tlsCert": {
      label: "Сертификат TLS для почты",
      description: "Путь к сертификату TLS в формате PEM для принимающих соединения служб `open-workspace-mail`.",
    },
    "workspace.nativeMail.tlsKey": {
      label: "Закрытый ключ TLS для почты",
      description: "Путь к закрытому ключу TLS в формате PEM для принимающих соединения служб `open-workspace-mail`.",
    },
    "workspace.oidc.clientId": {
      label: "Идентификатор клиента",
      description: "Идентификатор рабочей области у поставщика.",
    },
    "workspace.oidc.clientSecret": {
      label: "Секрет клиента",
      description: "Секрет рабочей области у поставщика.",
    },
    "workspace.oidc.domains": {
      label: "Разрешённые домены",
      description: "Войти могут только пользователи с подтверждённым адресом в одном из этих доменов.",
    },
    "workspace.oidc.issuer": {
      label: "Поставщик OpenID Connect",
      description: "Поставщик удостоверений для входа.",
    },
    "workspace.oidc.name": {
      label: "Название поставщика",
      description: "Название поставщика на кнопке входа.",
    },
    "workspace.renderPage": {
      label: "Страница отрисовки",
      description: "Собранная страница для отрисовки обложек файлов.",
    },
    "workspace.requestLifeDays": {
      label: "Срок действия заявки",
      description: "Сколько дней заявка на разрешение, подтверждение, доступ или исключение ждёт решения до передачи следующим ответственным или истечения срока. Не зависит от запрошенного срока (AGP-032).",
    },
    "workspace.roles": {
      label: "Роли",
      description: "Совмещайте api, collab, worker или запустите одну из ролей gateway, live, search, exchange. Выделенный узел exchange отвечает за импорт и экспорт Office. По умолчанию действуют роли при входе в кластер или первые три. Настройте через ows start --roles.",
    },
    "workspace.s3.accessKeyId": {
      label: "Идентификатор ключа доступа",
      description: "Идентификатор ключа доступа к хранилищу. Если не задан, используются учётные данные, найденные средствами AWS.",
    },
    "workspace.s3.bucket": {
      label: "Бакет",
      description: "Существующий бакет для хранения содержимого файлов.",
    },
    "workspace.s3.endpoint": {
      label: "Адрес объектного хранилища",
      description: "Адрес хранилища с поддержкой S3, например http://seaweedfs:8333. Для Amazon S3 оставьте пустым.",
    },
    "workspace.s3.pathStyle": {
      label: "Бакет в пути",
      description: "Указывает имя бакета в пути URL. По умолчанию включено, если задан адрес хранилища.",
    },
    "workspace.s3.prefix": {
      label: "Префикс ключа",
      description: "Добавляется в начало каждого ключа рабочей области, чтобы несколько областей могли использовать один бакет.",
    },
    "workspace.s3.region": {
      label: "Регион объектного хранилища",
      description: "Регион, где расположен бакет.",
    },
    "workspace.s3.secretAccessKey": {
      label: "Секретный ключ доступа",
      description: "Секретная часть этой пары ключей доступа.",
    },
    "workspace.secretKey": {
      label: "Секретный ключ",
      description: "Ключ из 32 байт в кодировке Base64 для шифрования секретов. Если не задан, сервер сохраняет ключ в каталоге данных.",
    },
    "workspace.service.lanHttps": {
      label: "HTTPS в локальной сети",
      description: "Запускает установленную системную службу с прослушиванием HTTPS на зарегистрированном частном адресе IPv4.",
    },
    "workspace.servicesOff": {
      label: "Отключённые службы",
      description: "Укажите отключённые службы по идентификатору модуля, например chat. Их функции блокируются, приложения исчезают из меню, задачи останавливаются. В обзоре администратора указаны обязательные службы, которые нельзя отключить.",
    },
    "workspace.startPage": {
      label: "Начальная страница",
      description: "ID приложения после входа (drive, chat, mail, calendar, tasks, meet, sites) или company для главной страницы компании. По умолчанию при включённом sites.home.landing открывается назначенная и опубликованная главная страница компании, иначе — Диск.",
    },
    "workspace.startPage.personal": {
      label: "Разрешить участникам выбирать начальную страницу",
      description: "Позволяет выбрать стартовую страницу в разделе «Настройки › Общие». Если отключено, все используют страницу организации или группы.",
    },
    "workspace.storage": {
      label: "Хранилище",
      description: "Содержимое файлов хранится в локальном каталоге данных или в общем для нескольких машин объектном хранилище с поддержкой S3.",
      options: { "local": "Локальное хранилище", "s3": "Объектное хранилище S3" },
    },
    "workspace.testing": {
      label: "Тестирование",
      description: "Добавляет функции для сквозных тестов. Никогда не включайте в других случаях.",
    },
    "workspace.trustedOrigins": {
      label: "Доверенные адреса рабочей области",
      description: "Дополнительные точные источники HTTP или HTTPS для доступа к рабочей области. Ссылки и обратные вызовы используют основной адрес.",
    },
    "workspace.trustedProxies": {
      label: "Доверенные прокси",
      description: "IP-адреса или диапазоны CIDR обратных прокси, чьему заголовку X-Forwarded-Proto сервер доверяет при проверке шифрования (например 127.0.0.1, 10.0.0.0/8). Если пусто, пересылаемые заголовки не учитываются.",
    },
    "workspace.url": {
      label: "Адрес",
      description: "Адрес для открытия рабочей области.",
    },
    "workspace.webRoot": {
      label: "Веб-страница",
      description: "Собранная страница, которую сервер отдаёт браузерам. Без неё доступен только API.",
    },
    "workspace.webhooks.privateAddresses": {
      label: "Доставка в частные сети",
      description: "Разрешает доставку внешних подписок и обратных вызовов в частные сети компании (10.0.0.0/8, 172.16.0.0/12, 192.168.0.0/16, fc00::/7). При отключении доступен только публичный интернет. Петлевые и локальные адреса канала для облачных метаданных всегда запрещены.",
    },
    "workspace.worker": {
      label: "Фоновый обработчик",
      description: "Доставляет события и выполняет задачи. В режиме embedded работает вместе с API, off запускает только API, only — только обработчик. Очереди общие для нескольких процессов.",
      options: { "embedded": "В одном процессе с API", "off": "Только API", "only": "Только обработчик" },
    },
    "workspace.workerInterval": {
      label: "Интервал опроса обработчика",
      description: "Как часто в миллисекундах обработчик проверяет наличие задач без уведомления.",
    },
  },
  "pl-PL": {
    "workspace.phoneBinary": {
      label: "Plik wykonywalny usługi telefonicznej",
      description: "Opcjonalna ścieżka do pliku wykonywalnego natywnej usługi OWS Phone.",
    },
    "workspace.phoneSipBind": {
      label: "Adres nasłuchiwania SIP",
      description: "Lokalny adres i port UDP dla zaufanych połączeń SIP.",
    },
    "workspace.phoneTlsBind": {
      label: "Adres nasłuchiwania bezpiecznych połączeń SIP",
      description: "Opcjonalny lokalny adres i port dla przychodzących połączeń SIP przez TLS.",
    },
    "workspace.phoneTlsCert": {
      label: "Certyfikat SIP",
      description: "Ścieżka do łańcucha certyfikatów PEM dla nasłuchiwania bezpiecznych połączeń SIP.",
    },
    "workspace.phoneTlsKey": {
      label: "Plik klucza prywatnego SIP",
      description: "Lokalna ścieżka do klucza prywatnego PEM dla nasłuchiwania bezpiecznych połączeń SIP.",
    },
    "workspace.phoneTlsCa": {
      label: "Zaufane urzędy certyfikacji SIP",
      description: "Opcjonalna ścieżka do pakietu zaufanych certyfikatów PEM używanego zamiast domyślnych certyfikatów głównych.",
    },
    "workspace.phonePublicIp": {
      label: "Publiczny adres IP usługi telefonicznej",
      description: "Adres IP podawany innym węzłom sieci telefonicznej.",
    },
    "workspace.phoneHosts": {
      label: "Miejsca docelowe SIP",
      description: "Dozwolone nazwy hostów SIP z opcjonalnymi portami, rozdzielone przecinkami.",
    },
    "workspace.phoneSources": {
      label: "Sieci przychodzących połączeń SIP",
      description: "Zaufane sieci sygnalizacyjne w notacji CIDR, rozdzielone przecinkami.",
    },
    "workspace.phoneMedia": {
      label: "Sieci transmisji mediów telefonicznych",
      description: "Dozwolone sieci RTP w notacji CIDR, rozdzielone przecinkami.",
    },
    "workspace.phonePorts": {
      label: "Porty UDP usługi telefonicznej",
      description: "Opcjonalny zakres portów UDP do transmisji mediów. Oddziel pierwszy i ostatni numer portu łącznikiem.",
    },
    "workspace.androidApps": {
      label: "Aplikacje Android",
      description: "Aplikacje Android otwierające linki do obszaru. Podaj nazwę pakietu i odcisk SHA-256 certyfikatu podpisu, np. com.example.workspace@AB:CD:….",
    },
    "workspace.appleApps": {
      label: "Aplikacje iOS",
      description: "Aplikacje iOS otwierające linki do obszaru. Podaj identyfikator zespołu i pakietu, np. ABCDE12345.com.example.workspace.",
    },
    "workspace.auth": {
      label: "Metoda logowania",
      description: "Wybierz local dla obszaru osobistego, oidc dla firmowego dostawcy tożsamości lub accounts dla kont zarządzanych przez obszar.",
      options: { "local": "Osobisty obszar roboczy", "oidc": "Logowanie firmowe (OIDC)", "accounts": "Konta obszaru roboczego" },
    },
    "workspace.brand.color": {
      label: "Kolor marki",
      description: "Kolor główny organizacji w formacie #rrggbb. Na jego podstawie powstają jaśniejsze i ciemniejsze odcienie. Jeśli utrudnia czytanie jako kolor tekstu lub tła, zostaje odrzucony z podaniem kontrastu (4.5:1, WCAG 2.2). Puste pole zachowuje kolor wyjściowy.",
    },
    "workspace.brand.font": {
      label: "Czcionka",
      description: "default zachowuje czcionkę interfejsu, system używa czcionki urządzenia, a serif lokalnej czcionki szeryfowej. Czcionki nigdy nie są pobierane z innych stron.",
      options: { "default": "Domyślne dla interfejsu", "system": "Czcionka urządzenia", "serif": "Szeryfowa" },
    },
    "workspace.brand.imageHeight": {
      label: "Maksymalna wysokość obrazu marki",
      description: "Maksymalna wysokość logo lub znaku w pikselach. Domyślnie 132, jak przy wyświetlaniu własnego logo w Google Workspace.",
    },
    "workspace.brand.imageKilobytes": {
      label: "Maksymalny rozmiar obrazu marki",
      description: "Maksymalny rozmiar logo lub znaku w KB. Domyślnie 10, jak dla logo organizacji w Microsoft 365. Google Workspace nie podaje limitu.",
    },
    "workspace.brand.imageWidth": {
      label: "Maksymalna szerokość obrazu marki",
      description: "Maksymalna szerokość logo lub znaku w pikselach. Domyślnie 320, jak przy wyświetlaniu własnego logo w Google Workspace.",
    },
    "workspace.brand.sharedLogo": {
      label: "Logo jasnego motywu",
      description: "Domyślne logo kart przeglądarki, stron logowania, nagłówków i małych ikon. Wspólne logo domyślnej organizacji jest publiczne.",
    },
    "workspace.brand.sharedLogoDark": {
      label: "Logo ciemnego motywu",
      description: "Wspólne logo trybu ciemnego. Jeśli jest tylko jedno, dotyczy obu motywów. Wspólne logo domyślnej organizacji jest publiczne.",
    },
    "workspace.brand.logoDark": {
      label: "Logo nagłówka w ciemnym motywie",
      description: "Logo nagłówka w ciemnym motywie. Domyślnie używane jest zwykłe logo.",
    },
    "workspace.brand.markDark": {
      label: "Małe logo w ciemnym motywie",
      description: "Mały znak w ciemnym motywie. Domyślnie używany jest zwykły znak.",
    },
    "workspace.brand.favicon": {
      label: "Ikona karty przeglądarki",
      description: "Ikona kart przeglądarki. Ustawienie domyślnej organizacji dotyczy też publicznej strony logowania.",
    },
    "workspace.brand.signInLogo": {
      label: "Logo logowania",
      description: "Logo stron wejściowych. Ustawienie domyślnej organizacji dotyczy też publicznej strony logowania.",
    },
    "workspace.brand.signInLogoDark": {
      label: "Logo logowania w ciemnym motywie",
      description: "Logo stron wejściowych w trybie ciemnym. Ustawienie domyślnej organizacji dotyczy też publicznej strony logowania.",
    },
    "workspace.brand.productName": {
      label: "Nazwa produktu",
      description: "Nazwa produktu w tytułach i na stronach wejściowych. Ustawienie domyślnej organizacji dotyczy też publicznej strony logowania.",
    },
    "workspace.brand.logo": {
      label: "Logo nagłówka",
      description: "Logo organizacji obok konta w każdym nagłówku. admin.brand.image.set zapisuje odwołanie do obrazu rastrowego w obszarze z poniższymi ograniczeniami. Statyczne SVG są konwertowane na PNG. Nie można ustawić przez zmienną środowiskową.",
    },
    "workspace.brand.mark": {
      label: "Małe logo",
      description: "Mały, prawie kwadratowy znak tam, gdzie nie mieści się logo, np. w nagłówku telefonu. Takie same zasady zapisu i limity jak dla logo.",
    },
    "workspace.brand.name": {
      label: "Nazwa marki",
      description: "Nazwa organizacji obok logo lub zamiast niego, jeśli go brak. Maksymalnie 200 znaków. Jeśli pole jest puste, widoczne są tylko nazwy obszaru.",
    },
    "workspace.brand.navigation": {
      label: "Linki nawigacyjne",
      description: "Linki w menu aplikacji w podanej kolejności. Oddziel etykietę od adresu pionową kreską (Intranet|https://intranet.example). Do 12 stron obszaru (#/…) lub adresów https.",
    },
    "workspace.brand.shape": {
      label: "Kształt rogów",
      description: "default zachowuje rogi interfejsu, soft lekko zaokrągla wszystkie rogi, a square zostawia kąty proste. Zdjęcia osób pozostają okrągłe.",
      options: { "default": "Domyślne dla interfejsu", "soft": "Lekko zaokrąglone", "square": "Proste" },
    },
    "workspace.desktopPackages": {
      label: "Aplikacja na komputer",
      description: "Folder z plikiem desktop.json, jego podpisem i pakietami instalacyjnymi aplikacji na komputer, jeśli obszar udostępnia je samodzielnie. Bez niego aplikacja zgodna z tym wydaniem jest pobierana z miejsca, w którym publikuje ją projekt.",
    },
    "workspace.interface.pack": {
      label: "Pakiet interfejsu",
      description: "Układ i wygląd dla całej organizacji (np. google lub slack). Grupy i użytkownicy nie mogą ich zmieniać, aby wszyscy pracowali w tym samym układzie.",
    },
    "workspace.interface.theme": {
      label: "Motyw wyglądu",
      description: "Osobisty schemat kolorów. system stosuje ustawienie urządzenia, light utrzymuje jasny motyw, a dark ciemny.",
      options: { "system": "Zgodnie z systemem", "light": "Jasny", "dark": "Ciemny" },
    },
    "workspace.interface.palette": {
      label: "Paleta kolorów",
      description: "Paleta aktywnego pakietu interfejsu (np. blue, slate, emerald, plum). Administratorzy mogą ustawić domyślną paletę i zablokować jej zmianę przez członków.",
    },
    "workspace.interface.layout": {
      label: "Osobisty układ interfejsu",
      description: "Osobiste ustawienia układu w JSON według ID pakietu, np. przypinanie i odpinanie aplikacji na pasku nawigacji.",
    },
    "workspace.bus": {
      label: "Magistrala komunikatów",
      description: "Jeden komputer domyślnie używa pamięci. W klastrze podaj wspólny adres Redis lub zgodnego Valkey z redis:// lub rediss://. Węzły oddziel przecinkami. Adres może zawierać hasło.",
    },
    "workspace.chatBatchReads": {
      label: "Grupuj oznaczenia przeczytania w czacie",
      description: "Eksperymentalnie grupuje niezależne oznaczenia przeczytania w jednej transakcji PostgreSQL.",
    },
    "workspace.chatWriters": {
      label: "Procesy zapisu czatu",
      description: "Liczba procesów API dzielących zapis rozmów przez spójne haszowanie. Domyślnie jeden przy preferowanym węźle, w przeciwnym razie zwykła rotacja.",
    },
    "workspace.chatWriterNode": {
      label: "Preferowany węzeł zapisu czatu",
      description: "Identyfikator preferowanego węzła klastra do zapisu rozmów. Jeśli jest niedostępny, brama używa innych gotowych procesów API.",
    },
    "workspace.liveDedicated": {
      label: "Wydzielone procesy czasu rzeczywistego",
      description: "Połączenia WebSocket wymagają wydzielonych procesów czasu rzeczywistego bez przełączania na procesy API.",
    },
    "workspace.liveDirect": {
      label: "Bezpośrednie dostarczanie w czasie rzeczywistym",
      description: "Kieruje prywatne zdarzenia i wiadomości między dwiema osobami do kanałów odbiorców. Włącz dopiero po aktualizacji wszystkich procesów klastra.",
    },
    "workspace.liveRouter": {
      label: "Indeks subskrypcji w czasie rzeczywistym",
      description: "Ścieżka do zaufanego pliku ows_live.wasm. Pozostaw puste, aby przeglądać subskrypcje w procesie API.",
    },
    "workspace.configFile": {
      label: "Plik wdrożenia",
      description: "Plik JSON z ustawieniami według kluczy. Jest odczytywany przed zmiennymi środowiskowymi, które mają pierwszeństwo.",
    },
    "workspace.coversUrl": {
      label: "Adres usługi okładek",
      description: "Opcjonalna usługa tworząca okładki z zapisanej zawartości i pliki obrazów dla programów.",
    },
    "workspace.coversDebounceSeconds": {
      label: "Czas oczekiwania na odświeżenie okładki w sekundach",
      description: "Sekundy przerwy w edycji przed ponownym utworzeniem istniejącej okładki w tle (od 0 do 300).",
    },
    "workspace.data": {
      label: "Katalog danych",
      description: "Miejsce przechowywania na serwerze przesłanych i przekonwertowanych plików oraz baz danych w przypadku SQLite.",
    },
    "workspace.dataSync.sqliteDirs": {
      label: "Katalogi synchronizacji danych SQLite",
      description: "Opcjonalna lista katalogów dozwolonych dla synchronizacji SQLite organizacji i działów. Katalog danych obszaru jest zawsze zablokowany.",
    },
    "workspace.database": {
      label: "Baza danych",
      description: "Baza danych przechowująca dane obszaru roboczego.",
      options: { "sqlite": "SQLite", "postgres": "PostgreSQL" },
    },
    "workspace.ocrPort": {
      label: "Lokalny port OCR",
      description: "Opcjonalna usługa OCR nasłuchuje na tym porcie adresu pętli zwrotnej komputera.",
    },
    "workspace.ocrRegion": {
      label: "Region lokalnej usługi OCR",
      description: "Region, w którym usługa lokalna przetwarza przesłane obrazy i zeskanowane strony.",
    },
    "workspace.searchEngine": {
      label: "Wyszukiwanie według słów kluczowych",
      description: "Użyj wbudowanego indeksu Tantivy, przeszukaj bazę danych bezpośrednio lub wysyłaj zapytania do dedykowanych węzłów wyszukiwania.",
      options: { "tantivy": "Wbudowany indeks Tantivy", "database": "Baza danych obszaru roboczego", "replicas": "Dedykowane węzły wyszukiwania" },
    },
    "workspace.databaseFailoverWait": {
      label: "Czas oczekiwania na przełączenie awaryjne",
      description: "Ile sekund podczas przełączenia czekać na główny serwer PostgreSQL. Potem wywołanie jest odrzucane z możliwością ponowienia.",
    },
    "workspace.databasePool": {
      label: "Połączenia PostgreSQL",
      description: "Maksymalna liczba połączeń PostgreSQL utrzymywanych przez każdy proces.",
    },
    "workspace.databaseReplicaUrl": {
      label: "Adres repliki PostgreSQL",
      description: "Adres repliki PostgreSQL do raportów i innych odczytów dopuszczających niewielkie opóźnienie. Zawiera hasło.",
    },
    "workspace.databaseUrl": {
      label: "Adres PostgreSQL",
      description: "Adres bazy danych PostgreSQL. Zawiera hasło.",
    },
    "workspace.feedbackIssueToken": {
      label: "Token zgłoszeń opinii",
      description: "Opcjonalny token Bearer wysyłany do WORKSPACE_FEEDBACK_ISSUE_URL przy kopiowaniu opinii o produkcie. Nigdy nie trafia do dzienników ani do klientów.",
    },
    "workspace.feedbackIssueUrl": {
      label: "Webhook zgłoszeń opinii",
      description: "Opcjonalny webhook HTTP lub HTTPS odbierający podsumowania opinii o produkcie bez danych wrażliwych. Wszystkie zgłoszenia są zapisywane lokalnie nawet bez niego.",
    },
    "workspace.drainSeconds": {
      label: "Czas oczekiwania przy zatrzymaniu",
      description: "Ile sekund przy zatrzymaniu proces czeka na zakończenie żądań i zadań, zanim odda pozostałe zadania innym procesom roboczym.",
    },
    "workspace.embedOrigins": {
      label: "Źródła portali osadzających",
      description: "Dokładne źródła HTTPS, które mogą osadzać selektor i edytor organizacji. Lokalny serwer deweloperski może użyć HTTP na pętli zwrotnej.",
    },
    "workspace.events.storageDays": {
      label: "Okres przechowywania aktywności w pracy",
      description: "Określa zakres historii obszaru roboczego i czas życia wysłanych zdarzeń. Skrócenie trwale usuwa starsze zdarzenia przy następnym czyszczeniu. Wydłużenie ich nie przywraca. Audyt i odtwarzanie subskrypcji mają osobne zasady.",
      options: { "30": "30 dni", "90": "90 dni", "180": "180 dni", "365": "365 dni" },
    },
    "workspace.events.retentionDays": {
      label: "Liczba dni na ponowny odczyt zdarzeń",
      description: "Przez ile dni aplikacja lub administrator może ponownie odczytać zdarzenia organizacji od kursora, aby odzyskać pominięte w subskrypcji.",
    },
    "workspace.gateway.tlsCertificate": {
      label: "Certyfikat bramy",
      description: "Plik PEM certyfikatu TLS bramy. Bez certyfikatu i klucza używany jest nieszyfrowany HTTP za usługą obsługującą TLS.",
    },
    "workspace.gateway.tlsKey": {
      label: "Klucz bramy",
      description: "Plik PEM z kluczem prywatnym bramy.",
    },
    "workspace.journal": {
      label: "Dziennik cofnięć",
      description: "Każde cofnięcie i jego wpis audytu są natychmiast kopiowane poza komputer do katalogu na innym woluminie, syslog://host:514 lub s3://bucket/prefix. Przywrócenie ponawia cofnięcia nowsze od kopii zapasowej. Wymagane we wdrożeniu firmowym.",
    },
    "workspace.log": {
      label: "Format dziennika",
      description: "Format text tworzy czytelne wiersze. Format json zapisuje dla kolektora po jednym obiekcie w wierszu z czasem, poziomem, komunikatem, komputerem, rolami i ID żądania.",
      options: { "json": "JSON", "text": "Tekst" },
    },
    "workspace.logLevel": {
      label: "Poziom rejestrowania",
      description: "Minimalny poziom wpisów zachowywanych w dzienniku (error, warn, info, debug).",
      options: { "error": "Błąd", "warn": "Ostrzeżenie", "info": "Informacje", "debug": "Debugowanie" },
    },
    "workspace.mailBackupDir": {
      label: "Katalog archiwum poczty",
      description: "Opcjonalny katalog archiwum lub kopii poczty uwzględniany w kopiach online i odtwarzany z danymi obszaru.",
    },
    "workspace.mcpAdministration": {
      label: "Administracja przez MCP",
      description: "Pozwala uprawnionym aplikacjom zmieniać przez MCP ustawienia organizacji, członków i uprawnienia aplikacji. Po wyłączeniu klienci MCP nie mają funkcji administracyjnych.",
    },
    "workspace.metrics": {
      label: "Metryki Prometheus",
      description: "Adres host:port oddzielnego nasłuchu dla Prometheus pod /metrics, np. 127.0.0.1:9464. Niedostępny przez punkt wejścia. Domyślnie wyłączone.",
    },
    "workspace.modelProxies": {
      label: "Profile serwerów proxy modeli",
      description: "Mapa JSON nazw zatwierdzonych serwerów proxy modeli i adresów URL HTTP, HTTPS lub SOCKS5. Dane logowania pozostają na serwerze.",
    },
    "workspace.metricsToken": {
      label: "Token metryk",
      description: "Token Bearer używany przez Prometheus do odczytu metryk. Bez niego każdy z dostępem do interfejsu może je odczytać.",
    },
    "workspace.modules": {
      label: "Moduły",
      description: "Moduły ładowane przez serwer. Bez ustawienia ładuje wszystkie, przy wartości none żadnego.",
    },
    "workspace.nativeMail.clamavAddr": {
      label: "Adres ClamAV",
      description: "Opcjonalny adres TCP lub gniazda usługi pomocniczej ClamAV używanej przez `open-workspace-mail`.",
    },
    "workspace.nativeMail.endpoint": {
      label: "Punkt końcowy poczty natywnej",
      description: "Adres połączenia obszaru z `open-workspace-mail` (`unix:///...`, `http://...`, `https://...`).",
    },
    "workspace.nativeMail.engine": {
      label: "Silnik poczty",
      description: "Silnik poczty na własnym serwerze `native` (`open-workspace-mail`).",
      options: { "native": "Silnik natywny" },
    },
    "workspace.nativeMail.gatewayUrl": {
      label: "URL wywołania zwrotnego bramy poczty natywnej",
      description: "Bazowy adres URL wywołań zwrotnych z `open-workspace-mail` do `/internal/mail-gateway/v1/*`.",
    },
    "workspace.nativeMail.imapBind": {
      label: "Adres nasłuchiwania IMAP poczty",
      description: "Adres, pod którym `open-workspace-mail` nasłuchuje połączeń IMAP.",
    },
    "workspace.nativeMail.internalSecret": {
      label: "Wewnętrzny sekret poczty natywnej",
      description: "Wspólny sekret Bearer serwera API i `open-workspace-mail`.",
    },
    "workspace.nativeMail.proxyProtocol": {
      label: "Protokół PROXY poczty",
      description: "Określa, czy `open-workspace-mail` oczekuje nagłówków protokołu HAProxy PROXY na zewnętrznych interfejsach nasłuchujących.",
    },
    "workspace.nativeMail.rspamdFailMode": {
      label: "Działanie przy awarii Rspamd",
      description: "Sposób obsługi poczty, gdy opcjonalna usługa pomocnicza Rspamd jest niedostępna.",
      options: { "open": "Przepuść", "closed": "Odrzuć" },
    },
    "workspace.nativeMail.rspamdUrl": {
      label: "Adres Rspamd",
      description: "Opcjonalny adres URL usługi pomocniczej Rspamd używanej przez `open-workspace-mail`.",
    },
    "workspace.nativeMail.smtpBind": {
      label: "Adres nasłuchiwania przychodzących połączeń SMTP",
      description: "Adres, pod którym `open-workspace-mail` odbiera przychodzącą pocztę przez SMTP.",
    },
    "workspace.nativeMail.submissionBind": {
      label: "Adres nasłuchiwania dla wysyłki poczty",
      description: "Adres nasłuchiwania `open-workspace-mail` dla uwierzytelnionego wysyłania przez SMTP.",
    },
    "workspace.nativeMail.testPeerAddr": {
      label: "Adres testowego węzła poczty",
      description: "Zastępuje adres węzła w trybie testowym, aby symulować zdalne doręczenie. Tylko pętla zwrotna.",
    },
    "workspace.nativeMail.tlsCert": {
      label: "Certyfikat TLS poczty",
      description: "Ścieżka do certyfikatu TLS w formacie PEM dla interfejsów nasłuchujących `open-workspace-mail`.",
    },
    "workspace.nativeMail.tlsKey": {
      label: "Klucz prywatny TLS poczty",
      description: "Ścieżka do klucza prywatnego TLS w formacie PEM dla interfejsów nasłuchujących `open-workspace-mail`.",
    },
    "workspace.oidc.clientId": {
      label: "Identyfikator klienta",
      description: "Identyfikator obszaru roboczego u dostawcy.",
    },
    "workspace.oidc.clientSecret": {
      label: "Klucz tajny klienta",
      description: "Klucz tajny obszaru roboczego u dostawcy.",
    },
    "workspace.oidc.domains": {
      label: "Dozwolone domeny",
      description: "Zalogować się mogą tylko osoby ze zweryfikowanym adresem w jednej z tych domen.",
    },
    "workspace.oidc.issuer": {
      label: "Dostawca OpenID Connect",
      description: "Dostawca tożsamości używany do logowania.",
    },
    "workspace.oidc.name": {
      label: "Nazwa dostawcy",
      description: "Nazwa dostawcy wyświetlana na przycisku logowania.",
    },
    "workspace.renderPage": {
      label: "Strona renderowania",
      description: "Zbudowana strona generująca okładki plików.",
    },
    "workspace.requestLifeDays": {
      label: "Okres ważności wniosku",
      description: "Ile dni wniosek o uprawnienie, potwierdzenie, dostęp lub wyjątek czeka na decyzję przed przekazaniem kolejnym osobom lub wygaśnięciem. Niezależnie od wnioskowanego okresu (AGP-032).",
    },
    "workspace.roles": {
      label: "Role",
      description: "Łącz role api, collab, worker lub uruchom jedną z ról gateway, live, search, exchange. Węzeł exchange obsługuje import i eksport Office. Domyślnie obowiązują role przypisane przy dołączeniu do klastra lub pierwsze trzy. Ustaw za pomocą ows start --roles.",
    },
    "workspace.s3.accessKeyId": {
      label: "Identyfikator klucza dostępu",
      description: "Identyfikator klucza dostępu do magazynu. Jeśli go nie podasz, zostaną użyte dane wykryte przez narzędzia AWS.",
    },
    "workspace.s3.bucket": {
      label: "Zasobnik",
      description: "Istniejący zasobnik na zawartość plików.",
    },
    "workspace.s3.endpoint": {
      label: "Adres magazynu obiektów",
      description: "Adres magazynu zgodnego z S3, np. http://seaweedfs:8333. Dla Amazon S3 pozostaw puste.",
    },
    "workspace.s3.pathStyle": {
      label: "Zasobnik w ścieżce",
      description: "Umieszcza nazwę zasobnika w ścieżce URL. Domyślnie włączone po podaniu adresu magazynu.",
    },
    "workspace.s3.prefix": {
      label: "Prefiks klucza",
      description: "Dodawany przed każdym kluczem zapisywanym przez obszar roboczy, aby można było współdzielić zasobnik.",
    },
    "workspace.s3.region": {
      label: "Region magazynu obiektów",
      description: "Region, w którym znajduje się zasobnik.",
    },
    "workspace.s3.secretAccessKey": {
      label: "Tajny klucz dostępu",
      description: "Tajna część tej pary kluczy dostępu.",
    },
    "workspace.secretKey": {
      label: "Tajny klucz",
      description: "Klucz o długości 32 bajtów zakodowany w Base64 do szyfrowania sekretów. Jeśli go nie podasz, serwer zachowa klucz w katalogu danych.",
    },
    "workspace.service.lanHttps": {
      label: "HTTPS w sieci lokalnej",
      description: "Uruchamia zainstalowaną usługę systemową z nasłuchem HTTPS na zarejestrowanym prywatnym adresie IPv4.",
    },
    "workspace.servicesOff": {
      label: "Wyłączone usługi",
      description: "Podaj wyłączone usługi według ID modułu, np. chat. Ich funkcje są blokowane, aplikacje znikają z menu, a zadania są zatrzymywane. Przegląd w konsoli administratora pokazuje usługi niezbędne pozostałym, których nie można wyłączyć.",
    },
    "workspace.startPage": {
      label: "Strona startowa",
      description: "ID aplikacji otwieranej po zalogowaniu (drive, chat, mail, calendar, tasks, meet, sites) lub company dla strony firmowej. Domyślnie otwiera się wybrana i opublikowana strona firmowa przy włączonym sites.home.landing, w przeciwnym razie Dysk.",
    },
    "workspace.startPage.personal": {
      label: "Zezwalaj członkom na wybór strony startowej",
      description: "Pozwala wybrać stronę startową w sekcji Ustawienia › Ogólne. Po wyłączeniu wszyscy używają strony organizacji lub grupy.",
    },
    "workspace.storage": {
      label: "Miejsce na dane",
      description: "Pliki są przechowywane w lokalnym katalogu danych lub w magazynie obiektów zgodnym z S3, współdzielonym przez kilka komputerów.",
      options: { "local": "Magazyn lokalny", "s3": "Magazyn obiektów S3" },
    },
    "workspace.testing": {
      label: "Testowanie",
      description: "Dodaje funkcje potrzebne do testów kompleksowych. Nigdy nie włączaj poza tymi testami.",
    },
    "workspace.trustedOrigins": {
      label: "Zaufane adresy obszaru roboczego",
      description: "Dodatkowe dokładne źródła HTTP lub HTTPS umożliwiające dostęp do obszaru. Linki i wywołania zwrotne używają głównego adresu.",
    },
    "workspace.trustedProxies": {
      label: "Zaufane serwery proxy",
      description: "Adresy IP lub zakresy CIDR odwrotnych serwerów proxy, których nagłówek X-Forwarded-Proto jest zaufany przy kontroli szyfrowania (np. 127.0.0.1, 10.0.0.0/8). Puste pole oznacza brak zaufania do przekazanych nagłówków.",
    },
    "workspace.url": {
      label: "Adres",
      description: "Adres, pod którym można otworzyć obszar roboczy.",
    },
    "workspace.webRoot": {
      label: "Strona internetowa",
      description: "Zbudowana strona udostępniana przeglądarkom przez serwer. Bez niej dostępne jest tylko API.",
    },
    "workspace.webhooks.privateAddresses": {
      label: "Dostarczanie do sieci prywatnych",
      description: "Pozwala kierować zewnętrzne subskrypcje i wywołania zwrotne do sieci prywatnych firmy (10.0.0.0/8, 172.16.0.0/12, 192.168.0.0/16, fc00::/7). Po wyłączeniu dostępny jest tylko publiczny internet. Adresy pętli zwrotnej i łącza lokalnego używane przez metadane chmury są zawsze wykluczone.",
    },
    "workspace.worker": {
      label: "Proces roboczy",
      description: "Dostarcza zdarzenia i wykonuje zadania. Tryb embedded działa z API, off uruchamia tylko API, a only tylko proces roboczy. Procesy współdzielą kolejki.",
      options: { "embedded": "W tym samym procesie co API", "off": "Tylko API", "only": "Tylko proces roboczy" },
    },
    "workspace.workerInterval": {
      label: "Odstęp odpytywania procesu roboczego",
      description: "Co ile milisekund proces sprawdza zadania, o których nie dostał powiadomienia.",
    },
  },
  "sk-SK": {
    "workspace.phoneBinary": {
      label: "Spustiteľný súbor telefónnej služby",
      description: "Voliteľná cesta k spustiteľnému súboru natívnej služby OWS Phone.",
    },
    "workspace.phoneSipBind": {
      label: "Adresa na počúvanie SIP",
      description: "Lokálna adresa a port UDP pre dôveryhodné pripojenia SIP.",
    },
    "workspace.phoneTlsBind": {
      label: "Adresa na počúvanie zabezpečených pripojení SIP",
      description: "Voliteľná lokálna adresa a port pre prichádzajúce pripojenia SIP cez TLS.",
    },
    "workspace.phoneTlsCert": {
      label: "Certifikát SIP",
      description: "Cesta k reťazcu certifikátov vo formáte PEM na príjem zabezpečených pripojení SIP.",
    },
    "workspace.phoneTlsKey": {
      label: "Súbor súkromného kľúča SIP",
      description: "Lokálna cesta k súkromnému kľúču vo formáte PEM na príjem zabezpečených pripojení SIP.",
    },
    "workspace.phoneTlsCa": {
      label: "Dôveryhodné certifikačné autority SIP",
      description: "Voliteľná cesta k balíku dôveryhodných certifikátov PEM, ktorý nahradí predvolené koreňové certifikáty.",
    },
    "workspace.phonePublicIp": {
      label: "Verejná IP adresa telefónnej služby",
      description: "IP adresa oznamovaná ostatným uzlom telefónnej siete.",
    },
    "workspace.phoneHosts": {
      label: "Ciele SIP",
      description: "Povolené názvy hostiteľov SIP s voliteľnými portmi oddelené čiarkami.",
    },
    "workspace.phoneSources": {
      label: "Siete pre prichádzajúce spojenia SIP",
      description: "Dôveryhodné signalizačné siete v zápise CIDR oddelené čiarkami.",
    },
    "workspace.phoneMedia": {
      label: "Siete na prenos médií telefonických hovorov",
      description: "Povolené siete RTP v zápise CIDR oddelené čiarkami.",
    },
    "workspace.phonePorts": {
      label: "Porty UDP pre telefóniu",
      description: "Voliteľný rozsah portov UDP na prenos médií. Prvé a posledné číslo portu oddeľte spojovníkom.",
    },
    "workspace.androidApps": {
      label: "Aplikácie Android",
      description: "Aplikácie Android otvárajúce odkazy priestoru. Uveďte balík a odtlačok SHA-256 podpisového certifikátu, napríklad com.example.workspace@AB:CD:….",
    },
    "workspace.appleApps": {
      label: "Aplikácie iOS",
      description: "Aplikácie iOS otvárajúce odkazy priestoru. Uveďte ID tímu a ID balíka, napríklad ABCDE12345.com.example.workspace.",
    },
    "workspace.auth": {
      label: "Spôsob prihlásenia",
      description: "Použite local pre osobný priestor, oidc pre firemného poskytovateľa identity alebo accounts pre účty spravované pracovným priestorom.",
      options: { "local": "Osobný pracovný priestor", "oidc": "Firemné prihlásenie (OIDC)", "accounts": "Účty pracovného priestoru" },
    },
    "workspace.brand.color": {
      label: "Farba značky",
      description: "Hlavná farba organizácie vo formáte #rrggbb. Svetlejšie a tmavšie odtiene sa dopočítajú. Ak je text v tejto farbe alebo na tomto pozadí nečitateľný, farba sa odmietne a zobrazí sa kontrast (4.5:1, WCAG 2.2). Prázdne pole ponechá pôvodnú farbu.",
    },
    "workspace.brand.font": {
      label: "Písmo",
      description: "default ponechá písmo rozhrania, system použije písmo zariadenia a serif miestne pätkové písmo. Písma sa nikdy nesťahujú z iných stránok.",
      options: { "default": "Predvolené pre rozhranie", "system": "Písmo zariadenia", "serif": "Pätkové" },
    },
    "workspace.brand.imageHeight": {
      label: "Najväčšia výška obrázka značky",
      description: "Najväčšia výška loga alebo značky v pixeloch. Predvolene 132 ako pri zobrazení vlastného loga v Google Workspace.",
    },
    "workspace.brand.imageKilobytes": {
      label: "Najväčšia veľkosť obrázka značky",
      description: "Najväčšia veľkosť loga alebo značky v kB. Predvolene 10 podľa limitu pre logo organizácie v Microsoft 365. Google Workspace limit nezverejňuje.",
    },
    "workspace.brand.imageWidth": {
      label: "Najväčšia šírka obrázka značky",
      description: "Najväčšia šírka loga alebo značky v pixeloch. Predvolene 320 ako pri zobrazení vlastného loga v Google Workspace.",
    },
    "workspace.brand.sharedLogo": {
      label: "Logo svetlej témy",
      description: "Predvolené logo pre karty prehliadača, prihlasovacie stránky, hlavičky a malé ikony. Zdieľané logá predvolenej organizácie sú verejné.",
    },
    "workspace.brand.sharedLogoDark": {
      label: "Logo tmavej témy",
      description: "Zdieľané logo tmavého režimu. Jediné logo platí pre obe témy. Zdieľané logá predvolenej organizácie sú verejné.",
    },
    "workspace.brand.logoDark": {
      label: "Logo hlavičky v tmavej téme",
      description: "Logo hlavičky tmavej témy. Predvolene sa použije bežné logo.",
    },
    "workspace.brand.markDark": {
      label: "Malé logo v tmavej téme",
      description: "Malá značka tmavej témy. Predvolene sa použije bežná značka.",
    },
    "workspace.brand.favicon": {
      label: "Ikona karty prehliadača",
      description: "Ikona kariet prehliadača. Nastavenie predvolenej organizácie platí aj na verejnej prihlasovacej stránke.",
    },
    "workspace.brand.signInLogo": {
      label: "Logo prihlásenia",
      description: "Logo vstupných stránok. Nastavenie predvolenej organizácie platí aj na verejnej prihlasovacej stránke.",
    },
    "workspace.brand.signInLogoDark": {
      label: "Logo prihlásenia v tmavej téme",
      description: "Logo vstupných stránok v tmavom režime. Nastavenie predvolenej organizácie platí aj na verejnej prihlasovacej stránke.",
    },
    "workspace.brand.productName": {
      label: "Názov produktu",
      description: "Názov produktu v názvoch a na vstupných stránkach. Nastavenie predvolenej organizácie platí aj na verejnej prihlasovacej stránke.",
    },
    "workspace.brand.logo": {
      label: "Logo hlavičky",
      description: "Logo organizácie pri účte v každej hlavičke. admin.brand.image.set uloží odkaz na rastrový obrázok v priestore s nižšie uvedenými limitmi. Statické SVG sa skonvertujú na PNG. Nedá sa nastaviť cez premennú prostredia.",
    },
    "workspace.brand.mark": {
      label: "Malé logo",
      description: "Malá takmer štvorcová značka tam, kde sa logo nezmestí, napríklad v hlavičke na mobile. Uloženie a limity sú rovnaké ako pre logo.",
    },
    "workspace.brand.name": {
      label: "Názov značky",
      description: "Názov organizácie vedľa loga alebo namiesto neho, ak chýba. Najviac 200 znakov. Bez nastavenia sa zobrazia len názvy priestoru.",
    },
    "workspace.brand.navigation": {
      label: "Navigačné odkazy",
      description: "Odkazy v spúšťači aplikácií v zadanom poradí. Menovku oddeľte od adresy zvislou čiarou (Intranet|https://intranet.example). Najviac 12 stránok priestoru (#/…) alebo adries https.",
    },
    "workspace.brand.shape": {
      label: "Tvar rohov",
      description: "default zachová rohy rozhrania, soft ich mierne zaoblí a square ponechá pravé uhly. Fotky ľudí ostávajú okrúhle.",
      options: { "default": "Predvolené pre rozhranie", "soft": "Mierne zaoblené", "square": "Pravouhlé" },
    },
    "workspace.desktopPackages": {
      label: "Aplikácia pre počítač",
      description: "Priečinok so súborom desktop.json, jeho podpisom a inštalačnými balíkmi aplikácie pre počítač, ak ich priestor poskytuje sám. Bez neho sa aplikácia zodpovedajúca tomuto vydaniu získava z miesta, kde ju zverejňuje projekt.",
    },
    "workspace.interface.pack": {
      label: "Balík rozhrania",
      description: "Rozloženie a vzhľad pre celú organizáciu (napríklad google alebo slack). Skupiny ani používatelia ich nemôžu zmeniť, aby všetci používali rovnaké rozloženie.",
    },
    "workspace.interface.theme": {
      label: "Téma vzhľadu",
      description: "Osobná farebná schéma. system sa riadi zariadením, light ponechá svetlú tému a dark tmavú.",
      options: { "system": "Podľa systému", "light": "Svetlá", "dark": "Tmavá" },
    },
    "workspace.interface.palette": {
      label: "Paleta farieb",
      description: "Paleta aktívneho balíka rozhrania (napríklad blue, slate, emerald, plum). Správcovia môžu určiť predvolenú hodnotu a uzamknúť ju pre členov.",
    },
    "workspace.interface.layout": {
      label: "Osobné rozloženie rozhrania",
      description: "Osobné nastavenia rozloženia vo formáte JSON podľa ID balíka, napríklad pripnutie a odopnutie aplikácií na navigačnom paneli.",
    },
    "workspace.bus": {
      label: "Zbernica správ",
      description: "Jeden počítač predvolene používa pamäť. Pre klaster zadajte spoločnú adresu Redis alebo kompatibilnej služby Valkey s redis:// alebo rediss://. Uzly oddeľte čiarkami. Adresa môže obsahovať heslo.",
    },
    "workspace.chatBatchReads": {
      label: "Zoskupiť označenia prečítania v čete",
      description: "Experimentálne zoskupuje nezávislé označenia prečítania do jednej transakcie PostgreSQL.",
    },
    "workspace.chatWriters": {
      label: "Procesy zápisu četu",
      description: "Počet procesov API, ktoré rozdeľujú zápisy konverzácií konzistentným hašovaním. S preferovaným uzlom predvolene jeden, inak bežné striedanie.",
    },
    "workspace.chatWriterNode": {
      label: "Preferovaný uzol zápisu četu",
      description: "ID preferovaného uzla klastra na zápis konverzácií. Ak nie je dostupný, brána použije iné pripravené procesy API.",
    },
    "workspace.liveDedicated": {
      label: "Vyhradené procesy v reálnom čase",
      description: "Pripojenia WebSocket vyžadujú vyhradené procesy v reálnom čase bez prepnutia na procesy API.",
    },
    "workspace.liveDirect": {
      label: "Priame doručenie v reálnom čase",
      description: "Smeruje súkromné udalosti a správy medzi dvoma ľuďmi do kanálov príjemcov. Zapnite až po aktualizácii všetkých procesov klastra.",
    },
    "workspace.liveRouter": {
      label: "Index odberov v reálnom čase",
      description: "Cesta k dôveryhodnému súboru ows_live.wasm. Ak zostane prázdna, odbery prehľadá proces API.",
    },
    "workspace.configFile": {
      label: "Súbor nasadenia",
      description: "Súbor JSON s nastaveniami podľa kľúča. Číta sa pred premennými prostredia, ktoré majú prednosť.",
    },
    "workspace.coversUrl": {
      label: "Adresa služby obálok",
      description: "Voliteľná služba, ktorá z uloženého obsahu vytvára obálky súborov a obrázky pre programy.",
    },
    "workspace.coversDebounceSeconds": {
      label: "Čakanie na obnovenie obálky v sekundách",
      description: "Počet sekúnd prestávky v úpravách pred obnovením existujúcej obálky na pozadí (0 až 300).",
    },
    "workspace.data": {
      label: "Adresár údajov",
      description: "Umiestnenie nahratých a konvertovaných súborov na serveri a pri použití SQLite aj databáz.",
    },
    "workspace.dataSync.sqliteDirs": {
      label: "Adresáre synchronizácie údajov SQLite",
      description: "Voliteľný zoznam povolených adresárov pre synchronizáciu SQLite organizácie a oddelení. Adresár údajov pracovného priestoru je vždy zakázaný.",
    },
    "workspace.database": {
      label: "Databáza",
      description: "Databáza na ukladanie údajov pracovného priestoru.",
      options: { "sqlite": "SQLite", "postgres": "PostgreSQL" },
    },
    "workspace.ocrPort": {
      label: "Lokálny port OCR",
      description: "Voliteľná služba OCR počúva na tomto porte adresy spätnej slučky počítača.",
    },
    "workspace.ocrRegion": {
      label: "Oblasť lokálnej služby OCR",
      description: "Oblasť, v ktorej miestna služba spracúva nahraté obrázky a skenované strany.",
    },
    "workspace.searchEngine": {
      label: "Vyhľadávanie podľa kľúčových slov",
      description: "Použite vstavaný index Tantivy, hľadajte priamo v databáze alebo posielajte dopyty vyhradeným vyhľadávacím uzlom.",
      options: { "tantivy": "Vstavaný index Tantivy", "database": "Databáza pracovného priestoru", "replicas": "Vyhradené vyhľadávacie uzly" },
    },
    "workspace.databaseFailoverWait": {
      label: "Čakanie pri prepnutí po zlyhaní",
      description: "Koľko sekúnd čakať na primárny server PostgreSQL pri prepnutí. Potom sa volanie odmietne s možnosťou zopakovania.",
    },
    "workspace.databasePool": {
      label: "Pripojenia PostgreSQL",
      description: "Najväčší počet pripojení PostgreSQL udržiavaných jedným procesom.",
    },
    "workspace.databaseReplicaUrl": {
      label: "Adresa repliky PostgreSQL",
      description: "Adresa repliky PostgreSQL pre prehľady a ďalšie čítania, pri ktorých neprekáža mierne oneskorenie. Obsahuje heslo.",
    },
    "workspace.databaseUrl": {
      label: "Adresa PostgreSQL",
      description: "Adresa databázy PostgreSQL. Obsahuje heslo.",
    },
    "workspace.feedbackIssueToken": {
      label: "Token podnetov spätnej väzby",
      description: "Voliteľný token Bearer odosielaný na WORKSPACE_FEEDBACK_ISSUE_URL pri kopírovaní spätnej väzby k produktu. Nikdy sa nezapisuje do denníka ani nevracia klientom.",
    },
    "workspace.feedbackIssueUrl": {
      label: "Webhook podnetov spätnej väzby",
      description: "Voliteľný webhook HTTP alebo HTTPS na prijímanie súhrnov spätnej väzby k produktu bez citlivých údajov. Všetky podnety sa aj bez neho ukladajú lokálne.",
    },
    "workspace.drainSeconds": {
      label: "Čakanie pri zastavení",
      description: "Koľko sekúnd pri zastavení proces čaká na dokončenie požiadaviek a úloh pred odovzdaním zvyšných úloh iným procesom.",
    },
    "workspace.embedOrigins": {
      label: "Pôvody portálov na vloženie",
      description: "Presné pôvody HTTPS, ktoré môžu vkladať výber súborov a editor organizácie. Lokálny vývojový server môže používať HTTP na spätnej slučke.",
    },
    "workspace.events.storageDays": {
      label: "Uchovávanie pracovnej aktivity",
      description: "Určuje históriu pracovného priestoru a životnosť odoslaných udalostí. Skrátením sa staršie udalosti pri ďalšom čistení natrvalo odstránia. Predĺženie ich neobnoví. Audit a prehrávanie odberov majú vlastné pravidlá.",
      options: { "30": "30 dní", "90": "90 dní", "180": "180 dní", "365": "365 dní" },
    },
    "workspace.events.retentionDays": {
      label: "Počet dní na opätovné čítanie udalostí",
      description: "Koľko dní môže aplikácia alebo správca znova čítať udalosti organizácie od kurzora a získať tak udalosti vynechané odberom.",
    },
    "workspace.gateway.tlsCertificate": {
      label: "Certifikát brány",
      description: "Súbor PEM s certifikátom TLS brány. Bez certifikátu a kľúča sa za službou poskytujúcou TLS používa nešifrované HTTP.",
    },
    "workspace.gateway.tlsKey": {
      label: "Kľúč brány",
      description: "Súbor PEM so súkromným kľúčom brány.",
    },
    "workspace.journal": {
      label: "Denník odvolaní",
      description: "Každé odvolanie aj záznam auditu sa okamžite uložia mimo počítača do adresára na inom zväzku, syslog://host:514 alebo s3://bucket/prefix. Pri obnove sa opäť uplatnia odvolania po zálohe. Povinné pri podnikovom nasadení.",
    },
    "workspace.log": {
      label: "Formát denníka",
      description: "Formát text vytvára čitateľné riadky. Formát json zapisuje pre zberač jeden objekt na riadok s časom, úrovňou, správou, počítačom, rolami a ID požiadavky.",
      options: { "json": "JSON", "text": "Text" },
    },
    "workspace.logLevel": {
      label: "Úroveň denníka",
      description: "Najnižšia úroveň záznamov v denníku (error, warn, info, debug).",
      options: { "error": "Chyba", "warn": "Upozornenie", "info": "Informácie", "debug": "Ladenie" },
    },
    "workspace.mailBackupDir": {
      label: "Adresár archívu pošty",
      description: "Voliteľný adresár archívu alebo zálohy pošty zahrnutý do online záloh a obnovený spolu s údajmi priestoru.",
    },
    "workspace.mcpAdministration": {
      label: "Správa cez MCP",
      description: "Umožní oprávneným aplikáciám meniť cez MCP nastavenia organizácie, členov a práva aplikácií. Po vypnutí nie sú klientom MCP dostupné žiadne správcovské funkcie.",
    },
    "workspace.metrics": {
      label: "Metriky pre Prometheus",
      description: "Adresa host:port samostatného rozhrania pre Prometheus na /metrics, napríklad 127.0.0.1:9464. Cez vstupný bod je nedostupná. Predvolene vypnuté.",
    },
    "workspace.modelProxies": {
      label: "Profily proxy pre modely",
      description: "Mapa JSON názvov schválených proxy pre modely a adries URL HTTP, HTTPS alebo SOCKS5. Poverenia ostávajú na serveri.",
    },
    "workspace.metricsToken": {
      label: "Token metrík",
      description: "Token Bearer, ktorým Prometheus číta metriky. Bez neho ich môže čítať každý s prístupom k rozhraniu.",
    },
    "workspace.modules": {
      label: "Moduly",
      description: "Moduly načítané serverom. Bez nastavenia načíta všetky, pri hodnote none žiadne.",
    },
    "workspace.nativeMail.clamavAddr": {
      label: "Adresa ClamAV",
      description: "Voliteľná adresa TCP alebo soketu pomocnej služby ClamAV pre `open-workspace-mail`.",
    },
    "workspace.nativeMail.endpoint": {
      label: "Koncový bod natívnej pošty",
      description: "Adresa na pripojenie priestoru k `open-workspace-mail` (`unix:///...`, `http://...`, `https://...`).",
    },
    "workspace.nativeMail.engine": {
      label: "Poštové jadro",
      description: "Poštové jadro `native` (`open-workspace-mail`) na vlastnom serveri.",
      options: { "native": "Natívne jadro" },
    },
    "workspace.nativeMail.gatewayUrl": {
      label: "URL spätného volania brány natívnej pošty",
      description: "Základná URL pre spätné volania z `open-workspace-mail` na `/internal/mail-gateway/v1/*`.",
    },
    "workspace.nativeMail.imapBind": {
      label: "Adresa počúvania IMAP pre poštu",
      description: "Adresa, na ktorej `open-workspace-mail` počúva pripojenia IMAP.",
    },
    "workspace.nativeMail.internalSecret": {
      label: "Interné tajomstvo natívnej pošty",
      description: "Zdieľané tajomstvo Bearer servera API a `open-workspace-mail`.",
    },
    "workspace.nativeMail.proxyProtocol": {
      label: "Protokol PROXY pre poštu",
      description: "Určuje, či `open-workspace-mail` očakáva hlavičky protokolu HAProxy PROXY na externých rozhraniach.",
    },
    "workspace.nativeMail.rspamdFailMode": {
      label: "Postup pri zlyhaní Rspamd",
      description: "Ako spracovať poštu, keď voliteľná pomocná služba Rspamd nie je dostupná.",
      options: { "open": "Povoliť", "closed": "Odmietnuť" },
    },
    "workspace.nativeMail.rspamdUrl": {
      label: "Adresa Rspamd",
      description: "Voliteľná URL pomocnej služby Rspamd pre `open-workspace-mail`.",
    },
    "workspace.nativeMail.smtpBind": {
      label: "Adresa počúvania prichádzajúcich spojení SMTP",
      description: "Adresa, na ktorej `open-workspace-mail` prijíma prichádzajúcu poštu cez SMTP.",
    },
    "workspace.nativeMail.submissionBind": {
      label: "Adresa počúvania na odosielanie pošty",
      description: "Adresa, na ktorej `open-workspace-mail` prijíma overené odosielanie cez SMTP.",
    },
    "workspace.nativeMail.testPeerAddr": {
      label: "Adresa testovacieho uzla pošty",
      description: "Nahradí adresu uzla v testovacom režime na simuláciu vzdialeného doručenia. Len spätná slučka.",
    },
    "workspace.nativeMail.tlsCert": {
      label: "Certifikát TLS pre poštu",
      description: "Cesta k certifikátu TLS vo formáte PEM pre počúvajúce rozhrania `open-workspace-mail`.",
    },
    "workspace.nativeMail.tlsKey": {
      label: "Súkromný kľúč TLS pre poštu",
      description: "Cesta k súkromnému kľúču TLS vo formáte PEM pre počúvajúce rozhrania `open-workspace-mail`.",
    },
    "workspace.oidc.clientId": {
      label: "ID klienta",
      description: "ID pracovného priestoru u poskytovateľa.",
    },
    "workspace.oidc.clientSecret": {
      label: "Tajný kľúč klienta",
      description: "Tajný kľúč pracovného priestoru u poskytovateľa.",
    },
    "workspace.oidc.domains": {
      label: "Povolené domény",
      description: "Prihlásiť sa môžu len osoby s overenou adresou v jednej z týchto domén.",
    },
    "workspace.oidc.issuer": {
      label: "Poskytovateľ OpenID Connect",
      description: "Poskytovateľ identity na prihlásenie.",
    },
    "workspace.oidc.name": {
      label: "Názov poskytovateľa",
      description: "Názov poskytovateľa na prihlasovacom tlačidle.",
    },
    "workspace.renderPage": {
      label: "Stránka vykresľovania",
      description: "Zostavená stránka na vykresľovanie obálok súborov.",
    },
    "workspace.requestLifeDays": {
      label: "Platnosť žiadosti",
      description: "Koľko dní žiadosť o oprávnenie, potvrdenie, prístup alebo výnimku čaká na rozhodnutie pred postúpením ďalším osobám alebo vypršaním. Nezávisí od požadovanej doby (AGP-032).",
    },
    "workspace.roles": {
      label: "Roly",
      description: "Kombinujte api, collab, worker alebo spustite jedinú rolu zo zoznamu gateway, live, search, exchange. Vyhradený uzol exchange spracúva import a export Office. Predvolene platia roly pri vstupe do klastra alebo prvé tri. Nastavte cez ows start --roles.",
    },
    "workspace.s3.accessKeyId": {
      label: "ID prístupového kľúča",
      description: "ID kľúča na prístup k úložisku. Ak ho nezadáte, použijú sa poverenia nájdené nástrojmi AWS.",
    },
    "workspace.s3.bucket": {
      label: "Kontajner",
      description: "Existujúci kontajner na obsah súborov.",
    },
    "workspace.s3.endpoint": {
      label: "Adresa objektového úložiska",
      description: "Adresa úložiska kompatibilného s S3, napríklad http://seaweedfs:8333. Pre Amazon S3 nechajte prázdne.",
    },
    "workspace.s3.pathStyle": {
      label: "Kontajner v ceste",
      description: "Uvedie názov kontajnera v ceste URL. Predvolene zapnuté pri zadaní adresy úložiska.",
    },
    "workspace.s3.prefix": {
      label: "Predpona kľúča",
      description: "Pridáva sa pred každý kľúč zapísaný pracovným priestorom, aby sa kontajner dal zdieľať.",
    },
    "workspace.s3.region": {
      label: "Oblasť objektového úložiska",
      description: "Oblasť, v ktorej sa nachádza kontajner.",
    },
    "workspace.s3.secretAccessKey": {
      label: "Tajný prístupový kľúč",
      description: "Tajná časť tohto páru prístupových kľúčov.",
    },
    "workspace.secretKey": {
      label: "Tajný kľúč",
      description: "Kľúč s dĺžkou 32 bajtov v kódovaní Base64 na šifrovanie tajných údajov. Ak ho nezadáte, server uloží kľúč do adresára údajov.",
    },
    "workspace.service.lanHttps": {
      label: "HTTPS v miestnej sieti",
      description: "Spustí nainštalovanú systémovú službu s počúvaním HTTPS na zaregistrovanej súkromnej adrese IPv4.",
    },
    "workspace.servicesOff": {
      label: "Vypnuté služby",
      description: "Zadajte vypnuté služby podľa ID modulu, napríklad chat. Funkcie sa zablokujú, aplikácie zmiznú zo spúšťača a úlohy sa zastavia. Prehľad správcu uvádza nevyhnutné služby, ktoré nemožno vypnúť.",
    },
    "workspace.startPage": {
      label: "Úvodná stránka",
      description: "ID aplikácie po prihlásení (drive, chat, mail, calendar, tasks, meet, sites) alebo company pre firemnú stránku. Predvolene sa otvorí určená a publikovaná firemná stránka pri zapnutom sites.home.landing, inak Disk.",
    },
    "workspace.startPage.personal": {
      label: "Povoliť členom výber úvodnej stránky",
      description: "Umožní vybrať úvodnú stránku v časti Nastavenia › Všeobecné. Po vypnutí všetci použijú stránku organizácie alebo skupiny.",
    },
    "workspace.storage": {
      label: "Úložisko",
      description: "Obsah súborov sa ukladá v miestnom adresári údajov alebo v objektovom úložisku kompatibilnom s S3 zdieľanom viacerými počítačmi.",
      options: { "local": "Miestne úložisko", "s3": "Objektové úložisko S3" },
    },
    "workspace.testing": {
      label: "Testovanie",
      description: "Pridá funkcie pre komplexné testy celého systému. Mimo týchto testov nikdy nezapínajte.",
    },
    "workspace.trustedOrigins": {
      label: "Dôveryhodné adresy pracovného priestoru",
      description: "Ďalšie presné pôvody HTTP alebo HTTPS na prístup k priestoru. Odkazy a spätné volania používajú hlavnú adresu.",
    },
    "workspace.trustedProxies": {
      label: "Dôveryhodné proxy servery",
      description: "Adresy IP alebo rozsahy CIDR reverzných proxy, ktorých hlavičke X-Forwarded-Proto sa dôveruje pri overovaní šifrovania (napr. 127.0.0.1, 10.0.0.0/8). Ak pole ostane prázdne, preposlaným hlavičkám sa nedôveruje.",
    },
    "workspace.url": {
      label: "Adresa",
      description: "Adresa na otvorenie pracovného priestoru.",
    },
    "workspace.webRoot": {
      label: "Webová stránka",
      description: "Zostavená stránka, ktorú server poskytuje prehliadačom. Bez nej je dostupné len API.",
    },
    "workspace.webhooks.privateAddresses": {
      label: "Doručovanie do súkromných sietí",
      description: "Povolí doručovanie externých odberov a spätných volaní do súkromných sietí firmy (10.0.0.0/8, 172.16.0.0/12, 192.168.0.0/16, fc00::/7). Po vypnutí je dostupný iba verejný internet. Adresy spätnej slučky a lokálneho spojenia pre cloudové metadáta sú vždy vylúčené.",
    },
    "workspace.worker": {
      label: "Pracovný proces",
      description: "Doručuje udalosti a vykonáva úlohy. Režim embedded beží s API, off spustí len API a only len pracovný proces. Procesy zdieľajú fronty.",
      options: { "embedded": "V rovnakom procese ako API", "off": "Len API", "only": "Len pracovný proces" },
    },
    "workspace.workerInterval": {
      label: "Interval kontroly pracovného procesu",
      description: "Ako často v milisekundách proces hľadá úlohy bez upozornenia.",
    },
  },
  "id-ID": {
    "workspace.phoneBinary": {
      label: "File eksekusi layanan telepon",
      description: "Jalur opsional ke file eksekusi layanan bawaan OWS Phone.",
    },
    "workspace.phoneSipBind": {
      label: "Alamat pemantauan SIP",
      description: "Alamat dan port UDP lokal untuk koneksi SIP tepercaya.",
    },
    "workspace.phoneTlsBind": {
      label: "Alamat pemantauan SIP aman",
      description: "Alamat dan port lokal opsional untuk koneksi SIP masuk melalui TLS.",
    },
    "workspace.phoneTlsCert": {
      label: "Sertifikat SIP",
      description: "Jalur ke rantai sertifikat PEM untuk penerima koneksi SIP aman.",
    },
    "workspace.phoneTlsKey": {
      label: "File kunci privat SIP",
      description: "Jalur lokal ke kunci privat PEM untuk penerima koneksi SIP aman.",
    },
    "workspace.phoneTlsCa": {
      label: "Otoritas sertifikat SIP tepercaya",
      description: "Jalur opsional ke kumpulan sertifikat tepercaya PEM yang menggantikan sertifikat akar bawaan.",
    },
    "workspace.phonePublicIp": {
      label: "IP publik layanan telepon",
      description: "Alamat IP yang diumumkan ke sistem telepon di ujung lain.",
    },
    "workspace.phoneHosts": {
      label: "Tujuan SIP",
      description: "Nama host SIP yang diizinkan beserta port opsional, dipisahkan dengan koma.",
    },
    "workspace.phoneSources": {
      label: "Jaringan SIP masuk",
      description: "Jaringan pensinyalan tepercaya dalam notasi CIDR, dipisahkan dengan koma.",
    },
    "workspace.phoneMedia": {
      label: "Jaringan media telepon",
      description: "Jaringan RTP yang diizinkan dalam notasi CIDR, dipisahkan dengan koma.",
    },
    "workspace.phonePorts": {
      label: "Port UDP telepon",
      description: "Rentang port UDP untuk media (opsional). Pisahkan nomor port awal dan akhir dengan tanda hubung.",
    },
    "workspace.androidApps": {
      label: "Aplikasi Android",
      description: "Aplikasi Android yang membuka tautan ruang kerja. Masukkan paket dan sidik jari SHA-256 sertifikat penandatanganan, misalnya com.example.workspace@AB:CD:….",
    },
    "workspace.appleApps": {
      label: "Aplikasi iOS",
      description: "Aplikasi iOS yang membuka tautan ruang kerja. Masukkan ID tim dan ID bundel, misalnya ABCDE12345.com.example.workspace.",
    },
    "workspace.auth": {
      label: "Metode login",
      description: "Gunakan local untuk ruang pribadi, oidc untuk penyedia identitas perusahaan, atau accounts untuk akun yang dikelola ruang kerja.",
      options: { "local": "Ruang kerja pribadi", "oidc": "Login perusahaan (OIDC)", "accounts": "Akun ruang kerja" },
    },
    "workspace.brand.color": {
      label: "Warna merek",
      description: "Warna utama organisasi dalam format #rrggbb. Corak terang dan gelap dihitung darinya. Jika teks sulit dibaca dengan warna ini sebagai teks atau latar, warna ditolak dan kontras terukur ditampilkan (4.5:1, WCAG 2.2). Kosongkan untuk mempertahankan warna asli.",
    },
    "workspace.brand.font": {
      label: "Font",
      description: "default mempertahankan fon antarmuka, system memakai fon perangkat, dan serif memakai fon berkait pada perangkat. Fon tidak pernah diambil dari situs lain.",
      options: { "default": "Default antarmuka", "system": "Font perangkat", "serif": "Serif" },
    },
    "workspace.brand.imageHeight": {
      label: "Tinggi maksimum gambar merek",
      description: "Tinggi maksimum logo atau ikon dalam piksel. Default 132 sesuai tampilan logo khusus di Google Workspace.",
    },
    "workspace.brand.imageKilobytes": {
      label: "Ukuran maksimum gambar merek",
      description: "Ukuran maksimum logo atau ikon dalam KB. Default 10 sesuai batas logo organisasi di Microsoft 365. Google Workspace tidak memublikasikan batas ini.",
    },
    "workspace.brand.imageWidth": {
      label: "Lebar maksimum gambar merek",
      description: "Lebar maksimum logo atau ikon dalam piksel. Default 320 sesuai tampilan logo khusus di Google Workspace.",
    },
    "workspace.brand.sharedLogo": {
      label: "Logo tema terang",
      description: "Logo default untuk tab browser, halaman login, tajuk, dan ikon kecil. Logo bersama organisasi default bersifat publik.",
    },
    "workspace.brand.sharedLogoDark": {
      label: "Logo tema gelap",
      description: "Logo bersama untuk mode gelap. Jika hanya ada satu logo, kedua tema menggunakannya. Logo bersama organisasi default bersifat publik.",
    },
    "workspace.brand.logoDark": {
      label: "Logo header tema gelap",
      description: "Logo tajuk untuk tema gelap. Secara default memakai logo biasa.",
    },
    "workspace.brand.markDark": {
      label: "Logo ringkas tema gelap",
      description: "Ikon kecil untuk tema gelap. Secara default memakai ikon biasa.",
    },
    "workspace.brand.favicon": {
      label: "Ikon tab browser",
      description: "Ikon tab browser. Setelan organisasi default juga berlaku di halaman login publik.",
    },
    "workspace.brand.signInLogo": {
      label: "Logo halaman login",
      description: "Logo halaman masuk. Setelan organisasi default juga berlaku di halaman login publik.",
    },
    "workspace.brand.signInLogoDark": {
      label: "Logo halaman login tema gelap",
      description: "Logo halaman masuk dalam mode gelap. Setelan organisasi default juga berlaku di halaman login publik.",
    },
    "workspace.brand.productName": {
      label: "Nama produk",
      description: "Nama produk pada judul dan halaman masuk. Setelan organisasi default juga berlaku di halaman login publik.",
    },
    "workspace.brand.logo": {
      label: "Logo header",
      description: "Logo organisasi di samping akun di tiap tajuk. admin.brand.image.set menulis referensi ke gambar raster yang disimpan ruang kerja dengan batas di bawah. SVG statis dikonversi ke PNG. Tidak dapat diatur lewat variabel lingkungan.",
    },
    "workspace.brand.mark": {
      label: "Logo ringkas",
      description: "Gambar kecil hampir persegi untuk ruang yang tidak cukup bagi logo, seperti tajuk di ponsel. Penyimpanan dan batasnya sama dengan logo.",
    },
    "workspace.brand.name": {
      label: "Nama merek",
      description: "Nama organisasi di samping logo atau menggantikannya jika tidak ada logo. Maksimal 200 karakter. Jika kosong, hanya nama ruang kerja yang ditampilkan.",
    },
    "workspace.brand.navigation": {
      label: "Tautan navigasi",
      description: "Tautan peluncur aplikasi sesuai urutan dengan label, garis vertikal, dan alamat (Intranet|https://intranet.example). Maksimal 12 halaman ruang kerja (#/…) atau alamat https.",
    },
    "workspace.brand.shape": {
      label: "Bentuk sudut",
      description: "default mempertahankan sudut antarmuka, soft sedikit membulatkan semua sudut, dan square membuatnya siku-siku. Foto orang tetap bulat.",
      options: { "default": "Default antarmuka", "soft": "Sedikit membulat", "square": "Siku-siku" },
    },
    "workspace.desktopPackages": {
      label: "Aplikasi desktop",
      description: "Folder berisi desktop.json, tanda tangannya, dan paket instalasi aplikasi desktop, jika ruang kerja membagikannya sendiri. Tanpanya, aplikasi yang sesuai dengan rilis ini diambil dari tempat proyek memublikasikannya.",
    },
    "workspace.interface.pack": {
      label: "Paket antarmuka",
      description: "Tata letak dan tampilan seluruh organisasi (misalnya google atau slack). Grup dan anggota tidak dapat menggantinya agar semua memakai tata letak yang sama.",
    },
    "workspace.interface.theme": {
      label: "Tema tampilan",
      description: "Preferensi warna pribadi. system mengikuti perangkat, light selalu terang, dan dark selalu gelap.",
      options: { "system": "Ikuti sistem", "light": "Terang", "dark": "Gelap" },
    },
    "workspace.interface.palette": {
      label: "Palet warna",
      description: "Palet paket antarmuka aktif (misalnya blue, slate, emerald, plum). Admin dapat menetapkan nilai default dan menguncinya untuk anggota.",
    },
    "workspace.interface.layout": {
      label: "Tata letak antarmuka pribadi",
      description: "Preferensi tata letak pribadi dalam JSON per ID paket, misalnya aplikasi yang disematkan atau dilepas di bilah navigasi.",
    },
    "workspace.bus": {
      label: "Bus pesan",
      description: "Satu mesin memakai memori secara default. Untuk kluster gunakan alamat bersama Redis atau Valkey yang kompatibel dengan awalan redis:// atau rediss://. Pisahkan simpul dengan koma. Alamat dapat berisi sandi.",
    },
    "workspace.chatBatchReads": {
      label: "Kelompokkan tanda baca pesan chat",
      description: "Fitur eksperimental untuk mengelompokkan penanda baca independen dalam satu transaksi PostgreSQL.",
    },
    "workspace.chatWriters": {
      label: "Proses penulisan chat",
      description: "Jumlah proses API yang membagi penulisan percakapan dengan hashing konsisten. Default satu jika ada simpul pilihan, jika tidak gunakan rotasi biasa.",
    },
    "workspace.chatWriterNode": {
      label: "Simpul pilihan untuk penulisan chat",
      description: "ID simpul kluster pilihan untuk menulis percakapan. Jika tidak tersedia, gateway memakai proses API lain yang siap.",
    },
    "workspace.liveDedicated": {
      label: "Proses waktu nyata khusus",
      description: "Gunakan hanya proses waktu nyata khusus untuk WebSocket tanpa beralih ke proses API.",
    },
    "workspace.liveDirect": {
      label: "Pengiriman langsung waktu nyata",
      description: "Arahkan peristiwa pribadi dan pesan satu lawan satu ke saluran penerima. Aktifkan hanya setelah semua proses kluster diperbarui.",
    },
    "workspace.liveRouter": {
      label: "Indeks langganan waktu nyata",
      description: "Jalur file ows_live.wasm tepercaya. Kosongkan agar proses API memindai langganan.",
    },
    "workspace.configFile": {
      label: "File deployment",
      description: "File JSON berisi setelan berdasarkan kunci. Dibaca lebih dahulu lalu ditimpa oleh variabel lingkungan.",
    },
    "workspace.coversUrl": {
      label: "Alamat layanan sampul",
      description: "Layanan opsional yang membuat sampul file dari konten tersimpan dan file gambar untuk program.",
    },
    "workspace.coversDebounceSeconds": {
      label: "Jeda pembaruan sampul (detik)",
      description: "Detik jeda setelah penyuntingan beruntun sebelum menggambar ulang sampul yang ada di latar belakang (0 hingga 300).",
    },
    "workspace.data": {
      label: "Direktori data",
      description: "Lokasi server menyimpan file unggahan, hasil konversi, dan basis data jika menggunakan SQLite.",
    },
    "workspace.dataSync.sqliteDirs": {
      label: "Direktori sinkronisasi data SQLite",
      description: "Daftar opsional direktori yang boleh dibuka koneksi sinkronisasi SQLite organisasi dan departemen. Direktori data ruang kerja selalu ditolak.",
    },
    "workspace.database": {
      label: "Basis data",
      description: "Basis data yang menyimpan data ruang kerja.",
      options: { "sqlite": "SQLite", "postgres": "PostgreSQL" },
    },
    "workspace.ocrPort": {
      label: "Port OCR lokal",
      description: "Layanan OCR opsional mendengarkan port ini pada alamat loopback mesin ini.",
    },
    "workspace.ocrRegion": {
      label: "Wilayah OCR lokal",
      description: "Wilayah tempat layanan lokal memproses gambar unggahan dan halaman pindaian.",
    },
    "workspace.searchEngine": {
      label: "Pencarian kata kunci",
      description: "Gunakan indeks Tantivy bawaan, cari langsung di basis data, atau kirim kueri ke simpul pencarian khusus.",
      options: { "tantivy": "Indeks Tantivy bawaan", "database": "Basis data ruang kerja", "replicas": "Simpul pencarian khusus" },
    },
    "workspace.databaseFailoverWait": {
      label: "Waktu tunggu alih gagal",
      description: "Batas detik menunggu server utama PostgreSQL saat alih gagal sebelum panggilan ditolak dan dapat dicoba lagi.",
    },
    "workspace.databasePool": {
      label: "Koneksi PostgreSQL",
      description: "Jumlah maksimum koneksi PostgreSQL yang dipertahankan tiap proses.",
    },
    "workspace.databaseReplicaUrl": {
      label: "Alamat replika PostgreSQL",
      description: "Alamat replika baca PostgreSQL untuk laporan dan pembacaan lain yang menoleransi sedikit keterlambatan. Alamat ini berisi sandi.",
    },
    "workspace.databaseUrl": {
      label: "Alamat PostgreSQL",
      description: "Alamat basis data PostgreSQL. Alamat ini berisi sandi.",
    },
    "workspace.feedbackIssueToken": {
      label: "Token tiket masukan",
      description: "Token Bearer opsional yang dikirim ke WORKSPACE_FEEDBACK_ISSUE_URL saat menyalin masukan produk. Tidak pernah dicatat di log atau dikembalikan ke klien.",
    },
    "workspace.feedbackIssueUrl": {
      label: "Webhook tiket masukan",
      description: "Webhook HTTP atau HTTPS opsional untuk menerima ringkasan masukan produk tanpa data sensitif. Semua kiriman selalu disimpan secara lokal meski webhook tidak diatur.",
    },
    "workspace.drainSeconds": {
      label: "Waktu tunggu penghentian",
      description: "Detik yang diberikan untuk menyelesaikan permintaan dan tugas saat proses dihentikan sebelum sisa tugas dialihkan ke proses lain.",
    },
    "workspace.embedOrigins": {
      label: "Asal portal penyematan",
      description: "Asal HTTPS persis yang boleh menyematkan pemilih dan editor organisasi. Server pengembangan lokal dapat menggunakan asal HTTP loopback.",
    },
    "workspace.events.storageDays": {
      label: "Retensi aktivitas kerja",
      description: "Atur riwayat ruang kerja dan masa simpan peristiwa terkirim. Memperpendek masa ini menghapus permanen peristiwa lama saat pembersihan berikutnya. Memperpanjangnya tidak memulihkannya. Audit dan pemutaran ulang langganan memiliki aturan tersendiri.",
      options: { "30": "30 hari", "90": "90 hari", "180": "180 hari", "365": "365 hari" },
    },
    "workspace.events.retentionDays": {
      label: "Batas hari pembacaan ulang peristiwa",
      description: "Jumlah hari aplikasi atau admin dapat membaca ulang peristiwa organisasi dari kursor untuk mengambil yang terlewat oleh langganan.",
    },
    "workspace.gateway.tlsCertificate": {
      label: "Sertifikat gateway",
      description: "File PEM sertifikat TLS gateway. Tanpa sertifikat dan kunci, gunakan HTTP tanpa enkripsi di belakang layanan yang menangani TLS.",
    },
    "workspace.gateway.tlsKey": {
      label: "Kunci gateway",
      description: "File PEM kunci privat gateway.",
    },
    "workspace.journal": {
      label: "Jurnal pencabutan",
      description: "Setiap pencabutan dan catatan auditnya langsung disalin ke luar mesin dalam direktori volume lain, syslog://host:514, atau s3://bucket/prefix. Pemulihan menerapkan kembali pencabutan setelah pencadangan. Wajib untuk penerapan perusahaan.",
    },
    "workspace.log": {
      label: "Format log",
      description: "Format text menghasilkan baris yang mudah dibaca. Format json menulis satu objek per baris untuk pengumpul berisi waktu, tingkat, pesan, mesin, peran, dan ID permintaan.",
      options: { "json": "JSON", "text": "Teks" },
    },
    "workspace.logLevel": {
      label: "Tingkat log",
      description: "Tingkat minimum yang disimpan dalam log (error, warn, info, debug).",
      options: { "error": "Kesalahan", "warn": "Peringatan", "info": "Informasi", "debug": "Debug" },
    },
    "workspace.mailBackupDir": {
      label: "Direktori arsip email",
      description: "Direktori arsip atau cadangan email opsional yang disertakan dalam pencadangan daring dan dipulihkan bersama data ruang kerja.",
    },
    "workspace.mcpAdministration": {
      label: "Administrasi melalui MCP",
      description: "Izinkan aplikasi berwenang mengubah setelan organisasi, anggota, dan izin aplikasi melalui MCP. Jika nonaktif, klien MCP tidak mendapat fungsi administrasi.",
    },
    "workspace.metrics": {
      label: "Metrik Prometheus",
      description: "Alamat host:port pendengar terpisah untuk Prometheus di /metrics, misalnya 127.0.0.1:9464. Tidak dapat dijangkau lewat titik masuk. Secara default nonaktif.",
    },
    "workspace.modelProxies": {
      label: "Profil proksi model",
      description: "Pemetaan JSON nama proksi model yang disetujui ke URL HTTP, HTTPS, atau SOCKS5. Kredensial tetap di server.",
    },
    "workspace.metricsToken": {
      label: "Token metrik",
      description: "Token Bearer yang digunakan Prometheus untuk membaca metrik. Tanpa token, siapa pun yang dapat menjangkau pendengar bisa membacanya.",
    },
    "workspace.modules": {
      label: "Modul",
      description: "Modul yang dimuat server ini. Jika tidak diatur, semua dimuat. Nilai none tidak memuat modul apa pun.",
    },
    "workspace.nativeMail.clamavAddr": {
      label: "Alamat ClamAV",
      description: "Alamat TCP atau soket opsional layanan pendamping ClamAV untuk `open-workspace-mail`.",
    },
    "workspace.nativeMail.endpoint": {
      label: "Endpoint email bawaan",
      description: "Alamat koneksi ruang kerja ke `open-workspace-mail` (`unix:///...`, `http://...`, `https://...`).",
    },
    "workspace.nativeMail.engine": {
      label: "Mesin email",
      description: "Mesin email yang dihosting sendiri `native` (`open-workspace-mail`).",
      options: { "native": "Mesin bawaan" },
    },
    "workspace.nativeMail.gatewayUrl": {
      label: "URL panggilan balik gateway email bawaan",
      description: "URL dasar panggilan balik dari `open-workspace-mail` ke `/internal/mail-gateway/v1/*`.",
    },
    "workspace.nativeMail.imapBind": {
      label: "Alamat dengar IMAP email",
      description: "Alamat tempat `open-workspace-mail` mendengarkan koneksi IMAP.",
    },
    "workspace.nativeMail.internalSecret": {
      label: "Rahasia internal email bawaan",
      description: "Rahasia Bearer bersama server API dan `open-workspace-mail`.",
    },
    "workspace.nativeMail.proxyProtocol": {
      label: "Protokol PROXY email",
      description: "Tentukan apakah `open-workspace-mail` mengharapkan header protokol HAProxy PROXY pada pendengar eksternal.",
    },
    "workspace.nativeMail.rspamdFailMode": {
      label: "Tindakan saat Rspamd gagal",
      description: "Cara menangani email saat layanan pendamping opsional Rspamd tidak terjangkau.",
      options: { "open": "Izinkan", "closed": "Tolak" },
    },
    "workspace.nativeMail.rspamdUrl": {
      label: "Alamat Rspamd",
      description: "URL opsional layanan pendamping Rspamd untuk `open-workspace-mail`.",
    },
    "workspace.nativeMail.smtpBind": {
      label: "Alamat dengar SMTP masuk",
      description: "Alamat tempat `open-workspace-mail` menerima email SMTP masuk.",
    },
    "workspace.nativeMail.submissionBind": {
      label: "Alamat dengar pengajuan email",
      description: "Alamat tempat `open-workspace-mail` mendengarkan pengiriman SMTP terautentikasi.",
    },
    "workspace.nativeMail.testPeerAddr": {
      label: "Alamat rekan uji email",
      description: "Ganti alamat rekan dalam mode uji untuk menyimulasikan pengiriman jarak jauh. Hanya alamat loopback.",
    },
    "workspace.nativeMail.tlsCert": {
      label: "Sertifikat TLS email",
      description: "Jalur sertifikat TLS berformat PEM yang digunakan pendengar `open-workspace-mail`.",
    },
    "workspace.nativeMail.tlsKey": {
      label: "Kunci privat TLS email",
      description: "Jalur kunci privat TLS berformat PEM yang digunakan pendengar `open-workspace-mail`.",
    },
    "workspace.oidc.clientId": {
      label: "ID klien",
      description: "ID ruang kerja di penyedia identitas.",
    },
    "workspace.oidc.clientSecret": {
      label: "Rahasia klien",
      description: "Rahasia ruang kerja di penyedia identitas.",
    },
    "workspace.oidc.domains": {
      label: "Domain yang diizinkan",
      description: "Hanya pengguna dengan alamat email terverifikasi di salah satu domain ini yang dapat login.",
    },
    "workspace.oidc.issuer": {
      label: "Penyedia OpenID Connect",
      description: "Penyedia identitas untuk login.",
    },
    "workspace.oidc.name": {
      label: "Nama penyedia",
      description: "Nama penyedia yang muncul di tombol login.",
    },
    "workspace.renderPage": {
      label: "Halaman render",
      description: "Halaman hasil build untuk menggambar sampul file.",
    },
    "workspace.requestLifeDays": {
      label: "Masa berlaku permintaan",
      description: "Jumlah hari permintaan izin, konfirmasi, akses, atau pengecualian menunggu keputusan sebelum dialihkan ke pengambil keputusan berikutnya atau kedaluwarsa. Terpisah dari durasi yang diminta (AGP-032).",
    },
    "workspace.roles": {
      label: "Peran",
      description: "Gabungkan api, collab, worker atau jalankan satu peran dari gateway, live, search, exchange. Simpul khusus exchange menangani impor dan ekspor Office. Defaultnya peran saat bergabung ke kluster atau tiga peran pertama. Atur dengan ows start --roles.",
    },
    "workspace.s3.accessKeyId": {
      label: "ID kunci akses",
      description: "ID kunci untuk mengakses penyimpanan. Jika kosong, kredensial yang ditemukan alat AWS akan digunakan.",
    },
    "workspace.s3.bucket": {
      label: "Bucket",
      description: "Bucket yang sudah ada untuk menyimpan isi file.",
    },
    "workspace.s3.endpoint": {
      label: "Alamat penyimpanan objek",
      description: "Alamat penyimpanan kompatibel S3, misalnya http://seaweedfs:8333. Kosongkan untuk Amazon S3.",
    },
    "workspace.s3.pathStyle": {
      label: "Bucket di jalur",
      description: "Cantumkan nama bucket di jalur URL. Aktif secara default jika alamat penyimpanan diberikan.",
    },
    "workspace.s3.prefix": {
      label: "Awalan kunci",
      description: "Ditambahkan di depan setiap kunci yang ditulis ruang kerja agar bucket dapat digunakan bersama.",
    },
    "workspace.s3.region": {
      label: "Wilayah penyimpanan objek",
      description: "Wilayah tempat bucket berada.",
    },
    "workspace.s3.secretAccessKey": {
      label: "Kunci akses rahasia",
      description: "Bagian rahasia dari pasangan kunci akses tersebut.",
    },
    "workspace.secretKey": {
      label: "Kunci rahasia",
      description: "Kunci 32 byte berformat Base64 untuk mengenkripsi rahasia. Jika tidak ditetapkan, server menyimpan kunci di direktori data.",
    },
    "workspace.service.lanHttps": {
      label: "HTTPS jaringan lokal",
      description: "Mulai layanan sistem terinstal dengan pendengar HTTPS pada alamat IPv4 privat yang terdaftar.",
    },
    "workspace.servicesOff": {
      label: "Layanan yang dinonaktifkan",
      description: "Tentukan layanan yang dinonaktifkan menurut ID modul, misalnya chat. Fungsinya diblokir, aplikasinya dihapus dari peluncur, dan tugasnya berhenti. Ringkasan admin menampilkan layanan penting yang tidak bisa dinonaktifkan.",
    },
    "workspace.startPage": {
      label: "Halaman awal",
      description: "ID aplikasi yang dibuka setelah login (drive, chat, mail, calendar, tasks, meet, sites) atau company untuk beranda perusahaan. Secara default beranda dibuka jika ditetapkan, dipublikasikan, dan sites.home.landing aktif. Jika tidak, Drive dibuka.",
    },
    "workspace.startPage.personal": {
      label: "Izinkan anggota memilih halaman awal sendiri",
      description: "Izinkan anggota memilih halaman awal di Setelan › Umum. Jika nonaktif, semua mengikuti halaman awal organisasi atau grup.",
    },
    "workspace.storage": {
      label: "Penyimpanan",
      description: "Simpan isi file di direktori data lokal atau penyimpanan objek kompatibel S3 yang dipakai bersama beberapa mesin.",
      options: { "local": "Penyimpanan lokal", "s3": "Penyimpanan objek S3" },
    },
    "workspace.testing": {
      label: "Pengujian",
      description: "Tambahkan fungsi yang diperlukan untuk pengujian menyeluruh. Jangan pernah aktifkan di luar pengujian tersebut.",
    },
    "workspace.trustedOrigins": {
      label: "Alamat ruang kerja tepercaya",
      description: "Asal HTTP atau HTTPS tambahan yang harus sama persis untuk mengakses ruang kerja. Tautan dan panggilan balik memakai alamat utama.",
    },
    "workspace.trustedProxies": {
      label: "Proksi tepercaya",
      description: "Alamat IP atau rentang CIDR proksi balik yang header X-Forwarded-Proto-nya dipercaya saat memeriksa enkripsi (misalnya 127.0.0.1, 10.0.0.0/8). Jika kosong, tidak ada header terusan yang dipercaya.",
    },
    "workspace.url": {
      label: "Alamat",
      description: "Alamat untuk membuka ruang kerja.",
    },
    "workspace.webRoot": {
      label: "Halaman web",
      description: "Halaman hasil build yang disajikan server ke browser. Tanpanya, hanya API yang tersedia.",
    },
    "workspace.webhooks.privateAddresses": {
      label: "Pengiriman ke jaringan privat",
      description: "Izinkan pengiriman langganan eksternal dan panggilan balik ke jaringan privat perusahaan (10.0.0.0/8, 172.16.0.0/12, 192.168.0.0/16, fc00::/7). Jika nonaktif, hanya internet publik yang dapat dijangkau. Alamat loopback dan link-local untuk metadata cloud selalu diblokir.",
    },
    "workspace.worker": {
      label: "Proses latar belakang",
      description: "Mengirim peristiwa dan menjalankan tugas. Gunakan embedded bersama API, off untuk API saja, atau only untuk proses latar belakang saja. Beberapa proses berbagi antrean.",
      options: { "embedded": "Dalam proses yang sama dengan API", "off": "API saja", "only": "Proses latar belakang saja" },
    },
    "workspace.workerInterval": {
      label: "Interval pemeriksaan proses latar belakang",
      description: "Interval dalam milidetik untuk mencari tugas saat tidak ada notifikasi.",
    },
  },
  "vi-VN": {
    "workspace.phoneBinary": {
      label: "Tệp thực thi dịch vụ điện thoại",
      description: "Đường dẫn đến tệp thực thi của dịch vụ OWS Phone gốc (không bắt buộc).",
    },
    "workspace.phoneSipBind": {
      label: "Địa chỉ lắng nghe SIP",
      description: "Địa chỉ và cổng UDP cục bộ cho các kết nối SIP đáng tin cậy.",
    },
    "workspace.phoneTlsBind": {
      label: "Địa chỉ lắng nghe SIP bảo mật",
      description: "Địa chỉ và cổng cục bộ cho các kết nối SIP đến qua TLS (không bắt buộc).",
    },
    "workspace.phoneTlsCert": {
      label: "Chứng chỉ SIP",
      description: "Đường dẫn đến chuỗi chứng chỉ PEM cho trình lắng nghe SIP bảo mật.",
    },
    "workspace.phoneTlsKey": {
      label: "Tệp khoá riêng SIP",
      description: "Đường dẫn cục bộ đến khoá riêng PEM cho trình lắng nghe SIP bảo mật.",
    },
    "workspace.phoneTlsCa": {
      label: "Tổ chức cấp chứng chỉ SIP đáng tin cậy",
      description: "Đường dẫn đến gói chứng chỉ đáng tin cậy dạng PEM để thay thế các chứng chỉ gốc mặc định (không bắt buộc).",
    },
    "workspace.phonePublicIp": {
      label: "IP công khai của dịch vụ điện thoại",
      description: "Địa chỉ IP được thông báo cho các hệ thống điện thoại ở đầu bên kia.",
    },
    "workspace.phoneHosts": {
      label: "Đích kết nối SIP",
      description: "Tên máy chủ SIP được phép kèm cổng nếu cần, phân tách bằng dấu phẩy.",
    },
    "workspace.phoneSources": {
      label: "Mạng SIP đến",
      description: "Các mạng báo hiệu đáng tin cậy theo ký hiệu CIDR, phân tách bằng dấu phẩy.",
    },
    "workspace.phoneMedia": {
      label: "Mạng truyền dữ liệu đa phương tiện cho cuộc gọi",
      description: "Các mạng RTP được phép theo ký hiệu CIDR, phân tách bằng dấu phẩy.",
    },
    "workspace.phonePorts": {
      label: "Cổng UDP cho dịch vụ điện thoại",
      description: "Phạm vi cổng UDP cho dữ liệu đa phương tiện (không bắt buộc). Ngăn cách số cổng đầu và cuối bằng dấu gạch nối.",
    },
    "workspace.androidApps": {
      label: "Ứng dụng Android",
      description: "Ứng dụng Android mở liên kết không gian làm việc. Nhập tên gói và dấu vân tay SHA-256 của chứng chỉ ký, ví dụ com.example.workspace@AB:CD:….",
    },
    "workspace.appleApps": {
      label: "Ứng dụng iOS",
      description: "Ứng dụng iOS mở liên kết không gian làm việc. Nhập ID nhóm và ID gói, ví dụ ABCDE12345.com.example.workspace.",
    },
    "workspace.auth": {
      label: "Phương thức đăng nhập",
      description: "Dùng local cho không gian cá nhân, oidc cho nhà cung cấp danh tính của công ty hoặc accounts cho tài khoản do không gian làm việc quản lý.",
      options: { "local": "Không gian cá nhân", "oidc": "Đăng nhập công ty (OIDC)", "accounts": "Tài khoản không gian làm việc" },
    },
    "workspace.brand.color": {
      label: "Màu thương hiệu",
      description: "Màu chính của tổ chức theo dạng #rrggbb. Hệ thống tự tính các sắc độ sáng và tối. Nếu khó đọc khi dùng làm màu chữ hoặc nền, màu bị từ chối và độ tương phản đo được sẽ hiển thị (4.5:1, WCAG 2.2). Để trống để giữ màu gốc.",
    },
    "workspace.brand.font": {
      label: "Phông chữ",
      description: "default giữ phông giao diện, system dùng phông hệ thống và serif dùng phông có chân trên thiết bị. Không bao giờ tải phông từ trang khác.",
      options: { "default": "Mặc định của giao diện", "system": "Phông chữ thiết bị", "serif": "Có chân" },
    },
    "workspace.brand.imageHeight": {
      label: "Chiều cao ảnh thương hiệu tối đa",
      description: "Chiều cao tối đa của biểu trưng hoặc biểu tượng theo pixel. Mặc định 132 như cách Google Workspace hiển thị biểu trưng tuỳ chỉnh.",
    },
    "workspace.brand.imageKilobytes": {
      label: "Dung lượng ảnh thương hiệu tối đa",
      description: "Dung lượng tối đa của biểu trưng hoặc biểu tượng theo KB. Mặc định là 10 theo giới hạn biểu trưng tổ chức của Microsoft 365. Google Workspace không công bố giới hạn này.",
    },
    "workspace.brand.imageWidth": {
      label: "Chiều rộng ảnh thương hiệu tối đa",
      description: "Chiều rộng tối đa của biểu trưng hoặc biểu tượng theo pixel. Mặc định 320 như cách Google Workspace hiển thị biểu trưng tuỳ chỉnh.",
    },
    "workspace.brand.sharedLogo": {
      label: "Biểu trưng giao diện sáng",
      description: "Biểu trưng mặc định cho thẻ trình duyệt, trang đăng nhập, đầu trang và biểu tượng nhỏ. Biểu trưng chung của tổ chức mặc định được hiển thị công khai.",
    },
    "workspace.brand.sharedLogoDark": {
      label: "Biểu trưng giao diện tối",
      description: "Biểu trưng chung cho chế độ tối. Nếu chỉ có một, cả hai giao diện sẽ dùng chung. Biểu trưng chung của tổ chức mặc định được hiển thị công khai.",
    },
    "workspace.brand.logoDark": {
      label: "Biểu trưng đầu trang giao diện tối",
      description: "Biểu trưng đầu trang cho giao diện tối. Mặc định dùng biểu trưng thường.",
    },
    "workspace.brand.markDark": {
      label: "Biểu trưng thu gọn giao diện tối",
      description: "Biểu tượng nhỏ cho giao diện tối. Mặc định dùng biểu tượng thường.",
    },
    "workspace.brand.favicon": {
      label: "Biểu tượng thẻ trình duyệt",
      description: "Biểu tượng thẻ trình duyệt. Cài đặt của tổ chức mặc định cũng áp dụng cho trang đăng nhập công khai.",
    },
    "workspace.brand.signInLogo": {
      label: "Biểu trưng đăng nhập",
      description: "Biểu trưng trang truy cập. Cài đặt của tổ chức mặc định cũng áp dụng cho trang đăng nhập công khai.",
    },
    "workspace.brand.signInLogoDark": {
      label: "Biểu trưng đăng nhập giao diện tối",
      description: "Biểu trưng trang truy cập ở chế độ tối. Cài đặt của tổ chức mặc định cũng áp dụng cho trang đăng nhập công khai.",
    },
    "workspace.brand.productName": {
      label: "Tên sản phẩm",
      description: "Tên sản phẩm trong tiêu đề và trang truy cập. Cài đặt của tổ chức mặc định cũng áp dụng cho trang đăng nhập công khai.",
    },
    "workspace.brand.logo": {
      label: "Biểu trưng đầu trang",
      description: "Biểu trưng tổ chức cạnh tài khoản ở mỗi đầu trang. admin.brand.image.set ghi tham chiếu tới ảnh raster trong không gian làm việc theo giới hạn bên dưới. SVG tĩnh được chuyển thành PNG. Không thể đặt qua biến môi trường.",
    },
    "workspace.brand.mark": {
      label: "Biểu trưng thu gọn",
      description: "Hình nhỏ gần vuông dùng khi không đủ chỗ cho biểu trưng, như đầu trang trên điện thoại. Cách lưu và giới hạn như biểu trưng.",
    },
    "workspace.brand.name": {
      label: "Tên thương hiệu",
      description: "Tên tổ chức cạnh biểu trưng hoặc thay thế nếu không có biểu trưng. Tối đa 200 ký tự. Để trống để chỉ hiện tên của không gian làm việc.",
    },
    "workspace.brand.navigation": {
      label: "Đường liên kết điều hướng",
      description: "Liên kết trong trình khởi chạy theo thứ tự, gồm nhãn, dấu gạch đứng và địa chỉ (Intranet|https://intranet.example). Tối đa 12 trang trong không gian làm việc (#/…) hoặc địa chỉ https.",
    },
    "workspace.brand.shape": {
      label: "Kiểu góc",
      description: "default giữ góc của giao diện, soft bo nhẹ mọi góc và square tạo góc vuông. Ảnh chân dung vẫn tròn.",
      options: { "default": "Mặc định của giao diện", "soft": "Bo tròn nhẹ", "square": "Vuông" },
    },
    "workspace.desktopPackages": {
      label: "Ứng dụng máy tính",
      description: "Thư mục chứa desktop.json, chữ ký của tệp này và các gói cài đặt ứng dụng máy tính, dành cho không gian làm việc tự phân phối. Nếu không đặt, ứng dụng tương ứng với bản phát hành này được tải từ nơi dự án phát hành.",
    },
    "workspace.interface.pack": {
      label: "Gói giao diện",
      description: "Bố cục và giao diện chung cho tổ chức (ví dụ google hoặc slack). Nhóm và cá nhân không thể thay đổi để mọi người cùng dùng một bố cục.",
    },
    "workspace.interface.theme": {
      label: "Chủ đề giao diện",
      description: "Tuỳ chọn màu cá nhân. system theo thiết bị, light luôn sáng và dark luôn tối.",
      options: { "system": "Theo hệ thống", "light": "Sáng", "dark": "Tối" },
    },
    "workspace.interface.palette": {
      label: "Bảng màu",
      description: "Bảng màu của gói giao diện đang dùng (ví dụ blue, slate, emerald, plum). Quản trị viên có thể đặt giá trị mặc định và khoá để thành viên không thay đổi.",
    },
    "workspace.interface.layout": {
      label: "Bố cục giao diện cá nhân",
      description: "Tuỳ chọn bố cục cá nhân dạng JSON theo ID gói, ví dụ ứng dụng được ghim hoặc bỏ ghim trên thanh điều hướng.",
    },
    "workspace.bus": {
      label: "Bus thông điệp",
      description: "Một máy mặc định dùng bộ nhớ. Với cụm, dùng địa chỉ Redis chung hoặc Valkey tương thích bắt đầu bằng redis:// hoặc rediss://. Phân tách các nút bằng dấu phẩy. Địa chỉ có thể chứa mật khẩu.",
    },
    "workspace.chatBatchReads": {
      label: "Xử lý hàng loạt dấu đã đọc trong trò chuyện",
      description: "Tính năng thử nghiệm gộp các dấu đã đọc độc lập vào cùng một giao dịch PostgreSQL.",
    },
    "workspace.chatWriters": {
      label: "Tiến trình ghi trò chuyện",
      description: "Số tiến trình API phân chia thao tác ghi theo cuộc trò chuyện bằng hàm băm nhất quán. Mặc định là một khi có nút ưu tiên, nếu không thì luân phiên bình thường.",
    },
    "workspace.chatWriterNode": {
      label: "Nút ưu tiên ghi trò chuyện",
      description: "ID nút cụm ưu tiên ghi cuộc trò chuyện. Khi nút không khả dụng, cổng dùng các tiến trình API khác đã sẵn sàng.",
    },
    "workspace.liveDedicated": {
      label: "Tiến trình thời gian thực chuyên dụng",
      description: "Chỉ dùng tiến trình thời gian thực chuyên dụng cho kết nối WebSocket, không chuyển sang tiến trình API.",
    },
    "workspace.liveDirect": {
      label: "Chuyển trực tiếp theo thời gian thực",
      description: "Chuyển sự kiện riêng và tin nhắn giữa hai người tới kênh người nhận. Chỉ bật sau khi nâng cấp mọi tiến trình trong cụm.",
    },
    "workspace.liveRouter": {
      label: "Chỉ mục đăng ký thời gian thực",
      description: "Đường dẫn đến tệp ows_live.wasm đáng tin cậy. Để trống để tiến trình API quét đăng ký.",
    },
    "workspace.configFile": {
      label: "Tệp triển khai",
      description: "Tệp JSON chứa cài đặt theo khoá. Tệp được đọc trước và biến môi trường sẽ ghi đè các giá trị tương ứng.",
    },
    "workspace.coversUrl": {
      label: "Địa chỉ dịch vụ ảnh bìa",
      description: "Dịch vụ tuỳ chọn tạo ảnh bìa tệp từ nội dung đã lưu và tệp ảnh cho chương trình.",
    },
    "workspace.coversDebounceSeconds": {
      label: "Thời gian chờ vẽ lại ảnh bìa (giây)",
      description: "Số giây chờ sau khi ngừng chỉnh sửa liên tục trước khi vẽ lại ảnh bìa hiện có trong nền (0 đến 300).",
    },
    "workspace.data": {
      label: "Thư mục dữ liệu",
      description: "Nơi máy chủ lưu tệp đã tải lên, tệp đã chuyển đổi và cơ sở dữ liệu nếu dùng SQLite.",
    },
    "workspace.dataSync.sqliteDirs": {
      label: "Thư mục đồng bộ dữ liệu SQLite",
      description: "Danh sách tuỳ chọn các thư mục cho phép kết nối đồng bộ SQLite của tổ chức và phòng ban mở. Thư mục dữ liệu không gian làm việc luôn bị chặn.",
    },
    "workspace.database": {
      label: "Cơ sở dữ liệu",
      description: "Cơ sở dữ liệu lưu dữ liệu của không gian làm việc.",
      options: { "sqlite": "SQLite", "postgres": "PostgreSQL" },
    },
    "workspace.ocrPort": {
      label: "Cổng OCR cục bộ",
      description: "Dịch vụ OCR tuỳ chọn lắng nghe cổng này tại địa chỉ vòng lặp của máy.",
    },
    "workspace.ocrRegion": {
      label: "Khu vực OCR cục bộ",
      description: "Khu vực dịch vụ cục bộ xử lý ảnh tải lên và trang quét.",
    },
    "workspace.searchEngine": {
      label: "Tìm kiếm theo từ khoá",
      description: "Dùng chỉ mục Tantivy tích hợp, tìm trực tiếp trong cơ sở dữ liệu hoặc gửi truy vấn đến các nút tìm kiếm chuyên dụng.",
      options: { "tantivy": "Chỉ mục Tantivy tích hợp", "database": "Cơ sở dữ liệu không gian làm việc", "replicas": "Nút tìm kiếm chuyên dụng" },
    },
    "workspace.databaseFailoverWait": {
      label: "Thời gian chờ chuyển đổi dự phòng",
      description: "Số giây chờ máy chủ chính PostgreSQL khi chuyển đổi dự phòng. Quá hạn, lệnh gọi bị từ chối và có thể thử lại.",
    },
    "workspace.databasePool": {
      label: "Số kết nối PostgreSQL",
      description: "Số kết nối PostgreSQL tối đa mà mỗi tiến trình duy trì.",
    },
    "workspace.databaseReplicaUrl": {
      label: "Địa chỉ bản sao PostgreSQL",
      description: "Địa chỉ bản sao chỉ đọc PostgreSQL cho báo cáo và truy vấn chấp nhận độ trễ nhỏ. Địa chỉ này chứa mật khẩu.",
    },
    "workspace.databaseUrl": {
      label: "Địa chỉ PostgreSQL",
      description: "Địa chỉ cơ sở dữ liệu PostgreSQL. Địa chỉ này chứa mật khẩu.",
    },
    "workspace.feedbackIssueToken": {
      label: "Mã truy cập phiếu phản hồi",
      description: "Mã Bearer tuỳ chọn gửi tới WORKSPACE_FEEDBACK_ISSUE_URL khi sao chép phản hồi sản phẩm. Không bao giờ ghi nhật ký hoặc trả về máy khách.",
    },
    "workspace.feedbackIssueUrl": {
      label: "Webhook phiếu phản hồi",
      description: "Webhook HTTP hoặc HTTPS tuỳ chọn nhận tóm tắt phản hồi sản phẩm đã loại bỏ dữ liệu nhạy cảm. Mọi phản hồi vẫn được lưu cục bộ khi không đặt.",
    },
    "workspace.drainSeconds": {
      label: "Thời gian chờ dừng",
      description: "Số giây chờ hoàn tất yêu cầu và tác vụ đang xử lý khi dừng tiến trình trước khi giao tác vụ còn lại cho tiến trình khác.",
    },
    "workspace.embedOrigins": {
      label: "Nguồn gốc cổng nhúng",
      description: "Các nguồn HTTPS chính xác được phép nhúng bộ chọn và trình chỉnh sửa của tổ chức. Máy chủ phát triển cục bộ có thể dùng nguồn HTTP vòng lặp.",
    },
    "workspace.events.storageDays": {
      label: "Thời hạn lưu hoạt động công việc",
      description: "Đặt khoảng lịch sử không gian làm việc và thời hạn lưu sự kiện đã gửi. Rút ngắn sẽ xoá vĩnh viễn sự kiện cũ ở lần dọn dẹp tiếp theo. Kéo dài không thể khôi phục chúng. Nhật ký kiểm tra và phát lại đăng ký có quy tắc riêng.",
      options: { "30": "30 ngày", "90": "90 ngày", "180": "180 ngày", "365": "365 ngày" },
    },
    "workspace.events.retentionDays": {
      label: "Số ngày có thể đọc lại sự kiện",
      description: "Số ngày ứng dụng hoặc quản trị viên có thể đọc lại sự kiện tổ chức từ con trỏ để lấy sự kiện đăng ký đã bỏ lỡ.",
    },
    "workspace.gateway.tlsCertificate": {
      label: "Chứng chỉ cổng",
      description: "Tệp PEM chứa chứng chỉ TLS của cổng. Nếu không có chứng chỉ và khoá, dùng HTTP không mã hoá phía sau dịch vụ xử lý TLS.",
    },
    "workspace.gateway.tlsKey": {
      label: "Khoá cổng",
      description: "Tệp PEM chứa khoá riêng của cổng.",
    },
    "workspace.journal": {
      label: "Nhật ký thu hồi",
      description: "Mỗi lần thu hồi và bản ghi kiểm tra được ghi ngay ra ngoài máy vào thư mục trên ổ đĩa khác, syslog://host:514 hoặc s3://bucket/prefix. Khi khôi phục, các lần thu hồi sau bản sao lưu được áp dụng lại. Bắt buộc với triển khai doanh nghiệp.",
    },
    "workspace.log": {
      label: "Định dạng nhật ký",
      description: "Định dạng text ghi các dòng dễ đọc. Định dạng json ghi mỗi dòng một đối tượng cho bộ thu thập gồm thời gian, cấp độ, thông báo, máy, vai trò và ID yêu cầu.",
      options: { "json": "JSON", "text": "Văn bản" },
    },
    "workspace.logLevel": {
      label: "Cấp độ nhật ký",
      description: "Cấp độ tối thiểu được lưu trong nhật ký (error, warn, info, debug).",
      options: { "error": "Lỗi", "warn": "Cảnh báo", "info": "Thông tin", "debug": "Gỡ lỗi" },
    },
    "workspace.mailBackupDir": {
      label: "Thư mục lưu trữ thư",
      description: "Thư mục lưu trữ hoặc sao lưu thư tuỳ chọn được đưa vào bản sao lưu trực tuyến và khôi phục cùng dữ liệu không gian làm việc.",
    },
    "workspace.mcpAdministration": {
      label: "Quản trị qua MCP",
      description: "Cho phép ứng dụng được cấp quyền quản trị thay đổi cài đặt tổ chức, thành viên và quyền ứng dụng qua MCP. Khi tắt, máy khách MCP không có chức năng quản trị nào.",
    },
    "workspace.metrics": {
      label: "Chỉ số Prometheus",
      description: "Địa chỉ host:port của trình lắng nghe riêng trả lời Prometheus tại /metrics, ví dụ 127.0.0.1:9464. Không thể truy cập qua điểm vào. Mặc định tắt.",
    },
    "workspace.modelProxies": {
      label: "Hồ sơ proxy mô hình",
      description: "Ánh xạ JSON từ tên proxy mô hình đã duyệt tới URL HTTP, HTTPS hoặc SOCKS5. Thông tin xác thực chỉ lưu trên máy chủ.",
    },
    "workspace.metricsToken": {
      label: "Mã truy cập chỉ số",
      description: "Mã Bearer mà Prometheus dùng để đọc chỉ số. Nếu không đặt, bất kỳ ai truy cập được trình lắng nghe đều có thể đọc.",
    },
    "workspace.modules": {
      label: "Mô-đun",
      description: "Các mô-đun máy chủ này tải. Không đặt thì tải tất cả, còn none thì không tải mô-đun nào.",
    },
    "workspace.nativeMail.clamavAddr": {
      label: "Địa chỉ ClamAV",
      description: "Địa chỉ TCP hoặc socket tuỳ chọn của dịch vụ hỗ trợ ClamAV dùng cho `open-workspace-mail`.",
    },
    "workspace.nativeMail.endpoint": {
      label: "Điểm cuối thư gốc",
      description: "Địa chỉ không gian làm việc dùng để kết nối `open-workspace-mail` (`unix:///...`, `http://...`, `https://...`).",
    },
    "workspace.nativeMail.engine": {
      label: "Công cụ xử lý thư",
      description: "Công cụ xử lý thư tự lưu trữ `native` (`open-workspace-mail`).",
      options: { "native": "Công cụ gốc" },
    },
    "workspace.nativeMail.gatewayUrl": {
      label: "URL gọi lại của cổng thư gốc",
      description: "URL cơ sở để `open-workspace-mail` gọi lại tới `/internal/mail-gateway/v1/*`.",
    },
    "workspace.nativeMail.imapBind": {
      label: "Địa chỉ lắng nghe IMAP của thư",
      description: "Địa chỉ `open-workspace-mail` lắng nghe kết nối IMAP.",
    },
    "workspace.nativeMail.internalSecret": {
      label: "Khoá bí mật nội bộ của thư gốc",
      description: "Khoá bí mật Bearer dùng chung giữa máy chủ API và `open-workspace-mail`.",
    },
    "workspace.nativeMail.proxyProtocol": {
      label: "Giao thức PROXY của thư",
      description: "Xác định `open-workspace-mail` có chờ tiêu đề giao thức HAProxy PROXY trên các trình lắng nghe bên ngoài hay không.",
    },
    "workspace.nativeMail.rspamdFailMode": {
      label: "Cách xử lý khi Rspamd gặp lỗi",
      description: "Cách xử lý thư khi không thể kết nối dịch vụ hỗ trợ Rspamd tuỳ chọn.",
      options: { "open": "Cho qua", "closed": "Từ chối" },
    },
    "workspace.nativeMail.rspamdUrl": {
      label: "Địa chỉ Rspamd",
      description: "URL tuỳ chọn của dịch vụ hỗ trợ Rspamd dùng cho `open-workspace-mail`.",
    },
    "workspace.nativeMail.smtpBind": {
      label: "Địa chỉ lắng nghe SMTP đến",
      description: "Địa chỉ `open-workspace-mail` nhận thư đến qua SMTP.",
    },
    "workspace.nativeMail.submissionBind": {
      label: "Địa chỉ lắng nghe gửi thư",
      description: "Địa chỉ `open-workspace-mail` lắng nghe yêu cầu gửi thư SMTP đã xác thực.",
    },
    "workspace.nativeMail.testPeerAddr": {
      label: "Địa chỉ máy ngang hàng thử thư",
      description: "Ghi đè địa chỉ máy ngang hàng trong chế độ thử để mô phỏng chuyển thư từ xa. Chỉ dùng địa chỉ vòng lặp.",
    },
    "workspace.nativeMail.tlsCert": {
      label: "Chứng chỉ TLS của thư",
      description: "Đường dẫn chứng chỉ TLS dạng PEM dùng cho các trình lắng nghe của `open-workspace-mail`.",
    },
    "workspace.nativeMail.tlsKey": {
      label: "Khoá riêng TLS của thư",
      description: "Đường dẫn khoá riêng TLS dạng PEM dùng cho các trình lắng nghe của `open-workspace-mail`.",
    },
    "workspace.oidc.clientId": {
      label: "ID ứng dụng khách",
      description: "ID không gian làm việc tại nhà cung cấp.",
    },
    "workspace.oidc.clientSecret": {
      label: "Khoá bí mật của ứng dụng khách",
      description: "Khoá bí mật của không gian làm việc tại nhà cung cấp.",
    },
    "workspace.oidc.domains": {
      label: "Miền được phép",
      description: "Chỉ người có địa chỉ email đã xác minh thuộc một trong các miền này mới có thể đăng nhập.",
    },
    "workspace.oidc.issuer": {
      label: "Nhà cung cấp OpenID Connect",
      description: "Nhà cung cấp danh tính dùng khi đăng nhập.",
    },
    "workspace.oidc.name": {
      label: "Tên nhà cung cấp",
      description: "Tên nhà cung cấp hiển thị trên nút đăng nhập.",
    },
    "workspace.renderPage": {
      label: "Trang kết xuất",
      description: "Trang đã biên dịch để vẽ ảnh bìa tệp.",
    },
    "workspace.requestLifeDays": {
      label: "Thời hạn yêu cầu",
      description: "Số ngày yêu cầu cấp quyền, xác nhận, truy cập hoặc ngoại lệ chờ quyết định trước khi chuyển cho người quyết định tiếp theo hoặc hết hạn. Độc lập với thời hạn được yêu cầu (AGP-032).",
    },
    "workspace.roles": {
      label: "Vai trò",
      description: "Kết hợp api, collab, worker hoặc chỉ chạy một vai trò trong nhóm gateway, live, search, exchange. Nút exchange chuyên xử lý nhập và xuất tệp Office. Mặc định dùng vai trò khi gia nhập cụm hoặc ba vai trò đầu. Đặt bằng ows start --roles.",
    },
    "workspace.s3.accessKeyId": {
      label: "ID khoá truy cập",
      description: "ID khoá truy cập kho đối tượng. Nếu bỏ trống, dùng thông tin xác thực do công cụ AWS tìm thấy.",
    },
    "workspace.s3.bucket": {
      label: "Vùng lưu trữ",
      description: "Vùng lưu trữ hiện có để lưu nội dung tệp.",
    },
    "workspace.s3.endpoint": {
      label: "Địa chỉ kho đối tượng",
      description: "Địa chỉ kho tương thích S3, ví dụ http://seaweedfs:8333. Để trống nếu dùng Amazon S3.",
    },
    "workspace.s3.pathStyle": {
      label: "Vùng lưu trữ trong đường dẫn",
      description: "Đặt tên vùng lưu trữ trong đường dẫn URL. Mặc định bật khi có địa chỉ kho lưu trữ.",
    },
    "workspace.s3.prefix": {
      label: "Tiền tố khoá",
      description: "Thêm vào đầu mỗi khoá do không gian làm việc ghi để có thể dùng chung vùng lưu trữ.",
    },
    "workspace.s3.region": {
      label: "Khu vực kho đối tượng",
      description: "Khu vực chứa vùng lưu trữ.",
    },
    "workspace.s3.secretAccessKey": {
      label: "Khoá truy cập bí mật",
      description: "Phần bí mật của cặp khoá truy cập này.",
    },
    "workspace.secretKey": {
      label: "Khoá bí mật",
      description: "Khoá 32 byte mã hoá Base64 để bảo vệ bí mật. Nếu không đặt, máy chủ lưu một khoá trong thư mục dữ liệu.",
    },
    "workspace.service.lanHttps": {
      label: "HTTPS trong mạng cục bộ",
      description: "Khởi động dịch vụ hệ thống đã cài với trình lắng nghe HTTPS trên địa chỉ IPv4 riêng đã đăng ký.",
    },
    "workspace.servicesOff": {
      label: "Dịch vụ đã tắt",
      description: "Nhập dịch vụ cần tắt theo ID mô-đun, ví dụ chat. Các chức năng bị chặn, ứng dụng biến mất khỏi trình khởi chạy và tác vụ dừng lại. Tổng quan quản trị liệt kê các dịch vụ thiết yếu không thể tắt.",
    },
    "workspace.startPage": {
      label: "Trang bắt đầu",
      description: "ID ứng dụng mở sau khi đăng nhập (drive, chat, mail, calendar, tasks, meet, sites) hoặc company cho trang chủ công ty. Mặc định mở trang chủ công ty nếu đã chỉ định, xuất bản và bật sites.home.landing, nếu không thì mở Drive.",
    },
    "workspace.startPage.personal": {
      label: "Cho phép thành viên chọn trang bắt đầu riêng",
      description: "Cho phép chọn trang bắt đầu trong Cài đặt › Chung. Khi tắt, mọi người dùng trang của tổ chức hoặc nhóm.",
    },
    "workspace.storage": {
      label: "Bộ nhớ",
      description: "Lưu nội dung tệp trong thư mục dữ liệu cục bộ hoặc kho đối tượng tương thích S3 dùng chung giữa nhiều máy.",
      options: { "local": "Bộ nhớ cục bộ", "s3": "Kho đối tượng S3" },
    },
    "workspace.testing": {
      label: "Kiểm thử",
      description: "Thêm chức năng cần cho kiểm thử đầu cuối. Không bao giờ bật trong trường hợp khác.",
    },
    "workspace.trustedOrigins": {
      label: "Địa chỉ không gian làm việc đáng tin cậy",
      description: "Các nguồn HTTP hoặc HTTPS bổ sung phải khớp chính xác để truy cập không gian làm việc. Liên kết và lệnh gọi lại dùng địa chỉ chính.",
    },
    "workspace.trustedProxies": {
      label: "Proxy đáng tin cậy",
      description: "Địa chỉ IP hoặc dải CIDR của proxy ngược có tiêu đề X-Forwarded-Proto được tin cậy khi kiểm tra mã hoá (ví dụ 127.0.0.1, 10.0.0.0/8). Để trống thì không tin cậy tiêu đề chuyển tiếp nào.",
    },
    "workspace.url": {
      label: "Địa chỉ",
      description: "Địa chỉ để mở không gian làm việc.",
    },
    "workspace.webRoot": {
      label: "Trang web",
      description: "Trang đã biên dịch mà máy chủ gửi cho trình duyệt. Nếu không đặt, máy chủ chỉ cung cấp API.",
    },
    "workspace.webhooks.privateAddresses": {
      label: "Chuyển đến mạng riêng",
      description: "Cho phép gửi đăng ký ngoài và lệnh gọi lại tới mạng riêng của công ty (10.0.0.0/8, 172.16.0.0/12, 192.168.0.0/16, fc00::/7). Khi tắt, chỉ truy cập được Internet công cộng. Luôn chặn địa chỉ vòng lặp và địa chỉ liên kết cục bộ dùng cho siêu dữ liệu đám mây.",
    },
    "workspace.worker": {
      label: "Tiến trình nền",
      description: "Chuyển sự kiện và chạy tác vụ. Dùng embedded để chạy cùng API, off để chỉ chạy API hoặc only để chỉ chạy tiến trình nền. Các tiến trình dùng chung hàng đợi.",
      options: { "embedded": "Cùng tiến trình với API", "off": "Chỉ API", "only": "Chỉ tiến trình nền" },
    },
    "workspace.workerInterval": {
      label: "Chu kỳ kiểm tra của tiến trình nền",
      description: "Khoảng thời gian tính bằng mili giây giữa các lần tìm tác vụ khi không nhận được thông báo.",
    },
  },
  "ar-SA": {
    "workspace.phoneBinary": {
      label: "الملف التنفيذي لخدمة الهاتف",
      description: "مسار اختياري للملف التنفيذي لخدمة OWS Phone الأصلية.",
    },
    "workspace.phoneSipBind": {
      label: "عنوان الاستماع لاتصالات SIP",
      description: "العنوان والمنفذ المحليان لبروتوكول UDP لاتصالات SIP الموثوق بها.",
    },
    "workspace.phoneTlsBind": {
      label: "عنوان الاستماع لاتصالات SIP الآمنة",
      description: "عنوان ومنفذ محليان اختياريان لاتصالات SIP الواردة عبر TLS.",
    },
    "workspace.phoneTlsCert": {
      label: "شهادة SIP",
      description: "مسار سلسلة الشهادات بتنسيق PEM للاستماع إلى اتصالات SIP الآمنة.",
    },
    "workspace.phoneTlsKey": {
      label: "ملف المفتاح الخاص لاتصالات SIP",
      description: "المسار المحلي للمفتاح الخاص بتنسيق PEM للاستماع إلى اتصالات SIP الآمنة.",
    },
    "workspace.phoneTlsCa": {
      label: "جهات إصدار شهادات SIP الموثوق بها",
      description: "مسار اختياري لحزمة الشهادات الموثوق بها بتنسيق PEM لاستخدامها بدلًا من الشهادات الجذرية التلقائية.",
    },
    "workspace.phonePublicIp": {
      label: "عنوان IP العام لخدمة الهاتف",
      description: "عنوان IP المُعلَن لأنظمة الهاتف في الطرف الآخر.",
    },
    "workspace.phoneHosts": {
      label: "وجهات SIP",
      description: "أسماء مضيفي SIP المسموح بها مع منافذ اختيارية، مفصولة بفواصل إنجليزية (,).",
    },
    "workspace.phoneSources": {
      label: "شبكات SIP الواردة",
      description: "شبكات الإشارات الموثوق بها بصيغة CIDR، مفصولة بفواصل إنجليزية (,).",
    },
    "workspace.phoneMedia": {
      label: "شبكات وسائط المكالمات الهاتفية",
      description: "شبكات RTP المسموح بها بصيغة CIDR، مفصولة بفواصل إنجليزية (,).",
    },
    "workspace.phonePorts": {
      label: "منافذ UDP لخدمة الهاتف",
      description: "نطاق اختياري لمنافذ UDP للوسائط. افصل بين رقمي المنفذ الأول والأخير بشرطة.",
    },
    "workspace.androidApps": {
      label: "تطبيقات Android",
      description: "تطبيقات Android التي تفتح روابط مساحة العمل. أدخل اسم الحزمة وبصمة SHA-256 لشهادة التوقيع مثل com.example.workspace@AB:CD:….",
    },
    "workspace.appleApps": {
      label: "تطبيقات iOS",
      description: "تطبيقات iOS التي تفتح روابط مساحة العمل. أدخل معرّف الفريق ومعرّف الحزمة مثل ABCDE12345.com.example.workspace.",
    },
    "workspace.auth": {
      label: "طريقة تسجيل الدخول",
      description: "استخدم local لمساحة شخصية أو oidc لموفّر هوية الشركة أو accounts للحسابات التي تديرها مساحة العمل.",
      options: { "local": "مساحة عمل شخصية", "oidc": "تسجيل دخول الشركة (OIDC)", "accounts": "حسابات مساحة العمل" },
    },
    "workspace.brand.color": {
      label: "لون العلامة التجارية",
      description: "لون المؤسسة الأساسي بصيغة #rrggbb. تُحسب منه درجات أفتح وأغمق. إذا تعذّرت القراءة عند استخدامه للنص أو الخلفية يُرفض اللون ويُعرض التباين المقاس (4.5:1، WCAG 2.2). اتركه فارغًا للاحتفاظ باللون الأصلي.",
    },
    "workspace.brand.font": {
      label: "الخط",
      description: "يبقي default خط الواجهة، ويستخدم system خط الجهاز، ويختار serif خطًا مذيّلًا من الجهاز. لا تُجلب الخطوط من مواقع أخرى.",
      options: { "default": "الإعداد التلقائي للواجهة", "system": "خط الجهاز", "serif": "خط مُذيّل" },
    },
    "workspace.brand.imageHeight": {
      label: "أقصى ارتفاع لصورة العلامة التجارية",
      description: "أقصى ارتفاع للشعار أو الرمز بالبكسل. القيمة التلقائية 132 كما في عرض الشعارات المخصّصة في Google Workspace.",
    },
    "workspace.brand.imageKilobytes": {
      label: "أقصى حجم لصورة العلامة التجارية",
      description: "أقصى حجم للشعار أو الرمز بالكيلوبايت. القيمة التلقائية 10 وفق حد شعار المؤسسة في Microsoft 365. لا تنشر Google Workspace حدًا لذلك.",
    },
    "workspace.brand.imageWidth": {
      label: "أقصى عرض لصورة العلامة التجارية",
      description: "أقصى عرض للشعار أو الرمز بالبكسل. القيمة التلقائية 320 كما في عرض الشعارات المخصّصة في Google Workspace.",
    },
    "workspace.brand.sharedLogo": {
      label: "شعار المظهر الفاتح",
      description: "الشعار التلقائي لعلامات تبويب المتصفح وصفحات الدخول والترويسات والرموز الصغيرة. الشعارات المشتركة للمؤسسة التلقائية متاحة للعامة.",
    },
    "workspace.brand.sharedLogoDark": {
      label: "شعار المظهر الداكن",
      description: "شعار مشترك للوضع الداكن. إذا وُجد شعار واحد استُخدم في المظهرين. الشعارات المشتركة للمؤسسة التلقائية متاحة للعامة.",
    },
    "workspace.brand.logoDark": {
      label: "شعار رأس الصفحة في المظهر الداكن",
      description: "شعار الترويسة للمظهر الداكن. يُستخدم الشعار العادي تلقائيًا.",
    },
    "workspace.brand.markDark": {
      label: "الشعار المصغّر في المظهر الداكن",
      description: "رمز مصغّر للمظهر الداكن. يُستخدم الرمز العادي تلقائيًا.",
    },
    "workspace.brand.favicon": {
      label: "أيقونة علامة تبويب المتصفح",
      description: "أيقونة علامات تبويب المتصفح. ينطبق إعداد المؤسسة التلقائية أيضًا على صفحة الدخول العامة.",
    },
    "workspace.brand.signInLogo": {
      label: "شعار تسجيل الدخول",
      description: "شعار صفحات الدخول. ينطبق إعداد المؤسسة التلقائية أيضًا على صفحة الدخول العامة.",
    },
    "workspace.brand.signInLogoDark": {
      label: "شعار تسجيل الدخول في المظهر الداكن",
      description: "شعار صفحات الدخول في الوضع الداكن. ينطبق إعداد المؤسسة التلقائية أيضًا على صفحة الدخول العامة.",
    },
    "workspace.brand.productName": {
      label: "اسم المنتج",
      description: "اسم المنتج في عناوين الصفحات وصفحات الدخول. ينطبق إعداد المؤسسة التلقائية أيضًا على صفحة الدخول العامة.",
    },
    "workspace.brand.logo": {
      label: "شعار رأس الصفحة",
      description: "شعار المؤسسة بجانب الحساب في كل ترويسة. يكتب admin.brand.image.set مرجعًا إلى صورة نقطية محفوظة في مساحة العمل ضمن الحدود أدناه. تتحول ملفات SVG الثابتة إلى PNG. لا يمكن ضبطه بمتغير بيئة.",
    },
    "workspace.brand.mark": {
      label: "الشعار المصغّر",
      description: "رمز صغير شبه مربّع يحلّ محل الشعار عند ضيق المساحة كما في ترويسة الهاتف. يخضع لطريقة تخزين الشعار وحدوده نفسها.",
    },
    "workspace.brand.name": {
      label: "اسم العلامة التجارية",
      description: "اسم المؤسسة بجوار الشعار أو مكانه عند غيابه. الحد الأقصى 200 حرف. عند تركه فارغًا تظهر أسماء مساحة العمل وحدها.",
    },
    "workspace.brand.navigation": {
      label: "روابط التنقل",
      description: "روابط مشغّل التطبيقات بالترتيب، مع تسمية وخط عمودي وعنوان (Intranet|https://intranet.example). يمكن إضافة حتى 12 صفحة من مساحة العمل (#/…) أو عنوان https.",
    },
    "workspace.brand.shape": {
      label: "شكل الزوايا",
      description: "يبقي default زوايا الواجهة كما هي، ويدوّرها soft قليلًا، ويجعلها square قائمة. تظل صور الأشخاص دائرية.",
      options: { "default": "الإعداد التلقائي للواجهة", "soft": "مستديرة قليلًا", "square": "قائمة" },
    },
    "workspace.desktopPackages": {
      label: "تطبيق الكمبيوتر",
      description: "المجلد الذي يضم desktop.json وتوقيعه وحِزم تثبيت تطبيق الكمبيوتر، عندما توزّعها مساحة العمل بنفسها. بدونه، يتم الحصول على التطبيق الموافق لهذا الإصدار من موقع نشر المشروع.",
    },
    "workspace.interface.pack": {
      label: "حزمة الواجهة",
      description: "تخطيط المؤسسة ومظهرها للجميع (مثل google أو slack). لا يمكن للمجموعات أو الأفراد تجاوز الإعداد ليستخدم المتعاونون التخطيط نفسه.",
    },
    "workspace.interface.theme": {
      label: "مظهر الواجهة",
      description: "تفضيل الألوان الشخصي. يتبع system الجهاز، ويُبقي light المظهر فاتحًا وdark المظهر داكنًا.",
      options: { "system": "حسب النظام", "light": "فاتح", "dark": "داكن" },
    },
    "workspace.interface.palette": {
      label: "لوحة الألوان",
      description: "لوحة حزمة الواجهة النشطة (مثل blue, slate, emerald, plum). يمكن للمشرفين تعيين القيمة التلقائية وقفلها للأعضاء.",
    },
    "workspace.interface.layout": {
      label: "تخطيط الواجهة الشخصي",
      description: "تفضيلات التخطيط الشخصية بصيغة JSON حسب معرّف الحزمة، مثل التطبيقات المثبّتة أو التي أُلغي تثبيتها من شريط التنقل.",
    },
    "workspace.bus": {
      label: "ناقل الرسائل",
      description: "يستخدم الجهاز الواحد الذاكرة تلقائيًا. للعنقود، استخدم عنوانًا مشتركًا لخدمة Redis أو Valkey المتوافقة يبدأ بـ redis:// أو rediss://. افصل العُقد بفواصل. قد يتضمن العنوان كلمة مرور.",
    },
    "workspace.chatBatchReads": {
      label: "تجميع علامات القراءة في المحادثات",
      description: "ميزة تجريبية تجمع علامات قراءة مستقلة في معاملة PostgreSQL واحدة.",
    },
    "workspace.chatWriters": {
      label: "عمليات كتابة المحادثات",
      description: "عدد عمليات API التي توزّع كتابة المحادثات بالتجزئة المتسقة. تلقائيًا تُستخدم عملية واحدة عند وجود عقدة مفضّلة، وإلا فيُستخدم التناوب المعتاد.",
    },
    "workspace.chatWriterNode": {
      label: "العقدة المفضّلة لكتابة المحادثات",
      description: "معرّف عقدة العنقود المفضّلة لكتابة المحادثات. عند تعذّر استخدامها تنتقل البوابة إلى عمليات API أخرى جاهزة.",
    },
    "workspace.liveDedicated": {
      label: "عمليات مخصّصة للتحديث الفوري",
      description: "تتطلب اتصالات WebSocket عمليات فورية مخصّصة دون الرجوع إلى عمليات API.",
    },
    "workspace.liveDirect": {
      label: "التسليم الفوري المباشر",
      description: "يوجّه الأحداث الخاصة والرسائل بين شخصين إلى قنوات المستلمين. لا تُفعّله إلا بعد ترقية كل عمليات العنقود.",
    },
    "workspace.liveRouter": {
      label: "فهرس الاشتراكات الفورية",
      description: "مسار ملف ows_live.wasm موثوق. اتركه فارغًا لفحص الاشتراكات في عملية API.",
    },
    "workspace.configFile": {
      label: "ملف النشر",
      description: "ملف JSON للإعدادات حسب المفتاح. يُقرأ أولًا ثم تتجاوز متغيرات البيئة قيمه.",
    },
    "workspace.coversUrl": {
      label: "عنوان خدمة الأغلفة",
      description: "خدمة اختيارية ترسم أغلفة الملفات من المحتوى المحفوظ وتنشئ ملفات صور للبرامج.",
    },
    "workspace.coversDebounceSeconds": {
      label: "مهلة تحديث الغلاف بالثواني",
      description: "عدد ثواني التوقف عن التعديلات المتتابعة قبل إعادة رسم الغلاف الموجود في الخلفية (من 0 إلى 300).",
    },
    "workspace.data": {
      label: "دليل البيانات",
      description: "مكان حفظ الملفات المرفوعة والمحوّلة على الخادم، وقواعد البيانات عند استخدام SQLite.",
    },
    "workspace.dataSync.sqliteDirs": {
      label: "أدلة مزامنة بيانات SQLite",
      description: "قائمة اختيارية بالأدلة المسموح بفتحها لاتصالات مزامنة SQLite الخاصة بالمؤسسة والأقسام. يُحظر دليل بيانات مساحة العمل دائمًا.",
    },
    "workspace.database": {
      label: "قاعدة البيانات",
      description: "قاعدة البيانات التي تحفظ بيانات مساحة العمل.",
      options: { "sqlite": "SQLite", "postgres": "PostgreSQL" },
    },
    "workspace.ocrPort": {
      label: "منفذ OCR المحلي",
      description: "تستمع خدمة OCR الاختيارية على هذا المنفذ في عنوان الاسترجاع المحلي للجهاز.",
    },
    "workspace.ocrRegion": {
      label: "منطقة خدمة OCR المحلية",
      description: "المنطقة التي تعالج فيها الخدمة المحلية الصور المرفوعة والصفحات الممسوحة ضوئيًا.",
    },
    "workspace.searchEngine": {
      label: "البحث بالكلمات الرئيسية",
      description: "استخدم فهرس Tantivy المضمّن أو ابحث في قاعدة البيانات مباشرةً أو أرسل الاستعلامات إلى عُقد بحث مخصّصة.",
      options: { "tantivy": "فهرس Tantivy المضمّن", "database": "قاعدة بيانات مساحة العمل", "replicas": "عُقد بحث مخصّصة" },
    },
    "workspace.databaseFailoverWait": {
      label: "مهلة انتظار تجاوز الفشل",
      description: "عدد ثواني انتظار خادم PostgreSQL الأساسي أثناء تجاوز الفشل قبل رفض الطلب مع إمكانية إعادة المحاولة.",
    },
    "workspace.databasePool": {
      label: "اتصالات PostgreSQL",
      description: "أقصى عدد من اتصالات PostgreSQL التي تحتفظ بها كل عملية.",
    },
    "workspace.databaseReplicaUrl": {
      label: "عنوان نسخة PostgreSQL المتماثلة",
      description: "عنوان نسخة القراءة من PostgreSQL للتقارير والقراءات التي تسمح بتأخير بسيط. يتضمن العنوان كلمة مرور.",
    },
    "workspace.databaseUrl": {
      label: "عنوان PostgreSQL",
      description: "عنوان قاعدة بيانات PostgreSQL. يتضمن العنوان كلمة مرور.",
    },
    "workspace.feedbackIssueToken": {
      label: "رمز تذاكر الملاحظات",
      description: "رمز Bearer اختياري يُرسل إلى WORKSPACE_FEEDBACK_ISSUE_URL عند نسخ ملاحظات المنتج. لا يُسجّل ولا يُعاد إلى العملاء أبدًا.",
    },
    "workspace.feedbackIssueUrl": {
      label: "خطاف ويب لتذاكر الملاحظات",
      description: "خطاف ويب اختياري عبر HTTP أو HTTPS لتلقّي ملخّصات ملاحظات المنتج بعد إزالة البيانات الحساسة. تُحفظ كل المشاركات محليًا حتى عند عدم ضبطه.",
    },
    "workspace.drainSeconds": {
      label: "مهلة الإيقاف",
      description: "عدد الثواني المتاحة لإكمال الطلبات والمهام الجارية عند إيقاف العملية قبل إعادة المهام المتبقية إلى عمليات أخرى.",
    },
    "workspace.embedOrigins": {
      label: "مصادر بوابة التضمين",
      description: "مصادر HTTPS المطابقة تمامًا والمسموح لها بتضمين أداة اختيار الملفات والمحرّر للمؤسسة. يمكن لخادم التطوير المحلي استخدام مصدر HTTP على عنوان الاسترجاع.",
    },
    "workspace.events.storageDays": {
      label: "مدة الاحتفاظ بنشاط العمل",
      description: "يحدّد فترة سجل لوحة العمل وعمر الأحداث المرسلة. يؤدي تقصيرها إلى حذف الأحداث القديمة نهائيًا عند التنظيف التالي ولا يعيدها تمديدها. للتدقيق وإعادة تشغيل الاشتراكات قواعد مستقلة.",
      options: { "30": "٣٠ يومًا", "90": "٩٠ يومًا", "180": "١٨٠ يومًا", "365": "٣٦٥ يومًا" },
    },
    "workspace.events.retentionDays": {
      label: "عدد أيام إعادة قراءة الأحداث",
      description: "عدد الأيام التي يمكن فيها لتطبيق أو مشرف إعادة قراءة أحداث المؤسسة من موضع المؤشر لاسترجاع ما فات الاشتراك.",
    },
    "workspace.gateway.tlsCertificate": {
      label: "شهادة البوابة",
      description: "ملف PEM لشهادة TLS الخاصة بالبوابة. عند غياب الشهادة والمفتاح يُستخدم HTTP غير المشفّر خلف خدمة توفّر TLS.",
    },
    "workspace.gateway.tlsKey": {
      label: "مفتاح البوابة",
      description: "ملف PEM للمفتاح الخاص بالبوابة.",
    },
    "workspace.journal": {
      label: "سجل الإلغاءات",
      description: "يُنسخ كل إلغاء وسجل تدقيقه فورًا خارج الجهاز إلى دليل على وحدة تخزين أخرى أو syslog://host:514 أو s3://bucket/prefix. تُعاد عند الاستعادة عمليات الإلغاء الأحدث من النسخة الاحتياطية. مطلوب للنشر المؤسسي.",
    },
    "workspace.log": {
      label: "تنسيق السجل",
      description: "يكتب text سطورًا سهلة القراءة، ويكتب json لجامع السجلات كائنًا في كل سطر يتضمّن الوقت والمستوى والرسالة والجهاز والأدوار ومعرّف الطلب.",
      options: { "json": "JSON", "text": "نص" },
    },
    "workspace.logLevel": {
      label: "مستوى التسجيل",
      description: "أدنى مستوى يحتفظ به السجل (error, warn, info, debug).",
      options: { "error": "خطأ", "warn": "تحذير", "info": "معلومات", "debug": "تصحيح الأخطاء" },
    },
    "workspace.mailBackupDir": {
      label: "دليل أرشيف البريد",
      description: "دليل اختياري لأرشيف البريد أو نسخته الاحتياطية يُضمّن في النسخ الاحتياطية عبر الإنترنت ويُستعاد مع بيانات مساحة العمل.",
    },
    "workspace.mcpAdministration": {
      label: "الإدارة عبر MCP",
      description: "يتيح للتطبيقات المخوّلة تغيير إعدادات المؤسسة وأعضائها وأذونات التطبيقات عبر MCP. عند الإيقاف لا تتوفر لعملاء MCP أي وظائف إدارية.",
    },
    "workspace.metrics": {
      label: "مقاييس Prometheus",
      description: "عنوان host:port لمستمع مستقل يردّ على Prometheus في /metrics مثل 127.0.0.1:9464. لا يمكن الوصول إليه عبر نقطة الدخول. متوقف تلقائيًا.",
    },
    "workspace.modelProxies": {
      label: "ملفات إعداد وكلاء النماذج",
      description: "خريطة JSON تربط أسماء وكلاء النماذج المعتمدة بعناوين HTTP أو HTTPS أو SOCKS5. تظل بيانات الاعتماد على الخادم.",
    },
    "workspace.metricsToken": {
      label: "رمز المقاييس",
      description: "رمز Bearer الذي يرسله Prometheus لقراءة المقاييس. بدونه يمكن لكل من يصل إلى المستمع قراءتها.",
    },
    "workspace.modules": {
      label: "الوحدات",
      description: "الوحدات التي يحمّلها الخادم. دون قيمة يحمّل الكل، ومع none لا يحمّل أي وحدة.",
    },
    "workspace.nativeMail.clamavAddr": {
      label: "عنوان ClamAV",
      description: "عنوان TCP أو مقبس اختياري لخدمة ClamAV المساعدة التي تستخدمها `open-workspace-mail`.",
    },
    "workspace.nativeMail.endpoint": {
      label: "نقطة اتصال البريد الأصلي",
      description: "عنوان اتصال مساحة العمل بخدمة `open-workspace-mail` ‏(`unix:///...`, `http://...`, `https://...`).",
    },
    "workspace.nativeMail.engine": {
      label: "محرّك البريد",
      description: "محرّك البريد المستضاف ذاتيًا `native` ‏(`open-workspace-mail`).",
      options: { "native": "المحرّك الأصلي" },
    },
    "workspace.nativeMail.gatewayUrl": {
      label: "عنوان URL لمعاودة الاتصال ببوابة البريد الأصلي",
      description: "عنوان URL الأساسي المستخدم في اتصالات `open-workspace-mail` الراجعة إلى `/internal/mail-gateway/v1/*`.",
    },
    "workspace.nativeMail.imapBind": {
      label: "عنوان استماع IMAP للبريد",
      description: "العنوان الذي يستمع عليه `open-workspace-mail` لاتصالات IMAP.",
    },
    "workspace.nativeMail.internalSecret": {
      label: "السر الداخلي للبريد الأصلي",
      description: "سر Bearer مشترك بين خادم API و`open-workspace-mail`.",
    },
    "workspace.nativeMail.proxyProtocol": {
      label: "بروتوكول PROXY للبريد",
      description: "يحدّد ما إذا كانت `open-workspace-mail` تتوقع ترويسات بروتوكول HAProxy PROXY على المستمعات الخارجية.",
    },
    "workspace.nativeMail.rspamdFailMode": {
      label: "الإجراء عند تعطل Rspamd",
      description: "كيفية التعامل مع البريد عند تعذّر الوصول إلى خدمة Rspamd المساعدة الاختيارية.",
      options: { "open": "السماح", "closed": "الرفض" },
    },
    "workspace.nativeMail.rspamdUrl": {
      label: "عنوان Rspamd",
      description: "عنوان URL اختياري لخدمة Rspamd المساعدة التي تستخدمها `open-workspace-mail`.",
    },
    "workspace.nativeMail.smtpBind": {
      label: "عنوان استماع SMTP الوارد",
      description: "العنوان الذي تستقبل عليه `open-workspace-mail` البريد الوارد عبر SMTP.",
    },
    "workspace.nativeMail.submissionBind": {
      label: "عنوان الاستماع لإرسال البريد",
      description: "العنوان الذي يستمع عليه `open-workspace-mail` لطلبات إرسال SMTP الموثقة.",
    },
    "workspace.nativeMail.testPeerAddr": {
      label: "عنوان نظير اختبار البريد",
      description: "يستبدل عنوان النظير في وضع الاختبار لمحاكاة التسليم عن بُعد. يُسمح بعنوان الاسترجاع المحلي فقط.",
    },
    "workspace.nativeMail.tlsCert": {
      label: "شهادة TLS للبريد",
      description: "مسار شهادة TLS بتنسيق PEM التي تستخدمها مستمعات `open-workspace-mail`.",
    },
    "workspace.nativeMail.tlsKey": {
      label: "مفتاح TLS الخاص للبريد",
      description: "مسار مفتاح TLS الخاص بتنسيق PEM الذي تستخدمه مستمعات `open-workspace-mail`.",
    },
    "workspace.oidc.clientId": {
      label: "معرّف العميل",
      description: "معرّف مساحة العمل لدى الموفّر.",
    },
    "workspace.oidc.clientSecret": {
      label: "سر العميل",
      description: "سر مساحة العمل لدى الموفّر.",
    },
    "workspace.oidc.domains": {
      label: "النطاقات المسموح بها",
      description: "لا يُسمح بالدخول إلا لمن لديه عنوان بريد موثّق ضمن أحد هذه النطاقات.",
    },
    "workspace.oidc.issuer": {
      label: "موفّر OpenID Connect",
      description: "موفّر الهوية المستخدم لتسجيل الدخول.",
    },
    "workspace.oidc.name": {
      label: "اسم الموفّر",
      description: "اسم الموفّر الظاهر على زر تسجيل الدخول.",
    },
    "workspace.renderPage": {
      label: "صفحة التصيير",
      description: "الصفحة المبنية لتوليد أغلفة الملفات.",
    },
    "workspace.requestLifeDays": {
      label: "مدة صلاحية الطلب",
      description: "عدد أيام انتظار البتّ في طلب تفويض أو تأكيد أو وصول أو استثناء قبل إحالته إلى أصحاب القرار التاليين أو انتهاء صلاحيته. مستقل عن المدة المطلوبة (AGP-032).",
    },
    "workspace.roles": {
      label: "الأدوار",
      description: "اجمع بين أدوار api, collab, worker أو شغّل دورًا واحدًا من gateway, live, search, exchange. تتولى عقدة exchange المخصّصة استيراد ملفات Office وتصديرها. تُستخدم أدوار الانضمام إلى العنقود أو الأدوار الثلاثة الأولى تلقائيًا. اضبطها باستخدام ows start --roles.",
    },
    "workspace.s3.accessKeyId": {
      label: "معرّف مفتاح الوصول",
      description: "معرّف مفتاح الوصول إلى المخزن. إن تُرك فارغًا تُستخدم بيانات الاعتماد التي تجدها أدوات AWS.",
    },
    "workspace.s3.bucket": {
      label: "الحاوية",
      description: "حاوية موجودة لحفظ محتوى الملفات.",
    },
    "workspace.s3.endpoint": {
      label: "عنوان مخزن الكائنات",
      description: "عنوان المخزن المتوافق مع S3 مثل http://seaweedfs:8333. اتركه فارغًا عند استخدام Amazon S3.",
    },
    "workspace.s3.pathStyle": {
      label: "الحاوية في المسار",
      description: "يضع اسم الحاوية في مسار URL. يُفعّل تلقائيًا عند تحديد عنوان المخزن.",
    },
    "workspace.s3.prefix": {
      label: "بادئة المفتاح",
      description: "تُضاف قبل كل مفتاح تكتبه مساحة العمل لتمكين مشاركة الحاوية.",
    },
    "workspace.s3.region": {
      label: "منطقة مخزن الكائنات",
      description: "المنطقة التي تقع فيها الحاوية.",
    },
    "workspace.s3.secretAccessKey": {
      label: "مفتاح الوصول السري",
      description: "الجزء السري من زوج مفاتيح الوصول هذا.",
    },
    "workspace.secretKey": {
      label: "المفتاح السري",
      description: "مفتاح بطول 32 بايت بترميز Base64 لتشفير الأسرار. إن لم تحدّده يحتفظ الخادم بمفتاح في دليل البيانات.",
    },
    "workspace.service.lanHttps": {
      label: "HTTPS على الشبكة المحلية",
      description: "تشغيل خدمة النظام المثبّتة مع مستمع HTTPS على عنوان IPv4 الخاص المسجّل.",
    },
    "workspace.servicesOff": {
      label: "الخدمات المتوقفة",
      description: "حدّد الخدمات المتوقفة بمعرّف الوحدة مثل chat. تُحظر وظائفها وتُزال تطبيقاتها من المشغّل وتتوقف مهامها. تعرض النظرة العامة للمشرف الخدمات الأساسية التي تعتمد عليها بقية الخدمات ولا يمكن إيقافها.",
    },
    "workspace.startPage": {
      label: "صفحة البدء",
      description: "معرّف التطبيق بعد الدخول (drive, chat, mail, calendar, tasks, meet, sites) أو company لصفحة الشركة الرئيسية. تُفتح الصفحة تلقائيًا إذا حُدّدت ونُشرت وفُعّل sites.home.landing، وإلا يُفتح Drive.",
    },
    "workspace.startPage.personal": {
      label: "السماح للأعضاء باختيار صفحة البدء",
      description: "يسمح باختيار صفحة البدء في الإعدادات › عام. عند الإيقاف يتبع الجميع صفحة المؤسسة أو المجموعة.",
    },
    "workspace.storage": {
      label: "مساحة التخزين",
      description: "تُحفظ الملفات في دليل البيانات المحلي أو في مخزن كائنات متوافق مع S3 تشترك فيه عدة أجهزة.",
      options: { "local": "تخزين محلي", "s3": "تخزين كائنات S3" },
    },
    "workspace.testing": {
      label: "الاختبار",
      description: "يضيف ما يلزم لاختبارات النظام من البداية إلى النهاية. لا تفعّله مطلقًا في أي حالة أخرى.",
    },
    "workspace.trustedOrigins": {
      label: "عناوين مساحة العمل الموثوقة",
      description: "مصادر HTTP أو HTTPS إضافية مطابقة تمامًا لاستخدام مساحة العمل. تستخدم الروابط وعمليات معاودة الاتصال العنوان الرئيسي.",
    },
    "workspace.trustedProxies": {
      label: "الوكلاء الموثوق بهم",
      description: "عناوين IP أو نطاقات CIDR للوكلاء العكسيين الموثوق بترويسة X-Forwarded-Proto الخاصة بهم عند فحص التشفير (مثل 127.0.0.1, 10.0.0.0/8). إن تُرك الحقل فارغًا فلا يُوثق بأي ترويسة محوّلة.",
    },
    "workspace.url": {
      label: "العنوان",
      description: "عنوان فتح مساحة العمل.",
    },
    "workspace.webRoot": {
      label: "صفحة الويب",
      description: "الصفحة المبنية التي يقدّمها الخادم للمتصفحات. بدونها يتيح الخادم واجهة API فقط.",
    },
    "workspace.webhooks.privateAddresses": {
      label: "التسليم إلى الشبكات الخاصة",
      description: "يسمح بتسليم الاشتراكات الخارجية وعمليات معاودة الاتصال إلى شبكات الشركة الخاصة (10.0.0.0/8, 172.16.0.0/12, 192.168.0.0/16, fc00::/7). عند الإيقاف يقتصر الوصول على الإنترنت العام. تُحظر دائمًا عناوين الاسترجاع والربط المحلي التي تستخدمها خدمات بيانات السحابة الوصفية.",
    },
    "workspace.worker": {
      label: "عملية معالجة الخلفية",
      description: "يتولى تسليم الأحداث وتنفيذ المهام. اختر embedded للتشغيل مع API أو off لتشغيل API فقط أو only للمعالجة الخلفية فقط. تتشارك العمليات قوائم الانتظار.",
      options: { "embedded": "في العملية نفسها مع API", "off": "واجهة API فقط", "only": "المعالجة الخلفية فقط" },
    },
    "workspace.workerInterval": {
      label: "فاصل التحقق للعملية الخلفية",
      description: "الفاصل بالملّي ثانية بين عمليات البحث عن مهام لم يصل إشعار بها.",
    },
  },
  "fa-IR": {
    "workspace.phoneBinary": {
      label: "فایل اجرایی سرویس تلفن",
      description: "مسیر اختیاری فایل اجرایی سرویس بومی OWS Phone.",
    },
    "workspace.phoneSipBind": {
      label: "نشانی شنود SIP",
      description: "نشانی و درگاه محلی UDP برای اتصال‌های مورد اعتماد SIP.",
    },
    "workspace.phoneTlsBind": {
      label: "نشانی شنود امن SIP",
      description: "نشانی و درگاه محلی اختیاری برای اتصال‌های ورودی SIP از طریق TLS.",
    },
    "workspace.phoneTlsCert": {
      label: "گواهی SIP",
      description: "مسیر زنجیرهٔ گواهی‌ها با قالب PEM برای شنوندهٔ امن SIP.",
    },
    "workspace.phoneTlsKey": {
      label: "فایل کلید خصوصی SIP",
      description: "مسیر محلی کلید خصوصی با قالب PEM برای شنوندهٔ امن SIP.",
    },
    "workspace.phoneTlsCa": {
      label: "مراجع مورد اعتماد صدور گواهی SIP",
      description: "مسیر اختیاری مجموعهٔ گواهی‌های مورد اعتماد با قالب PEM که جایگزین گواهی‌های ریشهٔ پیش‌فرض می‌شود.",
    },
    "workspace.phonePublicIp": {
      label: "نشانی IP عمومی سرویس تلفن",
      description: "نشانی IP که به سامانه‌های تلفنی طرف مقابل اعلام می‌شود.",
    },
    "workspace.phoneHosts": {
      label: "مقصدهای SIP",
      description: "نام میزبان‌های مجاز SIP با درگاه‌های اختیاری، جداشده با ویرگول انگلیسی (,).",
    },
    "workspace.phoneSources": {
      label: "شبکه‌های ورودی SIP",
      description: "شبکه‌های سیگنال‌دهی مورد اعتماد با قالب CIDR، جداشده با ویرگول انگلیسی (,).",
    },
    "workspace.phoneMedia": {
      label: "شبکه‌های رسانه‌ای تلفن",
      description: "شبکه‌های مجاز RTP با قالب CIDR، جداشده با ویرگول انگلیسی (,).",
    },
    "workspace.phonePorts": {
      label: "درگاه‌های UDP تلفن",
      description: "بازهٔ اختیاری درگاه‌های UDP برای رسانه. شمارهٔ اولین و آخرین درگاه را با خط تیره از هم جدا کنید.",
    },
    "workspace.androidApps": {
      label: "برنامه‌های Android",
      description: "برنامه‌های Android که پیوندهای فضای کاری را باز می‌کنند. نام بسته و اثر انگشت SHA-256 گواهی امضا را وارد کنید، مانند com.example.workspace@AB:CD:….",
    },
    "workspace.appleApps": {
      label: "برنامه‌های iOS",
      description: "برنامه‌های iOS که پیوندهای فضای کاری را باز می‌کنند. شناسهٔ تیم و بسته را وارد کنید، مانند ABCDE12345.com.example.workspace.",
    },
    "workspace.auth": {
      label: "روش ورود",
      description: "برای فضای شخصی local، برای ورود با ارائه‌دهندهٔ هویت شرکت oidc و برای حساب‌های تحت مدیریت فضای کاری accounts را انتخاب کنید.",
      options: { "local": "فضای کاری شخصی", "oidc": "ورود شرکتی (OIDC)", "accounts": "حساب‌های فضای کاری" },
    },
    "workspace.brand.color": {
      label: "رنگ برند",
      description: "رنگ اصلی سازمان به قالب #rrggbb. طیف‌های روشن و تیره از آن محاسبه می‌شوند. اگر متن با این رنگ یا روی آن خوانا نباشد، رنگ رد شده و کنتراست اندازه‌گیری‌شده نمایش داده می‌شود (4.5:1، WCAG 2.2). خالی بگذارید تا رنگ اصلی حفظ شود.",
    },
    "workspace.brand.font": {
      label: "قلم",
      description: "گزینهٔ default قلم رابط را نگه می‌دارد، system از قلم دستگاه و serif از قلم سریف دستگاه استفاده می‌کند. قلمی از سایت دیگر دریافت نمی‌شود.",
      options: { "default": "پیش‌فرض رابط کاربری", "system": "قلم دستگاه", "serif": "سریف" },
    },
    "workspace.brand.imageHeight": {
      label: "حداکثر ارتفاع تصویر برند",
      description: "حداکثر ارتفاع نشان یا نماد به پیکسل. پیش‌فرض 132 است، مانند نمایش نشان سفارشی در Google Workspace.",
    },
    "workspace.brand.imageKilobytes": {
      label: "حداکثر اندازهٔ تصویر برند",
      description: "حداکثر اندازهٔ نشان یا نماد سازمان به کیلوبایت. پیش‌فرض 10 است، برابر محدودیت نشان سازمان در Microsoft 365. برای Google Workspace حدی منتشر نشده است.",
    },
    "workspace.brand.imageWidth": {
      label: "حداکثر عرض تصویر برند",
      description: "حداکثر عرض نشان یا نماد به پیکسل. پیش‌فرض 320 است، مانند نمایش نشان سفارشی در Google Workspace.",
    },
    "workspace.brand.sharedLogo": {
      label: "نشان زمینهٔ روشن",
      description: "نشان پیش‌فرض زبانه‌های مرورگر، صفحه‌های ورود، سربرگ‌ها و نمادهای کوچک. نشان‌های مشترک سازمان پیش‌فرض عمومی هستند.",
    },
    "workspace.brand.sharedLogoDark": {
      label: "نشان زمینهٔ تیره",
      description: "نشان مشترک حالت تیره. اگر فقط یک نشان باشد، هر دو پوسته از آن استفاده می‌کنند. نشان‌های مشترک سازمان پیش‌فرض عمومی هستند.",
    },
    "workspace.brand.logoDark": {
      label: "نشان سربرگ در زمینهٔ تیره",
      description: "نشان سربرگ برای پوستهٔ تیره. پیش‌فرض همان نشان عادی است.",
    },
    "workspace.brand.markDark": {
      label: "نشان کوچک در زمینهٔ تیره",
      description: "نماد کوچک برای پوستهٔ تیره. پیش‌فرض همان نماد عادی است.",
    },
    "workspace.brand.favicon": {
      label: "نماد زبانهٔ مرورگر",
      description: "نماد زبانه‌های مرورگر. تنظیم سازمان پیش‌فرض روی صفحهٔ ورود عمومی هم اعمال می‌شود.",
    },
    "workspace.brand.signInLogo": {
      label: "نشان ورود",
      description: "نشان صفحه‌های ورود. تنظیم سازمان پیش‌فرض روی صفحهٔ ورود عمومی هم اعمال می‌شود.",
    },
    "workspace.brand.signInLogoDark": {
      label: "نشان ورود در زمینهٔ تیره",
      description: "نشان صفحه‌های ورود در حالت تیره. تنظیم سازمان پیش‌فرض روی صفحهٔ ورود عمومی هم اعمال می‌شود.",
    },
    "workspace.brand.productName": {
      label: "نام محصول",
      description: "نام محصول در عنوان صفحه‌ها و صفحه‌های ورود. تنظیم سازمان پیش‌فرض روی صفحهٔ ورود عمومی هم اعمال می‌شود.",
    },
    "workspace.brand.logo": {
      label: "نشان سربرگ",
      description: "نشان سازمان کنار حساب در هر سربرگ. دستور admin.brand.image.set ارجاع به تصویر پیکسلی ذخیره‌شده در فضای کاری را با محدودیت‌های زیر ثبت می‌کند. SVG ایستا به PNG تبدیل می‌شود. تنظیم با متغیر محیطی ممکن نیست.",
    },
    "workspace.brand.mark": {
      label: "نشان کوچک",
      description: "نماد کوچک تقریباً مربعی برای جاهایی مثل سربرگ تلفن که نشان جا نمی‌شود. ذخیره‌سازی و محدودیت‌ها مانند نشان است.",
    },
    "workspace.brand.name": {
      label: "نام تجاری",
      description: "نام سازمان در کنار نشان یا به‌جای آن در صورت نبود نشان. حداکثر 200 نویسه. اگر خالی باشد فقط نام‌های فضای کاری نمایش داده می‌شوند.",
    },
    "workspace.brand.navigation": {
      label: "پیوندهای پیمایش",
      description: "پیوندهای راه‌انداز برنامه‌ها به‌ترتیب با برچسب، خط عمودی و نشانی (Intranet|https://intranet.example). حداکثر 12 صفحهٔ فضای کاری (#/…) یا نشانی https.",
    },
    "workspace.brand.shape": {
      label: "شکل گوشه‌ها",
      description: "گزینهٔ default گوشه‌های رابط را نگه می‌دارد، soft آن‌ها را کمی گرد و square آن‌ها را قائم می‌کند. عکس افراد گرد می‌ماند.",
      options: { "default": "پیش‌فرض رابط کاربری", "soft": "کمی گرد", "square": "قائمه" },
    },
    "workspace.desktopPackages": {
      label: "برنامهٔ دسکتاپ",
      description: "پوشهٔ حاوی desktop.json، امضای آن و بسته‌های نصب برنامهٔ دسکتاپ، وقتی فضای کاری خودش آن‌ها را توزیع می‌کند. بدون آن، برنامهٔ متناظر با این نسخه از محل انتشار پروژه دریافت می‌شود.",
    },
    "workspace.interface.pack": {
      label: "بستهٔ رابط کاربری",
      description: "چیدمان و ظاهر مشترک سازمان (مانند google یا slack). برای یکسان بودن چیدمان همکاران، گروه‌ها یا افراد نمی‌توانند آن را تغییر دهند.",
    },
    "workspace.interface.theme": {
      label: "پوستهٔ ظاهری",
      description: "ترجیح رنگ فردی. با system تنظیم دستگاه اعمال می‌شود، با light همیشه روشن و با dark همیشه تیره است.",
      options: { "system": "مطابق سیستم", "light": "روشن", "dark": "تیره" },
    },
    "workspace.interface.palette": {
      label: "پالت رنگ",
      description: "پالت بستهٔ رابط فعال (مانند blue, slate, emerald, plum). مدیران می‌توانند مقدار پیش‌فرض را تعیین و برای اعضا قفل کنند.",
    },
    "workspace.interface.layout": {
      label: "چیدمان شخصی رابط",
      description: "ترجیحات چیدمان شخصی در JSON با کلید شناسهٔ بسته، مانند برنامه‌های سنجاق‌شده یا جداشده از نوار پیمایش.",
    },
    "workspace.bus": {
      label: "گذرگاه پیام",
      description: "یک دستگاه به‌طور پیش‌فرض از حافظه استفاده می‌کند. برای خوشه نشانی مشترک Redis یا سرویس سازگار Valkey با پیشوند redis:// یا rediss:// را وارد کنید. گره‌ها را با ویرگول جدا کنید. نشانی ممکن است شامل گذرواژه باشد.",
    },
    "workspace.chatBatchReads": {
      label: "گروه‌بندی نشان‌های خواندن در گپ",
      description: "ویژگی آزمایشی برای گروه‌بندی نشان‌های مستقل خواندن در یک تراکنش PostgreSQL.",
    },
    "workspace.chatWriters": {
      label: "فرایندهای نوشتن گپ",
      description: "تعداد فرایندهای API که با هش سازگار نوشتن گفتگوها را تقسیم می‌کنند. با گره ترجیحی، پیش‌فرض یک فرایند است و در غیر این صورت از گردش معمول استفاده می‌شود.",
    },
    "workspace.chatWriterNode": {
      label: "گره ترجیحی نوشتن گپ",
      description: "شناسهٔ گره ترجیحی خوشه برای نوشتن گفتگوها. اگر در دسترس نباشد، دروازه از فرایندهای آمادهٔ دیگر API استفاده می‌کند.",
    },
    "workspace.liveDedicated": {
      label: "فرایندهای اختصاصی بلادرنگ",
      description: "اتصال‌های WebSocket فقط با فرایندهای اختصاصی بلادرنگ مدیریت می‌شوند و به فرایندهای API منتقل نمی‌شوند.",
    },
    "workspace.liveDirect": {
      label: "تحویل مستقیم بلادرنگ",
      description: "رویدادهای خصوصی و پیام‌های دونفره به کانال‌های گیرندگان فرستاده می‌شوند. فقط پس از ارتقای تمام فرایندهای خوشه فعال کنید.",
    },
    "workspace.liveRouter": {
      label: "نمایهٔ اشتراک‌های بلادرنگ",
      description: "مسیر پروندهٔ مورد اعتماد ows_live.wasm. برای بررسی اشتراک‌ها در فرایند API خالی بگذارید.",
    },
    "workspace.configFile": {
      label: "فایل استقرار",
      description: "پروندهٔ JSON تنظیمات بر اساس کلید. ابتدا خوانده می‌شود و متغیرهای محیطی بر مقادیر آن اولویت دارند.",
    },
    "workspace.coversUrl": {
      label: "نشانی سرویس جلد",
      description: "سرویس اختیاری ساخت جلد پرونده‌ها از محتوای ذخیره‌شده و ایجاد پروندهٔ تصویری برای برنامه‌ها.",
    },
    "workspace.coversDebounceSeconds": {
      label: "زمان انتظار بازسازی جلد به ثانیه",
      description: "تعداد ثانیه‌های توقف ویرایش پیوسته پیش از بازسازی جلد موجود در پس‌زمینه (0 تا 300).",
    },
    "workspace.data": {
      label: "پوشهٔ داده‌ها",
      description: "محل ذخیرهٔ پرونده‌های بارگذاری‌شده و تبدیل‌شده روی سرور و، در صورت استفاده از SQLite، پایگاه‌های داده.",
    },
    "workspace.dataSync.sqliteDirs": {
      label: "پوشه‌های همگام‌سازی دادهٔ SQLite",
      description: "فهرست اختیاری پوشه‌های مجاز برای اتصال‌های همگام‌سازی SQLite سازمان و بخش‌ها. دسترسی به پوشهٔ دادهٔ فضای کاری همیشه ممنوع است.",
    },
    "workspace.database": {
      label: "پایگاه داده",
      description: "پایگاه داده‌ای که داده‌های فضای کاری را نگه می‌دارد.",
      options: { "sqlite": "SQLite", "postgres": "PostgreSQL" },
    },
    "workspace.ocrPort": {
      label: "درگاه محلی OCR",
      description: "سرویس اختیاری OCR روی این درگاه از نشانی حلقهٔ محلی دستگاه گوش می‌دهد.",
    },
    "workspace.ocrRegion": {
      label: "منطقهٔ OCR محلی",
      description: "منطقه‌ای که سرویس محلی تصاویر بارگذاری‌شده و صفحه‌های اسکن‌شده را پردازش می‌کند.",
    },
    "workspace.searchEngine": {
      label: "جست‌وجو با کلیدواژه",
      description: "از نمایهٔ داخلی Tantivy استفاده کنید، مستقیماً در پایگاه داده جست‌وجو کنید یا پرس‌وجوها را به گره‌های اختصاصی جست‌وجو بفرستید.",
      options: { "tantivy": "نمایهٔ داخلی Tantivy", "database": "پایگاه دادهٔ فضای کاری", "replicas": "گره‌های اختصاصی جست‌وجو" },
    },
    "workspace.databaseFailoverWait": {
      label: "زمان انتظار جابه‌جایی هنگام خرابی",
      description: "مدت انتظار برای سرور اصلی PostgreSQL هنگام جابه‌جایی به ثانیه. سپس درخواست با امکان تلاش دوباره رد می‌شود.",
    },
    "workspace.databasePool": {
      label: "اتصال‌های PostgreSQL",
      description: "حداکثر تعداد اتصال‌های PostgreSQL که هر فرایند نگه می‌دارد.",
    },
    "workspace.databaseReplicaUrl": {
      label: "نشانی نسخهٔ همانند PostgreSQL",
      description: "نشانی نسخهٔ فقط‌خواندنی PostgreSQL برای گزارش‌ها و خواندن‌هایی که کمی تأخیر را می‌پذیرند. این نشانی شامل گذرواژه است.",
    },
    "workspace.databaseUrl": {
      label: "نشانی PostgreSQL",
      description: "نشانی پایگاه دادهٔ PostgreSQL. این نشانی شامل گذرواژه است.",
    },
    "workspace.feedbackIssueToken": {
      label: "توکن درخواست‌های بازخورد",
      description: "توکن اختیاری Bearer که هنگام کپی بازخورد محصول به WORKSPACE_FEEDBACK_ISSUE_URL فرستاده می‌شود. هرگز ثبت یا به کلاینت‌ها بازگردانده نمی‌شود.",
    },
    "workspace.feedbackIssueUrl": {
      label: "وب‌هوک درخواست‌های بازخورد",
      description: "وب‌هوک اختیاری HTTP یا HTTPS برای دریافت خلاصهٔ بازخورد محصول پس از حذف اطلاعات حساس. حتی بدون تنظیم آن، همهٔ موارد ارسالی محلی ذخیره می‌شوند.",
    },
    "workspace.drainSeconds": {
      label: "مهلت توقف",
      description: "تعداد ثانیه‌های انتظار برای پایان درخواست‌ها و کارهای جاری هنگام توقف فرایند، پیش از سپردن باقی کارها به پردازشگرهای دیگر.",
    },
    "workspace.embedOrigins": {
      label: "مبدأهای درگاه جاسازی",
      description: "مبدأهای دقیق HTTPS مجاز برای جاسازی انتخابگر و ویرایشگر سازمان. سرور توسعهٔ محلی می‌تواند از مبدأ HTTP روی حلقهٔ محلی استفاده کند.",
    },
    "workspace.events.storageDays": {
      label: "مدت نگهداری فعالیت‌های کاری",
      description: "بازهٔ تاریخچهٔ فضای کاری و مدت نگهداری رویدادهای ارسال‌شده را تعیین می‌کند. با کاهش آن، رویدادهای قدیمی در پاک‌سازی بعدی برای همیشه حذف می‌شوند و افزایش مدت آن‌ها را بازنمی‌گرداند. ممیزی و پخش دوبارهٔ اشتراک‌ها قواعد جداگانه دارند.",
      options: { "30": "۳۰ روز", "90": "۹۰ روز", "180": "۱۸۰ روز", "365": "۳۶۵ روز" },
    },
    "workspace.events.retentionDays": {
      label: "مهلت بازخوانی رویدادها به روز",
      description: "تعداد روزهایی که برنامه یا مدیر می‌تواند رویدادهای سازمان را از مکان‌نما دوباره بخواند تا موارد ازدست‌رفتهٔ اشتراک بازیابی شود.",
    },
    "workspace.gateway.tlsCertificate": {
      label: "گواهی دروازه",
      description: "پروندهٔ PEM گواهی TLS دروازه. بدون گواهی و کلید، پشت سرویسی که TLS را فراهم می‌کند از HTTP بدون رمزگذاری استفاده می‌شود.",
    },
    "workspace.gateway.tlsKey": {
      label: "کلید دروازه",
      description: "پروندهٔ PEM کلید خصوصی دروازه.",
    },
    "workspace.journal": {
      label: "دفتر ثبت لغو دسترسی‌ها",
      description: "هر لغو و سابقهٔ ممیزی آن بلافاصله بیرون از دستگاه در پوشه‌ای روی یک پارتیشن دیگر، syslog://host:514 یا s3://bucket/prefix نیز ثبت می‌شود. هنگام بازیابی، لغوهای پس از پشتیبان‌گیری دوباره اعمال می‌شوند. برای استقرار سازمانی الزامی است.",
    },
    "workspace.log": {
      label: "قالب گزارش",
      description: "قالب text سطرهای خوانا می‌نویسد. قالب json برای گردآورنده در هر سطر یک شیء شامل زمان، سطح، پیام، دستگاه، نقش‌ها و شناسهٔ درخواست می‌نویسد.",
      options: { "json": "JSON", "text": "متن" },
    },
    "workspace.logLevel": {
      label: "سطح ثبت گزارش",
      description: "کمترین سطحی که در گزارش ثبت می‌شود (error, warn, info, debug).",
      options: { "error": "خطا", "warn": "هشدار", "info": "اطلاعات", "debug": "اشکال‌زدایی" },
    },
    "workspace.mailBackupDir": {
      label: "پوشهٔ بایگانی ایمیل",
      description: "پوشهٔ اختیاری بایگانی یا پشتیبان ایمیل که در پشتیبان‌گیری برخط گنجانده و همراه داده‌های فضای کاری بازیابی می‌شود.",
    },
    "workspace.mcpAdministration": {
      label: "مدیریت از طریق MCP",
      description: "به برنامه‌های مجاز اجازه می‌دهد تنظیمات سازمان، اعضا و مجوزهای برنامه‌ها را از طریق MCP تغییر دهند. در حالت خاموش هیچ قابلیت مدیریتی به کلاینت‌های MCP ارائه نمی‌شود.",
    },
    "workspace.metrics": {
      label: "سنجه‌های Prometheus",
      description: "نشانی host:port شنوندهٔ مستقل پاسخ به Prometheus در /metrics، مانند 127.0.0.1:9464. از نقطهٔ ورودی در دسترس نیست. پیش‌فرض خاموش است.",
    },
    "workspace.modelProxies": {
      label: "نمایه‌های پراکسی مدل‌ها",
      description: "نگاشت JSON از نام پراکسی‌های تأییدشدهٔ مدل به نشانی‌های HTTP، HTTPS یا SOCKS5. اطلاعات ورود روی سرور می‌مانند.",
    },
    "workspace.metricsToken": {
      label: "توکن سنجه‌ها",
      description: "توکن Bearer که Prometheus برای خواندن سنجه‌ها می‌فرستد. بدون آن هرکس به شنونده دسترسی داشته باشد می‌تواند سنجه‌ها را بخواند.",
    },
    "workspace.modules": {
      label: "ماژول‌ها",
      description: "ماژول‌هایی که این سرور بارگذاری می‌کند. اگر تنظیم نشود همه و با مقدار none هیچ‌کدام بارگذاری نمی‌شوند.",
    },
    "workspace.nativeMail.clamavAddr": {
      label: "نشانی ClamAV",
      description: "نشانی اختیاری TCP یا سوکت سرویس جانبی ClamAV برای `open-workspace-mail`.",
    },
    "workspace.nativeMail.endpoint": {
      label: "نقطهٔ پایانی ایمیل بومی",
      description: "نشانی اتصال فضای کاری به `open-workspace-mail` ‏(`unix:///...`, `http://...`, `https://...`).",
    },
    "workspace.nativeMail.engine": {
      label: "موتور ایمیل",
      description: "موتور ایمیل خودمیزبان `native` ‏(`open-workspace-mail`).",
      options: { "native": "موتور بومی" },
    },
    "workspace.nativeMail.gatewayUrl": {
      label: "نشانی بازگشت دروازهٔ ایمیل بومی",
      description: "نشانی پایهٔ URL برای فراخوانی بازگشتی `open-workspace-mail` به `/internal/mail-gateway/v1/*`.",
    },
    "workspace.nativeMail.imapBind": {
      label: "نشانی شنود IMAP ایمیل",
      description: "نشانی که `open-workspace-mail` روی آن منتظر اتصال‌های IMAP می‌ماند.",
    },
    "workspace.nativeMail.internalSecret": {
      label: "رمز داخلی ایمیل بومی",
      description: "رمز مشترک Bearer بین سرور API و `open-workspace-mail`.",
    },
    "workspace.nativeMail.proxyProtocol": {
      label: "پروتکل PROXY ایمیل",
      description: "مشخص می‌کند آیا `open-workspace-mail` در شنونده‌های خارجی انتظار سرآیندهای پروتکل HAProxy PROXY را دارد.",
    },
    "workspace.nativeMail.rspamdFailMode": {
      label: "رفتار هنگام خرابی Rspamd",
      description: "نحوهٔ پردازش ایمیل در صورت دسترسی نداشتن به سرویس جانبی اختیاری Rspamd.",
      options: { "open": "اجازه", "closed": "رد" },
    },
    "workspace.nativeMail.rspamdUrl": {
      label: "نشانی Rspamd",
      description: "نشانی URL اختیاری سرویس جانبی Rspamd برای `open-workspace-mail`.",
    },
    "workspace.nativeMail.smtpBind": {
      label: "نشانی پذیرش SMTP ورودی",
      description: "نشانی دریافت ایمیل ورودی SMTP در `open-workspace-mail`.",
    },
    "workspace.nativeMail.submissionBind": {
      label: "نشانی پذیرش ایمیل ارسالی",
      description: "نشانی پذیرش ارسال احرازهویت‌شدهٔ SMTP توسط `open-workspace-mail`.",
    },
    "workspace.nativeMail.testPeerAddr": {
      label: "نشانی همتای آزمایشی ایمیل",
      description: "نشانی جایگزین همتا برای شبیه‌سازی تحویل راه دور در حالت آزمایشی. فقط نشانی حلقهٔ محلی مجاز است.",
    },
    "workspace.nativeMail.tlsCert": {
      label: "گواهی TLS ایمیل",
      description: "مسیر گواهی TLS با قالب PEM برای شنونده‌های `open-workspace-mail`.",
    },
    "workspace.nativeMail.tlsKey": {
      label: "کلید خصوصی TLS ایمیل",
      description: "مسیر کلید خصوصی TLS با قالب PEM برای شنونده‌های `open-workspace-mail`.",
    },
    "workspace.oidc.clientId": {
      label: "شناسهٔ کلاینت",
      description: "شناسهٔ فضای کاری نزد ارائه‌دهنده.",
    },
    "workspace.oidc.clientSecret": {
      label: "رمز کلاینت",
      description: "رمز فضای کاری نزد ارائه‌دهنده.",
    },
    "workspace.oidc.domains": {
      label: "دامنه‌های مجاز",
      description: "فقط افرادی با ایمیل تأییدشده در یکی از این دامنه‌ها می‌توانند وارد شوند.",
    },
    "workspace.oidc.issuer": {
      label: "ارائه‌دهندهٔ OpenID Connect",
      description: "ارائه‌دهندهٔ هویت برای ورود.",
    },
    "workspace.oidc.name": {
      label: "نام ارائه‌دهنده",
      description: "نام ارائه‌دهنده روی دکمهٔ ورود.",
    },
    "workspace.renderPage": {
      label: "صفحهٔ رندر",
      description: "صفحهٔ ساخته‌شده برای ترسیم جلد پرونده‌ها.",
    },
    "workspace.requestLifeDays": {
      label: "مدت اعتبار درخواست",
      description: "تعداد روزهای انتظار درخواست مجوز، تأیید، دسترسی یا استثنا پیش از ارجاع به تصمیم‌گیرندگان بعدی یا انقضا. این زمان مستقل از مدت درخواستی است (AGP-032).",
    },
    "workspace.roles": {
      label: "نقش‌ها",
      description: "نقش‌های api, collab, worker را ترکیب کنید یا یکی از gateway, live, search, exchange را به‌تنهایی اجرا کنید. گره اختصاصی exchange ورود و خروج پرونده‌های Office را انجام می‌دهد. پیش‌فرض نقش‌های زمان پیوستن به خوشه یا سه نقش نخست است. با ows start --roles تنظیم کنید.",
    },
    "workspace.s3.accessKeyId": {
      label: "شناسهٔ کلید دسترسی",
      description: "شناسهٔ کلید دسترسی به مخزن. اگر خالی باشد از اطلاعات ورودی که ابزارهای AWS می‌یابند استفاده می‌شود.",
    },
    "workspace.s3.bucket": {
      label: "سطل",
      description: "سطل موجود برای ذخیرهٔ محتوای پرونده‌ها.",
    },
    "workspace.s3.endpoint": {
      label: "نشانی مخزن اشیا",
      description: "نشانی مخزن سازگار با S3، مانند http://seaweedfs:8333. برای Amazon S3 خالی بگذارید.",
    },
    "workspace.s3.pathStyle": {
      label: "سطل در مسیر",
      description: "نام سطل را در مسیر URL قرار می‌دهد. با وارد کردن نشانی مخزن به‌طور پیش‌فرض روشن می‌شود.",
    },
    "workspace.s3.prefix": {
      label: "پیشوند کلید",
      description: "به ابتدای هر کلید نوشته‌شده در فضای کاری افزوده می‌شود تا بتوان سطل را مشترکاً استفاده کرد.",
    },
    "workspace.s3.region": {
      label: "منطقهٔ مخزن اشیا",
      description: "منطقه‌ای که سطل در آن قرار دارد.",
    },
    "workspace.s3.secretAccessKey": {
      label: "کلید دسترسی محرمانه",
      description: "بخش محرمانهٔ همین جفت کلید دسترسی.",
    },
    "workspace.secretKey": {
      label: "کلید محرمانه",
      description: "کلید 32 بایتی با کدگذاری Base64 برای رمزگذاری اطلاعات محرمانه. اگر تنظیم نشود سرور کلیدی در پوشهٔ داده‌ها نگه می‌دارد.",
    },
    "workspace.service.lanHttps": {
      label: "HTTPS شبکهٔ محلی",
      description: "سرویس نصب‌شدهٔ سیستم را با شنوندهٔ HTTPS روی نشانی خصوصی ثبت‌شدهٔ IPv4 اجرا می‌کند.",
    },
    "workspace.servicesOff": {
      label: "سرویس‌های خاموش",
      description: "سرویس‌های غیرفعال را با شناسهٔ ماژول مانند chat تعیین کنید. امکاناتشان مسدود، برنامه‌هایشان از راه‌انداز حذف و کارهایشان متوقف می‌شود. نمای کلی مدیریت سرویس‌های ضروری و غیرقابل غیرفعال‌سازی را نشان می‌دهد.",
    },
    "workspace.startPage": {
      label: "صفحهٔ آغازین",
      description: "شناسهٔ برنامهٔ پس از ورود (drive, chat, mail, calendar, tasks, meet, sites) یا company برای صفحهٔ اصلی شرکت. به‌طور پیش‌فرض اگر صفحه تعیین و منتشر شده و sites.home.landing فعال باشد، همان صفحه باز می‌شود وگرنه درایو.",
    },
    "workspace.startPage.personal": {
      label: "اجازهٔ انتخاب صفحهٔ آغازین به اعضا",
      description: "اعضا می‌توانند در تنظیمات › عمومی صفحهٔ شروع را انتخاب کنند. با خاموش کردن، همه از صفحهٔ سازمان یا گروه استفاده می‌کنند.",
    },
    "workspace.storage": {
      label: "فضای ذخیره‌سازی",
      description: "محتوای پرونده‌ها در پوشهٔ دادهٔ محلی یا فضای ذخیره‌سازی اشیای سازگار با S3 و مشترک میان چند دستگاه نگهداری می‌شود.",
      options: { "local": "ذخیره‌سازی محلی", "s3": "ذخیره‌سازی اشیای S3" },
    },
    "workspace.testing": {
      label: "آزمایش",
      description: "امکانات لازم برای آزمون سرتاسری را اضافه می‌کند. در هیچ حالت دیگری فعال نکنید.",
    },
    "workspace.trustedOrigins": {
      label: "نشانی‌های مورد اعتماد فضای کاری",
      description: "مبدأهای دقیق دیگر HTTP یا HTTPS برای دسترسی به فضای کاری. پیوندها و فراخوانی‌های بازگشتی از نشانی اصلی استفاده می‌کنند.",
    },
    "workspace.trustedProxies": {
      label: "پراکسی‌های مورد اعتماد",
      description: "نشانی‌های IP یا بازه‌های CIDR پراکسی‌های معکوسی که هنگام بررسی رمزگذاری به سرآیند X-Forwarded-Proto آن‌ها اعتماد می‌شود (مانند 127.0.0.1, 10.0.0.0/8). اگر خالی باشد به هیچ سرآیند ارسالی اعتماد نمی‌شود.",
    },
    "workspace.url": {
      label: "نشانی",
      description: "نشانی باز کردن فضای کاری.",
    },
    "workspace.webRoot": {
      label: "صفحهٔ وب",
      description: "صفحهٔ ساخته‌شده‌ای که سرور به مرورگرها می‌دهد. بدون آن فقط API در دسترس است.",
    },
    "workspace.webhooks.privateAddresses": {
      label: "تحویل به شبکه‌های خصوصی",
      description: "تحویل اشتراک‌های بیرونی و فراخوانی‌های بازگشتی به شبکه‌های خصوصی شرکت (10.0.0.0/8, 172.16.0.0/12, 192.168.0.0/16, fc00::/7) را مجاز می‌کند. در حالت خاموش فقط اینترنت عمومی در دسترس است. نشانی‌های حلقهٔ محلی و پیوند محلی خدمات فرادادهٔ ابری همیشه مسدودند.",
    },
    "workspace.worker": {
      label: "پردازشگر پس‌زمینه",
      description: "رویدادها را تحویل می‌دهد و کارها را اجرا می‌کند. با embedded همراه API اجرا می‌شود، با off فقط API و با only فقط پردازشگر اجرا می‌شود. صف‌ها میان فرایندها مشترک‌اند.",
      options: { "embedded": "در همان فرایند API", "off": "فقط API", "only": "فقط پردازشگر پس‌زمینه" },
    },
    "workspace.workerInterval": {
      label: "فاصلهٔ بررسی پردازشگر پس‌زمینه",
      description: "فاصلهٔ جست‌وجوی کارهایی که اعلانی برای آن‌ها نرسیده است، به میلی‌ثانیه.",
    },
  },
} satisfies Record<string, typeof zhCN>;
