import zhCN from "./settings.zh-CN.ts";

export default {
  "zh-CN": zhCN,
  "zh-TW": {
    "models.allowance.docStyleImitation": {
      label: "AI 配額：模仿文件格式或寫作風格（每月）",
      description: "每人每個曆月（UTC）可模仿範例文件的結構或寫作風格來起草文件的次數。預設為 30 次，與 Google Workspace Business Plus 公布的每月配額相同。設為 0 可暫停。",
    },
    "models.allowance.imageGeneration": {
      label: "AI 配額：產生圖片（每月）",
      description: "每人每個曆月（UTC）可透過圖片模型產生的圖片張數。預設為 30 張，與 Google Workspace Business Plus 公布的進階圖片產生功能每月共用配額相同。設為 0 可暫停。",
    },
    "models.allowance.presentationGeneration": {
      label: "AI 配額：產生簡報（每日）",
      description: "每人每日（以 UTC 為準）可根據已核准的大綱產生的簡報份數。預設為 20 份，與 Google Workspace Business Plus 公布的每日配額相同。設為 0 可暫停。",
    },
    "models.allowance.sheetGeneration": {
      label: "AI 配額：產生及修改試算表（每月）",
      description: "每人每個曆月（UTC）可使用模型產生或修改試算表的次數。預設為 100 次，與 Google Workspace Business Plus 公布的每月配額相同。設為 0 可暫停。",
    },
    "models.allowance.sheetCanvas": {
      label: "AI 配額：建立試算表畫布（每月）",
      description: "每人每個曆月（UTC）可使用模型產生或改進試算表畫布的次數。預設為 60 次，與 Google Workspace Business Plus 公布的每月配額相同。設為 0 可暫停。",
    },
    "models.allowance.pdfSpokenSummary": {
      label: "AI 配額：PDF 語音摘要（每日）",
      description: "每人每日（以 UTC 為準）可為 PDF 檔案產生的語音摘要數量。預設為 20 份，與 Google Workspace Business Plus 公布的每日配額相同。設為 0 可暫停。",
    },
    "models.allowance.driveOrganize": {
      label: "AI 配額：使用模型整理雲端硬碟檔案（每月）",
      description: "每人每個曆月（UTC）可預覽 AI 輔助整理雲端硬碟檔案方案的次數。預設為 30 次，與 Google Workspace Business Plus 公布的每月配額相同。設為 0 可暫停。",
    },
    "models.budget.interactive": {
      label: "達到 AI 模型預算後的互動式工作",
      description: "達到預算或配額時，可像批次工作一樣拒絕使用者正在等候的呼叫，也可警告後繼續。拒絕是較嚴格的限制。",
      options: { "refuse": "拒絕", "warn": "警告後繼續" },
    },
    "models.budget.meetingLimit": {
      label: "每場會議的 AI 預算（美元）",
      description: "主持會議的代理程式在單場會議中可用於模型、即時轉錄和語音的費用上限。留空則套用委任者的代理程式預算。",
    },
    "models.budget.monthlyLimit": {
      label: "AI 模型每月預算（美元）",
      description: "依模型價格估算機構在一個曆月（UTC）內呼叫模型的費用。達到預算後，批次工作會遭拒並說明原因。互動式工作則依下方設定顯示警告或拒絕執行。未設定表示不設預算。",
    },
    "models.budget.personMonthlyLimit": {
      label: "AI 模型每人每月配額（美元）",
      description: "以相同方式計算每個人自己的呼叫費用。一人用完配額不會影響其他人。未設定表示不設配額。",
    },
    "models.budget.spaceMonthlyLimit": {
      label: "每個空間的每月 AI 預算（美元）",
      description: "管理空間的代理程式在單一空間內每月可使用的費用上限。留空則套用委任者的代理程式預算。",
    },
    "models.budget.replay": {
      label: "AI 模型每月沙箱重播預算（美元）",
      description: "專供 AI 設定版本在沙箱中重播的每月費用上限（第 M.4 節）。每次預覽重播費用時都會顯示，並在重播呼叫開始前及執行期間強制套用。未設定時，重播不另設上限。",
    },
    "models.budget.warnPercent": {
      label: "AI 模型費用警告門檻（預算百分比）",
      description: "達到預算或配額的此百分比後，呼叫仍會繼續，但會通知發起呼叫的人。90 是 Google Cloud Billing 建議在預算用盡前設定的最後一個警告門檻。",
    },
    "models.features.withheld": {
      label: "不提供的 AI 功能",
      description: "列出此部署中所有機構都無法啟用的 AI 功能 ID（例如 copilot.assistant）。已啟用的這些功能會停止服務。各機構可自行在「管理控制台 › 應用程式 › AI 模型與政策 › 功能」啟用其他功能。",
    },
    "models.traces.retentionDays": {
      label: "模型呼叫追蹤記錄保留天數",
      description: "模型呼叫追蹤記錄自動遮蔽敏感資訊後保留的天數。記錄用於診斷流程和評估專業任務，不提供個人層級查詢。",
    },
    "models.personal.model": {
      label: "我的 AI 模型",
      description: "以 <連線>/<模型> 格式指定 Copilot 和寫作輔助使用的模型。只有在機構允許自行選擇且允許此模型時才會使用。否則會由機構的模型回覆，並告知你已改用該模型。",
    },
    "models.policy.allowedModels": {
      label: "允許的 AI 模型",
      description: "列出機構各用途、備用方案及成員可用的模型，每項格式為 <連線>/<模型>。若未設定，允許使用此部署提供的所有模型。機構僅能在此部署的清單內授權使用。",
    },
    "models.policy.personalChoice": {
      label: "允許使用者自行選擇 AI 模型",
      description: "每個人可從允許的模型中自行選擇 Copilot 和寫作輔助使用的模型。關閉後，所有人都使用機構的模型。個人選擇會保留，重新開啟後再次生效。",
    },
    "models.policy.memberKeys": {
      label: "AI 模型的個人 API 金鑰",
      description: "允許指定成員在與 Copilot 交談時使用指定供應商的個人金鑰。留空即可停用。",
    },
    "models.policy.privateData": {
      label: "僅保留在公司自有伺服器上的 AI 模型資料",
      description: "僅傳送至標示為私人且在公司自有設備上執行的連線的資料類型包括 messages、documents、recordings、typed、files。傳送這些資料的呼叫絕不會使用或改用外部供應商，只會等候或失敗並說明原因。",
    },
    "models.speech.maxCharacters": {
      label: "單次朗讀的文字長度上限",
      description: "語音模型或裝置一次朗讀的字元數上限。較長的文字會讀到接近上限的句尾。OpenAI 語音 API 每次要求最多接受 4096 個字元。",
    },
    "models.speech.voice": {
      label: "朗讀時使用的語音模型音色",
      description: "朗讀時使用的供應商音色。未設定時，Gemini 語音模型使用 Zephyr，其他語音模型使用 alloy。裝置會自行選擇本機音色。",
    },
    "models.voice.companyOnly": {
      label: "語音輸入僅限公司內部處理",
      description: "語音只會傳至標記為私人且在公司自有機器上執行的連線，或留在裝置上。絕不呼叫雲端語音模型，也不提供廠商服務。",
    },
    "models.voice.ending": {
      label: "語音輸入結束時的動作",
      description: "結束時，send 會立即傳送所說的內容，review 會將內容留在輸入框中供您編輯。",
      options: { "review": "檢查後再傳送", "send": "傳送" },
    },
    "models.voice.engine": {
      label: "語音輸入的慣用引擎",
      description: "在允許的引擎中優先嘗試使用這個引擎。機構可鎖定設定，禁止個人自行選擇。",
      options: { "device": "裝置", "server": "伺服器", "vendor": "廠商服務" },
    },
    "models.voice.engines": {
      label: "語音輸入允許的引擎",
      description: "設定語音可在哪裡轉成文字。server 使用工作區呼叫的語音模型。device 在使用者裝置上辨識，音訊不會離開裝置。vendor 使用瀏覽器或手機廠商的服務，會將音訊傳給廠商。這份清單界定部署允許的最大範圍，機構可進一步縮小。裝置辨識和廠商服務另有各自的開關。",
    },
    "models.voice.language": {
      label: "語音輸入語言",
      description: "在輸入框中口述時使用的語言，以 en-US 或 zh-CN 等標籤表示。未設定時使用介面語言。",
    },
    "models.voice.maxSeconds": {
      label: "單次語音輸入的最長時間",
      description: "使用者一次對輸入框說話的最長秒數。達到上限時，所說的內容會留在輸入框中供檢查。",
    },
    "models.voice.messageMaxSeconds": {
      label: "語音訊息的最長錄音時間",
      description: "語音訊息的最長秒數。Google Chat 的上限是 10 分鐘。",
    },
    "models.voice.monthlySeconds": {
      label: "每月語音輸入時間預算（秒）",
      description: "機構每個日曆月（UTC）可透過語音模型轉成文字的音訊秒數。設為 0 表示不限。用完後，系統會拒絕語音輸入並說明原因，直到月底。裝置端辨識不計入。",
    },
    "models.voice.onDevice": {
      label: "語音輸入的裝置端辨識",
      description: "允許使用瀏覽器的裝置端辨識功能或手機內建的辨識功能。音訊和文字都不會離開使用者的裝置，因此這是端對端加密對話唯一可用的引擎。伺服器只記錄曾進行一次工作階段。關閉後，加密對話將無法使用語音輸入。",
    },
    "models.voice.silence": {
      label: "停止說話後傳送語音輸入內容",
      description: "設定靜默幾秒後結束語音輸入並傳送所說的內容。設為 0 時，停頓不會結束輸入。Google 的 Gemini 在 2026 年取消了停頓結束輸入的行為，因此這項功能預設關閉。常用設定為 2 秒。",
    },
    "models.voice.tidy": {
      label: "整理語音輸入內容",
      description: "輸入要在傳送前由快速文字模型整理逐字稿的語音用途 ID，例如 copilot.voice。模型只會收到所說的話，會刪除贅詞和重複開頭、修正標點，不會新增詞語或改變原意。使用者會看到整理建議，也可還原原話。預設留空，不啟用整理功能。",
    },
    "models.voice.vendorService": {
      label: "語音輸入使用的瀏覽器或手機廠商服務",
      description: "允許使用瀏覽器或手機廠商的語音服務，音訊會傳送給該廠商。機構未設定這項服務，也沒有人選定服務區域。此功能預設關閉。只有部署的引擎清單（models.voice.engines）包含 vendor 且在這裡開啟時才可使用。端對端加密對話或要求語音留在公司內部時一律不使用。",
    },
    "models.live.maxSeconds": {
      label: "即時語音的單次發言時間上限（秒）",
      description: "通話中的單次發言若要整段傳給語音模型，不得超過此秒數。超過時會提前停止讀取並拒絕處理。錄製音軌單次可讀取的最長區間為 30 分鐘。",
    },
    "models.budget.ownWorkMonthlyLimit": {
      label: "每人每月代理程式自主工作預算（美元）",
      description: "每個人的代理程式每月自主工作費用不得超過此金額。每日呼叫次數上限仍適用。留空表示不限制此項費用。",
    },
    "models.budget.conversationMonthlyLimit": {
      label: "每人每月代理程式對話預算（美元）",
      description: "每個人每月與代理程式對話的費用不得超過此金額，包含對話期間呼叫工具的費用。留空表示不限制此項費用。",
    },
  },
  "zh-HK": {
    "models.allowance.docStyleImitation": {
      label: "AI 配額：模仿文件格式或寫作風格（每月）",
      description: "每人每個曆月（UTC）可模仿範例文件的結構或寫作風格來起草文件的次數。預設為 30 次，與 Google Workspace Business Plus 公佈的每月配額相同。設為 0 可暫停。",
    },
    "models.allowance.imageGeneration": {
      label: "AI 配額：生成圖片（每月）",
      description: "每人每個曆月（UTC）可透過圖像模型生成的圖片數量。預設為 30 張，與 Google Workspace Business Plus 公佈的進階圖片生成功能每月共用配額相同。設為 0 可暫停。",
    },
    "models.allowance.presentationGeneration": {
      label: "AI 配額：生成簡報（每日）",
      description: "每人每日（以 UTC 為準）可根據已批准的大綱生成的簡報份數。預設為 20 份，與 Google Workspace Business Plus 公佈的每日配額相同。設為 0 可暫停。",
    },
    "models.allowance.sheetGeneration": {
      label: "AI 配額：生成及修改試算表（每月）",
      description: "每人每個曆月（UTC）可使用模型生成或修改試算表的次數。預設為 100 次，與 Google Workspace Business Plus 公佈的每月配額相同。設為 0 可暫停。",
    },
    "models.allowance.sheetCanvas": {
      label: "AI 配額：建立試算表畫布（每月）",
      description: "每人每個曆月（UTC）可使用模型生成或改善試算表畫布的次數。預設為 60 次，與 Google Workspace Business Plus 公佈的每月配額相同。設為 0 可暫停。",
    },
    "models.allowance.pdfSpokenSummary": {
      label: "AI 配額：PDF 語音摘要（每日）",
      description: "每人每日（以 UTC 為準）可為 PDF 檔案生成的語音摘要數量。預設為 20 份，與 Google Workspace Business Plus 公佈的每日配額相同。設為 0 可暫停。",
    },
    "models.allowance.driveOrganize": {
      label: "AI 配額：使用模型整理雲端硬碟檔案（每月）",
      description: "每人每個曆月（UTC）可預覽 AI 輔助整理雲端硬碟檔案方案的次數。預設為 30 次，與 Google Workspace Business Plus 公佈的每月配額相同。設為 0 可暫停。",
    },
    "models.budget.interactive": {
      label: "達到 AI 模型預算後的互動式工作",
      description: "達到預算或配額時，可像批次工作一樣拒絕用戶正在等候的呼叫，也可發出警告並繼續。拒絕是較嚴格的限制。",
      options: { "refuse": "拒絕", "warn": "發出警告並繼續" },
    },
    "models.budget.meetingLimit": {
      label: "每場會議的 AI 預算（美元）",
      description: "主持會議的代理程式在單場會議中可用於模型、即時轉錄和語音的費用上限。留空則採用委任者的代理程式預算。",
    },
    "models.budget.monthlyLimit": {
      label: "AI 模型每月預算（美元）",
      description: "按模型價格估算機構在一個曆月（UTC）內呼叫模型的費用。達到預算後，批次工作會被拒絕並說明原因。互動式工作則按下方設定顯示警告或拒絕執行。未設定表示不設預算。",
    },
    "models.budget.personMonthlyLimit": {
      label: "AI 模型每人每月配額（美元）",
      description: "以相同方式計算每個人自己的呼叫費用。一人用完配額不會影響其他人。未設定表示不設配額。",
    },
    "models.budget.spaceMonthlyLimit": {
      label: "每個空間的每月 AI 預算（美元）",
      description: "管理空間的代理程式在單一空間內每月可使用的費用上限。留空則採用委任者的代理程式預算。",
    },
    "models.budget.replay": {
      label: "AI 模型每月沙盒重播預算（美元）",
      description: "專供 AI 設定版本在沙盒中重播的每月費用上限（第 M.4 節）。每次預覽重播費用時均會顯示，並在重播呼叫開始前及執行期間強制執行。未設定時，重播不另設上限。",
    },
    "models.budget.warnPercent": {
      label: "AI 模型費用警告門檻（預算百分比）",
      description: "達到預算或配額的此百分比後，呼叫仍會繼續，但會通知發起呼叫的人。90 是 Google Cloud Billing 建議在預算用盡前設定的最後一個警告門檻。",
    },
    "models.features.withheld": {
      label: "不提供的 AI 功能",
      description: "列出此部署中所有機構都無法啟用的 AI 功能 ID（例如 copilot.assistant）。已啟用的這些功能會停止服務。各機構可自行在「管理控制台 › 應用程式 › AI 模型與政策 › 功能」啟用其他功能。",
    },
    "models.traces.retentionDays": {
      label: "模型呼叫追蹤記錄保留天數",
      description: "模型呼叫追蹤記錄自動遮蔽敏感資料後保留的天數。記錄用於診斷流程和評估專業任務，不提供個人層面的查詢。",
    },
    "models.personal.model": {
      label: "我的 AI 模型",
      description: "以 <連線>/<模型> 格式指定 Copilot 和寫作輔助使用的模型。只有在機構允許自行選擇且允許此模型時才會使用。否則會由機構的模型回覆，並通知你已改用該模型。",
    },
    "models.policy.allowedModels": {
      label: "允許的 AI 模型",
      description: "列出機構各用途、後備方案及成員可用的模型，每項格式為 <連線>/<模型>。如未設定，則允許使用此部署提供的所有模型。機構只可批准使用此部署清單內的模型。",
    },
    "models.policy.personalChoice": {
      label: "允許用戶自行選擇 AI 模型",
      description: "每個人可從允許的模型中自行選擇 Copilot 和寫作輔助使用的模型。關閉後，所有人都使用機構的模型。個人選擇會保留，重新啟用後再次生效。",
    },
    "models.policy.memberKeys": {
      label: "AI 模型的個人 API 密鑰",
      description: "允許指定成員在與 Copilot 對話時使用指定供應商的個人密鑰。留空即可停用。",
    },
    "models.policy.privateData": {
      label: "僅保留在公司自有伺服器上的 AI 模型資料",
      description: "只發送至標示為私人並在公司自有設備上運行的連線的資料類型包括 messages、documents、recordings、typed、files。發送這些資料的呼叫絕不會使用或改用外部供應商，只會等候或失敗並說明原因。",
    },
    "models.speech.maxCharacters": {
      label: "單次朗讀的文字長度上限",
      description: "語音模型或裝置一次朗讀的字元數上限。較長的文字會讀到接近上限的句末。OpenAI 語音 API 每次要求最多接受 4096 個字元。",
    },
    "models.speech.voice": {
      label: "朗讀時使用的語音模型音色",
      description: "朗讀時使用的供應商音色。未設定時，Gemini 語音模型使用 Zephyr，其他語音模型使用 alloy。裝置會自行選擇本機音色。",
    },
    "models.voice.companyOnly": {
      label: "語音輸入僅限公司內部處理",
      description: "語音只會傳送至標示為私人且在公司自有機器上運行的連接，或留在裝置上。絕不調用雲端語音模型，也不提供廠商服務。",
    },
    "models.voice.ending": {
      label: "語音輸入結束時的動作",
      description: "結束時，send 會立即發送所說的內容，review 會將內容留在輸入框內供你編輯。",
      options: { "review": "檢查後再發送", "send": "發送" },
    },
    "models.voice.engine": {
      label: "語音輸入的首選引擎",
      description: "在允許的引擎中優先嘗試使用此引擎。機構可鎖定設定，禁止個人自行選擇。",
      options: { "device": "裝置", "server": "伺服器", "vendor": "廠商服務" },
    },
    "models.voice.engines": {
      label: "語音輸入允許的引擎",
      description: "設定可在哪裏將語音轉為文字。server 使用工作區調用的語音模型。device 在用戶裝置上識別，音訊不會離開裝置。vendor 使用瀏覽器或手機廠商的服務，會將音訊傳送給廠商。這份清單界定部署允許的最大範圍，機構可進一步收窄。裝置識別和廠商服務另有獨立開關。",
    },
    "models.voice.language": {
      label: "語音輸入語言",
      description: "在輸入框口述時使用的語言，以 en-US 或 zh-CN 等標籤表示。未設定時使用介面語言。",
    },
    "models.voice.maxSeconds": {
      label: "單次語音輸入的最長時間",
      description: "用戶一次對輸入框說話的最長秒數。達到上限時，所說的內容會留在輸入框中供檢查。",
    },
    "models.voice.messageMaxSeconds": {
      label: "語音訊息的最長錄音時間",
      description: "語音訊息的最長秒數。Google Chat 的上限是 10 分鐘。",
    },
    "models.voice.monthlySeconds": {
      label: "每月語音輸入時間預算（秒）",
      description: "機構每個曆月（UTC）可透過語音模型轉成文字的音訊秒數。設為 0 表示不限。用完後，系統會拒絕語音輸入並說明原因，直至月底。裝置端識別不計算在內。",
    },
    "models.voice.onDevice": {
      label: "語音輸入的裝置端識別",
      description: "允許使用瀏覽器的裝置端識別功能或手機內置的識別功能。音訊和文字都不會離開用戶的裝置，因此這是端對端加密對話唯一可用的引擎。伺服器只記錄曾進行一次工作階段。關閉後，加密對話將無法使用語音輸入。",
    },
    "models.voice.silence": {
      label: "停止說話後發送語音輸入內容",
      description: "設定靜默多少秒後結束語音輸入並發送所說的內容。設為 0 時，停頓不會結束輸入。Google 的 Gemini 在 2026 年取消了停頓結束輸入的做法，因此此功能預設關閉。常用設定為 2 秒。",
    },
    "models.voice.tidy": {
      label: "整理語音輸入內容",
      description: "輸入要在發送前由快速文字模型整理轉錄稿的語音用途 ID，例如 copilot.voice。模型只會收到所說的話，會刪除贅詞和重複開頭、修正標點，不會加入新詞或改變原意。用戶會看到整理建議，也可還原原話。預設留空，不啟用整理功能。",
    },
    "models.voice.vendorService": {
      label: "語音輸入使用的瀏覽器或手機廠商服務",
      description: "允許使用瀏覽器或手機廠商的語音服務，音訊會傳送給該廠商。機構沒有設定這項服務，也沒有人選定服務區域。此功能預設關閉。只有部署的引擎清單（models.voice.engines）包含 vendor 且在此開啟時才可使用。端對端加密對話或要求語音留在公司內部時一律不使用。",
    },
    "models.live.maxSeconds": {
      label: "即時語音的單次發言時間上限（秒）",
      description: "通話中的單次發言如要整段傳送至語音模型，不得超過此秒數。超限時會提前停止讀取並拒絕處理。錄製音軌單次可讀取的最長時段為 30 分鐘。",
    },
    "models.budget.ownWorkMonthlyLimit": {
      label: "每人每月代理程式自主工作預算（美元）",
      description: "每個人的代理程式每月自主工作費用不得超過此金額。每日呼叫次數上限仍適用。留空表示不限制此項費用。",
    },
    "models.budget.conversationMonthlyLimit": {
      label: "每人每月代理程式對話預算（美元）",
      description: "每個人每月與代理程式對話的費用不得超過此金額，包含對話期間呼叫工具的費用。留空表示不限制此項費用。",
    },
  },
  "ja-JP": {
    "models.allowance.docStyleImitation": {
      label: "AI 利用枠：文書の書式や文体の模倣（月間）",
      description: "各自が見本の構成や文体をまねて文書を下書きできる暦月（UTC）ごとの回数です。既定値は Google Workspace Business Plus が公表する月間枠と同じ 30 回です。0 にすると一時停止します。",
    },
    "models.allowance.imageGeneration": {
      label: "AI 利用枠：画像生成（月間）",
      description: "各自が画像モデルで生成できる暦月（UTC）ごとの画像数です。既定値は Google Workspace Business Plus が公表するプレミアム画像生成の月間共有枠と同じ 30 枚です。0 にすると一時停止します。",
    },
    "models.allowance.presentationGeneration": {
      label: "AI 利用枠：プレゼンテーション生成（1 日あたり）",
      description: "各自が承認済みの構成案から 1 日（UTC）に生成できるプレゼンテーションの数です。既定値は Google Workspace Business Plus が公表する 1 日の利用枠と同じ 20 件です。0 にすると一時停止します。",
    },
    "models.allowance.sheetGeneration": {
      label: "AI 利用枠：スプレッドシートの生成と修正（月間）",
      description: "各自がモデルでスプレッドシートを生成または修正できる暦月（UTC）ごとの回数です。既定値は Google Workspace Business Plus が公表する月間枠と同じ 100 回です。0 にすると一時停止します。",
    },
    "models.allowance.sheetCanvas": {
      label: "AI 利用枠：スプレッドシートのキャンバス作成（月間）",
      description: "各自がモデルでスプレッドシートのキャンバスを生成または改善できる暦月（UTC）ごとの回数です。既定値は Google Workspace Business Plus が公表する月間枠と同じ 60 回です。0 にすると一時停止します。",
    },
    "models.allowance.pdfSpokenSummary": {
      label: "AI 利用枠：PDF の音声要約（1 日あたり）",
      description: "各自が 1 日（UTC）に生成できる PDF ファイルの音声要約の数です。既定値は Google Workspace Business Plus が公表する 1 日の利用枠と同じ 20 件です。0 にすると一時停止します。",
    },
    "models.allowance.driveOrganize": {
      label: "AI 利用枠：モデルによるドライブのファイル整理（月間）",
      description: "各自が AI によるドライブのファイル整理案をプレビューできる暦月（UTC）ごとの回数です。既定値は Google Workspace Business Plus が公表する月間枠と同じ 30 回です。0 にすると一時停止します。",
    },
    "models.budget.interactive": {
      label: "AI モデルの予算到達後の対話型処理",
      description: "予算または割り当てに達したとき、利用者が待っている呼び出しをバッチ処理と同様に拒否するか、警告して続行するかを選びます。拒否の方が厳しい制限です。",
      options: { "refuse": "拒否", "warn": "警告して続行" },
    },
    "models.budget.meetingLimit": {
      label: "会議ごとの AI 予算（米ドル）",
      description: "会議を主催するエージェントが 1 回の会議でモデル、リアルタイム文字起こし、音声に使える金額の上限です。空欄なら任命した人のエージェント予算が適用されます。",
    },
    "models.budget.monthlyLimit": {
      label: "AI モデルの月間予算（米ドル）",
      description: "モデルの料金から組織の暦月（UTC）ごとの呼び出し費用を見積もります。予算に達するとバッチ処理は理由を示して拒否し、対話型処理は下の設定に従って警告または拒否します。未設定なら予算なしです。",
    },
    "models.budget.personMonthlyLimit": {
      label: "AI モデルの 1 人あたりの月間割り当て（米ドル）",
      description: "各自の呼び出し費用を同じ方法で計算します。1 人が割り当てを使い切っても他の人には影響しません。未設定なら割り当てによる制限はありません。",
    },
    "models.budget.spaceMonthlyLimit": {
      label: "スペースごとの AI 月間予算（米ドル）",
      description: "管理を担当するエージェントが 1 つのスペースで使える月額の上限です。空欄なら任命した人のエージェント予算が適用されます。",
    },
    "models.budget.replay": {
      label: "AI モデルのサンドボックス再現実行の月間予算（米ドル）",
      description: "AI 設定のリリースをサンドボックスで再現実行するための専用の月額上限です（M.4 節）。費用プレビューに毎回表示し、呼び出しの開始前と実行中に適用します。未設定なら再現実行専用の上限はありません。",
    },
    "models.budget.warnPercent": {
      label: "AI モデルの費用の警告しきい値（予算に対する割合）",
      description: "予算または割り当てのこの割合に達すると、呼び出しは続行し、呼び出した人に通知します。90 は Google Cloud Billing が予算到達前に推奨する最後の警告しきい値です。",
    },
    "models.features.withheld": {
      label: "提供しない AI 機能",
      description: "この環境のどの組織でも有効にできない AI 機能の ID（例：copilot.assistant）を指定します。有効になっている場合は提供を停止します。他の機能は各組織が「管理コンソール › アプリ › AI モデルとポリシー › 機能」で有効にできます。",
    },
    "models.traces.retentionDays": {
      label: "モデル呼び出しトレースの保持日数",
      description: "機密情報を自動でマスクしたモデル呼び出しトレースを保持する日数です。プロセスの診断や専門タスクの評価に使用し、個人別の検索はできません。",
    },
    "models.personal.model": {
      label: "自分の AI モデル",
      description: "Copilot と文章作成支援用に選んだモデルを <接続>/<モデル> の形式で指定します。組織が個人の選択とそのモデルの両方を許可した場合に使われます。それ以外は組織のモデルが回答し、その旨をお知らせします。",
    },
    "models.policy.allowedModels": {
      label: "利用を許可する AI モデル",
      description: "組織の各用途、代替手段、メンバーに許可するモデルを <接続>/<モデル> の形式で指定します。未設定の場合、この環境で提供される全モデルを許可します。組織が許可できるのはこの環境の一覧にあるモデルのみです。",
    },
    "models.policy.personalChoice": {
      label: "AI モデルの個人選択を許可",
      description: "Copilot と文章作成支援に使うモデルを、許可された中から各自で選べます。オフにすると全員が組織のモデルを使用します。個人の選択は保存され、再びオンにすると適用されます。",
    },
    "models.policy.memberKeys": {
      label: "AI モデルの個人用 API キー",
      description: "指定したメンバーが Copilot との対話で指定プロバイダーの個人用キーを使用できるようにします。空欄にすると無効になります。",
    },
    "models.policy.privateData": {
      label: "自社サーバー内に限定する AI モデルのデータ",
      description: "自社の機器で動作する非公開指定の接続のみに送るデータの種類です（messages、documents、recordings、typed、files）。これらを送る呼び出しでは代替先を含めて外部プロバイダーを使わず、待機するか、理由を示して失敗します。",
    },
    "models.speech.maxCharacters": {
      label: "1 回の読み上げの最大文字数",
      description: "音声モデルまたは端末が一度に読み上げる最大文字数です。長い文章は上限に近い文末まで読み上げます。OpenAI の音声 API の上限はリクエストあたり 4096 文字です。",
    },
    "models.speech.voice": {
      label: "読み上げ用音声モデルの声",
      description: "読み上げに使うプロバイダーの声です。未設定なら Gemini の音声モデルは Zephyr、その他のモデルは alloy を使います。端末は独自に声を選びます。",
    },
    "models.voice.companyOnly": {
      label: "音声入力を社内に限定",
      description: "音声は自社の機器で稼働するプライベート指定の接続にのみ送られるか、端末内に残ります。クラウドの音声モデルを呼び出すことはなく、メーカーのサービスも提供されません。",
    },
    "models.voice.ending": {
      label: "音声入力終了時の動作",
      description: "終了時に send は話した内容をすぐ送信し、review は編集できるよう入力欄に残します。",
      options: { "review": "送信前に確認", "send": "送信" },
    },
    "models.voice.engine": {
      label: "優先する音声入力エンジン",
      description: "許可されたエンジンの中で最初に試すものです。組織がロックすると各ユーザーは選択できません。",
      options: { "device": "端末", "server": "サーバー", "vendor": "メーカーのサービス" },
    },
    "models.voice.engines": {
      label: "音声入力に許可するエンジン",
      description: "音声をテキストに変換できる場所を指定します。server はワークスペースが呼び出す音声モデル、device は利用者の端末上の認識機能で、音声は端末外に出ません。vendor はブラウザやスマートフォンのメーカーに音声を送るサービスです。この環境で許可される範囲を組織がさらに絞れます。端末での認識とメーカーのサービスには個別のスイッチもあります。",
    },
    "models.voice.language": {
      label: "音声入力の言語",
      description: "入力欄に話す言語を en-US や zh-CN などのタグで指定します。未設定の場合は画面の表示言語を使います。",
    },
    "models.voice.maxSeconds": {
      label: "1 回の音声入力の最長時間",
      description: "入力欄で 1 回に話せる最長時間（秒）。上限に達すると、確認できるよう入力欄に内容が残ります。",
    },
    "models.voice.messageMaxSeconds": {
      label: "ボイスメッセージの最長録音時間",
      description: "ボイスメッセージの最長時間（秒）。Google Chat の上限は 10 分です。",
    },
    "models.voice.monthlySeconds": {
      label: "音声入力の月間上限（秒）",
      description: "組織が暦月（UTC）ごとに音声モデルで文字起こしできる秒数です。0 は無制限です。使い切ると月末まで理由を示して音声入力を拒否します。端末内の認識は対象外です。",
    },
    "models.voice.onDevice": {
      label: "端末上での音声入力の認識",
      description: "ブラウザの端末内認識機能やスマートフォン内蔵の認識機能を許可します。音声もテキストも端末外に出ないため、エンドツーエンド暗号化された会話で使える唯一のエンジンです。サーバーにはセッションが行われた事実だけが記録されます。オフにすると暗号化された会話では音声入力が使えません。",
    },
    "models.voice.silence": {
      label: "発話が止まったら音声入力を送信",
      description: "音声入力を終了し、話した内容を送信するまでの無音時間（秒）です。0 では無音で終了しません。Google の Gemini は 2026 年に無音での終了を廃止したため、既定ではオフです。よく使われる設定は 2 秒です。",
    },
    "models.voice.tidy": {
      label: "音声入力の文章を整える",
      description: "送信前に高速なテキストモデルで文字起こしを整える音声用途の ID（例 copilot.voice）です。モデルには発話内容だけが渡されます。つなぎ言葉や言い直しを除き、句読点を修正します。語句は追加せず、意味を保ちます。結果は候補として表示され、元の発話に戻せます。既定では空欄で、整形はオフです。",
    },
    "models.voice.vendorService": {
      label: "音声入力に使うブラウザや端末メーカーのサービス",
      description: "ブラウザやスマートフォンのメーカーに音声を送る音声サービスを許可します。組織はこのサービスを設定しておらず、処理地域も選ばれていません。既定はオフで、環境のエンジン一覧（models.voice.engines）に vendor があり、ここで有効にした場合のみ利用できます。エンドツーエンド暗号化された会話や音声を社内に限定する場合には使用しません。",
    },
    "models.live.maxSeconds": {
      label: "ライブ音声の発話ごとの制限時間（秒）",
      description: "通話中の 1 回の発話をまとめて音声モデルに送る場合の上限（秒）です。超過すると最後まで読み込まずに処理を拒否します。録音トラックの対象区間は最長 30 分です。",
    },
    "models.budget.ownWorkMonthlyLimit": {
      label: "1 人あたりのエージェント自律作業の月間予算（米ドル）",
      description: "各自のエージェントの自律作業に使える月額の上限です。1 日の呼び出し回数の上限も適用されます。空欄にするとこの項目は無制限です。",
    },
    "models.budget.conversationMonthlyLimit": {
      label: "1 人あたりのエージェントとの会話の月間予算（米ドル）",
      description: "各自がエージェントとの会話に使える月額の上限です。会話中のツール呼び出しも含まれます。空欄にするとこの項目は無制限です。",
    },
  },
  "ko-KR": {
    "models.allowance.docStyleImitation": {
      label: "문서 서식 또는 문체 모방 AI 할당량(월별)",
      description: "한 사람당 한 달(UTC 기준 역월)에 예시 문서의 구조나 문체를 본떠 초안을 작성할 수 있는 횟수입니다. 기본값은 Google Workspace Business Plus가 공지한 월 할당량과 같은 30회입니다. 0으로 설정하면 일시 중지됩니다.",
    },
    "models.allowance.imageGeneration": {
      label: "이미지 생성 AI 할당량(월별)",
      description: "한 사람당 한 달(UTC 기준 역월)에 이미지 모델로 생성할 수 있는 이미지 수입니다. 기본값은 Google Workspace Business Plus가 공지한 프리미엄 이미지 생성 월 공유 할당량과 같은 30장입니다. 0으로 설정하면 일시 중지됩니다.",
    },
    "models.allowance.presentationGeneration": {
      label: "프레젠테이션 생성 AI 할당량(일별)",
      description: "한 사람당 하루(UTC 기준)에 승인된 개요로 생성할 수 있는 프레젠테이션 수입니다. 기본값은 Google Workspace Business Plus가 공지한 일일 할당량과 같은 20개입니다. 0으로 설정하면 일시 중지됩니다.",
    },
    "models.allowance.sheetGeneration": {
      label: "스프레드시트 생성 및 수정 AI 할당량(월별)",
      description: "한 사람당 한 달(UTC 기준 역월)에 모델로 스프레드시트를 생성하거나 수정할 수 있는 횟수입니다. 기본값은 Google Workspace Business Plus가 공지한 월 할당량과 같은 100회입니다. 0으로 설정하면 일시 중지됩니다.",
    },
    "models.allowance.sheetCanvas": {
      label: "스프레드시트 캔버스 만들기 AI 할당량(월별)",
      description: "한 사람당 한 달(UTC 기준 역월)에 모델로 스프레드시트 캔버스를 생성하거나 개선할 수 있는 횟수입니다. 기본값은 Google Workspace Business Plus가 공지한 월 할당량과 같은 60회입니다. 0으로 설정하면 일시 중지됩니다.",
    },
    "models.allowance.pdfSpokenSummary": {
      label: "PDF 음성 요약 AI 할당량(일별)",
      description: "한 사람당 하루(UTC 기준)에 PDF 파일에서 생성할 수 있는 음성 요약 수입니다. 기본값은 Google Workspace Business Plus가 공지한 일일 할당량과 같은 20개입니다. 0으로 설정하면 일시 중지됩니다.",
    },
    "models.allowance.driveOrganize": {
      label: "모델로 드라이브 파일 정리 AI 할당량(월별)",
      description: "한 사람당 한 달(UTC 기준 역월)에 AI가 제안한 드라이브 파일 정리 계획을 미리 볼 수 있는 횟수입니다. 기본값은 Google Workspace Business Plus가 공지한 월 할당량과 같은 30회입니다. 0으로 설정하면 일시 중지됩니다.",
    },
    "models.budget.interactive": {
      label: "AI 모델 예산 소진 후 대화형 작업",
      description: "예산 또는 할당량을 소진하면 사용자가 기다리는 호출을 일괄 작업처럼 거부하거나 경고 후 계속합니다. 거부가 더 엄격한 제한입니다.",
      options: { "refuse": "거부", "warn": "경고 후 계속" },
    },
    "models.budget.meetingLimit": {
      label: "회의당 AI 예산(USD)",
      description: "회의를 주최하는 에이전트가 회의 한 건에서 모델, 실시간 텍스트 변환, 음성에 쓸 수 있는 최대 금액입니다. 비워 두면 지정한 사람의 에이전트 예산이 적용됩니다.",
    },
    "models.budget.monthlyLimit": {
      label: "AI 모델 월 예산(USD)",
      description: "모델 요금으로 조직의 한 달(UTC 기준 역월) 모델 호출 비용을 추산합니다. 예산에 도달하면 일괄 작업은 사유와 함께 거부하고 대화형 작업은 아래 설정에 따라 경고하거나 거부합니다. 미설정 시 예산 제한이 없습니다.",
    },
    "models.budget.personMonthlyLimit": {
      label: "1인당 AI 모델 월 할당량(USD)",
      description: "개인별 호출 비용도 같은 방식으로 계산합니다. 한 사람이 할당량을 모두 써도 다른 사람에게는 영향이 없습니다. 미설정 시 할당량 제한이 없습니다.",
    },
    "models.budget.spaceMonthlyLimit": {
      label: "스페이스별 AI 월 예산(USD)",
      description: "관리 에이전트가 한 스페이스에서 매월 쓸 수 있는 최대 금액입니다. 비워 두면 지정한 사람의 에이전트 예산이 적용됩니다.",
    },
    "models.budget.replay": {
      label: "AI 모델 샌드박스 재실행 월 예산(USD)",
      description: "샌드박스에서 AI 설정 릴리스를 재실행하는 데만 적용되는 월 지출 상한입니다(M.4절). 모든 재실행 비용 미리보기에 표시되며 재실행 호출 전과 도중에 적용됩니다. 미설정 시 재실행 비용을 별도로 제한하지 않습니다.",
    },
    "models.budget.warnPercent": {
      label: "AI 모델 비용 경고 기준(예산 대비 백분율)",
      description: "예산 또는 할당량의 이 비율에 도달하면 호출은 계속되지만 호출한 사람에게 알립니다. 90은 Google Cloud Billing이 예산 소진 전에 권장하는 마지막 경고 기준입니다.",
    },
    "models.features.withheld": {
      label: "제공하지 않는 AI 기능",
      description: "이 배포 환경에서 어떤 조직도 켤 수 없는 AI 기능의 ID(예: copilot.assistant)를 나열합니다. 이미 켜져 있다면 서비스가 중단됩니다. 그 외 기능은 조직별로 관리 콘솔 › 앱 › AI 모델 및 정책 › 기능에서 켤 수 있습니다.",
    },
    "models.traces.retentionDays": {
      label: "모델 호출 추적 보관 기간(일)",
      description: "민감한 정보가 자동으로 가려진 모델 호출 추적 기록을 보관할 일수입니다. 프로세스 진단과 전문 작업 평가에 사용하며 개인별 조회는 지원하지 않습니다.",
    },
    "models.personal.model": {
      label: "내 AI 모델",
      description: "Copilot과 글쓰기 도우미에 쓸 모델을 <연결>/<모델> 형식으로 지정합니다. 조직이 개인 선택과 해당 모델을 모두 허용한 경우에만 사용합니다. 그 외에는 조직의 모델이 답변하고 이를 알립니다.",
    },
    "models.policy.allowedModels": {
      label: "허용된 AI 모델",
      description: "조직의 각 용도와 대체 경로, 구성원에게 허용할 모델을 <연결>/<모델> 형식으로 지정합니다. 미설정 시 배포 환경에서 제공되는 모든 모델이 허용됩니다. 조직은 이 환경의 목록에 있는 모델만 허용할 수 있습니다.",
    },
    "models.policy.personalChoice": {
      label: "사용자의 AI 모델 선택 허용",
      description: "각 사용자가 허용된 모델 중에서 Copilot과 글쓰기 도우미에 쓸 모델을 선택할 수 있습니다. 끄면 모두 조직의 모델을 사용합니다. 개인 선택은 저장되며 다시 켜면 적용됩니다.",
    },
    "models.policy.memberKeys": {
      label: "AI 모델용 개인 API 키",
      description: "지정한 구성원이 Copilot과 대화할 때 선택한 제공업체의 개인 키를 사용하도록 허용합니다. 비워 두면 사용할 수 없습니다.",
    },
    "models.policy.privateData": {
      label: "회사 자체 서버에만 보관할 AI 모델 데이터",
      description: "회사 자체 장비에서 실행되고 비공개로 표시된 연결에만 보낼 데이터 유형입니다(messages, documents, recordings, typed, files). 이 데이터를 보내는 호출은 대체 경로를 포함해 외부 제공업체를 거치지 않으며 대기하거나 실패 사유를 표시합니다.",
    },
    "models.speech.maxCharacters": {
      label: "한 번에 읽을 최대 글자 수",
      description: "음성 모델이나 기기가 한 번에 읽는 최대 글자 수입니다. 긴 텍스트는 한도에 가까운 문장 끝까지 읽습니다. OpenAI 음성 API는 요청당 최대 4096자를 허용합니다.",
    },
    "models.speech.voice": {
      label: "소리 내어 읽기에 쓸 음성 모델의 목소리",
      description: "소리 내어 읽기에 사용할 제공업체 음성입니다. 미설정 시 Gemini 음성 모델은 Zephyr, 다른 음성 모델은 alloy를 사용합니다. 기기는 자체 음성을 선택합니다.",
    },
    "models.voice.companyOnly": {
      label: "음성 입력을 사내에서만 처리",
      description: "음성은 회사 소유 장비에서 실행되며 비공개로 표시된 연결로만 전송되거나 기기에 남습니다. 클라우드 음성 모델은 호출하지 않고 제조사 서비스도 제공하지 않습니다.",
    },
    "models.voice.ending": {
      label: "음성 입력 종료 시 동작",
      description: "입력을 마치면 send는 말한 내용을 즉시 보내고 review는 편집할 수 있도록 입력란에 남겨 둡니다.",
      options: { "review": "검토 후 보내기", "send": "보내기" },
    },
    "models.voice.engine": {
      label: "기본 음성 입력 엔진",
      description: "허용된 엔진 중 가장 먼저 시도합니다. 조직에서 잠그면 사용자가 직접 선택할 수 없습니다.",
      options: { "device": "기기", "server": "서버", "vendor": "제조사 서비스" },
    },
    "models.voice.engines": {
      label: "음성 입력에 허용된 엔진",
      description: "음성을 텍스트로 변환할 위치를 정합니다. server는 워크스페이스가 호출하는 음성 모델을 사용합니다. device는 사용자 기기에서 인식해 오디오가 기기 밖으로 나가지 않습니다. vendor는 브라우저나 휴대전화 제조사 서비스로 오디오를 보냅니다. 조직은 배포 환경에서 허용한 범위를 더 좁힐 수 있습니다. 기기 인식과 제조사 서비스는 각각 별도로 켜거나 끌 수도 있습니다.",
    },
    "models.voice.language": {
      label: "음성 입력 언어",
      description: "입력란에 말할 언어를 en-US 또는 zh-CN 같은 태그로 지정합니다. 설정하지 않으면 인터페이스 언어를 사용합니다.",
    },
    "models.voice.maxSeconds": {
      label: "한 번에 음성 입력할 수 있는 최대 시간",
      description: "입력란에서 한 번에 말할 수 있는 최대 시간(초)입니다. 한도에 도달하면 말한 내용이 검토용으로 입력란에 남습니다.",
    },
    "models.voice.messageMaxSeconds": {
      label: "음성 메시지 최대 녹음 시간",
      description: "음성 메시지의 최대 길이(초)입니다. Google Chat의 한도는 10분입니다.",
    },
    "models.voice.monthlySeconds": {
      label: "월간 음성 입력 예산(초)",
      description: "조직이 한 달(UTC 기준) 동안 음성 모델로 변환할 수 있는 오디오 길이(초)입니다. 0이면 무제한입니다. 소진하면 월말까지 음성 입력이 거부되고 사유가 표시됩니다. 기기 내 인식은 계산하지 않습니다.",
    },
    "models.voice.onDevice": {
      label: "기기에서 음성 입력 인식",
      description: "브라우저의 기기 내 인식이나 휴대전화 내장 인식 기능을 허용합니다. 오디오와 텍스트 모두 기기 밖으로 나가지 않아 종단 간 암호화된 대화에서 사용할 수 있는 유일한 엔진입니다. 서버는 세션이 있었다는 사실만 기록합니다. 끄면 암호화된 대화에서 음성 입력을 사용할 수 없습니다.",
    },
    "models.voice.silence": {
      label: "말을 멈추면 음성 입력 내용 전송",
      description: "음성 입력을 종료하고 말한 내용을 전송하기까지의 무음 시간(초)입니다. 0이면 잠시 멈춰도 종료하지 않습니다. Google Gemini가 2026년에 말이 멈추면 종료하는 동작을 없애 기본값은 꺼짐입니다. 보통 2초로 설정합니다.",
    },
    "models.voice.tidy": {
      label: "음성 입력 내용 다듬기",
      description: "전송 전에 빠른 텍스트 모델로 스크립트를 다듬을 음성 용도 ID를 입력하세요(예: copilot.voice). 모델에는 말한 내용만 전달합니다. 군더더기와 말을 시작하다 만 부분을 없애고 문장 부호를 바로잡으며 단어를 추가하거나 의미를 바꾸지 않습니다. 사용자는 제안된 결과를 보고 원문으로 되돌릴 수 있습니다. 기본값은 비어 있으며 다듬기는 꺼져 있습니다.",
    },
    "models.voice.vendorService": {
      label: "브라우저 또는 휴대전화 제조사의 음성 입력 서비스",
      description: "브라우저 또는 휴대전화 제조사에 오디오를 보내는 음성 서비스를 허용합니다. 조직이 구성한 서비스가 아니며 처리 지역도 지정되지 않았습니다. 기본값은 꺼짐입니다. 배포 환경의 엔진 목록(models.voice.engines)에 vendor가 있고 여기서 켜야만 사용할 수 있습니다. 종단 간 암호화 대화나 음성을 사내에서만 처리해야 하는 경우에는 절대 사용하지 않습니다.",
    },
    "models.live.maxSeconds": {
      label: "실시간 음성의 발언당 최대 시간(초)",
      description: "통화 중 한 발언을 통째로 음성 모델에 보낼 수 있는 최대 시간(초)입니다. 초과하면 끝까지 읽기 전에 처리를 거부합니다. 녹음된 트랙은 한 구간이 최대 30분입니다.",
    },
    "models.budget.ownWorkMonthlyLimit": {
      label: "1인당 에이전트 자율 작업 월 예산(USD)",
      description: "개인별 에이전트 자율 작업 비용의 월 상한입니다. 일일 호출 횟수 제한도 적용됩니다. 비워 두면 이 항목의 비용을 제한하지 않습니다.",
    },
    "models.budget.conversationMonthlyLimit": {
      label: "1인당 에이전트 대화 월 예산(USD)",
      description: "대화 중 도구 호출을 포함해 개인별 에이전트 대화 비용에 적용되는 월 상한입니다. 비워 두면 이 항목의 비용을 제한하지 않습니다.",
    },
  },
  "fr-FR": {
    "models.allowance.docStyleImitation": {
      label: "Quota IA pour imiter la mise en forme ou le style rédactionnel (par mois)",
      description: "Nombre de fois par mois civil (UTC) où chaque personne peut rédiger un brouillon en imitant la structure ou le style d’un document exemple. Par défaut, 30, selon le quota mensuel publié pour Google Workspace Business Plus. Réglez sur 0 pour suspendre.",
    },
    "models.allowance.imageGeneration": {
      label: "Quota IA pour la génération d’images (par mois)",
      description: "Nombre d’images que chaque personne peut générer via des modèles d’image par mois civil (UTC). Par défaut, 30, selon le quota mensuel partagé publié pour la génération d’images premium de Google Workspace Business Plus. Réglez sur 0 pour suspendre.",
    },
    "models.allowance.presentationGeneration": {
      label: "Quota IA pour la génération de présentations (par jour)",
      description: "Nombre de présentations que chaque personne peut générer à partir d’un plan approuvé par jour civil (UTC). Par défaut, 20, selon le quota quotidien publié pour Google Workspace Business Plus. Réglez sur 0 pour suspendre.",
    },
    "models.allowance.sheetGeneration": {
      label: "Quota IA pour la création et la révision de feuilles de calcul (par mois)",
      description: "Nombre de fois par mois civil (UTC) où chaque personne peut créer ou réviser des feuilles de calcul avec un modèle. Par défaut, 100, selon le quota mensuel publié pour Google Workspace Business Plus. Réglez sur 0 pour suspendre.",
    },
    "models.allowance.sheetCanvas": {
      label: "Quota IA pour la création de canevas de feuilles de calcul (par mois)",
      description: "Nombre de fois par mois civil (UTC) où chaque personne peut générer ou affiner un canevas de feuille de calcul avec un modèle. Par défaut, 60, selon le quota mensuel publié pour Google Workspace Business Plus. Réglez sur 0 pour suspendre.",
    },
    "models.allowance.pdfSpokenSummary": {
      label: "Quota IA pour les résumés audio de PDF (par jour)",
      description: "Nombre de résumés audio de fichiers PDF que chaque personne peut générer par jour civil (UTC). Par défaut, 20, selon le quota quotidien publié pour Google Workspace Business Plus. Réglez sur 0 pour suspendre.",
    },
    "models.allowance.driveOrganize": {
      label: "Quota IA pour le classement des fichiers Drive par un modèle (par mois)",
      description: "Nombre de fois par mois civil (UTC) où chaque personne peut prévisualiser un plan de classement des fichiers Drive proposé par l’IA. Par défaut, 30, selon le quota mensuel publié pour Google Workspace Business Plus. Réglez sur 0 pour suspendre.",
    },
    "models.budget.interactive": {
      label: "Tâches interactives après épuisement du budget des modèles d’IA",
      description: "Une fois le budget ou le quota épuisé, refusez les appels en attente comme les traitements par lots ou avertissez la personne et continuez. Le refus est plus strict.",
      options: { "refuse": "Refuser", "warn": "Avertir et continuer" },
    },
    "models.budget.meetingLimit": {
      label: "Budget IA par réunion (USD)",
      description: "Plafond strict des dépenses de l’agent hôte par réunion (modèles, transcription en direct et voix). Si le champ est vide, le budget agent de la personne qui l’a désigné s’applique.",
    },
    "models.budget.monthlyLimit": {
      label: "Budget mensuel des modèles d’IA (USD)",
      description: "Coût estimé des appels de l’organisation sur un mois civil (UTC), selon les tarifs des modèles. Au plafond, les traitements par lots sont refusés avec explication. Les tâches interactives déclenchent un avertissement ou un refus selon le réglage ci-dessous. Vide, aucun budget ne s’applique.",
    },
    "models.budget.personMonthlyLimit": {
      label: "Quota mensuel des modèles d’IA par personne (USD)",
      description: "Même calcul pour les appels de chaque personne. Épuiser son quota ne bloque pas les autres. Laissez vide pour ne pas fixer de quota.",
    },
    "models.budget.spaceMonthlyLimit": {
      label: "Budget IA mensuel par espace (USD)",
      description: "Plafond mensuel strict des dépenses de l’agent gestionnaire dans un espace. Si le champ est vide, le budget agent de la personne qui l’a désigné s’applique.",
    },
    "models.budget.replay": {
      label: "Budget mensuel des réexécutions de modèles d’IA en bac à sable (USD)",
      description: "Plafond mensuel réservé aux réexécutions des versions de configuration IA en bac à sable (section M.4). Affiché dans chaque aperçu des coûts, il est imposé avant et pendant les appels de réexécution. Laissez vide pour ne pas fixer de plafond distinct.",
    },
    "models.budget.warnPercent": {
      label: "Seuil d’alerte des modèles d’IA (% du budget)",
      description: "À partir de ce pourcentage du budget ou du quota, les appels continuent et leurs auteurs sont avertis. 90 est le dernier seuil recommandé par Google Cloud Billing avant épuisement du budget.",
    },
    "models.features.withheld": {
      label: "Fonctionnalités d’IA non proposées",
      description: "Indiquez les ID des fonctionnalités d’IA qu’aucune organisation de ce déploiement ne peut activer (par exemple copilot.assistant). Si elles sont actives, elles s’arrêtent. Chaque organisation peut activer les autres sous Console d’administration › Applications › Modèles et règles d’IA › Fonctionnalités.",
    },
    "models.traces.retentionDays": {
      label: "Conservation des traces d’appels de modèles (jours)",
      description: "Durée en jours de conservation des traces d’appels de modèles après masquage automatique des données sensibles. Elles servent au diagnostic des processus et à l’évaluation des tâches spécialisées, sans recherche par personne.",
    },
    "models.personal.model": {
      label: "Mon modèle d’IA",
      description: "Modèle choisi pour Copilot et l’aide à la rédaction, au format <connexion>/<modèle>. Utilisé si l’organisation autorise le choix individuel et ce modèle. Sinon, le modèle de l’organisation répond et le signale.",
    },
    "models.policy.allowedModels": {
      label: "Modèles d’IA autorisés",
      description: "Modèles autorisés pour les usages, les solutions de repli et les membres de l’organisation, au format <connexion>/<modèle>. Par défaut, tous les modèles du déploiement sont permis. L’organisation ne peut en autoriser aucun autre.",
    },
    "models.policy.personalChoice": {
      label: "Choix individuel du modèle d’IA",
      description: "Chacun peut choisir un modèle autorisé pour Copilot et l’aide à la rédaction. Si l’option est désactivée, tout le monde utilise le modèle de l’organisation. Les choix sont conservés et rétablis à la réactivation.",
    },
    "models.policy.memberKeys": {
      label: "Clés API personnelles pour les modèles d’IA",
      description: "Permet aux membres sélectionnés d’utiliser leurs clés personnelles des fournisseurs choisis dans les discussions avec Copilot. Laissez vide pour désactiver cet accès.",
    },
    "models.policy.privateData": {
      label: "Données des modèles d’IA conservées sur les serveurs de l’entreprise",
      description: "Types de données réservés aux connexions marquées privées sur les machines de l’entreprise (messages, documents, recordings, typed, files). Les appels concernés n’utilisent jamais de fournisseur externe, même en secours. Ils attendent ou échouent en indiquant la raison.",
    },
    "models.speech.maxCharacters": {
      label: "Longueur maximale du texte lu à voix haute",
      description: "Nombre maximal de caractères lus en une fois par un modèle vocal ou par l’appareil. Les textes plus longs sont lus jusqu’à la fin d’une phrase proche de cette limite. L’API vocale d’OpenAI accepte 4096 caractères par requête au maximum.",
    },
    "models.speech.voice": {
      label: "Voix du modèle pour la lecture à voix haute",
      description: "Voix du fournisseur pour la lecture à voix haute. Par défaut, les modèles vocaux Gemini utilisent Zephyr et les autres alloy. L’appareil choisit sa propre voix.",
    },
    "models.voice.companyOnly": {
      label: "Traitement de la voix en interne uniquement",
      description: "L’audio reste sur l’appareil ou passe uniquement par des connexions marquées privées sur les machines de l’entreprise. Aucun modèle vocal cloud n’est appelé et le service du fournisseur n’est pas proposé.",
    },
    "models.voice.ending": {
      label: "Fin de la saisie vocale",
      description: "À la fin, send envoie immédiatement le texte dicté et review le laisse dans la zone de saisie pour modification.",
      options: { "review": "Vérifier avant l’envoi", "send": "Envoyer" },
    },
    "models.voice.engine": {
      label: "Moteur de saisie vocale préféré",
      description: "Premier moteur essayé parmi ceux autorisés. L’organisation peut verrouiller ce choix pour empêcher les sélections individuelles.",
      options: { "device": "Appareil", "server": "Serveur", "vendor": "Service du fournisseur" },
    },
    "models.voice.engines": {
      label: "Moteurs autorisés pour la saisie vocale",
      description: "Définit où la parole peut être transcrite. server utilise un modèle vocal appelé par l’espace de travail. Avec device, la reconnaissance s’effectue sur l’appareil et l’audio y reste. vendor envoie l’audio au fournisseur du navigateur ou du téléphone pour utiliser son service. L’organisation peut restreindre la liste autorisée par le déploiement. La reconnaissance locale et le service du fournisseur ont aussi chacun leur propre interrupteur.",
    },
    "models.voice.language": {
      label: "Langue de saisie vocale",
      description: "Langue de dictée dans les zones de saisie, sous forme de balise comme en-US ou zh-CN. Par défaut, langue de l’interface.",
    },
    "models.voice.maxSeconds": {
      label: "Durée maximale d’une saisie vocale",
      description: "Durée maximale de dictée en une fois dans une zone de saisie, en secondes. Une fois la limite atteinte, le texte y reste pour vérification.",
    },
    "models.voice.messageMaxSeconds": {
      label: "Durée maximale d’enregistrement d’un message vocal",
      description: "Durée maximale d’un message vocal en secondes. La limite de Google Chat est de 10 minutes.",
    },
    "models.voice.monthlySeconds": {
      label: "Budget mensuel de saisie vocale en secondes",
      description: "Secondes d’audio que l’organisation peut transcrire par modèle vocal chaque mois civil (UTC). 0 supprime la limite. Une fois le budget épuisé, la saisie vocale est refusée avec motif jusqu’à la fin du mois. La reconnaissance locale ne compte pas.",
    },
    "models.voice.onDevice": {
      label: "Reconnaissance sur l’appareil pour la saisie vocale",
      description: "Autorise la reconnaissance locale du navigateur ou celle intégrée au téléphone. Ni l’audio ni le texte ne quittent l’appareil. C’est donc le seul moteur utilisable dans une conversation chiffrée de bout en bout. Le serveur enregistre uniquement qu’une session a eu lieu. Si cette option est désactivée, les conversations chiffrées n’ont pas de saisie vocale.",
    },
    "models.voice.silence": {
      label: "Envoyer la saisie vocale quand je cesse de parler",
      description: "Durée de silence en secondes avant de terminer la saisie et d’envoyer le texte dicté. Avec 0, une pause ne termine jamais la saisie. En 2026, Gemini de Google a cessé de s’arrêter lors des pauses. Cette option est donc désactivée par défaut. La durée habituelle est de 2 secondes.",
    },
    "models.voice.tidy": {
      label: "Nettoyage du texte dicté",
      description: "ID des usages vocaux, comme copilot.voice, dont un modèle de texte rapide révise la transcription avant envoi. Il reçoit uniquement les paroles, retire les tics de langage et les faux départs, corrige la ponctuation et préserve le sens sans ajouter de mots. Le résultat est proposé à la personne, qui peut revenir au texte initial. Liste vide par défaut, donc nettoyage désactivé.",
    },
    "models.voice.vendorService": {
      label: "Service de saisie vocale du fournisseur du navigateur ou du téléphone",
      description: "Autorise le service vocal du fournisseur du navigateur ou du téléphone, qui lui transmet l’audio. Votre organisation n’a pas configuré ce service et personne n’a choisi sa région. Il reste désactivé sauf activation ici et n’est proposé que si vendor figure dans models.voice.engines du déploiement. Il est exclu des conversations chiffrées de bout en bout ou si l’audio doit rester dans l’entreprise.",
    },
    "models.live.maxSeconds": {
      label: "Durée maximale d’une prise de parole en direct (secondes)",
      description: "Durée maximale en secondes d’une intervention envoyée en entier au modèle vocal pendant un appel. Au-delà, elle est refusée avant la fin de sa lecture. La fenêtre maximale pour une piste enregistrée est de 30 minutes.",
    },
    "models.budget.ownWorkMonthlyLimit": {
      label: "Budget mensuel par personne pour le travail autonome de l’agent (USD)",
      description: "Plafond mensuel strict pour le travail autonome de l’agent de chaque personne. La limite quotidienne d’appels reste applicable. Laissez vide pour ne pas plafonner ce poste.",
    },
    "models.budget.conversationMonthlyLimit": {
      label: "Budget mensuel par personne pour les conversations avec l’agent (USD)",
      description: "Plafond mensuel strict pour les conversations de chaque personne avec son agent, appels d’outils compris. Laissez vide pour ne pas plafonner ce poste.",
    },
  },
  "de-DE": {
    "models.allowance.docStyleImitation": {
      label: "KI-Kontingent zum Nachahmen von Dokumentformatierung oder Schreibstil (pro Monat)",
      description: "So oft darf jede Person pro Kalendermonat (UTC) Dokumententwürfe nach Struktur oder Schreibstil eines Beispiels erstellen. Standard sind 30 gemäß dem veröffentlichten Monatskontingent von Google Workspace Business Plus. Zum Pausieren 0 einstellen.",
    },
    "models.allowance.imageGeneration": {
      label: "KI-Kontingent für Bilderzeugung (pro Monat)",
      description: "So viele Bilder darf jede Person pro Kalendermonat (UTC) mit Bildmodellen erzeugen. Standard sind 30 gemäß dem veröffentlichten gemeinsamen Monatskontingent für Premium-Bilderzeugung von Google Workspace Business Plus. Zum Pausieren 0 einstellen.",
    },
    "models.allowance.presentationGeneration": {
      label: "KI-Kontingent für die Präsentationserstellung (pro Tag)",
      description: "So viele Präsentationen darf jede Person pro Kalendertag (UTC) aus einer genehmigten Gliederung erstellen. Standard sind 20 gemäß dem veröffentlichten Tageskontingent von Google Workspace Business Plus. Zum Pausieren 0 einstellen.",
    },
    "models.allowance.sheetGeneration": {
      label: "KI-Kontingent zum Erstellen und Überarbeiten von Tabellen (pro Monat)",
      description: "So oft darf jede Person pro Kalendermonat (UTC) mit einem Modell Tabellen erstellen oder überarbeiten. Standard sind 100 gemäß dem veröffentlichten Monatskontingent von Google Workspace Business Plus. Zum Pausieren 0 einstellen.",
    },
    "models.allowance.sheetCanvas": {
      label: "KI-Kontingent zum Erstellen von Tabellen-Canvas (pro Monat)",
      description: "So oft darf jede Person pro Kalendermonat (UTC) mit einem Modell einen Tabellen-Canvas erstellen oder verfeinern. Standard sind 60 gemäß dem veröffentlichten Monatskontingent von Google Workspace Business Plus. Zum Pausieren 0 einstellen.",
    },
    "models.allowance.pdfSpokenSummary": {
      label: "KI-Kontingent für gesprochene PDF-Zusammenfassungen (pro Tag)",
      description: "So viele gesprochene Zusammenfassungen von PDF-Dateien darf jede Person pro Kalendertag (UTC) erstellen. Standard sind 20 gemäß dem veröffentlichten Tageskontingent von Google Workspace Business Plus. Zum Pausieren 0 einstellen.",
    },
    "models.allowance.driveOrganize": {
      label: "KI-Kontingent zum Ordnen von Drive-Dateien per Modell (pro Monat)",
      description: "So oft darf jede Person pro Kalendermonat (UTC) eine Vorschau des KI-Vorschlags zum Ordnen von Drive-Dateien ansehen. Standard sind 30 gemäß dem veröffentlichten Monatskontingent von Google Workspace Business Plus. Zum Pausieren 0 einstellen.",
    },
    "models.budget.interactive": {
      label: "Interaktive Aufgaben bei ausgeschöpftem KI-Modellbudget",
      description: "Ist das Budget oder Kontingent erschöpft, werden Aufrufe, auf die jemand wartet, wie Stapelaufträge abgelehnt oder nach einer Warnung fortgesetzt. Ablehnen ist die strengere Vorgabe.",
      options: { "refuse": "Ablehnen", "warn": "Warnen und fortfahren" },
    },
    "models.budget.meetingLimit": {
      label: "KI-Budget pro Besprechung (USD)",
      description: "Verbindliche Ausgabengrenze des gastgebenden Agenten je Besprechung für Modelle, Livetranskription und Sprache. Ohne Angabe gilt das Agentenbudget der Person, die ihn beauftragt hat.",
    },
    "models.budget.monthlyLimit": {
      label: "Monatsbudget für KI-Modelle (USD)",
      description: "Geschätzte Kosten der Modellaufrufe der Organisation pro Kalendermonat (UTC) laut Modellpreisen. Ist das Budget erreicht, werden Stapelaufträge mit Begründung abgelehnt. Bei interaktiven Aufgaben folgt je nach Einstellung unten eine Warnung oder Ablehnung. Ohne Angabe gilt kein Budget.",
    },
    "models.budget.personMonthlyLimit": {
      label: "Monatliches Kontingent für KI-Modelle pro Person (USD)",
      description: "Dieselbe Berechnung für die Aufrufe jeder Person. Ist ihr Kontingent erschöpft, können andere weiterarbeiten. Ohne Angabe gilt kein Kontingent.",
    },
    "models.budget.spaceMonthlyLimit": {
      label: "Monatliches KI-Budget pro Bereich (USD)",
      description: "Verbindliche monatliche Ausgabengrenze des verwaltenden Agenten in einem Bereich. Ohne Angabe gilt das Agentenbudget der Person, die ihn beauftragt hat.",
    },
    "models.budget.replay": {
      label: "Monatsbudget für Sandbox-Wiedergaben von KI-Modellen (USD)",
      description: "Verbindliche monatliche Ausgabengrenze für Sandbox-Wiedergaben von KI-Konfigurationsversionen (Abschnitt M.4). Sie erscheint in jeder Kostenvorschau und gilt vor und während der Wiedergabeaufrufe. Ohne Angabe gibt es keine separate Wiedergabegrenze.",
    },
    "models.budget.warnPercent": {
      label: "Warnschwelle für KI-Modelle (% des Budgets)",
      description: "Ab diesem Anteil des Budgets oder Kontingents laufen Aufrufe weiter und die aufrufenden Personen werden benachrichtigt. 90 ist die letzte von Google Cloud Billing empfohlene Warnschwelle vor Erreichen des Budgets.",
    },
    "models.features.withheld": {
      label: "Nicht angebotene KI-Funktionen",
      description: "IDs der KI-Funktionen, die keine Organisation dieser Installation aktivieren darf (z. B. copilot.assistant). Bereits aktive Funktionen dieser Liste werden gestoppt. Die übrigen kann jede Organisation unter Admin-Konsole › Apps › KI-Modelle und Richtlinien › Funktionen aktivieren.",
    },
    "models.traces.retentionDays": {
      label: "Aufbewahrung von Modellaufrufspuren (Tage)",
      description: "So viele Tage bleiben Modellaufrufspuren mit automatisch geschwärzten sensiblen Daten für die Prozessdiagnose und die Bewertung von Fachaufgaben erhalten. Abfragen nach einzelnen Personen sind ausgeschlossen.",
    },
    "models.personal.model": {
      label: "Mein KI-Modell",
      description: "Gewähltes Modell für Copilot und die Schreibhilfe im Format <Verbindung>/<Modell>. Es wird verwendet, wenn die Organisation die eigene Wahl und das Modell zulässt. Sonst antwortet das Organisationsmodell mit einem entsprechenden Hinweis.",
    },
    "models.policy.allowedModels": {
      label: "Zugelassene KI-Modelle",
      description: "Modelle für die Einsatzzwecke, Ausweichoptionen und Mitglieder der Organisation im Format <Verbindung>/<Modell>. Ohne Angabe sind alle Modelle der Installation erlaubt. Die Organisation darf nur Modelle aus dieser Liste zulassen.",
    },
    "models.policy.personalChoice": {
      label: "Eigene Wahl des KI-Modells zulassen",
      description: "Jede Person kann für Copilot und die Schreibhilfe ein zugelassenes Modell wählen. Ist die Option aus, verwenden alle das Organisationsmodell. Die persönliche Wahl bleibt gespeichert und gilt nach dem Einschalten wieder.",
    },
    "models.policy.memberKeys": {
      label: "Persönliche API-Schlüssel für KI-Modelle",
      description: "Ausgewählte Mitglieder dürfen in Chats mit Copilot persönliche Schlüssel der gewählten Anbieter verwenden. Leer lassen, um den Zugriff zu deaktivieren.",
    },
    "models.policy.privateData": {
      label: "Auf firmeneigene Server beschränkte Daten für KI-Modelle",
      description: "Datentypen nur für als privat markierte Verbindungen auf firmeneigenen Rechnern (messages, documents, recordings, typed, files). Aufrufe mit diesen Daten nutzen auch im Ersatzfall nie externe Anbieter. Sie warten oder schlagen mit Angabe des Grundes fehl.",
    },
    "models.speech.maxCharacters": {
      label: "Maximale Textlänge beim Vorlesen",
      description: "Maximale Zeichenzahl, die ein Sprachmodell oder das Gerät auf einmal vorliest. Längere Texte enden an einem Satzende nahe der Grenze. Die Sprach-API von OpenAI akzeptiert höchstens 4096 Zeichen pro Anfrage.",
    },
    "models.speech.voice": {
      label: "Modellstimme zum Vorlesen",
      description: "Stimme des Anbieters zum Vorlesen. Ohne Angabe nutzen Gemini-Sprachmodelle Zephyr und andere Modelle alloy. Das Gerät wählt seine eigene Stimme.",
    },
    "models.voice.companyOnly": {
      label: "Spracheingabe nur im Unternehmen verarbeiten",
      description: "Der Ton bleibt auf dem Gerät oder geht nur an als privat markierte Verbindungen auf firmeneigenen Rechnern. Cloud-Sprachmodelle werden nie aufgerufen und der Herstellerdienst wird nicht angeboten.",
    },
    "models.voice.ending": {
      label: "Verhalten am Ende der Spracheingabe",
      description: "Am Ende sendet send das Diktierte sofort. review lässt es zur Bearbeitung im Eingabefeld.",
      options: { "review": "Vor dem Senden prüfen", "send": "Senden" },
    },
    "models.voice.engine": {
      label: "Bevorzugte Engine für die Spracheingabe",
      description: "Diese der erlaubten Engines wird zuerst versucht. Die Organisation kann die Auswahl sperren, um individuelle Einstellungen zu verhindern.",
      options: { "device": "Gerät", "server": "Server", "vendor": "Herstellerdienst" },
    },
    "models.voice.engines": {
      label: "Zulässige Engines für die Spracheingabe",
      description: "Legt fest, wo Sprache in Text umgewandelt werden darf. server nutzt ein vom Arbeitsbereich aufgerufenes Sprachmodell. Bei device bleibt der Ton zur Erkennung auf dem Gerät. vendor sendet ihn an den Dienst des Browser- oder Telefonherstellers. Die Organisation kann die bei der Bereitstellung erlaubte Auswahl weiter einschränken. Für die Geräteerkennung und den Herstellerdienst gibt es zusätzlich eigene Schalter.",
    },
    "models.voice.language": {
      label: "Sprache für die Spracheingabe",
      description: "Diktiersprache für Eingabefelder als Tag wie en-US oder zh-CN. Ohne Angabe gilt die Sprache der Benutzeroberfläche.",
    },
    "models.voice.maxSeconds": {
      label: "Höchstdauer einer Spracheingabe",
      description: "Maximale Diktierdauer pro Eingabe in Sekunden. Beim Erreichen der Grenze bleibt der Text zur Prüfung im Eingabefeld.",
    },
    "models.voice.messageMaxSeconds": {
      label: "Maximale Aufnahmedauer einer Sprachnachricht",
      description: "Höchstdauer einer Sprachnachricht in Sekunden. Bei Google Chat liegt die Grenze bei 10 Minuten.",
    },
    "models.voice.monthlySeconds": {
      label: "Monatsbudget für Spracheingabe in Sekunden",
      description: "Audiosekunden, die die Organisation pro Kalendermonat (UTC) von Sprachmodellen transkribieren lassen darf. 0 bedeutet unbegrenzt. Ist das Budget verbraucht, wird die Spracheingabe bis Monatsende mit Begründung abgelehnt. Geräteerkennung zählt nicht mit.",
    },
    "models.voice.onDevice": {
      label: "Spracheingabe mit Erkennung auf dem Gerät",
      description: "Erlaubt die lokale Erkennung des Browsers oder Telefons. Weder Ton noch Text verlassen das Gerät. Daher ist dies die einzige Engine für Ende-zu-Ende-verschlüsselte Unterhaltungen. Der Server erfasst nur, dass eine Sitzung stattfand. Bei deaktivierter Option ist in verschlüsselten Unterhaltungen keine Spracheingabe möglich.",
    },
    "models.voice.silence": {
      label: "Spracheingabe bei Sprechpause senden",
      description: "Sekunden Stille, nach denen die Spracheingabe endet und das Diktierte gesendet wird. Bei 0 endet die Eingabe nie durch eine Pause. Seit 2026 beendet Google Gemini die Eingabe bei Pausen nicht mehr. Daher ist diese Funktion standardmäßig aus. Üblich sind 2 Sekunden.",
    },
    "models.voice.tidy": {
      label: "Diktierten Text bereinigen",
      description: "IDs der Sprachfunktionen, etwa copilot.voice, deren Transkripte ein schnelles Textmodell vor dem Senden bereinigt. Es erhält nur das Gesagte, entfernt Füllwörter und abgebrochene Satzanfänge und korrigiert die Zeichensetzung. Es fügt keine Wörter hinzu und wahrt den Sinn. Der Vorschlag lässt sich auf den Originaltext zurücksetzen. Ohne Eintrag ist die Bereinigung aus.",
    },
    "models.voice.vendorService": {
      label: "Spracheingabe über den Browser- oder Telefonhersteller",
      description: "Erlaubt den Sprachdienst des Browser- oder Telefonherstellers, an den der Ton gesendet wird. Ihre Organisation hat den Dienst nicht eingerichtet und niemand hat die Region gewählt. Er ist nur verfügbar, wenn er hier eingeschaltet ist und die Bereitstellung vendor in models.voice.engines aufführt. Bei Ende-zu-Ende-Verschlüsselung oder wenn Sprache im Unternehmen bleiben muss, wird er nie verwendet.",
    },
    "models.live.maxSeconds": {
      label: "Maximale Dauer eines Live-Sprachbeitrags (Sekunden)",
      description: "Maximale Dauer in Sekunden für einen Gesprächsbeitrag, der als Ganzes ans Sprachmodell geht. Längere Beiträge werden vor dem vollständigen Einlesen abgelehnt. Bei einer aufgenommenen Spur beträgt das längste Zeitfenster 30 Minuten.",
    },
    "models.budget.ownWorkMonthlyLimit": {
      label: "Monatsbudget pro Person für selbstständige Agentenarbeit (USD)",
      description: "Verbindliche Monatsgrenze für die selbstständige Arbeit des Agenten jeder Person. Die tägliche Aufrufgrenze gilt weiterhin. Leer lassen, um diesen Posten nicht zu begrenzen.",
    },
    "models.budget.conversationMonthlyLimit": {
      label: "Monatsbudget pro Person für Gespräche mit dem Agenten (USD)",
      description: "Verbindliche Monatsgrenze für die Gespräche jeder Person mit ihrem Agenten, einschließlich der dabei aufgerufenen Tools. Leer lassen, um diesen Posten nicht zu begrenzen.",
    },
  },
  "es-ES": {
    "models.allowance.docStyleImitation": {
      label: "Cuota de IA para imitar el formato o estilo de un documento (al mes)",
      description: "Veces por mes natural (UTC) que cada persona puede redactar un borrador imitando la estructura o el estilo de un documento de ejemplo. El valor predeterminado es 30, la cuota mensual publicada para Google Workspace Business Plus. Usa 0 para pausar.",
    },
    "models.allowance.imageGeneration": {
      label: "Cuota de IA para generar imágenes (al mes)",
      description: "Imágenes que cada persona puede generar con modelos de imagen por mes natural (UTC). El valor predeterminado es 30, la cuota mensual compartida publicada para la generación de imágenes prémium en Google Workspace Business Plus. Usa 0 para pausar.",
    },
    "models.allowance.presentationGeneration": {
      label: "Cuota de IA para generar presentaciones (al día)",
      description: "Presentaciones que cada persona puede generar a partir de un esquema aprobado por día natural (UTC). El valor predeterminado es 20, la cuota diaria publicada para Google Workspace Business Plus. Usa 0 para pausar.",
    },
    "models.allowance.sheetGeneration": {
      label: "Cuota de IA para generar y revisar hojas de cálculo (al mes)",
      description: "Veces por mes natural (UTC) que cada persona puede generar o revisar hojas de cálculo con un modelo. El valor predeterminado es 100, la cuota mensual publicada para Google Workspace Business Plus. Usa 0 para pausar.",
    },
    "models.allowance.sheetCanvas": {
      label: "Cuota de IA para crear lienzos de hojas de cálculo (al mes)",
      description: "Veces por mes natural (UTC) que cada persona puede generar o mejorar un lienzo de hoja de cálculo con un modelo. El valor predeterminado es 60, la cuota mensual publicada para Google Workspace Business Plus. Usa 0 para pausar.",
    },
    "models.allowance.pdfSpokenSummary": {
      label: "Cuota de IA para resúmenes de PDF en audio (al día)",
      description: "Resúmenes en audio de archivos PDF que cada persona puede generar por día natural (UTC). El valor predeterminado es 20, la cuota diaria publicada para Google Workspace Business Plus. Usa 0 para pausar.",
    },
    "models.allowance.driveOrganize": {
      label: "Cuota de IA para organizar archivos de Drive con un modelo (al mes)",
      description: "Veces por mes natural (UTC) que cada persona puede previsualizar un plan de organización de archivos de Drive con ayuda de IA. El valor predeterminado es 30, la cuota mensual publicada para Google Workspace Business Plus. Usa 0 para pausar.",
    },
    "models.budget.interactive": {
      label: "Tareas interactivas al agotar el presupuesto de modelos de IA",
      description: "Al agotar el presupuesto o la cuota, rechaza las llamadas que alguien espera como las tareas por lotes o avisa y continúa. Rechazar es la opción más estricta.",
      options: { "refuse": "Rechazar", "warn": "Avisar y continuar" },
    },
    "models.budget.meetingLimit": {
      label: "Presupuesto de IA por reunión (USD)",
      description: "Límite estricto de gasto del agente anfitrión por reunión en modelos, transcripción en directo y voz. Si se deja en blanco, se aplica el presupuesto de agente de quien lo designó.",
    },
    "models.budget.monthlyLimit": {
      label: "Presupuesto mensual para modelos de IA (USD)",
      description: "Coste estimado de las llamadas de la organización por mes natural (UTC) según las tarifas de los modelos. Al alcanzar el presupuesto se rechazan las tareas por lotes indicando el motivo. Para las interactivas se avisa o se rechazan según el ajuste inferior. En blanco, no hay límite de presupuesto.",
    },
    "models.budget.personMonthlyLimit": {
      label: "Cuota mensual de modelos de IA por persona (USD)",
      description: "Se aplica el mismo cálculo a las llamadas de cada persona. Agotar la cuota no afecta a los demás. Déjalo en blanco para no fijar cuota.",
    },
    "models.budget.spaceMonthlyLimit": {
      label: "Presupuesto mensual de IA por espacio (USD)",
      description: "Límite mensual estricto de gasto del agente que gestiona un espacio, por espacio. Si se deja en blanco, se aplica el presupuesto de agente de quien lo designó.",
    },
    "models.budget.replay": {
      label: "Presupuesto mensual para reproducir modelos de IA en un entorno aislado (USD)",
      description: "Límite mensual estricto para reproducir versiones de la configuración de IA en un entorno aislado (apartado M.4). Se muestra en cada vista previa del coste y se aplica antes y durante las llamadas de reproducción. En blanco, no hay un límite específico para las reproducciones.",
    },
    "models.budget.warnPercent": {
      label: "Umbral de aviso de modelos de IA (% del presupuesto)",
      description: "Al llegar a este porcentaje del presupuesto o de la cuota, las llamadas continúan y se avisa a quien las realiza. 90 es el último umbral que recomienda Google Cloud Billing antes de agotar el presupuesto.",
    },
    "models.features.withheld": {
      label: "Funciones de IA no disponibles",
      description: "ID de las funciones de IA que ninguna organización de este despliegue puede activar (por ejemplo, copilot.assistant). Si están activas, se detienen. Cada organización puede activar las demás en Consola de administración › Aplicaciones › Modelos y políticas de IA › Funciones.",
    },
    "models.traces.retentionDays": {
      label: "Conservación de trazas de llamadas a modelos (días)",
      description: "Días que se conservan las trazas de llamadas a modelos con datos sensibles ocultos automáticamente. Sirven para diagnosticar procesos y evaluar tareas especializadas, sin consultas por persona.",
    },
    "models.personal.model": {
      label: "Mi modelo de IA",
      description: "Modelo elegido para Copilot y la ayuda de escritura, en formato <conexión>/<modelo>. Se usa si la organización permite la elección individual y el modelo. De lo contrario responde el modelo de la organización y se te avisa.",
    },
    "models.policy.allowedModels": {
      label: "Modelos de IA permitidos",
      description: "Modelos permitidos para los usos, las alternativas y los miembros de la organización, en formato <conexión>/<modelo>. Por defecto se permiten todos los del despliegue. La organización solo puede autorizar modelos de esa lista.",
    },
    "models.policy.personalChoice": {
      label: "Permitir que cada persona elija su modelo de IA",
      description: "Cada persona puede elegir un modelo permitido para Copilot y la ayuda de escritura. Si se desactiva, todos usan el modelo de la organización. Se guarda la elección personal y se recupera al reactivar la opción.",
    },
    "models.policy.memberKeys": {
      label: "Claves de API personales para modelos de IA",
      description: "Permite a los miembros seleccionados usar claves personales de los proveedores elegidos en chats con Copilot. Déjalo en blanco para desactivar el acceso.",
    },
    "models.policy.privateData": {
      label: "Datos de modelos de IA restringidos a los servidores de la empresa",
      description: "Tipos de datos que solo se envían a conexiones marcadas como privadas en equipos de la empresa (messages, documents, recordings, typed, files). Estas llamadas nunca usan proveedores externos, ni como alternativa. Esperan o fallan e indican el motivo.",
    },
    "models.speech.maxCharacters": {
      label: "Longitud máxima del texto leído en voz alta",
      description: "Máximo de caracteres que el modelo de voz o el dispositivo lee de una vez. Si el texto es más largo, se lee hasta un final de frase cercano al límite. La API de voz de OpenAI admite hasta 4096 caracteres por solicitud.",
    },
    "models.speech.voice": {
      label: "Voz del modelo para la lectura en voz alta",
      description: "Voz del proveedor para leer en voz alta. Por defecto, los modelos de voz Gemini usan Zephyr y los demás, alloy. El dispositivo elige su propia voz.",
    },
    "models.voice.companyOnly": {
      label: "Procesar la voz solo en la empresa",
      description: "El audio permanece en el dispositivo o se envía solo a conexiones marcadas como privadas en equipos propios de la empresa. Nunca se llama a un modelo de voz en la nube ni se ofrece el servicio del fabricante.",
    },
    "models.voice.ending": {
      label: "Al terminar la entrada de voz",
      description: "Al terminar, send envía lo dictado de inmediato y review lo deja en el cuadro de texto para editarlo.",
      options: { "review": "Revisar antes de enviar", "send": "Enviar" },
    },
    "models.voice.engine": {
      label: "Motor de entrada de voz preferido",
      description: "Es el primer motor que se prueba entre los permitidos. La organización puede bloquear la selección individual.",
      options: { "device": "Dispositivo", "server": "Servidor", "vendor": "Servicio del fabricante" },
    },
    "models.voice.engines": {
      label: "Motores permitidos para la entrada de voz",
      description: "Define dónde se puede transcribir la voz. server usa un modelo de voz que invoca el espacio de trabajo. Con device, el reconocimiento se hace en el dispositivo y el audio no sale de él. vendor envía el audio al servicio del fabricante del navegador o del teléfono. La organización puede reducir la lista permitida en el despliegue. El reconocimiento local y el servicio del fabricante también tienen interruptores independientes.",
    },
    "models.voice.language": {
      label: "Idioma de la entrada de voz",
      description: "Idioma de dictado en los cuadros de texto, con una etiqueta como en-US o zh-CN. Si no se indica, se usa el de la interfaz.",
    },
    "models.voice.maxSeconds": {
      label: "Duración máxima de una entrada de voz",
      description: "Segundos máximos de dictado continuo en un cuadro de texto. Al llegar al límite, el texto permanece allí para revisarlo.",
    },
    "models.voice.messageMaxSeconds": {
      label: "Duración máxima de grabación de un mensaje de voz",
      description: "Duración máxima del mensaje de voz en segundos. El límite de Google Chat es de 10 minutos.",
    },
    "models.voice.monthlySeconds": {
      label: "Presupuesto mensual de entrada de voz en segundos",
      description: "Segundos de audio que la organización puede transcribir con modelos de voz por mes natural (UTC). 0 elimina el límite. Al agotarse, la entrada de voz se rechaza hasta fin de mes y se explica el motivo. El reconocimiento en el dispositivo no cuenta.",
    },
    "models.voice.onDevice": {
      label: "Reconocimiento en el dispositivo para la entrada de voz",
      description: "Permite el reconocimiento local del navegador o el integrado en el teléfono. Ni el audio ni el texto salen del dispositivo, por lo que es el único motor que se puede usar en conversaciones cifradas de extremo a extremo. El servidor solo registra que hubo una sesión. Si se desactiva, las conversaciones cifradas no tienen entrada de voz.",
    },
    "models.voice.silence": {
      label: "Enviar la entrada de voz cuando deje de hablar",
      description: "Segundos de silencio antes de terminar la entrada de voz y enviar lo dictado. Con 0, las pausas nunca terminan la entrada. En 2026, Gemini de Google dejó de finalizar la entrada al detectar pausas, por lo que esta opción está desactivada por defecto. Lo habitual son 2 segundos.",
    },
    "models.voice.tidy": {
      label: "Pulir el texto dictado",
      description: "ID de los usos de voz, como copilot.voice, cuyas transcripciones pule un modelo de texto rápido antes del envío. Solo recibe lo dicho, elimina muletillas y comienzos fallidos y corrige la puntuación sin añadir palabras ni cambiar el sentido. El usuario ve una propuesta y puede recuperar el original. Por defecto está vacío y no se aplica la revisión.",
    },
    "models.voice.vendorService": {
      label: "Servicio de entrada de voz del fabricante del navegador o del teléfono",
      description: "Permite el servicio de voz del fabricante del navegador o teléfono, que recibe el audio. Tu organización no ha configurado el servicio y nadie ha elegido su región. Está desactivado salvo que lo actives aquí y solo se ofrece si el despliegue incluye vendor en models.voice.engines. Nunca se usa en conversaciones cifradas de extremo a extremo ni si el audio debe permanecer en la empresa.",
    },
    "models.live.maxSeconds": {
      label: "Duración máxima por intervención en directo (segundos)",
      description: "Duración máxima en segundos de una intervención enviada entera al modelo de voz durante una llamada. Si la supera, se rechaza antes de terminar de leerla. El intervalo máximo de una pista grabada es de 30 minutos.",
    },
    "models.budget.ownWorkMonthlyLimit": {
      label: "Presupuesto mensual por persona para el trabajo autónomo del agente (USD)",
      description: "Límite mensual estricto para el trabajo autónomo del agente de cada persona. También se aplica el límite diario de llamadas. Déjalo en blanco para no limitar esta partida.",
    },
    "models.budget.conversationMonthlyLimit": {
      label: "Presupuesto mensual por persona para conversaciones con el agente (USD)",
      description: "Límite mensual estricto para las conversaciones de cada persona con su agente, incluidas las llamadas a herramientas durante la conversación. Déjalo en blanco para no limitar esta partida.",
    },
  },
  "ca-ES": {
    "models.allowance.docStyleImitation": {
      label: "Quota d’IA per imitar el format o l’estil d’un document (al mes)",
      description: "Vegades per mes natural (UTC) que cada persona pot redactar un esborrany imitant l’estructura o l’estil d’un document de mostra. El valor predeterminat és 30, la quota mensual publicada per a Google Workspace Business Plus. Posa-hi 0 per posar-ho en pausa.",
    },
    "models.allowance.imageGeneration": {
      label: "Quota d’IA per generar imatges (al mes)",
      description: "Imatges que cada persona pot generar amb models d’imatge per mes natural (UTC). El valor predeterminat és 30, la quota mensual compartida publicada per a la generació d’imatges prèmium a Google Workspace Business Plus. Posa-hi 0 per posar-ho en pausa.",
    },
    "models.allowance.presentationGeneration": {
      label: "Quota d’IA per generar presentacions (al dia)",
      description: "Presentacions que cada persona pot generar a partir d’un esquema aprovat per dia natural (UTC). El valor predeterminat és 20, la quota diària publicada per a Google Workspace Business Plus. Posa-hi 0 per posar-ho en pausa.",
    },
    "models.allowance.sheetGeneration": {
      label: "Quota d’IA per generar i revisar fulls de càlcul (al mes)",
      description: "Vegades per mes natural (UTC) que cada persona pot generar o revisar fulls de càlcul amb un model. El valor predeterminat és 100, la quota mensual publicada per a Google Workspace Business Plus. Posa-hi 0 per posar-ho en pausa.",
    },
    "models.allowance.sheetCanvas": {
      label: "Quota d’IA per crear llenços de fulls de càlcul (al mes)",
      description: "Vegades per mes natural (UTC) que cada persona pot generar o millorar un llenç de full de càlcul amb un model. El valor predeterminat és 60, la quota mensual publicada per a Google Workspace Business Plus. Posa-hi 0 per posar-ho en pausa.",
    },
    "models.allowance.pdfSpokenSummary": {
      label: "Quota d’IA per a resums de PDF en àudio (al dia)",
      description: "Resums en àudio de fitxers PDF que cada persona pot generar per dia natural (UTC). El valor predeterminat és 20, la quota diària publicada per a Google Workspace Business Plus. Posa-hi 0 per posar-ho en pausa.",
    },
    "models.allowance.driveOrganize": {
      label: "Quota d’IA per organitzar fitxers de Drive amb un model (al mes)",
      description: "Vegades per mes natural (UTC) que cada persona pot previsualitzar un pla d’organització de fitxers de Drive amb l’ajuda de la IA. El valor predeterminat és 30, la quota mensual publicada per a Google Workspace Business Plus. Posa-hi 0 per posar-ho en pausa.",
    },
    "models.budget.interactive": {
      label: "Tasques interactives en esgotar el pressupost dels models d’IA",
      description: "En esgotar el pressupost o la quota, rebutja les crides que algú espera com les tasques per lots o avisa i continua. Rebutjar és l’opció més estricta.",
      options: { "refuse": "Rebutja", "warn": "Avisa i continua" },
    },
    "models.budget.meetingLimit": {
      label: "Pressupost d’IA per reunió (USD)",
      description: "Límit estricte de despesa de l’agent amfitrió per reunió en models, transcripció en directe i veu. Si es deixa en blanc, s’aplica el pressupost d’agent de qui l’ha designat.",
    },
    "models.budget.monthlyLimit": {
      label: "Pressupost mensual per a models d’IA (USD)",
      description: "Cost estimat de les crides de l’organització per mes natural (UTC) segons les tarifes dels models. En arribar al pressupost es rebutgen les tasques per lots indicant-ne el motiu. Per a les interactives s’avisa o es rebutgen segons l’opció de sota. En blanc, no hi ha límit de pressupost.",
    },
    "models.budget.personMonthlyLimit": {
      label: "Quota mensual de models d’IA per persona (USD)",
      description: "S’aplica el mateix càlcul a les crides de cada persona. Esgotar la quota no afecta la resta. Deixa-ho en blanc per no fixar quota.",
    },
    "models.budget.spaceMonthlyLimit": {
      label: "Pressupost mensual d’IA per espai (USD)",
      description: "Límit mensual estricte de despesa de l’agent gestor en un sol espai. Si es deixa en blanc, s’aplica el pressupost d’agent de qui l’ha designat.",
    },
    "models.budget.replay": {
      label: "Pressupost mensual per reproduir models d’IA en un entorn aïllat (USD)",
      description: "Límit mensual estricte per reproduir versions de la configuració d’IA en un entorn aïllat (apartat M.4). Es mostra a cada previsualització del cost i s’aplica abans i durant les crides de reproducció. En blanc, no hi ha un límit específic per a les reproduccions.",
    },
    "models.budget.warnPercent": {
      label: "Llindar d’avís dels models d’IA (% del pressupost)",
      description: "En arribar a aquest percentatge del pressupost o de la quota, les crides continuen i s’avisa qui les fa. 90 és el darrer llindar recomanat per Google Cloud Billing abans d’esgotar el pressupost.",
    },
    "models.features.withheld": {
      label: "Funcions d’IA no disponibles",
      description: "ID de les funcions d’IA que cap organització d’aquest desplegament no pot activar (per exemple, copilot.assistant). Si estan actives, s’aturen. Cada organització pot activar les altres a Consola d’administració › Aplicacions › Models i polítiques d’IA › Funcions.",
    },
    "models.traces.retentionDays": {
      label: "Conservació de traces de crides a models (dies)",
      description: "Dies que es conserven les traces de crides a models amb les dades sensibles ocultes automàticament. Serveixen per diagnosticar processos i avaluar tasques especialitzades, sense consultes per persona.",
    },
    "models.personal.model": {
      label: "El meu model d’IA",
      description: "Model triat per a Copilot i l’ajuda a la redacció, en format <connexió>/<model>. Es fa servir si l’organització permet la tria individual i el model. En cas contrari respon el model de l’organització i se t’avisa.",
    },
    "models.policy.allowedModels": {
      label: "Models d’IA permesos",
      description: "Models permesos per als usos, les alternatives i els membres de l’organització, en format <connexió>/<model>. Per defecte es permeten tots els del desplegament. L’organització només pot autoritzar models d’aquesta llista.",
    },
    "models.policy.personalChoice": {
      label: "Permet que cadascú triï el seu model d’IA",
      description: "Cadascú pot triar un model permès per a Copilot i l’ajuda a la redacció. Si es desactiva, tothom fa servir el model de l’organització. Es desa la tria personal i es recupera quan es reactiva l’opció.",
    },
    "models.policy.memberKeys": {
      label: "Claus d’API personals per als models d’IA",
      description: "Permet als membres seleccionats fer servir claus personals dels proveïdors triats als xats amb Copilot. Deixa-ho en blanc per desactivar l’accés.",
    },
    "models.policy.privateData": {
      label: "Dades dels models d’IA restringides als servidors de l’empresa",
      description: "Tipus de dades que només s’envien a connexions marcades com a privades en equips de l’empresa (messages, documents, recordings, typed, files). Aquestes crides mai no fan servir proveïdors externs, ni com a alternativa. Esperen o fallen i n’indiquen el motiu.",
    },
    "models.speech.maxCharacters": {
      label: "Longitud màxima del text llegit en veu alta",
      description: "Màxim de caràcters que el model de veu o el dispositiu llegeix d’una vegada. Si el text és més llarg, es llegeix fins a un final de frase proper al límit. L’API de veu d’OpenAI admet fins a 4096 caràcters per sol·licitud.",
    },
    "models.speech.voice": {
      label: "Veu del model per a la lectura en veu alta",
      description: "Veu del proveïdor per llegir en veu alta. Per defecte, els models de veu Gemini fan servir Zephyr i la resta, alloy. El dispositiu tria la seva veu.",
    },
    "models.voice.companyOnly": {
      label: "Processa la veu només a l’empresa",
      description: "L’àudio queda al dispositiu o s’envia només a connexions marcades com a privades en equips propis de l’empresa. No es crida mai cap model de veu al núvol ni s’ofereix el servei del fabricant.",
    },
    "models.voice.ending": {
      label: "En acabar l’entrada de veu",
      description: "En acabar, send envia el dictat de seguida i review el deixa al quadre de text per editar-lo.",
      options: { "review": "Revisa abans d’enviar", "send": "Envia" },
    },
    "models.voice.engine": {
      label: "Motor d’entrada de veu preferit",
      description: "És el primer motor que es prova entre els permesos. L’organització pot bloquejar la selecció individual.",
      options: { "device": "Dispositiu", "server": "Servidor", "vendor": "Servei del fabricant" },
    },
    "models.voice.engines": {
      label: "Motors permesos per a l’entrada de veu",
      description: "Defineix on es pot transcriure la veu. server fa servir un model de veu que invoca l’espai de treball. Amb device, el reconeixement es fa al dispositiu i l’àudio no en surt. vendor envia l’àudio al servei del fabricant del navegador o del telèfon. L’organització pot restringir la llista permesa pel desplegament. El reconeixement local i el servei del fabricant també tenen interruptors independents.",
    },
    "models.voice.language": {
      label: "Idioma de l’entrada de veu",
      description: "Idioma de dictat als quadres de text, amb una etiqueta com en-US o zh-CN. Si no s’indica, es fa servir el de la interfície.",
    },
    "models.voice.maxSeconds": {
      label: "Durada màxima d’una entrada de veu",
      description: "Segons màxims de dictat continu en un quadre de text. En arribar al límit, el text hi queda per revisar-lo.",
    },
    "models.voice.messageMaxSeconds": {
      label: "Durada màxima de gravació d’un missatge de veu",
      description: "Durada màxima del missatge de veu en segons. El límit de Google Chat és de 10 minuts.",
    },
    "models.voice.monthlySeconds": {
      label: "Pressupost mensual d’entrada de veu en segons",
      description: "Segons d’àudio que l’organització pot transcriure amb models de veu per mes natural (UTC). 0 elimina el límit. En esgotar-se, es rebutja l’entrada de veu fins a final de mes i se n’explica el motiu. El reconeixement al dispositiu no compta.",
    },
    "models.voice.onDevice": {
      label: "Reconeixement al dispositiu per a l’entrada de veu",
      description: "Permet el reconeixement local del navegador o l’integrat al telèfon. Ni l’àudio ni el text surten del dispositiu, de manera que és l’únic motor que es pot usar en converses xifrades d’extrem a extrem. El servidor només registra que hi ha hagut una sessió. Si es desactiva, les converses xifrades no tenen entrada de veu.",
    },
    "models.voice.silence": {
      label: "Envia l’entrada de veu quan deixi de parlar",
      description: "Segons de silenci abans d’acabar l’entrada de veu i enviar el dictat. Amb 0, cap pausa no acaba l’entrada. El 2026, Gemini de Google va deixar d’acabar l’entrada durant les pauses. Per això, l’opció està desactivada per defecte. El valor habitual és de 2 segons.",
    },
    "models.voice.tidy": {
      label: "Poleix el text dictat",
      description: "ID dels usos de veu, com copilot.voice, les transcripcions dels quals poleix un model de text ràpid abans d’enviar-les. Només rep el que s’ha dit, elimina falques i inicis fallits i corregeix la puntuació sense afegir paraules ni canviar el sentit. La persona veu una proposta i pot tornar a l’original. Per defecte és buit i no s’aplica la revisió.",
    },
    "models.voice.vendorService": {
      label: "Servei d’entrada de veu del fabricant del navegador o del telèfon",
      description: "Permet el servei de veu del fabricant del navegador o telèfon, que rep l’àudio. L’organització no ha configurat el servei i ningú n’ha triat la regió. Està desactivat tret que l’activis aquí i només s’ofereix si el desplegament inclou vendor a models.voice.engines. No s’utilitza mai en converses xifrades d’extrem a extrem ni si l’àudio ha de quedar a l’empresa.",
    },
    "models.live.maxSeconds": {
      label: "Durada màxima per intervenció en directe (segons)",
      description: "Durada màxima en segons d’una intervenció enviada sencera al model de veu durant una trucada. Si la supera, es rebutja abans d’acabar de llegir-la. L’interval màxim d’una pista gravada és de 30 minuts.",
    },
    "models.budget.ownWorkMonthlyLimit": {
      label: "Pressupost mensual per persona per al treball autònom de l’agent (USD)",
      description: "Límit mensual estricte per al treball autònom de l’agent de cada persona. També s’aplica el límit diari de crides. Deixa-ho en blanc per no limitar aquesta partida.",
    },
    "models.budget.conversationMonthlyLimit": {
      label: "Pressupost mensual per persona per a converses amb l’agent (USD)",
      description: "Límit mensual estricte per a les converses de cada persona amb el seu agent, incloses les crides a eines durant la conversa. Deixa-ho en blanc per no limitar aquesta partida.",
    },
  },
  "it-IT": {
    "models.allowance.docStyleImitation": {
      label: "Quota IA per imitare la formattazione o lo stile di scrittura (al mese)",
      description: "Numero di volte per mese di calendario (UTC) in cui ogni persona può creare una bozza imitando la struttura o lo stile di un documento di esempio. Il valore predefinito è 30, la quota mensile pubblicata per Google Workspace Business Plus. Imposta 0 per sospendere.",
    },
    "models.allowance.imageGeneration": {
      label: "Quota IA per la generazione di immagini (al mese)",
      description: "Numero di immagini che ogni persona può generare con modelli di immagine per mese di calendario (UTC). Il valore predefinito è 30, la quota mensile condivisa pubblicata per la generazione di immagini premium in Google Workspace Business Plus. Imposta 0 per sospendere.",
    },
    "models.allowance.presentationGeneration": {
      label: "Quota IA per la generazione di presentazioni (al giorno)",
      description: "Numero di presentazioni che ogni persona può generare da uno schema approvato per giorno di calendario (UTC). Il valore predefinito è 20, la quota giornaliera pubblicata per Google Workspace Business Plus. Imposta 0 per sospendere.",
    },
    "models.allowance.sheetGeneration": {
      label: "Quota IA per generare e rivedere fogli di lavoro (al mese)",
      description: "Numero di volte per mese di calendario (UTC) in cui ogni persona può generare o rivedere fogli di lavoro con un modello. Il valore predefinito è 100, la quota mensile pubblicata per Google Workspace Business Plus. Imposta 0 per sospendere.",
    },
    "models.allowance.sheetCanvas": {
      label: "Quota IA per la creazione di aree per fogli di lavoro (al mese)",
      description: "Numero di volte per mese di calendario (UTC) in cui ogni persona può creare o perfezionare un’area per fogli di lavoro con un modello. Il valore predefinito è 60, la quota mensile pubblicata per Google Workspace Business Plus. Imposta 0 per sospendere.",
    },
    "models.allowance.pdfSpokenSummary": {
      label: "Quota IA per riepiloghi audio di PDF (al giorno)",
      description: "Numero di riepiloghi audio di file PDF che ogni persona può generare per giorno di calendario (UTC). Il valore predefinito è 20, la quota giornaliera pubblicata per Google Workspace Business Plus. Imposta 0 per sospendere.",
    },
    "models.allowance.driveOrganize": {
      label: "Quota IA per organizzare i file di Drive con un modello (al mese)",
      description: "Numero di volte per mese di calendario (UTC) in cui ogni persona può vedere in anteprima un piano di organizzazione dei file di Drive proposto dall’IA. Il valore predefinito è 30, la quota mensile pubblicata per Google Workspace Business Plus. Imposta 0 per sospendere.",
    },
    "models.budget.interactive": {
      label: "Attività interattive a budget dei modelli di IA esaurito",
      description: "Esaurito il budget o la quota, rifiuta le chiamate attese da una persona come le attività in batch oppure avvisa e continua. Il rifiuto è più restrittivo.",
      options: { "refuse": "Rifiuta", "warn": "Avvisa e continua" },
    },
    "models.budget.meetingLimit": {
      label: "Budget IA per riunione (USD)",
      description: "Limite tassativo di spesa dell’agente che ospita la riunione per modelli, trascrizione in tempo reale e voce nella singola riunione. Se vuoto, si applica il budget per l’agente di chi lo ha incaricato.",
    },
    "models.budget.monthlyLimit": {
      label: "Budget mensile per i modelli di IA (USD)",
      description: "Costo stimato delle chiamate dell’organizzazione per mese di calendario (UTC) in base ai prezzi dei modelli. Esaurito il budget, le attività in batch sono rifiutate con una spiegazione. Per quelle interattive si mostra un avviso o si rifiuta in base all’opzione sotto. Se vuoto, nessun limite di budget.",
    },
    "models.budget.personMonthlyLimit": {
      label: "Quota mensile per i modelli di IA a persona (USD)",
      description: "Stesso calcolo per le chiamate di ogni persona. Esaurire la propria quota non blocca gli altri. Lascia vuoto per non impostare una quota.",
    },
    "models.budget.spaceMonthlyLimit": {
      label: "Budget IA mensile per spazio (USD)",
      description: "Limite mensile tassativo di spesa dell’agente che gestisce un singolo spazio. Se vuoto, si applica il budget per l’agente di chi lo ha incaricato.",
    },
    "models.budget.replay": {
      label: "Budget mensile per riproduzioni di modelli di IA in sandbox (USD)",
      description: "Limite mensile tassativo dedicato alla riproduzione delle versioni di configurazione IA in sandbox (sezione M.4). Appare in ogni anteprima dei costi e si applica prima e durante le chiamate di riproduzione. Se vuoto, nessun limite specifico per le riproduzioni.",
    },
    "models.budget.warnPercent": {
      label: "Soglia di avviso per i modelli di IA (% del budget)",
      description: "Da questa percentuale del budget o della quota in poi, le chiamate proseguono e chi le effettua riceve un avviso. 90 è l’ultima soglia consigliata da Google Cloud Billing prima di esaurire il budget.",
    },
    "models.features.withheld": {
      label: "Funzionalità di IA non disponibili",
      description: "ID delle funzionalità di IA che nessuna organizzazione di questa installazione può attivare (ad esempio copilot.assistant). Se già attive, vengono interrotte. Ogni organizzazione può attivare le altre in Console di amministrazione › App › Modelli e criteri di IA › Funzionalità.",
    },
    "models.traces.retentionDays": {
      label: "Conservazione delle tracce delle chiamate ai modelli (giorni)",
      description: "Giorni di conservazione delle tracce delle chiamate ai modelli con dati sensibili oscurati automaticamente. Servono per diagnosticare i processi e valutare le attività specialistiche, senza ricerche per persona.",
    },
    "models.personal.model": {
      label: "Il mio modello di IA",
      description: "Modello scelto per Copilot e l’assistenza alla scrittura, nel formato <connessione>/<modello>. Viene usato se l’organizzazione consente sia la scelta individuale sia il modello. Altrimenti risponde il modello dell’organizzazione e ti avvisa.",
    },
    "models.policy.allowedModels": {
      label: "Modelli di IA consentiti",
      description: "Modelli ammessi per gli usi, le alternative e i membri dell’organizzazione, nel formato <connessione>/<modello>. Per impostazione predefinita sono consentiti tutti i modelli dell’installazione. L’organizzazione può autorizzare solo quelli in elenco.",
    },
    "models.policy.personalChoice": {
      label: "Scelta individuale del modello di IA",
      description: "Ognuno può scegliere un modello consentito per Copilot e l’assistenza alla scrittura. Se l’opzione è disattivata, tutti usano il modello dell’organizzazione. Le scelte restano salvate e si applicano alla riattivazione.",
    },
    "models.policy.memberKeys": {
      label: "Chiavi API personali per i modelli di IA",
      description: "Consente ai membri selezionati di usare le chiavi personali dei fornitori scelti nelle chat con Copilot. Lascia vuoto per disabilitare l’accesso.",
    },
    "models.policy.privateData": {
      label: "Dati dei modelli di IA riservati ai server aziendali",
      description: "Tipi di dati inviati solo a connessioni contrassegnate come private sui computer aziendali (messages, documents, recordings, typed, files). Queste chiamate non usano mai fornitori esterni, nemmeno come alternativa. Attendono o falliscono indicando il motivo.",
    },
    "models.speech.maxCharacters": {
      label: "Lunghezza massima del testo letto ad alta voce",
      description: "Numero massimo di caratteri letti in una volta dal modello vocale o dal dispositivo. Per testi più lunghi la lettura si ferma a fine frase vicino al limite. L’API vocale di OpenAI accetta al massimo 4096 caratteri per richiesta.",
    },
    "models.speech.voice": {
      label: "Voce del modello per la lettura ad alta voce",
      description: "Voce del fornitore per la lettura ad alta voce. Se non indicata, i modelli vocali Gemini usano Zephyr e gli altri alloy. Il dispositivo sceglie la propria voce.",
    },
    "models.voice.companyOnly": {
      label: "Elabora l’input vocale solo in azienda",
      description: "L’audio resta sul dispositivo o viene inviato solo a connessioni contrassegnate come private su macchine dell’azienda. Non si richiama mai un modello vocale cloud e non viene offerto il servizio del produttore.",
    },
    "models.voice.ending": {
      label: "Al termine dell’input vocale",
      description: "Al termine, send invia subito il dettato e review lo lascia nel campo di composizione per modificarlo.",
      options: { "review": "Controlla prima di inviare", "send": "Invia" },
    },
    "models.voice.engine": {
      label: "Motore preferito per l’input vocale",
      description: "È il primo motore provato tra quelli consentiti. L’organizzazione può bloccare la scelta individuale.",
      options: { "device": "Dispositivo", "server": "Server", "vendor": "Servizio del produttore" },
    },
    "models.voice.engines": {
      label: "Motori consentiti per l’input vocale",
      description: "Definisce dove trascrivere la voce. server usa un modello vocale richiamato dall’area di lavoro. Con device il riconoscimento avviene sul dispositivo e l’audio non lo lascia. vendor invia l’audio al servizio del produttore del browser o del telefono. L’organizzazione può restringere l’elenco consentito dalla distribuzione. Il riconoscimento locale e il servizio del produttore hanno anche interruttori separati.",
    },
    "models.voice.language": {
      label: "Lingua dell’input vocale",
      description: "Lingua di dettatura nei campi di composizione, come tag en-US o zh-CN. Se non indicata, si usa la lingua dell’interfaccia.",
    },
    "models.voice.maxSeconds": {
      label: "Durata massima di un input vocale",
      description: "Durata massima in secondi di una singola dettatura. Al limite, il testo rimane nel campo di composizione per la verifica.",
    },
    "models.voice.messageMaxSeconds": {
      label: "Durata massima di registrazione di un messaggio vocale",
      description: "Durata massima del messaggio vocale in secondi. Il limite di Google Chat è di 10 minuti.",
    },
    "models.voice.monthlySeconds": {
      label: "Budget mensile per l’input vocale in secondi",
      description: "Secondi di audio che l’organizzazione può trascrivere con modelli vocali per mese di calendario (UTC). 0 elimina il limite. A esaurimento, l’input vocale viene rifiutato con una motivazione fino a fine mese. Il riconoscimento sul dispositivo non conta.",
    },
    "models.voice.onDevice": {
      label: "Riconoscimento sul dispositivo per l’input vocale",
      description: "Consente il riconoscimento locale del browser o quello integrato nel telefono. Né l’audio né il testo lasciano il dispositivo, quindi è l’unico motore utilizzabile nelle conversazioni con crittografia end-to-end. Il server registra solo che si è svolta una sessione. Se disattivato, le conversazioni crittografate restano senza input vocale.",
    },
    "models.voice.silence": {
      label: "Invia l’input vocale quando smetto di parlare",
      description: "Secondi di silenzio prima di terminare l’input vocale e inviare il dettato. Con 0, le pause non interrompono mai l’input. Nel 2026 Gemini di Google ha smesso di terminare l’input dopo una pausa, quindi questa opzione è disattivata di default. Il valore tipico è 2 secondi.",
    },
    "models.voice.tidy": {
      label: "Rifinisci il testo dettato",
      description: "ID degli usi vocali, come copilot.voice, le cui trascrizioni vengono rifinite da un modello di testo veloce prima dell’invio. Riceve solo le parole pronunciate, elimina intercalari e false partenze e corregge la punteggiatura senza aggiungere parole né cambiare il senso. L’utente vede una proposta e può tornare all’originale. Di norma il campo è vuoto e la revisione è disattivata.",
    },
    "models.voice.vendorService": {
      label: "Servizio di input vocale del produttore del browser o del telefono",
      description: "Consente il servizio vocale del produttore del browser o del telefono, a cui viene inviato l’audio. L’organizzazione non ha configurato il servizio e nessuno ne ha scelto l’area geografica. Rimane disattivato salvo attivazione qui ed è disponibile solo se la distribuzione include vendor in models.voice.engines. Non si usa mai nelle conversazioni con crittografia end-to-end o se l’audio deve restare in azienda.",
    },
    "models.live.maxSeconds": {
      label: "Durata massima di un intervento in diretta (secondi)",
      description: "Durata massima in secondi di un intervento inviato per intero al modello vocale durante una chiamata. Se supera il limite, viene rifiutato prima di completarne la lettura. La finestra massima di una traccia registrata è di 30 minuti.",
    },
    "models.budget.ownWorkMonthlyLimit": {
      label: "Budget mensile a persona per il lavoro autonomo dell’agente (USD)",
      description: "Limite mensile tassativo per il lavoro autonomo dell’agente di ogni persona. Vale anche il limite giornaliero di chiamate. Lascia vuoto per non limitare questa voce.",
    },
    "models.budget.conversationMonthlyLimit": {
      label: "Budget mensile a persona per le conversazioni con l’agente (USD)",
      description: "Limite mensile tassativo per le conversazioni di ogni persona con il proprio agente, incluse le chiamate agli strumenti durante la conversazione. Lascia vuoto per non limitare questa voce.",
    },
  },
  "pt-BR": {
    "models.allowance.docStyleImitation": {
      label: "Cota de IA para imitar formatação ou estilo de escrita de documentos (por mês)",
      description: "Quantas vezes por mês civil (UTC) cada pessoa pode criar um rascunho imitando a estrutura ou o estilo de um documento de exemplo. O padrão é 30, a cota mensal publicada para o Google Workspace Business Plus. Defina 0 para pausar.",
    },
    "models.allowance.imageGeneration": {
      label: "Cota de IA para gerar imagens (por mês)",
      description: "Quantidade de imagens que cada pessoa pode gerar com modelos de imagem por mês civil (UTC). O padrão é 30, a cota mensal compartilhada publicada para geração de imagens premium no Google Workspace Business Plus. Defina 0 para pausar.",
    },
    "models.allowance.presentationGeneration": {
      label: "Cota de IA para gerar apresentações (por dia)",
      description: "Quantidade de apresentações que cada pessoa pode gerar a partir de um roteiro aprovado por dia civil (UTC). O padrão é 20, a cota diária publicada para o Google Workspace Business Plus. Defina 0 para pausar.",
    },
    "models.allowance.sheetGeneration": {
      label: "Cota de IA para gerar e revisar planilhas (por mês)",
      description: "Quantas vezes por mês civil (UTC) cada pessoa pode gerar ou revisar planilhas com um modelo. O padrão é 100, a cota mensal publicada para o Google Workspace Business Plus. Defina 0 para pausar.",
    },
    "models.allowance.sheetCanvas": {
      label: "Cota de IA para criar telas de planilha (por mês)",
      description: "Quantas vezes por mês civil (UTC) cada pessoa pode gerar ou aprimorar uma tela de planilha com um modelo. O padrão é 60, a cota mensal publicada para o Google Workspace Business Plus. Defina 0 para pausar.",
    },
    "models.allowance.pdfSpokenSummary": {
      label: "Cota de IA para resumos de PDF em áudio (por dia)",
      description: "Quantidade de resumos em áudio de arquivos PDF que cada pessoa pode gerar por dia civil (UTC). O padrão é 20, a cota diária publicada para o Google Workspace Business Plus. Defina 0 para pausar.",
    },
    "models.allowance.driveOrganize": {
      label: "Cota de IA para organizar arquivos do Drive com um modelo (por mês)",
      description: "Quantas vezes por mês civil (UTC) cada pessoa pode visualizar a prévia de um plano de organização de arquivos do Drive com ajuda da IA. O padrão é 30, a cota mensal publicada para o Google Workspace Business Plus. Defina 0 para pausar.",
    },
    "models.budget.interactive": {
      label: "Tarefas interativas após esgotar o orçamento dos modelos de IA",
      description: "Quando o orçamento ou a cota acabar, recuse as chamadas que alguém está aguardando como nas tarefas em lote ou avise e continue. Recusar é a opção mais restritiva.",
      options: { "refuse": "Recusar", "warn": "Avisar e continuar" },
    },
    "models.budget.meetingLimit": {
      label: "Orçamento de IA por reunião (USD)",
      description: "Limite obrigatório de gastos do agente anfitrião por reunião com modelos, transcrição ao vivo e voz. Em branco, vale o orçamento de agente de quem o designou.",
    },
    "models.budget.monthlyLimit": {
      label: "Orçamento mensal dos modelos de IA (USD)",
      description: "Custo estimado das chamadas da organização por mês civil (UTC), conforme os preços dos modelos. Ao atingir o orçamento, as tarefas em lote são recusadas com uma explicação. As interativas geram um aviso ou são recusadas conforme a opção abaixo. Em branco, não há limite de orçamento.",
    },
    "models.budget.personMonthlyLimit": {
      label: "Cota mensal de modelos de IA por pessoa (USD)",
      description: "O mesmo cálculo vale para as chamadas de cada pessoa. Esgotar a cota não afeta as demais. Deixe em branco para não definir cota.",
    },
    "models.budget.spaceMonthlyLimit": {
      label: "Orçamento mensal de IA por espaço (USD)",
      description: "Limite mensal obrigatório de gastos do agente gestor em um único espaço. Em branco, vale o orçamento de agente de quem o designou.",
    },
    "models.budget.replay": {
      label: "Orçamento mensal para reproduções de modelos de IA em ambiente isolado (USD)",
      description: "Limite mensal obrigatório para reproduzir versões da configuração de IA em ambiente isolado (seção M.4). Aparece em cada prévia de custo e é aplicado antes e durante as chamadas de reprodução. Em branco, não há limite específico para reproduções.",
    },
    "models.budget.warnPercent": {
      label: "Limite de aviso para modelos de IA (% do orçamento)",
      description: "Ao atingir esse percentual do orçamento ou da cota, as chamadas continuam e quem as faz recebe um aviso. 90 é o último limite recomendado pelo Google Cloud Billing antes de esgotar o orçamento.",
    },
    "models.features.withheld": {
      label: "Recursos de IA não oferecidos",
      description: "IDs dos recursos de IA que nenhuma organização desta implantação pode ativar (por exemplo, copilot.assistant). Se estiverem ativos, esses recursos param de funcionar. Cada organização pode ativar os demais em Console do administrador › Apps › Modelos e políticas de IA › Recursos.",
    },
    "models.traces.retentionDays": {
      label: "Retenção dos rastros de chamadas de modelos (dias)",
      description: "Dias de retenção dos rastros de chamadas de modelos com dados sensíveis ocultados automaticamente. Servem para diagnosticar processos e avaliar tarefas especializadas, sem consultas por pessoa.",
    },
    "models.personal.model": {
      label: "Meu modelo de IA",
      description: "Modelo escolhido para o Copilot e a assistência à escrita, no formato <conexão>/<modelo>. É usado se a organização permitir a escolha individual e o modelo. Caso contrário, o modelo da organização responde e avisa sobre a mudança.",
    },
    "models.policy.allowedModels": {
      label: "Modelos de IA permitidos",
      description: "Modelos permitidos para os usos, as alternativas e os membros da organização, no formato <conexão>/<modelo>. Por padrão, todos os modelos da implantação são permitidos. A organização só pode autorizar modelos dessa lista.",
    },
    "models.policy.personalChoice": {
      label: "Permitir a escolha individual do modelo de IA",
      description: "Cada pessoa pode escolher um modelo permitido para o Copilot e a assistência à escrita. Se a opção for desativada, todos usarão o modelo da organização. As escolhas são salvas e voltam a valer na reativação.",
    },
    "models.policy.memberKeys": {
      label: "Chaves de API pessoais para modelos de IA",
      description: "Permite que membros selecionados usem chaves pessoais dos provedores escolhidos em conversas com o Copilot. Deixe em branco para desativar o acesso.",
    },
    "models.policy.privateData": {
      label: "Dados de modelos de IA restritos aos servidores da empresa",
      description: "Tipos de dados enviados apenas a conexões marcadas como privadas nos equipamentos da empresa (messages, documents, recordings, typed, files). Essas chamadas nunca usam provedores externos, nem como alternativa. Elas aguardam ou falham e informam o motivo.",
    },
    "models.speech.maxCharacters": {
      label: "Tamanho máximo do texto lido em voz alta",
      description: "Máximo de caracteres lidos de uma vez pelo modelo de voz ou dispositivo. Textos mais longos são lidos até o fim de uma frase perto do limite. A API de voz da OpenAI aceita até 4096 caracteres por solicitação.",
    },
    "models.speech.voice": {
      label: "Voz do modelo para leitura em voz alta",
      description: "Voz do provedor para leitura em voz alta. Por padrão, os modelos de fala Gemini usam Zephyr e os demais usam alloy. O dispositivo escolhe sua própria voz.",
    },
    "models.voice.companyOnly": {
      label: "Processar a entrada de voz só na empresa",
      description: "O áudio fica no dispositivo ou só é enviado a conexões marcadas como privadas em máquinas próprias da empresa. Nunca se chama um modelo de voz na nuvem nem se oferece o serviço do fabricante.",
    },
    "models.voice.ending": {
      label: "Ao terminar a entrada de voz",
      description: "Ao terminar, send envia o texto ditado imediatamente e review o deixa na caixa de texto para edição.",
      options: { "review": "Revisar antes de enviar", "send": "Enviar" },
    },
    "models.voice.engine": {
      label: "Mecanismo de entrada de voz preferido",
      description: "É o primeiro mecanismo testado entre os permitidos. A organização pode bloquear a escolha individual.",
      options: { "device": "Dispositivo", "server": "Servidor", "vendor": "Serviço do fabricante" },
    },
    "models.voice.engines": {
      label: "Mecanismos permitidos para entrada de voz",
      description: "Define onde a fala pode virar texto. server usa um modelo de fala chamado pelo espaço de trabalho. Com device, o reconhecimento ocorre no dispositivo e o áudio não sai dele. vendor envia o áudio ao serviço do fabricante do navegador ou do celular. A organização pode restringir a lista permitida na implantação. O reconhecimento local e o serviço do fabricante também têm controles independentes.",
    },
    "models.voice.language": {
      label: "Idioma da entrada de voz",
      description: "Idioma do ditado nos campos de texto, como tag en-US ou zh-CN. Se não definido, usa o idioma da interface.",
    },
    "models.voice.maxSeconds": {
      label: "Duração máxima de uma entrada de voz",
      description: "Duração máxima de um único ditado na caixa de texto, em segundos. Ao atingir o limite, o texto fica na caixa para revisão.",
    },
    "models.voice.messageMaxSeconds": {
      label: "Duração máxima da gravação de uma mensagem de voz",
      description: "Duração máxima da mensagem de voz em segundos. O limite do Google Chat é de 10 minutos.",
    },
    "models.voice.monthlySeconds": {
      label: "Orçamento mensal de entrada de voz em segundos",
      description: "Segundos de áudio que a organização pode transcrever com modelos de fala por mês civil (UTC). 0 remove o limite. Ao esgotar, a entrada de voz é recusada com o motivo até o fim do mês. O reconhecimento no dispositivo não conta.",
    },
    "models.voice.onDevice": {
      label: "Reconhecimento no dispositivo para entrada de voz",
      description: "Permite o reconhecimento local do navegador ou o integrado ao celular. Nem o áudio nem o texto saem do dispositivo. Por isso, é o único mecanismo que pode ser usado em conversas com criptografia de ponta a ponta. O servidor registra apenas que houve uma sessão. Se desativado, as conversas criptografadas ficam sem entrada de voz.",
    },
    "models.voice.silence": {
      label: "Enviar a entrada de voz quando eu parar de falar",
      description: "Segundos de silêncio para encerrar a entrada de voz e enviar o texto ditado. Com 0, uma pausa nunca encerra a entrada. Em 2026, o Gemini do Google deixou de encerrar a entrada em pausas. Por isso, a opção fica desativada por padrão. O valor habitual é de 2 segundos.",
    },
    "models.voice.tidy": {
      label: "Revisar o texto ditado",
      description: "IDs dos usos de voz, como copilot.voice, cujas transcrições um modelo de texto rápido revisa antes do envio. Ele só recebe o que foi dito, remove vícios de linguagem e falsos começos e corrige a pontuação sem acrescentar palavras nem alterar o sentido. A pessoa vê uma sugestão e pode voltar ao original. O campo vem vazio e a revisão fica desativada.",
    },
    "models.voice.vendorService": {
      label: "Serviço de entrada de voz do fabricante do navegador ou do celular",
      description: "Permite o serviço de fala do fabricante do navegador ou do celular, que recebe o áudio. Sua organização não configurou esse serviço e ninguém escolheu a região. Fica desativado até ser ativado aqui e só é oferecido se a implantação listar vendor em models.voice.engines. Nunca é usado em conversas com criptografia de ponta a ponta ou se o áudio deve ficar na empresa.",
    },
    "models.live.maxSeconds": {
      label: "Duração máxima de uma fala ao vivo (segundos)",
      description: "Duração máxima em segundos de uma fala enviada inteira ao modelo de voz durante uma chamada. Se ultrapassar o limite, é recusada antes do fim da leitura. A janela máxima de uma faixa gravada é de 30 minutos.",
    },
    "models.budget.ownWorkMonthlyLimit": {
      label: "Orçamento mensal por pessoa para o trabalho autônomo do agente (USD)",
      description: "Limite mensal obrigatório para o trabalho autônomo do agente de cada pessoa. O limite diário de chamadas também se aplica. Deixe em branco para não limitar este item.",
    },
    "models.budget.conversationMonthlyLimit": {
      label: "Orçamento mensal por pessoa para conversas com o agente (USD)",
      description: "Limite mensal obrigatório para conversas de cada pessoa com seu agente, incluindo chamadas de ferramentas durante a conversa. Deixe em branco para não limitar este item.",
    },
  },
  "ru-RU": {
    "models.allowance.docStyleImitation": {
      label: "Квота ИИ на имитацию оформления или стиля документа (в месяц)",
      description: "Сколько раз за календарный месяц (UTC) каждый может создать черновик по образцу структуры или стиля другого документа. По умолчанию 30, как в опубликованной месячной квоте Google Workspace Business Plus. Для приостановки укажите 0.",
    },
    "models.allowance.imageGeneration": {
      label: "Квота ИИ на генерацию изображений (в месяц)",
      description: "Сколько изображений каждый может создать с помощью моделей генерации изображений за календарный месяц (UTC). По умолчанию 30, как в опубликованной общей месячной квоте Google Workspace Business Plus на премиум-генерацию изображений. Для приостановки укажите 0.",
    },
    "models.allowance.presentationGeneration": {
      label: "Квота ИИ на создание презентаций (в день)",
      description: "Сколько презентаций каждый может создать по утверждённому плану за календарный день (UTC). По умолчанию 20, как в опубликованной дневной квоте Google Workspace Business Plus. Для приостановки укажите 0.",
    },
    "models.allowance.sheetGeneration": {
      label: "Квота ИИ на создание и правку таблиц (в месяц)",
      description: "Сколько раз за календарный месяц (UTC) каждый может создать или отредактировать таблицу с помощью модели. По умолчанию 100, как в опубликованной месячной квоте Google Workspace Business Plus. Для приостановки укажите 0.",
    },
    "models.allowance.sheetCanvas": {
      label: "Квота ИИ на создание холста таблицы (в месяц)",
      description: "Сколько раз за календарный месяц (UTC) каждый может создать или доработать холст таблицы с помощью модели. По умолчанию 60, как в опубликованной месячной квоте Google Workspace Business Plus. Для приостановки укажите 0.",
    },
    "models.allowance.pdfSpokenSummary": {
      label: "Квота ИИ на аудиосводки по PDF (в день)",
      description: "Сколько аудиосводок по файлам PDF каждый может создать за календарный день (UTC). По умолчанию 20, как в опубликованной дневной квоте Google Workspace Business Plus. Для приостановки укажите 0.",
    },
    "models.allowance.driveOrganize": {
      label: "Квота ИИ на упорядочивание файлов на Диске с помощью модели (в месяц)",
      description: "Сколько раз за календарный месяц (UTC) каждый может просмотреть предложенный ИИ план упорядочивания файлов на Диске. По умолчанию 30, как в опубликованной месячной квоте Google Workspace Business Plus. Для приостановки укажите 0.",
    },
    "models.budget.interactive": {
      label: "Интерактивные задачи после исчерпания бюджета на модели ИИ",
      description: "Когда бюджет или квота исчерпаны, вызовы, результата которых ждёт пользователь, можно отклонять, как пакетные задания, или продолжать с предупреждением. Отказ — более строгое ограничение.",
      options: { "refuse": "Отклонить", "warn": "Предупредить и продолжить" },
    },
    "models.budget.meetingLimit": {
      label: "Бюджет на ИИ на одну встречу (USD)",
      description: "Строгий лимит расходов ведущего встречу агента на модели, расшифровку в реальном времени и голос за одну встречу. Если поле пусто, действует бюджет на агента того, кто его назначил.",
    },
    "models.budget.monthlyLimit": {
      label: "Месячный бюджет на модели ИИ (USD)",
      description: "Оценка затрат организации на вызовы за календарный месяц (UTC) по тарифам моделей. Когда бюджет исчерпан, пакетные задания отклоняются с объяснением, а для интерактивных действует настройка ниже — предупреждение или отказ. Если поле пусто, бюджет не ограничен.",
    },
    "models.budget.personMonthlyLimit": {
      label: "Месячная квота на модели ИИ на человека (USD)",
      description: "Так же рассчитываются затраты на вызовы каждого пользователя. Если один исчерпает квоту, остальные смогут работать дальше. Оставьте поле пустым, чтобы не задавать квоту.",
    },
    "models.budget.spaceMonthlyLimit": {
      label: "Месячный бюджет на ИИ для каждого пространства (USD)",
      description: "Строгий месячный лимит расходов управляющего агента в одном пространстве. Если поле пусто, действует бюджет на агента того, кто его назначил.",
    },
    "models.budget.replay": {
      label: "Месячный бюджет на воспроизведение моделей ИИ в изолированной среде (USD)",
      description: "Отдельный строгий месячный лимит расходов на воспроизведение выпусков конфигурации ИИ в изолированной среде (раздел M.4). Он отображается при каждом просмотре оценки затрат и применяется до и во время вызовов воспроизведения. Если поле пусто, отдельного лимита нет.",
    },
    "models.budget.warnPercent": {
      label: "Порог предупреждения для моделей ИИ (% бюджета)",
      description: "При достижении этой доли бюджета или квоты вызовы продолжаются, а их инициаторы получают предупреждение. 90 — последний порог, который Google Cloud Billing рекомендует установить до исчерпания бюджета.",
    },
    "models.features.withheld": {
      label: "Недоступные функции ИИ",
      description: "Идентификаторы функций ИИ, которые не может включить ни одна организация в этой установке (например, copilot.assistant). Уже включённые функции из списка перестанут работать. Остальные каждая организация может включить в разделе «Консоль администратора › Приложения › Модели ИИ и политики › Функции».",
    },
    "models.traces.retentionDays": {
      label: "Срок хранения трассировок вызовов моделей (дней)",
      description: "Сколько дней хранятся трассировки вызовов моделей с автоматически скрытыми конфиденциальными данными. Они нужны для диагностики процессов и оценки специализированных задач. Поиск по отдельным людям недоступен.",
    },
    "models.personal.model": {
      label: "Моя модель ИИ",
      description: "Модель для Copilot и помощи с текстами в формате <подключение>/<модель>. Используется, если организация разрешает и самостоятельный выбор, и эту модель. Иначе ответит модель организации и сообщит об этом.",
    },
    "models.policy.allowedModels": {
      label: "Разрешённые модели ИИ",
      description: "Модели для задач организации, резервных вариантов и участников в формате <подключение>/<модель>. По умолчанию разрешены все модели этой установки. Организация может разрешать только модели из её списка.",
    },
    "models.policy.personalChoice": {
      label: "Самостоятельный выбор модели ИИ",
      description: "Каждый может выбрать разрешённую модель для Copilot и помощи с текстами. Если выключить эту опцию, все будут использовать модель организации. Личный выбор сохранится и снова вступит в силу при включении.",
    },
    "models.policy.memberKeys": {
      label: "Личные ключи API для моделей ИИ",
      description: "Выбранные участники смогут использовать личные ключи указанных поставщиков в чатах с Copilot. Оставьте поле пустым, чтобы отключить доступ.",
    },
    "models.policy.privateData": {
      label: "Данные моделей ИИ только на серверах компании",
      description: "Типы данных, передаваемых только через подключения с пометкой «частное» на оборудовании компании (messages, documents, recordings, typed, files). Вызовы с этими данными никогда не идут к внешним поставщикам, даже резервным. Они ожидают или завершаются ошибкой с указанием причины.",
    },
    "models.speech.maxCharacters": {
      label: "Максимальная длина текста для чтения вслух",
      description: "Сколько символов речевая модель или устройство читает за один раз. В длинном тексте чтение останавливается в конце предложения вблизи лимита. Речевой API OpenAI принимает до 4096 символов за запрос.",
    },
    "models.speech.voice": {
      label: "Голос модели для чтения вслух",
      description: "Голос поставщика для чтения вслух. По умолчанию речевые модели Gemini используют Zephyr, остальные — alloy. Устройство само выбирает свой голос.",
    },
    "models.voice.companyOnly": {
      label: "Обработка голосового ввода только в компании",
      description: "Звук остаётся на устройстве или передаётся только через подключения с пометкой «Частное» на собственных компьютерах компании. Облачные речевые модели никогда не вызываются, сервис производителя не предлагается.",
    },
    "models.voice.ending": {
      label: "Действие после голосового ввода",
      description: "После завершения send сразу отправляет продиктованный текст, а review оставляет его для правки в поле ввода.",
      options: { "review": "Проверить перед отправкой", "send": "Отправить" },
    },
    "models.voice.engine": {
      label: "Предпочтительный движок голосового ввода",
      description: "Этот движок пробуют первым среди разрешённых. Организация может заблокировать индивидуальный выбор.",
      options: { "device": "Устройство", "server": "Сервер", "vendor": "Сервис производителя" },
    },
    "models.voice.engines": {
      label: "Разрешённые движки голосового ввода",
      description: "Определяет, где распознаётся речь. server использует речевую модель, которую вызывает рабочее пространство. При выборе device распознавание идёт на устройстве пользователя, звук его не покидает. vendor отправляет звук в сервис производителя браузера или телефона. Организация может сузить список разрешённых при развёртывании движков. У распознавания на устройстве и сервиса производителя есть отдельные переключатели.",
    },
    "models.voice.language": {
      label: "Язык голосового ввода",
      description: "Язык диктовки в полях ввода в виде тега, например en-US или zh-CN. Если не задан, используется язык интерфейса.",
    },
    "models.voice.maxSeconds": {
      label: "Максимальная длительность голосового ввода",
      description: "Сколько секунд подряд можно диктовать в поле ввода. По достижении предела текст остаётся в поле для проверки.",
    },
    "models.voice.messageMaxSeconds": {
      label: "Максимальное время записи голосового сообщения",
      description: "Максимальная длительность голосового сообщения в секундах. В Google Chat предел составляет 10 минут.",
    },
    "models.voice.monthlySeconds": {
      label: "Месячный лимит голосового ввода в секундах",
      description: "Сколько секунд звука организация может расшифровать речевыми моделями за календарный месяц (UTC). 0 снимает ограничение. При исчерпании лимита голосовой ввод отклоняется до конца месяца с указанием причины. Распознавание на устройстве не учитывается.",
    },
    "models.voice.onDevice": {
      label: "Распознавание голосового ввода на устройстве",
      description: "Разрешает встроенное в браузер или телефон распознавание на устройстве. Ни звук, ни текст не покидают устройство, поэтому только этот движок доступен для бесед со сквозным шифрованием. Сервер записывает лишь факт сеанса. Если отключить, голосовой ввод в зашифрованных беседах станет недоступен.",
    },
    "models.voice.silence": {
      label: "Отправлять голосовой ввод, когда я замолкаю",
      description: "Через сколько секунд тишины завершить ввод и отправить продиктованный текст. При 0 паузы не завершают ввод. В 2026 году Google Gemini перестал завершать ввод при паузах, поэтому эта функция по умолчанию выключена. Обычно выбирают 2 секунды.",
    },
    "models.voice.tidy": {
      label: "Обработка продиктованного текста",
      description: "ID вариантов использования голоса, например copilot.voice, для которых быстрая текстовая модель правит расшифровку перед отправкой. Она получает только сказанное, удаляет слова-паразиты и оборванные начала фраз, исправляет пунктуацию, не добавляя слов и не меняя смысла. Пользователь видит предложение и может вернуть исходный текст. По умолчанию список пуст и правка отключена.",
    },
    "models.voice.vendorService": {
      label: "Голосовой ввод через сервис производителя браузера или телефона",
      description: "Разрешает отправлять звук в речевой сервис производителя браузера или телефона. Организация не настраивала этот сервис, а регион никто не выбирал. Сервис доступен только после включения здесь и при наличии vendor в списке models.voice.engines развёртывания. В беседах со сквозным шифрованием или если звук должен оставаться в компании, сервис никогда не используется.",
    },
    "models.live.maxSeconds": {
      label: "Максимальная длительность реплики в прямом эфире (секунды)",
      description: "Предельная длительность реплики в звонке, отправляемой целиком в речевую модель, в секундах. Более длинная реплика отклоняется до окончания чтения. Максимальный интервал для записанной дорожки — 30 минут.",
    },
    "models.budget.ownWorkMonthlyLimit": {
      label: "Месячный бюджет на автономную работу агента на человека (USD)",
      description: "Строгий месячный лимит расходов на автономную работу агента каждого пользователя. Дневной лимит вызовов также действует. Оставьте поле пустым, чтобы не ограничивать эти расходы.",
    },
    "models.budget.conversationMonthlyLimit": {
      label: "Месячный бюджет на общение с агентом на человека (USD)",
      description: "Строгий месячный лимит расходов на общение каждого пользователя со своим агентом, включая вызовы инструментов во время беседы. Оставьте поле пустым, чтобы не ограничивать эти расходы.",
    },
  },
  "pl-PL": {
    "models.allowance.docStyleImitation": {
      label: "Limit AI na naśladowanie formatowania lub stylu dokumentu (miesięcznie)",
      description: "Ile razy w miesiącu kalendarzowym (UTC) każda osoba może utworzyć szkic, naśladując strukturę lub styl przykładowego dokumentu. Domyślnie 30, zgodnie z opublikowanym limitem miesięcznym Google Workspace Business Plus. Ustaw 0, aby wstrzymać.",
    },
    "models.allowance.imageGeneration": {
      label: "Limit AI na generowanie obrazów (miesięcznie)",
      description: "Ile obrazów każda osoba może wygenerować za pomocą modeli obrazów w miesiącu kalendarzowym (UTC). Domyślnie 30, zgodnie z opublikowanym wspólnym limitem miesięcznym na generowanie obrazów premium w Google Workspace Business Plus. Ustaw 0, aby wstrzymać.",
    },
    "models.allowance.presentationGeneration": {
      label: "Limit AI na tworzenie prezentacji (dziennie)",
      description: "Ile prezentacji każda osoba może utworzyć na podstawie zatwierdzonego konspektu w dniu kalendarzowym (UTC). Domyślnie 20, zgodnie z opublikowanym limitem dziennym Google Workspace Business Plus. Ustaw 0, aby wstrzymać.",
    },
    "models.allowance.sheetGeneration": {
      label: "Limit AI na tworzenie i poprawianie arkuszy (miesięcznie)",
      description: "Ile razy w miesiącu kalendarzowym (UTC) każda osoba może utworzyć lub poprawić arkusz za pomocą modelu. Domyślnie 100, zgodnie z opublikowanym limitem miesięcznym Google Workspace Business Plus. Ustaw 0, aby wstrzymać.",
    },
    "models.allowance.sheetCanvas": {
      label: "Limit AI na tworzenie obszaru roboczego arkusza (miesięcznie)",
      description: "Ile razy w miesiącu kalendarzowym (UTC) każda osoba może utworzyć lub udoskonalić obszar roboczy arkusza za pomocą modelu. Domyślnie 60, zgodnie z opublikowanym limitem miesięcznym Google Workspace Business Plus. Ustaw 0, aby wstrzymać.",
    },
    "models.allowance.pdfSpokenSummary": {
      label: "Limit AI na podsumowania głosowe plików PDF (dziennie)",
      description: "Ile podsumowań głosowych plików PDF każda osoba może wygenerować w dniu kalendarzowym (UTC). Domyślnie 20, zgodnie z opublikowanym limitem dziennym Google Workspace Business Plus. Ustaw 0, aby wstrzymać.",
    },
    "models.allowance.driveOrganize": {
      label: "Limit AI na porządkowanie plików na Dysku za pomocą modelu (miesięcznie)",
      description: "Ile razy w miesiącu kalendarzowym (UTC) każda osoba może wyświetlić podgląd planu porządkowania plików na Dysku zaproponowanego przez AI. Domyślnie 30, zgodnie z opublikowanym limitem miesięcznym Google Workspace Business Plus. Ustaw 0, aby wstrzymać.",
    },
    "models.budget.interactive": {
      label: "Zadania interaktywne po wyczerpaniu budżetu na modele AI",
      description: "Po wyczerpaniu budżetu lub limitu odrzuć wywołania, na których wynik ktoś czeka, tak jak zadania wsadowe, albo ostrzeż i kontynuuj. Odrzucenie to surowsza opcja.",
      options: { "refuse": "Odrzuć", "warn": "Ostrzeż i kontynuuj" },
    },
    "models.budget.meetingLimit": {
      label: "Budżet na AI na spotkanie (USD)",
      description: "Nieprzekraczalny limit wydatków agenta prowadzącego spotkanie na modele, transkrypcję na żywo i głos w ramach jednego spotkania. Jeśli pole jest puste, obowiązuje budżet na agenta osoby, która go wyznaczyła.",
    },
    "models.budget.monthlyLimit": {
      label: "Miesięczny budżet na modele AI (USD)",
      description: "Szacowany koszt wywołań organizacji w miesiącu kalendarzowym (UTC) według cen modeli. Po wyczerpaniu budżetu zadania wsadowe są odrzucane z wyjaśnieniem, a interaktywne powodują ostrzeżenie lub odmowę zgodnie z ustawieniem poniżej. Puste pole oznacza brak limitu budżetu.",
    },
    "models.budget.personMonthlyLimit": {
      label: "Miesięczny limit na modele AI na osobę (USD)",
      description: "Taki sam sposób obliczania kosztów wywołań każdej osoby. Wyczerpanie limitu nie blokuje innych. Pozostaw puste, aby nie ustawiać limitu.",
    },
    "models.budget.spaceMonthlyLimit": {
      label: "Miesięczny budżet na AI na przestrzeń (USD)",
      description: "Nieprzekraczalny miesięczny limit wydatków agenta zarządzającego jedną przestrzenią. Jeśli pole jest puste, obowiązuje budżet na agenta osoby, która go wyznaczyła.",
    },
    "models.budget.replay": {
      label: "Miesięczny budżet na odtworzenia modeli AI w izolacji (USD)",
      description: "Osobny, nieprzekraczalny miesięczny limit wydatków na odtwarzanie wersji konfiguracji AI w izolacji (sekcja M.4). Widać go w każdym podglądzie kosztów. Obowiązuje przed wywołaniami odtworzenia i w ich trakcie. Puste pole oznacza brak osobnego limitu.",
    },
    "models.budget.warnPercent": {
      label: "Próg ostrzegania dla modeli AI (% budżetu)",
      description: "Od tego procentu budżetu lub limitu wywołania są nadal realizowane, a osoby je inicjujące otrzymują ostrzeżenie. 90 to ostatni próg zalecany przez Google Cloud Billing przed wyczerpaniem budżetu.",
    },
    "models.features.withheld": {
      label: "Niedostępne funkcje AI",
      description: "Identyfikatory funkcji AI, których nie może włączyć żadna organizacja w tym wdrożeniu (np. copilot.assistant). Aktywne funkcje z listy przestaną działać. Każda organizacja może włączyć pozostałe w sekcji Konsola administracyjna › Aplikacje › Modele i zasady AI › Funkcje.",
    },
    "models.traces.retentionDays": {
      label: "Okres przechowywania śladów wywołań modeli (dni)",
      description: "Liczba dni przechowywania śladów wywołań modeli z automatycznie ukrytymi danymi wrażliwymi. Służą do diagnostyki procesów i oceny zadań specjalistycznych, bez zapytań o poszczególne osoby.",
    },
    "models.personal.model": {
      label: "Mój model AI",
      description: "Model wybrany dla Copilot i pomocy w pisaniu w formacie <połączenie>/<model>. Jest używany, jeśli organizacja zezwala na samodzielny wybór i na ten model. W przeciwnym razie odpowiada model organizacji i informuje o tym.",
    },
    "models.policy.allowedModels": {
      label: "Dozwolone modele AI",
      description: "Modele dozwolone dla zastosowań, opcji zapasowych i członków organizacji w formacie <połączenie>/<model>. Domyślnie dozwolone są wszystkie modele z tego wdrożenia. Organizacja może zezwolić tylko na modele z tej listy.",
    },
    "models.policy.personalChoice": {
      label: "Samodzielny wybór modelu AI",
      description: "Każda osoba może wybrać dozwolony model dla Copilot i pomocy w pisaniu. Po wyłączeniu wszyscy używają modelu organizacji. Indywidualne wybory są zapisywane i wracają po ponownym włączeniu.",
    },
    "models.policy.memberKeys": {
      label: "Osobiste klucze API do modeli AI",
      description: "Wybrani członkowie mogą używać osobistych kluczy wskazanych dostawców w rozmowach z Copilot. Pozostaw puste, aby wyłączyć dostęp.",
    },
    "models.policy.privateData": {
      label: "Dane modeli AI przechowywane wyłącznie na serwerach firmy",
      description: "Typy danych wysyłanych tylko przez połączenia oznaczone jako prywatne na sprzęcie firmy (messages, documents, recordings, typed, files). Takie wywołania nigdy nie trafiają do zewnętrznych dostawców, nawet awaryjnie. Czekają lub kończą się błędem z podaniem przyczyny.",
    },
    "models.speech.maxCharacters": {
      label: "Maksymalna długość tekstu czytanego na głos",
      description: "Maksymalna liczba znaków czytanych naraz przez model mowy lub urządzenie. Dłuższy tekst jest czytany do końca zdania blisko limitu. API mowy OpenAI przyjmuje do 4096 znaków w jednym żądaniu.",
    },
    "models.speech.voice": {
      label: "Głos modelu do czytania na głos",
      description: "Głos dostawcy do czytania na głos. Domyślnie modele mowy Gemini używają Zephyr, a pozostałe alloy. Urządzenie samo wybiera głos.",
    },
    "models.voice.companyOnly": {
      label: "Przetwarzanie mowy tylko w firmie",
      description: "Dźwięk pozostaje na urządzeniu lub trafia tylko do połączeń oznaczonych jako prywatne na własnych maszynach firmy. Modele mowy w chmurze nie są nigdy wywoływane, a usługa producenta nie jest oferowana.",
    },
    "models.voice.ending": {
      label: "Po zakończeniu wprowadzania głosowego",
      description: "Po zakończeniu send od razu wysyła podyktowany tekst, a review pozostawia go do edycji w polu wpisywania.",
      options: { "review": "Sprawdź przed wysłaniem", "send": "Wyślij" },
    },
    "models.voice.engine": {
      label: "Preferowany mechanizm wprowadzania głosowego",
      description: "Pierwszy wypróbowywany z dozwolonych mechanizmów. Organizacja może zablokować indywidualny wybór.",
      options: { "device": "Urządzenie", "server": "Serwer", "vendor": "Usługa producenta" },
    },
    "models.voice.engines": {
      label: "Dozwolone mechanizmy wprowadzania głosowego",
      description: "Określa, gdzie mowa może być zamieniana na tekst. server używa modelu mowy wywoływanego przez obszar roboczy. Przy device rozpoznawanie odbywa się na urządzeniu użytkownika i dźwięk go nie opuszcza. vendor wysyła dźwięk do usługi producenta przeglądarki lub telefonu. Organizacja może zawęzić listę dozwoloną we wdrożeniu. Rozpoznawanie na urządzeniu i usługa producenta mają też osobne przełączniki.",
    },
    "models.voice.language": {
      label: "Język wprowadzania głosowego",
      description: "Język dyktowania w polach tekstowych jako tag, np. en-US lub zh-CN. Domyślnie język interfejsu.",
    },
    "models.voice.maxSeconds": {
      label: "Maksymalny czas jednorazowego wprowadzania głosowego",
      description: "Maksymalny czas jednego dyktowania w polu tekstowym w sekundach. Po osiągnięciu limitu tekst pozostaje w polu do sprawdzenia.",
    },
    "models.voice.messageMaxSeconds": {
      label: "Maksymalny czas nagrywania wiadomości głosowej",
      description: "Maksymalna długość wiadomości głosowej w sekundach. Limit w Google Chat to 10 minut.",
    },
    "models.voice.monthlySeconds": {
      label: "Miesięczny limit wprowadzania głosowego w sekundach",
      description: "Liczba sekund dźwięku, jaką organizacja może transkrybować modelami mowy w miesiącu kalendarzowym (UTC). 0 znosi limit. Po wyczerpaniu limitu do końca miesiąca wprowadzanie głosowe jest odrzucane z podaniem powodu. Rozpoznawanie na urządzeniu się nie liczy.",
    },
    "models.voice.onDevice": {
      label: "Rozpoznawanie mowy na urządzeniu",
      description: "Zezwala na lokalne rozpoznawanie mowy przez przeglądarkę lub telefon. Ani dźwięk, ani tekst nie opuszczają urządzenia, więc to jedyny mechanizm dostępny w rozmowach z szyfrowaniem end-to-end. Serwer rejestruje jedynie fakt odbycia sesji. Po wyłączeniu tej opcji w zaszyfrowanych rozmowach nie ma wprowadzania głosowego.",
    },
    "models.voice.silence": {
      label: "Wyślij tekst, gdy przestanę mówić",
      description: "Liczba sekund ciszy do zakończenia wprowadzania głosowego i wysłania tekstu. Przy 0 pauza nigdy nie kończy dyktowania. W 2026 roku Google Gemini przestał kończyć dyktowanie przy pauzie, więc opcja jest domyślnie wyłączona. Zwykle wybiera się 2 sekundy.",
    },
    "models.voice.tidy": {
      label: "Porządkowanie podyktowanego tekstu",
      description: "ID zastosowań głosu, np. copilot.voice, których transkrypcje szybki model tekstowy poprawia przed wysłaniem. Dostaje tylko wypowiedziane słowa, usuwa wypełniacze i urwane początki zdań oraz poprawia interpunkcję bez dodawania słów i zmiany znaczenia. Użytkownik widzi propozycję i może przywrócić oryginał. Domyślnie lista jest pusta, a poprawianie wyłączone.",
    },
    "models.voice.vendorService": {
      label: "Usługa głosowa dostawcy przeglądarki lub telefonu",
      description: "Zezwala na usługę mowy producenta przeglądarki lub telefonu, do którego trafia dźwięk. Organizacja nie skonfigurowała tej usługi i nikt nie wybrał jej regionu. Domyślnie wyłączona, jest dostępna tylko po włączeniu tutaj i gdy wdrożenie zawiera vendor na liście models.voice.engines. Nie jest nigdy używana w rozmowach szyfrowanych end-to-end ani gdy dźwięk musi pozostać w firmie.",
    },
    "models.live.maxSeconds": {
      label: "Maksymalny czas jednej wypowiedzi na żywo (sekundy)",
      description: "Maksymalna liczba sekund jednej wypowiedzi wysyłanej w całości do modelu mowy podczas rozmowy. Dłuższa zostanie odrzucona przed końcem odczytu. Maksymalne okno nagranej ścieżki to 30 minut.",
    },
    "models.budget.ownWorkMonthlyLimit": {
      label: "Miesięczny budżet na samodzielną pracę agenta na osobę (USD)",
      description: "Nieprzekraczalny miesięczny limit wydatków na samodzielną pracę agenta każdej osoby. Obowiązuje też dzienny limit wywołań. Pozostaw puste, aby nie ograniczać tej pozycji.",
    },
    "models.budget.conversationMonthlyLimit": {
      label: "Miesięczny budżet na rozmowy z agentem na osobę (USD)",
      description: "Nieprzekraczalny miesięczny limit wydatków na rozmowy każdej osoby z jej agentem, w tym wywołania narzędzi w trakcie rozmowy. Pozostaw puste, aby nie ograniczać tej pozycji.",
    },
  },
  "sk-SK": {
    "models.allowance.docStyleImitation": {
      label: "Kvóta AI na napodobnenie formátovania alebo štýlu dokumentu (mesačne)",
      description: "Koľkokrát za kalendárny mesiac (UTC) môže každá osoba vytvoriť návrh podľa štruktúry alebo štýlu vzorového dokumentu. Predvolene 30 podľa zverejnenej mesačnej kvóty Google Workspace Business Plus. Ak chcete funkciu pozastaviť, nastavte 0.",
    },
    "models.allowance.imageGeneration": {
      label: "Kvóta AI na generovanie obrázkov (mesačne)",
      description: "Koľko obrázkov môže každá osoba vytvoriť pomocou obrazových modelov za kalendárny mesiac (UTC). Predvolene 30 podľa zverejnenej spoločnej mesačnej kvóty na prémiové generovanie obrázkov v Google Workspace Business Plus. Ak chcete funkciu pozastaviť, nastavte 0.",
    },
    "models.allowance.presentationGeneration": {
      label: "Kvóta AI na generovanie prezentácií (denne)",
      description: "Koľko prezentácií môže každá osoba vytvoriť zo schválenej osnovy za kalendárny deň (UTC). Predvolene 20 podľa zverejnenej dennej kvóty Google Workspace Business Plus. Ak chcete funkciu pozastaviť, nastavte 0.",
    },
    "models.allowance.sheetGeneration": {
      label: "Kvóta AI na tvorbu a úpravu tabuliek (mesačne)",
      description: "Koľkokrát za kalendárny mesiac (UTC) môže každá osoba vytvoriť alebo upraviť tabuľku pomocou modelu. Predvolene 100 podľa zverejnenej mesačnej kvóty Google Workspace Business Plus. Ak chcete funkciu pozastaviť, nastavte 0.",
    },
    "models.allowance.sheetCanvas": {
      label: "Kvóta AI na tvorbu plátna tabuľky (mesačne)",
      description: "Koľkokrát za kalendárny mesiac (UTC) môže každá osoba vytvoriť alebo vylepšiť plátno tabuľky pomocou modelu. Predvolene 60 podľa zverejnenej mesačnej kvóty Google Workspace Business Plus. Ak chcete funkciu pozastaviť, nastavte 0.",
    },
    "models.allowance.pdfSpokenSummary": {
      label: "Kvóta AI na zvukové zhrnutia PDF (denne)",
      description: "Koľko zvukových zhrnutí súborov PDF môže každá osoba vytvoriť za kalendárny deň (UTC). Predvolene 20 podľa zverejnenej dennej kvóty Google Workspace Business Plus. Ak chcete funkciu pozastaviť, nastavte 0.",
    },
    "models.allowance.driveOrganize": {
      label: "Kvóta AI na usporiadanie súborov na Disku pomocou modelu (mesačne)",
      description: "Koľkokrát za kalendárny mesiac (UTC) si môže každá osoba pozrieť náhľad plánu usporiadania súborov na Disku navrhnutého pomocou AI. Predvolene 30 podľa zverejnenej mesačnej kvóty Google Workspace Business Plus. Ak chcete funkciu pozastaviť, nastavte 0.",
    },
    "models.budget.interactive": {
      label: "Interaktívne úlohy po vyčerpaní rozpočtu na modely AI",
      description: "Po vyčerpaní rozpočtu alebo kvóty odmietnite volania, na ktoré niekto čaká, rovnako ako dávkové úlohy, alebo upozornite a pokračujte. Odmietnutie je prísnejšie.",
      options: { "refuse": "Odmietnuť", "warn": "Upozorniť a pokračovať" },
    },
    "models.budget.meetingLimit": {
      label: "Rozpočet na AI na stretnutie (USD)",
      description: "Pevný limit výdavkov hostiteľského agenta na modely, živý prepis a hlas počas jedného stretnutia. Ak je pole prázdne, platí rozpočet na agenta osoby, ktorá ho poverila.",
    },
    "models.budget.monthlyLimit": {
      label: "Mesačný rozpočet na modely AI (USD)",
      description: "Odhad nákladov organizácie na volania za kalendárny mesiac (UTC) podľa cien modelov. Po vyčerpaní rozpočtu sa dávkové úlohy odmietnu s odôvodnením. Pri interaktívnych sa zobrazí upozornenie alebo sa odmietnu podľa nastavenia nižšie. Prázdne pole znamená neobmedzený rozpočet.",
    },
    "models.budget.personMonthlyLimit": {
      label: "Mesačná kvóta na modely AI na osobu (USD)",
      description: "Rovnaký výpočet pre volania každej osoby. Vyčerpanie kvóty jednej osoby neobmedzí ostatných. Ak kvótu nechcete, nechajte pole prázdne.",
    },
    "models.budget.spaceMonthlyLimit": {
      label: "Mesačný rozpočet na AI na priestor (USD)",
      description: "Pevný mesačný limit výdavkov spravujúceho agenta v jednom priestore. Ak je pole prázdne, platí rozpočet na agenta osoby, ktorá ho poverila.",
    },
    "models.budget.replay": {
      label: "Mesačný rozpočet na prehratia modelov AI v izolovanom prostredí (USD)",
      description: "Osobitný pevný mesačný limit výdavkov na prehratia verzií konfigurácie AI v izolovanom prostredí (časť M.4). Zobrazuje sa v každom náhľade nákladov a uplatňuje sa pred volaniami prehratia aj počas nich. Prázdne pole znamená, že osobitný limit neplatí.",
    },
    "models.budget.warnPercent": {
      label: "Prah upozornenia pre modely AI (% rozpočtu)",
      description: "Po dosiahnutí tohto percenta rozpočtu alebo kvóty volania pokračujú a ľudia, ktorí ich spustili, dostanú upozornenie. 90 je posledný prah, ktorý Google Cloud Billing odporúča pred vyčerpaním rozpočtu.",
    },
    "models.features.withheld": {
      label: "Nedostupné funkcie AI",
      description: "Identifikátory funkcií AI, ktoré nesmie zapnúť žiadna organizácia v tomto nasadení (napr. copilot.assistant). Zapnuté funkcie zo zoznamu prestanú fungovať. Ostatné si každá organizácia môže zapnúť v časti Správcovská konzola › Aplikácie › Modely a pravidlá AI › Funkcie.",
    },
    "models.traces.retentionDays": {
      label: "Uchovávanie záznamov sledovania volaní modelov (dni)",
      description: "Počet dní uchovávania záznamov volaní modelov s automaticky skrytými citlivými údajmi. Slúžia na diagnostiku procesov a hodnotenie odborných úloh, bez vyhľadávania podľa osoby.",
    },
    "models.personal.model": {
      label: "Môj model AI",
      description: "Model vybraný pre Copilot a pomoc s písaním vo formáte <pripojenie>/<model>. Použije sa, ak organizácia povoľuje vlastný výber aj daný model. V opačnom prípade odpovie model organizácie a oznámi to.",
    },
    "models.policy.allowedModels": {
      label: "Povolené modely AI",
      description: "Modely povolené pre jednotlivé účely, záložné možnosti a členov organizácie vo formáte <pripojenie>/<model>. Predvolene sú povolené všetky modely nasadenia. Organizácia môže povoliť iba modely z tohto zoznamu.",
    },
    "models.policy.personalChoice": {
      label: "Vlastný výber modelu AI",
      description: "Každý si môže vybrať povolený model pre Copilot a pomoc s písaním. Po vypnutí všetci používajú model organizácie. Osobný výber sa uloží a po opätovnom zapnutí sa obnoví.",
    },
    "models.policy.memberKeys": {
      label: "Osobné kľúče API pre modely AI",
      description: "Vybraní členovia môžu v četoch s Copilot používať osobné kľúče vybraných poskytovateľov. Prázdne pole vypne prístup.",
    },
    "models.policy.privateData": {
      label: "Údaje modelov AI uložené iba na firemných serveroch",
      description: "Typy údajov odosielaných iba cez pripojenia označené ako súkromné na zariadeniach firmy (messages, documents, recordings, typed, files). Takéto volania nikdy nepoužijú externého poskytovateľa ani ako zálohu. Počkajú alebo zlyhajú s uvedením dôvodu.",
    },
    "models.speech.maxCharacters": {
      label: "Maximálna dĺžka textu na čítanie nahlas",
      description: "Maximálny počet znakov, ktoré naraz prečíta rečový model alebo zariadenie. Dlhší text sa číta po koniec vety blízko limitu. Rečové API OpenAI prijíma najviac 4096 znakov na žiadosť.",
    },
    "models.speech.voice": {
      label: "Hlas modelu na čítanie nahlas",
      description: "Hlas poskytovateľa na čítanie nahlas. Rečové modely Gemini predvolene používajú Zephyr, ostatné alloy. Zariadenie si vyberá vlastný hlas.",
    },
    "models.voice.companyOnly": {
      label: "Spracovanie hlasového vstupu len vo firme",
      description: "Zvuk zostane v zariadení alebo sa odosiela len cez pripojenia označené ako súkromné na vlastných počítačoch firmy. Cloudové rečové modely sa nikdy nevolajú a služba výrobcu sa neponúka.",
    },
    "models.voice.ending": {
      label: "Po skončení hlasového vstupu",
      description: "Po skončení send odošle diktovaný text ihneď a review ho nechá v poli na úpravu.",
      options: { "review": "Skontrolovať pred odoslaním", "send": "Odoslať" },
    },
    "models.voice.engine": {
      label: "Preferovaný nástroj hlasového vstupu",
      description: "Tento povolený nástroj sa skúsi ako prvý. Organizácia môže znemožniť individuálny výber.",
      options: { "device": "Zariadenie", "server": "Server", "vendor": "Služba výrobcu" },
    },
    "models.voice.engines": {
      label: "Povolené nástroje hlasového vstupu",
      description: "Určuje, kde sa môže reč prepísať na text. server používa rečový model volaný pracovným priestorom. Pri device prebieha rozpoznávanie na zariadení používateľa a zvuk ho neopustí. vendor odosiela zvuk službe výrobcu prehliadača alebo telefónu. Organizácia môže zúžiť zoznam povolený pri nasadení. Rozpoznávanie na zariadení aj služba výrobcu majú aj samostatné prepínače.",
    },
    "models.voice.language": {
      label: "Jazyk hlasového vstupu",
      description: "Jazyk diktovania do textových polí vo forme značky, napr. en-US alebo zh-CN. Predvolene jazyk rozhrania.",
    },
    "models.voice.maxSeconds": {
      label: "Maximálna dĺžka jedného hlasového vstupu",
      description: "Maximálna dĺžka jedného diktovania do poľa v sekundách. Po dosiahnutí limitu zostane text v poli na kontrolu.",
    },
    "models.voice.messageMaxSeconds": {
      label: "Maximálna dĺžka nahrávania hlasovej správy",
      description: "Maximálna dĺžka hlasovej správy v sekundách. Limit v Google Chat je 10 minút.",
    },
    "models.voice.monthlySeconds": {
      label: "Mesačný rozpočet hlasového vstupu v sekundách",
      description: "Počet sekúnd zvuku, ktoré môže organizácia prepísať rečovými modelmi za kalendárny mesiac (UTC). Hodnota 0 je bez limitu. Po vyčerpaní sa hlasový vstup do konca mesiaca odmietne s uvedením dôvodu. Rozpoznávanie v zariadení sa nezapočítava.",
    },
    "models.voice.onDevice": {
      label: "Rozpoznávanie hlasového vstupu na zariadení",
      description: "Povoľuje miestne rozpoznávanie v prehliadači alebo telefóne. Zvuk ani text neopustia zariadenie, preto je to jediný nástroj pre konverzácie so šifrovaním medzi koncovými bodmi. Server zaznamená len to, že prebehla relácia. Po vypnutí nebude v šifrovaných konverzáciách hlasový vstup.",
    },
    "models.voice.silence": {
      label: "Odoslať hlasový vstup, keď prestanem hovoriť",
      description: "Počet sekúnd ticha pred ukončením hlasového vstupu a odoslaním diktovaného textu. Pri 0 pauza nikdy neukončí vstup. Google Gemini v roku 2026 prestal pri pauze ukončovať vstup, preto je voľba predvolene vypnutá. Bežne sa volia 2 sekundy.",
    },
    "models.voice.tidy": {
      label: "Úprava diktovaného textu",
      description: "ID použití hlasu, napr. copilot.voice, ktorých prepisy rýchly textový model upraví pred odoslaním. Dostane len vyslovené slová, odstráni výplnkové slová a nedokončené začiatky viet a opraví interpunkciu bez pridania slov či zmeny významu. Používateľ vidí návrh a môže obnoviť pôvodný text. Predvolene je zoznam prázdny a úprava vypnutá.",
    },
    "models.voice.vendorService": {
      label: "Hlasový vstup cez službu výrobcu prehliadača alebo telefónu",
      description: "Povoľuje rečovú službu výrobcu prehliadača alebo telefónu, ktorému sa odošle zvuk. Organizácia službu nenastavila a nikto nevybral jej región. Je vypnutá, kým ju tu nezapnete, a dostupná len vtedy, keď nasadenie uvádza vendor v models.voice.engines. Nikdy sa nepoužije pri šifrovaní medzi koncovými bodmi ani ak musí zvuk zostať vo firme.",
    },
    "models.live.maxSeconds": {
      label: "Maximálna dĺžka jednej živej výpovede (sekundy)",
      description: "Maximálna dĺžka výpovede z hovoru odoslanej vcelku rečovému modelu v sekundách. Dlhšia výpoveď sa odmietne ešte pred dočítaním. Najdlhší úsek nahratej stopy je 30 minút.",
    },
    "models.budget.ownWorkMonthlyLimit": {
      label: "Mesačný rozpočet na samostatnú prácu agenta na osobu (USD)",
      description: "Pevný mesačný limit výdavkov na samostatnú prácu agenta každej osoby. Platí aj denný limit volaní. Prázdne pole ponechá túto položku bez limitu.",
    },
    "models.budget.conversationMonthlyLimit": {
      label: "Mesačný rozpočet na konverzácie s agentom na osobu (USD)",
      description: "Pevný mesačný limit výdavkov na konverzácie každej osoby s jej agentom vrátane volaní nástrojov počas konverzácie. Prázdne pole ponechá túto položku bez limitu.",
    },
  },
  "id-ID": {
    "models.allowance.docStyleImitation": {
      label: "Kuota AI untuk meniru format atau gaya penulisan dokumen (per bulan)",
      description: "Berapa kali tiap orang dapat menyusun draf dengan meniru struktur atau gaya penulisan dokumen contoh per bulan kalender (UTC). Nilai default 30 sesuai kuota bulanan yang diumumkan untuk Google Workspace Business Plus. Atur ke 0 untuk menjeda.",
    },
    "models.allowance.imageGeneration": {
      label: "Kuota AI untuk membuat gambar (per bulan)",
      description: "Jumlah gambar yang dapat dibuat tiap orang dengan model gambar per bulan kalender (UTC). Nilai default 30 sesuai kuota bulanan bersama untuk pembuatan gambar premium yang diumumkan untuk Google Workspace Business Plus. Atur ke 0 untuk menjeda.",
    },
    "models.allowance.presentationGeneration": {
      label: "Kuota AI untuk membuat presentasi (per hari)",
      description: "Jumlah presentasi yang dapat dibuat tiap orang dari kerangka yang disetujui per hari kalender (UTC). Nilai default 20 sesuai kuota harian yang diumumkan untuk Google Workspace Business Plus. Atur ke 0 untuk menjeda.",
    },
    "models.allowance.sheetGeneration": {
      label: "Kuota AI untuk membuat dan merevisi spreadsheet (per bulan)",
      description: "Berapa kali tiap orang dapat membuat atau merevisi spreadsheet dengan model per bulan kalender (UTC). Nilai default 100 sesuai kuota bulanan yang diumumkan untuk Google Workspace Business Plus. Atur ke 0 untuk menjeda.",
    },
    "models.allowance.sheetCanvas": {
      label: "Kuota AI untuk membuat kanvas spreadsheet (per bulan)",
      description: "Berapa kali tiap orang dapat membuat atau menyempurnakan kanvas spreadsheet dengan model per bulan kalender (UTC). Nilai default 60 sesuai kuota bulanan yang diumumkan untuk Google Workspace Business Plus. Atur ke 0 untuk menjeda.",
    },
    "models.allowance.pdfSpokenSummary": {
      label: "Kuota AI untuk ringkasan suara PDF (per hari)",
      description: "Jumlah ringkasan suara file PDF yang dapat dibuat tiap orang per hari kalender (UTC). Nilai default 20 sesuai kuota harian yang diumumkan untuk Google Workspace Business Plus. Atur ke 0 untuk menjeda.",
    },
    "models.allowance.driveOrganize": {
      label: "Kuota AI untuk menata file Drive dengan model (per bulan)",
      description: "Berapa kali tiap orang dapat melihat pratinjau rencana penataan file Drive dengan bantuan AI per bulan kalender (UTC). Nilai default 30 sesuai kuota bulanan yang diumumkan untuk Google Workspace Business Plus. Atur ke 0 untuk menjeda.",
    },
    "models.budget.interactive": {
      label: "Tugas interaktif setelah anggaran model AI habis",
      description: "Saat anggaran atau kuota habis, tolak panggilan yang ditunggu pengguna seperti tugas batch atau beri peringatan lalu lanjutkan. Penolakan adalah batas yang lebih ketat.",
      options: { "refuse": "Tolak", "warn": "Peringatkan dan lanjutkan" },
    },
    "models.budget.meetingLimit": {
      label: "Anggaran AI per rapat (USD)",
      description: "Batas mutlak pengeluaran agen tuan rumah untuk model, transkripsi langsung, dan suara dalam satu rapat. Jika kosong, berlaku anggaran agen milik orang yang menunjuknya.",
    },
    "models.budget.monthlyLimit": {
      label: "Anggaran bulanan model AI (USD)",
      description: "Perkiraan biaya panggilan organisasi per bulan kalender (UTC) berdasarkan harga model. Saat anggaran tercapai, tugas batch ditolak dengan alasan. Tugas interaktif memicu peringatan atau ditolak sesuai pengaturan di bawah. Jika kosong, anggaran tidak dibatasi.",
    },
    "models.budget.personMonthlyLimit": {
      label: "Kuota bulanan model AI per orang (USD)",
      description: "Perhitungan yang sama berlaku untuk panggilan tiap orang. Kuota satu orang yang habis tidak memengaruhi orang lain. Kosongkan untuk meniadakan kuota.",
    },
    "models.budget.spaceMonthlyLimit": {
      label: "Anggaran AI bulanan per ruang (USD)",
      description: "Batas mutlak pengeluaran bulanan agen pengelola dalam satu ruang. Jika kosong, berlaku anggaran agen milik orang yang menunjuknya.",
    },
    "models.budget.replay": {
      label: "Anggaran bulanan pemutaran ulang model AI di lingkungan terisolasi (USD)",
      description: "Batas mutlak biaya bulanan khusus untuk memutar ulang rilis konfigurasi AI di lingkungan terisolasi (bagian M.4). Batas tampil di setiap pratinjau biaya dan berlaku sebelum serta selama panggilan pemutaran ulang. Jika kosong, tidak ada batas khusus pemutaran ulang.",
    },
    "models.budget.warnPercent": {
      label: "Ambang peringatan model AI (% anggaran)",
      description: "Saat persentase anggaran atau kuota ini tercapai, panggilan tetap berlangsung dan pemanggil mendapat peringatan. 90 adalah ambang terakhir yang disarankan Google Cloud Billing sebelum anggaran habis.",
    },
    "models.features.withheld": {
      label: "Fitur AI yang tidak disediakan",
      description: "ID fitur AI yang tidak boleh diaktifkan oleh organisasi mana pun dalam penerapan ini (misalnya copilot.assistant). Fitur yang sudah aktif akan berhenti berfungsi. Setiap organisasi dapat mengaktifkan fitur lain di Konsol admin › Aplikasi › Model dan kebijakan AI › Fitur.",
    },
    "models.traces.retentionDays": {
      label: "Masa penyimpanan jejak panggilan model (hari)",
      description: "Jumlah hari penyimpanan jejak panggilan model dengan data sensitif yang disamarkan otomatis untuk diagnosis proses dan evaluasi tugas khusus. Pencarian per orang tidak tersedia.",
    },
    "models.personal.model": {
      label: "Model AI saya",
      description: "Model pilihan untuk Copilot dan bantuan menulis dalam format <koneksi>/<model>. Digunakan jika organisasi mengizinkan pilihan pribadi dan model tersebut. Jika tidak, model organisasi akan menjawab dan memberi tahu Anda.",
    },
    "models.policy.allowedModels": {
      label: "Model AI yang diizinkan",
      description: "Model untuk berbagai keperluan, opsi cadangan, dan anggota organisasi, dalam format <koneksi>/<model>. Secara default semua model dalam penerapan ini diizinkan. Organisasi hanya dapat mengizinkan model dari daftar tersebut.",
    },
    "models.policy.personalChoice": {
      label: "Izinkan pengguna memilih model AI sendiri",
      description: "Setiap orang dapat memilih model yang diizinkan untuk Copilot dan bantuan menulis. Jika dinonaktifkan, semua orang memakai model organisasi. Pilihan pribadi disimpan dan berlaku lagi saat opsi diaktifkan kembali.",
    },
    "models.policy.memberKeys": {
      label: "Kunci API pribadi untuk model AI",
      description: "Izinkan anggota terpilih menggunakan kunci pribadi dari penyedia yang dipilih dalam obrolan dengan Copilot. Kosongkan untuk menonaktifkan akses.",
    },
    "models.policy.privateData": {
      label: "Data model AI yang hanya disimpan di server perusahaan sendiri",
      description: "Jenis data yang hanya dikirim ke koneksi bertanda privat pada perangkat milik perusahaan (messages, documents, recordings, typed, files). Panggilan ini tidak pernah memakai penyedia eksternal, bahkan sebagai cadangan. Panggilan menunggu atau gagal dengan penjelasan alasannya.",
    },
    "models.speech.maxCharacters": {
      label: "Panjang maksimum teks yang dibacakan",
      description: "Jumlah maksimum karakter yang dibaca sekaligus oleh model suara atau perangkat. Teks lebih panjang dibaca hingga akhir kalimat dekat batas itu. API suara OpenAI menerima maksimal 4096 karakter per permintaan.",
    },
    "models.speech.voice": {
      label: "Suara model untuk pembacaan nyaring",
      description: "Suara penyedia untuk membaca nyaring. Jika tidak diatur, model suara Gemini menggunakan Zephyr dan model lain menggunakan alloy. Perangkat memilih suaranya sendiri.",
    },
    "models.voice.companyOnly": {
      label: "Proses input suara hanya di perusahaan",
      description: "Audio tetap di perangkat atau hanya dikirim ke koneksi bertanda pribadi yang berjalan di mesin milik perusahaan. Model suara cloud tidak pernah dipanggil dan layanan produsen tidak ditawarkan.",
    },
    "models.voice.ending": {
      label: "Saat input suara selesai",
      description: "Setelah selesai, send langsung mengirim hasil dikte dan review membiarkannya di kotak penulisan untuk diedit.",
      options: { "review": "Tinjau sebelum mengirim", "send": "Kirim" },
    },
    "models.voice.engine": {
      label: "Mesin input suara pilihan",
      description: "Mesin yang dicoba lebih dulu di antara yang diizinkan. Organisasi dapat mengunci pilihan agar pengguna tidak memilih sendiri.",
      options: { "device": "Perangkat", "server": "Server", "vendor": "Layanan produsen" },
    },
    "models.voice.engines": {
      label: "Mesin yang diizinkan untuk input suara",
      description: "Menentukan tempat ucapan dapat diubah menjadi teks. server memakai model suara yang dipanggil ruang kerja. Dengan device, pengenalan berjalan di perangkat pengguna dan audio tetap di sana. vendor mengirim audio ke layanan pembuat browser atau ponsel. Organisasi dapat mempersempit daftar yang diizinkan dalam penerapan. Pengenalan di perangkat dan layanan produsen juga memiliki sakelar masing-masing.",
    },
    "models.voice.language": {
      label: "Bahasa input suara",
      description: "Bahasa dikte di kotak penulisan berupa tag seperti en-US atau zh-CN. Jika tidak disetel, gunakan bahasa antarmuka.",
    },
    "models.voice.maxSeconds": {
      label: "Durasi maksimum sekali input suara",
      description: "Durasi maksimum satu kali dikte ke kotak penulisan dalam detik. Saat batas tercapai, teks tetap di kotak untuk ditinjau.",
    },
    "models.voice.messageMaxSeconds": {
      label: "Durasi maksimum rekaman pesan suara",
      description: "Durasi maksimum pesan suara dalam detik. Batas Google Chat adalah 10 menit.",
    },
    "models.voice.monthlySeconds": {
      label: "Anggaran bulanan input suara dalam detik",
      description: "Jumlah detik audio yang boleh ditranskripsikan organisasi dengan model suara per bulan kalender (UTC). 0 berarti tanpa batas. Setelah habis, input suara ditolak beserta alasannya hingga akhir bulan. Pengenalan di perangkat tidak dihitung.",
    },
    "models.voice.onDevice": {
      label: "Pengenalan input suara di perangkat",
      description: "Mengizinkan pengenalan lokal oleh browser atau fitur bawaan ponsel. Audio dan teks tetap di perangkat sehingga hanya mesin ini yang dapat digunakan dalam percakapan terenkripsi menyeluruh. Server hanya mencatat bahwa sesi berlangsung. Jika dinonaktifkan, percakapan terenkripsi tidak memiliki input suara.",
    },
    "models.voice.silence": {
      label: "Kirim input suara saat saya berhenti bicara",
      description: "Durasi hening dalam detik sebelum input suara berakhir dan hasil dikte dikirim. Nilai 0 berarti jeda tidak pernah mengakhiri input. Pada 2026, Gemini dari Google berhenti mengakhiri input saat jeda, sehingga opsi ini nonaktif secara default. Biasanya dipilih 2 detik.",
    },
    "models.voice.tidy": {
      label: "Rapikan hasil dikte",
      description: "ID penggunaan suara, seperti copilot.voice, yang transkripnya dirapikan model teks cepat sebelum dikirim. Model hanya menerima ucapan, menghapus kata pengisi dan awalan yang terputus, serta memperbaiki tanda baca tanpa menambah kata atau mengubah makna. Pengguna melihat hasil sebagai saran dan bisa kembali ke teks semula. Secara default, daftar kosong dan perapian nonaktif.",
    },
    "models.voice.vendorService": {
      label: "Layanan input suara dari pembuat browser atau ponsel",
      description: "Mengizinkan layanan suara pembuat browser atau ponsel yang mengirim audio ke perusahaan itu. Organisasi Anda tidak mengonfigurasi layanan ini dan tidak ada yang memilih wilayahnya. Layanan nonaktif kecuali diaktifkan di sini dan hanya tersedia jika penerapan mencantumkan vendor di models.voice.engines. Tidak pernah digunakan untuk percakapan terenkripsi menyeluruh atau bila audio harus tetap di perusahaan.",
    },
    "models.live.maxSeconds": {
      label: "Durasi maksimum satu ucapan langsung (detik)",
      description: "Durasi maksimum dalam detik untuk satu ucapan dalam panggilan yang dikirim utuh ke model suara. Ucapan yang lebih panjang ditolak sebelum selesai dibaca. Rentang terpanjang trek rekaman adalah 30 menit.",
    },
    "models.budget.ownWorkMonthlyLimit": {
      label: "Anggaran bulanan kerja mandiri agen per orang (USD)",
      description: "Batas mutlak biaya bulanan untuk kerja mandiri agen tiap orang. Batas panggilan harian tetap berlaku. Kosongkan agar biaya ini tidak dibatasi.",
    },
    "models.budget.conversationMonthlyLimit": {
      label: "Anggaran bulanan percakapan dengan agen per orang (USD)",
      description: "Batas mutlak biaya bulanan percakapan tiap orang dengan agennya, termasuk panggilan alat selama percakapan. Kosongkan agar biaya ini tidak dibatasi.",
    },
  },
  "vi-VN": {
    "models.allowance.docStyleImitation": {
      label: "Hạn mức AI mô phỏng định dạng hoặc văn phong tài liệu (mỗi tháng)",
      description: "Số lần mỗi người có thể soạn bản nháp mô phỏng cấu trúc hoặc văn phong của tài liệu mẫu trong một tháng dương lịch (UTC). Mặc định là 30 theo hạn mức hằng tháng được công bố cho Google Workspace Business Plus. Đặt thành 0 để tạm dừng.",
    },
    "models.allowance.imageGeneration": {
      label: "Hạn mức AI tạo hình ảnh (mỗi tháng)",
      description: "Số hình ảnh mỗi người có thể tạo bằng mô hình hình ảnh trong một tháng dương lịch (UTC). Mặc định là 30 theo hạn mức hằng tháng dùng chung cho tính năng tạo ảnh cao cấp được công bố cho Google Workspace Business Plus. Đặt thành 0 để tạm dừng.",
    },
    "models.allowance.presentationGeneration": {
      label: "Hạn mức AI tạo bài thuyết trình (mỗi ngày)",
      description: "Số bài thuyết trình mỗi người có thể tạo từ dàn ý đã duyệt trong một ngày theo lịch (UTC). Mặc định là 20 theo hạn mức hằng ngày được công bố cho Google Workspace Business Plus. Đặt thành 0 để tạm dừng.",
    },
    "models.allowance.sheetGeneration": {
      label: "Hạn mức AI tạo và chỉnh sửa bảng tính (mỗi tháng)",
      description: "Số lần mỗi người có thể dùng mô hình để tạo hoặc chỉnh sửa bảng tính trong một tháng dương lịch (UTC). Mặc định là 100 theo hạn mức hằng tháng được công bố cho Google Workspace Business Plus. Đặt thành 0 để tạm dừng.",
    },
    "models.allowance.sheetCanvas": {
      label: "Hạn mức AI tạo khung bảng tính (mỗi tháng)",
      description: "Số lần mỗi người có thể dùng mô hình để tạo hoặc tinh chỉnh khung bảng tính trong một tháng dương lịch (UTC). Mặc định là 60 theo hạn mức hằng tháng được công bố cho Google Workspace Business Plus. Đặt thành 0 để tạm dừng.",
    },
    "models.allowance.pdfSpokenSummary": {
      label: "Hạn mức AI tóm tắt PDF bằng giọng nói (mỗi ngày)",
      description: "Số bản tóm tắt bằng giọng nói cho tệp PDF mỗi người có thể tạo trong một ngày theo lịch (UTC). Mặc định là 20 theo hạn mức hằng ngày được công bố cho Google Workspace Business Plus. Đặt thành 0 để tạm dừng.",
    },
    "models.allowance.driveOrganize": {
      label: "Hạn mức AI sắp xếp tệp trên Drive bằng mô hình (mỗi tháng)",
      description: "Số lần mỗi người có thể xem trước phương án sắp xếp tệp trên Drive do AI hỗ trợ trong một tháng dương lịch (UTC). Mặc định là 30 theo hạn mức hằng tháng được công bố cho Google Workspace Business Plus. Đặt thành 0 để tạm dừng.",
    },
    "models.budget.interactive": {
      label: "Tác vụ tương tác khi hết ngân sách mô hình AI",
      description: "Khi hết ngân sách hoặc hạn mức, từ chối lệnh gọi mà người dùng đang chờ như với tác vụ hàng loạt, hoặc cảnh báo rồi tiếp tục. Từ chối là lựa chọn nghiêm ngặt hơn.",
      options: { "refuse": "Từ chối", "warn": "Cảnh báo và tiếp tục" },
    },
    "models.budget.meetingLimit": {
      label: "Ngân sách AI cho mỗi cuộc họp (USD)",
      description: "Mức trần chi phí cho mô hình, phiên âm trực tiếp và giọng nói của tác nhân chủ trì trong một cuộc họp. Nếu để trống, áp dụng ngân sách tác nhân của người chỉ định.",
    },
    "models.budget.monthlyLimit": {
      label: "Ngân sách mô hình AI hằng tháng (USD)",
      description: "Chi phí gọi mô hình ước tính của tổ chức trong một tháng dương lịch (UTC) theo giá mô hình. Khi hết ngân sách, tác vụ hàng loạt bị từ chối kèm lý do. Tác vụ tương tác sẽ có cảnh báo hoặc bị từ chối theo thiết lập bên dưới. Để trống thì không giới hạn ngân sách.",
    },
    "models.budget.personMonthlyLimit": {
      label: "Hạn mức mô hình AI mỗi tháng cho mỗi người (USD)",
      description: "Áp dụng cùng cách tính cho các lệnh gọi của từng người. Một người hết hạn mức không ảnh hưởng đến người khác. Để trống để không đặt hạn mức.",
    },
    "models.budget.spaceMonthlyLimit": {
      label: "Ngân sách AI hằng tháng cho mỗi không gian (USD)",
      description: "Mức trần chi phí hằng tháng của tác nhân quản lý trong một không gian. Nếu để trống, áp dụng ngân sách tác nhân của người chỉ định.",
    },
    "models.budget.replay": {
      label: "Ngân sách hằng tháng để chạy lại mô hình AI trong môi trường cách ly (USD)",
      description: "Mức trần chi phí hằng tháng dành riêng cho việc chạy lại các bản phát hành cấu hình AI trong môi trường cách ly (mục M.4). Hiển thị trong mỗi bản xem trước chi phí và áp dụng trước cũng như trong khi gọi chạy lại. Để trống để không giới hạn riêng khoản này.",
    },
    "models.budget.warnPercent": {
      label: "Ngưỡng cảnh báo mô hình AI (% ngân sách)",
      description: "Khi đạt tỷ lệ ngân sách hoặc hạn mức này, lệnh gọi vẫn tiếp tục và người gọi sẽ được thông báo. 90 là ngưỡng cuối cùng Google Cloud Billing đề xuất trước khi hết ngân sách.",
    },
    "models.features.withheld": {
      label: "Tính năng AI không được cung cấp",
      description: "ID các tính năng AI mà không tổ chức nào trong bản triển khai này được phép bật (ví dụ copilot.assistant). Tính năng trong danh sách đã bật sẽ ngừng hoạt động. Mỗi tổ chức có thể bật các tính năng còn lại trong Bảng điều khiển quản trị › Ứng dụng › Mô hình và chính sách AI › Tính năng.",
    },
    "models.traces.retentionDays": {
      label: "Thời gian lưu dấu vết lệnh gọi mô hình (ngày)",
      description: "Số ngày lưu dấu vết lệnh gọi mô hình đã tự động che thông tin nhạy cảm để chẩn đoán quy trình và đánh giá tác vụ chuyên biệt. Không hỗ trợ truy vấn theo cá nhân.",
    },
    "models.personal.model": {
      label: "Mô hình AI của tôi",
      description: "Mô hình đã chọn cho Copilot và trợ lý viết, theo dạng <kết nối>/<mô hình>. Chỉ dùng khi tổ chức cho phép tự chọn và cho phép dùng mô hình này. Nếu không, mô hình của tổ chức sẽ trả lời và thông báo cho bạn.",
    },
    "models.policy.allowedModels": {
      label: "Mô hình AI được phép dùng",
      description: "Các mô hình được phép dùng cho từng mục đích, phương án dự phòng và thành viên của tổ chức, theo dạng <kết nối>/<mô hình>. Mặc định cho phép mọi mô hình của bản triển khai. Tổ chức chỉ được phép chọn trong danh sách này.",
    },
    "models.policy.personalChoice": {
      label: "Cho phép người dùng tự chọn mô hình AI",
      description: "Mỗi người có thể chọn một mô hình được phép dùng cho Copilot và trợ lý viết. Khi tắt, mọi người dùng mô hình của tổ chức. Lựa chọn cá nhân được lưu và có hiệu lực khi bật lại.",
    },
    "models.policy.memberKeys": {
      label: "Khóa API cá nhân cho mô hình AI",
      description: "Cho phép các thành viên đã chọn dùng khóa cá nhân của nhà cung cấp được chọn khi trò chuyện với Copilot. Để trống để tắt quyền truy cập.",
    },
    "models.policy.privateData": {
      label: "Dữ liệu mô hình AI chỉ lưu trên máy chủ riêng của công ty",
      description: "Loại dữ liệu chỉ gửi đến các kết nối được đánh dấu riêng tư và chạy trên máy của công ty (messages, documents, recordings, typed, files). Lệnh gọi có dữ liệu này không bao giờ dùng nhà cung cấp bên ngoài, kể cả dự phòng. Lệnh gọi sẽ chờ hoặc thất bại và nêu lý do.",
    },
    "models.speech.maxCharacters": {
      label: "Độ dài tối đa của văn bản đọc thành tiếng",
      description: "Số ký tự tối đa mà mô hình giọng nói hoặc thiết bị đọc mỗi lần. Văn bản dài hơn được đọc đến hết câu gần giới hạn đó. API giọng nói của OpenAI nhận tối đa 4096 ký tự mỗi yêu cầu.",
    },
    "models.speech.voice": {
      label: "Giọng của mô hình dùng để đọc thành tiếng",
      description: "Giọng của nhà cung cấp để đọc thành tiếng. Nếu chưa đặt, các mô hình giọng nói Gemini dùng Zephyr, các mô hình khác dùng alloy. Thiết bị tự chọn giọng riêng.",
    },
    "models.voice.companyOnly": {
      label: "Chỉ xử lý giọng nói trong công ty",
      description: "Âm thanh ở lại trên thiết bị hoặc chỉ được gửi đến kết nối đánh dấu là riêng tư chạy trên máy của công ty. Không bao giờ gọi mô hình giọng nói đám mây hay cung cấp dịch vụ của nhà sản xuất.",
    },
    "models.voice.ending": {
      label: "Khi kết thúc nhập liệu bằng giọng nói",
      description: "Khi kết thúc, send gửi ngay nội dung đã đọc còn review giữ nội dung trong ô soạn để chỉnh sửa.",
      options: { "review": "Kiểm tra trước khi gửi", "send": "Gửi" },
    },
    "models.voice.engine": {
      label: "Bộ máy nhập liệu bằng giọng nói ưu tiên",
      description: "Bộ máy được thử đầu tiên trong số các bộ máy được phép. Tổ chức có thể khóa để người dùng không tự chọn.",
      options: { "device": "Thiết bị", "server": "Máy chủ", "vendor": "Dịch vụ của nhà sản xuất" },
    },
    "models.voice.engines": {
      label: "Bộ máy được phép dùng để nhập liệu bằng giọng nói",
      description: "Xác định nơi chuyển lời nói thành văn bản. server dùng mô hình giọng nói do không gian làm việc gọi. Với device, thiết bị của người dùng tự nhận dạng và âm thanh không rời khỏi thiết bị. vendor gửi âm thanh đến dịch vụ của nhà sản xuất trình duyệt hoặc điện thoại. Tổ chức có thể thu hẹp danh sách được phép khi triển khai. Nhận dạng trên thiết bị và dịch vụ của nhà sản xuất còn có công tắc riêng.",
    },
    "models.voice.language": {
      label: "Ngôn ngữ nhập liệu bằng giọng nói",
      description: "Ngôn ngữ đọc vào ô soạn, dưới dạng thẻ như en-US hoặc zh-CN. Nếu không đặt, dùng ngôn ngữ giao diện.",
    },
    "models.voice.maxSeconds": {
      label: "Thời lượng tối đa mỗi lần nhập bằng giọng nói",
      description: "Số giây tối đa cho một lần đọc vào ô soạn. Khi đạt giới hạn, văn bản vẫn nằm trong ô để kiểm tra.",
    },
    "models.voice.messageMaxSeconds": {
      label: "Thời lượng ghi âm tin nhắn thoại tối đa",
      description: "Thời lượng tối đa của tin nhắn thoại tính bằng giây. Giới hạn của Google Chat là 10 phút.",
    },
    "models.voice.monthlySeconds": {
      label: "Ngân sách nhập liệu bằng giọng nói mỗi tháng (giây)",
      description: "Số giây âm thanh tổ chức có thể dùng mô hình giọng nói để chép lời mỗi tháng dương lịch (UTC). 0 là không giới hạn. Khi dùng hết, tính năng nhập bằng giọng nói bị từ chối kèm lý do đến hết tháng. Nhận dạng trên thiết bị không tính vào hạn mức.",
    },
    "models.voice.onDevice": {
      label: "Nhận dạng giọng nói trên thiết bị khi nhập liệu",
      description: "Cho phép dùng tính năng nhận dạng trên thiết bị của trình duyệt hoặc tính năng tích hợp của điện thoại. Cả âm thanh và văn bản đều không rời thiết bị nên chỉ bộ máy này dùng được trong cuộc trò chuyện mã hóa đầu cuối. Máy chủ chỉ ghi nhận đã có một phiên. Nếu tắt, không thể nhập bằng giọng nói trong cuộc trò chuyện mã hóa.",
    },
    "models.voice.silence": {
      label: "Gửi nội dung nhập bằng giọng nói khi tôi ngừng nói",
      description: "Số giây im lặng trước khi kết thúc nhập bằng giọng nói và gửi nội dung đã đọc. Với 0, khoảng lặng không bao giờ kết thúc nhập liệu. Năm 2026, Gemini của Google đã bỏ hành vi kết thúc khi tạm ngừng nói nên tùy chọn này mặc định tắt. Mức thường dùng là 2 giây.",
    },
    "models.voice.tidy": {
      label: "Chỉnh lý nội dung nhập bằng giọng nói",
      description: "ID mục đích dùng giọng nói, như copilot.voice, có bản chép lời được mô hình văn bản nhanh chỉnh lý trước khi gửi. Mô hình chỉ nhận lời đã nói, bỏ từ đệm và phần mở đầu nói dở, sửa dấu câu, không thêm từ hay đổi nghĩa. Người dùng thấy bản đề xuất và có thể trở lại lời gốc. Mặc định để trống nên tính năng này tắt.",
    },
    "models.voice.vendorService": {
      label: "Dịch vụ nhập liệu bằng giọng nói của nhà sản xuất trình duyệt hoặc điện thoại",
      description: "Cho phép dịch vụ giọng nói gửi âm thanh đến nhà sản xuất trình duyệt hoặc điện thoại. Tổ chức chưa cấu hình dịch vụ này và chưa ai chọn khu vực xử lý. Dịch vụ mặc định tắt, chỉ khả dụng khi bật tại đây và bản triển khai có vendor trong models.voice.engines. Không bao giờ dùng cho trò chuyện mã hóa đầu cuối hoặc khi âm thanh phải ở trong công ty.",
    },
    "models.live.maxSeconds": {
      label: "Thời lượng tối đa mỗi lượt nói trực tiếp (giây)",
      description: "Số giây tối đa của một lượt nói trong cuộc gọi được gửi nguyên đoạn tới mô hình giọng nói. Lượt nói dài hơn sẽ bị từ chối trước khi đọc hết. Khoảng dài nhất của một bản ghi âm là 30 phút.",
    },
    "models.budget.ownWorkMonthlyLimit": {
      label: "Ngân sách hằng tháng cho tác nhân tự làm việc của mỗi người (USD)",
      description: "Mức trần chi phí hằng tháng cho tác nhân tự làm việc của từng người. Giới hạn số lần gọi hằng ngày vẫn áp dụng. Để trống để không giới hạn khoản này.",
    },
    "models.budget.conversationMonthlyLimit": {
      label: "Ngân sách hằng tháng cho mỗi người trò chuyện với tác nhân (USD)",
      description: "Mức trần chi phí hằng tháng cho các cuộc trò chuyện của từng người với tác nhân của mình, kể cả việc gọi công cụ trong lúc trò chuyện. Để trống để không giới hạn khoản này.",
    },
  },
  "ar-SA": {
    "models.allowance.docStyleImitation": {
      label: "حصة الذكاء الاصطناعي لمحاكاة تنسيق المستند أو أسلوب الكتابة (شهريًا)",
      description: "عدد المرات التي يمكن فيها لكل شخص إعداد مسودة تحاكي بنية مستند نموذجي أو أسلوبه في شهر تقويمي (UTC). القيمة الافتراضية 30 وفق الحصة الشهرية المعلنة لخدمة Google Workspace Business Plus. اضبط القيمة على 0 للإيقاف مؤقتًا.",
    },
    "models.allowance.imageGeneration": {
      label: "حصة الذكاء الاصطناعي لتوليد الصور (شهريًا)",
      description: "عدد الصور التي يمكن لكل شخص توليدها بنماذج الصور في شهر تقويمي (UTC). القيمة الافتراضية 30 وفق الحصة الشهرية المشتركة لتوليد الصور المميزة المعلنة لخدمة Google Workspace Business Plus. اضبط القيمة على 0 للإيقاف مؤقتًا.",
    },
    "models.allowance.presentationGeneration": {
      label: "حصة الذكاء الاصطناعي لإنشاء العروض التقديمية (يوميًا)",
      description: "عدد العروض التقديمية التي يمكن لكل شخص إنشاؤها من مخطط معتمد في يوم تقويمي (UTC). القيمة الافتراضية 20 وفق الحصة اليومية المعلنة لخدمة Google Workspace Business Plus. اضبط القيمة على 0 للإيقاف مؤقتًا.",
    },
    "models.allowance.sheetGeneration": {
      label: "حصة الذكاء الاصطناعي لإنشاء جداول البيانات ومراجعتها (شهريًا)",
      description: "عدد المرات التي يمكن فيها لكل شخص إنشاء جداول البيانات أو مراجعتها باستخدام نموذج في شهر تقويمي (UTC). القيمة الافتراضية 100 وفق الحصة الشهرية المعلنة لخدمة Google Workspace Business Plus. اضبط القيمة على 0 للإيقاف مؤقتًا.",
    },
    "models.allowance.sheetCanvas": {
      label: "حصة الذكاء الاصطناعي لإنشاء لوحة جدول بيانات (شهريًا)",
      description: "عدد المرات التي يمكن فيها لكل شخص إنشاء لوحة جدول بيانات أو تحسينها باستخدام نموذج في شهر تقويمي (UTC). القيمة الافتراضية 60 وفق الحصة الشهرية المعلنة لخدمة Google Workspace Business Plus. اضبط القيمة على 0 للإيقاف مؤقتًا.",
    },
    "models.allowance.pdfSpokenSummary": {
      label: "حصة الذكاء الاصطناعي للملخصات الصوتية لملفات PDF (يوميًا)",
      description: "عدد الملخصات الصوتية لملفات PDF التي يمكن لكل شخص توليدها في يوم تقويمي (UTC). القيمة الافتراضية 20 وفق الحصة اليومية المعلنة لخدمة Google Workspace Business Plus. اضبط القيمة على 0 للإيقاف مؤقتًا.",
    },
    "models.allowance.driveOrganize": {
      label: "حصة الذكاء الاصطناعي لتنظيم ملفات Drive باستخدام نموذج (شهريًا)",
      description: "عدد المرات التي يمكن فيها لكل شخص معاينة خطة لتنظيم ملفات Drive بمساعدة الذكاء الاصطناعي في شهر تقويمي (UTC). القيمة الافتراضية 30 وفق الحصة الشهرية المعلنة لخدمة Google Workspace Business Plus. اضبط القيمة على 0 للإيقاف مؤقتًا.",
    },
    "models.budget.interactive": {
      label: "المهام التفاعلية عند نفاد ميزانية نماذج الذكاء الاصطناعي",
      description: "عند نفاد الميزانية أو الحصة، ارفض الاستدعاءات التي ينتظرها المستخدم مثل المهام الدفعية، أو نبّهه وتابع. الرفض هو الخيار الأكثر تقييدًا.",
      options: { "refuse": "رفض", "warn": "التنبيه والمتابعة" },
    },
    "models.budget.meetingLimit": {
      label: "ميزانية الذكاء الاصطناعي لكل اجتماع (دولار أمريكي)",
      description: "سقف ملزم لإنفاق الوكيل المضيف في اجتماع واحد على النماذج والنسخ المباشر والصوت. إذا تُرك فارغًا، تسري ميزانية الوكيل الخاصة بمن كلّفه.",
    },
    "models.budget.monthlyLimit": {
      label: "الميزانية الشهرية لنماذج الذكاء الاصطناعي (دولار أمريكي)",
      description: "التكلفة المقدّرة لاستدعاءات المؤسسة خلال شهر تقويمي (UTC) بحسب أسعار النماذج. عند بلوغ الميزانية تُرفض المهام الدفعية مع ذكر السبب، وتظهر للمهام التفاعلية رسالة تحذير أو تُرفض حسب الإعداد أدناه. اترك الحقل فارغًا لعدم تقييد الميزانية.",
    },
    "models.budget.personMonthlyLimit": {
      label: "الحصة الشهرية لنماذج الذكاء الاصطناعي لكل شخص (دولار أمريكي)",
      description: "يُطبّق الحساب نفسه على استدعاءات كل شخص. لا يؤثر نفاد حصة أحدهم في الآخرين. اترك الحقل فارغًا لعدم تحديد حصة.",
    },
    "models.budget.spaceMonthlyLimit": {
      label: "الميزانية الشهرية للذكاء الاصطناعي لكل مساحة (دولار أمريكي)",
      description: "سقف شهري ملزم لإنفاق الوكيل المسؤول عن إدارة مساحة واحدة فيها. إذا تُرك فارغًا، تسري ميزانية الوكيل الخاصة بمن كلّفه.",
    },
    "models.budget.replay": {
      label: "الميزانية الشهرية لإعادة تشغيل نماذج الذكاء الاصطناعي في بيئة معزولة (دولار أمريكي)",
      description: "سقف شهري ملزم مخصص لإعادة تشغيل إصدارات إعدادات الذكاء الاصطناعي في بيئة معزولة (القسم M.4). يظهر في كل معاينة للتكلفة ويُطبّق قبل استدعاءات إعادة التشغيل وأثناءها. اترك الحقل فارغًا لعدم فرض سقف منفصل.",
    },
    "models.budget.warnPercent": {
      label: "عتبة التنبيه لنماذج الذكاء الاصطناعي (% من الميزانية)",
      description: "عند بلوغ هذه النسبة من الميزانية أو الحصة تستمر الاستدعاءات ويتلقى أصحابها تنبيهًا. 90 هي آخر عتبة يقترحها Google Cloud Billing قبل نفاد الميزانية.",
    },
    "models.features.withheld": {
      label: "ميزات الذكاء الاصطناعي غير المتاحة",
      description: "معرّفات ميزات الذكاء الاصطناعي التي لا يمكن لأي مؤسسة في هذا النشر تفعيلها (مثل copilot.assistant). تتوقف الميزات المفعّلة من هذه القائمة. يمكن لكل مؤسسة تفعيل الباقي من وحدة تحكم المشرف › التطبيقات › نماذج الذكاء الاصطناعي وسياساته › الميزات.",
    },
    "models.traces.retentionDays": {
      label: "مدة الاحتفاظ بآثار استدعاءات النماذج (بالأيام)",
      description: "عدد أيام الاحتفاظ بآثار استدعاءات النماذج بعد إخفاء البيانات الحساسة تلقائيًا لتشخيص العمليات وتقييم المهام المتخصصة. لا تتوفر استعلامات حسب الشخص.",
    },
    "models.personal.model": {
      label: "نموذج الذكاء الاصطناعي الخاص بي",
      description: "النموذج المختار لاستخدامه مع Copilot ومساعدة الكتابة، بصيغة <اتصال>/<نموذج>. يُستخدم إذا سمحت المؤسسة بالاختيار الشخصي وبهذا النموذج. وإلا يردّ نموذج المؤسسة ويُبلغك بذلك.",
    },
    "models.policy.allowedModels": {
      label: "نماذج الذكاء الاصطناعي المسموح بها",
      description: "النماذج المسموح بها لاستخدامات المؤسسة وخياراتها الاحتياطية وأعضائها، بصيغة <اتصال>/<نموذج>. يُسمح افتراضيًا بكل النماذج المتاحة في هذا النشر. لا يمكن للمؤسسة السماح بنماذج من خارج قائمته.",
    },
    "models.policy.personalChoice": {
      label: "السماح لكل مستخدم باختيار نموذج الذكاء الاصطناعي",
      description: "يمكن لكل شخص اختيار نموذج مسموح به لاستخدامه مع Copilot ومساعدة الكتابة. عند التعطيل يستخدم الجميع نموذج المؤسسة. تُحفظ الاختيارات الشخصية وتُطبّق عند إعادة التفعيل.",
    },
    "models.policy.memberKeys": {
      label: "مفاتيح API الشخصية لنماذج الذكاء الاصطناعي",
      description: "يتيح للأعضاء المحددين استخدام مفاتيحهم الشخصية لدى المزوّدين المختارين في المحادثات مع Copilot. اترك الحقل فارغًا لتعطيل الوصول.",
    },
    "models.policy.privateData": {
      label: "بيانات نماذج الذكاء الاصطناعي المحفوظة على خوادم الشركة فقط",
      description: "أنواع البيانات التي تُرسل فقط إلى الاتصالات المحددة كخاصة على أجهزة الشركة (messages، documents، recordings، typed، files). لا تستخدم هذه الاستدعاءات أي مزوّد خارجي حتى كخيار احتياطي، بل تنتظر أو تفشل مع توضيح السبب.",
    },
    "models.speech.maxCharacters": {
      label: "أقصى طول للنص المقروء بصوت عالٍ",
      description: "أقصى عدد أحرف يقرؤه نموذج الكلام أو الجهاز دفعة واحدة. يتوقف في النص الأطول عند نهاية جملة قريبة من الحد. تقبل واجهة API للكلام من OpenAI ما يصل إلى 4096 حرفًا في الطلب الواحد.",
    },
    "models.speech.voice": {
      label: "صوت النموذج للقراءة بصوت عالٍ",
      description: "صوت المزوّد للقراءة بصوت عالٍ. عند عدم التحديد تستخدم نماذج الكلام Gemini صوت Zephyr وتستخدم النماذج الأخرى alloy. يختار الجهاز صوته بنفسه.",
    },
    "models.voice.companyOnly": {
      label: "حصر معالجة الإدخال الصوتي داخل الشركة",
      description: "يبقى الصوت على الجهاز أو يُرسَل فقط إلى اتصالات موسومة بأنها خاصة وتعمل على أجهزة الشركة نفسها. لا يُستدعى أي نموذج كلام سحابي ولا تُعرض خدمة المصنّع.",
    },
    "models.voice.ending": {
      label: "عند انتهاء الإدخال الصوتي",
      description: "عند الانتهاء يرسل send النص المُملى فورًا، ويتركه review في حقل الكتابة لتعديله.",
      options: { "review": "المراجعة قبل الإرسال", "send": "إرسال" },
    },
    "models.voice.engine": {
      label: "محرّك الإدخال الصوتي المفضّل",
      description: "أول محرّك تتم تجربته من بين المحرّكات المسموح بها. يمكن للمؤسسة قفل الاختيار لمنع تغييره فرديًا.",
      options: { "device": "الجهاز", "server": "الخادم", "vendor": "خدمة المصنّع" },
    },
    "models.voice.engines": {
      label: "المحرّكات المسموح بها للإدخال الصوتي",
      description: "يحدّد أين يمكن تحويل الكلام إلى نص. يستخدم server نموذج كلام تستدعيه مساحة العمل. يجري التعرّف مع device على جهاز المستخدم ولا يغادره الصوت. يرسل vendor الصوت إلى خدمة الشركة المصنّعة للمتصفح أو الهاتف. يمكن للمؤسسة تضييق القائمة المسموح بها في النشر. وللتعرّف على الجهاز وخدمة المصنّع مفتاحان مستقلان أيضًا.",
    },
    "models.voice.language": {
      label: "لغة الإدخال الصوتي",
      description: "لغة الإملاء في حقول الكتابة كوسم مثل en-US أو zh-CN. تُستخدم لغة الواجهة عند عدم التحديد.",
    },
    "models.voice.maxSeconds": {
      label: "أقصى مدة للإدخال الصوتي في المرة الواحدة",
      description: "أقصى مدة للإملاء المتواصل في حقل الكتابة بالثواني. عند بلوغ الحد يبقى النص في الحقل للمراجعة.",
    },
    "models.voice.messageMaxSeconds": {
      label: "أقصى مدة لتسجيل رسالة صوتية",
      description: "أقصى مدة للرسالة الصوتية بالثواني. الحد في Google Chat هو 10 دقائق.",
    },
    "models.voice.monthlySeconds": {
      label: "ميزانية الإدخال الصوتي الشهرية بالثواني",
      description: "عدد ثواني الصوت التي يمكن للمؤسسة نسخها بنماذج الكلام في كل شهر تقويمي (UTC). يزيل 0 الحد. عند نفاد الميزانية يُرفض الإدخال الصوتي مع بيان السبب حتى نهاية الشهر. لا يُحتسب التعرّف على الجهاز.",
    },
    "models.voice.onDevice": {
      label: "التعرّف على الكلام على الجهاز للإدخال الصوتي",
      description: "يسمح بالتعرّف المحلي المدمج في المتصفح أو الهاتف. لا يغادر الصوت ولا النص الجهاز، لذا فهذا هو المحرّك الوحيد المتاح للمحادثات المشفّرة من طرف إلى طرف. يسجّل الخادم فقط أن جلسة قد جرت. عند تعطيله لا يتوفر الإدخال الصوتي في المحادثات المشفّرة.",
    },
    "models.voice.silence": {
      label: "إرسال الإدخال الصوتي عند التوقف عن الكلام",
      description: "مدة الصمت بالثواني قبل إنهاء الإدخال الصوتي وإرسال النص المُملى. تعني 0 أن التوقف المؤقت لا ينهي الإدخال أبدًا. في 2026 توقّف Gemini من Google عن إنهاء الإدخال عند الصمت، لذا فالخيار معطّل افتراضيًا. المدة الشائعة هي ثانيتان (2).",
    },
    "models.voice.tidy": {
      label: "تنقيح النص المُملى",
      description: "معرّفات استخدامات الصوت، مثل copilot.voice، التي ينقّح نموذج نصي سريع نصوصها قبل الإرسال. يتلقى النموذج الكلام وحده ويحذف الحشو والبدايات المتعثرة ويصحح الترقيم دون إضافة كلمات أو تغيير المعنى. يرى المستخدم النتيجة كاقتراح ويمكنه العودة إلى نص كلامه الأصلي. القائمة فارغة افتراضيًا والتنقيح معطّل.",
    },
    "models.voice.vendorService": {
      label: "خدمة الإدخال الصوتي من الشركة المصنّعة للمتصفح أو الهاتف",
      description: "يسمح باستخدام خدمة الكلام التي ترسل الصوت إلى الشركة المصنّعة للمتصفح أو الهاتف. لم تضبط مؤسستك هذه الخدمة ولم يختر أحد منطقتها. تظل معطّلة ما لم تفعّلها هنا، ولا تتاح إلا إذا شمل إعداد النشر models.voice.engines الخيار vendor. لا تُستخدم أبدًا في محادثة مشفّرة من طرف إلى طرف أو حين يجب إبقاء الصوت داخل الشركة.",
    },
    "models.live.maxSeconds": {
      label: "أقصى مدة للمداخلة الصوتية المباشرة (بالثواني)",
      description: "أقصى مدة بالثواني لمداخلة تُرسل كاملةً من مكالمة إلى نموذج الكلام. تُرفض المداخلة الأطول قبل انتهاء قراءتها. أقصى فترة لمسار مسجّل هي 30 دقيقة.",
    },
    "models.budget.ownWorkMonthlyLimit": {
      label: "الميزانية الشهرية لعمل الوكيل المستقل لكل شخص (دولار أمريكي)",
      description: "سقف شهري ملزم لتكلفة العمل المستقل لوكيل كل شخص. يسري أيضًا الحد اليومي للاستدعاءات. اترك الحقل فارغًا لعدم تقييد هذا البند.",
    },
    "models.budget.conversationMonthlyLimit": {
      label: "الميزانية الشهرية للمحادثات مع الوكيل لكل شخص (دولار أمريكي)",
      description: "سقف شهري ملزم لتكلفة محادثات كل شخص مع وكيله، بما فيها استدعاءات الأدوات أثناء المحادثة. اترك الحقل فارغًا لعدم تقييد هذا البند.",
    },
  },
  "fa-IR": {
    "models.allowance.docStyleImitation": {
      label: "سهمیهٔ هوش مصنوعی برای تقلید قالب‌بندی یا سبک نگارش سند (ماهانه)",
      description: "تعداد دفعاتی که هر نفر در یک ماه تقویمی (UTC) می‌تواند با تقلید از ساختار یا سبک نگارش سند نمونه پیش‌نویس بسازد. مقدار پیش‌فرض 30 است، طبق سهمیهٔ ماهانهٔ اعلام‌شده برای Google Workspace Business Plus. برای توقف موقت مقدار را 0 بگذارید.",
    },
    "models.allowance.imageGeneration": {
      label: "سهمیهٔ هوش مصنوعی برای تولید تصویر (ماهانه)",
      description: "تعداد تصویرهایی که هر نفر در یک ماه تقویمی (UTC) می‌تواند با مدل‌های تصویر تولید کند. مقدار پیش‌فرض 30 است، طبق سهمیهٔ ماهانهٔ مشترک تولید تصویر پیشرفته که برای Google Workspace Business Plus اعلام شده است. برای توقف موقت مقدار را 0 بگذارید.",
    },
    "models.allowance.presentationGeneration": {
      label: "سهمیهٔ هوش مصنوعی برای تولید ارائه (روزانه)",
      description: "تعداد ارائه‌هایی که هر نفر در یک روز تقویمی (UTC) می‌تواند از روی طرح کلی تأییدشده تولید کند. مقدار پیش‌فرض 20 است، طبق سهمیهٔ روزانهٔ اعلام‌شده برای Google Workspace Business Plus. برای توقف موقت مقدار را 0 بگذارید.",
    },
    "models.allowance.sheetGeneration": {
      label: "سهمیهٔ هوش مصنوعی برای تولید و ویرایش صفحه‌گسترده (ماهانه)",
      description: "تعداد دفعاتی که هر نفر در یک ماه تقویمی (UTC) می‌تواند با مدل، صفحه‌گسترده تولید یا ویرایش کند. مقدار پیش‌فرض 100 است، طبق سهمیهٔ ماهانهٔ اعلام‌شده برای Google Workspace Business Plus. برای توقف موقت مقدار را 0 بگذارید.",
    },
    "models.allowance.sheetCanvas": {
      label: "سهمیهٔ هوش مصنوعی برای ایجاد بوم صفحه‌گسترده (ماهانه)",
      description: "تعداد دفعاتی که هر نفر در یک ماه تقویمی (UTC) می‌تواند با مدل، بوم صفحه‌گسترده را بسازد یا بهبود دهد. مقدار پیش‌فرض 60 است، طبق سهمیهٔ ماهانهٔ اعلام‌شده برای Google Workspace Business Plus. برای توقف موقت مقدار را 0 بگذارید.",
    },
    "models.allowance.pdfSpokenSummary": {
      label: "سهمیهٔ هوش مصنوعی برای خلاصهٔ صوتی PDF (روزانه)",
      description: "تعداد خلاصه‌های صوتی فایل‌های PDF که هر نفر در یک روز تقویمی (UTC) می‌تواند تولید کند. مقدار پیش‌فرض 20 است، طبق سهمیهٔ روزانهٔ اعلام‌شده برای Google Workspace Business Plus. برای توقف موقت مقدار را 0 بگذارید.",
    },
    "models.allowance.driveOrganize": {
      label: "سهمیهٔ هوش مصنوعی برای مرتب‌سازی فایل‌های Drive با مدل (ماهانه)",
      description: "تعداد دفعاتی که هر نفر در یک ماه تقویمی (UTC) می‌تواند پیش‌نمایش طرح مرتب‌سازی فایل‌های Drive با کمک هوش مصنوعی را ببیند. مقدار پیش‌فرض 30 است، طبق سهمیهٔ ماهانهٔ اعلام‌شده برای Google Workspace Business Plus. برای توقف موقت مقدار را 0 بگذارید.",
    },
    "models.budget.interactive": {
      label: "کارهای تعاملی پس از اتمام بودجهٔ مدل‌های هوش مصنوعی",
      description: "وقتی بودجه یا سهمیه تمام شد، فراخوانی‌هایی را که کاربر منتظرشان است مانند کارهای دسته‌ای رد کنید یا هشدار دهید و ادامه دهید. رد کردن محدودیت سخت‌گیرانه‌تری است.",
      options: { "refuse": "رد کردن", "warn": "هشدار و ادامه" },
    },
    "models.budget.meetingLimit": {
      label: "بودجهٔ هوش مصنوعی برای هر جلسه (دلار آمریکا)",
      description: "سقف قطعی هزینهٔ عامل میزبان برای مدل‌ها، رونویسی زنده و صدا در هر جلسه. اگر خالی بماند، بودجهٔ عاملِ فردی که او را منصوب کرده اعمال می‌شود.",
    },
    "models.budget.monthlyLimit": {
      label: "بودجهٔ ماهانهٔ مدل‌های هوش مصنوعی (دلار آمریکا)",
      description: "هزینهٔ برآوردی فراخوانی‌های سازمان در یک ماه تقویمی (UTC) بر پایهٔ قیمت مدل‌ها. با رسیدن به سقف بودجه، کارهای دسته‌ای با ذکر دلیل رد می‌شوند و برای کارهای تعاملی بسته به تنظیم زیر هشداری نمایش داده می‌شود یا کار رد می‌شود. اگر خالی بماند بودجه محدود نیست.",
    },
    "models.budget.personMonthlyLimit": {
      label: "سهمیهٔ ماهانهٔ مدل‌های هوش مصنوعی برای هر نفر (دلار آمریکا)",
      description: "هزینهٔ فراخوانی‌های هر نفر به همین روش محاسبه می‌شود. تمام شدن سهمیهٔ یک نفر بر دیگران اثری ندارد. اگر سهمیه نمی‌خواهید، این قسمت را خالی بگذارید.",
    },
    "models.budget.spaceMonthlyLimit": {
      label: "بودجهٔ ماهانهٔ هوش مصنوعی برای هر فضا (دلار آمریکا)",
      description: "سقف قطعی هزینهٔ ماهانهٔ عامل مدیر در یک فضا. اگر خالی بماند، بودجهٔ عاملِ فردی که او را منصوب کرده اعمال می‌شود.",
    },
    "models.budget.replay": {
      label: "بودجهٔ ماهانهٔ بازاجرای مدل‌های هوش مصنوعی در محیط ایزوله (دلار آمریکا)",
      description: "سقف قطعی ماهانه مخصوص بازاجرای نسخه‌های تنظیمات هوش مصنوعی در محیط ایزوله (بخش M.4). در هر پیش‌نمایش هزینه نشان داده می‌شود و پیش از فراخوانی‌های بازاجرا و هنگام آن‌ها اعمال می‌شود. اگر خالی بماند، بازاجرا سقف جداگانه‌ای ندارد.",
    },
    "models.budget.warnPercent": {
      label: "آستانهٔ هشدار مدل‌های هوش مصنوعی (درصد بودجه)",
      description: "پس از مصرف این درصد از بودجه یا سهمیه، فراخوانی‌ها ادامه می‌یابند و به درخواست‌کنندگان هشدار داده می‌شود. 90 آخرین آستانه‌ای است که Google Cloud Billing پیش از اتمام بودجه پیشنهاد می‌کند.",
    },
    "models.features.withheld": {
      label: "قابلیت‌های ارائه‌نشدهٔ هوش مصنوعی",
      description: "شناسهٔ قابلیت‌های هوش مصنوعی که هیچ سازمانی در این استقرار نمی‌تواند فعال کند (مانند copilot.assistant). قابلیت‌های فعال این فهرست متوقف می‌شوند. هر سازمان می‌تواند بقیه را در کنسول مدیریت › برنامه‌ها › مدل‌ها و خط‌مشی‌های هوش مصنوعی › قابلیت‌ها فعال کند.",
    },
    "models.traces.retentionDays": {
      label: "مدت نگهداری ردگیری فراخوانی مدل‌ها (روز)",
      description: "تعداد روزهای نگهداری ردگیری‌های فراخوانی مدل با پنهان‌سازی خودکار داده‌های حساس برای عیب‌یابی فرایندها و ارزیابی وظایف تخصصی. جستجو بر اساس افراد ممکن نیست.",
    },
    "models.personal.model": {
      label: "مدل هوش مصنوعی من",
      description: "مدل انتخابی برای Copilot و کمک‌نگارش با قالب <اتصال>/<مدل>. وقتی به کار می‌رود که سازمان هم انتخاب شخصی و هم این مدل را مجاز بداند. در غیر این صورت مدل سازمان پاسخ می‌دهد و این موضوع را به شما اطلاع می‌دهد.",
    },
    "models.policy.allowedModels": {
      label: "مدل‌های مجاز هوش مصنوعی",
      description: "مدل‌های مجاز برای کاربردها، گزینه‌های جایگزین و اعضای سازمان، با قالب <اتصال>/<مدل>. به‌طور پیش‌فرض همهٔ مدل‌های این استقرار مجازند. سازمان فقط می‌تواند مدل‌های همین فهرست را مجاز کند.",
    },
    "models.policy.personalChoice": {
      label: "اجازهٔ انتخاب مدل هوش مصنوعی به کاربران",
      description: "هر فرد می‌تواند از میان مدل‌های مجاز برای Copilot و کمک‌نگارش مدلی انتخاب کند. با غیرفعال شدن این گزینه همه از مدل سازمان استفاده می‌کنند. انتخاب شخصی ذخیره می‌شود و با فعال‌سازی دوباره به کار می‌رود.",
    },
    "models.policy.memberKeys": {
      label: "کلیدهای API شخصی برای مدل‌های هوش مصنوعی",
      description: "اعضای منتخب می‌توانند در گفتگو با Copilot از کلیدهای شخصی ارائه‌دهندگان منتخب استفاده کنند. برای قطع دسترسی این قسمت را خالی بگذارید.",
    },
    "models.policy.privateData": {
      label: "داده‌های مدل‌های هوش مصنوعی محدود به سرورهای خود شرکت",
      description: "انواع داده‌ای که فقط به اتصال‌های دارای برچسب خصوصی روی دستگاه‌های خود شرکت فرستاده می‌شوند (messages، documents، recordings، typed، files). این فراخوانی‌ها حتی به‌عنوان جایگزین از ارائه‌دهندهٔ بیرونی استفاده نمی‌کنند و منتظر می‌مانند یا با ذکر دلیل ناموفق می‌شوند.",
    },
    "models.speech.maxCharacters": {
      label: "حداکثر طول متن برای بلندخوانی",
      description: "حداکثر تعداد نویسه‌ای که مدل گفتار یا دستگاه در هر نوبت می‌خواند. متن بلندتر تا پایان جمله‌ای نزدیک این حد خوانده می‌شود. API گفتار OpenAI در هر درخواست تا 4096 نویسه می‌پذیرد.",
    },
    "models.speech.voice": {
      label: "صدای مدل برای بلندخوانی",
      description: "صدای ارائه‌دهنده برای بلندخوانی. اگر تعیین نشود، مدل‌های گفتار Gemini از Zephyr و بقیه از alloy استفاده می‌کنند. دستگاه صدای خودش را انتخاب می‌کند.",
    },
    "models.voice.companyOnly": {
      label: "پردازش ورودی صوتی فقط در شرکت",
      description: "صدا روی دستگاه می‌ماند یا فقط به اتصال‌هایی با برچسب خصوصی فرستاده می‌شود که روی دستگاه‌های خود شرکت اجرا می‌شوند. مدل گفتار ابری هرگز فراخوانی نمی‌شود و سرویس سازنده در دسترس نیست.",
    },
    "models.voice.ending": {
      label: "هنگام پایان ورودی صوتی",
      description: "در پایان، send متن گفته‌شده را فوراً می‌فرستد و review آن را برای ویرایش در کادر نوشتن نگه می‌دارد.",
      options: { "review": "بازبینی پیش از ارسال", "send": "ارسال" },
    },
    "models.voice.engine": {
      label: "موتور ترجیحی ورودی صوتی",
      description: "نخستین موتوری که از میان موتورهای مجاز امتحان می‌شود. سازمان می‌تواند انتخاب را قفل کند تا کاربران خودشان انتخاب نکنند.",
      options: { "device": "دستگاه", "server": "سرور", "vendor": "سرویس سازنده" },
    },
    "models.voice.engines": {
      label: "موتورهای مجاز ورودی صوتی",
      description: "محل مجاز تبدیل گفتار به متن را تعیین می‌کند. server از مدل گفتاری استفاده می‌کند که فضای کاری فراخوانی می‌کند. با device تشخیص روی دستگاه کاربر انجام می‌شود و صدا از آن خارج نمی‌شود. vendor صدا را به سرویس سازندهٔ مرورگر یا تلفن می‌فرستد. سازمان می‌تواند فهرست مجاز هنگام استقرار را محدودتر کند. تشخیص روی دستگاه و سرویس سازنده هرکدام کلید جداگانه هم دارند.",
    },
    "models.voice.language": {
      label: "زبان ورودی صوتی",
      description: "زبان گفتار در کادرهای نوشتن با برچسبی مانند en-US یا zh-CN. اگر تنظیم نشود، زبان رابط کاربری به کار می‌رود.",
    },
    "models.voice.maxSeconds": {
      label: "حداکثر زمان هر ورودی صوتی",
      description: "حداکثر زمان هر بار گفتن در کادر نوشتن به ثانیه. با رسیدن به حد، متن برای بازبینی در کادر می‌ماند.",
    },
    "models.voice.messageMaxSeconds": {
      label: "حداکثر مدت ضبط پیام صوتی",
      description: "حداکثر مدت پیام صوتی به ثانیه. محدودیت Google Chat برابر با 10 دقیقه است.",
    },
    "models.voice.monthlySeconds": {
      label: "بودجهٔ ماهانهٔ ورودی صوتی به ثانیه",
      description: "تعداد ثانیه‌های صدایی که سازمان می‌تواند در هر ماه تقویمی (UTC) با مدل‌های گفتار رونویسی کند. 0 یعنی بدون محدودیت. پس از اتمام، ورودی صوتی تا پایان ماه با ذکر دلیل رد می‌شود. تشخیص روی دستگاه محاسبه نمی‌شود.",
    },
    "models.voice.onDevice": {
      label: "تشخیص ورودی صوتی روی دستگاه",
      description: "تشخیص محلی مرورگر یا قابلیت داخلی تلفن را مجاز می‌کند. صدا و متن از دستگاه خارج نمی‌شوند، بنابراین فقط این موتور در گفت‌وگوهای با رمزگذاری سرتاسری قابل استفاده است. سرور فقط وقوع نشست را ثبت می‌کند. با خاموش کردن این گزینه، ورودی صوتی در گفت‌وگوهای رمزگذاری‌شده در دسترس نیست.",
    },
    "models.voice.silence": {
      label: "ارسال ورودی صوتی هنگام توقف گفتار",
      description: "مدت سکوت به ثانیه تا پایان ورودی صوتی و ارسال متن گفته‌شده. با 0 مکث هرگز ورودی را پایان نمی‌دهد. از سال 2026 مکث دیگر ورودی را در Gemini شرکت Google پایان نمی‌دهد، بنابراین این گزینه پیش‌فرض خاموش است. معمولاً 2 ثانیه انتخاب می‌شود.",
    },
    "models.voice.tidy": {
      label: "ویرایش متن گفته‌شده",
      description: "شناسهٔ کاربردهای صوتی مانند copilot.voice که مدل متنی سریع پیش از ارسال، رونویسی آن‌ها را ویرایش می‌کند. مدل فقط گفته‌ها را می‌گیرد، واژه‌های زائد و شروع‌های نیمه‌کاره را حذف و نشانه‌گذاری را اصلاح می‌کند، بی‌آنکه واژه‌ای اضافه کند یا معنی را تغییر دهد. کاربر نتیجه را به‌صورت پیشنهاد می‌بیند و می‌تواند به متن اصلی برگردد. فهرست پیش‌فرض خالی و ویرایش خاموش است.",
    },
    "models.voice.vendorService": {
      label: "سرویس ورودی صوتی سازندهٔ مرورگر یا تلفن",
      description: "سرویس گفتار سازندهٔ مرورگر یا تلفن را مجاز می‌کند که صدا را به همان شرکت می‌فرستد. سازمان این سرویس را تنظیم نکرده و کسی منطقهٔ آن را انتخاب نکرده است. فقط اگر اینجا روشن شود و در استقرار، vendor در models.voice.engines باشد در دسترس است. در گفت‌وگوی با رمزگذاری سرتاسری یا وقتی صدا باید در شرکت بماند هرگز استفاده نمی‌شود.",
    },
    "models.live.maxSeconds": {
      label: "حداکثر مدت هر نوبت گفتار زنده (ثانیه)",
      description: "حداکثر طول یک نوبت گفتار در تماس که یکجا به مدل گفتار فرستاده می‌شود، به ثانیه. اگر طولانی‌تر باشد پیش از پایان خواندن رد می‌شود. طولانی‌ترین بازهٔ یک مسیر صوتی ضبط‌شده 30 دقیقه است.",
    },
    "models.budget.ownWorkMonthlyLimit": {
      label: "بودجهٔ ماهانهٔ کار خودکار عامل برای هر نفر (دلار آمریکا)",
      description: "سقف قطعی ماهانه برای هزینهٔ کار خودکار عامل هر نفر. محدودیت روزانهٔ فراخوانی نیز برقرار است. برای نامحدود بودن این مورد، این قسمت را خالی بگذارید.",
    },
    "models.budget.conversationMonthlyLimit": {
      label: "بودجهٔ ماهانهٔ گفتگو با عامل برای هر نفر (دلار آمریکا)",
      description: "سقف قطعی ماهانه برای هزینهٔ گفتگوی هر فرد با عامل خود، از جمله فراخوانی ابزارها در گفتگو. برای نامحدود بودن این مورد، این قسمت را خالی بگذارید.",
    },
  },
} satisfies Record<string, typeof zhCN>;
