import zhCN from "./settings.zh-CN.ts";

export default {
  "zh-CN": zhCN,
  "zh-TW": {
    "chat.agents.allowed": {
      label: "聊天室代理程式",
      description: "允許聊天室管理員指派專屬、個人或已授權的機構代理程式。關閉後會暫停現有代理程式並保留設定。",
    },
    "chat.provider": {
      label: "即時通訊儲存後端",
      description: "選擇即時通訊訊息和語音錄音的儲存位置。auto（預設）在設定 chat.matrix.url 時使用 Matrix，否則使用工作區內建資料庫（SQLite/PostgreSQL）。builtin 一律使用內建資料庫。matrix 需要 Matrix 主伺服器（Tuwunel）。none 會停用這個機構的即時通訊。",
      options: { "auto": "自動選擇", "builtin": "內建資料庫", "matrix": "Matrix", "none": "停用即時通訊" },
    },
    "chat.matrix.url": {
      label: "Matrix 主伺服器（選填）",
      description: "機構的 Matrix 主伺服器（Tuwunel）地址，僅工作區伺服器可存取。留空會使用內建即時通訊後端。若與 chat.matrix.jwtKey 一併設定，此機構的即時通訊會改用 Matrix。",
    },
    "chat.agents.inactiveDays": {
      label: "判定聊天室成員不活躍的天數",
      description: "成員超過這段時間未讀取或傳送訊息時，聊天室代理程式會建議管理員審查。預設為 90 天。代理程式不會自行移除成員。",
    },
    "chat.agents.welcomeBatchSeconds": {
      label: "聊天室代理程式合併歡迎訊息的時間範圍（秒）",
      description: "在這段時間內加入同一聊天室的新成員會一併收到包含聊天室規則的歡迎訊息。預設為 600 秒（10 分鐘）。",
    },
    "chat.historyDefault": {
      label: "預設對話記錄",
      description: "新建聊天室和對話時，預設開啟或關閉記錄功能。",
      options: { "on": "開啟", "off": "關閉" },
    },
    "chat.historyDefaultLocked": {
      label: "鎖定對話記錄設定",
      description: "開啟後，成員和聊天室管理員無法在個別對話中開啟或關閉記錄功能。",
    },
    "chat.historyToggleAllowedBy": {
      label: "可變更對話記錄設定的人員",
      description: "記錄設定未鎖定時，可切換個別對話記錄的人員如下。participants 允許聊天室管理員、非訪客的私訊或群組對話參與者及機構管理員。managers 允許聊天室及機構管理員。admins 僅限機構管理員。",
      options: { "participants": "參與者", "managers": "管理者", "admins": "機構管理員" },
    },
    "chat.historyOffExpiryHours": {
      label: "關閉記錄時的訊息有效期限（小時）",
      description: "關閉對話記錄期間傳送的一般訊息，經過幾小時後自動失效。可設為 1 至 168，預設為 24 小時（參考 Google Chat）。",
    },
    "chat.messageExpiryDays": {
      label: "機構訊息自動失效天數",
      description: "機構即時通訊訊息依保留政策自動失效前的天數。設為 0 可停用。有效的法律保全措施和保留規則一律可防止訊息遭刪除。",
    },
    "chat.emojiUploads": {
      label: "允許成員上傳表情符號",
      description: "成員可為機構上傳自訂的即時通訊表情符號。管理員隨時都能上傳。",
    },
    "chat.emojiReview": {
      label: "審核成員上傳的表情符號",
      description: "成員新上傳的表情符號須經管理員核准，才能用於訊息和回應。",
    },
    "chat.autoAcceptInvitations": {
      label: "自動接受即時通訊邀請",
      description: "開啟時，受邀的機構成員會自動加入內部聊天室或私人對話。關閉時，邀請會留在待處理佇列，直到成員接受或拒絕。",
    },
    "chat.externalMessaging": {
      label: "外部訊息政策",
      description: "控制與外部訪客的私人和群組對話。off 全面禁止，trusted_domains 僅允許來自受信任合作夥伴網域的訪客，anyone 允許所有已獲准加入的訪客。",
      options: { "off": "關閉", "trusted_domains": "僅限受信任的網域", "anyone": "任何人" },
    },
    "chat.externalSpaces": {
      label: "外部聊天室政策",
      description: "off 禁止建立外部聊天室或新增外部成員，trusted_domains 僅允許來自受信任合作夥伴網域的訪客，anyone 允許所有已獲准加入的訪客。",
      options: { "off": "關閉", "trusted_domains": "僅限受信任的網域", "anyone": "任何人" },
    },
    "chat.fileSharing": {
      label: "對話中的檔案共用限制",
      description: "控制在對話中附加、上傳雲端硬碟檔案及授予存取權。all 允許所有對話，internal_only 排除含外部成員的對話，off 全面停用檔案共用。",
      options: { "off": "關閉", "internal_only": "僅限內部對話", "all": "所有對話" },
    },
    "chat.externalFileSharing": {
      label: "允許在外部對話中共用檔案",
      description: "關閉後，含外部成員或允許訪客的對話無法附加、上傳檔案或授予檔案存取權。",
    },
    "chat.thirdPartyApps": {
      label: "第三方即時通訊應用程式",
      description: "控制聊天室和對話中的第三方應用程式和連接器。allowed 允許經 identity.appAccess 核准的應用程式，trusted_only 僅允許管理員信任的應用程式，off 停用所有第三方應用程式。",
      options: { "off": "關閉", "trusted_only": "僅限受信任的應用程式", "allowed": "允許使用" },
    },
    "chat.thirdPartyApps.allowlist": {
      label: "受信任的第三方即時通訊應用程式清單",
      description: "chat.thirdPartyApps 設為 trusted_only 時，明確允許在即時通訊中使用的連接器和第三方應用程式 ID 清單。",
    },
    "chat.messageTakeBack": {
      label: "訊息收回方式",
      description: "remove（預設）允許傳送者不限時刪除訊息。recall 僅允許在時限內收回，並保留收回提示。",
      options: { "remove": "刪除訊息", "recall": "限時收回" },
    },
    "chat.recallWindowMinutes": {
      label: "訊息收回時限（分鐘）",
      description: "啟用收回模式後，傳送者可在送出訊息後幾分鐘內收回。可設為 2 至 10080，預設為 1440（24 小時）。",
    },
    "chat.recallReedit": {
      label: "允許收回後重新編輯",
      description: "允許傳送者在收回文字訊息後的短時間內，將原文還原到輸入框重新編輯。",
    },
    "chat.recallReeditMinutes": {
      label: "收回後重新編輯時限（分鐘）",
      description: "收回文字訊息後，用戶端提供重新編輯功能的時間為 1 至 60 分鐘，預設為 5 分鐘。",
    },
    "chat.messageEditEnabled": {
      label: "允許傳送者編輯已傳送的訊息",
      description: "允許傳送者在送出後編輯自己的一般訊息，預設開啟。",
    },
    "chat.messageEditWindowMinutes": {
      label: "訊息編輯時限（分鐘）",
      description: "送出一般訊息後可自行編輯的分鐘數。0 表示不限時，上限為 10080（7 天）。",
    },
    "chat.messageDeleteEnabled": {
      label: "允許傳送者刪除已傳送的訊息",
      description: "允許傳送者刪除自己已送出的一般訊息，預設開啟。聊天室和機構管理員不受時限約束。",
    },
    "chat.messageDeleteWindowMinutes": {
      label: "訊息刪除時限（分鐘）",
      description: "送出一般訊息後可自行刪除的分鐘數。0 表示不限時，上限為 10080（7 天）。聊天室和機構管理員不受時限約束。",
    },
    "chat.ephemeral.enabled": {
      label: "閱後即焚對話",
      description: "允許成員在一般私人對話之外，另開一對一的閱後即焚純文字對話。預設關閉。",
    },
    "chat.ephemeral.minReadSeconds": {
      label: "已讀後自動銷毀的最短時間（秒）",
      description: "閱後即焚對話允許設定的已讀後最短銷毀時間為 5 至 604800 秒，預設為 5 秒。",
    },
    "chat.ephemeral.maxReadSeconds": {
      label: "已讀後自動銷毀的最長時間（秒）",
      description: "閱後即焚對話允許設定的已讀後最長銷毀時間為 5 至 2592000 秒，預設為 604800 秒（7 天）。",
    },
    "chat.ephemeral.defaultReadSeconds": {
      label: "已讀後自動銷毀的預設時間（秒）",
      description: "新建閱後即焚對話時，預設的已讀後銷毀時間可設為 5 至 2592000 秒，初始值為 30 秒。",
    },
    "chat.ephemeral.minUnreadSeconds": {
      label: "未讀訊息最短保留時間（秒）",
      description: "閱後即焚對話允許設定的未讀訊息最短保留時間為 60 至 2592000 秒，預設為 300 秒（5 分鐘）。",
    },
    "chat.ephemeral.maxUnreadSeconds": {
      label: "未讀訊息最長保留時間（秒）",
      description: "閱後即焚對話允許設定的未讀訊息最長保留時間為 60 至 2592000 秒，預設為 604800 秒（7 天）。",
    },
    "chat.ephemeral.defaultUnreadSeconds": {
      label: "未讀訊息預設保留時間（秒）",
      description: "新建閱後即焚對話時，未讀訊息的預設保留時間可設為 60 至 2592000 秒，初始值為 86400 秒（24 小時）。",
    },
    "chat.linkCards.workspace": {
      label: "工作區連結卡片",
      description: "在即時通訊中，將辨識出的工作區檔案和資源連結依存取權限顯示為資訊卡。",
    },
    "chat.readReceipts": {
      label: "已讀回條",
      description: "讓使用者自行決定是否傳送已讀回條，或為整個機構強制開啟或關閉。",
      options: { "personal": "由個人選擇", "on": "強制開啟", "off": "強制關閉" },
    },
    "chat.linkPreviews.outside": {
      label: "外部連結預覽",
      description: "伺服器為傳送者擷取外部 https 連結的預覽卡片，並將圖片存入工作區物件儲存空間，讓讀者完全不必直接連線至外部網站。",
    },
    "chat.linkPreviews.withGuests": {
      label: "含訪客對話中的外部連結預覽",
      description: "關閉後，含訪客或外部成員的對話不會產生外部連結預覽。",
    },
    "chat.linkPreviews.blockedDomains": {
      label: "禁止預覽的外部網域",
      description: "即時通訊伺服器絕不會從這些網域及其子網域擷取外部連結預覽。",
    },
    "chat.linkPreviews.allowedDomains": {
      label: "允許預覽的外部網域",
      description: "可選填允許預覽外部連結的網域清單。留空則允許所有未封鎖的公開 https 網域。",
    },
    "chat.screenshots.enabled": {
      label: "在訊息輸入框擷取螢幕畫面",
      description: "在訊息輸入框提供螢幕擷取功能。成員可選取分頁、視窗或螢幕，裁剪並標註截圖後加入訊息。截圖和貼上的圖片一樣，會儲存在傳送者的雲端硬碟。預設開啟。Google Chat 沒有這個按鈕，這裡沿用常見的聊天工具做法。",
    },
    "chat.screenRecording.enabled": {
      label: "在訊息輸入框錄製螢幕畫面",
      description: "允許在輸入框錄製分頁、視窗或螢幕，可選擇同時錄下自己的講解，再將影片加入訊息。通話期間無法使用這項功能，會議本身的錄製功能會通知所有與會者。預設開啟。",
    },
    "chat.screenRecording.maxSeconds": {
      label: "螢幕錄製時間上限（秒）",
      description: "輸入框錄製螢幕的時間上限為 10 到 1800 秒。預設 180 秒，與 Google Chat 錄製訊息的 3 分鐘相同。最高可設為 Google Vids 螢幕錄製工具的 30 分鐘。",
    },
    "chat.videoMessages.enabled": {
      label: "視訊訊息",
      description: "在輸入框的錄製選單提供視訊訊息。成員可用攝影機和麥克風錄製，回看後重新錄製或傳送。影片和其他上傳檔案一樣，會儲存在傳送者的雲端硬碟。與 Google Chat 一樣，預設開啟。",
    },
    "chat.videoMessage.maxSeconds": {
      label: "視訊訊息時間上限（秒）",
      description: "視訊訊息的時間上限為 10 到 180 秒。預設值和上限均為 3 分鐘，與 Google Chat 相同。",
    },
    "chat.linkPreviews.cacheMinutes": {
      label: "外部連結預覽快取時間（分鐘）",
      description: "每個機構快取已擷取外部連結預覽的分鐘數。設為 0 可停用快取，預設為 60 分鐘。",
    },
    "chat.linkPreviews.personal": {
      label: "預覽我傳送的外部連結",
      description: "關閉此個人偏好設定後，您傳送的外部 https 連結會保持為一般連結，不附加預覽卡片。",
    },
    "chat.notificationPauseMinutes": {
      label: "即時通訊暫停通知時長",
      description: "暫停所有即時通訊通知時可選的預設時長，以分鐘為單位。",
    },
    "chat.quickReactions": {
      label: "快速回應表情符號",
      description: "將游標停在訊息上時，工具列會顯示最近用過的 3 個表情符號，不足 3 個時以預設表情符號補足。",
    },
    "chat.matrix.jwtKey": {
      label: "訊息伺服器金鑰",
      description: "訊息伺服器用來驗證工作區登入的 [global.jwt] 金鑰。使用者不必直接登入訊息伺服器。",
    },
    "chat.matrix.jwtIssuer": {
      label: "登入簽發者",
      description: "訊息伺服器要求工作區登入憑證包含的簽發者，對應 [global.jwt] 的 issuer。",
    },
    "chat.matrix.jwtAudience": {
      label: "登入適用對象",
      description: "訊息伺服器要求工作區登入憑證包含的適用對象，對應 [global.jwt] 的 audience。",
    },
    "chat.guests.allowed": {
      label: "允許訪客使用即時通訊",
      description: "預設開啟。關閉後，所有訪客會立即失去即時通訊的存取權，成員仍會保留原有對話。這與 Google Workspace 對外聊天的預設值相同。",
    },
    "chat.guests.whoMayAdd": {
      label: "誰可以新增訪客",
      description: "在允許訪客的聊天室中，可禁止新增訪客、只允許管理員新增，或允許所有成員新增。預設允許所有成員新增。",
      options: { "none": "禁止新增", "managers": "僅限管理員", "members": "所有成員" },
    },
    "chat.guests.domains": {
      label: "訪客網域",
      description: "可新增訪客的電子郵件網域，例如 partner.example。留空表示允許機構接受的所有訪客網域。",
    },
    "chat.guests.directMessages": {
      label: "訪客發起私人對話",
      description: "允許訪客向機構成員發起私人對話。",
    },
    "chat.guests.createSpaces": {
      label: "訪客建立聊天室",
      description: "允許訪客建立自己的聊天室。預設關閉。",
    },
    "chat.guests.fileRole": {
      label: "訪客對共用檔案的最高權限",
      description: "將檔案共用至對話時，參與對話的訪客最多可取得這項權限。",
      options: { "viewer": "檢視者", "commenter": "加註者", "editor": "編輯者" },
    },
    "chat.history.mode": {
      label: "新成員可查看的歷史訊息",
      description: "新成員加入群組對話或聊天室後可查看的歷史訊息範圍。預設顯示全部訊息。若未鎖定，新增成員的人可另選範圍。",
      options: { "none": "不顯示", "last": "最近的訊息", "all": "全部訊息" },
    },
    "chat.history.count": {
      label: "向新成員顯示的歷史訊息數",
      description: "選擇「最近的訊息」時，預設向新成員顯示的歷史訊息數。",
    },
    "chat.history.maxCount": {
      label: "新成員可查看的歷史訊息數上限",
      description: "選擇「最近的訊息」時，最多可向新成員顯示的歷史訊息數。",
    },
    "chat.history.locked": {
      label: "鎖定新成員可查看的歷史訊息範圍",
      description: "開啟後，新增成員時必須使用此處設定的範圍，不能另選。",
    },
    "chat.history.guestMode": {
      label: "訪客可查看的歷史訊息",
      description: "訪客加入聊天室後可查看的歷史訊息範圍。預設不顯示歷史訊息。",
      options: { "none": "不顯示", "last": "最近的訊息", "all": "全部訊息" },
    },
    "chat.history.guestCount": {
      label: "向訪客顯示的歷史訊息數",
      description: "選擇「最近的訊息」時，預設向訪客顯示的歷史訊息數。",
    },
    "chat.history.guestMaxCount": {
      label: "訪客可查看的歷史訊息數上限",
      description: "新增訪客時，最多可向其顯示的歷史訊息數。",
    },
    "chat.history.guestLocked": {
      label: "鎖定訪客可查看的歷史訊息範圍",
      description: "開啟後，新增訪客時必須使用此處設定的範圍，不能另選。",
    },
    "chat.retention.directDays": {
      label: "私人和群組對話訊息保留天數",
      description: "超過保留期限後，所有人的相關訊息都會刪除。設為 0 表示永久保留。這也是 Google Workspace 的預設做法。",
    },
    "chat.retention.spaceDays": {
      label: "聊天室訊息保留天數",
      description: "超過保留期限後，所有人的相關聊天室訊息都會刪除。設為 0 表示永久保留。這也是 Google Workspace 的預設做法。",
    },
    "chat.messages.perMinute": {
      label: "每分鐘訊息數",
      description: "每人每分鐘可傳送的訊息數，預設為 60 則。這與 Google Chat API 在單一聊天室每分鐘的寫入上限相同。",
    },
    "chat.forward.outsideScope": {
      label: "允許向外部轉寄的對話",
      description: "可允許所有對話向外部轉寄、只允許明確連結所選部門的群組對話和聊天室轉寄，或全面禁止。",
      options: { "none": "禁止轉寄", "groups": "指定部門的對話", "all": "所有對話" },
    },
    "chat.forward.allowedDepartments": {
      label: "允許向外部轉寄的部門",
      description: "輸入機構群組 ID。只允許所選部門時，明確連結這些群組的對話才能向外部轉寄。留空表示全面禁止。",
    },
    "chat.forward.roomsWithGuests": {
      label: "允許從有訪客的對話向外部轉寄",
      description: "關閉後，即使是成員也無法從目前有訪客的對話向外部轉寄。訪客一律無法向外部轉寄。",
    },
    "chat.forward.allowedDestinations": {
      label: "各對話允許轉寄的外部目的地",
      description: "每項為含有來源 ID 和目標 ID 兩個字串的 JSON 陣列。留空表示全面禁止。星號 * 代表對象政策允許的所有已設定目標。",
    },
    "chat.forward.copyTargets": {
      label: "允許接收檔案副本的外部目的地",
      description: "輸入允許的工作區目標 ID，或用 * 代表所有已設定目標。留空時只轉寄受保護的雲端硬碟連結。",
    },
    "chat.forward.maxCopyBytes": {
      label: "轉寄檔案副本的大小上限（位元組）",
      description: "設為正數即可向所選目標轉寄不超過上限的檔案副本。設為 0 時只轉寄連結。",
    },
    "chat.voiceMessages": {
      label: "語音訊息",
      description: "允許傳送語音訊息。錄音會隨訊息儲存。為 chat.voiceMessage 選取語音模型後，逐字稿會成為訊息內文。語音輸入由 chat.voice 另行控制。預設開啟。",
    },
    "chat.agents.managedMode": {
      label: "聊天室代理程式管理模式",
      description: "允許聊天室管理員開啟管理模式，讓代理程式在未被提及時也能主動回答並執行工作。關閉後，成員必須先提及代理程式。",
    },
    "chat.agents.waitSeconds": {
      label: "代理程式主動回答前的等待時間（秒）",
      description: "在管理模式下，代理程式會先等候成員回答問題，再主動回覆。",
    },
    "chat.agents.perHour": {
      label: "代理程式每小時主動發言上限",
      description: "代理程式每小時在同一聊天室中未被提及時可傳送的訊息數。達到上限後會暫停主動發言，並通知指派者和管理員。",
    },
    "chat.agents.perDay": {
      label: "代理程式每天主動發言上限",
      description: "代理程式每天在同一聊天室中未被提及時可傳送的訊息數。",
    },
    "chat.agents.perThread": {
      label: "代理程式在同一討論串中的主動回覆上限",
      description: "在有人再次發言前，代理程式可在同一討論串中主動回覆的次數。",
    },
    "chat.agents.digestTime": {
      label: "聊天室摘要產生時間",
      description: "依機構時區輸入每日或每週摘要的產生時間，格式為 HH:MM。",
    },
    "chat.agents.digestWeekday": {
      label: "聊天室每週摘要產生日",
      description: "1 代表星期一，7 代表星期日。預設為每週的第一個工作日。",
    },
    "chat.agents.quietDays": {
      label: "討論串自動結束前的靜默天數",
      description: "長討論串連續這麼多天無人回覆後，視為已結束，由管理模式下的代理程式發布結論。",
    },
    "chat.agents.quietReplies": {
      label: "討論串自動結束所需的回覆數",
      description: "討論串達到此回覆數後，才會在長時間無人回覆時自動結束。",
    },
    "chat.agents.todoWeeklyTime": {
      label: "聊天室每週待辦清單發布時間",
      description: "依機構時區輸入代理程式發布每週未完成事項清單的時間，格式為 HH:MM。",
    },
    "chat.agents.todoWeeklyWeekday": {
      label: "聊天室每週待辦清單發布日",
      description: "1 代表星期一，7 代表星期日。預設為每週的第一個工作日。",
    },
    "chat.agents.todoDueDayTime": {
      label: "待辦事項到期當天的提醒時間",
      description: "聊天室待辦事項若只設定到期日，請依機構時區輸入當天的提醒時間，格式為 HH:MM。",
    },
    "chat.notifications.text": {
      label: "在通知中顯示訊息內容",
      description: "關閉後只顯示寄件者和對話。手機推播通知一律不含訊息內容。",
    },
  },
  "zh-HK": {
    "chat.agents.allowed": {
      label: "聊天室代理程式",
      description: "允許聊天室管理員委任專屬、個人或已獲授權的機構代理程式。關閉後會暫停現有代理程式並保留設定。",
    },
    "chat.provider": {
      label: "即時通訊儲存後端",
      description: "選擇即時通訊訊息和語音錄音的儲存位置。auto（預設）在設定 chat.matrix.url 時使用 Matrix，否則使用工作區內置資料庫（SQLite/PostgreSQL）。builtin 一律使用內置資料庫。matrix 需要 Matrix 主伺服器（Tuwunel）。none 會停用此機構的即時通訊。",
      options: { "auto": "自動選擇", "builtin": "內置資料庫", "matrix": "Matrix", "none": "停用即時通訊" },
    },
    "chat.matrix.url": {
      label: "Matrix 主伺服器（選填）",
      description: "機構的 Matrix 主伺服器（Tuwunel）地址，只有工作區伺服器可以存取。留空會使用內置即時通訊後端。如同時設定 chat.matrix.jwtKey，此機構的即時通訊會改用 Matrix。",
    },
    "chat.agents.inactiveDays": {
      label: "判定聊天室成員不活躍的天數",
      description: "成員超過這段時間既未閱讀也未發送訊息時，聊天室代理程式會建議管理員審核。預設為 90 天。代理程式不會自行移除成員。",
    },
    "chat.agents.welcomeBatchSeconds": {
      label: "聊天室代理程式合併歡迎訊息的時間範圍（秒）",
      description: "在這段時間內加入同一聊天室的新成員會一併收到包含聊天室規則的歡迎訊息。預設為 600 秒（10 分鐘）。",
    },
    "chat.historyDefault": {
      label: "預設對話紀錄",
      description: "新建聊天室和對話時，預設開啟或關閉紀錄功能。",
      options: { "on": "開啟", "off": "關閉" },
    },
    "chat.historyDefaultLocked": {
      label: "鎖定對話紀錄設定",
      description: "開啟後，成員和聊天室管理員無法在個別對話中開啟或關閉紀錄功能。",
    },
    "chat.historyToggleAllowedBy": {
      label: "可更改對話紀錄設定的人士",
      description: "紀錄設定未鎖定時，可切換個別對話紀錄的人士如下。participants 允許聊天室管理員、非訪客的私人或群組對話參與者及機構管理員。managers 允許聊天室及機構管理員。admins 僅限機構管理員。",
      options: { "participants": "參與者", "managers": "管理者", "admins": "機構管理員" },
    },
    "chat.historyOffExpiryHours": {
      label: "關閉紀錄時的訊息有效期（小時）",
      description: "關閉對話紀錄期間傳送的一般訊息，經過多少小時後自動失效。可設為 1 至 168，預設為 24 小時（參考 Google Chat）。",
    },
    "chat.messageExpiryDays": {
      label: "機構訊息自動失效天數",
      description: "機構即時通訊訊息按保留政策自動失效前的天數。設為 0 可停用。有效的法律保全措施和保留規則一律可防止訊息被刪除。",
    },
    "chat.emojiUploads": {
      label: "允許成員上載表情符號",
      description: "成員可為機構上載自訂的即時通訊表情符號。管理員隨時都能上載。",
    },
    "chat.emojiReview": {
      label: "審核成員上載的表情符號",
      description: "成員新上載的表情符號須經管理員批准，才能用於訊息和回應。",
    },
    "chat.autoAcceptInvitations": {
      label: "自動接受即時通訊邀請",
      description: "開啟時，受邀的機構成員會自動加入內部聊天室或私人對話。關閉時，邀請會留在待處理隊列，直至成員接受或拒絕。",
    },
    "chat.externalMessaging": {
      label: "外部訊息政策",
      description: "控制與外部訪客的私人和群組對話。off 全面禁止，trusted_domains 僅允許來自受信任合作夥伴網域的訪客，anyone 允許所有已獲准加入的訪客。",
      options: { "off": "關閉", "trusted_domains": "僅限受信任的網域", "anyone": "任何人" },
    },
    "chat.externalSpaces": {
      label: "外部聊天室政策",
      description: "off 禁止建立外部聊天室或加入外部成員，trusted_domains 僅允許來自受信任合作夥伴網域的訪客，anyone 允許所有已獲准加入的訪客。",
      options: { "off": "關閉", "trusted_domains": "僅限受信任的網域", "anyone": "任何人" },
    },
    "chat.fileSharing": {
      label: "對話中的檔案分享限制",
      description: "控制在對話中附加、上載雲端硬碟檔案及授予存取權。all 允許所有對話，internal_only 排除含外部成員的對話，off 全面停用檔案分享。",
      options: { "off": "關閉", "internal_only": "僅限內部對話", "all": "所有對話" },
    },
    "chat.externalFileSharing": {
      label: "允許在外部對話中分享檔案",
      description: "關閉後，含外部成員或允許訪客的對話無法附加、上載檔案或授予檔案存取權。",
    },
    "chat.thirdPartyApps": {
      label: "第三方即時通訊應用程式",
      description: "控制聊天室和對話中的第三方應用程式和連接器。allowed 允許經 identity.appAccess 批准的應用程式，trusted_only 僅允許管理員信任的應用程式，off 停用所有第三方應用程式。",
      options: { "off": "關閉", "trusted_only": "僅限受信任的應用程式", "allowed": "允許使用" },
    },
    "chat.thirdPartyApps.allowlist": {
      label: "受信任的第三方即時通訊應用程式列表",
      description: "chat.thirdPartyApps 設為 trusted_only 時，明確允許在即時通訊中使用的連接器和第三方應用程式 ID 列表。",
    },
    "chat.messageTakeBack": {
      label: "訊息撤回方式",
      description: "remove（預設）允許發送者不限時刪除訊息。recall 僅允許在時限內撤回，並保留撤回提示。",
      options: { "remove": "刪除訊息", "recall": "限時撤回" },
    },
    "chat.recallWindowMinutes": {
      label: "訊息撤回時限（分鐘）",
      description: "啟用撤回模式後，發送者可在發送訊息後多少分鐘內撤回。可設為 2 至 10080，預設為 1440（24 小時）。",
    },
    "chat.recallReedit": {
      label: "允許撤回後重新編輯",
      description: "允許發送者在撤回文字訊息後的短時間內，將原文還原到輸入框重新編輯。",
    },
    "chat.recallReeditMinutes": {
      label: "撤回後重新編輯時限（分鐘）",
      description: "撤回文字訊息後，用戶端提供重新編輯功能的時間為 1 至 60 分鐘，預設為 5 分鐘。",
    },
    "chat.messageEditEnabled": {
      label: "允許發送者編輯已發送的訊息",
      description: "允許發送者在發送後編輯自己的一般訊息，預設開啟。",
    },
    "chat.messageEditWindowMinutes": {
      label: "訊息編輯時限（分鐘）",
      description: "發送一般訊息後可自行編輯的分鐘數。0 表示不限時，上限為 10080（7 天）。",
    },
    "chat.messageDeleteEnabled": {
      label: "允許發送者刪除已發送的訊息",
      description: "允許發送者刪除自己已發送的一般訊息，預設開啟。聊天室和機構管理員不受時限約束。",
    },
    "chat.messageDeleteWindowMinutes": {
      label: "訊息刪除時限（分鐘）",
      description: "發送一般訊息後可自行刪除的分鐘數。0 表示不限時，上限為 10080（7 天）。聊天室和機構管理員不受時限約束。",
    },
    "chat.ephemeral.enabled": {
      label: "閱後即焚對話",
      description: "允許成員在一般私人對話之外，另開一對一的閱後即焚純文字對話。預設關閉。",
    },
    "chat.ephemeral.minReadSeconds": {
      label: "已讀後自動銷毀的最短時間（秒）",
      description: "閱後即焚對話允許設定的已讀後最短銷毀時間為 5 至 604800 秒，預設為 5 秒。",
    },
    "chat.ephemeral.maxReadSeconds": {
      label: "已讀後自動銷毀的最長時間（秒）",
      description: "閱後即焚對話允許設定的已讀後最長銷毀時間為 5 至 2592000 秒，預設為 604800 秒（7 天）。",
    },
    "chat.ephemeral.defaultReadSeconds": {
      label: "已讀後自動銷毀的預設時間（秒）",
      description: "新建閱後即焚對話時，預設的已讀後銷毀時間可設為 5 至 2592000 秒，初始值為 30 秒。",
    },
    "chat.ephemeral.minUnreadSeconds": {
      label: "未讀訊息最短保留時間（秒）",
      description: "閱後即焚對話允許設定的未讀訊息最短保留時間為 60 至 2592000 秒，預設為 300 秒（5 分鐘）。",
    },
    "chat.ephemeral.maxUnreadSeconds": {
      label: "未讀訊息最長保留時間（秒）",
      description: "閱後即焚對話允許設定的未讀訊息最長保留時間為 60 至 2592000 秒，預設為 604800 秒（7 天）。",
    },
    "chat.ephemeral.defaultUnreadSeconds": {
      label: "未讀訊息預設保留時間（秒）",
      description: "新建閱後即焚對話時，未讀訊息的預設保留時間可設為 60 至 2592000 秒，初始值為 86400 秒（24 小時）。",
    },
    "chat.linkCards.workspace": {
      label: "工作區連結卡片",
      description: "在即時通訊中，將識別到的工作區檔案和資源連結按存取權限顯示為資訊卡。",
    },
    "chat.readReceipts": {
      label: "已讀回執",
      description: "讓用戶自行決定是否傳送已讀回執，或為整個機構強制開啟或關閉。",
      options: { "personal": "由個人選擇", "on": "強制開啟", "off": "強制關閉" },
    },
    "chat.linkPreviews.outside": {
      label: "外部連結預覽",
      description: "伺服器為發送者擷取外部 https 連結的預覽卡片，並將圖片存入工作區物件儲存空間，讓讀者無需直接連接外部網站。",
    },
    "chat.linkPreviews.withGuests": {
      label: "含訪客對話中的外部連結預覽",
      description: "關閉後，含訪客或外部成員的對話不會產生外部連結預覽。",
    },
    "chat.linkPreviews.blockedDomains": {
      label: "禁止預覽的外部網域",
      description: "即時通訊伺服器絕不會從這些網域及其子網域擷取外部連結預覽。",
    },
    "chat.linkPreviews.allowedDomains": {
      label: "允許預覽的外部網域",
      description: "可選填允許預覽外部連結的網域列表。留空則允許所有未封鎖的公開 https 網域。",
    },
    "chat.screenshots.enabled": {
      label: "在訊息輸入框擷取螢幕截圖",
      description: "在訊息輸入框提供截圖功能。成員可選擇分頁、視窗或螢幕，裁剪並標註截圖後加入訊息。截圖和貼上的圖片一樣，會儲存在發送者的雲端硬碟。預設開啟。Google Chat 沒有這個按鈕，這裏沿用常見的即時通訊工具做法。",
    },
    "chat.screenRecording.enabled": {
      label: "在訊息輸入框錄製螢幕",
      description: "允許在輸入框錄製分頁、視窗或螢幕，可選擇同時錄下自己的講解，再將影片加入訊息。通話期間無法使用這項功能，會議本身的錄製功能會通知所有與會者。預設開啟。",
    },
    "chat.screenRecording.maxSeconds": {
      label: "螢幕錄製時間上限（秒）",
      description: "輸入框錄製螢幕的時間上限為 10 到 1800 秒。預設 180 秒，與 Google Chat 錄製訊息的 3 分鐘相同。最高可設為 Google Vids 螢幕錄製工具的 30 分鐘。",
    },
    "chat.videoMessages.enabled": {
      label: "影片訊息",
      description: "在輸入框的錄製選單提供影片訊息。成員可用鏡頭和咪高峰錄製，重看後重新錄製或發送。影片和其他上載檔案一樣，會儲存在發送者的雲端硬碟。與 Google Chat 一樣，預設開啟。",
    },
    "chat.videoMessage.maxSeconds": {
      label: "影片訊息時間上限（秒）",
      description: "影片訊息的時間上限為 10 到 180 秒。預設值和上限均為 3 分鐘，與 Google Chat 相同。",
    },
    "chat.linkPreviews.cacheMinutes": {
      label: "外部連結預覽快取時間（分鐘）",
      description: "每個機構快取已擷取外部連結預覽的分鐘數。設為 0 可停用快取，預設為 60 分鐘。",
    },
    "chat.linkPreviews.personal": {
      label: "預覽我發送的外部連結",
      description: "關閉此個人偏好設定後，你發送的外部 https 連結會保持為普通連結，不附加預覽卡片。",
    },
    "chat.notificationPauseMinutes": {
      label: "即時通訊暫停通知時長",
      description: "暫停所有即時通訊通知時可選的預設時長，以分鐘為單位。",
    },
    "chat.quickReactions": {
      label: "快速回應表情符號",
      description: "將游標停在訊息上時，工具列會顯示最近用過的 3 個表情符號，不足 3 個時以預設表情符號補足。",
    },
    "chat.matrix.jwtKey": {
      label: "訊息伺服器密鑰",
      description: "訊息伺服器用來驗證工作區登入的 [global.jwt] 密鑰。用戶無需直接登入訊息伺服器。",
    },
    "chat.matrix.jwtIssuer": {
      label: "登入簽發者",
      description: "訊息伺服器要求工作區登入憑證包含的簽發者，對應 [global.jwt] 的 issuer。",
    },
    "chat.matrix.jwtAudience": {
      label: "登入受眾",
      description: "訊息伺服器要求工作區登入憑證包含的受眾，對應 [global.jwt] 的 audience。",
    },
    "chat.guests.allowed": {
      label: "允許訪客使用即時通訊",
      description: "預設開啟。關閉後，所有訪客會立即失去即時通訊的存取權限，成員仍會保留原有對話。這與 Google Workspace 外部即時通訊的預設值相同。",
    },
    "chat.guests.whoMayAdd": {
      label: "誰可以新增訪客",
      description: "在允許訪客的聊天室中，可禁止新增訪客、只允許管理員新增，或允許所有成員新增。預設允許所有成員新增。",
      options: { "none": "禁止加入訪客", "managers": "只限管理員", "members": "所有成員" },
    },
    "chat.guests.domains": {
      label: "訪客網域",
      description: "允許加入訪客的電郵網域，例如 partner.example。留空表示允許機構接受的所有訪客網域。",
    },
    "chat.guests.directMessages": {
      label: "訪客發起私人對話",
      description: "允許訪客向機構成員發起私人對話。",
    },
    "chat.guests.createSpaces": {
      label: "訪客建立聊天室",
      description: "允許訪客建立自己的聊天室。預設關閉。",
    },
    "chat.guests.fileRole": {
      label: "訪客對分享檔案的最高權限",
      description: "將檔案分享至對話時，參與對話的訪客最多可獲得此權限。",
      options: { "viewer": "檢視者", "commenter": "可加註者", "editor": "編輯者" },
    },
    "chat.history.mode": {
      label: "新成員可查看的歷史訊息",
      description: "新成員加入群組對話或聊天室後可查看的歷史訊息範圍。預設顯示全部訊息。如未鎖定，加入新成員的人可另選範圍。",
      options: { "none": "不顯示", "last": "最近的訊息", "all": "全部訊息" },
    },
    "chat.history.count": {
      label: "向新成員顯示的歷史訊息數",
      description: "選擇「最近的訊息」時，預設向新成員顯示的歷史訊息數。",
    },
    "chat.history.maxCount": {
      label: "新成員可查看的歷史訊息數上限",
      description: "選擇「最近的訊息」時，最多可向新成員顯示的歷史訊息數。",
    },
    "chat.history.locked": {
      label: "鎖定新成員可查看的歷史訊息範圍",
      description: "開啟後，加入成員時必須使用此處設定的範圍，不能另選。",
    },
    "chat.history.guestMode": {
      label: "訪客可查看的歷史訊息",
      description: "訪客加入聊天室後可查看的歷史訊息範圍。預設不顯示歷史訊息。",
      options: { "none": "不顯示", "last": "最近的訊息", "all": "全部訊息" },
    },
    "chat.history.guestCount": {
      label: "向訪客顯示的歷史訊息數",
      description: "選擇「最近的訊息」時，預設向訪客顯示的歷史訊息數。",
    },
    "chat.history.guestMaxCount": {
      label: "訪客可查看的歷史訊息數上限",
      description: "加入訪客時，最多可向其顯示的歷史訊息數。",
    },
    "chat.history.guestLocked": {
      label: "鎖定訪客可查看的歷史訊息範圍",
      description: "開啟後，加入訪客時必須使用此處設定的範圍，不能另選。",
    },
    "chat.retention.directDays": {
      label: "私人和群組對話訊息保留天數",
      description: "超過保留期限後，所有人的相關訊息都會刪除。設為 0 表示永久保留。這也是 Google Workspace 的預設做法。",
    },
    "chat.retention.spaceDays": {
      label: "聊天室訊息保留天數",
      description: "超過保留期限後，所有人的相關聊天室訊息都會刪除。設為 0 表示永久保留。這也是 Google Workspace 的預設做法。",
    },
    "chat.messages.perMinute": {
      label: "每分鐘訊息數",
      description: "每人每分鐘可發送的訊息數，預設為 60 則。這與 Google Chat API 在單一聊天室每分鐘的寫入上限相同。",
    },
    "chat.forward.outsideScope": {
      label: "允許向外部轉發的對話",
      description: "可允許所有對話向外部轉發、只允許明確連結所選部門的群組對話和聊天室轉發，或全面禁止。",
      options: { "none": "禁止轉發", "groups": "指定部門的對話", "all": "所有對話" },
    },
    "chat.forward.allowedDepartments": {
      label: "允許向外部轉發的部門",
      description: "輸入機構群組 ID。只允許所選部門時，明確連結這些群組的對話才可向外部轉發。留空表示全面禁止。",
    },
    "chat.forward.roomsWithGuests": {
      label: "允許從有訪客的對話向外部轉發",
      description: "關閉後，即使是成員亦無法從目前有訪客的對話向外部轉發。訪客一律無法向外部轉發。",
    },
    "chat.forward.allowedDestinations": {
      label: "各對話允許轉發的外部目標",
      description: "每項為包含來源 ID 和目標 ID 兩個字串的 JSON 陣列。留空表示全面禁止。星號 * 代表受眾政策允許的所有已設定目標。",
    },
    "chat.forward.copyTargets": {
      label: "允許接收檔案副本的外部目標",
      description: "輸入允許的工作區目標 ID，或用 * 代表所有已設定目標。留空時只轉發受保護的雲端硬碟連結。",
    },
    "chat.forward.maxCopyBytes": {
      label: "轉發檔案副本的大小上限（位元組）",
      description: "設為正數即可向所選目標轉發不超過上限的檔案副本。設為 0 時只轉發連結。",
    },
    "chat.voiceMessages": {
      label: "語音訊息",
      description: "允許發送語音訊息。錄音會隨訊息儲存。為 chat.voiceMessage 選擇語音模型後，轉錄文字會成為訊息正文。語音輸入由 chat.voice 獨立控制。預設開啟。",
    },
    "chat.agents.managedMode": {
      label: "聊天室代理程式管理模式",
      description: "允許聊天室管理員開啟管理模式，讓代理程式在未被提及時也能主動回答並執行任務。關閉後，成員必須先提及代理程式。",
    },
    "chat.agents.waitSeconds": {
      label: "代理程式主動回答前的等待時間（秒）",
      description: "在管理模式下，代理程式會先等候成員回答問題，再主動回覆。",
    },
    "chat.agents.perHour": {
      label: "代理程式每小時主動發言上限",
      description: "代理程式每小時在同一聊天室中未被提及時可發送的訊息數。達到上限後會暫停主動發言，並通知委任者和管理員。",
    },
    "chat.agents.perDay": {
      label: "代理程式每天主動發言上限",
      description: "代理程式每天在同一聊天室中未被提及時可發送的訊息數。",
    },
    "chat.agents.perThread": {
      label: "代理程式在同一話題中的主動回覆上限",
      description: "在有人再次發言前，代理程式可在同一話題中主動回覆的次數。",
    },
    "chat.agents.digestTime": {
      label: "聊天室摘要生成時間",
      description: "按機構時區輸入每日或每週摘要的生成時間，格式為 HH:MM。",
    },
    "chat.agents.digestWeekday": {
      label: "聊天室每週摘要生成日",
      description: "1 代表星期一，7 代表星期日。預設為每週的第一個工作日。",
    },
    "chat.agents.quietDays": {
      label: "話題自動結束前的靜默天數",
      description: "長話題連續這麼多天無人回覆後，視為已結束，由管理模式下的代理程式發佈結論。",
    },
    "chat.agents.quietReplies": {
      label: "話題自動結束所需的回覆數",
      description: "話題達到此回覆數後，才會在長時間無人回覆時自動結束。",
    },
    "chat.agents.todoWeeklyTime": {
      label: "聊天室每週待辦清單發佈時間",
      description: "按機構時區輸入代理程式發佈每週未完成事項清單的時間，格式為 HH:MM。",
    },
    "chat.agents.todoWeeklyWeekday": {
      label: "聊天室每週待辦清單發佈日",
      description: "1 代表星期一，7 代表星期日。預設為每週的第一個工作日。",
    },
    "chat.agents.todoDueDayTime": {
      label: "待辦事項到期當天的提醒時間",
      description: "聊天室待辦事項如只指定到期日，請按機構時區輸入當天的提醒時間，格式為 HH:MM。",
    },
    "chat.notifications.text": {
      label: "在通知中顯示訊息內容",
      description: "關閉後只顯示發送者和對話。手機推送通知一律不含訊息內容。",
    },
  },
  "ja-JP": {
    "chat.agents.allowed": {
      label: "スペースのエージェント",
      description: "スペースの管理者が専用エージェント、個人エージェント、承認済みの組織エージェントを指名できるようにします。無効にすると、設定を残して既存のエージェントを一時停止します。",
    },
    "chat.provider": {
      label: "チャットの保存先",
      description: "チャットのメッセージと音声録音の保存先を選択します。auto（既定）では chat.matrix.url が設定済みなら Matrix、それ以外はワークスペースの内蔵データベース（SQLite/PostgreSQL）を使用します。builtin は常に内蔵データベースを使用します。matrix には Matrix ホームサーバー（Tuwunel）が必要です。none はこの組織のチャットを無効にします。",
      options: { "auto": "自動選択", "builtin": "内蔵データベース", "matrix": "Matrix", "none": "チャットを無効にする" },
    },
    "chat.matrix.url": {
      label: "Matrix ホームサーバー（任意）",
      description: "組織の Matrix ホームサーバー（Tuwunel）のアドレスです。ワークスペースのサーバーからのみアクセスできます。空欄の場合は内蔵のチャット機能を使います。chat.matrix.jwtKey と一緒に設定すると、この組織のチャットには Matrix が使われます。",
    },
    "chat.agents.inactiveDays": {
      label: "スペースのメンバーを非アクティブと見なすまでの日数",
      description: "この日数を超えて閲覧も投稿もしないメンバーがいると、エージェントが管理者に確認を提案します。既定は 90 日です。エージェントが自分でメンバーを削除することはありません。",
    },
    "chat.agents.welcomeBatchSeconds": {
      label: "スペースのエージェントが歓迎メッセージをまとめる時間（秒）",
      description: "この秒数内に同じスペースに参加したメンバーを、スペースのルールを含む 1 通のメッセージで歓迎します。既定は 600 秒（10 分）です。",
    },
    "chat.historyDefault": {
      label: "会話履歴の既定値",
      description: "新しいスペースや会話で履歴を既定でオンにするかオフにするかを指定します。",
      options: { "on": "オン", "off": "オフ" },
    },
    "chat.historyDefaultLocked": {
      label: "会話履歴の設定をロック",
      description: "オンにすると、メンバーとスペースの管理者は会話ごとに履歴のオンとオフを切り替えられません。",
    },
    "chat.historyToggleAllowedBy": {
      label: "会話履歴の設定を変更できるユーザー",
      description: "設定がロックされていない場合に会話ごとに履歴を切り替えられるユーザーを指定します。participants はスペースの管理者、個別またはグループ チャットの参加者（ゲストを除く）、組織の管理者、managers はスペースと組織の管理者、admins は組織の管理者のみです。",
      options: { "participants": "参加者", "managers": "マネージャー", "admins": "組織の管理者" },
    },
    "chat.historyOffExpiryHours": {
      label: "履歴オフ時のメッセージの有効期間（時間）",
      description: "履歴がオフの間に送信した通常のメッセージが自動で期限切れになるまでの時間です。1～168 時間で、既定は Google Chat と同じ 24 時間です。",
    },
    "chat.messageExpiryDays": {
      label: "組織のメッセージの自動有効期限（日数）",
      description: "組織のチャット メッセージが保持ポリシーにより自動失効するまでの日数です。0 で無効になります。有効な法的保全措置や保持ルールの対象は常に削除から保護されます。",
    },
    "chat.emojiUploads": {
      label: "メンバーによる絵文字のアップロードを許可",
      description: "メンバーは組織で使うチャットのカスタム絵文字をアップロードできます。管理者は常にアップロードできます。",
    },
    "chat.emojiReview": {
      label: "メンバーがアップロードした絵文字を審査",
      description: "メンバーが新しくアップロードした絵文字をメッセージやリアクションで使うには、管理者の承認が必要です。",
    },
    "chat.autoAcceptInvitations": {
      label: "チャットへの招待を自動承諾",
      description: "オンにすると、招待された組織のメンバーは内部のスペースや個別の会話に自動で参加します。オフの場合、招待は本人が承諾または辞退するまで保留されます。",
    },
    "chat.externalMessaging": {
      label: "外部とのメッセージ ポリシー",
      description: "外部ゲストとの個別およびグループの会話を制御します。off はすべて禁止、trusted_domains は信頼できるパートナーのドメインのゲストのみ、anyone は参加が承認されたすべてのゲストを許可します。",
      options: { "off": "オフ", "trusted_domains": "信頼できるドメインのみ", "anyone": "全員" },
    },
    "chat.externalSpaces": {
      label: "外部スペースのポリシー",
      description: "off は外部スペースの作成と外部メンバーの追加を禁止します。trusted_domains は信頼できるパートナーのドメインのゲストのみ、anyone は参加が承認されたすべてのゲストを許可します。",
      options: { "off": "オフ", "trusted_domains": "信頼できるドメインのみ", "anyone": "全員" },
    },
    "chat.fileSharing": {
      label: "会話でのファイル共有制限",
      description: "会話でのドライブのファイルの添付、アップロード、アクセス権の付与を制御します。all はすべての会話で許可、internal_only は外部メンバーを含む会話で禁止、off はすべての会話で共有を禁止します。",
      options: { "off": "オフ", "internal_only": "内部の会話のみ", "all": "すべての会話" },
    },
    "chat.externalFileSharing": {
      label: "外部との会話でファイル共有を許可",
      description: "オフの場合、外部メンバーを含む会話やゲストを許可する会話では、ファイルの添付、アップロード、アクセス権の付与ができません。",
    },
    "chat.thirdPartyApps": {
      label: "サードパーティ製チャットアプリ",
      description: "スペースと会話の外部アプリとコネクタを制御します。allowed は identity.appAccess に従い承認済みのアプリを、trusted_only は管理者が信頼するアプリのみを許可します。off はすべて無効にします。",
      options: { "off": "オフ", "trusted_only": "信頼できるアプリのみ", "allowed": "許可" },
    },
    "chat.thirdPartyApps.allowlist": {
      label: "信頼できるサードパーティ製チャットアプリ",
      description: "chat.thirdPartyApps が trusted_only の場合にチャットで明示的に許可するコネクタとサードパーティ製アプリの ID 一覧です。",
    },
    "chat.messageTakeBack": {
      label: "送信済みメッセージの取り消し方法",
      description: "remove（既定）では送信者はいつでもメッセージを削除できます。recall では期限内に限り送信を取り消せます。取り消しの通知は残ります。",
      options: { "remove": "メッセージを削除", "recall": "期限付きで送信を取り消す" },
    },
    "chat.recallWindowMinutes": {
      label: "送信取り消しの制限時間（分）",
      description: "取り消しモードで送信者が送信を取り消せる時間です。送信から 2～10080 分で、既定は 1440 分（24 時間）です。",
    },
    "chat.recallReedit": {
      label: "送信取り消し後の再編集を許可",
      description: "テキスト メッセージの送信を取り消した直後の短い間、送信者が元の本文を入力欄に戻して編集できるようにします。",
    },
    "chat.recallReeditMinutes": {
      label: "送信取り消し後の再編集の制限時間（分）",
      description: "送信取り消し後にアプリで本文を再編集できる時間です。1～60 分で、既定は 5 分です。",
    },
    "chat.messageEditEnabled": {
      label: "送信者によるメッセージの編集を許可",
      description: "送信後に自分の通常のメッセージを編集できます。既定はオンです。",
    },
    "chat.messageEditWindowMinutes": {
      label: "メッセージ編集の制限時間（分）",
      description: "送信後に自分の通常のメッセージを編集できる時間です。0 で無制限、最大 10080 分（7 日間）です。",
    },
    "chat.messageDeleteEnabled": {
      label: "送信者によるメッセージの削除を許可",
      description: "送信後に自分の通常のメッセージを削除できます。既定はオンです。スペースと組織の管理者には時間制限がありません。",
    },
    "chat.messageDeleteWindowMinutes": {
      label: "メッセージ削除の制限時間（分）",
      description: "送信後に自分の通常のメッセージを削除できる時間です。0 で無制限、最大 10080 分（7 日間）です。スペースと組織の管理者には時間制限がありません。",
    },
    "chat.ephemeral.enabled": {
      label: "メッセージの消える会話",
      description: "通常の個別チャットとは別に、メッセージが消える 1 対 1 のプレーンテキストの会話を開始できます。既定はオフです。",
    },
    "chat.ephemeral.minReadSeconds": {
      label: "既読後に消えるまでの最短時間（秒）",
      description: "メッセージの消える会話で既読後に消えるまでの最短時間です。5～604800 秒で、既定は 5 秒です。",
    },
    "chat.ephemeral.maxReadSeconds": {
      label: "既読後に消えるまでの最長時間（秒）",
      description: "メッセージの消える会話で既読後に消えるまでの最長時間です。5～2592000 秒で、既定は 604800 秒（7 日間）です。",
    },
    "chat.ephemeral.defaultReadSeconds": {
      label: "既読後に消えるまでの既定時間（秒）",
      description: "メッセージの消える会話を開始するときに提示される既読後の消去時間です。5～2592000 秒で、既定は 30 秒です。",
    },
    "chat.ephemeral.minUnreadSeconds": {
      label: "未読メッセージの最短保持時間（秒）",
      description: "メッセージの消える会話で設定できる未読メッセージの最短保持時間です。60～2592000 秒で、既定は 300 秒（5 分）です。",
    },
    "chat.ephemeral.maxUnreadSeconds": {
      label: "未読メッセージの最長保持時間（秒）",
      description: "メッセージの消える会話で設定できる未読メッセージの最長保持時間です。60～2592000 秒で、既定は 604800 秒（7 日間）です。",
    },
    "chat.ephemeral.defaultUnreadSeconds": {
      label: "未読メッセージの既定保持時間（秒）",
      description: "メッセージの消える会話を開始するときに提示される未読メッセージの保持時間です。60～2592000 秒で、既定は 86400 秒（24 時間）です。",
    },
    "chat.linkCards.workspace": {
      label: "ワークスペースのリンクカード",
      description: "チャット内で認識したワークスペースのファイルやリソースのリンクを、権限を確認したうえでカードとして表示します。",
    },
    "chat.readReceipts": {
      label: "開封確認",
      description: "開封確認を送信するかどうかを各ユーザーが選ぶか、組織全体でオンまたはオフに固定します。",
      options: { "personal": "各ユーザーが選択", "on": "常にオン", "off": "常にオフ" },
    },
    "chat.linkPreviews.outside": {
      label: "外部リンクのプレビュー",
      description: "サーバーが送信者のために外部 https リンクのプレビューを取得し、画像をワークスペースのオブジェクト ストレージに保存します。閲覧者は外部サイトに直接接続しません。",
    },
    "chat.linkPreviews.withGuests": {
      label: "ゲストが参加する会話での外部リンクのプレビュー",
      description: "オフの場合、ゲストや外部メンバーが参加する会話では外部リンクのプレビューを生成しません。",
    },
    "chat.linkPreviews.blockedDomains": {
      label: "リンクのプレビューを禁止するドメイン",
      description: "チャット サーバーはこれらのドメインとそのサブドメインから外部リンクのプレビューを取得しません。",
    },
    "chat.linkPreviews.allowedDomains": {
      label: "リンクのプレビューを許可するドメイン",
      description: "外部リンクのプレビューを許可するドメインの一覧です（任意）。空欄の場合、ブロックされていないすべての公開 https ドメインを許可します。",
    },
    "chat.screenshots.enabled": {
      label: "メッセージ作成欄でのスクリーンショット",
      description: "作成欄でタブ、ウィンドウ、画面のスクリーンショットを撮り、切り抜きや注釈を加えてメッセージに添付できます。貼り付けた画像と同じく送信者のドライブに保存されます。既定では有効です。Google Chat にはない、一般的なチャットツールにならったボタンです。",
    },
    "chat.screenRecording.enabled": {
      label: "メッセージ作成欄での画面録画",
      description: "作成欄でタブ、ウィンドウ、画面を録画し、必要に応じて自分の音声も入れてメッセージに添付できます。通話中は使えません。会議の録画機能は参加者全員に通知します。既定では有効です。",
    },
    "chat.screenRecording.maxSeconds": {
      label: "画面録画の最長時間（秒）",
      description: "作成欄での画面録画の上限を 10～1800 秒で指定します。既定は Google Chat の録画メッセージと同じ 180 秒（3 分）で、上限は Google Vids の画面録画と同じ 30 分です。",
    },
    "chat.videoMessages.enabled": {
      label: "動画メッセージ",
      description: "作成欄の録画メニューに動画メッセージを表示します。カメラとマイクで録画し、再生して撮り直すか送信できます。動画は他のアップロードと同様に送信者のドライブに保存されます。Google Chat と同様に既定で有効です。",
    },
    "chat.videoMessage.maxSeconds": {
      label: "動画メッセージの最長時間（秒）",
      description: "動画メッセージの上限を 10～180 秒で指定します。既定値と上限は Google Chat と同じ 3 分です。",
    },
    "chat.linkPreviews.cacheMinutes": {
      label: "外部リンクのプレビューのキャッシュ期間（分）",
      description: "取得した外部リンクのプレビューを組織ごとにキャッシュする時間です。0 で無効になり、既定は 60 分です。",
    },
    "chat.linkPreviews.personal": {
      label: "自分が送信する外部リンクをプレビュー",
      description: "この個人設定をオフにすると、送信する外部 https リンクはプレビューカードのない通常のリンクのままになります。",
    },
    "chat.notificationPauseMinutes": {
      label: "チャットの通知を一時停止する時間",
      description: "すべてのチャット通知を一時停止するときに選べる時間の候補を分単位で指定します。",
    },
    "chat.quickReactions": {
      label: "クイック リアクション",
      description: "メッセージにカーソルを合わせると、最近使った絵文字が 3 個表示されます。3 個に満たない場合は既定の絵文字で補います。",
    },
    "chat.matrix.jwtKey": {
      label: "メッセージサーバーの鍵",
      description: "メッセージサーバーがワークスペースのログインを確認するための [global.jwt] の鍵です。ユーザーがこのサーバーに直接ログインする必要はありません。",
    },
    "chat.matrix.jwtIssuer": {
      label: "ログインの発行者",
      description: "メッセージサーバーがワークスペースのログイン情報に求める発行者です。[global.jwt] の issuer に対応します。",
    },
    "chat.matrix.jwtAudience": {
      label: "ログインの対象者",
      description: "メッセージサーバーがワークスペースのログイン情報に求める対象者です。[global.jwt] の audience に対応します。",
    },
    "chat.guests.allowed": {
      label: "ゲストのチャット利用",
      description: "既定では有効です。無効にすると、すべてのゲストが直ちにチャットを利用できなくなります。メンバーの既存の会話は保持されます。Google Workspace の外部チャットと同じ既定値です。",
    },
    "chat.guests.whoMayAdd": {
      label: "ゲストを追加できる人",
      description: "ゲストを許可するスペースで、ゲストの追加を禁止するか、管理者のみに許可するか、全メンバーに許可するかを選択します。既定では全メンバーに許可します。",
      options: { "none": "追加を禁止", "managers": "管理者のみ", "members": "すべてのメンバー" },
    },
    "chat.guests.domains": {
      label: "ゲストのドメイン",
      description: "追加できるゲストのメールドメインです（例：partner.example）。空欄の場合は組織が許可するすべてのゲストドメインが対象です。",
    },
    "chat.guests.directMessages": {
      label: "ゲストによるダイレクトメッセージの開始",
      description: "ゲストが組織のメンバーとダイレクトメッセージを開始できるようにします。",
    },
    "chat.guests.createSpaces": {
      label: "ゲストによるスペース作成",
      description: "ゲストによる自分のスペースの作成を許可します。既定では無効です。",
    },
    "chat.guests.fileRole": {
      label: "共有ファイルに対するゲストの権限の上限",
      description: "会話にファイルを共有したときに、その会話のゲストに付与できる最も高い権限です。",
      options: { "viewer": "閲覧者", "commenter": "閲覧者（コメント可）", "editor": "編集者" },
    },
    "chat.history.mode": {
      label: "新規メンバーに表示する履歴",
      description: "グループの会話やスペースに追加されたメンバーに表示する履歴です。既定ではすべてのメッセージを表示します。ロックされていない場合、追加した人が範囲を変更できます。",
      options: { "none": "表示しない", "last": "最近のメッセージ", "all": "すべてのメッセージ" },
    },
    "chat.history.count": {
      label: "新規メンバーに表示する過去のメッセージ数",
      description: "「最近のメッセージ」を選択したときに新規メンバーに表示する過去のメッセージの既定の件数です。",
    },
    "chat.history.maxCount": {
      label: "新規メンバーに表示する過去のメッセージ数の上限",
      description: "「最近のメッセージ」を選択したときに新規メンバーに表示できる過去のメッセージの最大件数です。",
    },
    "chat.history.locked": {
      label: "新規メンバーの履歴設定をロック",
      description: "有効にすると、メンバーを追加する際にここで設定した範囲が適用され、変更できません。",
    },
    "chat.history.guestMode": {
      label: "ゲストに表示する履歴",
      description: "ゲストがスペースへの参加後に閲覧できる過去のメッセージの範囲です。既定では表示しません。",
      options: { "none": "表示しない", "last": "最近のメッセージ", "all": "すべてのメッセージ" },
    },
    "chat.history.guestCount": {
      label: "ゲストに表示する過去のメッセージ数",
      description: "「最近のメッセージ」を選択したときにゲストに表示する過去のメッセージの既定の件数です。",
    },
    "chat.history.guestMaxCount": {
      label: "ゲストに表示する過去のメッセージ数の上限",
      description: "ゲストを追加するときに表示できる過去のメッセージの最大件数です。",
    },
    "chat.history.guestLocked": {
      label: "ゲストの履歴設定をロック",
      description: "有効にすると、ゲストを追加する際にここで設定した範囲が適用され、変更できません。",
    },
    "chat.retention.directDays": {
      label: "ダイレクトメッセージとグループの会話の保存日数",
      description: "保存期間を過ぎたメッセージは全員の履歴から削除されます。0 にすると無期限に保存されます。Google Workspace も既定で無期限に保存します。",
    },
    "chat.retention.spaceDays": {
      label: "スペースのメッセージの保存日数",
      description: "保存期間を過ぎたスペースのメッセージは全員の履歴から削除されます。0 にすると無期限に保存されます。Google Workspace も既定で無期限に保存します。",
    },
    "chat.messages.perMinute": {
      label: "1 分あたりのメッセージ数",
      description: "1 人が 1 分間に送信できるメッセージ数です。既定は 60 件です。Google Chat API のスペースごとの 1 分あたりの書き込み上限と同じです。",
    },
    "chat.forward.outsideScope": {
      label: "外部に転送できる会話",
      description: "外部への転送をすべての会話で許可するか、選択した部門に明示的に関連付けたグループの会話とスペースに限るか、すべて禁止します。",
      options: { "none": "転送禁止", "groups": "指定した部門の会話", "all": "すべての会話" },
    },
    "chat.forward.allowedDepartments": {
      label: "外部への転送を許可する部門",
      description: "組織のグループ ID を入力します。部門を限定する場合、これらのグループに明示的に関連付けた会話からのみ外部へ転送できます。空欄ではすべて禁止します。",
    },
    "chat.forward.roomsWithGuests": {
      label: "ゲストがいる会話から外部への転送を許可",
      description: "無効にすると、ゲストがいる会話からはメンバーも外部に転送できません。ゲスト自身は常に外部への転送が禁止されます。",
    },
    "chat.forward.allowedDestinations": {
      label: "会話ごとに許可する外部の転送先",
      description: "各項目は転送元 ID と転送先 ID の 2 つの文字列からなる JSON 配列です。空欄ではすべて禁止します。* は対象者ポリシーで許可された設定済みの全転送先を表します。",
    },
    "chat.forward.copyTargets": {
      label: "ファイルのコピーを受信できる外部の転送先",
      description: "許可するワークスペースの転送先 ID を入力します。* は設定済みの全転送先を表します。空欄の場合は保護されたドライブのリンクのみ転送します。",
    },
    "chat.forward.maxCopyBytes": {
      label: "転送するファイルのコピーの最大サイズ（バイト）",
      description: "正の値を指定すると上限内のファイルのコピーを選択した宛先に転送できます。0 の場合はリンクのみ転送します。",
    },
    "chat.voiceMessages": {
      label: "音声メッセージ",
      description: "音声メッセージの送信を許可します。録音はメッセージと一緒に保存され、chat.voiceMessage に音声モデルを選ぶと文字起こしが本文になります。音声入力は chat.voice で別途設定します。既定では有効です。",
    },
    "chat.agents.managedMode": {
      label: "スペースのエージェントの管理モード",
      description: "スペースの管理者が管理モードを有効にし、メンションがなくてもエージェントが回答や作業を行えるようにします。無効の場合、メンバーからメンションされたときのみ動作します。",
    },
    "chat.agents.waitSeconds": {
      label: "エージェントが自発的に回答するまでの待ち時間（秒）",
      description: "管理モードでは、エージェントはメンバーからの回答を待ってから自分で返信します。",
    },
    "chat.agents.perHour": {
      label: "エージェントの自発的な投稿数の上限（1 時間）",
      description: "エージェントがメンションなしで同じスペースに 1 時間に投稿できる件数です。上限に達すると自発的な投稿を停止し、指名者と管理者に通知します。",
    },
    "chat.agents.perDay": {
      label: "エージェントの自発的な投稿数の上限（1 日）",
      description: "エージェントがメンションなしで同じスペースに 1 日に投稿できる件数です。",
    },
    "chat.agents.perThread": {
      label: "スレッドごとのエージェントの自発的な返信数の上限",
      description: "誰かが再び書き込むまでに、エージェントが同じスレッドで自発的に返信できる回数です。",
    },
    "chat.agents.digestTime": {
      label: "スペースのダイジェスト作成時刻",
      description: "日次または週次のダイジェストを作成する時刻を、組織のタイムゾーンで HH:MM 形式で入力します。",
    },
    "chat.agents.digestWeekday": {
      label: "スペースの週次ダイジェスト作成曜日",
      description: "月曜日は 1、日曜日は 7 です。既定は週の最初の営業日です。",
    },
    "chat.agents.quietDays": {
      label: "返信なしでスレッドが終了するまでの日数",
      description: "長いスレッドでこの日数だけ返信がないと終了と見なし、管理モードのエージェントが結論を投稿します。",
    },
    "chat.agents.quietReplies": {
      label: "スレッドの自動終了に必要な返信数",
      description: "この件数以上の返信があるスレッドのみ、長期間返信がないと自動的に終了します。",
    },
    "chat.agents.todoWeeklyTime": {
      label: "スペースの週次タスクリストの投稿時刻",
      description: "エージェントが未完了タスクの週次リストを投稿する時刻を、組織のタイムゾーンで HH:MM 形式で入力します。",
    },
    "chat.agents.todoWeeklyWeekday": {
      label: "スペースの週次タスクリストの投稿曜日",
      description: "月曜日は 1、日曜日は 7 です。既定は週の最初の営業日です。",
    },
    "chat.agents.todoDueDayTime": {
      label: "タスクの期限当日のリマインダー時刻",
      description: "スペースのタスクに期限日だけを指定した場合の当日の通知時刻を、組織のタイムゾーンで HH:MM 形式で入力します。",
    },
    "chat.notifications.text": {
      label: "通知にメッセージ本文を表示",
      description: "オフにすると送信者と会話のみを表示します。スマートフォンへのプッシュ通知には設定にかかわらず本文は含まれません。",
    },
  },
  "ko-KR": {
    "chat.agents.allowed": {
      label: "스페이스 에이전트",
      description: "스페이스 관리자가 전용, 개인 또는 승인된 조직 에이전트를 지정할 수 있습니다. 끄면 기존 에이전트가 일시중지되고 설정은 유지됩니다.",
    },
    "chat.provider": {
      label: "채팅 저장소 백엔드",
      description: "채팅 메시지와 음성 녹음의 저장 위치를 선택합니다. auto(기본값)는 chat.matrix.url이 설정된 경우 Matrix를, 그 외에는 워크스페이스 내장 데이터베이스(SQLite/PostgreSQL)를 사용합니다. builtin은 항상 내장 데이터베이스를 사용합니다. matrix에는 Matrix 홈 서버(Tuwunel)가 필요합니다. none은 이 조직의 채팅을 사용 중지합니다.",
      options: { "auto": "자동 선택", "builtin": "내장 데이터베이스", "matrix": "Matrix", "none": "채팅 사용 중지" },
    },
    "chat.matrix.url": {
      label: "Matrix 홈 서버(선택사항)",
      description: "워크스페이스 서버에서만 접근할 수 있는 조직의 Matrix 홈 서버(Tuwunel) 주소입니다. 비워 두면 내장 채팅 백엔드를 사용합니다. chat.matrix.jwtKey와 함께 설정하면 이 조직의 채팅에 Matrix가 사용됩니다.",
    },
    "chat.agents.inactiveDays": {
      label: "스페이스 구성원을 비활성으로 간주하는 일수",
      description: "이 기간 동안 읽거나 게시한 메시지가 없는 구성원은 에이전트가 관리자에게 검토를 제안합니다. 기본값은 90일입니다. 에이전트가 직접 구성원을 삭제하지는 않습니다.",
    },
    "chat.agents.welcomeBatchSeconds": {
      label: "스페이스 에이전트가 환영 메시지를 묶는 시간(초)",
      description: "이 시간 안에 같은 스페이스에 참여한 구성원에게 스페이스 규칙을 담은 환영 메시지 하나를 보냅니다. 기본값은 600초(10분)입니다.",
    },
    "chat.historyDefault": {
      label: "기본 대화 기록 설정",
      description: "새 스페이스와 대화에서 기록을 기본적으로 켤지 끌지 설정합니다.",
      options: { "on": "켜기", "off": "끄기" },
    },
    "chat.historyDefaultLocked": {
      label: "대화 기록 설정 잠금",
      description: "켜면 구성원과 스페이스 관리자가 개별 대화의 기록을 켜거나 끌 수 없습니다.",
    },
    "chat.historyToggleAllowedBy": {
      label: "대화 기록 설정을 변경할 수 있는 사용자",
      description: "설정이 잠겨 있지 않을 때 대화별로 기록을 켜거나 끌 수 있는 사용자입니다. participants는 스페이스 관리자, 게스트가 아닌 개인 또는 그룹 대화 참여자와 조직 관리자, managers는 스페이스와 조직 관리자, admins는 조직 관리자만 허용합니다.",
      options: { "participants": "참여자", "managers": "매니저", "admins": "조직 관리자" },
    },
    "chat.historyOffExpiryHours": {
      label: "기록을 끈 동안의 메시지 만료 시간",
      description: "기록을 끈 동안 보낸 일반 메시지가 자동으로 만료되기까지의 시간입니다. 1~168시간으로 설정하며 기본값은 Google Chat과 같은 24시간입니다.",
    },
    "chat.messageExpiryDays": {
      label: "조직 메시지 자동 만료 기간(일)",
      description: "보관 정책에 따라 조직의 채팅 메시지가 자동으로 만료되기까지의 일수입니다. 0은 자동 만료를 끕니다. 유효한 법적 보존 조치와 보관 규칙이 적용되는 메시지는 항상 삭제되지 않도록 보호됩니다.",
    },
    "chat.emojiUploads": {
      label: "구성원의 이모티콘 업로드 허용",
      description: "구성원이 조직에서 사용할 맞춤 채팅 이모티콘을 업로드할 수 있습니다. 관리자는 언제든지 업로드할 수 있습니다.",
    },
    "chat.emojiReview": {
      label: "구성원이 업로드한 이모티콘 검토",
      description: "구성원이 새로 업로드한 이모티콘을 메시지나 반응에 사용하려면 관리자 승인이 필요합니다.",
    },
    "chat.autoAcceptInvitations": {
      label: "채팅 초대 자동 수락",
      description: "켜면 초대받은 조직 구성원이 내부 스페이스나 개인 대화에 자동으로 참여합니다. 끄면 구성원이 직접 수락하거나 거절할 때까지 초대가 대기열에 남습니다.",
    },
    "chat.externalMessaging": {
      label: "외부 메시지 정책",
      description: "외부 게스트와의 개인 및 그룹 대화를 제어합니다. off는 모두 차단하고 trusted_domains는 신뢰할 수 있는 파트너 도메인의 게스트만, anyone은 가입이 승인된 모든 게스트를 허용합니다.",
      options: { "off": "끄기", "trusted_domains": "신뢰할 수 있는 도메인만", "anyone": "모든 사용자" },
    },
    "chat.externalSpaces": {
      label: "외부 스페이스 정책",
      description: "off는 외부 스페이스 생성과 외부 구성원 추가를 차단합니다. trusted_domains는 신뢰할 수 있는 파트너 도메인의 게스트만, anyone은 가입이 승인된 모든 게스트를 허용합니다.",
      options: { "off": "끄기", "trusted_domains": "신뢰할 수 있는 도메인만", "anyone": "모든 사용자" },
    },
    "chat.fileSharing": {
      label: "대화에서 파일 공유 제한",
      description: "대화에서 드라이브 파일 첨부, 업로드, 액세스 권한 부여를 제어합니다. all은 모든 대화에서 허용하고 internal_only는 외부 구성원이 있는 대화에서, off는 모든 대화에서 공유를 차단합니다.",
      options: { "off": "끄기", "internal_only": "내부 대화만", "all": "모든 대화" },
    },
    "chat.externalFileSharing": {
      label: "외부 대화에서 파일 공유 허용",
      description: "끄면 외부 구성원이 있거나 게스트를 허용하는 대화에서 파일을 첨부하거나 업로드하거나 액세스 권한을 부여할 수 없습니다.",
    },
    "chat.thirdPartyApps": {
      label: "서드 파티 채팅 앱",
      description: "스페이스와 대화의 서드 파티 앱과 커넥터를 제어합니다. allowed는 identity.appAccess에 따라 승인된 앱을, trusted_only는 관리자가 신뢰하는 앱만 허용합니다. off는 모두 사용 중지합니다.",
      options: { "off": "끄기", "trusted_only": "신뢰할 수 있는 앱만", "allowed": "허용" },
    },
    "chat.thirdPartyApps.allowlist": {
      label: "신뢰할 수 있는 서드 파티 채팅 앱",
      description: "chat.thirdPartyApps가 trusted_only일 때 채팅에서 명시적으로 허용하는 커넥터와 서드 파티 앱의 ID 목록입니다.",
    },
    "chat.messageTakeBack": {
      label: "메시지 회수 방식",
      description: "remove(기본값)는 보낸 사람이 시간 제한 없이 메시지를 삭제할 수 있습니다. recall은 기한 내에만 회수할 수 있고 회수 안내가 남습니다.",
      options: { "remove": "메시지 삭제", "recall": "시간 제한 내 회수" },
    },
    "chat.recallWindowMinutes": {
      label: "메시지 회수 제한 시간(분)",
      description: "회수 모드에서 발송 후 메시지를 회수할 수 있는 시간입니다. 2~10080분이며 기본값은 1440분(24시간)입니다.",
    },
    "chat.recallReedit": {
      label: "회수한 메시지 다시 수정 허용",
      description: "문자 메시지를 회수한 직후 잠시 동안 보낸 사람이 원문을 입력란에 복원하여 다시 수정할 수 있습니다.",
    },
    "chat.recallReeditMinutes": {
      label: "회수 후 재수정 제한 시간(분)",
      description: "메시지 회수 후 앱에서 다시 수정할 수 있는 시간입니다. 1~60분이며 기본값은 5분입니다.",
    },
    "chat.messageEditEnabled": {
      label: "보낸 메시지 수정 허용",
      description: "자신이 보낸 일반 메시지를 수정할 수 있습니다. 기본적으로 켜져 있습니다.",
    },
    "chat.messageEditWindowMinutes": {
      label: "메시지 수정 제한 시간(분)",
      description: "보낸 일반 메시지를 수정할 수 있는 시간입니다. 0은 무제한이며 최대 10080분(7일)입니다.",
    },
    "chat.messageDeleteEnabled": {
      label: "보낸 메시지 삭제 허용",
      description: "자신이 보낸 일반 메시지를 삭제할 수 있습니다. 기본적으로 켜져 있습니다. 스페이스와 조직 관리자는 시간 제한이 없습니다.",
    },
    "chat.messageDeleteWindowMinutes": {
      label: "메시지 삭제 제한 시간(분)",
      description: "보낸 일반 메시지를 삭제할 수 있는 시간입니다. 0은 무제한이며 최대 10080분(7일)입니다. 스페이스와 조직 관리자는 시간 제한이 없습니다.",
    },
    "chat.ephemeral.enabled": {
      label: "메시지가 사라지는 대화",
      description: "일반 개인 대화와 별도로 메시지가 사라지는 일대일 일반 텍스트 대화를 시작할 수 있습니다. 기본적으로 꺼져 있습니다.",
    },
    "chat.ephemeral.minReadSeconds": {
      label: "읽은 후 자동 삭제까지 최소 시간(초)",
      description: "메시지가 사라지는 대화에서 읽은 후 자동 삭제까지 설정 가능한 최소 시간입니다. 5~604800초이며 기본값은 5초입니다.",
    },
    "chat.ephemeral.maxReadSeconds": {
      label: "읽은 후 자동 삭제까지 최대 시간(초)",
      description: "메시지가 사라지는 대화에서 읽은 후 자동 삭제까지 설정 가능한 최대 시간입니다. 5~2592000초이며 기본값은 604800초(7일)입니다.",
    },
    "chat.ephemeral.defaultReadSeconds": {
      label: "읽은 후 자동 삭제까지 기본 시간(초)",
      description: "메시지가 사라지는 새 대화에서 읽은 후 자동 삭제까지 제안되는 시간입니다. 5~2592000초이며 기본값은 30초입니다.",
    },
    "chat.ephemeral.minUnreadSeconds": {
      label: "읽지 않은 메시지 최소 보관 시간(초)",
      description: "메시지가 사라지는 대화에서 읽지 않은 메시지에 설정 가능한 최소 보관 시간입니다. 60~2592000초이며 기본값은 300초(5분)입니다.",
    },
    "chat.ephemeral.maxUnreadSeconds": {
      label: "읽지 않은 메시지 최대 보관 시간(초)",
      description: "메시지가 사라지는 대화에서 읽지 않은 메시지에 설정 가능한 최대 보관 시간입니다. 60~2592000초이며 기본값은 604800초(7일)입니다.",
    },
    "chat.ephemeral.defaultUnreadSeconds": {
      label: "읽지 않은 메시지 기본 보관 시간(초)",
      description: "메시지가 사라지는 새 대화에서 읽지 않은 메시지에 제안되는 보관 시간입니다. 60~2592000초이며 기본값은 86400초(24시간)입니다.",
    },
    "chat.linkCards.workspace": {
      label: "워크스페이스 링크 카드",
      description: "채팅에서 인식한 워크스페이스 파일과 리소스 링크를 권한 확인 후 카드로 표시합니다.",
    },
    "chat.readReceipts": {
      label: "읽음 확인",
      description: "읽음 확인 전송 여부를 각 사용자가 선택하도록 하거나 조직 전체에서 항상 켜거나 끕니다.",
      options: { "personal": "개인이 선택", "on": "항상 켜기", "off": "항상 끄기" },
    },
    "chat.linkPreviews.outside": {
      label: "외부 링크 미리보기",
      description: "서버가 발신자를 위해 외부 https 링크의 미리보기 카드를 가져오고 이미지를 워크스페이스 객체 저장소에 보관하므로 읽는 사람은 외부 사이트에 직접 연결하지 않습니다.",
    },
    "chat.linkPreviews.withGuests": {
      label: "게스트가 있는 대화의 외부 링크 미리보기",
      description: "끄면 게스트나 외부 구성원이 있는 대화에서 외부 링크 미리보기를 만들지 않습니다.",
    },
    "chat.linkPreviews.blockedDomains": {
      label: "링크 미리보기가 차단된 도메인",
      description: "채팅 서버가 외부 링크 미리보기를 가져오지 않는 도메인과 하위 도메인입니다.",
    },
    "chat.linkPreviews.allowedDomains": {
      label: "링크 미리보기가 허용된 도메인",
      description: "외부 링크 미리보기를 허용할 도메인 목록입니다(선택 사항). 비워 두면 차단되지 않은 모든 공개 https 도메인을 허용합니다.",
    },
    "chat.screenshots.enabled": {
      label: "메시지 작성창에서 스크린샷 찍기",
      description: "작성창에서 탭, 창 또는 화면을 캡처한 뒤 자르거나 주석을 달아 메시지에 추가할 수 있습니다. 붙여넣은 이미지처럼 보낸 사람의 드라이브에 저장됩니다. 기본적으로 사용 설정됩니다. Google Chat에는 없는 버튼으로 다른 채팅 도구의 익숙한 방식을 따릅니다.",
    },
    "chat.screenRecording.enabled": {
      label: "메시지 작성창에서 화면 녹화",
      description: "작성창에서 탭, 창 또는 화면을 녹화해 메시지에 추가할 수 있으며 내 음성도 함께 녹음할 수 있습니다. 통화 중에는 이 기능을 사용할 수 없으며 회의 자체 녹화 기능은 모든 참여자에게 알립니다. 기본적으로 사용 설정됩니다.",
    },
    "chat.screenRecording.maxSeconds": {
      label: "최대 화면 녹화 시간(초)",
      description: "작성창의 최대 화면 녹화 시간을 10~1800초로 설정합니다. 기본값은 Google Chat의 녹화 메시지와 같은 180초(3분)이고 상한은 Google Vids 화면 녹화와 같은 30분입니다.",
    },
    "chat.videoMessages.enabled": {
      label: "동영상 메시지",
      description: "작성창의 녹화 메뉴에서 동영상 메시지를 제공합니다. 카메라와 마이크로 녹화하고 확인한 뒤 다시 녹화하거나 보낼 수 있습니다. 동영상은 다른 업로드 파일처럼 보낸 사람의 드라이브에 저장됩니다. Google Chat과 마찬가지로 기본적으로 사용 설정됩니다.",
    },
    "chat.videoMessage.maxSeconds": {
      label: "동영상 메시지 최대 길이(초)",
      description: "동영상 메시지의 최대 길이를 10~180초로 설정합니다. 기본값과 상한은 Google Chat과 같은 3분입니다.",
    },
    "chat.linkPreviews.cacheMinutes": {
      label: "외부 링크 미리보기 캐시 시간(분)",
      description: "조직별로 가져온 외부 링크 미리보기를 캐시하는 시간입니다. 0은 캐시를 끄며 기본값은 60분입니다.",
    },
    "chat.linkPreviews.personal": {
      label: "내가 보내는 외부 링크 미리보기",
      description: "이 개인 설정을 끄면 내가 보낸 외부 https 링크가 미리보기 카드 없이 일반 링크로 표시됩니다.",
    },
    "chat.notificationPauseMinutes": {
      label: "채팅 방해 금지 시간",
      description: "모든 채팅 알림을 일시중지할 때 선택할 수 있는 사전 설정 시간(분)입니다.",
    },
    "chat.quickReactions": {
      label: "빠른 반응 이모티콘",
      description: "메시지에 마우스를 올리면 도구 모음에 최근에 사용한 이모티콘 3개가 표시됩니다. 3개 미만이면 기본 이모티콘으로 채웁니다.",
    },
    "chat.matrix.jwtKey": {
      label: "메시지 서버 키",
      description: "메시지 서버가 워크스페이스 로그인을 확인하는 데 사용하는 [global.jwt] 키입니다. 사용자가 메시지 서버에 직접 로그인할 필요는 없습니다.",
    },
    "chat.matrix.jwtIssuer": {
      label: "로그인 발급자",
      description: "메시지 서버가 워크스페이스 로그인 정보에 요구하는 발급자입니다. [global.jwt]의 issuer에 해당합니다.",
    },
    "chat.matrix.jwtAudience": {
      label: "로그인 대상",
      description: "메시지 서버가 워크스페이스 로그인 정보에 요구하는 대상입니다. [global.jwt]의 audience에 해당합니다.",
    },
    "chat.guests.allowed": {
      label: "게스트의 채팅 사용",
      description: "기본적으로 사용 설정됩니다. 끄면 모든 게스트가 즉시 채팅을 사용할 수 없게 됩니다. 구성원의 기존 대화는 유지됩니다. Google Workspace 외부 채팅의 기본값과 같습니다.",
    },
    "chat.guests.whoMayAdd": {
      label: "게스트를 추가할 수 있는 사용자",
      description: "게스트를 허용하는 스페이스에서 게스트 추가를 금지하거나 관리자만 또는 모든 구성원이 추가하도록 허용합니다. 기본값은 모든 구성원입니다.",
      options: { "none": "추가 금지", "managers": "관리자만", "members": "모든 구성원" },
    },
    "chat.guests.domains": {
      label: "게스트 도메인",
      description: "추가할 수 있는 게스트의 이메일 도메인입니다(예: partner.example). 비워 두면 조직에서 허용한 모든 게스트 도메인을 허용합니다.",
    },
    "chat.guests.directMessages": {
      label: "게스트의 다이렉트 메시지 시작",
      description: "게스트가 조직 구성원과 다이렉트 메시지를 시작할 수 있도록 허용합니다.",
    },
    "chat.guests.createSpaces": {
      label: "게스트의 스페이스 만들기",
      description: "게스트가 자신의 스페이스를 만들도록 허용합니다. 기본적으로 사용 중지됩니다.",
    },
    "chat.guests.fileRole": {
      label: "공유 파일에 대한 게스트의 최대 권한",
      description: "대화에 파일을 공유할 때 참여 중인 게스트에게 부여할 수 있는 최대 권한입니다.",
      options: { "viewer": "뷰어", "commenter": "댓글 작성자", "editor": "편집자" },
    },
    "chat.history.mode": {
      label: "새 구성원에게 표시할 이전 메시지",
      description: "그룹 대화나 스페이스에 추가된 구성원이 볼 수 있는 이전 메시지의 범위입니다. 기본적으로 모든 메시지가 표시됩니다. 잠겨 있지 않으면 구성원을 추가하는 사람이 범위를 변경할 수 있습니다.",
      options: { "none": "표시 안 함", "last": "최근 메시지", "all": "모든 메시지" },
    },
    "chat.history.count": {
      label: "새 구성원에게 표시할 이전 메시지 수",
      description: "‘최근 메시지’를 선택하면 새 구성원에게 기본으로 표시되는 이전 메시지 수입니다.",
    },
    "chat.history.maxCount": {
      label: "새 구성원이 볼 수 있는 이전 메시지 최대 개수",
      description: "‘최근 메시지’를 선택하면 새 구성원에게 표시할 수 있는 이전 메시지의 최대 개수입니다.",
    },
    "chat.history.locked": {
      label: "새 구성원의 이전 메시지 범위 잠금",
      description: "켜면 구성원을 추가할 때 여기에 설정한 범위가 적용되며 다른 범위를 선택할 수 없습니다.",
    },
    "chat.history.guestMode": {
      label: "게스트에게 표시할 이전 메시지",
      description: "게스트가 스페이스에 참여한 후 볼 수 있는 이전 메시지의 범위입니다. 기본적으로 이전 메시지는 표시되지 않습니다.",
      options: { "none": "표시 안 함", "last": "최근 메시지", "all": "모든 메시지" },
    },
    "chat.history.guestCount": {
      label: "게스트에게 표시할 이전 메시지 수",
      description: "‘최근 메시지’를 선택하면 게스트에게 기본으로 표시되는 이전 메시지 수입니다.",
    },
    "chat.history.guestMaxCount": {
      label: "게스트가 볼 수 있는 이전 메시지 최대 개수",
      description: "게스트를 추가할 때 표시할 수 있는 이전 메시지의 최대 개수입니다.",
    },
    "chat.history.guestLocked": {
      label: "게스트의 이전 메시지 범위 잠금",
      description: "켜면 게스트를 추가할 때 여기에 설정한 범위가 적용되며 다른 범위를 선택할 수 없습니다.",
    },
    "chat.retention.directDays": {
      label: "다이렉트 및 그룹 메시지 보관 일수",
      description: "보관 기간이 지난 메시지는 모든 사용자에게서 삭제됩니다. 0으로 설정하면 영구 보관됩니다. Google Workspace도 기본적으로 무기한 보관합니다.",
    },
    "chat.retention.spaceDays": {
      label: "스페이스 메시지 보관 일수",
      description: "보관 기간이 지난 스페이스 메시지는 모든 사용자에게서 삭제됩니다. 0으로 설정하면 영구 보관됩니다. Google Workspace도 기본적으로 무기한 보관합니다.",
    },
    "chat.messages.perMinute": {
      label: "분당 메시지 수",
      description: "한 사람이 1분에 보낼 수 있는 메시지 수입니다. 기본값은 60개입니다. Google Chat API의 스페이스당 분당 쓰기 한도와 같습니다.",
    },
    "chat.forward.outsideScope": {
      label: "외부 전달이 허용된 대화",
      description: "모든 대화에서 외부 전달을 허용하거나, 선택한 부서에 명시적으로 연결된 그룹 대화 및 스페이스에서만 허용하거나, 전면 금지합니다.",
      options: { "none": "전달 금지", "groups": "지정한 부서의 대화", "all": "모든 대화" },
    },
    "chat.forward.allowedDepartments": {
      label: "외부 전달이 허용된 부서",
      description: "조직 그룹 ID를 입력하세요. 선택한 부서만 허용할 때 이 그룹에 명시적으로 연결된 대화에서만 외부 전달이 가능합니다. 비워 두면 모두 금지됩니다.",
    },
    "chat.forward.roomsWithGuests": {
      label: "게스트가 있는 대화의 외부 전달 허용",
      description: "끄면 현재 게스트가 참여 중인 대화에서는 구성원도 외부로 전달할 수 없습니다. 게스트는 항상 외부 전달이 금지됩니다.",
    },
    "chat.forward.allowedDestinations": {
      label: "대화별로 허용된 외부 전달 대상",
      description: "각 항목은 원본 ID와 대상 ID 두 문자열로 구성된 JSON 배열입니다. 비워 두면 모두 금지됩니다. *는 대상 정책에 따라 허용되는 모든 설정된 대상을 뜻합니다.",
    },
    "chat.forward.copyTargets": {
      label: "파일 사본을 받을 수 있는 외부 대상",
      description: "허용할 워크스페이스 대상 ID를 입력하세요. *는 설정된 모든 대상을 뜻합니다. 비워 두면 보호된 드라이브 링크만 전달합니다.",
    },
    "chat.forward.maxCopyBytes": {
      label: "전달할 파일 사본의 최대 크기(바이트)",
      description: "양수를 지정하면 선택한 대상에 한도 이내의 파일 사본을 전달할 수 있습니다. 0이면 링크만 전달합니다.",
    },
    "chat.voiceMessages": {
      label: "음성 메시지",
      description: "음성 메시지 전송을 허용합니다. 녹음은 메시지와 함께 저장되며 chat.voiceMessage에 음성 모델을 선택하면 스크립트가 메시지 본문이 됩니다. 음성 입력은 chat.voice에서 별도로 설정합니다. 기본적으로 사용 설정됩니다.",
    },
    "chat.agents.managedMode": {
      label: "스페이스 에이전트 관리 모드",
      description: "스페이스 관리자가 관리 모드를 켜서 멘션 없이도 에이전트가 답변하고 작업을 수행하도록 허용합니다. 끄면 구성원이 멘션할 때만 작동합니다.",
    },
    "chat.agents.waitSeconds": {
      label: "에이전트의 자발적 답변 전 대기 시간(초)",
      description: "관리 모드에서는 에이전트가 구성원의 답변을 기다린 후 직접 답변합니다.",
    },
    "chat.agents.perHour": {
      label: "에이전트의 시간당 자발적 메시지 한도",
      description: "멘션 없이 같은 스페이스에 시간당 보낼 수 있는 메시지 수입니다. 한도에 도달하면 자발적인 메시지 전송을 멈추고 지정한 사람과 관리자에게 알립니다.",
    },
    "chat.agents.perDay": {
      label: "에이전트의 일일 자발적 메시지 한도",
      description: "멘션 없이 같은 스페이스에 하루 동안 보낼 수 있는 메시지 수입니다.",
    },
    "chat.agents.perThread": {
      label: "스레드별 에이전트의 자발적 답글 한도",
      description: "다른 사람이 다시 메시지를 작성할 때까지 에이전트가 같은 스레드에 자발적으로 답글을 달 수 있는 횟수입니다.",
    },
    "chat.agents.digestTime": {
      label: "스페이스 요약 생성 시간",
      description: "일간 또는 주간 요약 생성 시간을 조직 시간대 기준으로 HH:MM 형식으로 입력하세요.",
    },
    "chat.agents.digestWeekday": {
      label: "스페이스 주간 요약 생성 요일",
      description: "1은 월요일, 7은 일요일입니다. 기본값은 매주 첫 근무일입니다.",
    },
    "chat.agents.quietDays": {
      label: "스레드 자동 종료까지 답글이 없는 일수",
      description: "긴 스레드에 이 기간 동안 답글이 없으면 종료된 것으로 보고 관리 모드의 에이전트가 결론을 게시합니다.",
    },
    "chat.agents.quietReplies": {
      label: "스레드 자동 종료에 필요한 답글 수",
      description: "답글이 이 개수 이상인 스레드만 오랫동안 답글이 없을 때 자동으로 종료됩니다.",
    },
    "chat.agents.todoWeeklyTime": {
      label: "스페이스 주간 할 일 목록 게시 시간",
      description: "에이전트가 미완료 할 일의 주간 목록을 게시할 시간을 조직 시간대 기준으로 HH:MM 형식으로 입력하세요.",
    },
    "chat.agents.todoWeeklyWeekday": {
      label: "스페이스 주간 할 일 목록 게시 요일",
      description: "1은 월요일, 7은 일요일입니다. 기본값은 매주 첫 근무일입니다.",
    },
    "chat.agents.todoDueDayTime": {
      label: "할 일 마감일 당일 알림 시간",
      description: "마감 날짜만 지정된 스페이스 할 일의 당일 알림 시간을 조직 시간대 기준으로 HH:MM 형식으로 입력하세요.",
    },
    "chat.notifications.text": {
      label: "알림에 메시지 내용 표시",
      description: "끄면 보낸 사람과 대화만 표시합니다. 휴대전화 푸시 알림에는 설정과 관계없이 메시지 내용이 포함되지 않습니다.",
    },
  },
  "fr-FR": {
    "chat.agents.allowed": {
      label: "Agents des espaces",
      description: "Permet aux gestionnaires de l’espace de nommer un agent dédié, personnel ou autorisé par l’organisation. La désactivation suspend les agents existants en conservant leurs paramètres.",
    },
    "chat.provider": {
      label: "Service de stockage de Chat",
      description: "Choisissez où stocker les messages et les enregistrements vocaux de Chat. Le mode auto (par défaut) utilise Matrix si chat.matrix.url est défini, sinon la base intégrée de l’espace de travail (SQLite/PostgreSQL). Le mode builtin utilise toujours la base intégrée. Le mode matrix exige un serveur d’accueil Matrix (Tuwunel). Le mode none désactive Chat pour cette organisation.",
      options: { "auto": "Sélection automatique", "builtin": "Base de données intégrée", "matrix": "Matrix", "none": "Désactiver Chat" },
    },
    "chat.matrix.url": {
      label: "Serveur d’accueil Matrix (facultatif)",
      description: "Adresse du serveur d’accueil Matrix (Tuwunel) de l’organisation, accessible uniquement depuis le serveur de l’espace de travail. Laissez ce champ vide pour utiliser le service Chat intégré. Si vous définissez aussi chat.matrix.jwtKey, Matrix remplace ce service pour cette organisation.",
    },
    "chat.agents.inactiveDays": {
      label: "Jours avant qu’un membre de l’espace soit considéré comme inactif",
      description: "Après ce délai sans lecture ni publication, l’agent propose aux gestionnaires de vérifier la situation du membre. Le délai par défaut est de 90 jours. L’agent ne retire personne.",
    },
    "chat.agents.welcomeBatchSeconds": {
      label: "Délai de regroupement des messages d’accueil de l’agent (secondes)",
      description: "Les membres qui rejoignent le même espace pendant ce délai reçoivent un seul message de bienvenue avec les règles. Le délai par défaut est de 600 secondes (10 minutes).",
    },
    "chat.historyDefault": {
      label: "Historique des conversations par défaut",
      description: "Définit si l’historique est activé ou désactivé par défaut dans les nouveaux espaces et les nouvelles conversations.",
      options: { "on": "Activé", "off": "Désactivé" },
    },
    "chat.historyDefaultLocked": {
      label: "Verrouiller le réglage de l’historique des conversations",
      description: "Si ce réglage est activé, les membres et les gestionnaires d’espaces ne peuvent pas activer ni désactiver l’historique d’une conversation en particulier.",
    },
    "chat.historyToggleAllowedBy": {
      label: "Personnes autorisées à modifier l’historique des conversations",
      description: "Si le réglage est déverrouillé, participants permet aux gestionnaires d’espaces, aux participants des conversations privées ou de groupe à l’exception des invités et aux administrateurs de l’organisation de modifier l’état de l’historique par conversation. Avec managers, seuls les gestionnaires d’espaces et les administrateurs de l’organisation le peuvent. Avec admins, seuls ces derniers le peuvent.",
      options: { "participants": "Participants", "managers": "Gestionnaires", "admins": "Administrateurs" },
    },
    "chat.historyOffExpiryHours": {
      label: "Expiration des messages sans historique (heures)",
      description: "Délai d’expiration automatique des messages ordinaires envoyés lorsque l’historique est désactivé. De 1 à 168 heures, 24 par défaut comme dans Google Chat.",
    },
    "chat.messageExpiryDays": {
      label: "Expiration automatique des messages de l’organisation (jours)",
      description: "Durée en jours avant expiration automatique des messages Chat de l’organisation selon la politique de conservation. La valeur 0 désactive l’expiration. Les mesures de conservation légale et les règles de conservation en vigueur empêchent toujours la suppression.",
    },
    "chat.emojiUploads": {
      label: "Autoriser les membres à importer des emoji",
      description: "Les membres peuvent importer des emoji personnalisés dans Chat pour l’organisation. Les administrateurs le peuvent toujours.",
    },
    "chat.emojiReview": {
      label: "Examiner les emoji importés par les membres",
      description: "Un administrateur doit approuver les nouveaux emoji importés par les membres avant leur utilisation dans les messages et les réactions.",
    },
    "chat.autoAcceptInvitations": {
      label: "Accepter automatiquement les invitations à une conversation",
      description: "Si cette option est activée, les membres invités rejoignent automatiquement les espaces internes et les conversations privées de l’organisation. Sinon, l’invitation reste en attente jusqu’à ce qu’ils l’acceptent ou la refusent.",
    },
    "chat.externalMessaging": {
      label: "Règles de messagerie externe",
      description: "Conversations privées et de groupe avec des invités externes. off les interdit, trusted_domains n’autorise que les invités des domaines partenaires de confiance et anyone autorise tous les invités admis.",
      options: { "off": "Désactivé", "trusted_domains": "Domaines de confiance uniquement", "anyone": "Tout le monde" },
    },
    "chat.externalSpaces": {
      label: "Règles des espaces externes",
      description: "Le mode off interdit de créer des espaces externes ou d’ajouter des membres externes. trusted_domains n’autorise que les invités des domaines partenaires de confiance et anyone autorise tous les invités admis.",
      options: { "off": "Désactivé", "trusted_domains": "Domaines de confiance uniquement", "anyone": "Tout le monde" },
    },
    "chat.fileSharing": {
      label: "Partage de fichiers dans les conversations",
      description: "Fichiers Drive joints, importés ou partagés par autorisation dans Chat. Le mode all les autorise partout, internal_only exclut les conversations avec des membres externes et off désactive tout partage de fichiers.",
      options: { "off": "Désactivé", "internal_only": "Conversations internes uniquement", "all": "Toutes les conversations" },
    },
    "chat.externalFileSharing": {
      label: "Autoriser le partage de fichiers dans les conversations externes",
      description: "Si l’option est désactivée, il est impossible de joindre des fichiers, de les importer ou d’en autoriser l’accès dans les conversations avec des membres externes ou ouvertes aux invités.",
    },
    "chat.thirdPartyApps": {
      label: "Applications tierces de Chat",
      description: "Applications tierces et connecteurs dans les espaces et conversations. Le mode allowed autorise les applications approuvées selon identity.appAccess, trusted_only celles jugées fiables par l’administrateur et off les désactive toutes.",
      options: { "off": "Désactivées", "trusted_only": "Applications de confiance uniquement", "allowed": "Autorisées" },
    },
    "chat.thirdPartyApps.allowlist": {
      label: "Applications tierces de confiance dans Chat",
      description: "Identifiants des connecteurs et applications tierces explicitement autorisés dans Chat quand chat.thirdPartyApps vaut trusted_only.",
    },
    "chat.messageTakeBack": {
      label: "Mode de retrait des messages",
      description: "Le mode remove (par défaut) permet à l’auteur de supprimer ses messages sans limite de temps. Le mode recall limite le délai de retrait et laisse un avis visible.",
      options: { "remove": "Supprimer le message", "recall": "Retrait dans un délai limité" },
    },
    "chat.recallWindowMinutes": {
      label: "Délai de retrait des messages (minutes)",
      description: "Délai dont dispose l’auteur pour retirer un message après envoi en mode retrait. De 2 à 10080 minutes, 1440 par défaut (24 heures).",
    },
    "chat.recallReedit": {
      label: "Autoriser la modification après retrait",
      description: "Permet à l’auteur de rétablir le texte d’un message dans la zone de saisie pour le modifier peu après son retrait.",
    },
    "chat.recallReeditMinutes": {
      label: "Délai de modification après retrait (minutes)",
      description: "Délai pendant lequel l’application propose de modifier le texte après retrait. De 1 à 60 minutes, 5 par défaut.",
    },
    "chat.messageEditEnabled": {
      label: "Autoriser les auteurs à modifier leurs messages",
      description: "Permet de modifier ses messages ordinaires après envoi. Activé par défaut.",
    },
    "chat.messageEditWindowMinutes": {
      label: "Délai de modification des messages (minutes)",
      description: "Délai pour modifier ses messages ordinaires après envoi. 0 pour une durée illimitée, maximum 10080 minutes (7 jours).",
    },
    "chat.messageDeleteEnabled": {
      label: "Autoriser les auteurs à supprimer leurs messages",
      description: "Permet de supprimer ses messages ordinaires après envoi. Activé par défaut. Aucun délai pour les gestionnaires d’espaces et administrateurs de l’organisation.",
    },
    "chat.messageDeleteWindowMinutes": {
      label: "Délai de suppression des messages (minutes)",
      description: "Délai pour supprimer ses messages ordinaires après envoi. 0 pour une durée illimitée, maximum 10080 minutes (7 jours). Aucun délai pour les gestionnaires d’espaces et administrateurs de l’organisation.",
    },
    "chat.ephemeral.enabled": {
      label: "Conversations éphémères",
      description: "Permet d’ouvrir des conversations éphémères à deux en texte brut, distinctes des messages privés ordinaires. Désactivé par défaut.",
    },
    "chat.ephemeral.minReadSeconds": {
      label: "Délai minimal de suppression après lecture (secondes)",
      description: "Délai minimal autorisé avant suppression automatique après lecture dans les conversations éphémères. De 5 à 604800 secondes, 5 par défaut.",
    },
    "chat.ephemeral.maxReadSeconds": {
      label: "Délai maximal de suppression après lecture (secondes)",
      description: "Délai maximal autorisé avant suppression automatique après lecture dans les conversations éphémères. De 5 à 2592000 secondes, 604800 par défaut (7 jours).",
    },
    "chat.ephemeral.defaultReadSeconds": {
      label: "Délai par défaut de suppression après lecture (secondes)",
      description: "Délai proposé avant suppression automatique après lecture pour les nouvelles conversations éphémères. De 5 à 2592000 secondes, 30 par défaut.",
    },
    "chat.ephemeral.minUnreadSeconds": {
      label: "Conservation minimale des messages non lus (secondes)",
      description: "Durée minimale autorisée de conservation des messages non lus dans les conversations éphémères. De 60 à 2592000 secondes, 300 par défaut (5 minutes).",
    },
    "chat.ephemeral.maxUnreadSeconds": {
      label: "Conservation maximale des messages non lus (secondes)",
      description: "Durée maximale autorisée de conservation des messages non lus dans les conversations éphémères. De 60 à 2592000 secondes, 604800 par défaut (7 jours).",
    },
    "chat.ephemeral.defaultUnreadSeconds": {
      label: "Conservation par défaut des messages non lus (secondes)",
      description: "Durée de conservation des messages non lus proposée pour les nouvelles conversations éphémères. De 60 à 2592000 secondes, 86400 par défaut (24 heures).",
    },
    "chat.linkCards.workspace": {
      label: "Fiches des liens de l’espace de travail",
      description: "Affiche dans Chat les liens reconnus vers les fichiers et ressources de l’espace de travail sous forme de fiches après vérification des droits.",
    },
    "chat.readReceipts": {
      label: "Confirmations de lecture",
      description: "Laissez chacun choisir d’envoyer ou non des confirmations de lecture ou imposez leur activation ou leur désactivation dans toute l’organisation.",
      options: { "personal": "Au choix de chacun", "on": "Activation obligatoire", "off": "Désactivation obligatoire" },
    },
    "chat.linkPreviews.outside": {
      label: "Aperçu des liens externes",
      description: "Le serveur récupère une fiche d’aperçu des liens https externes pour l’expéditeur et enregistre les images dans le stockage objet de l’espace de travail. Les lecteurs ne contactent jamais les sites externes.",
    },
    "chat.linkPreviews.withGuests": {
      label: "Aperçu des liens externes dans les conversations avec des invités",
      description: "Si cette option est désactivée, aucun aperçu des liens externes n’est créé dans les conversations avec des invités ou des membres externes.",
    },
    "chat.linkPreviews.blockedDomains": {
      label: "Domaines bloqués pour l’aperçu des liens",
      description: "Domaines et sous-domaines dont le serveur Chat ne récupère jamais les aperçus de liens externes.",
    },
    "chat.linkPreviews.allowedDomains": {
      label: "Domaines autorisés pour l’aperçu des liens",
      description: "Liste facultative des domaines autorisés pour les aperçus de liens externes. Laissez-la vide pour autoriser tous les domaines https publics non bloqués.",
    },
    "chat.screenshots.enabled": {
      label: "Captures d’écran depuis la zone de rédaction",
      description: "Permet de capturer un onglet, une fenêtre ou un écran, de recadrer et d’annoter l’image puis de la joindre au message. Comme les images collées, elle est enregistrée dans le Drive de l’expéditeur. Activé par défaut. Ce bouton absent de Google Chat reprend un usage courant d’autres messageries.",
    },
    "chat.screenRecording.enabled": {
      label: "Enregistrement d’écran depuis la zone de rédaction",
      description: "Permet d’enregistrer un onglet, une fenêtre ou un écran avec ou sans commentaire vocal et de joindre la vidéo au message. Indisponible pendant un appel, où l’enregistrement de la réunion avertit tous les participants. Activé par défaut.",
    },
    "chat.screenRecording.maxSeconds": {
      label: "Durée maximale d’enregistrement d’écran (secondes)",
      description: "Durée maximale dans la zone de rédaction, de 10 à 1800 secondes. Les 180 secondes par défaut correspondent aux 3 minutes de Google Chat et le plafond aux 30 minutes de l’enregistreur d’écran de Google Vids.",
    },
    "chat.videoMessages.enabled": {
      label: "Messages vidéo",
      description: "Ajoute les messages vidéo au menu d’enregistrement. Les membres peuvent filmer avec la caméra et le micro, revoir la vidéo, recommencer ou envoyer. La vidéo est conservée dans le Drive de l’expéditeur comme tout fichier importé. Activé par défaut comme dans Google Chat.",
    },
    "chat.videoMessage.maxSeconds": {
      label: "Durée maximale d’un message vidéo (secondes)",
      description: "Durée maximale de 10 à 180 secondes. La valeur par défaut et le plafond sont de 3 minutes, comme dans Google Chat.",
    },
    "chat.linkPreviews.cacheMinutes": {
      label: "Durée de mise en cache des aperçus de liens externes (minutes)",
      description: "Durée de mise en cache des aperçus de liens externes récupérés par organisation. 0 désactive le cache, 60 minutes par défaut.",
    },
    "chat.linkPreviews.personal": {
      label: "Afficher un aperçu des liens externes que j’envoie",
      description: "Si vous désactivez cette préférence personnelle, les liens https externes que vous envoyez restent de simples liens sans fiche d’aperçu.",
    },
    "chat.notificationPauseMinutes": {
      label: "Durées du mode Ne pas déranger dans Chat",
      description: "Durées prédéfinies en minutes pour suspendre toutes les notifications de Chat.",
    },
    "chat.quickReactions": {
      label: "Réactions rapides",
      description: "Au survol d’un message, la barre d’outils affiche les 3 derniers emoji utilisés et complète la sélection avec des emoji par défaut si nécessaire.",
    },
    "chat.matrix.jwtKey": {
      label: "Clé du serveur de messagerie",
      description: "Clé [global.jwt] utilisée par le serveur de messagerie pour vérifier les connexions à l’espace de travail. Les utilisateurs ne se connectent pas directement à ce serveur.",
    },
    "chat.matrix.jwtIssuer": {
      label: "Émetteur des identifiants de connexion",
      description: "Émetteur attendu par le serveur de messagerie dans les identifiants de connexion de l’espace de travail. Correspond à issuer dans [global.jwt].",
    },
    "chat.matrix.jwtAudience": {
      label: "Destinataire des identifiants de connexion",
      description: "Destinataire attendu par le serveur de messagerie dans les identifiants de connexion de l’espace de travail. Correspond à audience dans [global.jwt].",
    },
    "chat.guests.allowed": {
      label: "Accès des invités à Chat",
      description: "Activé par défaut. Si vous désactivez cette option, tous les invités perdent immédiatement l’accès à Chat. Les membres conservent leurs conversations. C’est aussi le réglage par défaut du chat externe dans Google Workspace.",
    },
    "chat.guests.whoMayAdd": {
      label: "Qui peut ajouter des invités",
      description: "Dans les espaces ouverts aux invités, vous pouvez interdire leur ajout ou l’autoriser pour les gestionnaires uniquement ou pour tous les membres (par défaut).",
      options: { "none": "Personne", "managers": "Gestionnaires uniquement", "members": "Tous les membres" },
    },
    "chat.guests.domains": {
      label: "Domaines des invités",
      description: "Domaines de messagerie des invités à ajouter, par exemple partner.example. Laissez vide pour accepter tous les domaines d’invités admis par l’organisation.",
    },
    "chat.guests.directMessages": {
      label: "Messages privés à l’initiative des invités",
      description: "Autorise les invités à engager une conversation privée avec un membre de l’organisation.",
    },
    "chat.guests.createSpaces": {
      label: "Création d’espaces par les invités",
      description: "Autorise les invités à créer leurs propres espaces. Désactivé par défaut.",
    },
    "chat.guests.fileRole": {
      label: "Droits maximaux des invités sur les fichiers partagés",
      description: "Niveau d’accès maximal accordé aux invités d’une conversation lorsqu’un fichier y est partagé.",
      options: { "viewer": "Lecteur", "commenter": "Commentateur", "editor": "Éditeur" },
    },
    "chat.history.mode": {
      label: "Historique visible par les nouveaux membres",
      description: "Historique visible lorsqu’un membre rejoint une conversation de groupe ou un espace. Tous les messages sont visibles par défaut. La personne qui ajoute le membre peut modifier ce choix si le réglage est déverrouillé.",
      options: { "none": "Aucun message", "last": "Messages récents", "all": "Tous les messages" },
    },
    "chat.history.count": {
      label: "Nombre d’anciens messages visibles par les nouveaux membres",
      description: "Nombre de messages affichés par défaut aux nouveaux membres si vous choisissez « Messages récents ».",
    },
    "chat.history.maxCount": {
      label: "Maximum d’anciens messages pour les nouveaux membres",
      description: "Nombre maximal de messages à afficher aux nouveaux membres si vous choisissez « Messages récents ».",
    },
    "chat.history.locked": {
      label: "Verrouiller l’historique des nouveaux membres",
      description: "Si cette option est activée, le choix défini ici s’impose lors de l’ajout d’un membre.",
    },
    "chat.history.guestMode": {
      label: "Historique visible par les invités",
      description: "Historique visible par les invités qui rejoignent un espace. Aucun ancien message n’est affiché par défaut.",
      options: { "none": "Aucun message", "last": "Messages récents", "all": "Tous les messages" },
    },
    "chat.history.guestCount": {
      label: "Nombre d’anciens messages visibles par les invités",
      description: "Nombre de messages affichés par défaut aux invités si vous choisissez « Messages récents ».",
    },
    "chat.history.guestMaxCount": {
      label: "Maximum d’anciens messages pour les invités",
      description: "Nombre maximal d’anciens messages à afficher lors de l’ajout d’un invité.",
    },
    "chat.history.guestLocked": {
      label: "Verrouiller l’historique des invités",
      description: "Si cette option est activée, le choix défini ici s’impose lors de l’ajout d’un invité.",
    },
    "chat.retention.directDays": {
      label: "Conservation des messages privés et de groupe en jours",
      description: "Au-delà de cette durée, les messages sont supprimés pour tous. Utilisez 0 pour les conserver indéfiniment. C’est aussi le comportement par défaut de Google Workspace.",
    },
    "chat.retention.spaceDays": {
      label: "Conservation des messages des espaces en jours",
      description: "Au-delà de cette durée, les messages des espaces sont supprimés pour tous. Utilisez 0 pour les conserver indéfiniment. C’est aussi le comportement par défaut de Google Workspace.",
    },
    "chat.messages.perMinute": {
      label: "Messages par minute",
      description: "Nombre de messages qu’une personne peut envoyer par minute. La valeur par défaut est de 60. Cette valeur correspond à la limite d’écritures par minute et par espace de Google Chat API.",
    },
    "chat.forward.outsideScope": {
      label: "Conversations autorisant le transfert externe",
      description: "Autorisez le transfert externe pour toutes les conversations, uniquement pour les groupes et espaces explicitement liés aux services choisis, ou pour aucune conversation.",
      options: { "none": "Aucun transfert", "groups": "Conversations des services sélectionnés", "all": "Toutes les conversations" },
    },
    "chat.forward.allowedDepartments": {
      label: "Services autorisés à transférer en externe",
      description: "Saisissez les identifiants des groupes de l’organisation. En mode services sélectionnés, seules les conversations explicitement liées à ces groupes peuvent être transférées en externe. Un champ vide interdit tout transfert.",
    },
    "chat.forward.roomsWithGuests": {
      label: "Autoriser le transfert externe depuis les conversations avec invités",
      description: "Si cette option est désactivée, même les membres ne peuvent rien transférer en externe depuis une conversation qui compte un invité. Les invités ne peuvent jamais transférer en externe.",
    },
    "chat.forward.allowedDestinations": {
      label: "Destinations externes autorisées par conversation",
      description: "Chaque entrée est un tableau JSON de deux chaînes, l’identifiant source et l’identifiant cible. Une liste vide interdit tout transfert. * désigne toutes les destinations configurées admises par leur règle d’audience.",
    },
    "chat.forward.copyTargets": {
      label: "Destinations externes autorisées à recevoir des copies de fichiers",
      description: "Indiquez les identifiants des destinations autorisées de l’espace de travail ou * pour toutes les destinations configurées. Si la liste est vide, seuls les liens Drive protégés sont transférés.",
    },
    "chat.forward.maxCopyBytes": {
      label: "Taille maximale d’une copie transférée en octets",
      description: "Une valeur positive permet de transférer des copies de fichiers dans cette limite aux destinations choisies. Avec 0, seuls les liens sont transférés.",
    },
    "chat.voiceMessages": {
      label: "Messages vocaux",
      description: "Autorise les messages vocaux. L’enregistrement est conservé avec le message. Si un modèle vocal est choisi pour chat.voiceMessage, la transcription devient le texte du message. La saisie vocale relève de chat.voice. Activé par défaut.",
    },
    "chat.agents.managedMode": {
      label: "Mode géré des agents des espaces",
      description: "Permet aux gestionnaires d’activer le mode géré pour que l’agent réponde et exécute ses tâches même sans mention. Sinon, il n’agit que si un membre le mentionne.",
    },
    "chat.agents.waitSeconds": {
      label: "Délai avant une réponse spontanée de l’agent (secondes)",
      description: "En mode géré, l’agent laisse aux membres le temps de répondre avant d’intervenir.",
    },
    "chat.agents.perHour": {
      label: "Messages spontanés de l’agent par heure",
      description: "Nombre de messages que l’agent peut publier par heure sans mention dans un même espace. À la limite, il suspend ces envois et les gestionnaires et la personne qui l’a nommé sont avertis.",
    },
    "chat.agents.perDay": {
      label: "Messages spontanés de l’agent par jour",
      description: "Nombre de messages que l’agent peut publier par jour sans mention dans un même espace.",
    },
    "chat.agents.perThread": {
      label: "Réponses spontanées de l’agent par fil",
      description: "Nombre de réponses spontanées possibles dans un même fil avant qu’une personne y écrive à nouveau.",
    },
    "chat.agents.digestTime": {
      label: "Heure de création du résumé de l’espace",
      description: "Indiquez l’heure du résumé quotidien ou hebdomadaire au format HH:MM dans le fuseau horaire de l’organisation.",
    },
    "chat.agents.digestWeekday": {
      label: "Jour du résumé hebdomadaire de l’espace",
      description: "1 correspond au lundi et 7 au dimanche. Par défaut, le premier jour ouvré de la semaine est utilisé.",
    },
    "chat.agents.quietDays": {
      label: "Jours sans réponse avant la clôture d’un fil",
      description: "Après ce nombre de jours sans réponse, un long fil est considéré comme clos et l’agent en mode géré publie sa conclusion.",
    },
    "chat.agents.quietReplies": {
      label: "Réponses requises pour la clôture automatique d’un fil",
      description: "Seuls les fils ayant au moins ce nombre de réponses se ferment automatiquement après une longue période sans réponse.",
    },
    "chat.agents.todoWeeklyTime": {
      label: "Heure de publication de la liste hebdomadaire des tâches de l’espace",
      description: "Indiquez au format HH:MM, dans le fuseau de l’organisation, l’heure à laquelle l’agent publie la liste hebdomadaire des tâches en cours.",
    },
    "chat.agents.todoWeeklyWeekday": {
      label: "Jour de publication de la liste hebdomadaire des tâches de l’espace",
      description: "1 correspond au lundi et 7 au dimanche. Par défaut, le premier jour ouvré de la semaine est utilisé.",
    },
    "chat.agents.todoDueDayTime": {
      label: "Heure du rappel le jour de l’échéance",
      description: "Pour les tâches de l’espace avec une date sans heure, indiquez l’heure du rappel le jour même au format HH:MM dans le fuseau de l’organisation.",
    },
    "chat.notifications.text": {
      label: "Afficher le texte des messages dans les notifications",
      description: "Si cette option est désactivée, seuls l’expéditeur et la conversation s’affichent. Les notifications push sur téléphone ne contiennent jamais le texte du message.",
    },
  },
  "de-DE": {
    "chat.agents.allowed": {
      label: "Agenten für Chatbereiche",
      description: "Erlaubt Chatbereichsverwaltern, einen eigenen, persönlichen oder autorisierten Organisationsagenten einzusetzen. Beim Deaktivieren werden bestehende Agenten pausiert. Ihre Einstellungen bleiben erhalten.",
    },
    "chat.provider": {
      label: "Speicher-Backend für Chat",
      description: "Wähle den Speicherort für Chatnachrichten und Sprachaufnahmen. auto (Standard) verwendet bei gesetztem chat.matrix.url Matrix, sonst die integrierte Datenbank des Arbeitsbereichs (SQLite/PostgreSQL). builtin verwendet immer die integrierte Datenbank. matrix benötigt einen Matrix-Heimserver (Tuwunel). none deaktiviert Chat für diese Organisation.",
      options: { "auto": "Automatisch auswählen", "builtin": "Integrierte Datenbank", "matrix": "Matrix", "none": "Chat deaktivieren" },
    },
    "chat.matrix.url": {
      label: "Matrix-Heimserver (optional)",
      description: "Adresse des Matrix-Heimservers (Tuwunel) der Organisation, nur vom Server des Arbeitsbereichs aus erreichbar. Leer lassen, um den integrierten Chat zu verwenden. Wenn auch chat.matrix.jwtKey gesetzt ist, verwendet diese Organisation Matrix für Chat.",
    },
    "chat.agents.inactiveDays": {
      label: "Tage bis zur Einstufung eines Chatbereichsmitglieds als inaktiv",
      description: "Wenn ein Mitglied so lange weder liest noch schreibt, schlägt der Agent den Verwaltern eine Prüfung vor. Standard sind 90 Tage. Der Agent entfernt selbst niemanden.",
    },
    "chat.agents.welcomeBatchSeconds": {
      label: "Zeitfenster für gemeinsame Begrüßungen des Agenten (Sekunden)",
      description: "Wer innerhalb dieser Zeit demselben Chatbereich beitritt, wird mit einer gemeinsamen Nachricht samt Regeln begrüßt. Standard sind 600 Sekunden (10 Minuten).",
    },
    "chat.historyDefault": {
      label: "Standardeinstellung für den Unterhaltungsverlauf",
      description: "Legt fest, ob der Verlauf in neuen Chatbereichen und Unterhaltungen standardmäßig aktiviert oder deaktiviert ist.",
      options: { "on": "Aktiviert", "off": "Deaktiviert" },
    },
    "chat.historyDefaultLocked": {
      label: "Einstellung für den Unterhaltungsverlauf sperren",
      description: "Bei aktivierter Sperre können Mitglieder und Chatbereichsmanager den Verlauf einzelner Unterhaltungen weder aktivieren noch deaktivieren.",
    },
    "chat.historyToggleAllowedBy": {
      label: "Wer den Unterhaltungsverlauf ändern darf",
      description: "Bei entsperrter Einstellung dürfen mit participants die Chatbereichsmanager, die Teilnehmenden an Direkt- und Gruppenunterhaltungen außer Gästen sowie die Organisationsadministratoren den Verlauf pro Unterhaltung ein- oder ausschalten. Mit managers dürfen das Chatbereichsmanager und Organisationsadministratoren, mit admins nur Organisationsadministratoren.",
      options: { "participants": "Teilnehmende", "managers": "Manager", "admins": "Administratoren" },
    },
    "chat.historyOffExpiryHours": {
      label: "Ablaufzeit bei deaktiviertem Verlauf (Stunden)",
      description: "Stunden bis zum automatischen Ablauf normaler Nachrichten, die bei deaktiviertem Verlauf gesendet wurden. 1 bis 168 Stunden, standardmäßig 24 wie in Google Chat.",
    },
    "chat.messageExpiryDays": {
      label: "Automatischer Ablauf von Nachrichten der Organisation (Tage)",
      description: "Tage bis zum automatischen Ablauf von Chatnachrichten der Organisation gemäß Aufbewahrungsrichtlinie. 0 deaktiviert den Ablauf. Geltende rechtliche Aufbewahrungspflichten und Aufbewahrungsregeln schützen Nachrichten immer vor dem Löschen.",
    },
    "chat.emojiUploads": {
      label: "Emoji-Uploads durch Mitglieder zulassen",
      description: "Mitglieder können eigene Chat-Emojis für die Organisation hochladen. Administratoren können das jederzeit.",
    },
    "chat.emojiReview": {
      label: "Von Mitgliedern hochgeladene Emojis prüfen",
      description: "Neue Emoji-Uploads von Mitgliedern müssen von einem Administrator genehmigt werden, bevor sie in Nachrichten und Reaktionen verwendet werden können.",
    },
    "chat.autoAcceptInvitations": {
      label: "Chat-Einladungen automatisch annehmen",
      description: "Bei aktivierter Option treten eingeladene Organisationsmitglieder internen Chatbereichen und Direktunterhaltungen automatisch bei. Sonst bleiben Einladungen ausstehend, bis sie angenommen oder abgelehnt werden.",
    },
    "chat.externalMessaging": {
      label: "Richtlinie für externe Nachrichten",
      description: "Für Direkt- und Gruppenunterhaltungen mit externen Gästen sperrt off alle Gäste. trusted_domains erlaubt nur Gäste aus vertrauenswürdigen Partnerdomains und anyone alle zugelassenen Gäste.",
      options: { "off": "Deaktiviert", "trusted_domains": "Nur vertrauenswürdige Domains", "anyone": "Alle" },
    },
    "chat.externalSpaces": {
      label: "Richtlinie für externe Chatbereiche",
      description: "Mit off können keine externen Chatbereiche erstellt oder externe Mitglieder hinzugefügt werden. trusted_domains erlaubt nur Gäste aus vertrauenswürdigen Partnerdomains und anyone alle zugelassenen Gäste.",
      options: { "off": "Deaktiviert", "trusted_domains": "Nur vertrauenswürdige Domains", "anyone": "Alle" },
    },
    "chat.fileSharing": {
      label: "Dateifreigabe in Unterhaltungen",
      description: "Regelt das Anhängen und Hochladen von Drive-Dateien sowie die Zugriffsvergabe im Chat. all erlaubt dies überall, internal_only schließt Unterhaltungen mit externen Mitgliedern aus und off sperrt jede Dateifreigabe.",
      options: { "off": "Deaktiviert", "internal_only": "Nur interne Unterhaltungen", "all": "Alle Unterhaltungen" },
    },
    "chat.externalFileSharing": {
      label: "Dateifreigabe in externen Unterhaltungen zulassen",
      description: "Ist die Option deaktiviert, lassen sich in Unterhaltungen mit externen Mitgliedern oder zugelassenen Gästen keine Dateien anhängen, hochladen oder freigeben.",
    },
    "chat.thirdPartyApps": {
      label: "Chat-Apps von Drittanbietern",
      description: "Drittanbieter-Apps und Konnektoren in Chatbereichen und Unterhaltungen. allowed erlaubt gemäß identity.appAccess genehmigte Apps, trusted_only nur vom Administrator als vertrauenswürdig eingestufte Apps und off deaktiviert alle.",
      options: { "off": "Deaktiviert", "trusted_only": "Nur vertrauenswürdige Apps", "allowed": "Erlaubt" },
    },
    "chat.thirdPartyApps.allowlist": {
      label: "Vertrauenswürdige Chat-Apps von Drittanbietern",
      description: "IDs der in Chat ausdrücklich zugelassenen Konnektoren und Drittanbieter-Apps, wenn chat.thirdPartyApps auf trusted_only steht.",
    },
    "chat.messageTakeBack": {
      label: "Art der Nachrichtenrücknahme",
      description: "Mit remove (Standard) können Absender ihre Nachrichten jederzeit löschen. Mit recall ist das Zurückrufen zeitlich begrenzt und ein Hinweis bleibt sichtbar.",
      options: { "remove": "Nachricht löschen", "recall": "Zeitlich begrenzter Rückruf" },
    },
    "chat.recallWindowMinutes": {
      label: "Frist für den Nachrichtenrückruf (Minuten)",
      description: "Minuten nach dem Senden, in denen der Absender eine Nachricht im Rückrufmodus zurückrufen kann. 2 bis 10080, standardmäßig 1440 (24 Stunden).",
    },
    "chat.recallReedit": {
      label: "Erneute Bearbeitung nach Rückruf zulassen",
      description: "Erlaubt es dem Absender, kurz nach dem Rückruf einer Textnachricht den Text zum Bearbeiten ins Eingabefeld zurückzuholen.",
    },
    "chat.recallReeditMinutes": {
      label: "Bearbeitungsfrist nach Rückruf (Minuten)",
      description: "Minuten, in denen die App nach dem Rückruf das erneute Bearbeiten des Texts anbietet. 1 bis 60, standardmäßig 5.",
    },
    "chat.messageEditEnabled": {
      label: "Bearbeiten eigener Nachrichten zulassen",
      description: "Erlaubt, eigene normale Nachrichten nach dem Senden zu bearbeiten. Standardmäßig aktiviert.",
    },
    "chat.messageEditWindowMinutes": {
      label: "Bearbeitungsfrist für Nachrichten (Minuten)",
      description: "Minuten zum Bearbeiten eigener normaler Nachrichten nach dem Senden. 0 für unbegrenzt, höchstens 10080 (7 Tage).",
    },
    "chat.messageDeleteEnabled": {
      label: "Löschen eigener Nachrichten zulassen",
      description: "Erlaubt, eigene normale Nachrichten nach dem Senden zu löschen. Standardmäßig aktiviert. Für Chatbereichsmanager und Organisationsadministratoren gilt keine Frist.",
    },
    "chat.messageDeleteWindowMinutes": {
      label: "Löschfrist für Nachrichten (Minuten)",
      description: "Minuten zum Löschen eigener normaler Nachrichten nach dem Senden. 0 für unbegrenzt, höchstens 10080 (7 Tage). Für Chatbereichsmanager und Organisationsadministratoren gilt keine Frist.",
    },
    "chat.ephemeral.enabled": {
      label: "Temporäre Unterhaltungen",
      description: "Erlaubt separate temporäre Nur-Text-Unterhaltungen zu zweit neben normalen Direktnachrichten. Standardmäßig deaktiviert.",
    },
    "chat.ephemeral.minReadSeconds": {
      label: "Mindestzeit bis zum Löschen nach dem Lesen (Sekunden)",
      description: "Kürzeste zulässige Zeit bis zum automatischen Löschen nach dem Lesen in temporären Unterhaltungen. 5 bis 604800 Sekunden, standardmäßig 5.",
    },
    "chat.ephemeral.maxReadSeconds": {
      label: "Höchstzeit bis zum Löschen nach dem Lesen (Sekunden)",
      description: "Längste zulässige Zeit bis zum automatischen Löschen nach dem Lesen in temporären Unterhaltungen. 5 bis 2592000 Sekunden, standardmäßig 604800 (7 Tage).",
    },
    "chat.ephemeral.defaultReadSeconds": {
      label: "Standardzeit bis zum Löschen nach dem Lesen (Sekunden)",
      description: "Vorgeschlagene Zeit bis zum automatischen Löschen nach dem Lesen in neuen temporären Unterhaltungen. 5 bis 2592000 Sekunden, standardmäßig 30.",
    },
    "chat.ephemeral.minUnreadSeconds": {
      label: "Mindestaufbewahrung ungelesener Nachrichten (Sekunden)",
      description: "Kürzeste zulässige Aufbewahrung ungelesener Nachrichten in temporären Unterhaltungen. 60 bis 2592000 Sekunden, standardmäßig 300 (5 Minuten).",
    },
    "chat.ephemeral.maxUnreadSeconds": {
      label: "Maximale Aufbewahrung ungelesener Nachrichten (Sekunden)",
      description: "Längste zulässige Aufbewahrung ungelesener Nachrichten in temporären Unterhaltungen. 60 bis 2592000 Sekunden, standardmäßig 604800 (7 Tage).",
    },
    "chat.ephemeral.defaultUnreadSeconds": {
      label: "Standardaufbewahrung ungelesener Nachrichten (Sekunden)",
      description: "Vorgeschlagene Aufbewahrungsdauer ungelesener Nachrichten in neuen temporären Unterhaltungen. 60 bis 2592000 Sekunden, standardmäßig 86400 (24 Stunden).",
    },
    "chat.linkCards.workspace": {
      label: "Linkkarten für den Arbeitsbereich",
      description: "Zeigt erkannte Links zu Dateien und Ressourcen des Arbeitsbereichs nach Berechtigungsprüfung als Karten in Chat an.",
    },
    "chat.readReceipts": {
      label: "Lesebestätigungen",
      description: "Alle entscheiden selbst, ob sie Lesebestätigungen senden, oder für die gesamte Organisation wird festgelegt, dass sie immer oder nie gesendet werden.",
      options: { "personal": "Individuelle Entscheidung", "on": "Immer aktiviert", "off": "Immer deaktiviert" },
    },
    "chat.linkPreviews.outside": {
      label: "Vorschau externer Links",
      description: "Der Server ruft für den Absender eine Vorschau externer https-Links ab und speichert die Bilder im Objektspeicher des Arbeitsbereichs. Lesende verbinden sich nie direkt mit externen Websites.",
    },
    "chat.linkPreviews.withGuests": {
      label: "Vorschau externer Links in Unterhaltungen mit Gästen",
      description: "Ist die Option deaktiviert, wird in Unterhaltungen mit Gästen oder externen Mitgliedern keine Vorschau externer Links erstellt.",
    },
    "chat.linkPreviews.blockedDomains": {
      label: "Für Linkvorschauen gesperrte Domains",
      description: "Domains und ihre Subdomains, von denen der Chatserver nie Vorschauen externer Links abruft.",
    },
    "chat.linkPreviews.allowedDomains": {
      label: "Für Linkvorschauen erlaubte Domains",
      description: "Optionale Liste erlaubter Domains für externe Linkvorschauen. Bei leerer Liste sind alle nicht gesperrten öffentlichen https-Domains erlaubt.",
    },
    "chat.screenshots.enabled": {
      label: "Screenshots im Nachrichtenfeld",
      description: "Ermöglicht im Nachrichtenfeld Screenshots von Tabs, Fenstern oder Bildschirmen. Sie lassen sich zuschneiden, beschriften und anhängen. Wie eingefügte Bilder werden sie im Drive des Absenders gespeichert. Standardmäßig aktiviert. Die Schaltfläche ist aus anderen Chatprogrammen bekannt und fehlt in Google Chat.",
    },
    "chat.screenRecording.enabled": {
      label: "Bildschirmaufnahme im Nachrichtenfeld",
      description: "Erlaubt im Nachrichtenfeld die Aufnahme eines Tabs, Fensters oder Bildschirms auf Wunsch mit eigener Stimme. Das Video lässt sich an die Nachricht anhängen. Während eines Anrufs ist dies deaktiviert. Die Besprechungsaufzeichnung benachrichtigt alle Teilnehmenden. Standardmäßig aktiviert.",
    },
    "chat.screenRecording.maxSeconds": {
      label: "Maximale Bildschirmaufnahmedauer (Sekunden)",
      description: "Maximale Dauer im Nachrichtenfeld, 10 bis 1800 Sekunden. Die Voreinstellung von 180 Sekunden entspricht den 3 Minuten für Google Chat-Videonachrichten, die Obergrenze den 30 Minuten der Bildschirmaufnahme von Google Vids.",
    },
    "chat.videoMessages.enabled": {
      label: "Videonachrichten",
      description: "Bietet im Aufnahmemenü Videonachrichten an. Mitglieder können mit Kamera und Mikrofon aufnehmen, das Video ansehen, neu aufnehmen oder senden. Es wird wie andere Uploads im Drive des Absenders gespeichert. Wie in Google Chat standardmäßig aktiviert.",
    },
    "chat.videoMessage.maxSeconds": {
      label: "Maximale Dauer einer Videonachricht (Sekunden)",
      description: "Maximale Dauer von 10 bis 180 Sekunden. Standardwert und Obergrenze sind wie bei Google Chat 3 Minuten.",
    },
    "chat.linkPreviews.cacheMinutes": {
      label: "Cache-Dauer für externe Linkvorschauen (Minuten)",
      description: "Minuten, die jede Organisation abgerufene externe Linkvorschauen im Cache hält. 0 deaktiviert den Cache, standardmäßig 60 Minuten.",
    },
    "chat.linkPreviews.personal": {
      label: "Vorschau der von mir gesendeten externen Links",
      description: "Bei deaktivierter persönlicher Einstellung bleiben selbst gesendete externe https-Links einfache Links ohne Vorschaukarte.",
    },
    "chat.notificationPauseMinutes": {
      label: "Dauer des Modus „Nicht stören“ in Chat",
      description: "Vorgegebene Zeiträume in Minuten zum Pausieren aller Chat-Benachrichtigungen.",
    },
    "chat.quickReactions": {
      label: "Schnellreaktionen",
      description: "Beim Zeigen auf eine Nachricht zeigt die Symbolleiste die 3 zuletzt verwendeten Emojis. Fehlende Plätze werden mit Standard-Emojis aufgefüllt.",
    },
    "chat.matrix.jwtKey": {
      label: "Schlüssel des Nachrichtenservers",
      description: "Schlüssel aus [global.jwt], mit dem der Nachrichtenserver Anmeldungen im Arbeitsbereich prüft. Nutzer melden sich nicht direkt am Nachrichtenserver an.",
    },
    "chat.matrix.jwtIssuer": {
      label: "Aussteller der Anmeldedaten",
      description: "Aussteller, den der Nachrichtenserver in den Anmeldedaten des Arbeitsbereichs erwartet. Entspricht issuer in [global.jwt].",
    },
    "chat.matrix.jwtAudience": {
      label: "Empfänger der Anmeldedaten",
      description: "Empfänger, den der Nachrichtenserver in den Anmeldedaten des Arbeitsbereichs erwartet. Entspricht audience in [global.jwt].",
    },
    "chat.guests.allowed": {
      label: "Gastzugriff auf Chat",
      description: "Standardmäßig aktiviert. Beim Deaktivieren verlieren alle Gäste sofort den Zugriff auf Chat. Mitglieder behalten ihre Unterhaltungen. Dies entspricht der Standardeinstellung für externe Chats in Google Workspace.",
    },
    "chat.guests.whoMayAdd": {
      label: "Wer Gäste hinzufügen darf",
      description: "Lege für Chatbereiche mit Gästen fest, ob niemand, nur Verwalter oder alle Mitglieder Gäste hinzufügen dürfen. Standardmäßig dürfen es alle Mitglieder.",
      options: { "none": "Niemand", "managers": "Nur Verwalter", "members": "Alle Mitglieder" },
    },
    "chat.guests.domains": {
      label: "Gastdomains",
      description: "E-Mail-Domains, aus denen Gäste hinzugefügt werden dürfen, etwa partner.example. Leer lassen, um alle von der Organisation zugelassenen Gastdomains zu erlauben.",
    },
    "chat.guests.directMessages": {
      label: "Direktnachrichten von Gästen",
      description: "Erlaubt Gästen, eine direkte Unterhaltung mit Mitgliedern der Organisation zu beginnen.",
    },
    "chat.guests.createSpaces": {
      label: "Chatbereiche durch Gäste erstellen",
      description: "Erlaubt Gästen, eigene Chatbereiche zu erstellen. Standardmäßig deaktiviert.",
    },
    "chat.guests.fileRole": {
      label: "Maximale Gastrechte für freigegebene Dateien",
      description: "Höchste Berechtigungsstufe, die Gäste beim Freigeben einer Datei für ihre Unterhaltung erhalten.",
      options: { "viewer": "Betrachter", "commenter": "Kommentator", "editor": "Bearbeiter" },
    },
    "chat.history.mode": {
      label: "Verlauf für neue Mitglieder",
      description: "Legt fest, wie viel Verlauf neue Mitglieder einer Gruppenunterhaltung oder eines Chatbereichs sehen. Standardmäßig sehen sie alle Nachrichten. Wer sie hinzufügt, kann die Auswahl ändern, wenn sie nicht gesperrt ist.",
      options: { "none": "Keine Nachrichten", "last": "Letzte Nachrichten", "all": "Alle Nachrichten" },
    },
    "chat.history.count": {
      label: "Anzahl früherer Nachrichten für neue Mitglieder",
      description: "Anzahl der Nachrichten, die neue Mitglieder bei „Letzte Nachrichten“ standardmäßig sehen.",
    },
    "chat.history.maxCount": {
      label: "Maximale Anzahl früherer Nachrichten für neue Mitglieder",
      description: "Höchstzahl an Nachrichten, die bei „Letzte Nachrichten“ für neue Mitglieder freigegeben werden können.",
    },
    "chat.history.locked": {
      label: "Verlauf für neue Mitglieder sperren",
      description: "Wenn aktiviert, gilt beim Hinzufügen von Mitgliedern die hier festgelegte Auswahl und kann nicht geändert werden.",
    },
    "chat.history.guestMode": {
      label: "Verlauf für Gäste",
      description: "Legt fest, wie viel Verlauf Gäste nach dem Beitritt zu einem Chatbereich sehen. Standardmäßig sehen sie keine früheren Nachrichten.",
      options: { "none": "Keine Nachrichten", "last": "Letzte Nachrichten", "all": "Alle Nachrichten" },
    },
    "chat.history.guestCount": {
      label: "Anzahl früherer Nachrichten für Gäste",
      description: "Anzahl der Nachrichten, die Gäste bei „Letzte Nachrichten“ standardmäßig sehen.",
    },
    "chat.history.guestMaxCount": {
      label: "Maximale Anzahl früherer Nachrichten für Gäste",
      description: "Maximale Anzahl früherer Nachrichten, die einem Gast beim Hinzufügen angezeigt werden können.",
    },
    "chat.history.guestLocked": {
      label: "Verlauf für Gäste sperren",
      description: "Wenn aktiviert, gilt beim Hinzufügen von Gästen die hier festgelegte Auswahl und kann nicht geändert werden.",
    },
    "chat.retention.directDays": {
      label: "Aufbewahrungsdauer für Direkt- und Gruppennachrichten in Tagen",
      description: "Nach Ablauf der Frist werden die Nachrichten für alle gelöscht. Mit 0 bleiben sie dauerhaft erhalten. Das ist auch die Standardeinstellung in Google Workspace.",
    },
    "chat.retention.spaceDays": {
      label: "Aufbewahrungsdauer für Nachrichten in Chatbereichen in Tagen",
      description: "Nach Ablauf der Frist werden Nachrichten in Chatbereichen für alle gelöscht. Mit 0 bleiben sie dauerhaft erhalten. Das ist auch die Standardeinstellung in Google Workspace.",
    },
    "chat.messages.perMinute": {
      label: "Nachrichten pro Minute",
      description: "Anzahl der Nachrichten, die eine Person pro Minute senden darf. Standardwert ist 60. Das entspricht dem Schreiblimit der Google Chat API pro Minute und Chatbereich.",
    },
    "chat.forward.outsideScope": {
      label: "Unterhaltungen mit externer Weiterleitung",
      description: "Erlaube externe Weiterleitungen für alle Unterhaltungen, nur für Gruppen und Chatbereiche, die ausdrücklich mit den ausgewählten Abteilungen verknüpft sind, oder für keine.",
      options: { "none": "Weiterleitung verbieten", "groups": "Unterhaltungen ausgewählter Abteilungen", "all": "Alle Unterhaltungen" },
    },
    "chat.forward.allowedDepartments": {
      label: "Abteilungen mit externer Weiterleitung",
      description: "Gib die Gruppen-IDs der Organisation ein. Bei ausgewählten Abteilungen sind externe Weiterleitungen nur aus ausdrücklich mit diesen Gruppen verknüpften Unterhaltungen erlaubt. Eine leere Liste verbietet alle.",
    },
    "chat.forward.roomsWithGuests": {
      label: "Externe Weiterleitung aus Unterhaltungen mit Gästen zulassen",
      description: "Wenn deaktiviert, dürfen auch Mitglieder aus Unterhaltungen mit Gästen nichts nach außen weiterleiten. Gästen ist die externe Weiterleitung immer untersagt.",
    },
    "chat.forward.allowedDestinations": {
      label: "Zulässige externe Ziele je Unterhaltung",
      description: "Jeder Eintrag ist ein JSON-Array mit zwei Zeichenfolgen für Quell-ID und Ziel-ID. Eine leere Liste verbietet alle Ziele. * steht für alle eingerichteten Ziele, die ihre Zielgruppenrichtlinie zulässt.",
    },
    "chat.forward.copyTargets": {
      label: "Externe Ziele für Dateikopien",
      description: "Gib die zulässigen Ziel-IDs des Arbeitsbereichs ein oder * für alle eingerichteten Ziele. Bei leerer Liste werden nur geschützte Drive-Links weitergeleitet.",
    },
    "chat.forward.maxCopyBytes": {
      label: "Maximale Größe einer weitergeleiteten Dateikopie in Byte",
      description: "Ein positiver Wert erlaubt Dateikopien bis zu dieser Größe für die ausgewählten Ziele. Bei 0 werden nur Links weitergeleitet.",
    },
    "chat.voiceMessages": {
      label: "Sprachnachrichten",
      description: "Erlaubt Sprachnachrichten. Die Aufnahme wird mit der Nachricht gespeichert. Ist für chat.voiceMessage ein Sprachmodell ausgewählt, dient das Transkript als Nachrichtentext. Die Spracheingabe wird separat über chat.voice gesteuert. Standardmäßig aktiviert.",
    },
    "chat.agents.managedMode": {
      label: "Verwalteter Modus für Chatbereichsagenten",
      description: "Erlaubt Verwaltern, den verwalteten Modus zu aktivieren. Dann antwortet der Agent auch ohne Erwähnung und erledigt seine Aufgaben. Sonst muss ein Mitglied ihn zuerst erwähnen.",
    },
    "chat.agents.waitSeconds": {
      label: "Wartezeit vor einer selbstständigen Agentenantwort (Sekunden)",
      description: "Im verwalteten Modus wartet der Agent zunächst auf Antworten der Mitglieder, bevor er selbst antwortet.",
    },
    "chat.agents.perHour": {
      label: "Stundenlimit für unaufgeforderte Agentennachrichten",
      description: "Anzahl der Nachrichten pro Stunde, die der Agent im selben Chatbereich ohne Erwähnung senden darf. Am Limit pausiert er diese Beiträge. Die Verwalter und die Person, die ihn eingesetzt hat, werden benachrichtigt.",
    },
    "chat.agents.perDay": {
      label: "Tageslimit für unaufgeforderte Agentennachrichten",
      description: "Anzahl der Nachrichten pro Tag, die der Agent im selben Chatbereich ohne Erwähnung senden darf.",
    },
    "chat.agents.perThread": {
      label: "Limit für unaufgeforderte Agentenantworten pro Thread",
      description: "Anzahl der unaufgeforderten Antworten des Agenten im selben Thread, bis wieder eine Person schreibt.",
    },
    "chat.agents.digestTime": {
      label: "Uhrzeit für die Chatbereichszusammenfassung",
      description: "Gib die Uhrzeit für die tägliche oder wöchentliche Zusammenfassung im Format HH:MM in der Zeitzone der Organisation ein.",
    },
    "chat.agents.digestWeekday": {
      label: "Tag der wöchentlichen Chatbereichszusammenfassung",
      description: "1 steht für Montag, 7 für Sonntag. Standard ist der erste Arbeitstag der Woche.",
    },
    "chat.agents.quietDays": {
      label: "Tage ohne Antwort bis zum Schließen eines Threads",
      description: "Nach so vielen Tagen ohne Antwort gilt ein langer Thread als abgeschlossen. Der Agent im verwalteten Modus veröffentlicht dann das Ergebnis.",
    },
    "chat.agents.quietReplies": {
      label: "Erforderliche Antworten zum automatischen Schließen eines Threads",
      description: "Nur Threads mit mindestens so vielen Antworten werden nach längerer Inaktivität automatisch geschlossen.",
    },
    "chat.agents.todoWeeklyTime": {
      label: "Uhrzeit für die wöchentliche Aufgabenliste im Chatbereich",
      description: "Gib die Uhrzeit in der Zeitzone der Organisation im Format HH:MM ein, zu der der Agent die wöchentliche Liste offener Aufgaben veröffentlicht.",
    },
    "chat.agents.todoWeeklyWeekday": {
      label: "Tag der wöchentlichen Aufgabenliste im Chatbereich",
      description: "1 steht für Montag, 7 für Sonntag. Standard ist der erste Arbeitstag der Woche.",
    },
    "chat.agents.todoDueDayTime": {
      label: "Erinnerungszeit am Fälligkeitstag einer Aufgabe",
      description: "Gib für Chatbereichsaufgaben mit Fälligkeitsdatum ohne Uhrzeit die Erinnerungszeit am selben Tag im Format HH:MM in der Zeitzone der Organisation ein.",
    },
    "chat.notifications.text": {
      label: "Nachrichtentext in Benachrichtigungen anzeigen",
      description: "Ist diese Option deaktiviert, wird nur angezeigt, wer in welcher Unterhaltung geschrieben hat. Push-Benachrichtigungen auf dem Smartphone enthalten nie den Nachrichtentext.",
    },
  },
  "es-ES": {
    "chat.agents.allowed": {
      label: "Agentes de espacios",
      description: "Permite a los administradores del espacio designar un agente dedicado, personal o autorizado de la organización. Al desactivarlo se pausan los agentes existentes y se conserva su configuración.",
    },
    "chat.provider": {
      label: "Sistema de almacenamiento de Chat",
      description: "Elige dónde guardar los mensajes y las grabaciones de voz de Chat. El modo auto (predeterminado) usa Matrix si se configura chat.matrix.url y, en caso contrario, la base de datos integrada del espacio de trabajo (SQLite/PostgreSQL). El modo builtin usa siempre la base integrada. El modo matrix requiere un servidor de origen Matrix (Tuwunel). El modo none desactiva Chat para esta organización.",
      options: { "auto": "Selección automática", "builtin": "Base de datos integrada", "matrix": "Matrix", "none": "Desactivar Chat" },
    },
    "chat.matrix.url": {
      label: "Servidor de origen Matrix (opcional)",
      description: "Dirección del servidor de origen Matrix (Tuwunel) de la organización, accesible solo desde el servidor del espacio de trabajo. Deja el campo vacío para usar Chat integrado. Si también configuras chat.matrix.jwtKey, Matrix sustituye a Chat integrado en esta organización.",
    },
    "chat.agents.inactiveDays": {
      label: "Días para considerar inactivo a un miembro del espacio",
      description: "Si un miembro no lee ni publica durante este plazo, el agente propone a los administradores que revisen su situación. Por defecto son 90 días. El agente no elimina a nadie.",
    },
    "chat.agents.welcomeBatchSeconds": {
      label: "Intervalo para agrupar bienvenidas del agente (segundos)",
      description: "Los miembros que se unan al mismo espacio en este intervalo reciben una bienvenida conjunta con las reglas del espacio. Por defecto son 600 segundos (10 minutos).",
    },
    "chat.historyDefault": {
      label: "Historial de conversaciones predeterminado",
      description: "Define si el historial se activa o desactiva de forma predeterminada en los espacios y las conversaciones nuevos.",
      options: { "on": "Activado", "off": "Desactivado" },
    },
    "chat.historyDefaultLocked": {
      label: "Bloquear la configuración del historial de conversaciones",
      description: "Si se activa, los miembros y los administradores de espacios no pueden activar ni desactivar el historial de cada conversación.",
    },
    "chat.historyToggleAllowedBy": {
      label: "Quién puede cambiar el historial de conversaciones",
      description: "Si el ajuste está desbloqueado, participants permite activar o desactivar el historial de cada conversación a los gestores de espacios, los participantes que no sean invitados en conversaciones directas o de grupo y los administradores de la organización. Con managers pueden hacerlo los gestores de espacios y los administradores de la organización. Con admins, solo estos últimos.",
      options: { "participants": "Participantes", "managers": "Gestores", "admins": "Administradores" },
    },
    "chat.historyOffExpiryHours": {
      label: "Caducidad de mensajes sin historial (horas)",
      description: "Horas hasta que caducan automáticamente los mensajes normales enviados con el historial desactivado. De 1 a 168, con 24 por defecto como en Google Chat.",
    },
    "chat.messageExpiryDays": {
      label: "Caducidad automática de los mensajes de la organización (días)",
      description: "Días hasta que los mensajes de Chat de la organización caducan automáticamente según la política de conservación. El valor 0 desactiva la caducidad. Las retenciones legales y reglas de conservación vigentes siempre impiden su eliminación.",
    },
    "chat.emojiUploads": {
      label: "Permitir que los miembros suban emojis",
      description: "Los miembros pueden subir emojis personalizados de Chat para la organización. Los administradores siempre pueden hacerlo.",
    },
    "chat.emojiReview": {
      label: "Revisar los emojis que suben los miembros",
      description: "Un administrador debe aprobar los nuevos emojis que suban los miembros antes de que se puedan usar en mensajes y reacciones.",
    },
    "chat.autoAcceptInvitations": {
      label: "Aceptar invitaciones de chat automáticamente",
      description: "Si se activa, los miembros invitados se unen automáticamente a los espacios internos y conversaciones directas de la organización. Si se desactiva, las invitaciones quedan pendientes hasta que las acepten o rechacen.",
    },
    "chat.externalMessaging": {
      label: "Política de mensajes externos",
      description: "Regula las conversaciones directas y de grupo con invitados externos. off las bloquea, trusted_domains solo permite invitados de dominios de socios de confianza y anyone permite a todos los invitados admitidos.",
      options: { "off": "Desactivada", "trusted_domains": "Solo dominios de confianza", "anyone": "Cualquier persona" },
    },
    "chat.externalSpaces": {
      label: "Política de espacios externos",
      description: "La opción off impide crear espacios externos o añadir miembros externos. trusted_domains solo permite invitados de dominios de socios de confianza y anyone permite a todos los invitados admitidos.",
      options: { "off": "Desactivada", "trusted_domains": "Solo dominios de confianza", "anyone": "Cualquier persona" },
    },
    "chat.fileSharing": {
      label: "Uso compartido de archivos en conversaciones",
      description: "Regula cómo adjuntar, subir y dar acceso a archivos de Drive en Chat. all lo permite en todas las conversaciones, internal_only excluye las que tienen miembros externos y off impide compartir archivos en todas.",
      options: { "off": "Desactivado", "internal_only": "Solo conversaciones internas", "all": "Todas las conversaciones" },
    },
    "chat.externalFileSharing": {
      label: "Permitir compartir archivos en conversaciones externas",
      description: "Si se desactiva, no se pueden adjuntar ni subir archivos ni dar acceso a ellos en conversaciones con miembros externos o que admitan invitados.",
    },
    "chat.thirdPartyApps": {
      label: "Aplicaciones de Chat de terceros",
      description: "Aplicaciones y conectores de terceros en espacios y conversaciones. allowed permite las aplicaciones aprobadas según identity.appAccess, trusted_only solo las de confianza para el administrador y off las desactiva todas.",
      options: { "off": "Desactivadas", "trusted_only": "Solo aplicaciones de confianza", "allowed": "Permitidas" },
    },
    "chat.thirdPartyApps.allowlist": {
      label: "Aplicaciones de Chat de terceros de confianza",
      description: "IDs de los conectores y aplicaciones de terceros autorizados expresamente en Chat cuando chat.thirdPartyApps tiene el valor trusted_only.",
    },
    "chat.messageTakeBack": {
      label: "Modo de retirada de mensajes",
      description: "Con remove (predeterminado), el autor puede eliminar sus mensajes en cualquier momento. Con recall solo puede retirarlos dentro del plazo y queda un aviso visible.",
      options: { "remove": "Eliminar mensaje", "recall": "Retirada con límite de tiempo" },
    },
    "chat.recallWindowMinutes": {
      label: "Plazo para retirar mensajes (minutos)",
      description: "Minutos tras el envío en los que el autor puede retirar un mensaje en modo de retirada. De 2 a 10080, con 1440 por defecto (24 horas).",
    },
    "chat.recallReedit": {
      label: "Permitir volver a editar mensajes retirados",
      description: "Permite al autor recuperar el texto en el cuadro de redacción para editarlo durante un breve periodo tras retirar el mensaje.",
    },
    "chat.recallReeditMinutes": {
      label: "Plazo para editar tras retirar un mensaje (minutos)",
      description: "Minutos durante los que la aplicación permite volver a editar el texto tras retirarlo. De 1 a 60, con 5 por defecto.",
    },
    "chat.messageEditEnabled": {
      label: "Permitir editar los mensajes propios",
      description: "Permite editar los mensajes normales propios tras enviarlos. Activado por defecto.",
    },
    "chat.messageEditWindowMinutes": {
      label: "Plazo para editar mensajes (minutos)",
      description: "Minutos para editar mensajes normales propios tras enviarlos. 0 sin límite, máximo 10080 (7 días).",
    },
    "chat.messageDeleteEnabled": {
      label: "Permitir eliminar los mensajes propios",
      description: "Permite eliminar los mensajes normales propios tras enviarlos. Activado por defecto. Los gestores de espacios y administradores de la organización no tienen límite de tiempo.",
    },
    "chat.messageDeleteWindowMinutes": {
      label: "Plazo para eliminar mensajes (minutos)",
      description: "Minutos para eliminar mensajes normales propios tras enviarlos. 0 sin límite, máximo 10080 (7 días). Los gestores de espacios y administradores de la organización no tienen límite de tiempo.",
    },
    "chat.ephemeral.enabled": {
      label: "Conversaciones efímeras",
      description: "Permite iniciar conversaciones efímeras entre dos personas en texto sin formato, separadas de los mensajes directos normales. Desactivado por defecto.",
    },
    "chat.ephemeral.minReadSeconds": {
      label: "Tiempo mínimo hasta el borrado tras la lectura (segundos)",
      description: "Plazo mínimo permitido para el borrado automático tras la lectura en conversaciones efímeras. De 5 a 604800 segundos, con 5 por defecto.",
    },
    "chat.ephemeral.maxReadSeconds": {
      label: "Tiempo máximo hasta el borrado tras la lectura (segundos)",
      description: "Plazo máximo permitido para el borrado automático tras la lectura en conversaciones efímeras. De 5 a 2592000 segundos, con 604800 por defecto (7 días).",
    },
    "chat.ephemeral.defaultReadSeconds": {
      label: "Tiempo predeterminado hasta el borrado tras la lectura (segundos)",
      description: "Plazo propuesto para el borrado automático tras la lectura en nuevas conversaciones efímeras. De 5 a 2592000 segundos, con 30 por defecto.",
    },
    "chat.ephemeral.minUnreadSeconds": {
      label: "Conservación mínima de mensajes sin leer (segundos)",
      description: "Plazo mínimo permitido para conservar mensajes sin leer en conversaciones efímeras. De 60 a 2592000 segundos, con 300 por defecto (5 minutos).",
    },
    "chat.ephemeral.maxUnreadSeconds": {
      label: "Conservación máxima de mensajes sin leer (segundos)",
      description: "Plazo máximo permitido para conservar mensajes sin leer en conversaciones efímeras. De 60 a 2592000 segundos, con 604800 por defecto (7 días).",
    },
    "chat.ephemeral.defaultUnreadSeconds": {
      label: "Conservación predeterminada de mensajes sin leer (segundos)",
      description: "Plazo propuesto para conservar mensajes sin leer en nuevas conversaciones efímeras. De 60 a 2592000 segundos, con 86400 por defecto (24 horas).",
    },
    "chat.linkCards.workspace": {
      label: "Tarjetas de enlaces del espacio de trabajo",
      description: "Muestra en Chat tarjetas para los enlaces reconocidos a archivos y recursos del espacio de trabajo tras comprobar los permisos.",
    },
    "chat.readReceipts": {
      label: "Confirmaciones de lectura",
      description: "Deja que cada persona decida si envía confirmaciones de lectura o impón su activación o desactivación en toda la organización.",
      options: { "personal": "A elección de cada persona", "on": "Siempre activadas", "off": "Siempre desactivadas" },
    },
    "chat.linkPreviews.outside": {
      label: "Vista previa de enlaces externos",
      description: "El servidor obtiene una tarjeta de vista previa de los enlaces https externos para el remitente y guarda las imágenes en el almacenamiento de objetos del espacio de trabajo. Los lectores nunca se conectan directamente a los sitios externos.",
    },
    "chat.linkPreviews.withGuests": {
      label: "Vista previa de enlaces externos en conversaciones con invitados",
      description: "Si se desactiva, no se generan vistas previas de enlaces externos en conversaciones con invitados o miembros externos.",
    },
    "chat.linkPreviews.blockedDomains": {
      label: "Dominios bloqueados para la vista previa de enlaces",
      description: "Dominios y subdominios de los que el servidor de Chat nunca obtiene vistas previas de enlaces externos.",
    },
    "chat.linkPreviews.allowedDomains": {
      label: "Dominios permitidos para la vista previa de enlaces",
      description: "Lista opcional de dominios permitidos para la vista previa de enlaces externos. Déjala vacía para permitir todos los dominios https públicos no bloqueados.",
    },
    "chat.screenshots.enabled": {
      label: "Capturas de pantalla desde el cuadro de redacción",
      description: "Permite capturar una pestaña, ventana o pantalla al redactar, recortar y anotar la imagen y añadirla al mensaje. Se guarda en el Drive del remitente como una imagen pegada. Activado por defecto. Este botón, habitual en otras aplicaciones de chat, no está en Google Chat.",
    },
    "chat.screenRecording.enabled": {
      label: "Grabación de pantalla desde el cuadro de redacción",
      description: "Permite grabar una pestaña, ventana o pantalla con voz opcional y añadir el vídeo al mensaje. No está disponible durante las llamadas, donde la grabación de la reunión avisa a todos. Activado por defecto.",
    },
    "chat.screenRecording.maxSeconds": {
      label: "Duración máxima de la grabación de pantalla (segundos)",
      description: "Duración máxima al redactar, de 10 a 1800 segundos. Los 180 segundos predeterminados equivalen a los 3 minutos de Google Chat y el límite a los 30 minutos de la grabadora de pantalla de Google Vids.",
    },
    "chat.videoMessages.enabled": {
      label: "Mensajes de vídeo",
      description: "Ofrece mensajes de vídeo en el menú de grabación. Los miembros pueden grabar con cámara y micrófono, ver el vídeo, repetir la grabación o enviarlo. Se guarda en el Drive del remitente como cualquier archivo subido. Activado por defecto, como en Google Chat.",
    },
    "chat.videoMessage.maxSeconds": {
      label: "Duración máxima del mensaje de vídeo (segundos)",
      description: "Duración máxima de 10 a 180 segundos. El valor predeterminado y el límite son 3 minutos, como en Google Chat.",
    },
    "chat.linkPreviews.cacheMinutes": {
      label: "Duración de la caché de vistas previas de enlaces externos (minutos)",
      description: "Minutos que cada organización guarda en caché las vistas previas de enlaces externos obtenidas. 0 desactiva la caché, 60 minutos por defecto.",
    },
    "chat.linkPreviews.personal": {
      label: "Vista previa de los enlaces externos que envío",
      description: "Si desactivas esta preferencia personal, los enlaces https externos que envíes se mostrarán como enlaces simples sin tarjeta de vista previa.",
    },
    "chat.notificationPauseMinutes": {
      label: "Duración de No molestar en Chat",
      description: "Duraciones predefinidas en minutos para pausar todas las notificaciones de Chat.",
    },
    "chat.quickReactions": {
      label: "Reacciones rápidas",
      description: "Al pasar el cursor sobre un mensaje, la barra muestra los 3 últimos emojis usados y completa los huecos con emojis predeterminados.",
    },
    "chat.matrix.jwtKey": {
      label: "Clave del servidor de mensajería",
      description: "Clave de [global.jwt] que usa el servidor de mensajería para verificar los inicios de sesión del espacio de trabajo. Los usuarios no inician sesión directamente en ese servidor.",
    },
    "chat.matrix.jwtIssuer": {
      label: "Emisor de credenciales de acceso",
      description: "Emisor que el servidor de mensajería espera en las credenciales del espacio de trabajo. Corresponde a issuer en [global.jwt].",
    },
    "chat.matrix.jwtAudience": {
      label: "Destinatario de credenciales de acceso",
      description: "Destinatario que el servidor de mensajería espera en las credenciales del espacio de trabajo. Corresponde a audience en [global.jwt].",
    },
    "chat.guests.allowed": {
      label: "Acceso de invitados a Chat",
      description: "Activado de forma predeterminada. Al desactivarlo, todos los invitados pierden de inmediato el acceso a Chat. Los miembros conservan sus conversaciones. Es la opción predeterminada del chat externo en Google Workspace.",
    },
    "chat.guests.whoMayAdd": {
      label: "Quién puede añadir invitados",
      description: "En los espacios que admiten invitados, puedes impedir que se añadan o permitirlo solo a los administradores o a todos los miembros. Por defecto se permite a todos los miembros.",
      options: { "none": "Nadie", "managers": "Solo administradores", "members": "Todos los miembros" },
    },
    "chat.guests.domains": {
      label: "Dominios de invitados",
      description: "Dominios de correo de los invitados que se pueden añadir, como partner.example. Deja el campo vacío para permitir todos los dominios de invitados admitidos por la organización.",
    },
    "chat.guests.directMessages": {
      label: "Mensajes directos iniciados por invitados",
      description: "Permite a los invitados iniciar una conversación directa con un miembro de la organización.",
    },
    "chat.guests.createSpaces": {
      label: "Creación de espacios por invitados",
      description: "Permite a los invitados crear sus propios espacios. Desactivado de forma predeterminada.",
    },
    "chat.guests.fileRole": {
      label: "Permiso máximo de invitados en archivos compartidos",
      description: "Nivel máximo de acceso que reciben los invitados al compartir un archivo con la conversación en la que participan.",
      options: { "viewer": "Lector", "commenter": "Comentador", "editor": "Editor" },
    },
    "chat.history.mode": {
      label: "Historial visible para nuevos miembros",
      description: "Historial que ven los nuevos miembros de una conversación de grupo o un espacio. Por defecto ven todos los mensajes. Quien los añade puede cambiar el alcance si el ajuste no está bloqueado.",
      options: { "none": "Ningún mensaje", "last": "Mensajes recientes", "all": "Todos los mensajes" },
    },
    "chat.history.count": {
      label: "Número de mensajes anteriores para nuevos miembros",
      description: "Número de mensajes que ven por defecto los nuevos miembros al elegir «Mensajes recientes».",
    },
    "chat.history.maxCount": {
      label: "Máximo de mensajes anteriores para nuevos miembros",
      description: "Número máximo de mensajes que pueden mostrarse a los nuevos miembros al elegir «Mensajes recientes».",
    },
    "chat.history.locked": {
      label: "Bloquear el historial de nuevos miembros",
      description: "Si se activa, al añadir miembros debe usarse el alcance definido aquí y no se puede elegir otro.",
    },
    "chat.history.guestMode": {
      label: "Historial visible para invitados",
      description: "Historial que pueden ver los invitados al unirse a un espacio. Por defecto no se muestran mensajes anteriores.",
      options: { "none": "Ningún mensaje", "last": "Mensajes recientes", "all": "Todos los mensajes" },
    },
    "chat.history.guestCount": {
      label: "Número de mensajes anteriores para invitados",
      description: "Número de mensajes que ven por defecto los invitados al elegir «Mensajes recientes».",
    },
    "chat.history.guestMaxCount": {
      label: "Máximo de mensajes anteriores para invitados",
      description: "Número máximo de mensajes anteriores que pueden mostrarse al añadir un invitado.",
    },
    "chat.history.guestLocked": {
      label: "Bloquear el historial de invitados",
      description: "Si se activa, al añadir invitados debe usarse el alcance definido aquí y no se puede elegir otro.",
    },
    "chat.retention.directDays": {
      label: "Días de conservación de mensajes directos y de grupo",
      description: "Al vencer el plazo, los mensajes se eliminan para todos. Usa 0 para conservarlos indefinidamente. Este también es el comportamiento predeterminado de Google Workspace.",
    },
    "chat.retention.spaceDays": {
      label: "Días de conservación de mensajes de espacios",
      description: "Al vencer el plazo, los mensajes de los espacios se eliminan para todos. Usa 0 para conservarlos indefinidamente. Este también es el comportamiento predeterminado de Google Workspace.",
    },
    "chat.messages.perMinute": {
      label: "Mensajes por minuto",
      description: "Mensajes que una persona puede enviar por minuto. El valor predeterminado es 60. Coincide con el límite de escrituras por minuto y espacio de Google Chat API.",
    },
    "chat.forward.outsideScope": {
      label: "Conversaciones que permiten reenvíos externos",
      description: "Permite los reenvíos externos desde todas las conversaciones, solo desde grupos y espacios vinculados expresamente a los departamentos elegidos o desde ninguna.",
      options: { "none": "Prohibir reenvíos", "groups": "Conversaciones de departamentos seleccionados", "all": "Todas las conversaciones" },
    },
    "chat.forward.allowedDepartments": {
      label: "Departamentos que pueden reenviar al exterior",
      description: "Introduce los ID de los grupos de la organización. En el modo de departamentos seleccionados, solo se permiten reenvíos externos desde conversaciones vinculadas expresamente a esos grupos. Una lista vacía los prohíbe todos.",
    },
    "chat.forward.roomsWithGuests": {
      label: "Permitir reenvíos externos desde conversaciones con invitados",
      description: "Si se desactiva, ni los miembros pueden reenviar al exterior desde conversaciones con invitados. Los invitados nunca pueden reenviar al exterior.",
    },
    "chat.forward.allowedDestinations": {
      label: "Destinos externos permitidos por conversación",
      description: "Cada entrada es una matriz JSON de dos cadenas, el ID de origen y el de destino. Una lista vacía los prohíbe todos. * indica todos los destinos configurados que admite su política de audiencia.",
    },
    "chat.forward.copyTargets": {
      label: "Destinos externos que pueden recibir copias de archivos",
      description: "Introduce los ID de destino permitidos del espacio de trabajo o * para todos los destinos configurados. Si la lista está vacía, solo se reenvían enlaces protegidos de Drive.",
    },
    "chat.forward.maxCopyBytes": {
      label: "Tamaño máximo de una copia reenviada en bytes",
      description: "Usa un valor positivo para reenviar copias de archivos dentro del límite a los destinos elegidos. Con 0 solo se reenvían enlaces.",
    },
    "chat.voiceMessages": {
      label: "Mensajes de voz",
      description: "Permite enviar mensajes de voz. La grabación se guarda con el mensaje. Si eliges un modelo de voz para chat.voiceMessage, la transcripción será el texto del mensaje. La entrada por voz se configura aparte en chat.voice. Activado por defecto.",
    },
    "chat.agents.managedMode": {
      label: "Modo gestionado de los agentes de espacios",
      description: "Permite a los administradores activar el modo gestionado para que el agente responda y actúe sin que lo mencionen. Si se desactiva, un miembro debe mencionarlo primero.",
    },
    "chat.agents.waitSeconds": {
      label: "Espera antes de una respuesta espontánea del agente (segundos)",
      description: "En modo gestionado, el agente espera a que respondan los miembros antes de intervenir.",
    },
    "chat.agents.perHour": {
      label: "Límite de mensajes espontáneos del agente por hora",
      description: "Mensajes por hora que el agente puede enviar sin mención en un mismo espacio. Al alcanzar el límite se pausan estos envíos y se avisa a quien lo designó y a los administradores.",
    },
    "chat.agents.perDay": {
      label: "Límite diario de mensajes espontáneos del agente",
      description: "Mensajes al día que el agente puede enviar sin mención en un mismo espacio.",
    },
    "chat.agents.perThread": {
      label: "Límite de respuestas espontáneas del agente por hilo",
      description: "Veces que el agente puede responder por iniciativa propia en un hilo hasta que alguien vuelva a escribir.",
    },
    "chat.agents.digestTime": {
      label: "Hora de creación del resumen del espacio",
      description: "Indica la hora de creación del resumen diario o semanal en formato HH:MM en la zona horaria de la organización.",
    },
    "chat.agents.digestWeekday": {
      label: "Día del resumen semanal del espacio",
      description: "1 corresponde al lunes y 7 al domingo. Por defecto se usa el primer día laborable de la semana.",
    },
    "chat.agents.quietDays": {
      label: "Días sin respuesta para cerrar un hilo",
      description: "Tras este número de días sin respuesta, un hilo largo se considera cerrado y el agente en modo gestionado publica la conclusión.",
    },
    "chat.agents.quietReplies": {
      label: "Respuestas necesarias para el cierre automático del hilo",
      description: "Solo los hilos con al menos este número de respuestas se cierran automáticamente tras un periodo largo sin actividad.",
    },
    "chat.agents.todoWeeklyTime": {
      label: "Hora de publicación de la lista semanal de tareas del espacio",
      description: "Indica en formato HH:MM y en la zona horaria de la organización cuándo publica el agente la lista semanal de tareas pendientes.",
    },
    "chat.agents.todoWeeklyWeekday": {
      label: "Día de publicación de la lista semanal de tareas del espacio",
      description: "1 corresponde al lunes y 7 al domingo. Por defecto se usa el primer día laborable de la semana.",
    },
    "chat.agents.todoDueDayTime": {
      label: "Hora del recordatorio el día de vencimiento",
      description: "Para las tareas del espacio con fecha sin hora, indica la hora del recordatorio de ese día en formato HH:MM en la zona horaria de la organización.",
    },
    "chat.notifications.text": {
      label: "Mostrar el texto del mensaje en las notificaciones",
      description: "Si se desactiva, solo se muestran el remitente y la conversación. Las notificaciones push del móvil nunca incluyen el texto del mensaje.",
    },
  },
  "ca-ES": {
    "chat.agents.allowed": {
      label: "Agents dels espais",
      description: "Permet als gestors de l’espai designar un agent dedicat, personal o autoritzat de l’organització. En desactivar-ho, se suspenen els agents existents i se’n conserva la configuració.",
    },
    "chat.provider": {
      label: "Sistema d’emmagatzematge del Xat",
      description: "Tria on es desen els missatges i els enregistraments de veu del Xat. El mode auto (predeterminat) utilitza Matrix si s’ha configurat chat.matrix.url i, si no, la base de dades integrada de l’espai de treball (SQLite/PostgreSQL). El mode builtin utilitza sempre la base integrada. El mode matrix requereix un servidor d’origen Matrix (Tuwunel). El mode none desactiva el Xat per a aquesta organització.",
      options: { "auto": "Selecció automàtica", "builtin": "Base de dades integrada", "matrix": "Matrix", "none": "Desactiva el Xat" },
    },
    "chat.matrix.url": {
      label: "Servidor d’origen Matrix (opcional)",
      description: "Adreça del servidor d’origen Matrix (Tuwunel) de l’organització, accessible només des del servidor de l’espai de treball. Deixa el camp buit per utilitzar el Xat integrat. Si també configures chat.matrix.jwtKey, Matrix substitueix el Xat integrat en aquesta organització.",
    },
    "chat.agents.inactiveDays": {
      label: "Dies per considerar inactiu un membre de l’espai",
      description: "Si un membre no llegeix ni publica durant aquest termini, l’agent proposa als gestors que en revisin la situació. Per defecte són 90 dies. L’agent no elimina ningú.",
    },
    "chat.agents.welcomeBatchSeconds": {
      label: "Interval per agrupar benvingudes de l’agent (segons)",
      description: "Els membres que s’uneixin al mateix espai en aquest interval reben una benvinguda conjunta amb les regles de l’espai. Per defecte són 600 segons (10 minuts).",
    },
    "chat.historyDefault": {
      label: "Historial de converses predeterminat",
      description: "Determina si l’historial està activat o desactivat per defecte als espais i les converses nous.",
      options: { "on": "Activat", "off": "Desactivat" },
    },
    "chat.historyDefaultLocked": {
      label: "Bloqueja la configuració de l’historial de converses",
      description: "Si s’activa, els membres i els gestors d’espais no poden activar ni desactivar l’historial de cada conversa.",
    },
    "chat.historyToggleAllowedBy": {
      label: "Qui pot canviar l’historial de converses",
      description: "Si l’opció no està bloquejada, participants permet canviar l’estat de l’historial de cada conversa als gestors d’espais, als participants que no siguin convidats en converses directes o de grup i als administradors de l’organització. Amb managers ho poden fer els gestors d’espais i els administradors de l’organització. Amb admins, només aquests darrers.",
      options: { "participants": "Participants", "managers": "Gestors", "admins": "Administradors" },
    },
    "chat.historyOffExpiryHours": {
      label: "Caducitat dels missatges sense historial (hores)",
      description: "Hores fins que caduquen automàticament els missatges normals enviats amb l’historial desactivat. D’1 a 168, amb 24 per defecte com a Google Chat.",
    },
    "chat.messageExpiryDays": {
      label: "Caducitat automàtica dels missatges de l’organització (dies)",
      description: "Dies fins que els missatges de Xat de l’organització caduquen automàticament segons la política de conservació. El valor 0 desactiva la caducitat. Les retencions legals i les regles de conservació vigents sempre n’impedeixen la supressió.",
    },
    "chat.emojiUploads": {
      label: "Permet que els membres pengin emojis",
      description: "Els membres poden penjar emojis personalitzats de Xat per a l’organització. Els administradors sempre ho poden fer.",
    },
    "chat.emojiReview": {
      label: "Revisa els emojis que pengen els membres",
      description: "Un administrador ha d’aprovar els emojis nous que pengin els membres abans de poder-los fer servir en missatges i reaccions.",
    },
    "chat.autoAcceptInvitations": {
      label: "Accepta automàticament les invitacions de xat",
      description: "Si s’activa, els membres convidats s’uneixen automàticament als espais interns i les converses directes de l’organització. Si es desactiva, les invitacions queden pendents fins que les acceptin o les rebutgin.",
    },
    "chat.externalMessaging": {
      label: "Política de missatges externs",
      description: "Regula les converses directes i de grup amb convidats externs. off les bloqueja, trusted_domains només admet convidats de dominis de socis de confiança i anyone permet tots els convidats admesos.",
      options: { "off": "Desactivada", "trusted_domains": "Només dominis de confiança", "anyone": "Qualsevol persona" },
    },
    "chat.externalSpaces": {
      label: "Política d’espais externs",
      description: "L’opció off impedeix crear espais externs o afegir membres externs. trusted_domains només admet convidats de dominis de socis de confiança i anyone permet tots els convidats admesos.",
      options: { "off": "Desactivada", "trusted_domains": "Només dominis de confiança", "anyone": "Qualsevol persona" },
    },
    "chat.fileSharing": {
      label: "Compartició de fitxers a les converses",
      description: "Regula com s’adjunten, es pengen i es concedeixen permisos sobre els fitxers de Drive al Xat. all ho permet a totes les converses, internal_only exclou les que tenen membres externs i off impedeix compartir fitxers a totes.",
      options: { "off": "Desactivada", "internal_only": "Només converses internes", "all": "Totes les converses" },
    },
    "chat.externalFileSharing": {
      label: "Permet compartir fitxers en converses externes",
      description: "Si es desactiva, no es poden adjuntar ni penjar fitxers ni donar-hi accés en converses amb membres externs o que admetin convidats.",
    },
    "chat.thirdPartyApps": {
      label: "Aplicacions de Xat de tercers",
      description: "Aplicacions i connectors de tercers en espais i converses. allowed permet les aplicacions aprovades segons identity.appAccess, trusted_only només les de confiança per a l’administrador i off les desactiva totes.",
      options: { "off": "Desactivades", "trusted_only": "Només aplicacions de confiança", "allowed": "Permeses" },
    },
    "chat.thirdPartyApps.allowlist": {
      label: "Aplicacions de Xat de tercers de confiança",
      description: "Identificadors dels connectors i les aplicacions de tercers permesos explícitament al Xat quan chat.thirdPartyApps té el valor trusted_only.",
    },
    "chat.messageTakeBack": {
      label: "Mode de retirada de missatges",
      description: "Amb remove (per defecte), l’autor pot suprimir els seus missatges en qualsevol moment. Amb recall només els pot retirar dins del termini i en queda un avís visible.",
      options: { "remove": "Suprimeix el missatge", "recall": "Retirada amb límit de temps" },
    },
    "chat.recallWindowMinutes": {
      label: "Termini per retirar missatges (minuts)",
      description: "Minuts després de l’enviament en què l’autor pot retirar un missatge en mode de retirada. De 2 a 10080, amb 1440 per defecte (24 hores).",
    },
    "chat.recallReedit": {
      label: "Permet tornar a editar els missatges retirats",
      description: "Permet a l’autor recuperar el text al quadre de redacció per editar-lo durant una estona després de retirar el missatge.",
    },
    "chat.recallReeditMinutes": {
      label: "Termini per editar després de retirar un missatge (minuts)",
      description: "Minuts durant els quals l’aplicació permet tornar a editar el text després de retirar-lo. D’1 a 60, amb 5 per defecte.",
    },
    "chat.messageEditEnabled": {
      label: "Permet editar els missatges propis",
      description: "Permet editar els missatges normals propis després d’enviar-los. Activat per defecte.",
    },
    "chat.messageEditWindowMinutes": {
      label: "Termini per editar missatges (minuts)",
      description: "Minuts per editar missatges normals propis després d’enviar-los. 0 sense límit, màxim 10080 (7 dies).",
    },
    "chat.messageDeleteEnabled": {
      label: "Permet suprimir els missatges propis",
      description: "Permet suprimir els missatges normals propis després d’enviar-los. Activat per defecte. Els gestors d’espais i administradors de l’organització no tenen límit de temps.",
    },
    "chat.messageDeleteWindowMinutes": {
      label: "Termini per suprimir missatges (minuts)",
      description: "Minuts per suprimir missatges normals propis després d’enviar-los. 0 sense límit, màxim 10080 (7 dies). Els gestors d’espais i administradors de l’organització no tenen límit de temps.",
    },
    "chat.ephemeral.enabled": {
      label: "Converses efímeres",
      description: "Permet iniciar converses efímeres entre dues persones en text sense format, separades dels missatges directes normals. Desactivat per defecte.",
    },
    "chat.ephemeral.minReadSeconds": {
      label: "Temps mínim fins a la supressió després de llegir (segons)",
      description: "Temps mínim permès per a la supressió automàtica després de llegir en converses efímeres. De 5 a 604800 segons, amb 5 per defecte.",
    },
    "chat.ephemeral.maxReadSeconds": {
      label: "Temps màxim fins a la supressió després de llegir (segons)",
      description: "Temps màxim permès per a la supressió automàtica després de llegir en converses efímeres. De 5 a 2592000 segons, amb 604800 per defecte (7 dies).",
    },
    "chat.ephemeral.defaultReadSeconds": {
      label: "Temps predeterminat fins a la supressió després de llegir (segons)",
      description: "Temps proposat per a la supressió automàtica després de llegir en converses efímeres noves. De 5 a 2592000 segons, amb 30 per defecte.",
    },
    "chat.ephemeral.minUnreadSeconds": {
      label: "Conservació mínima dels missatges no llegits (segons)",
      description: "Temps mínim permès per conservar missatges no llegits en converses efímeres. De 60 a 2592000 segons, amb 300 per defecte (5 minuts).",
    },
    "chat.ephemeral.maxUnreadSeconds": {
      label: "Conservació màxima dels missatges no llegits (segons)",
      description: "Temps màxim permès per conservar missatges no llegits en converses efímeres. De 60 a 2592000 segons, amb 604800 per defecte (7 dies).",
    },
    "chat.ephemeral.defaultUnreadSeconds": {
      label: "Conservació predeterminada dels missatges no llegits (segons)",
      description: "Temps proposat per conservar missatges no llegits en converses efímeres noves. De 60 a 2592000 segons, amb 86400 per defecte (24 hores).",
    },
    "chat.linkCards.workspace": {
      label: "Targetes d’enllaços de l’espai de treball",
      description: "Mostra al Xat targetes per als enllaços reconeguts a fitxers i recursos de l’espai de treball després de comprovar els permisos.",
    },
    "chat.readReceipts": {
      label: "Confirmacions de lectura",
      description: "Deixa que cadascú decideixi si envia confirmacions de lectura o imposa que estiguin activades o desactivades a tota l’organització.",
      options: { "personal": "A elecció de cadascú", "on": "Sempre activades", "off": "Sempre desactivades" },
    },
    "chat.linkPreviews.outside": {
      label: "Previsualització d’enllaços externs",
      description: "El servidor obté una targeta de previsualització dels enllaços https externs per al remitent i desa les imatges a l’emmagatzematge d’objectes de l’espai de treball. Els lectors no es connecten mai directament als llocs externs.",
    },
    "chat.linkPreviews.withGuests": {
      label: "Previsualització d’enllaços externs en converses amb convidats",
      description: "Si es desactiva, no es generen previsualitzacions d’enllaços externs en converses amb convidats o membres externs.",
    },
    "chat.linkPreviews.blockedDomains": {
      label: "Dominis bloquejats per a la previsualització d’enllaços",
      description: "Dominis i subdominis dels quals el servidor de Xat no obté mai previsualitzacions d’enllaços externs.",
    },
    "chat.linkPreviews.allowedDomains": {
      label: "Dominis permesos per a la previsualització d’enllaços",
      description: "Llista opcional de dominis permesos per previsualitzar enllaços externs. Deixa-la buida per permetre tots els dominis https públics no bloquejats.",
    },
    "chat.screenshots.enabled": {
      label: "Captures de pantalla des del quadre de redacció",
      description: "Permet capturar una pestanya, finestra o pantalla en redactar, retallar i anotar la imatge i afegir-la al missatge. Es desa al Drive del remitent com una imatge enganxada. Activat per defecte. Aquest botó, habitual en altres eines de xat, no és a Google Chat.",
    },
    "chat.screenRecording.enabled": {
      label: "Enregistrament de pantalla des del quadre de redacció",
      description: "Permet enregistrar una pestanya, finestra o pantalla amb veu opcional i afegir el vídeo al missatge. No està disponible durant les trucades, en què l’enregistrament de la reunió avisa tothom. Activat per defecte.",
    },
    "chat.screenRecording.maxSeconds": {
      label: "Durada màxima de l’enregistrament de pantalla (segons)",
      description: "Durada màxima en redactar, de 10 a 1800 segons. Els 180 segons predeterminats equivalen als 3 minuts de Google Chat i el límit als 30 minuts de l’enregistrador de pantalla de Google Vids.",
    },
    "chat.videoMessages.enabled": {
      label: "Missatges de vídeo",
      description: "Ofereix missatges de vídeo al menú d’enregistrament. Els membres poden enregistrar amb càmera i micròfon, veure el vídeo, repetir-lo o enviar-lo. Es desa al Drive del remitent com qualsevol fitxer penjat. Activat per defecte, com a Google Chat.",
    },
    "chat.videoMessage.maxSeconds": {
      label: "Durada màxima del missatge de vídeo (segons)",
      description: "Durada màxima de 10 a 180 segons. El valor predeterminat i el límit són 3 minuts, com a Google Chat.",
    },
    "chat.linkPreviews.cacheMinutes": {
      label: "Durada de la memòria cau de previsualitzacions d’enllaços externs (minuts)",
      description: "Minuts que cada organització desa a la memòria cau les previsualitzacions d’enllaços externs obtingudes. 0 desactiva la memòria cau, 60 minuts per defecte.",
    },
    "chat.linkPreviews.personal": {
      label: "Previsualitza els enllaços externs que envio",
      description: "Si desactives aquesta preferència personal, els enllaços https externs que enviïs es mostraran com a enllaços simples sense targeta de previsualització.",
    },
    "chat.notificationPauseMinutes": {
      label: "Durades del mode No molestis al Xat",
      description: "Durades predefinides en minuts per posar en pausa totes les notificacions de Xat.",
    },
    "chat.quickReactions": {
      label: "Reaccions ràpides",
      description: "En passar el cursor per un missatge, la barra mostra els 3 darrers emojis utilitzats i omple els buits amb emojis predeterminats.",
    },
    "chat.matrix.jwtKey": {
      label: "Clau del servidor de missatgeria",
      description: "Clau de [global.jwt] que el servidor de missatgeria utilitza per verificar els inicis de sessió de l’espai de treball. Els usuaris no inicien la sessió directament en aquest servidor.",
    },
    "chat.matrix.jwtIssuer": {
      label: "Emissor de credencials d’accés",
      description: "Emissor que el servidor de missatgeria espera a les credencials de l’espai de treball. Correspon a issuer de [global.jwt].",
    },
    "chat.matrix.jwtAudience": {
      label: "Destinatari de credencials d’accés",
      description: "Destinatari que el servidor de missatgeria espera a les credencials de l’espai de treball. Correspon a audience de [global.jwt].",
    },
    "chat.guests.allowed": {
      label: "Accés dels convidats al Xat",
      description: "Activat per defecte. Si el desactives, tots els convidats perden immediatament l’accés al Xat. Els membres conserven les converses. És l’opció predeterminada del xat extern de Google Workspace.",
    },
    "chat.guests.whoMayAdd": {
      label: "Qui pot afegir convidats",
      description: "Als espais que admeten convidats, pots impedir que se n’afegeixin o permetre-ho només als gestors o a tots els membres. Per defecte es permet a tots els membres.",
      options: { "none": "Ningú", "managers": "Només gestors", "members": "Tots els membres" },
    },
    "chat.guests.domains": {
      label: "Dominis dels convidats",
      description: "Dominis de correu dels convidats que es poden afegir, com ara partner.example. Deixa el camp buit per permetre tots els dominis de convidats admesos per l’organització.",
    },
    "chat.guests.directMessages": {
      label: "Missatges directes iniciats pels convidats",
      description: "Permet als convidats iniciar una conversa directa amb un membre de l’organització.",
    },
    "chat.guests.createSpaces": {
      label: "Creació d’espais pels convidats",
      description: "Permet als convidats crear els seus propis espais. Desactivat per defecte.",
    },
    "chat.guests.fileRole": {
      label: "Permís màxim dels convidats en fitxers compartits",
      description: "Nivell màxim d’accés que reben els convidats en compartir un fitxer amb la conversa en què participen.",
      options: { "viewer": "Lector", "commenter": "Comentador", "editor": "Editor" },
    },
    "chat.history.mode": {
      label: "Historial visible per als membres nous",
      description: "Historial que veuen els membres nous d’una conversa de grup o d’un espai. Per defecte veuen tots els missatges. Qui els afegeix pot canviar l’abast si el paràmetre no està bloquejat.",
      options: { "none": "Cap missatge", "last": "Missatges recents", "all": "Tots els missatges" },
    },
    "chat.history.count": {
      label: "Nombre de missatges anteriors per als membres nous",
      description: "Nombre de missatges que veuen per defecte els membres nous en triar «Missatges recents».",
    },
    "chat.history.maxCount": {
      label: "Màxim de missatges anteriors per als membres nous",
      description: "Nombre màxim de missatges que es poden mostrar als membres nous en triar «Missatges recents».",
    },
    "chat.history.locked": {
      label: "Bloqueja l’historial dels membres nous",
      description: "Si s’activa, en afegir membres cal fer servir l’abast definit aquí i no se’n pot triar cap altre.",
    },
    "chat.history.guestMode": {
      label: "Historial visible per als convidats",
      description: "Historial que poden veure els convidats en unir-se a un espai. Per defecte no es mostren missatges anteriors.",
      options: { "none": "Cap missatge", "last": "Missatges recents", "all": "Tots els missatges" },
    },
    "chat.history.guestCount": {
      label: "Nombre de missatges anteriors per als convidats",
      description: "Nombre de missatges que veuen per defecte els convidats en triar «Missatges recents».",
    },
    "chat.history.guestMaxCount": {
      label: "Màxim de missatges anteriors per als convidats",
      description: "Nombre màxim de missatges anteriors que es poden mostrar en afegir un convidat.",
    },
    "chat.history.guestLocked": {
      label: "Bloqueja l’historial dels convidats",
      description: "Si s’activa, en afegir convidats cal fer servir l’abast definit aquí i no se’n pot triar cap altre.",
    },
    "chat.retention.directDays": {
      label: "Dies de conservació dels missatges directes i de grup",
      description: "En acabar el termini, els missatges se suprimeixen per a tothom. Fes servir 0 per conservar-los indefinidament. Aquest també és el comportament predeterminat de Google Workspace.",
    },
    "chat.retention.spaceDays": {
      label: "Dies de conservació dels missatges dels espais",
      description: "En acabar el termini, els missatges dels espais se suprimeixen per a tothom. Fes servir 0 per conservar-los indefinidament. Aquest també és el comportament predeterminat de Google Workspace.",
    },
    "chat.messages.perMinute": {
      label: "Missatges per minut",
      description: "Missatges que una persona pot enviar per minut. El valor predeterminat és 60. Coincideix amb el límit d’escriptures per minut i espai de Google Chat API.",
    },
    "chat.forward.outsideScope": {
      label: "Converses que permeten reenviaments externs",
      description: "Permet els reenviaments externs des de totes les converses, només des de grups i espais vinculats explícitament als departaments triats o des de cap.",
      options: { "none": "Prohibeix els reenviaments", "groups": "Converses dels departaments seleccionats", "all": "Totes les converses" },
    },
    "chat.forward.allowedDepartments": {
      label: "Departaments que poden reenviar a l’exterior",
      description: "Introdueix els ID dels grups de l’organització. En el mode de departaments seleccionats, només es permeten reenviaments externs des de converses vinculades explícitament a aquests grups. Una llista buida els prohibeix tots.",
    },
    "chat.forward.roomsWithGuests": {
      label: "Permet reenviaments externs des de converses amb convidats",
      description: "Si es desactiva, ni els membres poden reenviar a l’exterior des de converses amb convidats. Els convidats mai no poden reenviar a l’exterior.",
    },
    "chat.forward.allowedDestinations": {
      label: "Destinacions externes permeses per conversa",
      description: "Cada entrada és una matriu JSON de dues cadenes, l’ID d’origen i el de destinació. Una llista buida ho prohibeix tot. * indica totes les destinacions configurades admeses per la política de públic.",
    },
    "chat.forward.copyTargets": {
      label: "Destinacions externes que poden rebre còpies de fitxers",
      description: "Introdueix els ID de destinació permesos de l’espai de treball o * per a totes les destinacions configurades. Si la llista és buida, només es reenvien enllaços protegits del Drive.",
    },
    "chat.forward.maxCopyBytes": {
      label: "Mida màxima d’una còpia reenviada en bytes",
      description: "Fes servir un valor positiu per reenviar còpies de fitxers dins del límit a les destinacions triades. Amb 0 només es reenvien enllaços.",
    },
    "chat.voiceMessages": {
      label: "Missatges de veu",
      description: "Permet enviar missatges de veu. L’enregistrament es desa amb el missatge. Si tries un model de veu per a chat.voiceMessage, la transcripció serà el text del missatge. L’entrada per veu es configura a part a chat.voice. Activat per defecte.",
    },
    "chat.agents.managedMode": {
      label: "Mode gestionat dels agents dels espais",
      description: "Permet als gestors activar el mode gestionat perquè l’agent respongui i actuï sense que l’esmentin. Si es desactiva, primer l’ha d’esmentar un membre.",
    },
    "chat.agents.waitSeconds": {
      label: "Espera abans d’una resposta espontània de l’agent (segons)",
      description: "En mode gestionat, l’agent espera que responguin els membres abans d’intervenir.",
    },
    "chat.agents.perHour": {
      label: "Límit de missatges espontanis de l’agent per hora",
      description: "Missatges per hora que l’agent pot enviar sense menció en un mateix espai. En arribar al límit se suspenen aquests enviaments i s’avisa qui l’ha designat i els gestors.",
    },
    "chat.agents.perDay": {
      label: "Límit diari de missatges espontanis de l’agent",
      description: "Missatges al dia que l’agent pot enviar sense menció en un mateix espai.",
    },
    "chat.agents.perThread": {
      label: "Límit de respostes espontànies de l’agent per fil",
      description: "Vegades que l’agent pot respondre per iniciativa pròpia en un fil fins que algú hi torni a escriure.",
    },
    "chat.agents.digestTime": {
      label: "Hora de creació del resum de l’espai",
      description: "Indica l’hora de creació del resum diari o setmanal en format HH:MM al fus horari de l’organització.",
    },
    "chat.agents.digestWeekday": {
      label: "Dia del resum setmanal de l’espai",
      description: "1 correspon a dilluns i 7 a diumenge. Per defecte s’utilitza el primer dia feiner de la setmana.",
    },
    "chat.agents.quietDays": {
      label: "Dies sense resposta per tancar un fil",
      description: "Després d’aquests dies sense resposta, un fil llarg es considera tancat i l’agent en mode gestionat en publica la conclusió.",
    },
    "chat.agents.quietReplies": {
      label: "Respostes necessàries per al tancament automàtic del fil",
      description: "Només els fils amb almenys aquest nombre de respostes es tanquen automàticament després d’un període llarg sense activitat.",
    },
    "chat.agents.todoWeeklyTime": {
      label: "Hora de publicació de la llista setmanal de tasques de l’espai",
      description: "Indica en format HH:MM i al fus horari de l’organització quan publica l’agent la llista setmanal de tasques pendents.",
    },
    "chat.agents.todoWeeklyWeekday": {
      label: "Dia de publicació de la llista setmanal de tasques de l’espai",
      description: "1 correspon a dilluns i 7 a diumenge. Per defecte s’utilitza el primer dia feiner de la setmana.",
    },
    "chat.agents.todoDueDayTime": {
      label: "Hora del recordatori el dia del venciment",
      description: "Per a les tasques de l’espai amb data sense hora, indica l’hora del recordatori d’aquell dia en format HH:MM al fus horari de l’organització.",
    },
    "chat.notifications.text": {
      label: "Mostra el text del missatge a les notificacions",
      description: "Si es desactiva, només es mostren el remitent i la conversa. Les notificacions automàtiques del mòbil mai no inclouen el text del missatge.",
    },
  },
  "it-IT": {
    "chat.agents.allowed": {
      label: "Agenti degli spazi",
      description: "Consente ai gestori dello spazio di nominare un agente dedicato, personale o autorizzato dell’organizzazione. La disattivazione sospende gli agenti esistenti e ne conserva le impostazioni.",
    },
    "chat.provider": {
      label: "Sistema di archiviazione di Chat",
      description: "Scegli dove salvare messaggi e registrazioni vocali di Chat. La modalità auto (predefinita) usa Matrix se è impostato chat.matrix.url, altrimenti usa il database integrato dell’area di lavoro (SQLite/PostgreSQL). La modalità builtin usa sempre il database integrato. La modalità matrix richiede un server di origine Matrix (Tuwunel). La modalità none disattiva Chat per questa organizzazione.",
      options: { "auto": "Selezione automatica", "builtin": "Database integrato", "matrix": "Matrix", "none": "Disattiva Chat" },
    },
    "chat.matrix.url": {
      label: "Server di origine Matrix (facoltativo)",
      description: "Indirizzo del server di origine Matrix (Tuwunel) dell’organizzazione, accessibile solo dal server dell’area di lavoro. Lascia vuoto per usare il servizio Chat integrato. Se imposti anche chat.matrix.jwtKey, Matrix sostituisce il servizio integrato per questa organizzazione.",
    },
    "chat.agents.inactiveDays": {
      label: "Giorni prima di considerare inattivo un membro dello spazio",
      description: "Se un membro non legge né scrive per questo periodo, l’agente propone ai gestori una verifica. Il valore predefinito è 90 giorni. L’agente non rimuove nessuno.",
    },
    "chat.agents.welcomeBatchSeconds": {
      label: "Intervallo per raggruppare i saluti di benvenuto dell’agente (secondi)",
      description: "Chi entra nello stesso spazio in questo intervallo riceve un unico messaggio di benvenuto con le regole dello spazio. Il valore predefinito è 600 secondi (10 minuti).",
    },
    "chat.historyDefault": {
      label: "Cronologia delle conversazioni predefinita",
      description: "Specifica se la cronologia è attiva o disattivata per impostazione predefinita nei nuovi spazi e nelle nuove conversazioni.",
      options: { "on": "Attiva", "off": "Disattiva" },
    },
    "chat.historyDefaultLocked": {
      label: "Blocca l’impostazione della cronologia delle conversazioni",
      description: "Se attivi il blocco, i membri e i gestori degli spazi non possono attivare o disattivare la cronologia delle singole conversazioni.",
    },
    "chat.historyToggleAllowedBy": {
      label: "Chi può modificare la cronologia delle conversazioni",
      description: "Se l’impostazione è sbloccata, participants consente di attivare o disattivare la cronologia per conversazione ai gestori degli spazi, ai partecipanti delle conversazioni dirette o di gruppo esclusi gli ospiti e agli amministratori dell’organizzazione. Con managers possono farlo gestori degli spazi e amministratori dell’organizzazione. Con admins solo questi ultimi.",
      options: { "participants": "Partecipanti", "managers": "Gestori", "admins": "Amministratori" },
    },
    "chat.historyOffExpiryHours": {
      label: "Scadenza dei messaggi con cronologia disattivata (ore)",
      description: "Ore dopo le quali scadono automaticamente i messaggi ordinari inviati con la cronologia disattivata. Da 1 a 168, valore predefinito 24 come in Google Chat.",
    },
    "chat.messageExpiryDays": {
      label: "Scadenza automatica dei messaggi dell’organizzazione (giorni)",
      description: "Giorni prima della scadenza automatica dei messaggi di Chat dell’organizzazione secondo i criteri di conservazione. Il valore 0 disattiva la scadenza. I blocchi legali e le regole di conservazione in vigore impediscono sempre l’eliminazione.",
    },
    "chat.emojiUploads": {
      label: "Consenti ai membri di caricare emoji",
      description: "I membri possono caricare emoji personalizzate di Chat per l’organizzazione. Gli amministratori possono sempre farlo.",
    },
    "chat.emojiReview": {
      label: "Esamina le emoji caricate dai membri",
      description: "Un amministratore deve approvare le nuove emoji caricate dai membri prima che si possano usare nei messaggi e nelle reazioni.",
    },
    "chat.autoAcceptInvitations": {
      label: "Accetta automaticamente gli inviti alla chat",
      description: "Se l’opzione è attiva, i membri invitati entrano automaticamente negli spazi interni e nelle conversazioni dirette dell’organizzazione. Altrimenti gli inviti restano in sospeso finché non vengono accettati o rifiutati.",
    },
    "chat.externalMessaging": {
      label: "Criteri per i messaggi esterni",
      description: "Regola le conversazioni dirette e di gruppo con ospiti esterni. off le blocca, trusted_domains ammette solo ospiti dei domini di partner attendibili e anyone consente tutti gli ospiti ammessi.",
      options: { "off": "Disattivati", "trusted_domains": "Solo domini attendibili", "anyone": "Chiunque" },
    },
    "chat.externalSpaces": {
      label: "Criteri per gli spazi esterni",
      description: "L’opzione off impedisce di creare spazi esterni o aggiungere membri esterni. trusted_domains ammette solo ospiti dei domini di partner attendibili e anyone consente tutti gli ospiti ammessi.",
      options: { "off": "Disattivati", "trusted_domains": "Solo domini attendibili", "anyone": "Chiunque" },
    },
    "chat.fileSharing": {
      label: "Condivisione di file nelle conversazioni",
      description: "Regola gli allegati, il caricamento e la concessione di accesso ai file di Drive in Chat. all consente tutto in ogni conversazione, internal_only esclude quelle con membri esterni e off disattiva ogni condivisione di file.",
      options: { "off": "Disattivata", "internal_only": "Solo conversazioni interne", "all": "Tutte le conversazioni" },
    },
    "chat.externalFileSharing": {
      label: "Consenti la condivisione di file nelle conversazioni esterne",
      description: "Se disattivi l’opzione, non puoi allegare o caricare file né concedervi l’accesso nelle conversazioni con membri esterni o aperte agli ospiti.",
    },
    "chat.thirdPartyApps": {
      label: "App di Chat di terze parti",
      description: "App e connettori di terze parti in spazi e conversazioni. allowed consente le app approvate secondo identity.appAccess, trusted_only solo quelle ritenute affidabili dall’amministratore e off le disattiva tutte.",
      options: { "off": "Disattivate", "trusted_only": "Solo app attendibili", "allowed": "Consentite" },
    },
    "chat.thirdPartyApps.allowlist": {
      label: "App di Chat attendibili di terze parti",
      description: "ID dei connettori e delle app di terze parti esplicitamente autorizzati in Chat quando chat.thirdPartyApps è impostato su trusted_only.",
    },
    "chat.messageTakeBack": {
      label: "Modalità di ritiro dei messaggi",
      description: "Con remove (predefinito) l’autore può eliminare i messaggi in qualsiasi momento. Con recall può ritirarli entro un limite di tempo e resta un avviso visibile.",
      options: { "remove": "Elimina il messaggio", "recall": "Ritira entro un limite di tempo" },
    },
    "chat.recallWindowMinutes": {
      label: "Tempo per ritirare i messaggi (minuti)",
      description: "Minuti dopo l’invio entro cui l’autore può ritirare il messaggio in modalità di ritiro. Da 2 a 10080, valore predefinito 1440 (24 ore).",
    },
    "chat.recallReedit": {
      label: "Consenti di modificare di nuovo i messaggi ritirati",
      description: "Consente all’autore di ripristinare il testo nel campo di composizione per modificarlo per un breve periodo dopo il ritiro.",
    },
    "chat.recallReeditMinutes": {
      label: "Tempo per modificare dopo il ritiro (minuti)",
      description: "Minuti in cui l’app consente di modificare di nuovo il testo dopo il ritiro. Da 1 a 60, valore predefinito 5.",
    },
    "chat.messageEditEnabled": {
      label: "Consenti di modificare i propri messaggi",
      description: "Consente di modificare i propri messaggi ordinari dopo l’invio. Attivo per impostazione predefinita.",
    },
    "chat.messageEditWindowMinutes": {
      label: "Tempo per modificare i messaggi (minuti)",
      description: "Minuti per modificare i propri messaggi ordinari dopo l’invio. 0 senza limiti, massimo 10080 (7 giorni).",
    },
    "chat.messageDeleteEnabled": {
      label: "Consenti di eliminare i propri messaggi",
      description: "Consente di eliminare i propri messaggi ordinari dopo l’invio. Attivo per impostazione predefinita. Nessun limite di tempo per gestori degli spazi e amministratori dell’organizzazione.",
    },
    "chat.messageDeleteWindowMinutes": {
      label: "Tempo per eliminare i messaggi (minuti)",
      description: "Minuti per eliminare i propri messaggi ordinari dopo l’invio. 0 senza limiti, massimo 10080 (7 giorni). Nessun limite di tempo per gestori degli spazi e amministratori dell’organizzazione.",
    },
    "chat.ephemeral.enabled": {
      label: "Conversazioni effimere",
      description: "Consente di avviare conversazioni effimere tra due persone in testo semplice, separate dai normali messaggi diretti. Disattivato per impostazione predefinita.",
    },
    "chat.ephemeral.minReadSeconds": {
      label: "Tempo minimo prima dell’eliminazione dopo la lettura (secondi)",
      description: "Tempo minimo consentito prima dell’eliminazione automatica dopo la lettura nelle conversazioni effimere. Da 5 a 604800 secondi, valore predefinito 5.",
    },
    "chat.ephemeral.maxReadSeconds": {
      label: "Tempo massimo prima dell’eliminazione dopo la lettura (secondi)",
      description: "Tempo massimo consentito prima dell’eliminazione automatica dopo la lettura nelle conversazioni effimere. Da 5 a 2592000 secondi, valore predefinito 604800 (7 giorni).",
    },
    "chat.ephemeral.defaultReadSeconds": {
      label: "Tempo predefinito prima dell’eliminazione dopo la lettura (secondi)",
      description: "Tempo proposto prima dell’eliminazione automatica dopo la lettura nelle nuove conversazioni effimere. Da 5 a 2592000 secondi, valore predefinito 30.",
    },
    "chat.ephemeral.minUnreadSeconds": {
      label: "Conservazione minima dei messaggi non letti (secondi)",
      description: "Durata minima consentita per conservare messaggi non letti nelle conversazioni effimere. Da 60 a 2592000 secondi, valore predefinito 300 (5 minuti).",
    },
    "chat.ephemeral.maxUnreadSeconds": {
      label: "Conservazione massima dei messaggi non letti (secondi)",
      description: "Durata massima consentita per conservare messaggi non letti nelle conversazioni effimere. Da 60 a 2592000 secondi, valore predefinito 604800 (7 giorni).",
    },
    "chat.ephemeral.defaultUnreadSeconds": {
      label: "Conservazione predefinita dei messaggi non letti (secondi)",
      description: "Durata proposta per conservare i messaggi non letti nelle nuove conversazioni effimere. Da 60 a 2592000 secondi, valore predefinito 86400 (24 ore).",
    },
    "chat.linkCards.workspace": {
      label: "Schede dei link dell’area di lavoro",
      description: "Mostra in Chat i link riconosciuti a file e risorse dell’area di lavoro come schede dopo aver verificato le autorizzazioni.",
    },
    "chat.readReceipts": {
      label: "Conferme di lettura",
      description: "Lascia che ogni persona decida se inviare le conferme di lettura o imponi di attivarle o disattivarle per tutta l’organizzazione.",
      options: { "personal": "A scelta di ciascuno", "on": "Sempre attive", "off": "Sempre disattivate" },
    },
    "chat.linkPreviews.outside": {
      label: "Anteprima dei link esterni",
      description: "Il server recupera una scheda di anteprima dei link https esterni per il mittente e salva le immagini nell’archivio a oggetti dell’area di lavoro. Chi legge non si collega mai direttamente ai siti esterni.",
    },
    "chat.linkPreviews.withGuests": {
      label: "Anteprima dei link esterni nelle conversazioni con ospiti",
      description: "Se disattivi l’opzione, non vengono generate anteprime dei link esterni nelle conversazioni con ospiti o membri esterni.",
    },
    "chat.linkPreviews.blockedDomains": {
      label: "Domini bloccati per l’anteprima dei link",
      description: "Domini e sottodomini da cui il server di Chat non recupera mai le anteprime dei link esterni.",
    },
    "chat.linkPreviews.allowedDomains": {
      label: "Domini consentiti per l’anteprima dei link",
      description: "Elenco facoltativo dei domini consentiti per le anteprime dei link esterni. Lascialo vuoto per consentire tutti i domini https pubblici non bloccati.",
    },
    "chat.screenshots.enabled": {
      label: "Screenshot dalla casella di composizione",
      description: "Consente di catturare una scheda, una finestra o uno schermo, ritagliare e annotare l’immagine e aggiungerla al messaggio. Come le immagini incollate, è salvata nel Drive del mittente. Attivo per impostazione predefinita. Questo pulsante, comune in altre chat, non è presente in Google Chat.",
    },
    "chat.screenRecording.enabled": {
      label: "Registrazione dello schermo dalla casella di composizione",
      description: "Consente di registrare una scheda, una finestra o lo schermo, anche con la propria voce, e allegare il video al messaggio. Non disponibile durante le chiamate, in cui la registrazione della riunione avvisa tutti i partecipanti. Attivo per impostazione predefinita.",
    },
    "chat.screenRecording.maxSeconds": {
      label: "Durata massima della registrazione dello schermo (secondi)",
      description: "Durata massima in fase di composizione, da 10 a 1800 secondi. I 180 secondi predefiniti corrispondono ai 3 minuti di Google Chat e il limite ai 30 minuti del registratore dello schermo di Google Vids.",
    },
    "chat.videoMessages.enabled": {
      label: "Videomessaggi",
      description: "Aggiunge i videomessaggi al menu di registrazione. I membri possono registrare con videocamera e microfono, rivedere il video, registrarlo di nuovo o inviarlo. Il video viene salvato nel Drive del mittente come gli altri file caricati. Attivo per impostazione predefinita come in Google Chat.",
    },
    "chat.videoMessage.maxSeconds": {
      label: "Durata massima del videomessaggio (secondi)",
      description: "Durata massima da 10 a 180 secondi. Il valore predefinito e il limite sono 3 minuti, come in Google Chat.",
    },
    "chat.linkPreviews.cacheMinutes": {
      label: "Durata della cache delle anteprime dei link esterni (minuti)",
      description: "Minuti di permanenza nella cache di ogni organizzazione delle anteprime dei link esterni recuperate. 0 disattiva la cache, valore predefinito 60 minuti.",
    },
    "chat.linkPreviews.personal": {
      label: "Mostra l’anteprima dei link esterni che invio",
      description: "Se disattivi questa preferenza personale, i link https esterni che invii restano semplici link senza scheda di anteprima.",
    },
    "chat.notificationPauseMinutes": {
      label: "Durate di Non disturbare in Chat",
      description: "Durate preimpostate in minuti per sospendere tutte le notifiche di Chat.",
    },
    "chat.quickReactions": {
      label: "Reazioni rapide",
      description: "Al passaggio del mouse su un messaggio, la barra mostra le ultime 3 emoji usate e completa gli spazi vuoti con quelle predefinite.",
    },
    "chat.matrix.jwtKey": {
      label: "Chiave del server di messaggistica",
      description: "Chiave di [global.jwt] con cui il server di messaggistica verifica gli accessi all’area di lavoro. Gli utenti non accedono direttamente a questo server.",
    },
    "chat.matrix.jwtIssuer": {
      label: "Emittente delle credenziali di accesso",
      description: "Emittente previsto dal server di messaggistica nelle credenziali dell’area di lavoro. Corrisponde a issuer in [global.jwt].",
    },
    "chat.matrix.jwtAudience": {
      label: "Destinatario delle credenziali di accesso",
      description: "Destinatario previsto dal server di messaggistica nelle credenziali dell’area di lavoro. Corrisponde ad audience in [global.jwt].",
    },
    "chat.guests.allowed": {
      label: "Accesso degli ospiti a Chat",
      description: "Attivo per impostazione predefinita. Se lo disattivi, tutti gli ospiti perdono subito l’accesso a Chat. I membri conservano le conversazioni. È anche l’impostazione predefinita per le chat esterne in Google Workspace.",
    },
    "chat.guests.whoMayAdd": {
      label: "Chi può aggiungere ospiti",
      description: "Negli spazi aperti agli ospiti puoi impedire le aggiunte o consentirle solo ai gestori o a tutti i membri. Per impostazione predefinita possono farlo tutti i membri.",
      options: { "none": "Nessuno", "managers": "Solo gestori", "members": "Tutti i membri" },
    },
    "chat.guests.domains": {
      label: "Domini degli ospiti",
      description: "Domini email degli ospiti che si possono aggiungere, ad esempio partner.example. Lascia vuoto per consentire tutti i domini degli ospiti ammessi dall’organizzazione.",
    },
    "chat.guests.directMessages": {
      label: "Messaggi diretti avviati dagli ospiti",
      description: "Consente agli ospiti di avviare una conversazione diretta con un membro dell’organizzazione.",
    },
    "chat.guests.createSpaces": {
      label: "Creazione di spazi da parte degli ospiti",
      description: "Consente agli ospiti di creare i propri spazi. Disattivato per impostazione predefinita.",
    },
    "chat.guests.fileRole": {
      label: "Autorizzazione massima degli ospiti sui file condivisi",
      description: "Livello massimo di accesso concesso agli ospiti quando si condivide un file nella conversazione a cui partecipano.",
      options: { "viewer": "Visualizzatore", "commenter": "Commentatore", "editor": "Editor" },
    },
    "chat.history.mode": {
      label: "Cronologia per i nuovi membri",
      description: "Cronologia visibile ai nuovi membri di una conversazione di gruppo o di uno spazio. Per impostazione predefinita vedono tutti i messaggi. Chi li aggiunge può cambiare la scelta se l’impostazione non è bloccata.",
      options: { "none": "Nessun messaggio", "last": "Messaggi recenti", "all": "Tutti i messaggi" },
    },
    "chat.history.count": {
      label: "Numero di messaggi precedenti per i nuovi membri",
      description: "Numero di messaggi mostrati per impostazione predefinita ai nuovi membri scegliendo «Messaggi recenti».",
    },
    "chat.history.maxCount": {
      label: "Massimo di messaggi precedenti per i nuovi membri",
      description: "Numero massimo di messaggi visibili ai nuovi membri scegliendo «Messaggi recenti».",
    },
    "chat.history.locked": {
      label: "Blocca la cronologia per i nuovi membri",
      description: "Se attivo, chi aggiunge membri deve usare l’intervallo definito qui e non può sceglierne un altro.",
    },
    "chat.history.guestMode": {
      label: "Cronologia per gli ospiti",
      description: "Cronologia visibile agli ospiti che entrano in uno spazio. Per impostazione predefinita i messaggi precedenti sono nascosti.",
      options: { "none": "Nessun messaggio", "last": "Messaggi recenti", "all": "Tutti i messaggi" },
    },
    "chat.history.guestCount": {
      label: "Numero di messaggi precedenti per gli ospiti",
      description: "Numero di messaggi mostrati per impostazione predefinita agli ospiti scegliendo «Messaggi recenti».",
    },
    "chat.history.guestMaxCount": {
      label: "Massimo di messaggi precedenti per gli ospiti",
      description: "Numero massimo di messaggi precedenti che si possono mostrare quando si aggiunge un ospite.",
    },
    "chat.history.guestLocked": {
      label: "Blocca la cronologia per gli ospiti",
      description: "Se attivo, chi aggiunge ospiti deve usare l’intervallo definito qui e non può sceglierne un altro.",
    },
    "chat.retention.directDays": {
      label: "Giorni di conservazione dei messaggi diretti e di gruppo",
      description: "Alla scadenza, i messaggi vengono eliminati per tutti. Imposta 0 per conservarli a tempo indeterminato. È anche il comportamento predefinito di Google Workspace.",
    },
    "chat.retention.spaceDays": {
      label: "Giorni di conservazione dei messaggi degli spazi",
      description: "Alla scadenza, i messaggi degli spazi vengono eliminati per tutti. Imposta 0 per conservarli a tempo indeterminato. È anche il comportamento predefinito di Google Workspace.",
    },
    "chat.messages.perMinute": {
      label: "Messaggi al minuto",
      description: "Numero di messaggi inviabili da una persona al minuto. Il valore predefinito è 60. Corrisponde al limite di scritture al minuto per spazio di Google Chat API.",
    },
    "chat.forward.outsideScope": {
      label: "Conversazioni con inoltro esterno consentito",
      description: "Consenti l’inoltro esterno da tutte le conversazioni, solo da gruppi e spazi collegati esplicitamente ai reparti scelti o da nessuna conversazione.",
      options: { "none": "Vieta l’inoltro", "groups": "Conversazioni dei reparti selezionati", "all": "Tutte le conversazioni" },
    },
    "chat.forward.allowedDepartments": {
      label: "Reparti autorizzati all’inoltro esterno",
      description: "Inserisci gli ID dei gruppi dell’organizzazione. Se limiti i reparti, solo le conversazioni collegate esplicitamente a questi gruppi consentono l’inoltro esterno. Un elenco vuoto vieta ogni inoltro.",
    },
    "chat.forward.roomsWithGuests": {
      label: "Consenti inoltri esterni da conversazioni con ospiti",
      description: "Se disattivato, nemmeno i membri possono inoltrare all’esterno da conversazioni con ospiti. Gli ospiti non possono mai inoltrare all’esterno.",
    },
    "chat.forward.allowedDestinations": {
      label: "Destinazioni esterne consentite per conversazione",
      description: "Ogni voce è un array JSON di due stringhe, l’ID di origine e quello di destinazione. Un elenco vuoto blocca tutto. * indica tutte le destinazioni configurate ammesse dai criteri per i destinatari.",
    },
    "chat.forward.copyTargets": {
      label: "Destinazioni esterne autorizzate a ricevere copie di file",
      description: "Inserisci gli ID di destinazione consentiti dell’area di lavoro o * per tutte le destinazioni configurate. Se l’elenco è vuoto, vengono inoltrati solo link protetti di Drive.",
    },
    "chat.forward.maxCopyBytes": {
      label: "Dimensione massima di una copia inoltrata in byte",
      description: "Imposta un valore positivo per inoltrare copie entro il limite alle destinazioni scelte. Con 0 vengono inoltrati solo i link.",
    },
    "chat.voiceMessages": {
      label: "Messaggi vocali",
      description: "Consente di inviare messaggi vocali. La registrazione viene salvata con il messaggio. Se scegli un modello vocale per chat.voiceMessage, la trascrizione diventa il testo del messaggio. L’input vocale si regola separatamente in chat.voice. Attivo per impostazione predefinita.",
    },
    "chat.agents.managedMode": {
      label: "Modalità gestita degli agenti degli spazi",
      description: "Consente ai gestori di attivare la modalità gestita per far rispondere e agire l’agente anche senza menzioni. Se disattivata, un membro deve prima menzionarlo.",
    },
    "chat.agents.waitSeconds": {
      label: "Attesa prima di una risposta spontanea dell’agente (secondi)",
      description: "In modalità gestita, l’agente attende la risposta dei membri prima di intervenire.",
    },
    "chat.agents.perHour": {
      label: "Limite orario di messaggi spontanei dell’agente",
      description: "Messaggi all’ora che l’agente può inviare senza menzioni nello stesso spazio. Raggiunto il limite, questi invii vengono sospesi e si avvisano i gestori e chi ha nominato l’agente.",
    },
    "chat.agents.perDay": {
      label: "Limite giornaliero di messaggi spontanei dell’agente",
      description: "Messaggi al giorno che l’agente può inviare senza menzioni nello stesso spazio.",
    },
    "chat.agents.perThread": {
      label: "Limite di risposte spontanee dell’agente per discussione",
      description: "Quante volte l’agente può rispondere spontaneamente nella stessa discussione prima che una persona scriva di nuovo.",
    },
    "chat.agents.digestTime": {
      label: "Ora di creazione del riepilogo dello spazio",
      description: "Indica l’ora di creazione del riepilogo giornaliero o settimanale nel formato HH:MM nel fuso orario dell’organizzazione.",
    },
    "chat.agents.digestWeekday": {
      label: "Giorno del riepilogo settimanale dello spazio",
      description: "1 indica lunedì e 7 domenica. Per impostazione predefinita si usa il primo giorno lavorativo della settimana.",
    },
    "chat.agents.quietDays": {
      label: "Giorni senza risposte prima di chiudere una discussione",
      description: "Dopo questi giorni senza risposte, una discussione lunga si considera chiusa e l’agente in modalità gestita pubblica le conclusioni.",
    },
    "chat.agents.quietReplies": {
      label: "Risposte richieste per la chiusura automatica della discussione",
      description: "Solo le discussioni con almeno questo numero di risposte si chiudono automaticamente dopo un lungo periodo di inattività.",
    },
    "chat.agents.todoWeeklyTime": {
      label: "Ora di pubblicazione dell’elenco settimanale delle attività dello spazio",
      description: "Indica in formato HH:MM nel fuso orario dell’organizzazione quando l’agente pubblica l’elenco settimanale delle attività aperte.",
    },
    "chat.agents.todoWeeklyWeekday": {
      label: "Giorno di pubblicazione dell’elenco settimanale delle attività dello spazio",
      description: "1 indica lunedì e 7 domenica. Per impostazione predefinita si usa il primo giorno lavorativo della settimana.",
    },
    "chat.agents.todoDueDayTime": {
      label: "Ora del promemoria il giorno della scadenza",
      description: "Per le attività dello spazio con data senza ora, indica l’ora del promemoria per quel giorno nel formato HH:MM nel fuso orario dell’organizzazione.",
    },
    "chat.notifications.text": {
      label: "Mostra il testo del messaggio nelle notifiche",
      description: "Se disattivi l’opzione, vedi solo il mittente e la conversazione. Le notifiche push sul telefono non includono mai il testo del messaggio.",
    },
  },
  "pt-BR": {
    "chat.agents.allowed": {
      label: "Agentes dos espaços",
      description: "Permite aos gerentes do espaço designar um agente dedicado, pessoal ou autorizado da organização. Ao desativar, os agentes existentes são pausados e suas configurações são mantidas.",
    },
    "chat.provider": {
      label: "Sistema de armazenamento do Chat",
      description: "Escolha onde salvar mensagens e gravações de voz do Chat. O modo auto (padrão) usa o Matrix se chat.matrix.url estiver configurado. Caso contrário, usa o banco de dados integrado do espaço de trabalho (SQLite/PostgreSQL). O modo builtin sempre usa o banco integrado. O modo matrix exige um servidor de origem Matrix (Tuwunel). O modo none desativa o Chat para esta organização.",
      options: { "auto": "Seleção automática", "builtin": "Banco de dados integrado", "matrix": "Matrix", "none": "Desativar o Chat" },
    },
    "chat.matrix.url": {
      label: "Servidor de origem Matrix (opcional)",
      description: "Endereço do servidor de origem Matrix (Tuwunel) da organização, acessível apenas pelo servidor do espaço de trabalho. Deixe em branco para usar o Chat integrado. Se também configurar chat.matrix.jwtKey, o Matrix substituirá o Chat integrado nesta organização.",
    },
    "chat.agents.inactiveDays": {
      label: "Dias para considerar inativo um membro do espaço",
      description: "Se um membro não ler nem publicar nesse prazo, o agente sugere que os gerentes revisem sua situação. O padrão é 90 dias. O agente não remove ninguém.",
    },
    "chat.agents.welcomeBatchSeconds": {
      label: "Intervalo para agrupar boas-vindas do agente (segundos)",
      description: "Quem entrar no mesmo espaço nesse intervalo recebe uma mensagem conjunta de boas-vindas com as regras do espaço. O padrão é 600 segundos (10 minutos).",
    },
    "chat.historyDefault": {
      label: "Histórico de conversas padrão",
      description: "Define se o histórico fica ativado ou desativado por padrão nos novos espaços e nas novas conversas.",
      options: { "on": "Ativado", "off": "Desativado" },
    },
    "chat.historyDefaultLocked": {
      label: "Bloquear a configuração do histórico de conversas",
      description: "Quando o bloqueio está ativado, membros e gerentes de espaços não podem ativar nem desativar o histórico de conversas individuais.",
    },
    "chat.historyToggleAllowedBy": {
      label: "Quem pode alterar o histórico de conversas",
      description: "Se a configuração estiver desbloqueada, participants permite que gerentes de espaços, participantes de conversas diretas ou em grupo que não sejam convidados e administradores da organização ativem ou desativem o histórico por conversa. Com managers, apenas gerentes de espaços e administradores da organização podem fazer isso. Com admins, apenas estes últimos.",
      options: { "participants": "Participantes", "managers": "Gerentes", "admins": "Administradores" },
    },
    "chat.historyOffExpiryHours": {
      label: "Expiração de mensagens sem histórico (horas)",
      description: "Horas até a expiração automática das mensagens comuns enviadas com o histórico desativado. De 1 a 168, com padrão de 24 como no Google Chat.",
    },
    "chat.messageExpiryDays": {
      label: "Expiração automática das mensagens da organização (dias)",
      description: "Dias até a expiração automática das mensagens de Chat da organização segundo a política de retenção. O valor 0 desativa a expiração. As retenções legais e regras de preservação vigentes sempre impedem a exclusão.",
    },
    "chat.emojiUploads": {
      label: "Permitir que os membros enviem emojis",
      description: "Os membros podem enviar emojis personalizados do Chat para a organização. Os administradores sempre podem fazer isso.",
    },
    "chat.emojiReview": {
      label: "Analisar emojis enviados pelos membros",
      description: "Um administrador precisa aprovar os novos emojis enviados pelos membros antes que possam ser usados em mensagens e reações.",
    },
    "chat.autoAcceptInvitations": {
      label: "Aceitar convites de chat automaticamente",
      description: "Se a opção estiver ativada, os membros convidados entrarão automaticamente nos espaços internos e nas conversas diretas da organização. Caso contrário, os convites ficam pendentes até que sejam aceitos ou recusados.",
    },
    "chat.externalMessaging": {
      label: "Política de mensagens externas",
      description: "Controla as conversas diretas e em grupo com convidados externos. off bloqueia todas, trusted_domains permite apenas convidados de domínios de parceiros confiáveis e anyone permite todos os convidados admitidos.",
      options: { "off": "Desativada", "trusted_domains": "Somente domínios confiáveis", "anyone": "Qualquer pessoa" },
    },
    "chat.externalSpaces": {
      label: "Política de espaços externos",
      description: "A opção off impede a criação de espaços externos e a adição de membros externos. trusted_domains permite apenas convidados de domínios de parceiros confiáveis e anyone permite todos os convidados admitidos.",
      options: { "off": "Desativada", "trusted_domains": "Somente domínios confiáveis", "anyone": "Qualquer pessoa" },
    },
    "chat.fileSharing": {
      label: "Compartilhamento de arquivos nas conversas",
      description: "Controla anexos, uploads e concessões de acesso a arquivos do Drive no Chat. all permite em todas as conversas, internal_only exclui as que têm membros externos e off desativa todo compartilhamento de arquivos.",
      options: { "off": "Desativado", "internal_only": "Somente conversas internas", "all": "Todas as conversas" },
    },
    "chat.externalFileSharing": {
      label: "Permitir o compartilhamento de arquivos em conversas externas",
      description: "Se desativada, impede anexar, enviar ou conceder acesso a arquivos em conversas com membros externos ou que aceitem convidados.",
    },
    "chat.thirdPartyApps": {
      label: "Aplicativos de terceiros no Chat",
      description: "Apps e conectores de terceiros em espaços e conversas. allowed permite apps aprovados conforme identity.appAccess, trusted_only só os que o administrador considera confiáveis e off desativa todos.",
      options: { "off": "Desativados", "trusted_only": "Somente apps confiáveis", "allowed": "Permitidos" },
    },
    "chat.thirdPartyApps.allowlist": {
      label: "Apps de terceiros confiáveis no Chat",
      description: "IDs dos conectores e apps de terceiros expressamente permitidos no Chat quando chat.thirdPartyApps está definido como trusted_only.",
    },
    "chat.messageTakeBack": {
      label: "Modo de remoção de mensagens",
      description: "Com remove (padrão), o autor pode excluir mensagens a qualquer momento. Com recall, só pode retirá-las dentro do prazo e fica um aviso visível.",
      options: { "remove": "Excluir mensagem", "recall": "Retirar dentro do prazo" },
    },
    "chat.recallWindowMinutes": {
      label: "Prazo para retirar mensagens (minutos)",
      description: "Minutos após o envio em que o autor pode retirar a mensagem no modo de retirada. De 2 a 10080, com padrão de 1440 (24 horas).",
    },
    "chat.recallReedit": {
      label: "Permitir nova edição após a retirada",
      description: "Permite ao autor restaurar o texto na caixa de mensagem para editá-lo por um breve período após a retirada.",
    },
    "chat.recallReeditMinutes": {
      label: "Prazo para editar após a retirada (minutos)",
      description: "Minutos em que o app permite editar o texto após a retirada. De 1 a 60, com padrão de 5.",
    },
    "chat.messageEditEnabled": {
      label: "Permitir editar as próprias mensagens",
      description: "Permite editar as próprias mensagens comuns após o envio. Ativado por padrão.",
    },
    "chat.messageEditWindowMinutes": {
      label: "Prazo para editar mensagens (minutos)",
      description: "Minutos para editar as próprias mensagens comuns após o envio. 0 sem limite, máximo de 10080 (7 dias).",
    },
    "chat.messageDeleteEnabled": {
      label: "Permitir excluir as próprias mensagens",
      description: "Permite excluir as próprias mensagens comuns após o envio. Ativado por padrão. Gerentes de espaços e administradores da organização não têm limite de tempo.",
    },
    "chat.messageDeleteWindowMinutes": {
      label: "Prazo para excluir mensagens (minutos)",
      description: "Minutos para excluir as próprias mensagens comuns após o envio. 0 sem limite, máximo de 10080 (7 dias). Gerentes de espaços e administradores da organização não têm limite de tempo.",
    },
    "chat.ephemeral.enabled": {
      label: "Conversas temporárias",
      description: "Permite iniciar conversas temporárias individuais em texto simples, separadas das mensagens diretas comuns. Desativado por padrão.",
    },
    "chat.ephemeral.minReadSeconds": {
      label: "Prazo mínimo para excluir após a leitura (segundos)",
      description: "Prazo mínimo permitido para exclusão automática após a leitura em conversas temporárias. De 5 a 604800 segundos, com padrão de 5.",
    },
    "chat.ephemeral.maxReadSeconds": {
      label: "Prazo máximo para excluir após a leitura (segundos)",
      description: "Prazo máximo permitido para exclusão automática após a leitura em conversas temporárias. De 5 a 2592000 segundos, com padrão de 604800 (7 dias).",
    },
    "chat.ephemeral.defaultReadSeconds": {
      label: "Prazo padrão para excluir após a leitura (segundos)",
      description: "Prazo sugerido para exclusão automática após a leitura em novas conversas temporárias. De 5 a 2592000 segundos, com padrão de 30.",
    },
    "chat.ephemeral.minUnreadSeconds": {
      label: "Retenção mínima de mensagens não lidas (segundos)",
      description: "Prazo mínimo permitido para manter mensagens não lidas em conversas temporárias. De 60 a 2592000 segundos, com padrão de 300 (5 minutos).",
    },
    "chat.ephemeral.maxUnreadSeconds": {
      label: "Retenção máxima de mensagens não lidas (segundos)",
      description: "Prazo máximo permitido para manter mensagens não lidas em conversas temporárias. De 60 a 2592000 segundos, com padrão de 604800 (7 dias).",
    },
    "chat.ephemeral.defaultUnreadSeconds": {
      label: "Retenção padrão de mensagens não lidas (segundos)",
      description: "Prazo sugerido para manter mensagens não lidas em novas conversas temporárias. De 60 a 2592000 segundos, com padrão de 86400 (24 horas).",
    },
    "chat.linkCards.workspace": {
      label: "Cartões de links do espaço de trabalho",
      description: "Exibe no Chat os links reconhecidos para arquivos e recursos do espaço de trabalho como cartões após verificar as permissões.",
    },
    "chat.readReceipts": {
      label: "Confirmações de leitura",
      description: "Permita que cada pessoa escolha se envia confirmações de leitura ou exija que elas fiquem ativadas ou desativadas para toda a organização.",
      options: { "personal": "A critério de cada pessoa", "on": "Sempre ativadas", "off": "Sempre desativadas" },
    },
    "chat.linkPreviews.outside": {
      label: "Prévia de links externos",
      description: "O servidor obtém um cartão de prévia dos links https externos para o remetente e salva as imagens no armazenamento de objetos do espaço de trabalho. Os leitores nunca se conectam diretamente aos sites externos.",
    },
    "chat.linkPreviews.withGuests": {
      label: "Prévia de links externos em conversas com convidados",
      description: "Quando desativada, não são geradas prévias de links externos em conversas com convidados ou membros externos.",
    },
    "chat.linkPreviews.blockedDomains": {
      label: "Domínios bloqueados para prévias de links",
      description: "Domínios e subdomínios dos quais o servidor do Chat nunca obtém prévias de links externos.",
    },
    "chat.linkPreviews.allowedDomains": {
      label: "Domínios permitidos para prévias de links",
      description: "Lista opcional de domínios permitidos para prévias de links externos. Deixe em branco para permitir todos os domínios https públicos não bloqueados.",
    },
    "chat.screenshots.enabled": {
      label: "Capturas de tela no campo de mensagem",
      description: "Permite capturar uma guia, janela ou tela, recortar e anotar a imagem e adicioná-la à mensagem. Como as imagens coladas, ela fica no Drive do remetente. Ativado por padrão. Esse botão, comum em outros apps de chat, não aparece no Google Chat.",
    },
    "chat.screenRecording.enabled": {
      label: "Gravação de tela no campo de mensagem",
      description: "Permite gravar uma guia, janela ou tela, com ou sem narração, e adicionar o vídeo à mensagem. Indisponível em chamadas, nas quais a gravação da reunião avisa todos os participantes. Ativado por padrão.",
    },
    "chat.screenRecording.maxSeconds": {
      label: "Duração máxima da gravação de tela (segundos)",
      description: "Duração máxima ao escrever uma mensagem, de 10 a 1800 segundos. O padrão de 180 segundos equivale aos 3 minutos do Google Chat e o limite aos 30 minutos do gravador de tela do Google Vids.",
    },
    "chat.videoMessages.enabled": {
      label: "Mensagens de vídeo",
      description: "Oferece mensagens de vídeo no menu de gravação. Os membros podem gravar com câmera e microfone, assistir, gravar novamente ou enviar. O vídeo fica no Drive do remetente como outros arquivos enviados. Ativado por padrão, como no Google Chat.",
    },
    "chat.videoMessage.maxSeconds": {
      label: "Duração máxima da mensagem de vídeo (segundos)",
      description: "Duração máxima de 10 a 180 segundos. O padrão e o limite são 3 minutos, como no Google Chat.",
    },
    "chat.linkPreviews.cacheMinutes": {
      label: "Duração do cache de prévias de links externos (minutos)",
      description: "Minutos que cada organização mantém as prévias obtidas de links externos em cache. 0 desativa o cache, com padrão de 60 minutos.",
    },
    "chat.linkPreviews.personal": {
      label: "Mostrar prévia dos links externos que envio",
      description: "Se desativar esta preferência pessoal, os links https externos que você enviar continuarão como links simples sem cartão de prévia.",
    },
    "chat.notificationPauseMinutes": {
      label: "Durações do modo Não perturbe no Chat",
      description: "Durações predefinidas em minutos para pausar todas as notificações do Chat.",
    },
    "chat.quickReactions": {
      label: "Reações rápidas",
      description: "Ao passar o cursor sobre a mensagem, a barra mostra os 3 emojis usados mais recentemente e preenche os espaços restantes com emojis padrão.",
    },
    "chat.matrix.jwtKey": {
      label: "Chave do servidor de mensagens",
      description: "Chave de [global.jwt] usada pelo servidor de mensagens para verificar os logins do espaço de trabalho. Os usuários não fazem login diretamente nesse servidor.",
    },
    "chat.matrix.jwtIssuer": {
      label: "Emissor das credenciais de login",
      description: "Emissor esperado pelo servidor de mensagens nas credenciais do espaço de trabalho. Corresponde a issuer em [global.jwt].",
    },
    "chat.matrix.jwtAudience": {
      label: "Destinatário das credenciais de login",
      description: "Destinatário esperado pelo servidor de mensagens nas credenciais do espaço de trabalho. Corresponde a audience em [global.jwt].",
    },
    "chat.guests.allowed": {
      label: "Acesso de convidados ao Chat",
      description: "Ativado por padrão. Ao desativar, todos os convidados perdem o acesso ao Chat imediatamente. Os membros mantêm as conversas. Esse também é o padrão do chat externo no Google Workspace.",
    },
    "chat.guests.whoMayAdd": {
      label: "Quem pode adicionar convidados",
      description: "Nos espaços que aceitam convidados, você pode impedir a inclusão deles ou permiti-la apenas aos gerentes ou a todos os membros. Por padrão, todos os membros podem adicioná-los.",
      options: { "none": "Ninguém", "managers": "Apenas gerentes", "members": "Todos os membros" },
    },
    "chat.guests.domains": {
      label: "Domínios dos convidados",
      description: "Domínios de e-mail dos convidados que podem ser adicionados, como partner.example. Deixe em branco para permitir todos os domínios de convidados aceitos pela organização.",
    },
    "chat.guests.directMessages": {
      label: "Mensagens diretas iniciadas por convidados",
      description: "Permite que convidados iniciem uma conversa direta com um membro da organização.",
    },
    "chat.guests.createSpaces": {
      label: "Criação de espaços por convidados",
      description: "Permite que convidados criem os próprios espaços. Desativado por padrão.",
    },
    "chat.guests.fileRole": {
      label: "Permissão máxima de convidados em arquivos compartilhados",
      description: "Nível máximo de acesso que os convidados recebem quando um arquivo é compartilhado com a conversa de que participam.",
      options: { "viewer": "Leitor", "commenter": "Comentador", "editor": "Editor" },
    },
    "chat.history.mode": {
      label: "Histórico para novos membros",
      description: "Histórico visível para novos membros de uma conversa em grupo ou de um espaço. Por padrão, todas as mensagens ficam visíveis. Quem adiciona o membro pode mudar a escolha se a configuração estiver desbloqueada.",
      options: { "none": "Nenhuma mensagem", "last": "Mensagens recentes", "all": "Todas as mensagens" },
    },
    "chat.history.count": {
      label: "Quantidade de mensagens anteriores para novos membros",
      description: "Quantidade de mensagens mostradas por padrão aos novos membros ao selecionar “Mensagens recentes”.",
    },
    "chat.history.maxCount": {
      label: "Máximo de mensagens anteriores para novos membros",
      description: "Quantidade máxima de mensagens que podem ser exibidas aos novos membros ao selecionar “Mensagens recentes”.",
    },
    "chat.history.locked": {
      label: "Bloquear histórico de novos membros",
      description: "Quando ativado, quem adiciona membros precisa usar o intervalo definido aqui e não pode escolher outro.",
    },
    "chat.history.guestMode": {
      label: "Histórico para convidados",
      description: "Histórico visível para convidados ao entrar em um espaço. Por padrão, nenhuma mensagem anterior é exibida.",
      options: { "none": "Nenhuma mensagem", "last": "Mensagens recentes", "all": "Todas as mensagens" },
    },
    "chat.history.guestCount": {
      label: "Quantidade de mensagens anteriores para convidados",
      description: "Quantidade de mensagens mostradas por padrão aos convidados ao selecionar “Mensagens recentes”.",
    },
    "chat.history.guestMaxCount": {
      label: "Máximo de mensagens anteriores para convidados",
      description: "Quantidade máxima de mensagens anteriores que podem ser exibidas ao adicionar um convidado.",
    },
    "chat.history.guestLocked": {
      label: "Bloquear histórico de convidados",
      description: "Quando ativado, quem adiciona convidados precisa usar o intervalo definido aqui e não pode escolher outro.",
    },
    "chat.retention.directDays": {
      label: "Dias de retenção de mensagens diretas e de grupo",
      description: "Após o prazo, as mensagens são excluídas para todos. Use 0 para mantê-las indefinidamente. Esse também é o padrão do Google Workspace.",
    },
    "chat.retention.spaceDays": {
      label: "Dias de retenção de mensagens dos espaços",
      description: "Após o prazo, as mensagens dos espaços são excluídas para todos. Use 0 para mantê-las indefinidamente. Esse também é o padrão do Google Workspace.",
    },
    "chat.messages.perMinute": {
      label: "Mensagens por minuto",
      description: "Quantidade de mensagens que uma pessoa pode enviar por minuto. O padrão é 60. Esse é o limite de gravações por minuto em um espaço na Google Chat API.",
    },
    "chat.forward.outsideScope": {
      label: "Conversas que permitem encaminhamento externo",
      description: "Permita o encaminhamento externo em todas as conversas, apenas em grupos e espaços vinculados explicitamente aos departamentos selecionados ou em nenhuma conversa.",
      options: { "none": "Proibir encaminhamento", "groups": "Conversas dos departamentos selecionados", "all": "Todas as conversas" },
    },
    "chat.forward.allowedDepartments": {
      label: "Departamentos com permissão de encaminhamento externo",
      description: "Informe os IDs dos grupos da organização. No modo de departamentos selecionados, só as conversas vinculadas explicitamente a esses grupos permitem encaminhamento externo. Uma lista vazia proíbe todos.",
    },
    "chat.forward.roomsWithGuests": {
      label: "Permitir encaminhamento externo de conversas com convidados",
      description: "Se desativado, nem mesmo membros podem encaminhar para fora de conversas com convidados. Convidados nunca podem encaminhar para fora.",
    },
    "chat.forward.allowedDestinations": {
      label: "Destinos externos permitidos por conversa",
      description: "Cada item é uma matriz JSON de duas strings, o ID de origem e o de destino. Uma lista vazia bloqueia todos. * indica todos os destinos configurados permitidos pela política de público.",
    },
    "chat.forward.copyTargets": {
      label: "Destinos externos que podem receber cópias de arquivos",
      description: "Informe os IDs dos destinos permitidos do espaço de trabalho ou * para todos os destinos configurados. Se a lista estiver vazia, só serão encaminhados links protegidos do Drive.",
    },
    "chat.forward.maxCopyBytes": {
      label: "Tamanho máximo de uma cópia encaminhada em bytes",
      description: "Use um valor positivo para encaminhar cópias de arquivos dentro do limite aos destinos escolhidos. Com 0, só os links são encaminhados.",
    },
    "chat.voiceMessages": {
      label: "Mensagens de voz",
      description: "Permite enviar mensagens de voz. A gravação é salva com a mensagem. Se você escolher um modelo de voz para chat.voiceMessage, a transcrição será o texto da mensagem. A entrada por voz é controlada separadamente em chat.voice. Ativado por padrão.",
    },
    "chat.agents.managedMode": {
      label: "Modo gerenciado dos agentes dos espaços",
      description: "Permite aos gerentes ativar o modo gerenciado para o agente responder e executar tarefas sem ser mencionado. Se desativado, um membro precisa mencioná-lo primeiro.",
    },
    "chat.agents.waitSeconds": {
      label: "Espera antes de uma resposta espontânea do agente (segundos)",
      description: "No modo gerenciado, o agente aguarda a resposta dos membros antes de responder por conta própria.",
    },
    "chat.agents.perHour": {
      label: "Limite de mensagens espontâneas do agente por hora",
      description: "Mensagens por hora que o agente pode enviar sem ser mencionado no mesmo espaço. Ao atingir o limite, os envios espontâneos são pausados e os gerentes e quem o designou são avisados.",
    },
    "chat.agents.perDay": {
      label: "Limite diário de mensagens espontâneas do agente",
      description: "Mensagens por dia que o agente pode enviar sem ser mencionado no mesmo espaço.",
    },
    "chat.agents.perThread": {
      label: "Limite de respostas espontâneas do agente por conversa",
      description: "Quantas vezes o agente pode responder por iniciativa própria na mesma conversa até alguém voltar a escrever.",
    },
    "chat.agents.digestTime": {
      label: "Horário de geração do resumo do espaço",
      description: "Informe o horário de geração do resumo diário ou semanal no formato HH:MM no fuso horário da organização.",
    },
    "chat.agents.digestWeekday": {
      label: "Dia do resumo semanal do espaço",
      description: "1 corresponde a segunda-feira e 7 a domingo. O padrão é o primeiro dia útil da semana.",
    },
    "chat.agents.quietDays": {
      label: "Dias sem resposta para encerrar uma conversa",
      description: "Após esse número de dias sem resposta, uma conversa longa é considerada encerrada e o agente em modo gerenciado publica a conclusão.",
    },
    "chat.agents.quietReplies": {
      label: "Respostas necessárias para o encerramento automático da conversa",
      description: "Somente conversas com pelo menos essa quantidade de respostas são encerradas automaticamente após um longo período sem respostas.",
    },
    "chat.agents.todoWeeklyTime": {
      label: "Horário de publicação da lista semanal de tarefas do espaço",
      description: "Informe no formato HH:MM e no fuso horário da organização quando o agente publica a lista semanal de tarefas em aberto.",
    },
    "chat.agents.todoWeeklyWeekday": {
      label: "Dia de publicação da lista semanal de tarefas do espaço",
      description: "1 corresponde a segunda-feira e 7 a domingo. O padrão é o primeiro dia útil da semana.",
    },
    "chat.agents.todoDueDayTime": {
      label: "Horário do lembrete no dia do vencimento",
      description: "Para tarefas do espaço com data sem horário, informe a hora do lembrete nesse dia no formato HH:MM no fuso horário da organização.",
    },
    "chat.notifications.text": {
      label: "Mostrar o texto da mensagem nas notificações",
      description: "Se a opção estiver desativada, só o remetente e a conversa serão exibidos. As notificações push no celular nunca incluem o texto da mensagem.",
    },
  },
  "ru-RU": {
    "chat.agents.allowed": {
      label: "Агенты пространств",
      description: "Позволяет управляющим пространства назначать выделенного, личного или авторизованного агента организации. При отключении работа существующих агентов приостанавливается, а настройки сохраняются.",
    },
    "chat.provider": {
      label: "Хранилище Чата",
      description: "Выберите, где хранить сообщения и голосовые записи Чата. Режим auto (по умолчанию) использует Matrix, если задан chat.matrix.url, иначе встроенную базу данных рабочего пространства (SQLite/PostgreSQL). Режим builtin всегда использует встроенную базу. Для режима matrix нужен домашний сервер Matrix (Tuwunel). Режим none отключает Чат для этой организации.",
      options: { "auto": "Автоматический выбор", "builtin": "Встроенная база данных", "matrix": "Matrix", "none": "Отключить Чат" },
    },
    "chat.matrix.url": {
      label: "Домашний сервер Matrix (необязательно)",
      description: "Адрес домашнего сервера Matrix (Tuwunel) организации, доступный только с сервера рабочего пространства. Оставьте поле пустым для встроенного Чата. Если также задать chat.matrix.jwtKey, Чат этой организации будет работать через Matrix.",
    },
    "chat.agents.inactiveDays": {
      label: "Срок неактивности участника пространства в днях",
      description: "Если участник не читает и не пишет сообщения дольше этого срока, агент предлагает управляющим проверить его активность. По умолчанию 90 дней. Сам агент никого не удаляет.",
    },
    "chat.agents.welcomeBatchSeconds": {
      label: "Интервал объединения приветствий агента (секунды)",
      description: "Те, кто присоединился к одному пространству за это время, получают общее приветствие с его правилами. По умолчанию 600 секунд (10 минут).",
    },
    "chat.historyDefault": {
      label: "История бесед по умолчанию",
      description: "Определяет, включена ли история по умолчанию в новых пространствах и беседах.",
      options: { "on": "Включена", "off": "Отключена" },
    },
    "chat.historyDefaultLocked": {
      label: "Заблокировать настройку истории бесед",
      description: "Если включить блокировку, участники и управляющие пространствами не смогут включать и отключать историю отдельных бесед.",
    },
    "chat.historyToggleAllowedBy": {
      label: "Кто может менять настройку истории бесед",
      description: "Если настройка не заблокирована, при значении participants переключать историю отдельных бесед могут управляющие пространствами, участники личных и групповых бесед кроме гостей и администраторы организации. При managers это могут делать управляющие пространствами и администраторы организации, а при admins — только администраторы организации.",
      options: { "participants": "Участники", "managers": "Управляющие", "admins": "Администраторы" },
    },
    "chat.historyOffExpiryHours": {
      label: "Срок действия сообщений при отключённой истории (часы)",
      description: "Через сколько часов автоматически истекает срок действия обычных сообщений, отправленных при отключённой истории. От 1 до 168, по умолчанию 24, как в Google Chat.",
    },
    "chat.messageExpiryDays": {
      label: "Срок хранения сообщений организации (дни)",
      description: "Через сколько дней автоматически истекает срок хранения сообщений чата организации. Значение 0 отключает автоматическое удаление. Действующие юридические запреты на удаление и правила хранения всегда защищают сообщения от удаления.",
    },
    "chat.emojiUploads": {
      label: "Разрешить участникам загружать эмодзи",
      description: "Участники могут загружать собственные эмодзи для чата организации. Администраторы могут делать это всегда.",
    },
    "chat.emojiReview": {
      label: "Проверять эмодзи, загруженные участниками",
      description: "Новые эмодзи, загруженные участниками, можно использовать в сообщениях и реакциях только после одобрения администратором.",
    },
    "chat.autoAcceptInvitations": {
      label: "Автоматически принимать приглашения в чат",
      description: "Если включить, приглашённые участники организации автоматически войдут во внутренние пространства и личные беседы. Иначе приглашения останутся в очереди, пока их не примут или не отклонят.",
    },
    "chat.externalMessaging": {
      label: "Правила обмена сообщениями с внешними пользователями",
      description: "Личные и групповые беседы с внешними гостями. off запрещает их, trusted_domains допускает только гостей из доменов доверенных партнёров, anyone — всех гостей, которым предоставлен доступ.",
      options: { "off": "Отключено", "trusted_domains": "Только доверенные домены", "anyone": "Все" },
    },
    "chat.externalSpaces": {
      label: "Правила для внешних пространств",
      description: "Режим off запрещает создавать внешние пространства и добавлять внешних участников. trusted_domains допускает только гостей из доменов доверенных партнёров, anyone — всех гостей, которым предоставлен доступ.",
      options: { "off": "Отключено", "trusted_domains": "Только доверенные домены", "anyone": "Все" },
    },
    "chat.fileSharing": {
      label: "Обмен файлами в беседах",
      description: "Управляет прикреплением и загрузкой файлов с Диска и выдачей доступа в чате. all разрешает это во всех беседах, internal_only исключает беседы с внешними участниками, off запрещает обмен файлами во всех беседах.",
      options: { "off": "Отключено", "internal_only": "Только внутренние беседы", "all": "Все беседы" },
    },
    "chat.externalFileSharing": {
      label: "Разрешить обмен файлами во внешних беседах",
      description: "Если отключить, в беседах с внешними участниками или открытых для гостей нельзя прикреплять и загружать файлы или давать к ним доступ.",
    },
    "chat.thirdPartyApps": {
      label: "Сторонние приложения чата",
      description: "Сторонние приложения и коннекторы в пространствах и беседах. allowed разрешает приложения, одобренные с учётом identity.appAccess, trusted_only — только доверенные по решению администратора, off отключает все.",
      options: { "off": "Отключены", "trusted_only": "Только доверенные приложения", "allowed": "Разрешены" },
    },
    "chat.thirdPartyApps.allowlist": {
      label: "Доверенные сторонние приложения чата",
      description: "Идентификаторы коннекторов и сторонних приложений, явно разрешённых в чате, когда для chat.thirdPartyApps задано trusted_only.",
    },
    "chat.messageTakeBack": {
      label: "Способ отзыва сообщений",
      description: "В режиме remove (по умолчанию) автор может удалить сообщение в любое время. В режиме recall отзыв ограничен по времени, и остаётся уведомление об отзыве.",
      options: { "remove": "Удалить сообщение", "recall": "Отозвать в течение заданного срока" },
    },
    "chat.recallWindowMinutes": {
      label: "Срок отзыва сообщения (минуты)",
      description: "Сколько минут после отправки автор может отозвать сообщение в режиме отзыва. От 2 до 10080, по умолчанию 1440 (24 часа).",
    },
    "chat.recallReedit": {
      label: "Разрешить повторное редактирование после отзыва",
      description: "В течение короткого времени после отзыва автор может вернуть текст сообщения в поле ввода и отредактировать его.",
    },
    "chat.recallReeditMinutes": {
      label: "Срок редактирования после отзыва (минуты)",
      description: "Сколько минут после отзыва сообщения приложение предлагает редактировать его текст. От 1 до 60, по умолчанию 5.",
    },
    "chat.messageEditEnabled": {
      label: "Разрешить редактировать свои сообщения",
      description: "Позволяет редактировать свои обычные сообщения после отправки. По умолчанию включено.",
    },
    "chat.messageEditWindowMinutes": {
      label: "Срок редактирования сообщения (минуты)",
      description: "Сколько минут после отправки можно редактировать свои обычные сообщения. 0 — без ограничений, максимум 10080 (7 дней).",
    },
    "chat.messageDeleteEnabled": {
      label: "Разрешить удалять свои сообщения",
      description: "Позволяет удалять свои обычные сообщения после отправки. По умолчанию включено. Для управляющих пространствами и администраторов организации нет ограничения по времени.",
    },
    "chat.messageDeleteWindowMinutes": {
      label: "Срок удаления сообщения (минуты)",
      description: "Сколько минут после отправки можно удалять свои обычные сообщения. 0 — без ограничений, максимум 10080 (7 дней). Для управляющих пространствами и администраторов организации срок не ограничен.",
    },
    "chat.ephemeral.enabled": {
      label: "Чаты с исчезающими сообщениями",
      description: "Позволяет создавать отдельные чаты на двоих с исчезающими сообщениями без форматирования помимо обычной личной переписки. По умолчанию отключено.",
    },
    "chat.ephemeral.minReadSeconds": {
      label: "Минимальное время до удаления после прочтения (секунды)",
      description: "Минимальная допустимая задержка автоудаления после прочтения в чатах с исчезающими сообщениями. От 5 до 604800 секунд, по умолчанию 5.",
    },
    "chat.ephemeral.maxReadSeconds": {
      label: "Максимальное время до удаления после прочтения (секунды)",
      description: "Максимальная допустимая задержка автоудаления после прочтения в чатах с исчезающими сообщениями. От 5 до 2592000 секунд, по умолчанию 604800 (7 дней).",
    },
    "chat.ephemeral.defaultReadSeconds": {
      label: "Время до удаления после прочтения по умолчанию (секунды)",
      description: "Задержка автоудаления после прочтения, предлагаемая в новых чатах с исчезающими сообщениями. От 5 до 2592000 секунд, по умолчанию 30.",
    },
    "chat.ephemeral.minUnreadSeconds": {
      label: "Минимальный срок хранения непрочитанных сообщений (секунды)",
      description: "Минимальный допустимый срок хранения непрочитанных сообщений в чатах с исчезающими сообщениями. От 60 до 2592000 секунд, по умолчанию 300 (5 минут).",
    },
    "chat.ephemeral.maxUnreadSeconds": {
      label: "Максимальный срок хранения непрочитанных сообщений (секунды)",
      description: "Максимальный допустимый срок хранения непрочитанных сообщений в чатах с исчезающими сообщениями. От 60 до 2592000 секунд, по умолчанию 604800 (7 дней).",
    },
    "chat.ephemeral.defaultUnreadSeconds": {
      label: "Срок хранения непрочитанных сообщений по умолчанию (секунды)",
      description: "Срок хранения непрочитанных сообщений, предлагаемый в новых чатах с исчезающими сообщениями. От 60 до 2592000 секунд, по умолчанию 86400 (24 часа).",
    },
    "chat.linkCards.workspace": {
      label: "Карточки ссылок рабочего пространства",
      description: "Показывает в чате распознанные ссылки на файлы и ресурсы рабочего пространства в виде карточек после проверки прав.",
    },
    "chat.readReceipts": {
      label: "Отчёты о прочтении",
      description: "Разрешите каждому выбирать, отправлять ли отчёты о прочтении, или принудительно включите либо отключите их для всей организации.",
      options: { "personal": "По выбору пользователя", "on": "Всегда включены", "off": "Всегда отключены" },
    },
    "chat.linkPreviews.outside": {
      label: "Предпросмотр внешних ссылок",
      description: "Сервер получает для отправителя карточку предпросмотра внешних https-ссылок и сохраняет изображения в объектном хранилище рабочего пространства. Читатели не обращаются к внешним сайтам напрямую.",
    },
    "chat.linkPreviews.withGuests": {
      label: "Предпросмотр внешних ссылок в беседах с гостями",
      description: "Если отключить, в беседах с гостями или внешними участниками не создаются карточки предпросмотра внешних ссылок.",
    },
    "chat.linkPreviews.blockedDomains": {
      label: "Домены с запретом предпросмотра ссылок",
      description: "Домены и их поддомены, с которых сервер чата никогда не загружает данные для предпросмотра внешних ссылок.",
    },
    "chat.linkPreviews.allowedDomains": {
      label: "Домены с разрешённым предпросмотром ссылок",
      description: "Необязательный список доменов для предпросмотра внешних ссылок. Если список пуст, разрешены все незаблокированные общедоступные домены https.",
    },
    "chat.screenshots.enabled": {
      label: "Снимки экрана в поле сообщения",
      description: "В поле сообщения можно сделать снимок вкладки, окна или экрана, обрезать его, добавить пометки и прикрепить к сообщению. Как и вставленные изображения, снимок сохраняется на Диске отправителя. По умолчанию включено. Такой кнопки нет в Google Chat, она знакома по другим чатам.",
    },
    "chat.screenRecording.enabled": {
      label: "Запись экрана в поле сообщения",
      description: "Позволяет записать вкладку, окно или экран, при желании добавить свой голос и прикрепить видео к сообщению. Во время звонка эта функция недоступна. Запись самой встречи уведомляет всех участников. По умолчанию включено.",
    },
    "chat.screenRecording.maxSeconds": {
      label: "Максимальная длительность записи экрана (секунды)",
      description: "Максимальная длительность записи в поле сообщения от 10 до 1800 секунд. По умолчанию 180 секунд, как 3 минуты в Google Chat. Верхняя граница — 30 минут, как при записи экрана в Google Vids.",
    },
    "chat.videoMessages.enabled": {
      label: "Видеосообщения",
      description: "Добавляет видеосообщения в меню записи. Участники могут записывать видео с камеры со звуком микрофона, просматривать, перезаписывать и отправлять его. Видео хранится на Диске отправителя, как и другие загруженные файлы. По умолчанию включено, как в Google Chat.",
    },
    "chat.videoMessage.maxSeconds": {
      label: "Максимальная длительность видеосообщения (секунды)",
      description: "Длительность видеосообщения ограничивается значением от 10 до 180 секунд. По умолчанию и максимум — 3 минуты, как в Google Chat.",
    },
    "chat.linkPreviews.cacheMinutes": {
      label: "Срок хранения предпросмотра внешних ссылок в кеше (минуты)",
      description: "Сколько минут каждая организация хранит загруженные карточки внешних ссылок в кеше. 0 отключает кеш, по умолчанию 60 минут.",
    },
    "chat.linkPreviews.personal": {
      label: "Предпросмотр отправленных мной внешних ссылок",
      description: "Если отключить эту личную настройку, отправленные вами внешние https-ссылки останутся обычными ссылками без карточки предпросмотра.",
    },
    "chat.notificationPauseMinutes": {
      label: "Сроки режима «Не беспокоить» в чате",
      description: "Готовые варианты длительности паузы в минутах для всех уведомлений чата.",
    },
    "chat.quickReactions": {
      label: "Быстрые реакции",
      description: "При наведении на сообщение панель показывает 3 последних использованных эмодзи. Пустые места заполняются стандартными эмодзи.",
    },
    "chat.matrix.jwtKey": {
      label: "Ключ сервера сообщений",
      description: "Ключ из [global.jwt], с помощью которого сервер сообщений проверяет вход в рабочее пространство. Пользователям не нужно входить на этот сервер напрямую.",
    },
    "chat.matrix.jwtIssuer": {
      label: "Издатель данных для входа",
      description: "Издатель, которого сервер сообщений ожидает в данных для входа в рабочее пространство. Соответствует issuer в [global.jwt].",
    },
    "chat.matrix.jwtAudience": {
      label: "Получатель данных для входа",
      description: "Получатель, которого сервер сообщений ожидает в данных для входа в рабочее пространство. Соответствует audience в [global.jwt].",
    },
    "chat.guests.allowed": {
      label: "Доступ гостей к Чату",
      description: "По умолчанию включено. При отключении все гости сразу теряют доступ к Чату. Участники сохраняют свои беседы. Так же по умолчанию настроен внешний чат в Google Workspace.",
    },
    "chat.guests.whoMayAdd": {
      label: "Кто может добавлять гостей",
      description: "В пространствах с гостями добавлять их могут все участники (по умолчанию) или только управляющие. Добавление можно запретить всем.",
      options: { "none": "Никто", "managers": "Только управляющие", "members": "Все участники" },
    },
    "chat.guests.domains": {
      label: "Домены гостей",
      description: "Почтовые домены гостей, которых можно добавлять, например partner.example. Оставьте поле пустым, чтобы разрешить все домены гостей, одобренные организацией.",
    },
    "chat.guests.directMessages": {
      label: "Личные беседы по инициативе гостей",
      description: "Разрешает гостям начинать личную беседу с участником организации.",
    },
    "chat.guests.createSpaces": {
      label: "Создание пространств гостями",
      description: "Разрешает гостям создавать собственные пространства. По умолчанию отключено.",
    },
    "chat.guests.fileRole": {
      label: "Максимальные права гостей на общие файлы",
      description: "Наивысший уровень доступа, который гости получают при предоставлении файла участникам их беседы.",
      options: { "viewer": "Читатель", "commenter": "Комментатор", "editor": "Редактор" },
    },
    "chat.history.mode": {
      label: "История сообщений для новых участников",
      description: "История, доступная новым участникам групповой беседы или пространства. По умолчанию видны все сообщения. Если настройка не заблокирована, добавляющий участника может изменить выбор.",
      options: { "none": "Не показывать", "last": "Последние сообщения", "all": "Все сообщения" },
    },
    "chat.history.count": {
      label: "Число прежних сообщений для новых участников",
      description: "Сколько сообщений по умолчанию видят новые участники при выборе варианта «Последние сообщения».",
    },
    "chat.history.maxCount": {
      label: "Лимит прежних сообщений для новых участников",
      description: "Сколько сообщений можно показать новым участникам при выборе варианта «Последние сообщения».",
    },
    "chat.history.locked": {
      label: "Зафиксировать настройки истории для новых участников",
      description: "Если включено, при добавлении участников применяется заданный здесь объём истории без возможности его изменить.",
    },
    "chat.history.guestMode": {
      label: "История сообщений для гостей",
      description: "История, доступная гостям после вступления в пространство. По умолчанию прежние сообщения скрыты.",
      options: { "none": "Не показывать", "last": "Последние сообщения", "all": "Все сообщения" },
    },
    "chat.history.guestCount": {
      label: "Число прежних сообщений для гостей",
      description: "Сколько сообщений по умолчанию видят гости при выборе варианта «Последние сообщения».",
    },
    "chat.history.guestMaxCount": {
      label: "Лимит прежних сообщений для гостей",
      description: "Максимальное число прежних сообщений, которые можно показать гостю при добавлении.",
    },
    "chat.history.guestLocked": {
      label: "Зафиксировать настройки истории для гостей",
      description: "Если включено, при добавлении гостей применяется заданный здесь объём истории без возможности его изменить.",
    },
    "chat.retention.directDays": {
      label: "Срок хранения личных и групповых сообщений в днях",
      description: "По истечении срока сообщения удаляются у всех. Укажите 0 для бессрочного хранения. Это также поведение Google Workspace по умолчанию.",
    },
    "chat.retention.spaceDays": {
      label: "Срок хранения сообщений пространств в днях",
      description: "По истечении срока сообщения пространств удаляются у всех. Укажите 0 для бессрочного хранения. Это также поведение Google Workspace по умолчанию.",
    },
    "chat.messages.perMinute": {
      label: "Сообщений в минуту",
      description: "Количество сообщений, которые один человек может отправить за минуту. По умолчанию 60. Это соответствует лимиту Google Chat API на записи в одном пространстве за минуту.",
    },
    "chat.forward.outsideScope": {
      label: "Беседы с разрешённой внешней пересылкой",
      description: "Разрешите внешнюю пересылку из всех бесед, только из групп и пространств, явно связанных с выбранными отделами, или запретите её везде.",
      options: { "none": "Запретить пересылку", "groups": "Беседы выбранных отделов", "all": "Все беседы" },
    },
    "chat.forward.allowedDepartments": {
      label: "Отделы с правом внешней пересылки",
      description: "Укажите идентификаторы групп организации. В режиме выбранных отделов внешняя пересылка разрешена только из бесед, явно связанных с этими группами. Пустой список запрещает её для всех.",
    },
    "chat.forward.roomsWithGuests": {
      label: "Разрешить внешнюю пересылку из бесед с гостями",
      description: "Если выключено, даже участники не могут пересылать сообщения за пределы организации из бесед с гостями. Гостям внешняя пересылка запрещена всегда.",
    },
    "chat.forward.allowedDestinations": {
      label: "Разрешённые внешние адресаты для каждой беседы",
      description: "Каждая запись — массив JSON из двух строк с идентификаторами источника и назначения. Пустой список запрещает все пересылки. Знак * означает все настроенные цели, разрешённые их политикой аудитории.",
    },
    "chat.forward.copyTargets": {
      label: "Внешние адресаты, которым разрешено получать копии файлов",
      description: "Укажите идентификаторы разрешённых целей рабочего пространства или * для всех настроенных целей. При пустом списке пересылаются только защищённые ссылки на Диск.",
    },
    "chat.forward.maxCopyBytes": {
      label: "Максимальный размер пересылаемой копии файла в байтах",
      description: "Положительное значение разрешает пересылать копии файлов в пределах лимита выбранным адресатам. При значении 0 пересылаются только ссылки.",
    },
    "chat.voiceMessages": {
      label: "Голосовые сообщения",
      description: "Разрешает отправку голосовых сообщений. Запись хранится вместе с сообщением. Если для chat.voiceMessage выбрана речевая модель, расшифровка становится текстом сообщения. Голосовой ввод настраивается отдельно в chat.voice. По умолчанию включено.",
    },
    "chat.agents.managedMode": {
      label: "Режим управления агентами пространств",
      description: "Позволяет управляющим включить режим управления, в котором агент отвечает и выполняет задачи без упоминания. Если режим выключен, агент действует только после упоминания участником.",
    },
    "chat.agents.waitSeconds": {
      label: "Задержка перед самостоятельным ответом агента (секунды)",
      description: "В режиме управления агент сначала ждёт ответа участников и только потом отвечает сам.",
    },
    "chat.agents.perHour": {
      label: "Лимит сообщений агента без упоминания за час",
      description: "Сколько сообщений в час агент может отправлять в одном пространстве без упоминания. При достижении лимита такие сообщения приостанавливаются. Управляющие и тот, кто назначил агента, получают уведомление.",
    },
    "chat.agents.perDay": {
      label: "Лимит сообщений агента без упоминания за день",
      description: "Сколько сообщений в день агент может отправлять в одном пространстве без упоминания.",
    },
    "chat.agents.perThread": {
      label: "Лимит самостоятельных ответов агента в ветке",
      description: "Сколько раз агент может сам ответить в одной ветке, прежде чем человек снова что-то напишет.",
    },
    "chat.agents.digestTime": {
      label: "Время создания сводки пространства",
      description: "Укажите время создания ежедневной или еженедельной сводки в формате HH:MM по часовому поясу организации.",
    },
    "chat.agents.digestWeekday": {
      label: "День создания еженедельной сводки пространства",
      description: "1 — понедельник, 7 — воскресенье. По умолчанию используется первый рабочий день недели.",
    },
    "chat.agents.quietDays": {
      label: "Дней без ответа до закрытия ветки",
      description: "После стольких дней без ответа длинная ветка считается закрытой, а агент в режиме управления публикует выводы.",
    },
    "chat.agents.quietReplies": {
      label: "Число ответов для автоматического закрытия ветки",
      description: "После долгого перерыва автоматически закрываются только ветки, где набралось не меньше указанного числа ответов.",
    },
    "chat.agents.todoWeeklyTime": {
      label: "Время публикации еженедельного списка задач пространства",
      description: "Укажите в формате HH:MM по часовому поясу организации, когда агент публикует еженедельный список незавершённых задач.",
    },
    "chat.agents.todoWeeklyWeekday": {
      label: "День публикации еженедельного списка задач пространства",
      description: "1 — понедельник, 7 — воскресенье. По умолчанию используется первый рабочий день недели.",
    },
    "chat.agents.todoDueDayTime": {
      label: "Время напоминания в день срока задачи",
      description: "Для задач пространства со сроком без времени укажите время напоминания в день срока в формате HH:MM по часовому поясу организации.",
    },
    "chat.notifications.text": {
      label: "Показывать текст сообщений в уведомлениях",
      description: "Если отключить, будут видны только отправитель и беседа. В push-уведомлениях на телефоне текст сообщения не показывается при любой настройке.",
    },
  },
  "pl-PL": {
    "chat.agents.allowed": {
      label: "Agenci pokojów",
      description: "Pozwala menedżerom pokoju wyznaczyć dedykowanego, osobistego lub upoważnionego agenta organizacji. Wyłączenie wstrzymuje dotychczasowych agentów bez usuwania ustawień.",
    },
    "chat.provider": {
      label: "System przechowywania danych Czatu",
      description: "Wybierz miejsce przechowywania wiadomości i nagrań głosowych Czatu. Tryb auto (domyślny) używa Matrix, jeśli ustawiono chat.matrix.url, a w przeciwnym razie wbudowanej bazy danych obszaru roboczego (SQLite/PostgreSQL). Tryb builtin zawsze używa wbudowanej bazy. Tryb matrix wymaga serwera macierzystego Matrix (Tuwunel). Tryb none wyłącza Czat w tej organizacji.",
      options: { "auto": "Wybór automatyczny", "builtin": "Wbudowana baza danych", "matrix": "Matrix", "none": "Wyłącz Czat" },
    },
    "chat.matrix.url": {
      label: "Serwer macierzysty Matrix (opcjonalnie)",
      description: "Adres serwera macierzystego Matrix (Tuwunel) organizacji, dostępny tylko z serwera obszaru roboczego. Pozostaw puste, aby używać wbudowanego Czatu. Jeśli ustawisz też chat.matrix.jwtKey, Matrix zastąpi wbudowany Czat w tej organizacji.",
    },
    "chat.agents.inactiveDays": {
      label: "Dni do uznania członka pokoju za nieaktywnego",
      description: "Gdy członek przez ten czas nie czyta ani nie publikuje wiadomości, agent proponuje menedżerom weryfikację. Domyślnie 90 dni. Agent sam nikogo nie usuwa.",
    },
    "chat.agents.welcomeBatchSeconds": {
      label: "Czas grupowania powitań przez agenta (sekundy)",
      description: "Osoby, które w tym czasie dołączą do tego samego pokoju, otrzymają jedno wspólne powitanie z jego zasadami. Domyślnie 600 sekund (10 minut).",
    },
    "chat.historyDefault": {
      label: "Domyślna historia rozmów",
      description: "Określa, czy historia jest domyślnie włączona w nowych pokojach i rozmowach.",
      options: { "on": "Włączona", "off": "Wyłączona" },
    },
    "chat.historyDefaultLocked": {
      label: "Zablokuj ustawienie historii rozmów",
      description: "Gdy blokada jest włączona, członkowie i menedżerowie pokoi nie mogą włączać ani wyłączać historii poszczególnych rozmów.",
    },
    "chat.historyToggleAllowedBy": {
      label: "Kto może zmieniać ustawienie historii rozmów",
      description: "Po odblokowaniu ustawienia opcja participants pozwala włączać i wyłączać historię poszczególnych rozmów menedżerom pokoi, uczestnikom rozmów prywatnych lub grupowych oprócz gości i administratorom organizacji. Opcja managers pozwala na to menedżerom pokoi i administratorom organizacji, a admins tylko administratorom organizacji.",
      options: { "participants": "Uczestnicy", "managers": "Menedżerowie", "admins": "Administratorzy" },
    },
    "chat.historyOffExpiryHours": {
      label: "Ważność wiadomości przy wyłączonej historii (godziny)",
      description: "Po ilu godzinach automatycznie wygasają zwykłe wiadomości wysłane przy wyłączonej historii. Od 1 do 168, domyślnie 24 jak w Google Chat.",
    },
    "chat.messageExpiryDays": {
      label: "Automatyczne wygasanie wiadomości organizacji (dni)",
      description: "Po ilu dniach wiadomości organizacji na czacie automatycznie wygasają zgodnie z zasadami przechowywania. Wartość 0 wyłącza wygasanie. Aktywne blokady prawne i reguły zachowania zawsze chronią wiadomości przed usunięciem.",
    },
    "chat.emojiUploads": {
      label: "Zezwalaj członkom na przesyłanie emoji",
      description: "Członkowie mogą przesyłać własne emoji do czatu organizacji. Administratorzy zawsze mają taką możliwość.",
    },
    "chat.emojiReview": {
      label: "Sprawdzaj emoji przesłane przez członków",
      description: "Nowe emoji przesłane przez członków wymagają zatwierdzenia przez administratora, zanim będzie można ich używać w wiadomościach i reakcjach.",
    },
    "chat.autoAcceptInvitations": {
      label: "Automatycznie przyjmuj zaproszenia do czatu",
      description: "Po włączeniu zaproszeni członkowie organizacji automatycznie dołączają do wewnętrznych pokoi i rozmów prywatnych. Po wyłączeniu zaproszenia czekają w kolejce na przyjęcie lub odrzucenie.",
    },
    "chat.externalMessaging": {
      label: "Zasady wiadomości zewnętrznych",
      description: "Rozmowy prywatne i grupowe z gośćmi z zewnątrz. Opcja off blokuje je wszystkie, trusted_domains zezwala tylko na gości z domen zaufanych partnerów, a anyone na wszystkich dopuszczonych gości.",
      options: { "off": "Wyłączone", "trusted_domains": "Tylko zaufane domeny", "anyone": "Wszyscy" },
    },
    "chat.externalSpaces": {
      label: "Zasady pokoi zewnętrznych",
      description: "Opcja off blokuje tworzenie pokoi zewnętrznych i dodawanie członków z zewnątrz. Opcja trusted_domains zezwala tylko na gości z domen zaufanych partnerów, a anyone na wszystkich dopuszczonych gości.",
      options: { "off": "Wyłączone", "trusted_domains": "Tylko zaufane domeny", "anyone": "Wszyscy" },
    },
    "chat.fileSharing": {
      label: "Udostępnianie plików w rozmowach",
      description: "Dołączanie i przesyłanie plików z Dysku oraz przyznawanie do nich dostępu na czacie. Opcja all pozwala na to we wszystkich rozmowach, internal_only wyklucza rozmowy z osobami z zewnątrz, a off blokuje udostępnianie plików wszędzie.",
      options: { "off": "Wyłączone", "internal_only": "Tylko rozmowy wewnętrzne", "all": "Wszystkie rozmowy" },
    },
    "chat.externalFileSharing": {
      label: "Zezwalaj na udostępnianie plików w rozmowach zewnętrznych",
      description: "Po wyłączeniu w rozmowach z osobami z zewnątrz lub otwartych dla gości nie można dołączać ani przesyłać plików ani przyznawać do nich dostępu.",
    },
    "chat.thirdPartyApps": {
      label: "Aplikacje czatu innych firm",
      description: "Zewnętrzne aplikacje i łączniki w pokojach i rozmowach. Opcja allowed zezwala na zatwierdzone aplikacje zgodnie z identity.appAccess, trusted_only tylko na aplikacje zaufane według administratora, a off wyłącza wszystkie.",
      options: { "off": "Wyłączone", "trusted_only": "Tylko zaufane aplikacje", "allowed": "Dozwolone" },
    },
    "chat.thirdPartyApps.allowlist": {
      label: "Zaufane aplikacje czatu innych firm",
      description: "Identyfikatory łączników i aplikacji innych firm wyraźnie dopuszczonych na czacie, gdy chat.thirdPartyApps ma wartość trusted_only.",
    },
    "chat.messageTakeBack": {
      label: "Sposób wycofywania wiadomości",
      description: "Opcja remove (domyślna) pozwala autorowi usunąć wiadomość w dowolnym momencie. W trybie recall wycofanie jest możliwe tylko w określonym czasie i pozostawia widoczne powiadomienie.",
      options: { "remove": "Usuń wiadomość", "recall": "Wycofaj w określonym czasie" },
    },
    "chat.recallWindowMinutes": {
      label: "Czas na wycofanie wiadomości (minuty)",
      description: "Ile minut po wysłaniu autor może wycofać wiadomość w trybie wycofywania. Od 2 do 10080, domyślnie 1440 (24 godziny).",
    },
    "chat.recallReedit": {
      label: "Zezwalaj na ponowną edycję po wycofaniu",
      description: "Przez krótki czas po wycofaniu wiadomości autor może przywrócić jej tekst w polu wpisywania i go edytować.",
    },
    "chat.recallReeditMinutes": {
      label: "Czas na edycję po wycofaniu (minuty)",
      description: "Ile minut po wycofaniu wiadomości aplikacja umożliwia ponowną edycję tekstu. Od 1 do 60, domyślnie 5.",
    },
    "chat.messageEditEnabled": {
      label: "Zezwalaj na edycję własnych wiadomości",
      description: "Pozwala edytować własne zwykłe wiadomości po wysłaniu. Domyślnie włączone.",
    },
    "chat.messageEditWindowMinutes": {
      label: "Czas na edycję wiadomości (minuty)",
      description: "Czas na edycję własnych zwykłych wiadomości po wysłaniu. 0 oznacza brak limitu, maksymalnie 10080 minut (7 dni).",
    },
    "chat.messageDeleteEnabled": {
      label: "Zezwalaj na usuwanie własnych wiadomości",
      description: "Pozwala usuwać własne zwykłe wiadomości po wysłaniu. Domyślnie włączone. Menedżerów pokoi i administratorów organizacji nie obowiązuje limit czasu.",
    },
    "chat.messageDeleteWindowMinutes": {
      label: "Czas na usunięcie wiadomości (minuty)",
      description: "Czas na usunięcie własnych zwykłych wiadomości po wysłaniu. 0 oznacza brak limitu, maksymalnie 10080 minut (7 dni). Limit nie dotyczy menedżerów pokoi i administratorów organizacji.",
    },
    "chat.ephemeral.enabled": {
      label: "Rozmowy ze znikającymi wiadomościami",
      description: "Pozwala rozpoczynać osobne rozmowy dwóch osób ze znikającymi wiadomościami tekstowymi bez formatowania obok zwykłych rozmów prywatnych. Domyślnie wyłączone.",
    },
    "chat.ephemeral.minReadSeconds": {
      label: "Minimalny czas do usunięcia po odczytaniu (sekundy)",
      description: "Najkrótszy dozwolony czas do automatycznego usunięcia znikającej wiadomości po odczytaniu. Od 5 do 604800 sekund, domyślnie 5.",
    },
    "chat.ephemeral.maxReadSeconds": {
      label: "Maksymalny czas do usunięcia po odczytaniu (sekundy)",
      description: "Najdłuższy dozwolony czas do automatycznego usunięcia znikającej wiadomości po odczytaniu. Od 5 do 2592000 sekund, domyślnie 604800 (7 dni).",
    },
    "chat.ephemeral.defaultReadSeconds": {
      label: "Domyślny czas do usunięcia po odczytaniu (sekundy)",
      description: "Proponowany czas do automatycznego usunięcia wiadomości po odczytaniu w nowych rozmowach ze znikającymi wiadomościami. Od 5 do 2592000 sekund, domyślnie 30.",
    },
    "chat.ephemeral.minUnreadSeconds": {
      label: "Minimalny czas przechowywania nieprzeczytanych wiadomości (sekundy)",
      description: "Najkrótszy dozwolony czas przechowywania nieprzeczytanych wiadomości w rozmowach ze znikającymi wiadomościami. Od 60 do 2592000 sekund, domyślnie 300 (5 minut).",
    },
    "chat.ephemeral.maxUnreadSeconds": {
      label: "Maksymalny czas przechowywania nieprzeczytanych wiadomości (sekundy)",
      description: "Najdłuższy dozwolony czas przechowywania nieprzeczytanych wiadomości w rozmowach ze znikającymi wiadomościami. Od 60 do 2592000 sekund, domyślnie 604800 (7 dni).",
    },
    "chat.ephemeral.defaultUnreadSeconds": {
      label: "Domyślny czas przechowywania nieprzeczytanych wiadomości (sekundy)",
      description: "Proponowany czas przechowywania nieprzeczytanych wiadomości w nowych rozmowach ze znikającymi wiadomościami. Od 60 do 2592000 sekund, domyślnie 86400 (24 godziny).",
    },
    "chat.linkCards.workspace": {
      label: "Karty linków do obszaru roboczego",
      description: "Po sprawdzeniu uprawnień wyświetla na czacie rozpoznane linki do plików i zasobów obszaru roboczego w postaci kart.",
    },
    "chat.readReceipts": {
      label: "Potwierdzenia odczytu",
      description: "Pozwól każdej osobie zdecydować, czy wysyłać potwierdzenia odczytu, lub wymuś ich włączenie albo wyłączenie w całej organizacji.",
      options: { "personal": "Wybór użytkownika", "on": "Zawsze włączone", "off": "Zawsze wyłączone" },
    },
    "chat.linkPreviews.outside": {
      label: "Podgląd linków zewnętrznych",
      description: "Serwer pobiera dla nadawcy kartę podglądu zewnętrznych linków https i zapisuje obrazy w magazynie obiektów obszaru roboczego. Czytelnicy nigdy nie łączą się bezpośrednio z zewnętrznymi witrynami.",
    },
    "chat.linkPreviews.withGuests": {
      label: "Podgląd linków zewnętrznych w rozmowach z gośćmi",
      description: "Po wyłączeniu w rozmowach z gośćmi lub członkami z zewnątrz nie powstają podglądy linków zewnętrznych.",
    },
    "chat.linkPreviews.blockedDomains": {
      label: "Domeny z blokadą podglądu linków",
      description: "Domeny i ich subdomeny, z których serwer czatu nigdy nie pobiera podglądów linków zewnętrznych.",
    },
    "chat.linkPreviews.allowedDomains": {
      label: "Domeny z dozwolonym podglądem linków",
      description: "Opcjonalna lista domen dozwolonych do podglądu linków zewnętrznych. Pozostaw pustą, aby zezwolić na wszystkie niezablokowane publiczne domeny https.",
    },
    "chat.screenshots.enabled": {
      label: "Zrzuty ekranu w polu wiadomości",
      description: "Pozwala wykonać zrzut karty, okna lub ekranu, przyciąć go, dodać adnotacje i załączyć do wiadomości. Podobnie jak wklejone obrazy trafia on na Dysk nadawcy. Domyślnie włączone. Tego przycisku znanego z innych komunikatorów nie ma w Google Chat.",
    },
    "chat.screenRecording.enabled": {
      label: "Nagrywanie ekranu w polu wiadomości",
      description: "Pozwala nagrać kartę, okno lub ekran, opcjonalnie z głosem, i dodać film do wiadomości. Podczas rozmowy ta funkcja jest niedostępna. Nagrywanie spotkania powiadamia wszystkich uczestników. Domyślnie włączone.",
    },
    "chat.screenRecording.maxSeconds": {
      label: "Maksymalny czas nagrania ekranu (sekundy)",
      description: "Maksymalny czas nagrania w polu wiadomości od 10 do 1800 sekund. Domyślne 180 sekund odpowiada 3 minutom w Google Chat, a limit 30 minutom nagrywania ekranu w Google Vids.",
    },
    "chat.videoMessages.enabled": {
      label: "Wiadomości wideo",
      description: "Dodaje wiadomości wideo do menu nagrywania. Członkowie mogą nagrać film kamerą i mikrofonem, obejrzeć go, nagrać ponownie lub wysłać. Film trafia na Dysk nadawcy jak inne przesłane pliki. Domyślnie włączone jak w Google Chat.",
    },
    "chat.videoMessage.maxSeconds": {
      label: "Maksymalna długość wiadomości wideo (sekundy)",
      description: "Maksymalna długość od 10 do 180 sekund. Wartość domyślna i górny limit to 3 minuty, jak w Google Chat.",
    },
    "chat.linkPreviews.cacheMinutes": {
      label: "Czas przechowywania podglądu linków zewnętrznych w pamięci podręcznej (minuty)",
      description: "Ile minut każda organizacja przechowuje pobrane podglądy linków zewnętrznych w pamięci podręcznej. 0 wyłącza pamięć podręczną, domyślnie 60 minut.",
    },
    "chat.linkPreviews.personal": {
      label: "Podgląd wysyłanych przeze mnie linków zewnętrznych",
      description: "Gdy wyłączysz to ustawienie osobiste, wysyłane przez Ciebie zewnętrzne linki https pozostaną zwykłymi linkami bez karty podglądu.",
    },
    "chat.notificationPauseMinutes": {
      label: "Czasy trwania trybu Nie przeszkadzać na czacie",
      description: "Wstępnie ustawione czasy w minutach, na jakie można wstrzymać wszystkie powiadomienia czatu.",
    },
    "chat.quickReactions": {
      label: "Szybkie reakcje",
      description: "Po najechaniu na wiadomość pasek pokazuje 3 ostatnio używane emoji. Brakujące pozycje uzupełniają domyślne emoji.",
    },
    "chat.matrix.jwtKey": {
      label: "Klucz serwera wiadomości",
      description: "Klucz z [global.jwt], którym serwer wiadomości weryfikuje logowania do obszaru roboczego. Użytkownicy nie logują się bezpośrednio na ten serwer.",
    },
    "chat.matrix.jwtIssuer": {
      label: "Wystawca danych logowania",
      description: "Wystawca oczekiwany przez serwer wiadomości w danych logowania do obszaru roboczego. Odpowiada polu issuer w [global.jwt].",
    },
    "chat.matrix.jwtAudience": {
      label: "Odbiorca danych logowania",
      description: "Odbiorca oczekiwany przez serwer wiadomości w danych logowania do obszaru roboczego. Odpowiada polu audience w [global.jwt].",
    },
    "chat.guests.allowed": {
      label: "Dostęp gości do Czatu",
      description: "Domyślnie włączone. Po wyłączeniu wszyscy goście natychmiast tracą dostęp do Czatu. Członkowie zachowują rozmowy. Takie jest też domyślne ustawienie czatu zewnętrznego w Google Workspace.",
    },
    "chat.guests.whoMayAdd": {
      label: "Kto może dodawać gości",
      description: "W pokojach obsługujących gości można zabronić ich dodawania lub zezwolić na to tylko menedżerom albo wszystkim członkom. Domyślnie mogą to robić wszyscy członkowie.",
      options: { "none": "Nikt", "managers": "Tylko menedżerowie", "members": "Wszyscy członkowie" },
    },
    "chat.guests.domains": {
      label: "Domeny gości",
      description: "Domeny e-mail gości, których można dodać, np. partner.example. Pozostaw puste, aby zezwolić na wszystkie domeny gości dozwolone przez organizację.",
    },
    "chat.guests.directMessages": {
      label: "Rozmowy prywatne inicjowane przez gości",
      description: "Pozwala gościom rozpoczynać prywatne rozmowy z członkami organizacji.",
    },
    "chat.guests.createSpaces": {
      label: "Tworzenie pokojów przez gości",
      description: "Pozwala gościom tworzyć własne pokoje. Domyślnie wyłączone.",
    },
    "chat.guests.fileRole": {
      label: "Maksymalne uprawnienia gości do udostępnionych plików",
      description: "Najwyższy poziom dostępu przyznawany gościom, gdy plik jest udostępniany w rozmowie, w której uczestniczą.",
      options: { "viewer": "Czytelnik", "commenter": "Komentujący", "editor": "Edytujący" },
    },
    "chat.history.mode": {
      label: "Historia dla nowych członków",
      description: "Historia widoczna dla nowych członków rozmowy grupowej lub pokoju. Domyślnie widzą wszystkie wiadomości. Jeśli ustawienie nie jest zablokowane, osoba dodająca członka może zmienić zakres.",
      options: { "none": "Nie pokazuj", "last": "Ostatnie wiadomości", "all": "Wszystkie wiadomości" },
    },
    "chat.history.count": {
      label: "Liczba wcześniejszych wiadomości dla nowych członków",
      description: "Domyślna liczba wiadomości widocznych dla nowych członków po wybraniu opcji „Ostatnie wiadomości”.",
    },
    "chat.history.maxCount": {
      label: "Limit wcześniejszych wiadomości dla nowych członków",
      description: "Maksymalna liczba wiadomości widocznych dla nowych członków po wybraniu opcji „Ostatnie wiadomości”.",
    },
    "chat.history.locked": {
      label: "Zablokuj ustawienia historii dla nowych członków",
      description: "Po włączeniu przy dodawaniu członków obowiązuje ustawiony tu zakres i nie można wybrać innego.",
    },
    "chat.history.guestMode": {
      label: "Historia dla gości",
      description: "Historia widoczna dla gości po dołączeniu do pokoju. Domyślnie wcześniejsze wiadomości są ukryte.",
      options: { "none": "Nie pokazuj", "last": "Ostatnie wiadomości", "all": "Wszystkie wiadomości" },
    },
    "chat.history.guestCount": {
      label: "Liczba wcześniejszych wiadomości dla gości",
      description: "Domyślna liczba wiadomości widocznych dla gości po wybraniu opcji „Ostatnie wiadomości”.",
    },
    "chat.history.guestMaxCount": {
      label: "Limit wcześniejszych wiadomości dla gości",
      description: "Maksymalna liczba wcześniejszych wiadomości, które można pokazać dodawanemu gościowi.",
    },
    "chat.history.guestLocked": {
      label: "Zablokuj ustawienia historii dla gości",
      description: "Po włączeniu przy dodawaniu gości obowiązuje ustawiony tu zakres i nie można wybrać innego.",
    },
    "chat.retention.directDays": {
      label: "Dni przechowywania wiadomości prywatnych i grupowych",
      description: "Po upływie tego czasu wiadomości są usuwane u wszystkich. Ustaw 0, aby zachować je bezterminowo. Tak samo domyślnie działa Google Workspace.",
    },
    "chat.retention.spaceDays": {
      label: "Dni przechowywania wiadomości w pokojach",
      description: "Po upływie tego czasu wiadomości w pokojach są usuwane u wszystkich. Ustaw 0, aby zachować je bezterminowo. Tak samo domyślnie działa Google Workspace.",
    },
    "chat.messages.perMinute": {
      label: "Wiadomości na minutę",
      description: "Liczba wiadomości, które może wysłać jedna osoba na minutę. Domyślnie 60. Odpowiada to limitowi zapisów na minutę w jednym pokoju w Google Chat API.",
    },
    "chat.forward.outsideScope": {
      label: "Rozmowy z możliwością przekazywania na zewnątrz",
      description: "Zezwól na przekazywanie na zewnątrz ze wszystkich rozmów lub tylko z grup i pokojów jawnie powiązanych z wybranymi działami albo całkowicie je wyłącz.",
      options: { "none": "Zabroń przekazywania", "groups": "Rozmowy wybranych działów", "all": "Wszystkie rozmowy" },
    },
    "chat.forward.allowedDepartments": {
      label: "Działy z prawem przekazywania na zewnątrz",
      description: "Podaj identyfikatory grup organizacji. W trybie wybranych działów przekazywać na zewnątrz można tylko z rozmów jawnie powiązanych z tymi grupami. Pusta lista blokuje wszystkie.",
    },
    "chat.forward.roomsWithGuests": {
      label: "Zezwól na przekazywanie na zewnątrz z rozmów z gośćmi",
      description: "Po wyłączeniu nawet członkowie nie mogą przekazywać na zewnątrz wiadomości z rozmów z gośćmi. Gościom nigdy nie wolno przekazywać wiadomości na zewnątrz.",
    },
    "chat.forward.allowedDestinations": {
      label: "Dozwolone cele zewnętrzne według rozmowy",
      description: "Każda pozycja to tablica JSON z dwoma ciągami znaków, identyfikatorem źródła i celu. Pusta lista blokuje wszystko. Znak * oznacza wszystkie skonfigurowane cele dozwolone przez zasady odbiorców.",
    },
    "chat.forward.copyTargets": {
      label: "Zewnętrzni odbiorcy uprawnieni do otrzymywania kopii plików",
      description: "Podaj identyfikatory dozwolonych celów obszaru roboczego lub * dla wszystkich skonfigurowanych celów. Pusta lista pozwala przekazywać tylko chronione linki do Dysku.",
    },
    "chat.forward.maxCopyBytes": {
      label: "Maksymalny rozmiar przekazywanej kopii pliku w bajtach",
      description: "Wartość dodatnia pozwala przekazywać kopie plików mieszczące się w limicie do wybranych celów. Przy wartości 0 przekazywane są tylko linki.",
    },
    "chat.voiceMessages": {
      label: "Wiadomości głosowe",
      description: "Pozwala wysyłać wiadomości głosowe. Nagranie jest zapisywane z wiadomością. Po wybraniu modelu mowy dla chat.voiceMessage transkrypcja staje się treścią wiadomości. Wprowadzanie głosowe ustawia się osobno w chat.voice. Domyślnie włączone.",
    },
    "chat.agents.managedMode": {
      label: "Tryb zarządzany agentów pokojów",
      description: "Pozwala menedżerom włączyć tryb zarządzany, w którym agent odpowiada i wykonuje zadania bez wzmianki. Po wyłączeniu członek musi najpierw wspomnieć agenta.",
    },
    "chat.agents.waitSeconds": {
      label: "Czas oczekiwania przed samodzielną odpowiedzią agenta (sekundy)",
      description: "W trybie zarządzanym agent czeka na odpowiedź członków, zanim odpowie sam.",
    },
    "chat.agents.perHour": {
      label: "Godzinny limit samodzielnych wiadomości agenta",
      description: "Liczba wiadomości na godzinę, które agent może wysłać w jednym pokoju bez wzmianki. Po wyczerpaniu limitu takie wysyłki są wstrzymywane, a menedżerowie i osoba wyznaczająca agenta otrzymują powiadomienie.",
    },
    "chat.agents.perDay": {
      label: "Dzienny limit samodzielnych wiadomości agenta",
      description: "Liczba wiadomości dziennie, które agent może wysłać w jednym pokoju bez wzmianki.",
    },
    "chat.agents.perThread": {
      label: "Limit samodzielnych odpowiedzi agenta w wątku",
      description: "Ile razy agent może sam odpowiedzieć w jednym wątku, zanim ktoś ponownie w nim napisze.",
    },
    "chat.agents.digestTime": {
      label: "Godzina tworzenia podsumowania pokoju",
      description: "Podaj godzinę tworzenia dziennego lub tygodniowego podsumowania w formacie HH:MM w strefie czasowej organizacji.",
    },
    "chat.agents.digestWeekday": {
      label: "Dzień tygodniowego podsumowania pokoju",
      description: "1 oznacza poniedziałek, a 7 niedzielę. Domyślnie jest to pierwszy dzień roboczy tygodnia.",
    },
    "chat.agents.quietDays": {
      label: "Dni bez odpowiedzi do zamknięcia wątku",
      description: "Po tylu dniach bez odpowiedzi długi wątek uznaje się za zamknięty, a agent w trybie zarządzanym publikuje wnioski.",
    },
    "chat.agents.quietReplies": {
      label: "Liczba odpowiedzi do automatycznego zamknięcia wątku",
      description: "Po dłuższym czasie bez odpowiedzi automatycznie zamykają się tylko wątki z co najmniej tyloma odpowiedziami.",
    },
    "chat.agents.todoWeeklyTime": {
      label: "Godzina publikacji tygodniowej listy zadań pokoju",
      description: "Podaj w formacie HH:MM w strefie czasowej organizacji godzinę publikacji przez agenta tygodniowej listy nieukończonych zadań.",
    },
    "chat.agents.todoWeeklyWeekday": {
      label: "Dzień publikacji tygodniowej listy zadań pokoju",
      description: "1 oznacza poniedziałek, a 7 niedzielę. Domyślnie jest to pierwszy dzień roboczy tygodnia.",
    },
    "chat.agents.todoDueDayTime": {
      label: "Godzina przypomnienia w dniu terminu zadania",
      description: "Jeśli zadanie w pokoju ma datę bez godziny, podaj godzinę przypomnienia w tym dniu w formacie HH:MM w strefie czasowej organizacji.",
    },
    "chat.notifications.text": {
      label: "Pokazuj treść wiadomości w powiadomieniach",
      description: "Po wyłączeniu widać tylko nadawcę i rozmowę. Powiadomienia push na telefonie nigdy nie zawierają treści wiadomości.",
    },
  },
  "sk-SK": {
    "chat.agents.allowed": {
      label: "Agenti priestorov",
      description: "Umožní správcom priestoru vymenovať vyhradeného, osobného alebo oprávneného agenta organizácie. Vypnutie pozastaví existujúcich agentov a zachová ich nastavenia.",
    },
    "chat.provider": {
      label: "Úložisko četu",
      description: "Vyberte, kam sa ukladajú správy a hlasové nahrávky četu. Režim auto (predvolený) použije Matrix, ak je nastavené chat.matrix.url, inak vstavanú databázu pracovného priestoru (SQLite/PostgreSQL). Režim builtin vždy použije vstavanú databázu. Režim matrix vyžaduje domovský server Matrix (Tuwunel). Režim none vypne čet v tejto organizácii.",
      options: { "auto": "Automatický výber", "builtin": "Vstavaná databáza", "matrix": "Matrix", "none": "Vypnúť čet" },
    },
    "chat.matrix.url": {
      label: "Domovský server Matrix (voliteľné)",
      description: "Adresa domovského servera Matrix (Tuwunel) organizácie dostupná iba zo servera pracovného priestoru. Ak pole necháte prázdne, použije sa vstavaný čet. Ak nastavíte aj chat.matrix.jwtKey, vstavaný čet v tejto organizácii nahradí Matrix.",
    },
    "chat.agents.inactiveDays": {
      label: "Počet dní do označenia člena priestoru za neaktívneho",
      description: "Ak člen počas tejto lehoty nečíta ani nepíše správy, agent navrhne správcom kontrolu. Predvolene 90 dní. Agent sám nikoho neodstráni.",
    },
    "chat.agents.welcomeBatchSeconds": {
      label: "Interval zoskupovania uvítaní agentom (sekundy)",
      description: "Členovia, ktorí sa v tomto čase pripoja k rovnakému priestoru, dostanú spoločné uvítanie s jeho pravidlami. Predvolene 600 sekúnd (10 minút).",
    },
    "chat.historyDefault": {
      label: "Predvolené nastavenie histórie konverzácií",
      description: "Určuje, či je v nových priestoroch a konverzáciách história predvolene zapnutá alebo vypnutá.",
      options: { "on": "Zapnutá", "off": "Vypnutá" },
    },
    "chat.historyDefaultLocked": {
      label: "Uzamknúť nastavenie histórie konverzácií",
      description: "Po zapnutí členovia ani správcovia priestorov nemôžu zapínať či vypínať históriu jednotlivých konverzácií.",
    },
    "chat.historyToggleAllowedBy": {
      label: "Kto môže meniť nastavenie histórie konverzácií",
      description: "Ak nastavenie nie je uzamknuté, pri voľbe participants môžu históriu jednotlivých konverzácií zapínať a vypínať správcovia priestorov, účastníci súkromných alebo skupinových konverzácií okrem hostí a správcovia organizácie. Voľba managers to povoľuje správcom priestorov a organizácie, admins iba správcom organizácie.",
      options: { "participants": "Účastníci", "managers": "Správcovia priestorov a organizácie", "admins": "Správcovia organizácie" },
    },
    "chat.historyOffExpiryHours": {
      label: "Platnosť správ pri vypnutej histórii (hodiny)",
      description: "Počet hodín do automatického skončenia platnosti bežných správ odoslaných pri vypnutej histórii. Od 1 do 168, predvolene 24 ako v službe Google Chat.",
    },
    "chat.messageExpiryDays": {
      label: "Automatické vypršanie platnosti správ organizácie (dni)",
      description: "Počet dní do automatického vypršania platnosti správ organizácie v čete podľa pravidiel uchovávania. Hodnota 0 vypne automatické vypršanie. Platné právne povinnosti a pravidlá zachovania vždy chránia správy pred odstránením.",
    },
    "chat.emojiUploads": {
      label: "Povoliť členom nahrávať emodži",
      description: "Členovia môžu nahrávať vlastné emodži do četu organizácie. Správcovia to môžu robiť vždy.",
    },
    "chat.emojiReview": {
      label: "Kontrolovať emodži nahrané členmi",
      description: "Nové emodži nahrané členmi musí pred použitím v správach a reakciách schváliť správca.",
    },
    "chat.autoAcceptInvitations": {
      label: "Automaticky prijímať pozvánky do četu",
      description: "Po zapnutí sa pozvaní členovia organizácie automaticky pridajú do interných priestorov a súkromných konverzácií. Po vypnutí pozvánky čakajú v rade, kým ich členovia prijmú alebo odmietnu.",
    },
    "chat.externalMessaging": {
      label: "Pravidlá externých správ",
      description: "Súkromné a skupinové konverzácie s externými hosťami. Voľba off ich zakáže, trusted_domains povolí iba hostí z domén dôveryhodných partnerov a anyone všetkých prijatých hostí.",
      options: { "off": "Vypnuté", "trusted_domains": "Iba dôveryhodné domény", "anyone": "Všetci" },
    },
    "chat.externalSpaces": {
      label: "Pravidlá externých priestorov",
      description: "Voľba off zakáže vytváranie externých priestorov a pridávanie externých členov. Voľba trusted_domains povolí iba hostí z domén dôveryhodných partnerov a anyone všetkých prijatých hostí.",
      options: { "off": "Vypnuté", "trusted_domains": "Iba dôveryhodné domény", "anyone": "Všetci" },
    },
    "chat.fileSharing": {
      label: "Zdieľanie súborov v konverzáciách",
      description: "Riadi pripájanie a nahrávanie súborov z Disku a udeľovanie prístupu v čete. Voľba all to umožní všade, internal_only vylúči konverzácie s externými členmi a off zakáže všetko zdieľanie súborov.",
      options: { "off": "Vypnuté", "internal_only": "Iba interné konverzácie", "all": "Všetky konverzácie" },
    },
    "chat.externalFileSharing": {
      label: "Povoliť zdieľanie súborov v externých konverzáciách",
      description: "Po vypnutí nemožno v konverzáciách s externými členmi alebo s povoleným vstupom hostí pripájať či nahrávať súbory ani k nim udeľovať prístup.",
    },
    "chat.thirdPartyApps": {
      label: "Četové aplikácie tretích strán",
      description: "Aplikácie a konektory tretích strán v priestoroch a konverzáciách. Voľba allowed povolí aplikácie schválené podľa identity.appAccess, trusted_only iba tie, ktorým dôveruje správca, a off vypne všetky.",
      options: { "off": "Vypnuté", "trusted_only": "Iba dôveryhodné aplikácie", "allowed": "Povolené" },
    },
    "chat.thirdPartyApps.allowlist": {
      label: "Dôveryhodné četové aplikácie tretích strán",
      description: "Identifikátory konektorov a aplikácií tretích strán výslovne povolených v čete, keď má chat.thirdPartyApps hodnotu trusted_only.",
    },
    "chat.messageTakeBack": {
      label: "Spôsob stiahnutia správ",
      description: "Režim remove (predvolený) umožňuje autorovi kedykoľvek odstrániť správu. V režime recall ju môže stiahnuť len v časovom limite a zostane viditeľný oznam.",
      options: { "remove": "Odstrániť správu", "recall": "Stiahnuť v časovom limite" },
    },
    "chat.recallWindowMinutes": {
      label: "Čas na stiahnutie správy (minúty)",
      description: "Počet minút po odoslaní, počas ktorých môže autor v režime stiahnutia správu stiahnuť. Od 2 do 10080, predvolene 1440 (24 hodín).",
    },
    "chat.recallReedit": {
      label: "Povoliť opätovné úpravy po stiahnutí",
      description: "Krátko po stiahnutí textovej správy môže autor vrátiť jej pôvodný text do vstupného poľa a upraviť ho.",
    },
    "chat.recallReeditMinutes": {
      label: "Čas na úpravu po stiahnutí (minúty)",
      description: "Koľko minút po stiahnutí správy aplikácia ponúka opätovnú úpravu textu. Od 1 do 60, predvolene 5.",
    },
    "chat.messageEditEnabled": {
      label: "Povoliť úpravy vlastných správ",
      description: "Povoľuje upravovať vlastné bežné správy po odoslaní. Predvolene zapnuté.",
    },
    "chat.messageEditWindowMinutes": {
      label: "Čas na úpravu správy (minúty)",
      description: "Čas na úpravu vlastných bežných správ po odoslaní. 0 znamená bez limitu, najviac 10080 minút (7 dní).",
    },
    "chat.messageDeleteEnabled": {
      label: "Povoliť odstraňovanie vlastných správ",
      description: "Povoľuje odstraňovať vlastné bežné správy po odoslaní. Predvolene zapnuté. Na správcov priestorov a organizácie sa časový limit nevzťahuje.",
    },
    "chat.messageDeleteWindowMinutes": {
      label: "Čas na odstránenie správy (minúty)",
      description: "Čas na odstránenie vlastných bežných správ po odoslaní. 0 znamená bez limitu, najviac 10080 minút (7 dní). Limit neplatí pre správcov priestorov a organizácie.",
    },
    "chat.ephemeral.enabled": {
      label: "Dočasné konverzácie",
      description: "Povoľuje začať samostatné dočasné konverzácie dvoch ľudí v obyčajnom texte popri bežných súkromných správach. Predvolene vypnuté.",
    },
    "chat.ephemeral.minReadSeconds": {
      label: "Najkratší čas do odstránenia po prečítaní (sekundy)",
      description: "Najkratší povolený čas do automatického odstránenia po prečítaní v dočasných konverzáciách. Od 5 do 604800 sekúnd, predvolene 5.",
    },
    "chat.ephemeral.maxReadSeconds": {
      label: "Najdlhší čas do odstránenia po prečítaní (sekundy)",
      description: "Najdlhší povolený čas do automatického odstránenia po prečítaní v dočasných konverzáciách. Od 5 do 2592000 sekúnd, predvolene 604800 (7 dní).",
    },
    "chat.ephemeral.defaultReadSeconds": {
      label: "Predvolený čas do odstránenia po prečítaní (sekundy)",
      description: "Navrhovaný čas do automatického odstránenia po prečítaní v nových dočasných konverzáciách. Od 5 do 2592000 sekúnd, predvolene 30.",
    },
    "chat.ephemeral.minUnreadSeconds": {
      label: "Najkratšie uchovávanie neprečítaných správ (sekundy)",
      description: "Najkratší povolený čas uchovávania neprečítaných správ v dočasných konverzáciách. Od 60 do 2592000 sekúnd, predvolene 300 (5 minút).",
    },
    "chat.ephemeral.maxUnreadSeconds": {
      label: "Najdlhšie uchovávanie neprečítaných správ (sekundy)",
      description: "Najdlhší povolený čas uchovávania neprečítaných správ v dočasných konverzáciách. Od 60 do 2592000 sekúnd, predvolene 604800 (7 dní).",
    },
    "chat.ephemeral.defaultUnreadSeconds": {
      label: "Predvolený čas uchovávania neprečítaných správ (sekundy)",
      description: "Navrhovaný čas uchovávania neprečítaných správ v nových dočasných konverzáciách. Od 60 do 2592000 sekúnd, predvolene 86400 (24 hodín).",
    },
    "chat.linkCards.workspace": {
      label: "Karty odkazov pracovného priestoru",
      description: "Po overení povolení zobrazí v čete rozpoznané odkazy na súbory a zdroje pracovného priestoru ako karty.",
    },
    "chat.readReceipts": {
      label: "Potvrdenia o prečítaní",
      description: "Nechajte každého rozhodnúť, či chce posielať potvrdenia o prečítaní, alebo ich povinne zapnite či vypnite pre celú organizáciu.",
      options: { "personal": "Podľa voľby používateľa", "on": "Vždy zapnuté", "off": "Vždy vypnuté" },
    },
    "chat.linkPreviews.outside": {
      label: "Ukážky externých odkazov",
      description: "Server pre odosielateľa načíta kartu ukážky externých odkazov https a uloží obrázky v objektovom úložisku pracovného priestoru. Čitatelia sa nikdy nepripájajú priamo k externým webom.",
    },
    "chat.linkPreviews.withGuests": {
      label: "Ukážky externých odkazov v konverzáciách s hosťami",
      description: "Po vypnutí sa v konverzáciách s hosťami alebo externými členmi nevytvárajú ukážky externých odkazov.",
    },
    "chat.linkPreviews.blockedDomains": {
      label: "Domény blokované pre ukážky odkazov",
      description: "Domény a ich subdomény, z ktorých server četu nikdy nenačíta ukážky externých odkazov.",
    },
    "chat.linkPreviews.allowedDomains": {
      label: "Domény povolené pre ukážky odkazov",
      description: "Voliteľný zoznam domén povolených pre ukážky externých odkazov. Ak je prázdny, povolia sa všetky neblokované verejné domény https.",
    },
    "chat.screenshots.enabled": {
      label: "Snímky obrazovky v poli správy",
      description: "Umožní v poli správy zachytiť kartu, okno alebo obrazovku, obrázok orezať, označiť a pridať k správe. Rovnako ako vložené obrázky sa uloží na Disk odosielateľa. Predvolene zapnuté. Toto tlačidlo známe z iných četov v Google Chat chýba.",
    },
    "chat.screenRecording.enabled": {
      label: "Nahrávanie obrazovky v poli správy",
      description: "Umožní nahrať kartu, okno alebo obrazovku aj s vlastným hlasom a pridať video k správe. Počas hovoru je funkcia nedostupná. Nahrávanie stretnutia upozorní všetkých účastníkov. Predvolene zapnuté.",
    },
    "chat.screenRecording.maxSeconds": {
      label: "Maximálna dĺžka nahrávky obrazovky (sekundy)",
      description: "Najdlhší záznam v poli správy od 10 do 1800 sekúnd. Predvolených 180 sekúnd zodpovedá 3 minútam v Google Chat a horná hranica 30 minútam nahrávania obrazovky v Google Vids.",
    },
    "chat.videoMessages.enabled": {
      label: "Videosprávy",
      description: "Pridá videosprávy do ponuky nahrávania. Členovia môžu nahrávať kamerou a mikrofónom, video si pozrieť, nahrať znova alebo odoslať. Video sa ako iné nahrané súbory uloží na Disk odosielateľa. Predvolene zapnuté ako v Google Chat.",
    },
    "chat.videoMessage.maxSeconds": {
      label: "Maximálna dĺžka videosprávy (sekundy)",
      description: "Maximálna dĺžka od 10 do 180 sekúnd. Predvolená hodnota aj horná hranica sú 3 minúty ako v Google Chat.",
    },
    "chat.linkPreviews.cacheMinutes": {
      label: "Čas uloženia ukážok externých odkazov vo vyrovnávacej pamäti (minúty)",
      description: "Počet minút, počas ktorých každá organizácia uchováva načítané ukážky externých odkazov vo vyrovnávacej pamäti. Hodnota 0 ju vypne, predvolene 60 minút.",
    },
    "chat.linkPreviews.personal": {
      label: "Ukážky externých odkazov, ktoré odosielam",
      description: "Po vypnutí tohto osobného nastavenia zostanú vami odoslané externé odkazy https obyčajnými odkazmi bez karty ukážky.",
    },
    "chat.notificationPauseMinutes": {
      label: "Dĺžky režimu Nerušiť v čete",
      description: "Prednastavené časové úseky v minútach na pozastavenie všetkých upozornení četu.",
    },
    "chat.quickReactions": {
      label: "Rýchle reakcie",
      description: "Po ukázaní na správu sa na paneli zobrazia 3 naposledy použité emodži. Voľné miesta doplnia predvolené emodži.",
    },
    "chat.matrix.jwtKey": {
      label: "Kľúč servera správ",
      description: "Kľúč z [global.jwt], ktorým server správ overuje prihlásenia do pracovného priestoru. Používatelia sa na tento server neprihlasujú priamo.",
    },
    "chat.matrix.jwtIssuer": {
      label: "Vydavateľ prihlasovacích údajov",
      description: "Vydavateľ, ktorého server správ očakáva v prihlasovacích údajoch pracovného priestoru. Zodpovedá poľu issuer v [global.jwt].",
    },
    "chat.matrix.jwtAudience": {
      label: "Príjemca prihlasovacích údajov",
      description: "Príjemca, ktorého server správ očakáva v prihlasovacích údajoch pracovného priestoru. Zodpovedá poľu audience v [global.jwt].",
    },
    "chat.guests.allowed": {
      label: "Prístup hostí k četu",
      description: "Predvolene zapnuté. Po vypnutí všetci hostia okamžite stratia prístup k četu. Členom zostanú ich konverzácie. Takéto je aj predvolené nastavenie externého četu v Google Workspace.",
    },
    "chat.guests.whoMayAdd": {
      label: "Kto môže pridávať hostí",
      description: "V priestoroch pre hostí môžete pridávanie hostí zakázať alebo ho povoliť iba správcom či všetkým členom. Predvolene môžu hostí pridávať všetci členovia.",
      options: { "none": "Nikto", "managers": "Iba správcovia", "members": "Všetci členovia" },
    },
    "chat.guests.domains": {
      label: "Domény hostí",
      description: "E-mailové domény hostí, ktorých možno pridať, napríklad partner.example. Prázdne pole povolí všetky domény hostí schválené organizáciou.",
    },
    "chat.guests.directMessages": {
      label: "Súkromné správy iniciované hosťami",
      description: "Umožní hosťom začať súkromnú konverzáciu s členom organizácie.",
    },
    "chat.guests.createSpaces": {
      label: "Vytváranie priestorov hosťami",
      description: "Umožní hosťom vytvárať vlastné priestory. Predvolene vypnuté.",
    },
    "chat.guests.fileRole": {
      label: "Najvyššie práva hostí k zdieľaným súborom",
      description: "Najvyššia úroveň prístupu hostí k súboru zdieľanému v konverzácii, ktorej sa zúčastňujú.",
      options: { "viewer": "Čitateľ", "commenter": "Komentátor", "editor": "Editor" },
    },
    "chat.history.mode": {
      label: "História pre nových členov",
      description: "História viditeľná pre nových členov skupinovej konverzácie alebo priestoru. Predvolene vidia všetky správy. Ak nastavenie nie je zamknuté, osoba pridávajúca člena môže výber zmeniť.",
      options: { "none": "Nezobrazovať", "last": "Posledné správy", "all": "Všetky správy" },
    },
    "chat.history.count": {
      label: "Počet starších správ pre nových členov",
      description: "Predvolený počet správ viditeľných pre nových členov pri výbere možnosti „Posledné správy“.",
    },
    "chat.history.maxCount": {
      label: "Maximálny počet starších správ pre nových členov",
      description: "Najvyšší počet správ, ktoré možno zobraziť novým členom pri výbere možnosti „Posledné správy“.",
    },
    "chat.history.locked": {
      label: "Uzamknúť históriu pre nových členov",
      description: "Po zapnutí sa pri pridávaní členov musí použiť tu nastavený rozsah a nemožno vybrať iný.",
    },
    "chat.history.guestMode": {
      label: "História pre hostí",
      description: "História viditeľná pre hostí po pripojení k priestoru. Predvolene sa staršie správy nezobrazujú.",
      options: { "none": "Nezobrazovať", "last": "Posledné správy", "all": "Všetky správy" },
    },
    "chat.history.guestCount": {
      label: "Počet starších správ pre hostí",
      description: "Predvolený počet správ viditeľných pre hostí pri výbere možnosti „Posledné správy“.",
    },
    "chat.history.guestMaxCount": {
      label: "Maximálny počet starších správ pre hostí",
      description: "Najvyšší počet starších správ, ktoré možno hosťovi zobraziť pri pridaní.",
    },
    "chat.history.guestLocked": {
      label: "Uzamknúť históriu pre hostí",
      description: "Po zapnutí sa pri pridávaní hostí musí použiť tu nastavený rozsah a nemožno vybrať iný.",
    },
    "chat.retention.directDays": {
      label: "Počet dní uchovávania súkromných a skupinových správ",
      description: "Po uplynutí lehoty sa správy odstránia všetkým. Hodnota 0 ich uchová natrvalo. Takto predvolene funguje aj Google Workspace.",
    },
    "chat.retention.spaceDays": {
      label: "Počet dní uchovávania správ v priestoroch",
      description: "Po uplynutí lehoty sa správy v priestoroch odstránia všetkým. Hodnota 0 ich uchová natrvalo. Takto predvolene funguje aj Google Workspace.",
    },
    "chat.messages.perMinute": {
      label: "Správy za minútu",
      description: "Počet správ, ktoré môže jedna osoba odoslať za minútu. Predvolená hodnota je 60. Zodpovedá to limitu zápisov za minútu v jednom priestore v Google Chat API.",
    },
    "chat.forward.outsideScope": {
      label: "Konverzácie s povoleným externým preposielaním",
      description: "Povoľte externé preposielanie zo všetkých konverzácií, len zo skupín a priestorov výslovne prepojených s vybranými oddeleniami alebo ho úplne zakážte.",
      options: { "none": "Zakázať preposielanie", "groups": "Konverzácie vybraných oddelení", "all": "Všetky konverzácie" },
    },
    "chat.forward.allowedDepartments": {
      label: "Oddelenia s povoleným externým preposielaním",
      description: "Zadajte ID skupín organizácie. V režime vybraných oddelení je externé preposielanie povolené iba z konverzácií výslovne prepojených s týmito skupinami. Prázdny zoznam ho úplne zakáže.",
    },
    "chat.forward.roomsWithGuests": {
      label: "Povoliť externé preposielanie z konverzácií s hosťami",
      description: "Po vypnutí ani členovia nemôžu preposielať správy z konverzácií s hosťami mimo organizácie. Hostia to nikdy nemôžu robiť.",
    },
    "chat.forward.allowedDestinations": {
      label: "Povolené externé ciele podľa konverzácie",
      description: "Každá položka je pole JSON s dvoma reťazcami, ID zdroja a ID cieľa. Prázdny zoznam zakáže všetko. Znak * označuje všetky nastavené ciele povolené ich pravidlami pre príjemcov.",
    },
    "chat.forward.copyTargets": {
      label: "Externé ciele oprávnené prijímať kópie súborov",
      description: "Zadajte ID povolených cieľov pracovného priestoru alebo * pre všetky nastavené ciele. Pri prázdnom zozname sa preposielajú iba chránené odkazy na Disk.",
    },
    "chat.forward.maxCopyBytes": {
      label: "Maximálna veľkosť preposlanej kópie súboru v bajtoch",
      description: "Kladná hodnota povolí preposielanie kópií súborov do limitu vybraným cieľom. Pri hodnote 0 sa preposielajú len odkazy.",
    },
    "chat.voiceMessages": {
      label: "Hlasové správy",
      description: "Povolí odosielanie hlasových správ. Nahrávka sa uloží so správou. Ak je pre chat.voiceMessage vybraný rečový model, prepis sa stane textom správy. Hlasový vstup sa nastavuje osobitne v chat.voice. Predvolene zapnuté.",
    },
    "chat.agents.managedMode": {
      label: "Spravovaný režim agentov priestorov",
      description: "Umožní správcom zapnúť spravovaný režim, v ktorom agent odpovedá a plní úlohy aj bez zmienky. Po vypnutí ho člen musí najprv spomenúť.",
    },
    "chat.agents.waitSeconds": {
      label: "Čakanie pred samostatnou odpoveďou agenta (sekundy)",
      description: "V spravovanom režime agent najprv čaká na odpoveď členov a až potom odpovie sám.",
    },
    "chat.agents.perHour": {
      label: "Hodinový limit správ agenta bez vyzvania",
      description: "Počet správ za hodinu, ktoré agent môže odoslať v tom istom priestore bez zmienky. Po dosiahnutí limitu sa takéto správy pozastavia a správcovia aj osoba, ktorá agenta vymenovala, dostanú upozornenie.",
    },
    "chat.agents.perDay": {
      label: "Denný limit správ agenta bez vyzvania",
      description: "Počet správ za deň, ktoré agent môže odoslať v tom istom priestore bez zmienky.",
    },
    "chat.agents.perThread": {
      label: "Limit odpovedí agenta bez vyzvania vo vlákne",
      description: "Koľkokrát môže agent sám odpovedať v jednom vlákne, kým doň opäť napíše človek.",
    },
    "chat.agents.digestTime": {
      label: "Čas vytvorenia súhrnu priestoru",
      description: "Zadajte čas vytvorenia denného alebo týždenného súhrnu vo formáte HH:MM v časovom pásme organizácie.",
    },
    "chat.agents.digestWeekday": {
      label: "Deň týždenného súhrnu priestoru",
      description: "1 znamená pondelok a 7 nedeľu. Predvolene sa použije prvý pracovný deň týždňa.",
    },
    "chat.agents.quietDays": {
      label: "Počet dní bez odpovede do uzavretia vlákna",
      description: "Po tomto počte dní bez odpovede sa dlhé vlákno považuje za uzavreté a agent v spravovanom režime zverejní záver.",
    },
    "chat.agents.quietReplies": {
      label: "Počet odpovedí potrebných na automatické uzavretie vlákna",
      description: "Po dlhšom čase bez odpovede sa automaticky uzavrú len vlákna s aspoň týmto počtom odpovedí.",
    },
    "chat.agents.todoWeeklyTime": {
      label: "Čas zverejnenia týždenného zoznamu úloh priestoru",
      description: "Zadajte vo formáte HH:MM v časovom pásme organizácie čas, keď agent zverejní týždenný zoznam nedokončených úloh.",
    },
    "chat.agents.todoWeeklyWeekday": {
      label: "Deň zverejnenia týždenného zoznamu úloh priestoru",
      description: "1 znamená pondelok a 7 nedeľu. Predvolene sa použije prvý pracovný deň týždňa.",
    },
    "chat.agents.todoDueDayTime": {
      label: "Čas pripomenutia v deň termínu úlohy",
      description: "Pre úlohy priestoru s dátumom bez času zadajte čas pripomenutia v daný deň vo formáte HH:MM v časovom pásme organizácie.",
    },
    "chat.notifications.text": {
      label: "Zobraziť text správy v upozorneniach",
      description: "Po vypnutí sa zobrazí iba odosielateľ a konverzácia. Push upozornenia v telefóne nikdy neobsahujú text správy.",
    },
  },
  "id-ID": {
    "chat.agents.allowed": {
      label: "Agen ruang",
      description: "Mengizinkan pengelola ruang menunjuk agen khusus, agen pribadi, atau agen organisasi yang berwenang. Jika dinonaktifkan, agen yang ada dijeda tanpa menghapus setelannya.",
    },
    "chat.provider": {
      label: "Backend penyimpanan Chat",
      description: "Pilih tempat menyimpan pesan dan rekaman suara Chat. Mode auto (default) memakai Matrix jika chat.matrix.url dikonfigurasi. Jika tidak, mode ini memakai database bawaan ruang kerja (SQLite/PostgreSQL). Mode builtin selalu memakai database bawaan. Mode matrix memerlukan server induk Matrix (Tuwunel). Mode none menonaktifkan Chat untuk organisasi ini.",
      options: { "auto": "Pilih otomatis", "builtin": "Database bawaan", "matrix": "Matrix", "none": "Nonaktifkan Chat" },
    },
    "chat.matrix.url": {
      label: "Server induk Matrix (opsional)",
      description: "Alamat server induk Matrix (Tuwunel) organisasi yang hanya dapat diakses dari server ruang kerja. Kosongkan untuk memakai Chat bawaan. Jika chat.matrix.jwtKey juga diatur, Matrix menggantikan Chat bawaan untuk organisasi ini.",
    },
    "chat.agents.inactiveDays": {
      label: "Hari sebelum anggota ruang dianggap tidak aktif",
      description: "Jika anggota tidak membaca atau memposting selama periode ini, agen menyarankan pengelola meninjaunya. Nilai defaultnya 90 hari. Agen tidak menghapus anggota sendiri.",
    },
    "chat.agents.welcomeBatchSeconds": {
      label: "Jeda pengelompokan sambutan agen (detik)",
      description: "Anggota yang bergabung ke ruang yang sama dalam interval ini disambut bersama lewat satu pesan berisi aturan ruang. Nilai defaultnya 600 detik (10 menit).",
    },
    "chat.historyDefault": {
      label: "Setelan default histori percakapan",
      description: "Menentukan apakah histori diaktifkan atau dinonaktifkan secara default di ruang dan percakapan baru.",
      options: { "on": "Aktif", "off": "Nonaktif" },
    },
    "chat.historyDefaultLocked": {
      label: "Kunci setelan histori percakapan",
      description: "Jika diaktifkan, anggota dan pengelola ruang tidak dapat mengaktifkan atau menonaktifkan histori untuk tiap percakapan.",
    },
    "chat.historyToggleAllowedBy": {
      label: "Siapa yang dapat mengubah setelan histori percakapan",
      description: "Jika setelan tidak terkunci, participants mengizinkan pengelola ruang, peserta selain tamu dalam percakapan langsung atau grup, dan administrator organisasi mengaktifkan atau menonaktifkan histori per percakapan. Dengan managers, hanya pengelola ruang dan administrator organisasi yang dapat melakukannya. Dengan admins, hanya administrator organisasi.",
      options: { "participants": "Peserta", "managers": "Pengelola", "admins": "Administrator" },
    },
    "chat.historyOffExpiryHours": {
      label: "Masa berlaku pesan saat histori nonaktif (jam)",
      description: "Jumlah jam sebelum pesan biasa yang dikirim saat histori nonaktif otomatis kedaluwarsa. Rentang 1 hingga 168, default 24 seperti di Google Chat.",
    },
    "chat.messageExpiryDays": {
      label: "Masa berlaku otomatis pesan organisasi (hari)",
      description: "Jumlah hari sebelum pesan Chat organisasi otomatis kedaluwarsa sesuai kebijakan retensi. Nilai 0 menonaktifkan kedaluwarsa otomatis. Penahanan hukum dan aturan penyimpanan yang berlaku selalu melindungi pesan dari penghapusan.",
    },
    "chat.emojiUploads": {
      label: "Izinkan anggota mengupload emoji",
      description: "Anggota dapat mengupload emoji Chat kustom untuk organisasi. Administrator selalu dapat melakukannya.",
    },
    "chat.emojiReview": {
      label: "Tinjau emoji yang diupload anggota",
      description: "Emoji baru yang diupload anggota memerlukan persetujuan administrator sebelum dapat digunakan dalam pesan dan reaksi.",
    },
    "chat.autoAcceptInvitations": {
      label: "Terima undangan chat secara otomatis",
      description: "Jika diaktifkan, anggota organisasi yang diundang otomatis bergabung ke ruang internal atau percakapan langsung. Jika dinonaktifkan, undangan tetap dalam antrean hingga diterima atau ditolak.",
    },
    "chat.externalMessaging": {
      label: "Kebijakan pesan eksternal",
      description: "Mengatur percakapan langsung dan grup dengan tamu eksternal. off memblokir semuanya, trusted_domains hanya mengizinkan tamu dari domain mitra tepercaya, dan anyone mengizinkan semua tamu yang telah diterima.",
      options: { "off": "Nonaktif", "trusted_domains": "Hanya domain tepercaya", "anyone": "Siapa saja" },
    },
    "chat.externalSpaces": {
      label: "Kebijakan ruang eksternal",
      description: "Opsi off memblokir pembuatan ruang eksternal dan penambahan anggota eksternal. trusted_domains hanya mengizinkan tamu dari domain mitra tepercaya, dan anyone mengizinkan semua tamu yang telah diterima.",
      options: { "off": "Nonaktif", "trusted_domains": "Hanya domain tepercaya", "anyone": "Siapa saja" },
    },
    "chat.fileSharing": {
      label: "Berbagi file dalam percakapan",
      description: "Mengatur lampiran, upload, dan pemberian akses file Drive di Chat. all mengizinkannya di semua percakapan, internal_only mengecualikan percakapan dengan anggota eksternal, dan off menonaktifkan semua berbagi file.",
      options: { "off": "Nonaktif", "internal_only": "Hanya percakapan internal", "all": "Semua percakapan" },
    },
    "chat.externalFileSharing": {
      label: "Izinkan berbagi file dalam percakapan eksternal",
      description: "Jika dinonaktifkan, file tidak dapat dilampirkan, diupload, atau diberi izin akses dalam percakapan dengan anggota eksternal atau yang mengizinkan tamu.",
    },
    "chat.thirdPartyApps": {
      label: "Aplikasi Chat pihak ketiga",
      description: "Aplikasi dan konektor pihak ketiga di ruang dan percakapan. allowed mengizinkan aplikasi yang disetujui sesuai identity.appAccess, trusted_only hanya yang dipercaya administrator, dan off menonaktifkan semuanya.",
      options: { "off": "Nonaktif", "trusted_only": "Hanya aplikasi tepercaya", "allowed": "Diizinkan" },
    },
    "chat.thirdPartyApps.allowlist": {
      label: "Aplikasi Chat pihak ketiga tepercaya",
      description: "Daftar ID konektor dan aplikasi pihak ketiga yang secara eksplisit diizinkan di Chat saat chat.thirdPartyApps disetel ke trusted_only.",
    },
    "chat.messageTakeBack": {
      label: "Cara menarik pesan",
      description: "Dengan remove (default), pengirim dapat menghapus pesan kapan saja. Dengan recall, pesan hanya dapat ditarik dalam batas waktu dan pemberitahuan penarikan tetap terlihat.",
      options: { "remove": "Hapus pesan", "recall": "Tarik dalam batas waktu" },
    },
    "chat.recallWindowMinutes": {
      label: "Batas waktu penarikan pesan (menit)",
      description: "Waktu untuk menarik pesan setelah dikirim dalam mode penarikan. Antara 2 dan 10080 menit, default 1440 menit (24 jam).",
    },
    "chat.recallReedit": {
      label: "Izinkan pengeditan ulang setelah penarikan",
      description: "Mengizinkan pengirim memulihkan teks asli ke kotak pesan untuk diedit selama waktu singkat setelah menarik pesan.",
    },
    "chat.recallReeditMinutes": {
      label: "Batas waktu edit ulang setelah penarikan (menit)",
      description: "Waktu yang diberikan aplikasi untuk mengedit ulang teks setelah pesan ditarik. Antara 1 dan 60 menit, default 5 menit.",
    },
    "chat.messageEditEnabled": {
      label: "Izinkan pengirim mengedit pesan",
      description: "Mengizinkan pengirim mengedit pesan biasa miliknya setelah dikirim. Aktif secara default.",
    },
    "chat.messageEditWindowMinutes": {
      label: "Batas waktu edit pesan (menit)",
      description: "Waktu untuk mengedit pesan biasa sendiri setelah dikirim. Nilai 0 berarti tanpa batas, maksimum 10080 menit (7 hari).",
    },
    "chat.messageDeleteEnabled": {
      label: "Izinkan pengirim menghapus pesan",
      description: "Mengizinkan pengirim menghapus pesan biasa miliknya setelah dikirim. Aktif secara default. Pengelola ruang dan administrator organisasi tidak dibatasi waktu.",
    },
    "chat.messageDeleteWindowMinutes": {
      label: "Batas waktu hapus pesan (menit)",
      description: "Waktu untuk menghapus pesan biasa sendiri setelah dikirim. Nilai 0 berarti tanpa batas, maksimum 10080 menit (7 hari). Pengelola ruang dan administrator organisasi tidak dibatasi waktu.",
    },
    "chat.ephemeral.enabled": {
      label: "Percakapan sementara",
      description: "Mengizinkan percakapan sementara antara dua orang dalam teks biasa, terpisah dari pesan langsung biasa. Nonaktif secara default.",
    },
    "chat.ephemeral.minReadSeconds": {
      label: "Waktu minimum sebelum dihapus setelah dibaca (detik)",
      description: "Waktu minimum yang diizinkan sebelum pesan otomatis dihapus setelah dibaca dalam percakapan sementara. Antara 5 dan 604800 detik, default 5 detik.",
    },
    "chat.ephemeral.maxReadSeconds": {
      label: "Waktu maksimum sebelum dihapus setelah dibaca (detik)",
      description: "Waktu maksimum yang diizinkan sebelum pesan otomatis dihapus setelah dibaca dalam percakapan sementara. Antara 5 dan 2592000 detik, default 604800 detik (7 hari).",
    },
    "chat.ephemeral.defaultReadSeconds": {
      label: "Waktu default sebelum dihapus setelah dibaca (detik)",
      description: "Waktu yang disarankan sebelum pesan otomatis dihapus setelah dibaca dalam percakapan sementara baru. Antara 5 dan 2592000 detik, default 30 detik.",
    },
    "chat.ephemeral.minUnreadSeconds": {
      label: "Masa simpan minimum pesan belum dibaca (detik)",
      description: "Masa simpan minimum yang diizinkan untuk pesan belum dibaca dalam percakapan sementara. Antara 60 dan 2592000 detik, default 300 detik (5 menit).",
    },
    "chat.ephemeral.maxUnreadSeconds": {
      label: "Masa simpan maksimum pesan belum dibaca (detik)",
      description: "Masa simpan maksimum yang diizinkan untuk pesan belum dibaca dalam percakapan sementara. Antara 60 dan 2592000 detik, default 604800 detik (7 hari).",
    },
    "chat.ephemeral.defaultUnreadSeconds": {
      label: "Masa simpan default pesan belum dibaca (detik)",
      description: "Masa simpan yang disarankan untuk pesan belum dibaca dalam percakapan sementara baru. Antara 60 dan 2592000 detik, default 86400 detik (24 jam).",
    },
    "chat.linkCards.workspace": {
      label: "Kartu link ruang kerja",
      description: "Menampilkan link ke file dan resource ruang kerja yang dikenali di Chat sebagai kartu setelah memeriksa izin.",
    },
    "chat.readReceipts": {
      label: "Tanda dibaca",
      description: "Izinkan setiap orang memilih apakah akan mengirim tanda dibaca atau wajibkan agar fitur ini selalu aktif atau nonaktif di seluruh organisasi.",
      options: { "personal": "Pilihan individu", "on": "Selalu aktif", "off": "Selalu nonaktif" },
    },
    "chat.linkPreviews.outside": {
      label: "Pratinjau link eksternal",
      description: "Server mengambil kartu pratinjau link https eksternal untuk pengirim dan menyimpan gambar di penyimpanan objek ruang kerja agar pembaca tidak pernah terhubung langsung ke situs eksternal.",
    },
    "chat.linkPreviews.withGuests": {
      label: "Pratinjau link eksternal dalam percakapan dengan tamu",
      description: "Jika dinonaktifkan, pratinjau link eksternal tidak dibuat dalam percakapan dengan tamu atau anggota eksternal.",
    },
    "chat.linkPreviews.blockedDomains": {
      label: "Domain yang diblokir untuk pratinjau link",
      description: "Domain dan subdomainnya yang tidak pernah diakses server Chat untuk mengambil pratinjau link eksternal.",
    },
    "chat.linkPreviews.allowedDomains": {
      label: "Domain yang diizinkan untuk pratinjau link",
      description: "Daftar opsional domain yang diizinkan untuk pratinjau link eksternal. Kosongkan untuk mengizinkan semua domain https publik yang tidak diblokir.",
    },
    "chat.screenshots.enabled": {
      label: "Screenshot dari kotak pesan",
      description: "Memungkinkan pengguna mengambil screenshot tab, jendela, atau layar di kotak pesan, memangkas dan menandainya, lalu menambahkannya ke pesan. Gambar disimpan di Drive pengirim seperti gambar yang ditempel. Aktif secara default. Tombol ini mengikuti aplikasi chat lain dan tidak ada di Google Chat.",
    },
    "chat.screenRecording.enabled": {
      label: "Perekaman layar dari kotak pesan",
      description: "Memungkinkan perekaman tab, jendela, atau layar dengan opsi merekam suara sendiri, lalu menambahkan video ke pesan. Tidak tersedia selama panggilan. Perekaman rapat memberi tahu semua peserta. Aktif secara default.",
    },
    "chat.screenRecording.maxSeconds": {
      label: "Durasi maksimum perekaman layar (detik)",
      description: "Durasi maksimum rekaman dari kotak pesan, 10 hingga 1800 detik. Default 180 detik setara dengan 3 menit di Google Chat dan batas atas 30 menit sama dengan perekam layar Google Vids.",
    },
    "chat.videoMessages.enabled": {
      label: "Pesan video",
      description: "Menambahkan pesan video ke menu perekaman. Anggota dapat merekam dengan kamera dan mikrofon, menonton ulang, merekam lagi, atau mengirimnya. Video disimpan di Drive pengirim seperti unggahan lain. Aktif secara default seperti Google Chat.",
    },
    "chat.videoMessage.maxSeconds": {
      label: "Durasi maksimum pesan video (detik)",
      description: "Durasi maksimum 10 hingga 180 detik. Nilai default dan batas atasnya 3 menit seperti di Google Chat.",
    },
    "chat.linkPreviews.cacheMinutes": {
      label: "Masa cache pratinjau link eksternal (menit)",
      description: "Jumlah menit setiap organisasi menyimpan pratinjau link eksternal yang diambil dalam cache. Nilai 0 menonaktifkan cache, default 60 menit.",
    },
    "chat.linkPreviews.personal": {
      label: "Pratinjau link eksternal yang saya kirim",
      description: "Jika preferensi pribadi ini dinonaktifkan, link https eksternal yang Anda kirim tetap berupa link biasa tanpa kartu pratinjau.",
    },
    "chat.notificationPauseMinutes": {
      label: "Durasi Jangan ganggu di Chat",
      description: "Pilihan durasi dalam menit untuk menjeda semua notifikasi Chat.",
    },
    "chat.quickReactions": {
      label: "Reaksi cepat",
      description: "Saat kursor diarahkan ke pesan, bilah alat menampilkan 3 emoji yang terakhir digunakan dan mengisi tempat yang tersisa dengan emoji default.",
    },
    "chat.matrix.jwtKey": {
      label: "Kunci server pesan",
      description: "Kunci [global.jwt] yang dipakai server pesan untuk memverifikasi login ruang kerja. Pengguna tidak perlu login langsung ke server pesan.",
    },
    "chat.matrix.jwtIssuer": {
      label: "Penerbit kredensial login",
      description: "Penerbit yang diharapkan server pesan dalam kredensial login ruang kerja. Sesuai dengan issuer di [global.jwt].",
    },
    "chat.matrix.jwtAudience": {
      label: "Penerima kredensial login",
      description: "Penerima yang diharapkan server pesan dalam kredensial login ruang kerja. Sesuai dengan audience di [global.jwt].",
    },
    "chat.guests.allowed": {
      label: "Akses tamu ke Chat",
      description: "Aktif secara default. Jika dinonaktifkan, semua tamu langsung kehilangan akses ke Chat. Percakapan anggota tetap tersimpan. Ini juga setelan default chat eksternal di Google Workspace.",
    },
    "chat.guests.whoMayAdd": {
      label: "Siapa yang dapat menambahkan tamu",
      description: "Di ruang yang mengizinkan tamu, penambahan tamu dapat dilarang atau diizinkan hanya untuk pengelola atau semua anggota. Secara default semua anggota boleh menambahkan tamu.",
      options: { "none": "Tidak seorang pun", "managers": "Hanya pengelola", "members": "Semua anggota" },
    },
    "chat.guests.domains": {
      label: "Domain tamu",
      description: "Domain email tamu yang boleh ditambahkan, misalnya partner.example. Kosongkan untuk mengizinkan semua domain tamu yang diterima organisasi.",
    },
    "chat.guests.directMessages": {
      label: "Pesan langsung yang dimulai tamu",
      description: "Mengizinkan tamu memulai percakapan langsung dengan anggota organisasi.",
    },
    "chat.guests.createSpaces": {
      label: "Pembuatan ruang oleh tamu",
      description: "Mengizinkan tamu membuat ruang sendiri. Nonaktif secara default.",
    },
    "chat.guests.fileRole": {
      label: "Izin maksimum tamu pada file bersama",
      description: "Tingkat akses tertinggi yang diterima tamu saat file dibagikan ke percakapan yang mereka ikuti.",
      options: { "viewer": "Pelihat", "commenter": "Pengomentar", "editor": "Editor" },
    },
    "chat.history.mode": {
      label: "Histori untuk anggota baru",
      description: "Histori yang dapat dilihat anggota baru percakapan grup atau ruang. Secara default semua pesan terlihat. Jika setelan tidak dikunci, orang yang menambahkan anggota dapat mengubah cakupannya.",
      options: { "none": "Jangan tampilkan", "last": "Pesan terbaru", "all": "Semua pesan" },
    },
    "chat.history.count": {
      label: "Jumlah pesan terdahulu untuk anggota baru",
      description: "Jumlah default pesan yang dilihat anggota baru jika “Pesan terbaru” dipilih.",
    },
    "chat.history.maxCount": {
      label: "Batas pesan terdahulu untuk anggota baru",
      description: "Jumlah maksimum pesan yang dapat ditampilkan kepada anggota baru jika “Pesan terbaru” dipilih.",
    },
    "chat.history.locked": {
      label: "Kunci histori anggota baru",
      description: "Jika diaktifkan, orang yang menambahkan anggota wajib memakai cakupan ini dan tidak dapat memilih yang lain.",
    },
    "chat.history.guestMode": {
      label: "Histori untuk tamu",
      description: "Histori yang dapat dilihat tamu setelah bergabung ke ruang. Secara default pesan terdahulu tidak ditampilkan.",
      options: { "none": "Jangan tampilkan", "last": "Pesan terbaru", "all": "Semua pesan" },
    },
    "chat.history.guestCount": {
      label: "Jumlah pesan terdahulu untuk tamu",
      description: "Jumlah default pesan yang dilihat tamu jika “Pesan terbaru” dipilih.",
    },
    "chat.history.guestMaxCount": {
      label: "Batas pesan terdahulu untuk tamu",
      description: "Jumlah maksimum pesan terdahulu yang dapat ditampilkan saat menambahkan tamu.",
    },
    "chat.history.guestLocked": {
      label: "Kunci histori tamu",
      description: "Jika diaktifkan, orang yang menambahkan tamu wajib memakai cakupan ini dan tidak dapat memilih yang lain.",
    },
    "chat.retention.directDays": {
      label: "Masa simpan pesan langsung dan grup dalam hari",
      description: "Setelah masa simpan berakhir, pesan dihapus untuk semua orang. Atur ke 0 untuk menyimpannya selamanya. Ini juga perilaku default Google Workspace.",
    },
    "chat.retention.spaceDays": {
      label: "Masa simpan pesan ruang dalam hari",
      description: "Setelah masa simpan berakhir, pesan ruang dihapus untuk semua orang. Atur ke 0 untuk menyimpannya selamanya. Ini juga perilaku default Google Workspace.",
    },
    "chat.messages.perMinute": {
      label: "Pesan per menit",
      description: "Jumlah pesan yang boleh dikirim setiap orang per menit. Nilai defaultnya 60. Nilai ini sama dengan batas penulisan per menit dalam satu ruang di Google Chat API.",
    },
    "chat.forward.outsideScope": {
      label: "Percakapan yang mengizinkan penerusan eksternal",
      description: "Izinkan penerusan eksternal dari semua percakapan, hanya dari grup dan ruang yang secara eksplisit ditautkan ke departemen terpilih, atau larang semuanya.",
      options: { "none": "Larang penerusan", "groups": "Percakapan departemen terpilih", "all": "Semua percakapan" },
    },
    "chat.forward.allowedDepartments": {
      label: "Departemen yang boleh meneruskan ke luar",
      description: "Masukkan ID grup organisasi. Dalam mode departemen terpilih, hanya percakapan yang ditautkan secara eksplisit ke grup ini yang boleh meneruskan ke luar. Daftar kosong melarang semuanya.",
    },
    "chat.forward.roomsWithGuests": {
      label: "Izinkan penerusan eksternal dari percakapan dengan tamu",
      description: "Jika dinonaktifkan, anggota pun tidak dapat meneruskan ke luar dari percakapan yang diikuti tamu. Tamu tidak pernah boleh meneruskan ke luar.",
    },
    "chat.forward.allowedDestinations": {
      label: "Tujuan eksternal yang diizinkan per percakapan",
      description: "Tiap entri berupa array JSON berisi dua string, yaitu ID sumber dan ID tujuan. Daftar kosong melarang semuanya. Tanda * mencakup semua tujuan terkonfigurasi yang diizinkan kebijakan audiensnya.",
    },
    "chat.forward.copyTargets": {
      label: "Tujuan eksternal yang boleh menerima salinan file",
      description: "Masukkan ID tujuan ruang kerja yang diizinkan atau * untuk semua tujuan yang telah dikonfigurasi. Jika kosong, hanya link Drive yang dilindungi yang diteruskan.",
    },
    "chat.forward.maxCopyBytes": {
      label: "Ukuran maksimum salinan file yang diteruskan dalam byte",
      description: "Nilai positif mengizinkan penerusan salinan file dalam batas tersebut ke tujuan terpilih. Nilai 0 hanya meneruskan link.",
    },
    "chat.voiceMessages": {
      label: "Pesan suara",
      description: "Mengizinkan pengiriman pesan suara. Rekaman disimpan bersama pesan. Jika model suara dipilih untuk chat.voiceMessage, transkrip menjadi teks pesan. Input suara diatur terpisah melalui chat.voice. Aktif secara default.",
    },
    "chat.agents.managedMode": {
      label: "Mode terkelola untuk agen ruang",
      description: "Mengizinkan pengelola mengaktifkan mode terkelola agar agen menjawab dan menjalankan tugas tanpa disebut. Jika dinonaktifkan, anggota harus menyebut agen terlebih dahulu.",
    },
    "chat.agents.waitSeconds": {
      label: "Waktu tunggu sebelum agen menjawab sendiri (detik)",
      description: "Dalam mode terkelola, agen menunggu jawaban anggota sebelum menjawab sendiri.",
    },
    "chat.agents.perHour": {
      label: "Batas pesan proaktif agen per jam",
      description: "Jumlah pesan per jam yang boleh dikirim agen di ruang yang sama tanpa disebut. Saat batas tercapai, pesan proaktif dijeda dan pengelola serta penunjuk agen diberi tahu.",
    },
    "chat.agents.perDay": {
      label: "Batas pesan proaktif agen per hari",
      description: "Jumlah pesan per hari yang boleh dikirim agen di ruang yang sama tanpa disebut.",
    },
    "chat.agents.perThread": {
      label: "Batas balasan proaktif agen per rangkaian pesan",
      description: "Berapa kali agen boleh membalas sendiri dalam satu rangkaian pesan sebelum seseorang menulis lagi.",
    },
    "chat.agents.digestTime": {
      label: "Waktu pembuatan ringkasan ruang",
      description: "Masukkan waktu pembuatan ringkasan harian atau mingguan dalam format HH:MM menurut zona waktu organisasi.",
    },
    "chat.agents.digestWeekday": {
      label: "Hari pembuatan ringkasan mingguan ruang",
      description: "1 berarti Senin dan 7 berarti Minggu. Secara default digunakan hari kerja pertama dalam seminggu.",
    },
    "chat.agents.quietDays": {
      label: "Hari tanpa balasan sebelum rangkaian pesan ditutup",
      description: "Setelah sekian hari tanpa balasan, rangkaian pesan panjang dianggap selesai dan agen dalam mode terkelola memposting kesimpulannya.",
    },
    "chat.agents.quietReplies": {
      label: "Jumlah balasan untuk penutupan otomatis rangkaian pesan",
      description: "Hanya rangkaian pesan dengan setidaknya sejumlah balasan ini yang otomatis ditutup setelah lama tidak ada balasan.",
    },
    "chat.agents.todoWeeklyTime": {
      label: "Waktu publikasi daftar tugas mingguan ruang",
      description: "Masukkan waktu agen memposting daftar mingguan tugas yang belum selesai dalam format HH:MM menurut zona waktu organisasi.",
    },
    "chat.agents.todoWeeklyWeekday": {
      label: "Hari publikasi daftar tugas mingguan ruang",
      description: "1 berarti Senin dan 7 berarti Minggu. Secara default digunakan hari kerja pertama dalam seminggu.",
    },
    "chat.agents.todoDueDayTime": {
      label: "Waktu pengingat pada hari jatuh tempo",
      description: "Untuk tugas ruang dengan tenggat berupa tanggal saja, masukkan waktu pengingat pada hari tersebut dalam format HH:MM menurut zona waktu organisasi.",
    },
    "chat.notifications.text": {
      label: "Tampilkan teks pesan di notifikasi",
      description: "Jika dinonaktifkan, hanya pengirim dan percakapan yang ditampilkan. Notifikasi push di ponsel tidak pernah memuat teks pesan.",
    },
  },
  "vi-VN": {
    "chat.agents.allowed": {
      label: "Tác nhân của không gian",
      description: "Cho phép người quản lý không gian chỉ định tác nhân chuyên trách, tác nhân cá nhân hoặc tác nhân tổ chức đã được ủy quyền. Khi tắt, các tác nhân hiện có sẽ tạm dừng và giữ nguyên cài đặt.",
    },
    "chat.provider": {
      label: "Hệ thống lưu trữ của Trò chuyện",
      description: "Chọn nơi lưu tin nhắn và bản ghi âm của Trò chuyện. Chế độ auto (mặc định) dùng Matrix khi đã đặt chat.matrix.url, nếu không thì dùng cơ sở dữ liệu tích hợp của không gian làm việc (SQLite/PostgreSQL). Chế độ builtin luôn dùng cơ sở dữ liệu tích hợp. Chế độ matrix cần máy chủ gốc Matrix (Tuwunel). Chế độ none tắt Trò chuyện cho tổ chức này.",
      options: { "auto": "Tự động chọn", "builtin": "Cơ sở dữ liệu tích hợp", "matrix": "Matrix", "none": "Tắt Trò chuyện" },
    },
    "chat.matrix.url": {
      label: "Máy chủ gốc Matrix (không bắt buộc)",
      description: "Địa chỉ máy chủ gốc Matrix (Tuwunel) của tổ chức, chỉ truy cập được từ máy chủ không gian làm việc. Để trống để dùng dịch vụ Trò chuyện tích hợp. Nếu đặt cả chat.matrix.jwtKey, Matrix sẽ thay thế dịch vụ tích hợp cho tổ chức này.",
    },
    "chat.agents.inactiveDays": {
      label: "Số ngày để coi thành viên không gian là không hoạt động",
      description: "Nếu thành viên không đọc và cũng không đăng tin nhắn quá thời hạn này, tác nhân đề xuất người quản lý xem xét. Mặc định là 90 ngày. Tác nhân không tự xóa thành viên.",
    },
    "chat.agents.welcomeBatchSeconds": {
      label: "Khoảng thời gian tác nhân gộp lời chào (giây)",
      description: "Thành viên tham gia cùng không gian trong khoảng này sẽ nhận chung một lời chào kèm nội quy. Mặc định là 600 giây (10 phút).",
    },
    "chat.historyDefault": {
      label: "Nhật ký trò chuyện mặc định",
      description: "Quy định mặc định bật hay tắt nhật ký cho không gian và cuộc trò chuyện mới.",
      options: { "on": "Bật", "off": "Tắt" },
    },
    "chat.historyDefaultLocked": {
      label: "Khóa chế độ cài đặt nhật ký trò chuyện",
      description: "Khi bật, thành viên và người quản lý không gian không thể bật hoặc tắt nhật ký cho từng cuộc trò chuyện.",
    },
    "chat.historyToggleAllowedBy": {
      label: "Ai được thay đổi chế độ nhật ký trò chuyện",
      description: "Khi không khóa cài đặt, participants cho phép người quản lý không gian, người tham gia không phải khách trong cuộc trò chuyện riêng hoặc theo nhóm và quản trị viên tổ chức bật hoặc tắt nhật ký từng cuộc trò chuyện. Với managers, chỉ người quản lý không gian và quản trị viên tổ chức có quyền này. Với admins, chỉ quản trị viên tổ chức có quyền.",
      options: { "participants": "Người tham gia", "managers": "Người quản lý", "admins": "Quản trị viên" },
    },
    "chat.historyOffExpiryHours": {
      label: "Thời hạn của tin nhắn khi tắt nhật ký (giờ)",
      description: "Số giờ trước khi tin nhắn thông thường gửi trong lúc tắt nhật ký tự động hết hạn. Từ 1 đến 168, mặc định là 24 như Google Chat.",
    },
    "chat.messageExpiryDays": {
      label: "Tự động cho tin nhắn của tổ chức hết hạn (ngày)",
      description: "Số ngày trước khi tin nhắn Trò chuyện của tổ chức tự động hết hạn theo chính sách lưu giữ. Đặt 0 để tắt. Các lệnh bảo toàn pháp lý và quy tắc lưu giữ còn hiệu lực luôn ngăn việc xóa tin nhắn.",
    },
    "chat.emojiUploads": {
      label: "Cho phép thành viên tải biểu tượng cảm xúc lên",
      description: "Thành viên có thể tải biểu tượng cảm xúc tùy chỉnh lên để dùng trong Trò chuyện của tổ chức. Quản trị viên luôn có quyền này.",
    },
    "chat.emojiReview": {
      label: "Duyệt biểu tượng cảm xúc do thành viên tải lên",
      description: "Biểu tượng cảm xúc mới do thành viên tải lên phải được quản trị viên duyệt trước khi dùng trong tin nhắn và lượt bày tỏ cảm xúc.",
    },
    "chat.autoAcceptInvitations": {
      label: "Tự động chấp nhận lời mời trò chuyện",
      description: "Khi bật, thành viên tổ chức được mời sẽ tự động tham gia không gian nội bộ hoặc cuộc trò chuyện riêng. Khi tắt, lời mời nằm trong hàng đợi đến khi thành viên chấp nhận hoặc từ chối.",
    },
    "chat.externalMessaging": {
      label: "Chính sách nhắn tin với bên ngoài",
      description: "Kiểm soát trò chuyện riêng và theo nhóm với khách bên ngoài. off chặn tất cả, trusted_domains chỉ cho phép khách thuộc miền của đối tác đáng tin cậy, còn anyone cho phép mọi khách đã được duyệt.",
      options: { "off": "Tắt", "trusted_domains": "Chỉ miền đáng tin cậy", "anyone": "Mọi người" },
    },
    "chat.externalSpaces": {
      label: "Chính sách không gian có thành viên bên ngoài",
      description: "Tùy chọn off cấm tạo không gian bên ngoài hoặc thêm thành viên bên ngoài. trusted_domains chỉ cho phép khách thuộc miền của đối tác đáng tin cậy, còn anyone cho phép mọi khách đã được duyệt.",
      options: { "off": "Tắt", "trusted_domains": "Chỉ miền đáng tin cậy", "anyone": "Mọi người" },
    },
    "chat.fileSharing": {
      label: "Chia sẻ tệp trong cuộc trò chuyện",
      description: "Kiểm soát việc đính kèm, tải lên và cấp quyền truy cập tệp Drive trong Trò chuyện. all cho phép ở mọi cuộc trò chuyện, internal_only loại trừ cuộc trò chuyện có thành viên bên ngoài, còn off tắt hoàn toàn tính năng chia sẻ tệp.",
      options: { "off": "Tắt", "internal_only": "Chỉ cuộc trò chuyện nội bộ", "all": "Mọi cuộc trò chuyện" },
    },
    "chat.externalFileSharing": {
      label: "Cho phép chia sẻ tệp trong cuộc trò chuyện với bên ngoài",
      description: "Khi tắt, không thể đính kèm, tải lên hoặc cấp quyền truy cập tệp trong cuộc trò chuyện có thành viên bên ngoài hoặc cho phép khách tham gia.",
    },
    "chat.thirdPartyApps": {
      label: "Ứng dụng Trò chuyện của bên thứ ba",
      description: "Ứng dụng và trình kết nối bên thứ ba trong không gian và cuộc trò chuyện. allowed cho phép ứng dụng đã duyệt theo identity.appAccess, trusted_only chỉ cho phép ứng dụng được quản trị viên tin cậy, còn off tắt tất cả.",
      options: { "off": "Tắt", "trusted_only": "Chỉ ứng dụng đáng tin cậy", "allowed": "Cho phép" },
    },
    "chat.thirdPartyApps.allowlist": {
      label: "Ứng dụng Trò chuyện bên thứ ba đáng tin cậy",
      description: "Danh sách ID trình kết nối và ứng dụng bên thứ ba được cho phép rõ ràng trong Trò chuyện khi đặt chat.thirdPartyApps thành trusted_only.",
    },
    "chat.messageTakeBack": {
      label: "Cách thu hồi tin nhắn",
      description: "Với remove (mặc định), người gửi có thể xóa tin nhắn bất cứ lúc nào. Với recall, chỉ được thu hồi trong thời hạn và vẫn hiện thông báo đã thu hồi.",
      options: { "remove": "Xóa tin nhắn", "recall": "Thu hồi có thời hạn" },
    },
    "chat.recallWindowMinutes": {
      label: "Thời hạn thu hồi tin nhắn (phút)",
      description: "Số phút người gửi được phép thu hồi tin nhắn sau khi gửi ở chế độ thu hồi. Từ 2 đến 10080, mặc định 1440 (24 giờ).",
    },
    "chat.recallReedit": {
      label: "Cho phép chỉnh sửa lại sau khi thu hồi",
      description: "Cho phép người gửi khôi phục nội dung gốc vào ô soạn thảo để chỉnh sửa trong thời gian ngắn sau khi thu hồi tin nhắn văn bản.",
    },
    "chat.recallReeditMinutes": {
      label: "Thời hạn chỉnh sửa lại sau khi thu hồi (phút)",
      description: "Số phút ứng dụng cho phép chỉnh sửa lại văn bản sau khi thu hồi. Từ 1 đến 60, mặc định 5.",
    },
    "chat.messageEditEnabled": {
      label: "Cho phép người gửi chỉnh sửa tin nhắn",
      description: "Cho phép sửa tin nhắn thông thường của mình sau khi gửi. Mặc định bật.",
    },
    "chat.messageEditWindowMinutes": {
      label: "Thời hạn chỉnh sửa tin nhắn (phút)",
      description: "Số phút được sửa tin nhắn thông thường của mình sau khi gửi. 0 là không giới hạn, tối đa 10080 (7 ngày).",
    },
    "chat.messageDeleteEnabled": {
      label: "Cho phép người gửi xóa tin nhắn",
      description: "Cho phép xóa tin nhắn thông thường của mình sau khi gửi. Mặc định bật. Người quản lý không gian và quản trị viên tổ chức không bị giới hạn thời gian.",
    },
    "chat.messageDeleteWindowMinutes": {
      label: "Thời hạn xóa tin nhắn (phút)",
      description: "Số phút được xóa tin nhắn thông thường của mình sau khi gửi. 0 là không giới hạn, tối đa 10080 (7 ngày). Người quản lý không gian và quản trị viên tổ chức không bị giới hạn thời gian.",
    },
    "chat.ephemeral.enabled": {
      label: "Cuộc trò chuyện tự xóa",
      description: "Cho phép mở riêng cuộc trò chuyện tự xóa giữa hai người bằng văn bản thuần túy bên cạnh tin nhắn trực tiếp thông thường. Mặc định tắt.",
    },
    "chat.ephemeral.minReadSeconds": {
      label: "Thời gian tối thiểu trước khi tự xóa sau khi đọc (giây)",
      description: "Thời gian tối thiểu được phép đặt để tin nhắn tự xóa sau khi đọc trong cuộc trò chuyện tự xóa. Từ 5 đến 604800 giây, mặc định 5 giây.",
    },
    "chat.ephemeral.maxReadSeconds": {
      label: "Thời gian tối đa trước khi tự xóa sau khi đọc (giây)",
      description: "Thời gian tối đa được phép đặt để tin nhắn tự xóa sau khi đọc trong cuộc trò chuyện tự xóa. Từ 5 đến 2592000 giây, mặc định 604800 giây (7 ngày).",
    },
    "chat.ephemeral.defaultReadSeconds": {
      label: "Thời gian mặc định trước khi tự xóa sau khi đọc (giây)",
      description: "Thời gian tự xóa sau khi đọc được đề xuất khi tạo cuộc trò chuyện tự xóa. Từ 5 đến 2592000 giây, mặc định 30 giây.",
    },
    "chat.ephemeral.minUnreadSeconds": {
      label: "Thời gian lưu tối thiểu cho tin nhắn chưa đọc (giây)",
      description: "Thời gian lưu tối thiểu được phép đặt cho tin nhắn chưa đọc trong cuộc trò chuyện tự xóa. Từ 60 đến 2592000 giây, mặc định 300 giây (5 phút).",
    },
    "chat.ephemeral.maxUnreadSeconds": {
      label: "Thời gian lưu tối đa cho tin nhắn chưa đọc (giây)",
      description: "Thời gian lưu tối đa được phép đặt cho tin nhắn chưa đọc trong cuộc trò chuyện tự xóa. Từ 60 đến 2592000 giây, mặc định 604800 giây (7 ngày).",
    },
    "chat.ephemeral.defaultUnreadSeconds": {
      label: "Thời gian lưu mặc định cho tin nhắn chưa đọc (giây)",
      description: "Thời gian lưu tin nhắn chưa đọc được đề xuất khi tạo cuộc trò chuyện tự xóa. Từ 60 đến 2592000 giây, mặc định 86400 giây (24 giờ).",
    },
    "chat.linkCards.workspace": {
      label: "Thẻ liên kết không gian làm việc",
      description: "Hiện các liên kết được nhận diện tới tệp và tài nguyên của không gian làm việc dưới dạng thẻ trong Trò chuyện sau khi kiểm tra quyền.",
    },
    "chat.readReceipts": {
      label: "Xác nhận đã đọc",
      description: "Cho phép từng người chọn có gửi xác nhận đã đọc hay không hoặc buộc bật hay tắt tính năng này cho toàn tổ chức.",
      options: { "personal": "Từng người tự chọn", "on": "Luôn bật", "off": "Luôn tắt" },
    },
    "chat.linkPreviews.outside": {
      label: "Xem trước liên kết bên ngoài",
      description: "Máy chủ lấy thẻ xem trước liên kết https bên ngoài cho người gửi và lưu ảnh vào kho đối tượng của không gian làm việc để người đọc không bao giờ kết nối trực tiếp với trang bên ngoài.",
    },
    "chat.linkPreviews.withGuests": {
      label: "Xem trước liên kết bên ngoài trong cuộc trò chuyện có khách",
      description: "Khi tắt, không tạo bản xem trước liên kết bên ngoài trong cuộc trò chuyện có khách hoặc thành viên bên ngoài.",
    },
    "chat.linkPreviews.blockedDomains": {
      label: "Miền bị chặn xem trước liên kết",
      description: "Các miền và miền con mà máy chủ Trò chuyện không bao giờ truy cập để lấy bản xem trước liên kết bên ngoài.",
    },
    "chat.linkPreviews.allowedDomains": {
      label: "Miền được phép xem trước liên kết",
      description: "Danh sách không bắt buộc các miền cho phép xem trước liên kết bên ngoài. Để trống để cho phép mọi miền https công khai không bị chặn.",
    },
    "chat.screenshots.enabled": {
      label: "Chụp màn hình từ ô soạn tin nhắn",
      description: "Cho phép chụp thẻ, cửa sổ hoặc màn hình khi soạn tin nhắn, cắt ảnh, chú thích rồi thêm vào tin nhắn. Ảnh được lưu trên Drive của người gửi như ảnh dán. Mặc định bật. Nút quen thuộc trong các ứng dụng trò chuyện khác này không có trên Google Chat.",
    },
    "chat.screenRecording.enabled": {
      label: "Quay màn hình từ ô soạn tin nhắn",
      description: "Cho phép quay thẻ, cửa sổ hoặc màn hình, có thể thu cả giọng nói rồi thêm video vào tin nhắn. Không dùng được khi đang gọi. Tính năng ghi cuộc họp sẽ thông báo cho mọi người tham gia. Mặc định bật.",
    },
    "chat.screenRecording.maxSeconds": {
      label: "Thời lượng quay màn hình tối đa (giây)",
      description: "Thời lượng quay màn hình tối đa từ ô soạn tin nhắn, từ 10 đến 1800 giây. Mặc định 180 giây, tương đương 3 phút của Google Chat. Giới hạn trên là 30 phút như công cụ quay màn hình Google Vids.",
    },
    "chat.videoMessages.enabled": {
      label: "Tin nhắn video",
      description: "Thêm tin nhắn video vào trình đơn ghi. Thành viên có thể ghi bằng camera và micrô, xem lại, ghi lại hoặc gửi. Video được lưu trên Drive của người gửi như các tệp tải lên khác. Mặc định bật như Google Chat.",
    },
    "chat.videoMessage.maxSeconds": {
      label: "Thời lượng tin nhắn video tối đa (giây)",
      description: "Thời lượng tối đa từ 10 đến 180 giây. Giá trị mặc định và giới hạn trên đều là 3 phút như Google Chat.",
    },
    "chat.linkPreviews.cacheMinutes": {
      label: "Thời gian lưu bản xem trước liên kết ngoài vào bộ nhớ đệm (phút)",
      description: "Số phút mỗi tổ chức lưu bản xem trước liên kết ngoài đã lấy vào bộ nhớ đệm. Đặt 0 để tắt bộ nhớ đệm, mặc định 60 phút.",
    },
    "chat.linkPreviews.personal": {
      label: "Xem trước liên kết bên ngoài tôi gửi",
      description: "Khi tắt tùy chọn cá nhân này, các liên kết https bên ngoài bạn gửi vẫn là liên kết thông thường, không có thẻ xem trước.",
    },
    "chat.notificationPauseMinutes": {
      label: "Thời lượng Không làm phiền trong Trò chuyện",
      description: "Các khoảng thời gian đặt sẵn tính bằng phút để tạm dừng mọi thông báo Trò chuyện.",
    },
    "chat.quickReactions": {
      label: "Biểu tượng cảm xúc nhanh",
      description: "Khi di chuột lên tin nhắn, thanh công cụ hiển thị 3 biểu tượng cảm xúc vừa dùng và bổ sung biểu tượng mặc định vào chỗ trống.",
    },
    "chat.matrix.jwtKey": {
      label: "Khóa máy chủ tin nhắn",
      description: "Khóa [global.jwt] mà máy chủ tin nhắn dùng để xác minh thông tin đăng nhập không gian làm việc. Người dùng không cần đăng nhập trực tiếp vào máy chủ này.",
    },
    "chat.matrix.jwtIssuer": {
      label: "Bên cấp thông tin đăng nhập",
      description: "Bên cấp mà máy chủ tin nhắn yêu cầu trong thông tin đăng nhập không gian làm việc, tương ứng với issuer trong [global.jwt].",
    },
    "chat.matrix.jwtAudience": {
      label: "Đối tượng nhận thông tin đăng nhập",
      description: "Đối tượng nhận mà máy chủ tin nhắn yêu cầu trong thông tin đăng nhập không gian làm việc, tương ứng với audience trong [global.jwt].",
    },
    "chat.guests.allowed": {
      label: "Quyền dùng Trò chuyện của khách",
      description: "Mặc định bật. Khi tắt, tất cả khách mất quyền truy cập Trò chuyện ngay lập tức. Thành viên vẫn giữ các cuộc trò chuyện của mình. Đây cũng là giá trị mặc định cho tính năng trò chuyện bên ngoài trong Google Workspace.",
    },
    "chat.guests.whoMayAdd": {
      label: "Ai có thể thêm khách",
      description: "Trong không gian cho phép khách, bạn có thể cấm thêm khách, chỉ cho phép người quản lý hoặc cho phép mọi thành viên thêm khách. Mặc định cho phép mọi thành viên.",
      options: { "none": "Không ai", "managers": "Chỉ người quản lý", "members": "Mọi thành viên" },
    },
    "chat.guests.domains": {
      label: "Miền của khách",
      description: "Miền email của khách được phép thêm, chẳng hạn như partner.example. Để trống để cho phép mọi miền của khách được tổ chức chấp nhận.",
    },
    "chat.guests.directMessages": {
      label: "Khách bắt đầu nhắn tin trực tiếp",
      description: "Cho phép khách bắt đầu nhắn tin trực tiếp với thành viên tổ chức.",
    },
    "chat.guests.createSpaces": {
      label: "Khách tạo không gian",
      description: "Cho phép khách tạo không gian riêng. Mặc định tắt.",
    },
    "chat.guests.fileRole": {
      label: "Quyền tối đa của khách đối với tệp được chia sẻ",
      description: "Quyền truy cập cao nhất mà khách nhận được khi tệp được chia sẻ với cuộc trò chuyện họ tham gia.",
      options: { "viewer": "Người xem", "commenter": "Người nhận xét", "editor": "Người chỉnh sửa" },
    },
    "chat.history.mode": {
      label: "Tin nhắn cũ hiển thị cho thành viên mới",
      description: "Phạm vi tin nhắn cũ thành viên mới có thể xem trong cuộc trò chuyện nhóm hoặc không gian. Mặc định hiển thị tất cả. Nếu chưa khóa, người thêm thành viên có thể chọn phạm vi khác.",
      options: { "none": "Không hiển thị", "last": "Tin nhắn gần đây", "all": "Tất cả tin nhắn" },
    },
    "chat.history.count": {
      label: "Số tin nhắn cũ cho thành viên mới",
      description: "Số tin nhắn mặc định hiển thị cho thành viên mới khi chọn “Tin nhắn gần đây”.",
    },
    "chat.history.maxCount": {
      label: "Số tin nhắn cũ tối đa cho thành viên mới",
      description: "Số tin nhắn tối đa có thể hiển thị cho thành viên mới khi chọn “Tin nhắn gần đây”.",
    },
    "chat.history.locked": {
      label: "Khóa phạm vi tin nhắn cũ cho thành viên mới",
      description: "Khi bật, người thêm thành viên phải dùng phạm vi đã đặt ở đây và không thể chọn phạm vi khác.",
    },
    "chat.history.guestMode": {
      label: "Tin nhắn cũ hiển thị cho khách",
      description: "Phạm vi tin nhắn cũ khách có thể xem sau khi tham gia không gian. Mặc định không hiển thị tin nhắn cũ.",
      options: { "none": "Không hiển thị", "last": "Tin nhắn gần đây", "all": "Tất cả tin nhắn" },
    },
    "chat.history.guestCount": {
      label: "Số tin nhắn cũ cho khách",
      description: "Số tin nhắn mặc định hiển thị cho khách khi chọn “Tin nhắn gần đây”.",
    },
    "chat.history.guestMaxCount": {
      label: "Số tin nhắn cũ tối đa cho khách",
      description: "Số tin nhắn cũ tối đa có thể hiển thị khi thêm khách.",
    },
    "chat.history.guestLocked": {
      label: "Khóa phạm vi tin nhắn cũ cho khách",
      description: "Khi bật, người thêm khách phải dùng phạm vi đã đặt ở đây và không thể chọn phạm vi khác.",
    },
    "chat.retention.directDays": {
      label: "Số ngày lưu tin nhắn trực tiếp và tin nhắn nhóm",
      description: "Khi hết hạn lưu, tin nhắn sẽ bị xóa đối với mọi người. Đặt 0 để lưu vĩnh viễn. Đây cũng là cách hoạt động mặc định của Google Workspace.",
    },
    "chat.retention.spaceDays": {
      label: "Số ngày lưu tin nhắn trong không gian",
      description: "Khi hết hạn lưu, tin nhắn trong không gian sẽ bị xóa đối với mọi người. Đặt 0 để lưu vĩnh viễn. Đây cũng là cách hoạt động mặc định của Google Workspace.",
    },
    "chat.messages.perMinute": {
      label: "Số tin nhắn mỗi phút",
      description: "Số tin nhắn mỗi người có thể gửi trong một phút. Mặc định là 60. Giá trị này bằng giới hạn số lần ghi mỗi phút trong một không gian của Google Chat API.",
    },
    "chat.forward.outsideScope": {
      label: "Cuộc trò chuyện được phép chuyển tiếp ra ngoài",
      description: "Cho phép chuyển tiếp ra ngoài từ mọi cuộc trò chuyện, chỉ từ nhóm và không gian được liên kết rõ ràng với các phòng ban đã chọn hoặc cấm hoàn toàn.",
      options: { "none": "Cấm chuyển tiếp", "groups": "Cuộc trò chuyện của phòng ban đã chọn", "all": "Tất cả cuộc trò chuyện" },
    },
    "chat.forward.allowedDepartments": {
      label: "Phòng ban được phép chuyển tiếp ra ngoài",
      description: "Nhập ID nhóm của tổ chức. Trong chế độ phòng ban đã chọn, chỉ cuộc trò chuyện được liên kết rõ ràng với các nhóm này mới được chuyển tiếp ra ngoài. Danh sách trống sẽ cấm tất cả.",
    },
    "chat.forward.roomsWithGuests": {
      label: "Cho phép chuyển tiếp ra ngoài từ cuộc trò chuyện có khách",
      description: "Khi tắt, ngay cả thành viên cũng không thể chuyển tiếp ra ngoài từ cuộc trò chuyện đang có khách. Khách không bao giờ được chuyển tiếp ra ngoài.",
    },
    "chat.forward.allowedDestinations": {
      label: "Đích chuyển tiếp bên ngoài được phép theo cuộc trò chuyện",
      description: "Mỗi mục là một mảng JSON gồm hai chuỗi là ID nguồn và ID đích. Để trống để cấm tất cả. Dấu * chỉ mọi đích đã cấu hình được chính sách đối tượng cho phép.",
    },
    "chat.forward.copyTargets": {
      label: "Đích bên ngoài được phép nhận bản sao tệp",
      description: "Nhập ID đích của không gian làm việc được phép hoặc * cho mọi đích đã cấu hình. Nếu để trống, chỉ chuyển tiếp đường liên kết Drive được bảo vệ.",
    },
    "chat.forward.maxCopyBytes": {
      label: "Kích thước tối đa của bản sao tệp chuyển tiếp tính bằng byte",
      description: "Đặt số dương để cho phép chuyển tiếp bản sao tệp trong giới hạn đến các đích đã chọn. Đặt 0 để chỉ chuyển tiếp đường liên kết.",
    },
    "chat.voiceMessages": {
      label: "Tin nhắn thoại",
      description: "Cho phép gửi tin nhắn thoại. Bản ghi âm được lưu cùng tin nhắn. Nếu chọn mô hình giọng nói cho chat.voiceMessage, bản chép lời sẽ là nội dung tin nhắn. Tính năng nhập bằng giọng nói được đặt riêng tại chat.voice. Mặc định bật.",
    },
    "chat.agents.managedMode": {
      label: "Chế độ quản lý tác nhân của không gian",
      description: "Cho phép người quản lý bật chế độ quản lý để tác nhân trả lời và thực hiện nhiệm vụ ngay cả khi không được nhắc đến. Khi tắt, thành viên phải nhắc đến tác nhân trước.",
    },
    "chat.agents.waitSeconds": {
      label: "Thời gian chờ trước khi tác nhân chủ động trả lời (giây)",
      description: "Ở chế độ quản lý, tác nhân chờ thành viên trả lời câu hỏi trước khi chủ động phản hồi.",
    },
    "chat.agents.perHour": {
      label: "Giới hạn tin nhắn chủ động của tác nhân mỗi giờ",
      description: "Số tin nhắn tác nhân có thể gửi mỗi giờ trong cùng không gian khi không được nhắc đến. Khi đạt giới hạn, tác nhân dừng gửi chủ động và hệ thống thông báo cho người chỉ định cùng người quản lý.",
    },
    "chat.agents.perDay": {
      label: "Giới hạn tin nhắn chủ động của tác nhân mỗi ngày",
      description: "Số tin nhắn tác nhân có thể gửi mỗi ngày trong cùng không gian khi không được nhắc đến.",
    },
    "chat.agents.perThread": {
      label: "Giới hạn phản hồi chủ động của tác nhân mỗi chuỗi tin nhắn",
      description: "Số lần tác nhân có thể chủ động trả lời trong cùng một chuỗi tin nhắn trước khi có người viết tiếp.",
    },
    "chat.agents.digestTime": {
      label: "Giờ tạo bản tóm tắt không gian",
      description: "Nhập giờ tạo bản tóm tắt hằng ngày hoặc hằng tuần theo múi giờ tổ chức với định dạng HH:MM.",
    },
    "chat.agents.digestWeekday": {
      label: "Ngày tạo bản tóm tắt hằng tuần của không gian",
      description: "1 là thứ Hai, 7 là Chủ nhật. Mặc định là ngày làm việc đầu tiên trong tuần.",
    },
    "chat.agents.quietDays": {
      label: "Số ngày không có phản hồi trước khi đóng chuỗi tin nhắn",
      description: "Sau số ngày liên tiếp này không có phản hồi, chuỗi tin nhắn dài được coi là kết thúc và tác nhân ở chế độ quản lý đăng kết luận.",
    },
    "chat.agents.quietReplies": {
      label: "Số phản hồi cần thiết để tự động đóng chuỗi tin nhắn",
      description: "Chỉ chuỗi tin nhắn đạt số phản hồi này mới tự động đóng sau thời gian dài không có phản hồi.",
    },
    "chat.agents.todoWeeklyTime": {
      label: "Giờ đăng danh sách việc cần làm hằng tuần của không gian",
      description: "Nhập giờ tác nhân đăng danh sách hằng tuần các việc chưa hoàn thành theo múi giờ tổ chức với định dạng HH:MM.",
    },
    "chat.agents.todoWeeklyWeekday": {
      label: "Ngày đăng danh sách việc cần làm hằng tuần của không gian",
      description: "1 là thứ Hai, 7 là Chủ nhật. Mặc định là ngày làm việc đầu tiên trong tuần.",
    },
    "chat.agents.todoDueDayTime": {
      label: "Giờ nhắc việc vào ngày đến hạn",
      description: "Với việc trong không gian chỉ có ngày đến hạn, hãy nhập giờ nhắc trong ngày đó theo múi giờ tổ chức với định dạng HH:MM.",
    },
    "chat.notifications.text": {
      label: "Hiện nội dung tin nhắn trong thông báo",
      description: "Khi tắt, chỉ hiện người gửi và cuộc trò chuyện. Thông báo đẩy trên điện thoại luôn ẩn nội dung tin nhắn.",
    },
  },
  "ar-SA": {
    "chat.agents.allowed": {
      label: "وكلاء المساحات",
      description: "يسمح لمديري المساحة بتعيين وكيل مخصّص أو شخصي أو وكيل مخوّل من المؤسسة. عند الإيقاف يُعلّق عمل الوكلاء الحاليين مع الاحتفاظ بإعداداتهم.",
    },
    "chat.provider": {
      label: "نظام تخزين الدردشة",
      description: "اختر مكان تخزين رسائل الدردشة والتسجيلات الصوتية. يستخدم الوضع auto (الافتراضي) خدمة Matrix عند ضبط chat.matrix.url، وإلا فيستخدم قاعدة البيانات المضمّنة في مساحة العمل (SQLite/PostgreSQL). يستخدم builtin دائمًا القاعدة المضمّنة. يتطلب matrix خادم Matrix رئيسيًا (Tuwunel). يعطّل none الدردشة لهذه المؤسسة.",
      options: { "auto": "اختيار تلقائي", "builtin": "قاعدة البيانات المضمّنة", "matrix": "Matrix", "none": "تعطيل الدردشة" },
    },
    "chat.matrix.url": {
      label: "خادم Matrix الرئيسي (اختياري)",
      description: "عنوان خادم Matrix الرئيسي (Tuwunel) للمؤسسة، ولا يمكن الوصول إليه إلا من خادم مساحة العمل. اتركه فارغًا لاستخدام الدردشة المضمّنة. عند ضبط chat.matrix.jwtKey أيضًا، يحلّ Matrix محل الدردشة المضمّنة لهذه المؤسسة.",
    },
    "chat.agents.inactiveDays": {
      label: "الأيام اللازمة لاعتبار عضو المساحة غير نشط",
      description: "إذا لم يقرأ العضو أو ينشر طوال هذه المدة، يقترح الوكيل على المديرين مراجعة وضعه. المدة الافتراضية 90 يومًا. لا يزيل الوكيل أي عضو بنفسه.",
    },
    "chat.agents.welcomeBatchSeconds": {
      label: "مهلة تجميع رسائل ترحيب الوكيل (بالثواني)",
      description: "يتلقى المنضمون إلى المساحة نفسها خلال هذه المهلة رسالة ترحيب مشتركة تتضمن قواعد المساحة. المهلة الافتراضية 600 ثانية (10 دقائق).",
    },
    "chat.historyDefault": {
      label: "سجل المحادثات التلقائي",
      description: "يحدد ما إذا كان السجل مفعّلًا أم متوقفًا تلقائيًا في المساحات والمحادثات الجديدة.",
      options: { "on": "مفعّل", "off": "متوقف" },
    },
    "chat.historyDefaultLocked": {
      label: "قفل إعداد سجل المحادثات",
      description: "عند تفعيل القفل، لا يمكن للأعضاء ومديري المساحات تفعيل السجل أو إيقافه لكل محادثة على حدة.",
    },
    "chat.historyToggleAllowedBy": {
      label: "من يمكنه تغيير إعداد سجل المحادثات",
      description: "عند عدم قفل الإعداد، يتيح participants تبديل السجل لكل محادثة لمديري المساحات والمشاركين من غير الضيوف في المحادثات المباشرة أو الجماعية ومشرفي المؤسسة. يتيح managers ذلك لمديري المساحات ومشرفي المؤسسة، ويقتصر admins على مشرفي المؤسسة.",
      options: { "participants": "المشاركون", "managers": "المديرون", "admins": "المشرفون" },
    },
    "chat.historyOffExpiryHours": {
      label: "مدة صلاحية الرسائل عند إيقاف السجل (بالساعات)",
      description: "عدد الساعات قبل انتهاء صلاحية الرسائل العادية المرسلة أثناء إيقاف السجل تلقائيًا. من 1 إلى 168، والقيمة التلقائية 24 كما في Google Chat.",
    },
    "chat.messageExpiryDays": {
      label: "انتهاء صلاحية رسائل المؤسسة تلقائيًا (بالأيام)",
      description: "عدد الأيام قبل انتهاء صلاحية رسائل دردشة المؤسسة تلقائيًا بموجب سياسة الاحتفاظ. تعطل القيمة 0 الانتهاء التلقائي. تمنع أوامر التحفظ القانوني وقواعد الاحتفاظ السارية حذف الرسائل دائمًا.",
    },
    "chat.emojiUploads": {
      label: "السماح للأعضاء برفع رموز تعبيرية",
      description: "يمكن للأعضاء رفع رموز تعبيرية مخصّصة لدردشة المؤسسة. يتاح ذلك للمشرفين دائمًا.",
    },
    "chat.emojiReview": {
      label: "مراجعة الرموز التعبيرية التي يرفعها الأعضاء",
      description: "يجب أن يوافق مشرف على الرموز التعبيرية الجديدة التي يرفعها الأعضاء قبل استخدامها في الرسائل والتفاعلات.",
    },
    "chat.autoAcceptInvitations": {
      label: "قبول دعوات الدردشة تلقائيًا",
      description: "عند التفعيل ينضم أعضاء المؤسسة المدعوون تلقائيًا إلى المساحات الداخلية والمحادثات المباشرة. عند الإيقاف تبقى الدعوات معلّقة حتى يقبلها الأعضاء أو يرفضوها.",
    },
    "chat.externalMessaging": {
      label: "سياسة المراسلة الخارجية",
      description: "يضبط المحادثات المباشرة والجماعية مع الضيوف الخارجيين. يحظرها off جميعًا، ويسمح trusted_domains بضيوف نطاقات الشركاء الموثوق بهم فقط وanyone بكل الضيوف المقبولين.",
      options: { "off": "متوقفة", "trusted_domains": "النطاقات الموثوق بها فقط", "anyone": "الجميع" },
    },
    "chat.externalSpaces": {
      label: "سياسة المساحات الخارجية",
      description: "يمنع off إنشاء مساحات خارجية أو إضافة أعضاء خارجيين. يسمح trusted_domains بضيوف نطاقات الشركاء الموثوق بهم فقط وanyone بكل الضيوف المقبولين.",
      options: { "off": "متوقفة", "trusted_domains": "النطاقات الموثوق بها فقط", "anyone": "الجميع" },
    },
    "chat.fileSharing": {
      label: "مشاركة الملفات في المحادثات",
      description: "يضبط إرفاق ملفات Drive ورفعها ومنح حق الوصول إليها في الدردشة. يسمح all بذلك في كل المحادثات، ويستثني internal_only المحادثات التي تضم أعضاء خارجيين، ويوقف off مشاركة الملفات تمامًا.",
      options: { "off": "متوقفة", "internal_only": "المحادثات الداخلية فقط", "all": "كل المحادثات" },
    },
    "chat.externalFileSharing": {
      label: "السماح بمشاركة الملفات في المحادثات الخارجية",
      description: "عند الإيقاف يتعذر إرفاق الملفات أو رفعها أو منح حق الوصول إليها في المحادثات التي تضم أعضاء خارجيين أو تسمح بالضيوف.",
    },
    "chat.thirdPartyApps": {
      label: "تطبيقات الدردشة التابعة لجهات خارجية",
      description: "تطبيقات الجهات الخارجية وموصّلاتها في المساحات والمحادثات. يسمح allowed بالتطبيقات المعتمدة وفق identity.appAccess، ويقتصر trusted_only على ما يثق به المشرف، ويعطّل off جميعها.",
      options: { "off": "متوقفة", "trusted_only": "التطبيقات الموثوق بها فقط", "allowed": "مسموح بها" },
    },
    "chat.thirdPartyApps.allowlist": {
      label: "تطبيقات الدردشة الموثوق بها من جهات خارجية",
      description: "معرّفات الموصّلات وتطبيقات الجهات الخارجية المسموح بها صراحةً في الدردشة عند ضبط chat.thirdPartyApps على trusted_only.",
    },
    "chat.messageTakeBack": {
      label: "طريقة سحب الرسائل",
      description: "يتيح remove (التلقائي) للمرسل حذف رسائله في أي وقت. يتيح recall سحبها خلال مهلة محددة مع إبقاء إشعار السحب ظاهرًا.",
      options: { "remove": "حذف الرسالة", "recall": "سحب خلال مهلة محددة" },
    },
    "chat.recallWindowMinutes": {
      label: "مهلة سحب الرسالة (بالدقائق)",
      description: "عدد الدقائق التي يمكن للمرسل خلالها سحب الرسالة بعد إرسالها في وضع السحب. من 2 إلى 10080، والقيمة التلقائية 1440 (24 ساعة).",
    },
    "chat.recallReedit": {
      label: "السماح بإعادة التحرير بعد السحب",
      description: "يتيح للمرسل استعادة النص الأصلي في حقل الكتابة لتحريره لفترة قصيرة بعد سحب الرسالة النصية.",
    },
    "chat.recallReeditMinutes": {
      label: "مهلة إعادة التحرير بعد السحب (بالدقائق)",
      description: "عدد الدقائق التي يتيح فيها التطبيق إعادة تحرير النص بعد سحب الرسالة. من 1 إلى 60، والقيمة التلقائية 5.",
    },
    "chat.messageEditEnabled": {
      label: "السماح للمرسلين بتعديل رسائلهم",
      description: "يتيح تعديل الرسائل العادية التي أرسلها الشخص بنفسه. مفعّل تلقائيًا.",
    },
    "chat.messageEditWindowMinutes": {
      label: "مهلة تعديل الرسالة (بالدقائق)",
      description: "عدد الدقائق لتعديل الرسائل العادية بعد إرسالها. القيمة 0 بلا حد، والحد الأقصى 10080 (7 أيام).",
    },
    "chat.messageDeleteEnabled": {
      label: "السماح للمرسلين بحذف رسائلهم",
      description: "يتيح للمرسل حذف رسائله العادية بعد إرسالها. مفعّل تلقائيًا. لا تنطبق المهلة على مديري المساحات ومشرفي المؤسسة.",
    },
    "chat.messageDeleteWindowMinutes": {
      label: "مهلة حذف الرسالة (بالدقائق)",
      description: "عدد الدقائق لحذف الرسائل العادية بعد إرسالها. القيمة 0 بلا حد، والحد الأقصى 10080 (7 أيام). لا تنطبق المهلة على مديري المساحات ومشرفي المؤسسة.",
    },
    "chat.ephemeral.enabled": {
      label: "المحادثات المؤقتة",
      description: "يتيح بدء محادثات مؤقتة بين شخصين بنص عادي منفصلة عن الرسائل المباشرة المعتادة. متوقف تلقائيًا.",
    },
    "chat.ephemeral.minReadSeconds": {
      label: "أقصر مهلة للحذف بعد القراءة (بالثواني)",
      description: "أقصر مهلة مسموح بها للحذف التلقائي بعد القراءة في المحادثات المؤقتة. من 5 إلى 604800 ثانية، والقيمة التلقائية 5 ثوانٍ.",
    },
    "chat.ephemeral.maxReadSeconds": {
      label: "أطول مهلة للحذف بعد القراءة (بالثواني)",
      description: "أطول مهلة مسموح بها للحذف التلقائي بعد القراءة في المحادثات المؤقتة. من 5 إلى 2592000 ثانية، والقيمة التلقائية 604800 ثانية (7 أيام).",
    },
    "chat.ephemeral.defaultReadSeconds": {
      label: "المهلة التلقائية للحذف بعد القراءة (بالثواني)",
      description: "المهلة المقترحة للحذف التلقائي بعد القراءة عند بدء محادثة مؤقتة. من 5 إلى 2592000 ثانية، والقيمة التلقائية 30 ثانية.",
    },
    "chat.ephemeral.minUnreadSeconds": {
      label: "أقصر مدة للاحتفاظ بالرسائل غير المقروءة (بالثواني)",
      description: "أقصر مدة مسموح بها للاحتفاظ بالرسائل غير المقروءة في المحادثات المؤقتة. من 60 إلى 2592000 ثانية، والقيمة التلقائية 300 ثانية (5 دقائق).",
    },
    "chat.ephemeral.maxUnreadSeconds": {
      label: "أطول مدة للاحتفاظ بالرسائل غير المقروءة (بالثواني)",
      description: "أطول مدة مسموح بها للاحتفاظ بالرسائل غير المقروءة في المحادثات المؤقتة. من 60 إلى 2592000 ثانية، والقيمة التلقائية 604800 ثانية (7 أيام).",
    },
    "chat.ephemeral.defaultUnreadSeconds": {
      label: "مدة الاحتفاظ التلقائية بالرسائل غير المقروءة (بالثواني)",
      description: "المدة المقترحة للاحتفاظ بالرسائل غير المقروءة عند بدء محادثة مؤقتة. من 60 إلى 2592000 ثانية، والقيمة التلقائية 86400 ثانية (24 ساعة).",
    },
    "chat.linkCards.workspace": {
      label: "بطاقات روابط مساحة العمل",
      description: "يعرض في الدردشة روابط ملفات مساحة العمل ومواردها التي تم التعرّف عليها كبطاقات بعد التحقق من الأذونات.",
    },
    "chat.readReceipts": {
      label: "إيصالات القراءة",
      description: "يمكن لكل شخص اختيار إرسال إيصالات القراءة من عدمه، أو يمكنك فرض تفعيلها أو إيقافها على مستوى المؤسسة.",
      options: { "personal": "حسب اختيار كل شخص", "on": "مفعّلة دائمًا", "off": "متوقفة دائمًا" },
    },
    "chat.linkPreviews.outside": {
      label: "معاينات الروابط الخارجية",
      description: "يجلب الخادم للمرسل بطاقة معاينة روابط https الخارجية ويحفظ الصور في مخزن الكائنات بمساحة العمل، فلا يتصل القرّاء بالمواقع الخارجية مباشرةً أبدًا.",
    },
    "chat.linkPreviews.withGuests": {
      label: "معاينات الروابط الخارجية في المحادثات مع الضيوف",
      description: "عند الإيقاف لا تُنشأ معاينات للروابط الخارجية في المحادثات التي تضم ضيوفًا أو أعضاء خارجيين.",
    },
    "chat.linkPreviews.blockedDomains": {
      label: "النطاقات المحظورة لمعاينات الروابط",
      description: "النطاقات ونطاقاتها الفرعية التي لا يجلب منها خادم الدردشة معاينات للروابط الخارجية مطلقًا.",
    },
    "chat.linkPreviews.allowedDomains": {
      label: "النطاقات المسموح بها لمعاينات الروابط",
      description: "قائمة اختيارية بالنطاقات المسموح بها لمعاينات الروابط الخارجية. اتركها فارغة للسماح بجميع نطاقات https العامة غير المحظورة.",
    },
    "chat.screenshots.enabled": {
      label: "لقطات الشاشة من مربع الكتابة",
      description: "يتيح التقاط صورة لعلامة تبويب أو نافذة أو شاشة من مربع الكتابة وقصّها وإضافة ملاحظات إليها ثم إرفاقها بالرسالة. تُحفظ في Drive المرسِل مثل الصور الملصقة. مفعّل افتراضيًا. هذا الزر مألوف في تطبيقات دردشة أخرى ولا يتوفر في Google Chat.",
    },
    "chat.screenRecording.enabled": {
      label: "تسجيل الشاشة من مربع الكتابة",
      description: "يتيح تسجيل علامة تبويب أو نافذة أو شاشة مع إمكانية تسجيل صوتك وإضافة الفيديو إلى الرسالة. غير متاح أثناء المكالمة، إذ يُخطِر تسجيل الاجتماع جميع المشاركين. مفعّل افتراضيًا.",
    },
    "chat.screenRecording.maxSeconds": {
      label: "أقصى مدة لتسجيل الشاشة (بالثواني)",
      description: "أقصى مدة للتسجيل من مربع الكتابة بين 10 و1800 ثانية. المدة الافتراضية 180 ثانية، أي 3 دقائق كما في Google Chat، والحد الأعلى 30 دقيقة كما في مسجّل شاشة Google Vids.",
    },
    "chat.videoMessages.enabled": {
      label: "رسائل الفيديو",
      description: "يضيف رسائل الفيديو إلى قائمة التسجيل. يمكن للأعضاء التسجيل بالكاميرا والميكروفون ثم المشاهدة وإعادة التسجيل أو الإرسال. يُحفظ الفيديو في Drive المرسِل مثل الملفات الأخرى المرفوعة. مفعّل افتراضيًا كما في Google Chat.",
    },
    "chat.videoMessage.maxSeconds": {
      label: "أقصى مدة لرسالة الفيديو (بالثواني)",
      description: "أقصى مدة لرسالة الفيديو بين 10 و180 ثانية. المدة الافتراضية والحد الأعلى 3 دقائق كما في Google Chat.",
    },
    "chat.linkPreviews.cacheMinutes": {
      label: "مدة التخزين المؤقت لمعاينات الروابط الخارجية (بالدقائق)",
      description: "عدد الدقائق التي تحتفظ فيها كل مؤسسة مؤقتًا بمعاينات الروابط الخارجية المجلوبة. تعطّل القيمة 0 التخزين المؤقت، والمدة التلقائية 60 دقيقة.",
    },
    "chat.linkPreviews.personal": {
      label: "معاينة الروابط الخارجية التي أرسلها",
      description: "عند إيقاف هذا التفضيل الشخصي، تبقى روابط https الخارجية التي ترسلها روابط عادية بلا بطاقة معاينة.",
    },
    "chat.notificationPauseMinutes": {
      label: "مدد وضع «عدم الإزعاج» في الدردشة",
      description: "مدد محددة مسبقًا بالدقائق لإيقاف جميع إشعارات الدردشة مؤقتًا.",
    },
    "chat.quickReactions": {
      label: "التفاعلات السريعة",
      description: "عند تمرير المؤشر فوق الرسالة يعرض شريط الأدوات آخر 3 رموز تعبيرية استُخدمت ويملأ الأماكن المتبقية برموز تلقائية.",
    },
    "chat.matrix.jwtKey": {
      label: "مفتاح خادم المراسلة",
      description: "مفتاح [global.jwt] الذي يستخدمه خادم المراسلة للتحقق من تسجيل الدخول إلى مساحة العمل. لا يحتاج المستخدمون إلى تسجيل الدخول إلى هذا الخادم مباشرة.",
    },
    "chat.matrix.jwtIssuer": {
      label: "جهة إصدار بيانات الدخول",
      description: "جهة الإصدار التي يتوقعها خادم المراسلة في بيانات دخول مساحة العمل، وتقابل issuer في [global.jwt].",
    },
    "chat.matrix.jwtAudience": {
      label: "الجهة المستهدفة ببيانات الدخول",
      description: "الجهة المستهدفة التي يتوقعها خادم المراسلة في بيانات دخول مساحة العمل، وتقابل audience في [global.jwt].",
    },
    "chat.guests.allowed": {
      label: "وصول الضيوف إلى الدردشة",
      description: "مفعّل افتراضيًا. عند إيقافه يفقد جميع الضيوف الوصول إلى الدردشة فورًا ويحتفظ الأعضاء بمحادثاتهم. وهذا هو الإعداد التلقائي للمحادثات الخارجية في Google Workspace أيضًا.",
    },
    "chat.guests.whoMayAdd": {
      label: "من يمكنه إضافة الضيوف",
      description: "في المساحات التي تسمح بالضيوف، يمكنك منع إضافتهم أو السماح للمديرين فقط أو لجميع الأعضاء بإضافتهم. يُسمح لجميع الأعضاء بذلك افتراضيًا.",
      options: { "none": "لا أحد", "managers": "المديرون فقط", "members": "جميع الأعضاء" },
    },
    "chat.guests.domains": {
      label: "نطاقات الضيوف",
      description: "نطاقات البريد الإلكتروني للضيوف الذين يمكن إضافتهم، مثل partner.example. اترك الحقل فارغًا للسماح بكل نطاقات الضيوف المقبولة لدى المؤسسة.",
    },
    "chat.guests.directMessages": {
      label: "بدء الضيوف محادثات مباشرة",
      description: "يسمح للضيوف ببدء محادثة مباشرة مع عضو في المؤسسة.",
    },
    "chat.guests.createSpaces": {
      label: "إنشاء الضيوف للمساحات",
      description: "يسمح للضيوف بإنشاء مساحاتهم الخاصة. معطّل افتراضيًا.",
    },
    "chat.guests.fileRole": {
      label: "الحد الأقصى لأذونات الضيوف على الملفات المشتركة",
      description: "أعلى مستوى وصول يحصل عليه الضيوف عند مشاركة ملف مع المحادثة التي يشاركون فيها.",
      options: { "viewer": "مشاهد", "commenter": "معلّق", "editor": "محرّر" },
    },
    "chat.history.mode": {
      label: "سجل الرسائل للأعضاء الجدد",
      description: "نطاق الرسائل السابقة المتاحة للأعضاء الجدد في محادثة جماعية أو مساحة. تظهر كل الرسائل افتراضيًا. يمكن لمن يضيف العضو تغيير النطاق إن لم يكن الإعداد مقفلًا.",
      options: { "none": "عدم العرض", "last": "الرسائل الأخيرة", "all": "كل الرسائل" },
    },
    "chat.history.count": {
      label: "عدد الرسائل السابقة للأعضاء الجدد",
      description: "عدد الرسائل التي تظهر افتراضيًا للأعضاء الجدد عند اختيار «الرسائل الأخيرة».",
    },
    "chat.history.maxCount": {
      label: "أقصى عدد للرسائل السابقة للأعضاء الجدد",
      description: "أقصى عدد من الرسائل يمكن عرضه للأعضاء الجدد عند اختيار «الرسائل الأخيرة».",
    },
    "chat.history.locked": {
      label: "قفل إعدادات السجل للأعضاء الجدد",
      description: "عند التفعيل يجب الالتزام بالنطاق المحدد هنا عند إضافة أعضاء ولا يمكن اختيار نطاق آخر.",
    },
    "chat.history.guestMode": {
      label: "سجل الرسائل للضيوف",
      description: "نطاق الرسائل السابقة التي يمكن للضيوف عرضها بعد الانضمام إلى مساحة. لا تظهر الرسائل السابقة افتراضيًا.",
      options: { "none": "عدم العرض", "last": "الرسائل الأخيرة", "all": "كل الرسائل" },
    },
    "chat.history.guestCount": {
      label: "عدد الرسائل السابقة للضيوف",
      description: "عدد الرسائل التي تظهر افتراضيًا للضيوف عند اختيار «الرسائل الأخيرة».",
    },
    "chat.history.guestMaxCount": {
      label: "أقصى عدد للرسائل السابقة للضيوف",
      description: "أقصى عدد من الرسائل السابقة يمكن عرضه للضيف عند إضافته.",
    },
    "chat.history.guestLocked": {
      label: "قفل إعدادات السجل للضيوف",
      description: "عند التفعيل يجب الالتزام بالنطاق المحدد هنا عند إضافة ضيوف ولا يمكن اختيار نطاق آخر.",
    },
    "chat.retention.directDays": {
      label: "مدة الاحتفاظ بالرسائل المباشرة والجماعية بالأيام",
      description: "تُحذف الرسائل لدى الجميع عند انتهاء المدة. اضبط القيمة على 0 للاحتفاظ بها دائمًا. وهذا هو السلوك التلقائي في Google Workspace أيضًا.",
    },
    "chat.retention.spaceDays": {
      label: "مدة الاحتفاظ برسائل المساحات بالأيام",
      description: "تُحذف رسائل المساحات لدى الجميع عند انتهاء المدة. اضبط القيمة على 0 للاحتفاظ بها دائمًا. وهذا هو السلوك التلقائي في Google Workspace أيضًا.",
    },
    "chat.messages.perMinute": {
      label: "عدد الرسائل في الدقيقة",
      description: "عدد الرسائل التي يمكن للشخص إرسالها في الدقيقة. القيمة الافتراضية 60. وهذا يطابق حدّ عمليات الكتابة في الدقيقة لكل مساحة في Google Chat API.",
    },
    "chat.forward.outsideScope": {
      label: "المحادثات التي تسمح بإعادة التوجيه للخارج",
      description: "اسمح بإعادة التوجيه للخارج من جميع المحادثات أو فقط من المجموعات والمساحات المرتبطة صراحةً بالأقسام المحددة، أو امنعها تمامًا.",
      options: { "none": "منع إعادة التوجيه", "groups": "محادثات الأقسام المحددة", "all": "جميع المحادثات" },
    },
    "chat.forward.allowedDepartments": {
      label: "الأقسام المسموح لها بإعادة التوجيه للخارج",
      description: "أدخل معرّفات مجموعات المؤسسة. في وضع الأقسام المحددة لا يُسمح بإعادة التوجيه للخارج إلا من المحادثات المرتبطة صراحةً بهذه المجموعات. تمنع القائمة الفارغة الجميع.",
    },
    "chat.forward.roomsWithGuests": {
      label: "السماح بإعادة التوجيه للخارج من محادثات تضم ضيوفًا",
      description: "عند الإيقاف، لا يستطيع حتى الأعضاء إعادة التوجيه للخارج من محادثة تضم ضيوفًا حاليًا. لا يُسمح للضيوف أبدًا بإعادة التوجيه للخارج.",
    },
    "chat.forward.allowedDestinations": {
      label: "الوجهات الخارجية المسموح بها لكل محادثة",
      description: "كل إدخال مصفوفة JSON تضم سلسلتين نصيتين لمعرّف المصدر ومعرّف الوجهة. تمنع القائمة الفارغة كل الوجهات. تشير النجمة * إلى كل وجهة مُعدّة تسمح بها سياسة جمهورها.",
    },
    "chat.forward.copyTargets": {
      label: "الوجهات الخارجية المسموح لها باستلام نسخ الملفات",
      description: "أدخل معرّفات وجهات مساحة العمل المسموح بها أو * لكل الوجهات المُعَدّة. إذا كانت القائمة فارغة فلن يُعاد توجيه سوى روابط Drive المحمية.",
    },
    "chat.forward.maxCopyBytes": {
      label: "أقصى حجم لنسخة ملف مُعاد توجيهها بالبايت",
      description: "تسمح القيمة الموجبة بإعادة توجيه نسخ الملفات ضمن الحد إلى الوجهات المحددة. عند ضبط 0 تُعاد توجيه الروابط فقط.",
    },
    "chat.voiceMessages": {
      label: "الرسائل الصوتية",
      description: "يسمح بإرسال الرسائل الصوتية. يُحفظ التسجيل مع الرسالة. عند اختيار نموذج صوتي لخدمة chat.voiceMessage يصبح النص المفرّغ متن الرسالة. يُضبط الإدخال الصوتي في chat.voice بشكل منفصل. مفعّل افتراضيًا.",
    },
    "chat.agents.managedMode": {
      label: "الوضع المُدار لوكلاء المساحات",
      description: "يتيح للمديرين تفعيل الوضع المُدار ليردّ الوكيل وينفّذ مهامه حتى دون الإشارة إليه. عند الإيقاف يجب أن يشير إليه أحد الأعضاء أولًا.",
    },
    "chat.agents.waitSeconds": {
      label: "مدة الانتظار قبل ردّ الوكيل تلقائيًا (بالثواني)",
      description: "في الوضع المُدار ينتظر الوكيل إجابات الأعضاء قبل أن يردّ من تلقاء نفسه.",
    },
    "chat.agents.perHour": {
      label: "حدّ رسائل الوكيل التلقائية في الساعة",
      description: "عدد الرسائل التي يمكن للوكيل إرسالها في الساعة في المساحة نفسها دون الإشارة إليه. عند بلوغ الحد تتوقف الرسائل التلقائية ويُخطَر المديرون ومن عيّن الوكيل.",
    },
    "chat.agents.perDay": {
      label: "حدّ رسائل الوكيل التلقائية في اليوم",
      description: "عدد الرسائل التي يمكن للوكيل إرسالها في اليوم في المساحة نفسها دون الإشارة إليه.",
    },
    "chat.agents.perThread": {
      label: "حدّ ردود الوكيل التلقائية في كل سلسلة",
      description: "عدد المرات التي يمكن فيها للوكيل الردّ تلقائيًا في السلسلة نفسها قبل أن يكتب شخص فيها مجددًا.",
    },
    "chat.agents.digestTime": {
      label: "وقت إنشاء ملخّص المساحة",
      description: "أدخل وقت إنشاء الملخّص اليومي أو الأسبوعي بتنسيق HH:MM حسب المنطقة الزمنية للمؤسسة.",
    },
    "chat.agents.digestWeekday": {
      label: "يوم إنشاء ملخّص المساحة الأسبوعي",
      description: "يمثّل 1 يوم الاثنين و7 يوم الأحد. الإعداد الافتراضي هو أول يوم عمل في الأسبوع.",
    },
    "chat.agents.quietDays": {
      label: "أيام غياب الردود قبل إغلاق السلسلة",
      description: "بعد هذا العدد من الأيام المتتالية دون ردّ تُعدّ السلسلة الطويلة مغلقة وينشر الوكيل في الوضع المُدار خلاصتها.",
    },
    "chat.agents.quietReplies": {
      label: "عدد الردود اللازم لإغلاق السلسلة تلقائيًا",
      description: "لا تُغلق السلسلة تلقائيًا بعد فترة طويلة من الصمت إلا إذا بلغ عدد ردودها هذا الحد.",
    },
    "chat.agents.todoWeeklyTime": {
      label: "وقت نشر قائمة مهام المساحة الأسبوعية",
      description: "أدخل وقت نشر الوكيل للقائمة الأسبوعية بالمهام غير المكتملة بتنسيق HH:MM حسب المنطقة الزمنية للمؤسسة.",
    },
    "chat.agents.todoWeeklyWeekday": {
      label: "يوم نشر قائمة مهام المساحة الأسبوعية",
      description: "يمثّل 1 يوم الاثنين و7 يوم الأحد. الإعداد الافتراضي هو أول يوم عمل في الأسبوع.",
    },
    "chat.agents.todoDueDayTime": {
      label: "وقت التذكير في يوم استحقاق المهمة",
      description: "لمهام المساحة المحدّد لها تاريخ فقط، أدخل وقت التذكير في ذلك اليوم بتنسيق HH:MM حسب المنطقة الزمنية للمؤسسة.",
    },
    "chat.notifications.text": {
      label: "عرض نص الرسالة في الإشعارات",
      description: "عند الإيقاف يظهر المرسل والمحادثة فقط. لا تتضمن الإشعارات الفورية على الهاتف نص الرسالة في أي حال.",
    },
  },
  "fa-IR": {
    "chat.agents.allowed": {
      label: "عامل‌های فضاها",
      description: "مدیران فضا می‌توانند عامل اختصاصی، شخصی یا عامل مجاز سازمان را تعیین کنند. خاموش کردن این گزینه عامل‌های موجود را با حفظ تنظیماتشان موقتاً متوقف می‌کند.",
    },
    "chat.provider": {
      label: "سامانهٔ ذخیره‌سازی گپ",
      description: "محل ذخیرهٔ پیام‌ها و صداهای ضبط‌شدهٔ گپ را انتخاب کنید. حالت auto (پیش‌فرض) در صورت تنظیم chat.matrix.url از Matrix و در غیر این صورت از پایگاه دادهٔ داخلی فضای کاری (SQLite/PostgreSQL) استفاده می‌کند. حالت builtin همیشه از پایگاه دادهٔ داخلی استفاده می‌کند. حالت matrix به سرور اصلی Matrix (Tuwunel) نیاز دارد. حالت none گپ را برای این سازمان غیرفعال می‌کند.",
      options: { "auto": "انتخاب خودکار", "builtin": "پایگاه دادهٔ داخلی", "matrix": "Matrix", "none": "غیرفعال کردن گپ" },
    },
    "chat.matrix.url": {
      label: "سرور اصلی Matrix (اختیاری)",
      description: "نشانی سرور اصلی Matrix (Tuwunel) سازمان که فقط از سرور فضای کاری در دسترس است. برای استفاده از گپ داخلی، این قسمت را خالی بگذارید. اگر chat.matrix.jwtKey را هم تنظیم کنید، Matrix جایگزین گپ داخلی این سازمان می‌شود.",
    },
    "chat.agents.inactiveDays": {
      label: "تعداد روزها تا غیرفعال شمردن عضو فضا",
      description: "اگر عضوی بیش از این مدت نه پیامی بخواند و نه بنویسد، عامل به مدیران پیشنهاد بررسی می‌دهد. مقدار پیش‌فرض 90 روز است. عامل خودش هیچ عضوی را حذف نمی‌کند.",
    },
    "chat.agents.welcomeBatchSeconds": {
      label: "بازهٔ تجمیع پیام‌های خوشامدگویی عامل (ثانیه)",
      description: "اعضایی که در این بازه به یک فضا می‌پیوندند، یک پیام خوشامدگویی مشترک شامل قوانین فضا دریافت می‌کنند. مقدار پیش‌فرض 600 ثانیه (10 دقیقه) است.",
    },
    "chat.historyDefault": {
      label: "تنظیم پیش‌فرض سابقهٔ گفتگو",
      description: "تعیین می‌کند که سابقه در فضاها و گفتگوهای جدید به‌طور پیش‌فرض روشن باشد یا خاموش.",
      options: { "on": "روشن", "off": "خاموش" },
    },
    "chat.historyDefaultLocked": {
      label: "قفل تنظیم سابقهٔ گفتگو",
      description: "با روشن بودن قفل، اعضا و مدیران فضاها نمی‌توانند سابقهٔ هر گفتگو را جداگانه روشن یا خاموش کنند.",
    },
    "chat.historyToggleAllowedBy": {
      label: "افراد مجاز به تغییر تنظیم سابقهٔ گفتگو",
      description: "وقتی تنظیم قفل نیست، با participants مدیران فضاها، شرکت‌کنندگان غیرمهمان در گفتگوهای مستقیم یا گروهی و مدیران سازمان می‌توانند سابقهٔ هر گفتگو را روشن یا خاموش کنند. با managers این مجوز به مدیران فضاها و سازمان و با admins فقط به مدیران سازمان داده می‌شود.",
      options: { "participants": "شرکت‌کنندگان", "managers": "مدیران فضاها و سازمان", "admins": "مدیران سازمان" },
    },
    "chat.historyOffExpiryHours": {
      label: "مدت اعتبار پیام‌ها با سابقهٔ خاموش (ساعت)",
      description: "تعداد ساعت تا انقضای خودکار پیام‌های عادی ارسال‌شده هنگام خاموش بودن سابقه. از 1 تا 168، با پیش‌فرض 24 مانند Google Chat.",
    },
    "chat.messageExpiryDays": {
      label: "انقضای خودکار پیام‌های سازمان (روز)",
      description: "تعداد روز تا انقضای خودکار پیام‌های گپ سازمان طبق خط‌مشی نگهداری. مقدار 0 انقضای خودکار را غیرفعال می‌کند. دستورهای حفظ قانونی و قواعد نگهداری معتبر همواره از حذف پیام‌ها جلوگیری می‌کنند.",
    },
    "chat.emojiUploads": {
      label: "اجازهٔ بارگذاری شکلک به اعضا",
      description: "اعضا می‌توانند برای گپ سازمان شکلک سفارشی بارگذاری کنند. مدیران همیشه این امکان را دارند.",
    },
    "chat.emojiReview": {
      label: "بررسی شکلک‌های بارگذاری‌شده توسط اعضا",
      description: "شکلک‌های جدیدی که اعضا بارگذاری می‌کنند پیش از استفاده در پیام‌ها و واکنش‌ها به تأیید مدیر نیاز دارند.",
    },
    "chat.autoAcceptInvitations": {
      label: "پذیرش خودکار دعوت‌های گپ",
      description: "با فعال بودن این گزینه، اعضای دعوت‌شدهٔ سازمان خودکار به فضاهای داخلی و گفتگوهای مستقیم می‌پیوندند. در غیر این صورت، دعوت‌ها تا زمان پذیرش یا رد در صف می‌مانند.",
    },
    "chat.externalMessaging": {
      label: "خط‌مشی پیام‌رسانی بیرونی",
      description: "گفتگوهای مستقیم و گروهی با مهمانان بیرونی را کنترل می‌کند. off همه را مسدود می‌کند، trusted_domains فقط به مهمانان دامنه‌های شرکای مورداعتماد و anyone به همهٔ مهمانان پذیرفته‌شده اجازه می‌دهد.",
      options: { "off": "خاموش", "trusted_domains": "فقط دامنه‌های مورداعتماد", "anyone": "همه" },
    },
    "chat.externalSpaces": {
      label: "خط‌مشی فضاهای بیرونی",
      description: "گزینهٔ off ایجاد فضای بیرونی و افزودن عضو بیرونی را ممنوع می‌کند. trusted_domains فقط به مهمانان دامنه‌های شرکای مورداعتماد و anyone به همهٔ مهمانان پذیرفته‌شده اجازه می‌دهد.",
      options: { "off": "خاموش", "trusted_domains": "فقط دامنه‌های مورداعتماد", "anyone": "همه" },
    },
    "chat.fileSharing": {
      label: "اشتراک‌گذاری فایل در گفتگوها",
      description: "پیوست، بارگذاری و اعطای دسترسی به فایل‌های درایو در گپ را کنترل می‌کند. all در همهٔ گفتگوها اجازه می‌دهد، internal_only گفتگوهای دارای عضو بیرونی را مستثنا می‌کند و off اشتراک‌گذاری فایل را کاملاً غیرفعال می‌کند.",
      options: { "off": "خاموش", "internal_only": "فقط گفتگوهای داخلی", "all": "همهٔ گفتگوها" },
    },
    "chat.externalFileSharing": {
      label: "اجازهٔ اشتراک‌گذاری فایل در گفتگوهای بیرونی",
      description: "در صورت غیرفعال بودن، در گفتگوهای دارای عضو بیرونی یا باز به روی مهمانان نمی‌توان فایل پیوست یا بارگذاری کرد یا به آن دسترسی داد.",
    },
    "chat.thirdPartyApps": {
      label: "برنامه‌های شخص ثالث گپ",
      description: "برنامه‌ها و رابط‌های شخص ثالث در فضاها و گفتگوها. allowed برنامه‌های تأییدشده طبق identity.appAccess و trusted_only فقط برنامه‌های مورداعتماد مدیر را مجاز می‌کند و off همه را غیرفعال می‌کند.",
      options: { "off": "خاموش", "trusted_only": "فقط برنامه‌های مورداعتماد", "allowed": "مجاز" },
    },
    "chat.thirdPartyApps.allowlist": {
      label: "برنامه‌های شخص ثالث مورداعتماد گپ",
      description: "فهرست شناسهٔ رابط‌ها و برنامه‌های شخص ثالث که هنگام تنظیم chat.thirdPartyApps روی trusted_only به‌صراحت در گپ مجازند.",
    },
    "chat.messageTakeBack": {
      label: "روش پس گرفتن پیام",
      description: "با remove (پیش‌فرض) فرستنده هر زمان می‌تواند پیام را حذف کند. با recall فقط در مهلت تعیین‌شده می‌تواند پیام را پس بگیرد و اعلان آن باقی می‌ماند.",
      options: { "remove": "حذف پیام", "recall": "پس گرفتن در مهلت معین" },
    },
    "chat.recallWindowMinutes": {
      label: "مهلت پس گرفتن پیام (دقیقه)",
      description: "مهلت فرستنده برای پس گرفتن پیام پس از ارسال در حالت پس گرفتن. از 2 تا 10080 دقیقه، با پیش‌فرض 1440 دقیقه (24 ساعت).",
    },
    "chat.recallReedit": {
      label: "اجازهٔ ویرایش دوباره پس از پس گرفتن",
      description: "فرستنده می‌تواند تا مدت کوتاهی پس از پس گرفتن پیام متنی، متن اصلی را برای ویرایش به کادر نوشتن برگرداند.",
    },
    "chat.recallReeditMinutes": {
      label: "مهلت ویرایش دوباره پس از پس گرفتن (دقیقه)",
      description: "مدتی که برنامه پس از پس گرفتن پیام امکان ویرایش دوبارهٔ متن را می‌دهد. از 1 تا 60 دقیقه، با پیش‌فرض 5 دقیقه.",
    },
    "chat.messageEditEnabled": {
      label: "اجازهٔ ویرایش پیام‌های ارسالی به فرستنده",
      description: "اجازه می‌دهد فرستنده پیام‌های عادی خود را پس از ارسال ویرایش کند. به‌طور پیش‌فرض روشن است.",
    },
    "chat.messageEditWindowMinutes": {
      label: "مهلت ویرایش پیام (دقیقه)",
      description: "مهلت ویرایش پیام عادی خود پس از ارسال. مقدار 0 یعنی بدون محدودیت و حداکثر زمان 10080 دقیقه (7 روز) است.",
    },
    "chat.messageDeleteEnabled": {
      label: "اجازهٔ حذف پیام‌های ارسالی به فرستنده",
      description: "فرستنده می‌تواند پیام‌های عادی خود را پس از ارسال حذف کند. به‌طور پیش‌فرض روشن است. مدیران فضاها و سازمان محدودیت زمانی ندارند.",
    },
    "chat.messageDeleteWindowMinutes": {
      label: "مهلت حذف پیام (دقیقه)",
      description: "مهلت حذف پیام عادی خود پس از ارسال. مقدار 0 یعنی بدون محدودیت و حداکثر زمان 10080 دقیقه (7 روز) است. مدیران فضاها و سازمان محدودیت زمانی ندارند.",
    },
    "chat.ephemeral.enabled": {
      label: "گفتگوهای موقت",
      description: "اعضا می‌توانند جدا از پیام‌های مستقیم معمولی، گفتگوی موقت دونفره با متن ساده آغاز کنند. به‌طور پیش‌فرض خاموش است.",
    },
    "chat.ephemeral.minReadSeconds": {
      label: "حداقل زمان تا حذف پس از خواندن (ثانیه)",
      description: "کمترین زمان مجاز تا حذف خودکار پس از خواندن در گفتگوهای موقت. از 5 تا 604800 ثانیه، با پیش‌فرض 5 ثانیه.",
    },
    "chat.ephemeral.maxReadSeconds": {
      label: "حداکثر زمان تا حذف پس از خواندن (ثانیه)",
      description: "بیشترین زمان مجاز تا حذف خودکار پس از خواندن در گفتگوهای موقت. از 5 تا 2592000 ثانیه، با پیش‌فرض 604800 ثانیه (7 روز).",
    },
    "chat.ephemeral.defaultReadSeconds": {
      label: "زمان پیش‌فرض تا حذف پس از خواندن (ثانیه)",
      description: "زمان پیشنهادی تا حذف خودکار پس از خواندن هنگام آغاز گفتگوی موقت. از 5 تا 2592000 ثانیه، با پیش‌فرض 30 ثانیه.",
    },
    "chat.ephemeral.minUnreadSeconds": {
      label: "حداقل مدت نگهداری پیام‌های خوانده‌نشده (ثانیه)",
      description: "کمترین مدت مجاز نگهداری پیام‌های خوانده‌نشده در گفتگوهای موقت. از 60 تا 2592000 ثانیه، با پیش‌فرض 300 ثانیه (5 دقیقه).",
    },
    "chat.ephemeral.maxUnreadSeconds": {
      label: "حداکثر مدت نگهداری پیام‌های خوانده‌نشده (ثانیه)",
      description: "بیشترین مدت مجاز نگهداری پیام‌های خوانده‌نشده در گفتگوهای موقت. از 60 تا 2592000 ثانیه، با پیش‌فرض 604800 ثانیه (7 روز).",
    },
    "chat.ephemeral.defaultUnreadSeconds": {
      label: "مدت پیش‌فرض نگهداری پیام‌های خوانده‌نشده (ثانیه)",
      description: "مدت پیشنهادی نگهداری پیام‌های خوانده‌نشده هنگام آغاز گفتگوی موقت. از 60 تا 2592000 ثانیه، با پیش‌فرض 86400 ثانیه (24 ساعت).",
    },
    "chat.linkCards.workspace": {
      label: "کارت‌های پیوند فضای کاری",
      description: "پیوندهای شناسایی‌شدهٔ فایل‌ها و منابع فضای کاری را پس از بررسی مجوزها به‌شکل کارت در گپ نمایش می‌دهد.",
    },
    "chat.readReceipts": {
      label: "رسید خواندن",
      description: "هر فرد می‌تواند دربارهٔ ارسال رسید خواندن تصمیم بگیرد، یا می‌توانید این قابلیت را برای کل سازمان همیشه روشن یا خاموش نگه دارید.",
      options: { "personal": "به انتخاب هر فرد", "on": "همیشه روشن", "off": "همیشه خاموش" },
    },
    "chat.linkPreviews.outside": {
      label: "پیش‌نمایش پیوندهای بیرونی",
      description: "سرور برای فرستنده کارت پیش‌نمایش پیوندهای https بیرونی را دریافت و تصویرها را در فضای ذخیره‌سازی اشیای فضای کاری نگهداری می‌کند تا خوانندگان هرگز به‌طور مستقیم به سایت‌های بیرونی متصل نشوند.",
    },
    "chat.linkPreviews.withGuests": {
      label: "پیش‌نمایش پیوندهای بیرونی در گفتگوهای دارای مهمان",
      description: "در صورت غیرفعال بودن، در گفتگوهای دارای مهمان یا عضو بیرونی برای پیوندهای بیرونی پیش‌نمایش ساخته نمی‌شود.",
    },
    "chat.linkPreviews.blockedDomains": {
      label: "دامنه‌های مسدود برای پیش‌نمایش پیوند",
      description: "دامنه‌ها و زیردامنه‌هایی که سرور گپ هرگز پیش‌نمایش پیوندهای بیرونی را از آن‌ها دریافت نمی‌کند.",
    },
    "chat.linkPreviews.allowedDomains": {
      label: "دامنه‌های مجاز برای پیش‌نمایش پیوند",
      description: "فهرست اختیاری دامنه‌های مجاز برای پیش‌نمایش پیوندهای بیرونی. اگر خالی باشد، همهٔ دامنه‌های عمومی https که مسدود نیستند مجازند.",
    },
    "chat.screenshots.enabled": {
      label: "عکس از صفحه در کادر نوشتن پیام",
      description: "در کادر پیام می‌توان از برگه، پنجره یا صفحه عکس گرفت، آن را برش زد و نشانه‌گذاری کرد و به پیام افزود. تصویر مانند عکس‌های جای‌گذاری‌شده در درایو فرستنده ذخیره می‌شود. به‌طور پیش‌فرض روشن است. این دکمه در دیگر برنامه‌های گپ آشناست و در Google Chat وجود ندارد.",
    },
    "chat.screenRecording.enabled": {
      label: "ضبط صفحه در کادر نوشتن پیام",
      description: "ضبط برگه، پنجره یا صفحه همراه با صدای اختیاری و افزودن ویدیو به پیام را ممکن می‌کند. حین تماس در دسترس نیست. ضبط جلسه به همهٔ شرکت‌کنندگان اطلاع می‌دهد. به‌طور پیش‌فرض روشن است.",
    },
    "chat.screenRecording.maxSeconds": {
      label: "حداکثر مدت ضبط صفحه (ثانیه)",
      description: "حداکثر زمان ضبط در کادر پیام بین 10 تا 1800 ثانیه است. مقدار پیش‌فرض 180 ثانیه معادل 3 دقیقه در Google Chat و سقف آن 30 دقیقه مانند ضبط صفحه در Google Vids است.",
    },
    "chat.videoMessages.enabled": {
      label: "پیام‌های ویدیویی",
      description: "پیام ویدیویی را به منوی ضبط اضافه می‌کند. اعضا می‌توانند با دوربین و میکروفون ضبط کنند، ویدیو را ببینند و دوباره ضبط یا ارسال کنند. ویدیو مانند دیگر فایل‌های بارگذاری‌شده در درایو فرستنده ذخیره می‌شود. مانند Google Chat به‌طور پیش‌فرض روشن است.",
    },
    "chat.videoMessage.maxSeconds": {
      label: "حداکثر مدت پیام ویدیویی (ثانیه)",
      description: "حداکثر زمان پیام ویدیویی را بین 10 تا 180 ثانیه تنظیم کنید. مقدار پیش‌فرض و سقف آن مانند Google Chat برابر با 3 دقیقه است.",
    },
    "chat.linkPreviews.cacheMinutes": {
      label: "مدت نگهداری پیش‌نمایش پیوندهای بیرونی در حافظهٔ نهان (دقیقه)",
      description: "مدتی که هر سازمان پیش‌نمایش دریافتی پیوندهای بیرونی را در حافظهٔ نهان نگه می‌دارد. مقدار 0 ذخیره‌سازی را غیرفعال می‌کند و پیش‌فرض 60 دقیقه است.",
    },
    "chat.linkPreviews.personal": {
      label: "پیش‌نمایش پیوندهای بیرونی که می‌فرستم",
      description: "اگر این تنظیم شخصی را خاموش کنید، پیوندهای https بیرونی که می‌فرستید به‌صورت پیوند عادی و بدون کارت پیش‌نمایش می‌مانند.",
    },
    "chat.notificationPauseMinutes": {
      label: "مدت‌های حالت «مزاحم نشوید» در گپ",
      description: "مدت‌های ازپیش‌تعیین‌شده به دقیقه برای توقف موقت همهٔ اعلان‌های گپ.",
    },
    "chat.quickReactions": {
      label: "واکنش‌های سریع",
      description: "با بردن نشانگر روی پیام، نوار ابزار 3 شکلک آخر استفاده‌شده را نشان می‌دهد و جاهای خالی را با شکلک‌های پیش‌فرض پر می‌کند.",
    },
    "chat.matrix.jwtKey": {
      label: "کلید سرور پیام",
      description: "کلید [global.jwt] که سرور پیام برای تأیید ورود به فضای کاری استفاده می‌کند. کاربران نیازی به ورود مستقیم به سرور پیام ندارند.",
    },
    "chat.matrix.jwtIssuer": {
      label: "صادرکنندهٔ اعتبارنامهٔ ورود",
      description: "صادرکننده‌ای که سرور پیام در اعتبارنامهٔ ورود به فضای کاری انتظار دارد. معادل issuer در [global.jwt] است.",
    },
    "chat.matrix.jwtAudience": {
      label: "مخاطب اعتبارنامهٔ ورود",
      description: "مخاطبی که سرور پیام در اعتبارنامهٔ ورود به فضای کاری انتظار دارد. معادل audience در [global.jwt] است.",
    },
    "chat.guests.allowed": {
      label: "دسترسی مهمانان به گپ",
      description: "به‌طور پیش‌فرض روشن است. با خاموش کردن آن، همهٔ مهمانان فوراً دسترسی به گپ را از دست می‌دهند و گفتگوهای اعضا حفظ می‌شود. این تنظیم پیش‌فرض گفت‌وگوی خارجی در Google Workspace نیز هست.",
    },
    "chat.guests.whoMayAdd": {
      label: "چه کسانی می‌توانند مهمان اضافه کنند",
      description: "در فضاهایی که مهمان می‌پذیرند، می‌توانید افزودن مهمان را ممنوع کنید یا به مدیران یا همهٔ اعضا اجازه دهید. به‌طور پیش‌فرض همهٔ اعضا مجازند.",
      options: { "none": "هیچ‌کس", "managers": "فقط مدیران", "members": "همهٔ اعضا" },
    },
    "chat.guests.domains": {
      label: "دامنه‌های مهمانان",
      description: "دامنه‌های ایمیل مهمانانی که می‌توان افزود، مانند partner.example. اگر خالی بماند همهٔ دامنه‌های مهمانان مورد تأیید سازمان مجاز خواهند بود.",
    },
    "chat.guests.directMessages": {
      label: "شروع گفتگوی مستقیم توسط مهمانان",
      description: "به مهمانان اجازه می‌دهد گفتگوی مستقیمی با یکی از اعضای سازمان آغاز کنند.",
    },
    "chat.guests.createSpaces": {
      label: "ایجاد فضا توسط مهمانان",
      description: "به مهمانان اجازه می‌دهد فضای خود را ایجاد کنند. به‌طور پیش‌فرض خاموش است.",
    },
    "chat.guests.fileRole": {
      label: "بالاترین مجوز مهمانان برای فایل‌های مشترک",
      description: "بالاترین سطح دسترسی مهمانان هنگام اشتراک‌گذاری فایل با گفتگویی که در آن شرکت دارند.",
      options: { "viewer": "بیننده", "commenter": "نظر‌دهنده", "editor": "ویرایشگر" },
    },
    "chat.history.mode": {
      label: "تاریخچهٔ پیام‌ها برای اعضای جدید",
      description: "دامنهٔ پیام‌های قبلی قابل‌مشاهده برای اعضای جدید گفتگوی گروهی یا فضا. به‌طور پیش‌فرض همهٔ پیام‌ها نمایش داده می‌شوند. اگر تنظیم قفل نباشد، فردی که عضو را اضافه می‌کند می‌تواند دامنه را تغییر دهد.",
      options: { "none": "عدم نمایش", "last": "پیام‌های اخیر", "all": "همهٔ پیام‌ها" },
    },
    "chat.history.count": {
      label: "تعداد پیام‌های قبلی برای اعضای جدید",
      description: "تعداد پیش‌فرض پیام‌های قابل‌مشاهده برای اعضای جدید هنگام انتخاب «پیام‌های اخیر».",
    },
    "chat.history.maxCount": {
      label: "حداکثر پیام‌های قبلی برای اعضای جدید",
      description: "حداکثر تعداد پیام‌های قابل‌نمایش برای اعضای جدید هنگام انتخاب «پیام‌های اخیر».",
    },
    "chat.history.locked": {
      label: "قفل تنظیمات تاریخچه برای اعضای جدید",
      description: "اگر روشن باشد، هنگام افزودن اعضا باید از دامنهٔ تعیین‌شده در اینجا استفاده شود و نمی‌توان دامنهٔ دیگری انتخاب کرد.",
    },
    "chat.history.guestMode": {
      label: "تاریخچهٔ پیام‌ها برای مهمانان",
      description: "دامنهٔ پیام‌های قبلی قابل‌مشاهده برای مهمانان پس از پیوستن به فضا. به‌طور پیش‌فرض پیام‌های قبلی نمایش داده نمی‌شوند.",
      options: { "none": "عدم نمایش", "last": "پیام‌های اخیر", "all": "همهٔ پیام‌ها" },
    },
    "chat.history.guestCount": {
      label: "تعداد پیام‌های قبلی برای مهمانان",
      description: "تعداد پیش‌فرض پیام‌های قابل‌مشاهده برای مهمانان هنگام انتخاب «پیام‌های اخیر».",
    },
    "chat.history.guestMaxCount": {
      label: "حداکثر پیام‌های قبلی برای مهمانان",
      description: "حداکثر تعداد پیام‌های قبلی که می‌توان هنگام افزودن مهمان به او نشان داد.",
    },
    "chat.history.guestLocked": {
      label: "قفل تنظیمات تاریخچه برای مهمانان",
      description: "اگر روشن باشد، هنگام افزودن مهمانان باید از دامنهٔ تعیین‌شده در اینجا استفاده شود و نمی‌توان دامنهٔ دیگری انتخاب کرد.",
    },
    "chat.retention.directDays": {
      label: "مدت نگهداری پیام‌های مستقیم و گروهی به روز",
      description: "پس از پایان این مدت، پیام‌ها برای همه حذف می‌شوند. برای نگهداری دائمی مقدار 0 را تنظیم کنید. این رفتار پیش‌فرض Google Workspace نیز هست.",
    },
    "chat.retention.spaceDays": {
      label: "مدت نگهداری پیام‌های فضاها به روز",
      description: "پس از پایان این مدت، پیام‌های فضاها برای همه حذف می‌شوند. برای نگهداری دائمی مقدار 0 را تنظیم کنید. این رفتار پیش‌فرض Google Workspace نیز هست.",
    },
    "chat.messages.perMinute": {
      label: "تعداد پیام در دقیقه",
      description: "تعداد پیام‌هایی که هر نفر می‌تواند در یک دقیقه بفرستد. مقدار پیش‌فرض 60 است. این مقدار با سقف نوشتن در هر دقیقه در یک فضا در Google Chat API برابر است.",
    },
    "chat.forward.outsideScope": {
      label: "گفتگوهای مجاز برای بازفرستادن به خارج",
      description: "بازفرستادن به خارج را برای همهٔ گفتگوها یا فقط گروه‌ها و فضاهایی که صراحتاً به بخش‌های انتخاب‌شده پیوند دارند مجاز کنید، یا آن را کاملاً ممنوع کنید.",
      options: { "none": "ممنوعیت بازفرستادن", "groups": "گفتگوهای بخش‌های انتخاب‌شده", "all": "همهٔ گفتگوها" },
    },
    "chat.forward.allowedDepartments": {
      label: "بخش‌های مجاز برای بازفرستادن به خارج",
      description: "شناسه‌های گروه‌های سازمان را وارد کنید. در حالت بخش‌های انتخاب‌شده، فقط گفتگوهای صراحتاً مرتبط با این گروه‌ها اجازهٔ بازفرستادن به خارج دارند. فهرست خالی همه را منع می‌کند.",
    },
    "chat.forward.roomsWithGuests": {
      label: "اجازهٔ بازفرستادن به خارج از گفتگوهای دارای مهمان",
      description: "اگر خاموش باشد، حتی اعضا هم نمی‌توانند از گفتگویی که مهمان دارد به خارج پیام بازبفرستند. مهمانان هرگز مجاز به بازفرستادن به خارج نیستند.",
    },
    "chat.forward.allowedDestinations": {
      label: "مقصدهای خارجی مجاز برای هر گفتگو",
      description: "هر ورودی یک آرایهٔ JSON شامل دو رشته برای شناسهٔ مبدأ و مقصد است. فهرست خالی همه را منع می‌کند. علامت * همهٔ مقصدهای تنظیم‌شده و مجاز طبق سیاست مخاطبانشان را در بر می‌گیرد.",
    },
    "chat.forward.copyTargets": {
      label: "مقصدهای خارجی مجاز برای دریافت نسخهٔ فایل‌ها",
      description: "شناسه‌های مقصد مجاز در فضای کاری را وارد کنید یا برای همهٔ مقصدهای تنظیم‌شده * بگذارید. در صورت خالی بودن، فقط پیوندهای محافظت‌شدهٔ درایو بازفرستاده می‌شوند.",
    },
    "chat.forward.maxCopyBytes": {
      label: "حداکثر اندازهٔ نسخهٔ بازفرستاده‌شدهٔ فایل به بایت",
      description: "با مقدار مثبت می‌توان نسخهٔ فایل‌ها را تا این سقف به مقصدهای انتخاب‌شده فرستاد. با مقدار 0 فقط پیوندها بازفرستاده می‌شوند.",
    },
    "chat.voiceMessages": {
      label: "پیام‌های صوتی",
      description: "ارسال پیام صوتی را مجاز می‌کند. صدا همراه پیام ذخیره می‌شود. با انتخاب مدل گفتار برای chat.voiceMessage، رونوشت به متن پیام تبدیل می‌شود. ورودی صوتی جداگانه با chat.voice تنظیم می‌شود. به‌طور پیش‌فرض روشن است.",
    },
    "chat.agents.managedMode": {
      label: "حالت مدیریت‌شدهٔ عامل‌های فضاها",
      description: "مدیران می‌توانند حالت مدیریت‌شده را روشن کنند تا عامل بدون اشاره به نامش هم پاسخ دهد و کارها را اجرا کند. اگر خاموش باشد، ابتدا باید عضوی به او اشاره کند.",
    },
    "chat.agents.waitSeconds": {
      label: "زمان انتظار پیش از پاسخ خودکار عامل (ثانیه)",
      description: "در حالت مدیریت‌شده، عامل پیش از پاسخ خودکار منتظر پاسخ اعضا می‌ماند.",
    },
    "chat.agents.perHour": {
      label: "سقف پیام‌های خودکار عامل در ساعت",
      description: "تعداد پیام‌هایی که عامل می‌تواند در هر ساعت در یک فضا بدون اشاره به نامش بفرستد. با رسیدن به سقف، ارسال خودکار متوقف می‌شود و مدیران و تعیین‌کنندهٔ عامل مطلع می‌شوند.",
    },
    "chat.agents.perDay": {
      label: "سقف روزانهٔ پیام‌های خودکار عامل",
      description: "تعداد پیام‌هایی که عامل می‌تواند روزانه در یک فضا بدون اشاره به نامش بفرستد.",
    },
    "chat.agents.perThread": {
      label: "سقف پاسخ‌های خودکار عامل در هر رشته",
      description: "تعداد دفعاتی که عامل می‌تواند پیش از پیام بعدی یک شخص در همان رشته خودکار پاسخ دهد.",
    },
    "chat.agents.digestTime": {
      label: "زمان ایجاد خلاصهٔ فضا",
      description: "زمان ایجاد خلاصهٔ روزانه یا هفتگی را با قالب HH:MM در منطقهٔ زمانی سازمان وارد کنید.",
    },
    "chat.agents.digestWeekday": {
      label: "روز ایجاد خلاصهٔ هفتگی فضا",
      description: "1 دوشنبه و 7 یکشنبه است. مقدار پیش‌فرض اولین روز کاری هفته است.",
    },
    "chat.agents.quietDays": {
      label: "تعداد روزهای بدون پاسخ تا بسته شدن رشته",
      description: "پس از این تعداد روز پیاپی بدون پاسخ، رشتهٔ طولانی بسته تلقی می‌شود و عامل در حالت مدیریت‌شده نتیجه را منتشر می‌کند.",
    },
    "chat.agents.quietReplies": {
      label: "تعداد پاسخ لازم برای بسته شدن خودکار رشته",
      description: "فقط رشته‌هایی که دست‌کم این تعداد پاسخ دارند پس از مدتی طولانی بدون پاسخ به‌طور خودکار بسته می‌شوند.",
    },
    "chat.agents.todoWeeklyTime": {
      label: "زمان انتشار فهرست هفتگی کارهای فضا",
      description: "زمان انتشار فهرست هفتگی کارهای ناتمام توسط عامل را با قالب HH:MM در منطقهٔ زمانی سازمان وارد کنید.",
    },
    "chat.agents.todoWeeklyWeekday": {
      label: "روز انتشار فهرست هفتگی کارهای فضا",
      description: "1 دوشنبه و 7 یکشنبه است. مقدار پیش‌فرض اولین روز کاری هفته است.",
    },
    "chat.agents.todoDueDayTime": {
      label: "زمان یادآوری در روز سررسید کار",
      description: "برای کارهای فضا که فقط تاریخ سررسید دارند، ساعت یادآوری همان روز را با قالب HH:MM در منطقهٔ زمانی سازمان وارد کنید.",
    },
    "chat.notifications.text": {
      label: "نمایش متن پیام در اعلان‌ها",
      description: "در صورت غیرفعال بودن فقط فرستنده و گفتگو نمایش داده می‌شوند. اعلان‌های فوری تلفن هرگز شامل متن پیام نیستند.",
    },
  },
} satisfies Record<string, typeof zhCN>;
