import zhCN from "./settings.zh-CN.ts";

export default {
  "zh-CN": zhCN,
  "zh-TW": {
    "copilot.agentExternalActions": {
      label: "代理程式在工作區外的操作",
      description: "設定代理程式在工作區外的最高權限。可選擇允許、先詢問或禁止。",
      options: { "forbidden": "禁止", "ask": "先詢問", "allowed": "已允許" },
    },
    "copilot.agentSubmitForms": {
      label: "代理程式提交表單",
      description: "個人代理程式代為提交表單回覆時，預設先顯示內容並詢問。也可選擇允許或禁止。",
      options: { "forbidden": "禁止", "ask": "先詢問", "allowed": "已允許" },
    },
    "copilot.agentHearsMeetings": {
      label: "代理程式聆聽會議的規則",
      description: "是否允許已指派的代理程式即時聆聽通話。除非上層關閉，否則預設開啟。",
    },
    "copilot.agentHearsWithGuests": {
      label: "代理程式聆聽有訪客參與的會議的規則",
      description: "是否允許已指派的代理程式在有訪客時即時聆聽通話。關閉後，有訪客就無法開始聆聽，訪客加入時也會立即停止。",
    },
    "copilot.agentHostAdmit": {
      label: "主持代理程式 · 允許等候室的參與者加入",
      description: "設定主持代理程式「允許等候室的參與者加入」的權限上限。可禁止、要求先詢問主持人，或由主持人授權後允許執行。",
      options: { "never": "永不", "ask": "先詢問", "free": "允許（由主持人決定）" },
    },
    "copilot.agentHostAgenda": {
      label: "主持代理程式 · 管理議程及會議記錄",
      description: "設定主持代理程式「推進議程、暫擱議題、記錄決策和待解決的問題」的權限上限。可禁止、要求先詢問主持人，或由主持人授權後允許執行。",
      options: { "never": "永不", "ask": "先詢問", "free": "允許（由主持人決定）" },
    },
    "copilot.agentHostEndCall": {
      label: "主持代理程式 · 結束所有人的通話",
      description: "設定主持代理程式「結束所有人的通話」的權限上限。可禁止、要求先詢問主持人，或由主持人授權後允許執行。",
      options: { "never": "永不", "ask": "先詢問", "free": "允許（由主持人決定）" },
    },
    "copilot.agentHostLock": {
      label: "主持代理程式 · 鎖定會議或變更發言權限",
      description: "設定主持代理程式「鎖定會議或變更發言權限」的權限上限。可禁止、要求先詢問主持人，或由主持人授權後允許執行。",
      options: { "never": "永不", "ask": "先詢問", "free": "允許（由主持人決定）" },
    },
    "copilot.agentHostMessage": {
      label: "主持代理程式 · 語音發言及在通話聊天室傳送訊息",
      description: "設定主持代理程式「語音發言及在通話聊天室傳送訊息」的權限上限。可禁止、要求先詢問主持人，或由主持人授權後允許執行。",
      options: { "never": "永不", "ask": "先詢問", "free": "允許（由主持人決定）" },
    },
    "copilot.agentHostMute": {
      label: "主持代理程式 · 將參與者靜音及放下舉手",
      description: "設定主持代理程式「將參與者靜音及放下舉手」的權限上限。可禁止、要求先詢問主持人，或由主持人授權後允許執行。",
      options: { "never": "永不", "ask": "先詢問", "free": "允許（由主持人決定）" },
    },
    "copilot.agentHostRecord": {
      label: "主持代理程式 · 開始或停止錄製會議",
      description: "設定主持代理程式「開始或停止錄製會議」的權限上限。可禁止、要求先詢問主持人，或由主持人授權後允許執行。",
      options: { "never": "永不", "ask": "先詢問", "free": "允許（由主持人決定）" },
    },
    "copilot.agentHostRemoveParticipant": {
      label: "主持代理程式 · 從通話中移除參與者",
      description: "設定主持代理程式「從通話中移除參與者」的權限上限。可禁止、要求先詢問主持人，或由主持人授權後允許執行。",
      options: { "never": "永不", "ask": "先詢問", "free": "允許（由主持人決定）" },
    },
    "copilot.agentOrganizationAgentSpaces": {
      label: "在聊天室指派組織代理程式",
      description: "是否允許聊天室管理員指派已分配給該聊天室的組織代理程式。關閉後，只能指派個人代理程式。",
    },
    "copilot.agentSpaceAdmit": {
      label: "聊天室代理程式 · 核准加入要求及提議新增成員",
      description: "設定聊天室代理程式「依聊天室准入規則核准加入要求或提議新增成員」的權限上限。可禁止、要求先詢問管理員，或由管理員授權後允許執行。",
      options: { "never": "永不", "ask": "先詢問", "free": "允許（由管理員決定）" },
    },
    "copilot.agentSpaceAnswer": {
      label: "聊天室代理程式 · 回答問題及歡迎新成員",
      description: "設定聊天室代理程式「回答問題及歡迎新成員」的權限上限。可禁止、要求先詢問管理員，或由管理員授權後允許執行。",
      options: { "never": "永不", "ask": "先詢問", "free": "允許（由管理員決定）" },
    },
    "copilot.agentSpaceDecisionLog": {
      label: "聊天室代理程式 · 將決策寫入聊天室決策記錄",
      description: "設定聊天室代理程式「將決策寫入聊天室決策記錄」的權限上限。可禁止、要求先詢問管理員，或由管理員授權後允許執行。",
      options: { "never": "永不", "ask": "先詢問", "free": "允許（由管理員決定）" },
    },
    "copilot.agentSpaceManagedMode": {
      label: "聊天室代理程式的代管模式",
      description: "是否允許聊天室管理員開啟代管模式，讓代理程式未被提及時也能主動工作。關閉後，只有在被提及時才會回應。",
    },
    "copilot.agentSpacePin": {
      label: "聊天室代理程式 · 釘選及取消釘選訊息",
      description: "設定聊天室代理程式「釘選及取消釘選訊息」的權限上限。可禁止、要求先詢問管理員，或由管理員授權後允許執行。",
      options: { "never": "永不", "ask": "先詢問", "free": "允許（由管理員決定）" },
    },
    "copilot.agentSpaceSummaries": {
      label: "聊天室代理程式 · 發布聊天室摘要及討論串結論",
      description: "設定聊天室代理程式「發布聊天室摘要及討論串結論」的權限上限。可禁止、要求先詢問管理員，或由管理員授權後允許執行。",
      options: { "never": "永不", "ask": "先詢問", "free": "允許（由管理員決定）" },
    },
    "copilot.agentSpaceTodos": {
      label: "聊天室代理程式 · 提議個人待辦事項及傳送提醒",
      description: "設定聊天室代理程式「提議個人待辦事項及傳送提醒」的權限上限。可禁止、要求先詢問管理員，或由管理員授權後允許執行。",
      options: { "never": "永不", "ask": "先詢問", "free": "允許（由管理員決定）" },
    },
    "copilot.agentWakeConcurrency": {
      label: "每個組織可同時主動喚醒的數量",
      description: "組織在 copilot.agents 佇列中可同時執行的主動喚醒工作數（預設 4，最多 64）。團隊每 1 分鐘喚醒一次時可調高。",
    },
    "copilot.agentWakeMinMinutes": {
      label: "允許的最短喚醒間隔（分鐘）",
      description: "下層可選的最短主動檢查間隔（1 至 1440 分鐘，預設 10）。下層只能調高下限。在組織層級將下限調低（例如 1），即可讓部門、群組或個人縮短間隔至此下限。",
    },
    "copilot.agentWakeMinutes": {
      label: "代理程式檢查間隔（分鐘）",
      description: "個人代理程式在工作時段內每隔幾分鐘檢查一次（1 至 1440，預設 10）。除非上層允許，否則下層只能降低頻率。",
    },
    "copilot.agentWakeSchedule": {
      label: "代理程式定期檢查",
      description: "個人代理程式在每位員工的工作時段內檢查待辦工作的頻率。相關的工作區事件也可喚醒代理程式。",
    },
    "copilot.callBargeInMs": {
      label: "打斷代理程式所需的說話時間（毫秒）",
      description: "參與者持續說話多久才會打斷主持代理程式的發言，以免短暫雜音造成干擾。",
    },
    "copilot.callSpeakingShare": {
      label: "代理程式發言時間上限（%）",
      description: "不含簡報時段，主持代理程式可占發言總時間的最高百分比。",
    },
    "copilot.callTurnPauseMs": {
      label: "通話中發言前的停頓（毫秒）",
      description: "參與者停止說話後，主持代理程式開始發言前等待的毫秒數。",
    },
    "copilot.callUnpromptedCooldownSeconds": {
      label: "主持代理程式主動發言間隔（秒）",
      description: "通話中主持代理程式兩次主動發言之間至少須間隔的秒數（AGH-032）。",
    },
    "copilot.callUnpromptedPerHour": {
      label: "主持代理程式每小時主動發言次數",
      description: "主持代理程式在同一通通話中每小時主動發言的次數上限（AGH-032）。直接向代理程式提問仍會得到回答。",
    },
    "copilot.maxTurns": {
      label: "每次回答的模型呼叫次數",
      description: "Copilot 回答一則提示時呼叫模型的次數上限，每次之後都會執行模型要求的工具。預設為 10，與 OpenAI Agents SDK 的 max_turns 相同。組織可調低上限。",
    },
    "copilot.meetingRecaps": {
      label: "缺席會議摘要",
      description: "若你受邀但未出席會議，且有權閱讀會議記錄，記錄完成後，工作區代理程式會私下傳送摘要給你。",
    },
    "copilot.policy": {
      label: "組織的助理政策",
      description: "組織的所有助理都優先遵守的指示，例如哪些資訊須保密、如何處理客戶資料。個人的 agent.md 無法變更這些指示，指示也不會授予存取權。",
    },
    "copilot.profile": {
      label: "指示",
      description: "以 Markdown 撰寫的助理指示，即 agent.md 的內文，說明服務對象、運作方式與偏好。這些指示不會授予存取權或啟用工具。",
    },
    "copilot.profile.language": {
      label: "回覆語言",
      description: "助理回覆所用的語言標籤，例如 en-US 或 zh-CN。留空時以提問的語言回覆。",
    },
    "copilot.profile.name": {
      label: "助理名稱",
      description: "助理自稱的名稱。預設使用組織設定，除非組織已鎖定，否則每個人都能自訂。",
    },
    "copilot.profile.style": {
      label: "風格",
      description: "助理的寫作風格，可選均衡、簡潔、詳細、友善或正式。",
      options: { "balanced": "均衡", "concise": "簡潔", "detailed": "詳細", "friendly": "親切", "formal": "正式" },
    },
    "copilot.readAloud": {
      label: "朗讀 Copilot 的回答",
      description: "收到 Copilot 的新回答時，使用組織的語音模型朗讀。允許使用裝置端引擎時，也可使用裝置語音。預設關閉，由本人開啟。回答下方的按鈕隨時可朗讀該則回答。",
    },
    "copilot.retentionDays": {
      label: "對話保留天數",
      description: "與 Copilot 的對話在最後一次互動後保留多久。預設為 548 天，相當於 Google 預設保留 Gemini 應用程式活動的 18 個月，使用者另有選擇時除外。",
    },
    "copilot.pendingChanges.ownRequests": {
      label: "直接交辦給個人秘書的文件修改",
      description: "在對話中直接要求個人秘書修改文件時，可直接寫入並一步復原（direct），或寫入工作樹等待確認（pending）。下層只能收緊限制。",
      options: { "pending": "待確認的變更（工作樹）", "direct": "直接修改，可一步復原" },
    },
    "copilot.pendingChanges.autonomous": {
      label: "代理程式自主修改文件",
      description: "個人秘書或個人流程自主修改私人文件時，預設寫入工作樹等待確認（pending），也可在規則允許時直接寫入（direct）。外部 MCP、OAuth、瀏覽器代理程式及共用雲端硬碟的修改一律須確認。組織下層只能收緊限制。",
      options: { "pending": "待確認的變更（工作樹）", "direct": "規則允許時直接修改" },
    },
    "copilot.pendingChanges.detailDeleteCells": {
      label: "須查看詳細資料的儲存格刪除門檻",
      description: "待確認的變更刪除的試算表儲存格數超過此值（預設 50）時，必須先開啟詳細資料才能確認。下層只能調低此門檻。",
    },
    "copilot.pendingChanges.detailDeleteParagraphs": {
      label: "須查看詳細資料的段落刪除門檻",
      description: "待確認的變更刪除的文件段落數超過此值（預設 10）時，必須先開啟詳細資料才能確認。下層只能調低此門檻。",
    },
    "copilot.personalSkills": {
      label: "成員自訂技能",
      description: "允許成員在 Copilot 及流程的「提問」步驟使用為工作區代理程式編寫的技能。關閉後，個人技能仍保留在雲端硬碟，但不會被使用。組織發布的技能不受影響。",
    },
    "copilot.agentAutonomy": {
      label: "代理程式自主程度",
      description: "設定代理程式可自行執行的範圍（WSA-011）。suggest 僅提出建議，forMe 只執行影響本人的操作，其餘先建議，forMeAndOthers 也可依個人規則執行影響他人的操作。上層可設定上限或鎖定層級。未選擇時預設為 forMe。",
      options: { "suggest": "提供建議", "forMe": "為我執行", "forMeAndOthers": "依我的規則為我和他人執行" },
    },
    "copilot.agentProactive": {
      label: "代理程式主動模式",
      description: "除了在 Copilot 回覆，是否允許個人代理程式按排程及事件主動工作。除非上層關閉，否則預設開啟。",
    },
    "copilot.agentMemory": {
      label: "代理程式記憶",
      description: "是否允許個人代理程式記錄使用者的工作與偏好，供本人查看、修正或清除。",
    },
    "copilot.agentReadActions": {
      label: "代理程式讀取權限",
      description: "個人代理程式能否使用唯讀功能？可選擇允許、先詢問或禁止。",
      options: { "forbidden": "禁止", "ask": "先詢問", "allowed": "已允許" },
    },
    "copilot.agentWriteActions": {
      label: "代理程式修改權限",
      description: "個人代理程式能否使用會變更工作區內容的功能？可選擇允許、先詢問或禁止。",
      options: { "forbidden": "禁止", "ask": "先詢問", "allowed": "已允許" },
    },
    "copilot.agentDestructiveActions": {
      label: "代理程式無法復原的操作",
      description: "對於永久刪除等無法復原的操作，個人代理程式預設須先詢問。也可以禁止這類操作。",
      options: { "forbidden": "禁止", "ask": "先詢問", "allowed": "已允許" },
    },
    "copilot.agentOutsideMail": {
      label: "代理程式寄信至組織外",
      description: "個人代理程式能否寄信給組織外的收件者？可選擇允許、先詢問或禁止。",
      options: { "forbidden": "禁止", "ask": "先詢問", "allowed": "已允許" },
    },
    "copilot.agentSpeaksChat": {
      label: "代理程式在即時通訊中代為發言",
      description: "個人代理程式能否在即時通訊中代為發言？可選擇允許、先詢問或禁止。選擇「為我執行」時，影響他人的操作仍只會提出建議。",
      options: { "forbidden": "禁止", "ask": "先詢問", "allowed": "已允許" },
    },
    "copilot.agentSpeaksMail": {
      label: "代理程式代為傳送電子郵件",
      description: "個人代理程式能否代為傳送電子郵件？可選擇允許、先詢問或禁止。選擇「為我執行」時，影響他人的操作仍只會提出建議。",
      options: { "forbidden": "禁止", "ask": "先詢問", "allowed": "已允許" },
    },
    "copilot.agentSpeaksInvitations": {
      label: "代理程式代為傳送邀請",
      description: "個人代理程式能否代為傳送邀請？可選擇允許、先詢問或禁止。選擇「為我執行」時，影響他人的操作仍只會提出建議。",
      options: { "forbidden": "禁止", "ask": "先詢問", "allowed": "已允許" },
    },
    "copilot.agentSpeaksComments": {
      label: "代理程式代為發表留言",
      description: "個人代理程式能否代為發表留言？可選擇允許、先詢問或禁止。選擇「為我執行」時，影響他人的操作仍只會提出建議。",
      options: { "forbidden": "禁止", "ask": "先詢問", "allowed": "已允許" },
    },
    "copilot.agentAppDrive": {
      label: "代理程式使用「雲端硬碟」",
      description: "設定個人代理程式在「雲端硬碟」中的權限，可關閉、設為唯讀或允許修改。權限不得超過使用者本人。",
      options: { "off": "關閉", "read": "唯讀", "change": "可以變更" },
    },
    "copilot.agentAppOffice": {
      label: "代理程式使用「文件、試算表和簡報」",
      description: "設定個人代理程式在「文件、試算表和簡報」中的權限，可關閉、設為唯讀或允許修改。權限不得超過使用者本人。",
      options: { "off": "關閉", "read": "唯讀", "change": "可以變更" },
    },
    "copilot.agentAppChat": {
      label: "代理程式使用「Chat」",
      description: "設定個人代理程式在「Chat」中的權限，可關閉、設為唯讀或允許修改。權限不得超過使用者本人。",
      options: { "off": "關閉", "read": "唯讀", "change": "可以變更" },
    },
    "copilot.agentAppMail": {
      label: "代理程式使用「郵件」",
      description: "設定個人代理程式在「郵件」中的權限，可關閉、設為唯讀或允許修改。權限不得超過使用者本人。",
      options: { "off": "關閉", "read": "唯讀", "change": "可以變更" },
    },
    "copilot.agentAppCalendar": {
      label: "代理程式使用「日曆」",
      description: "設定個人代理程式在「日曆」中的權限，可關閉、設為唯讀或允許修改。權限不得超過使用者本人。",
      options: { "off": "關閉", "read": "唯讀", "change": "可以變更" },
    },
    "copilot.agentAppContacts": {
      label: "代理程式使用「聯絡人」",
      description: "設定個人代理程式在「聯絡人」中的權限，可關閉、設為唯讀或允許修改。權限不得超過使用者本人。",
      options: { "off": "關閉", "read": "唯讀", "change": "可以變更" },
    },
    "copilot.agentAppMeet": {
      label: "代理程式使用「Meet」",
      description: "設定個人代理程式在「Meet」中的權限，可關閉、設為唯讀或允許修改。權限不得超過使用者本人。",
      options: { "off": "關閉", "read": "唯讀", "change": "可以變更" },
    },
    "copilot.agentAppSites": {
      label: "代理程式使用「網站」",
      description: "設定個人代理程式在「網站」中的權限，可關閉、設為唯讀或允許修改。權限不得超過使用者本人。",
      options: { "off": "關閉", "read": "唯讀", "change": "可以變更" },
    },
    "copilot.agentAppAutomation": {
      label: "代理程式使用「工作流程」",
      description: "設定個人代理程式在「工作流程」中的權限，可關閉、設為唯讀或允許修改。權限不得超過使用者本人。",
      options: { "off": "關閉", "read": "唯讀", "change": "可以變更" },
    },
    "copilot.agentAppKnowledge": {
      label: "代理程式使用「知識庫」",
      description: "設定個人代理程式在「知識庫」中的權限，可關閉、設為唯讀或允許修改。權限不得超過使用者本人。",
      options: { "off": "關閉", "read": "唯讀", "change": "可以變更" },
    },
    "copilot.agentAppMedia": {
      label: "代理程式使用「圖片和影片」",
      description: "設定個人代理程式在「圖片和影片」中的權限，可關閉、設為唯讀或允許修改。權限不得超過使用者本人。",
      options: { "off": "關閉", "read": "唯讀", "change": "可以變更" },
    },
    "copilot.agentHosts": {
      label: "代理程式主持會議",
      description: "是否可指派個人代理程式主持自己的會議。除非上層關閉，否則預設開啟。關閉後，指派選項會停用並顯示這項規則。",
    },
    "copilot.agentAttends": {
      label: "代理程式代為出席會議",
      description: "是否允許個人代理程式在使用者缺席時代為出席會議。除非上層關閉，否則預設開啟。",
    },
    "copilot.agentManagesSpaces": {
      label: "代理程式管理聊天室",
      description: "是否可指派個人代理程式管理即時通訊聊天室。除非上層關閉，否則預設開啟。",
    },
    "copilot.agentNames": {
      label: "代理程式候選名稱",
      description: "新代理程式的候選名稱會改用此清單，取代工作區按語言提供的清單。系統不會建議成員姓名。",
    },
    "copilot.agentDailyBudget": {
      label: "代理程式每日預算（模型呼叫次數）",
      description: "依使用者所在時區計算代理程式每日自主呼叫模型的次數。用完後暫停自主工作至次日，仍會在 Copilot 回答。預設為 250 次，對應 Google 的 Gemini API 免費方案中 Gemini 2.5 Flash 的每日要求數。",
    },
    "copilot.prepareMyMeetings": {
      label: "為我的會議做準備",
      description: "在你主辦或參加的會議開始前 30 分鐘，建立註明來源的私人備會文件。",
    },
    "copilot.lightMeetingPreparation": {
      label: "顯示簡短會前預覽",
      description: "會前透過私人即時通訊顯示最多三項附來源的重點。只在你要求時建立可編輯的備會文件。",
    },
    "copilot.allowMeetingPreparation": {
      label: "允許個人準備會議",
      description: "允許員工為自己日曆中的會議開啟私人備會文件功能。",
    },
    "copilot.agentApprovalFlows": {
      label: "由代理程式代我核准的流程",
      description: "輸入流程 ID，讓工作區代理程式代你核准指派給你的步驟，或用 * 表示所有流程。回覆會註明由代理程式核准，組織的代理程式規則仍適用。",
    },
  },
  "zh-HK": {
    "copilot.agentExternalActions": {
      label: "代理程式在工作區外的操作",
      description: "設定代理程式在工作區外的最高權限。可選擇允許、先詢問或禁止。",
      options: { "forbidden": "禁止", "ask": "先詢問", "allowed": "已允許" },
    },
    "copilot.agentSubmitForms": {
      label: "代理程式提交表格",
      description: "個人代理程式代為提交表格回覆時，預設先顯示內容並詢問。亦可選擇允許或禁止。",
      options: { "forbidden": "禁止", "ask": "先詢問", "allowed": "已允許" },
    },
    "copilot.agentHearsMeetings": {
      label: "代理程式收聽會議的規則",
      description: "是否允許已委派的代理程式即時收聽通話。除非上層關閉，否則預設開啟。",
    },
    "copilot.agentHearsWithGuests": {
      label: "代理程式收聽有訪客參與的會議的規則",
      description: "是否允許已委派的代理程式在有訪客時即時收聽通話。關閉後，有訪客便無法開始收聽，訪客加入時亦會立即停止。",
    },
    "copilot.agentHostAdmit": {
      label: "主持代理程式 · 允許等候室的參與者加入",
      description: "設定主持代理程式「允許等候室的參與者加入」的權限上限。可禁止、要求先詢問主持人，或由主持人授權後允許執行。",
      options: { "never": "從不", "ask": "先詢問", "free": "允許（由主持人決定）" },
    },
    "copilot.agentHostAgenda": {
      label: "主持代理程式 · 管理議程及會議記錄",
      description: "設定主持代理程式「推進議程、擱置議題、記錄決策及待解決的問題」的權限上限。可禁止、要求先詢問主持人，或由主持人授權後允許執行。",
      options: { "never": "從不", "ask": "先詢問", "free": "允許（由主持人決定）" },
    },
    "copilot.agentHostEndCall": {
      label: "主持代理程式 · 結束所有人的通話",
      description: "設定主持代理程式「結束所有人的通話」的權限上限。可禁止、要求先詢問主持人，或由主持人授權後允許執行。",
      options: { "never": "從不", "ask": "先詢問", "free": "允許（由主持人決定）" },
    },
    "copilot.agentHostLock": {
      label: "主持代理程式 · 鎖定會議或更改發言權限",
      description: "設定主持代理程式「鎖定會議或更改發言權限」的權限上限。可禁止、要求先詢問主持人，或由主持人授權後允許執行。",
      options: { "never": "從不", "ask": "先詢問", "free": "允許（由主持人決定）" },
    },
    "copilot.agentHostMessage": {
      label: "主持代理程式 · 語音發言及在通話聊天室發送訊息",
      description: "設定主持代理程式「語音發言及在通話聊天室發送訊息」的權限上限。可禁止、要求先詢問主持人，或由主持人授權後允許執行。",
      options: { "never": "從不", "ask": "先詢問", "free": "允許（由主持人決定）" },
    },
    "copilot.agentHostMute": {
      label: "主持代理程式 · 將參與者靜音及放下舉手",
      description: "設定主持代理程式「將參與者靜音及放下舉手」的權限上限。可禁止、要求先詢問主持人，或由主持人授權後允許執行。",
      options: { "never": "從不", "ask": "先詢問", "free": "允許（由主持人決定）" },
    },
    "copilot.agentHostRecord": {
      label: "主持代理程式 · 開始或停止錄製會議",
      description: "設定主持代理程式「開始或停止錄製會議」的權限上限。可禁止、要求先詢問主持人，或由主持人授權後允許執行。",
      options: { "never": "從不", "ask": "先詢問", "free": "允許（由主持人決定）" },
    },
    "copilot.agentHostRemoveParticipant": {
      label: "主持代理程式 · 從通話中移除參與者",
      description: "設定主持代理程式「從通話中移除參與者」的權限上限。可禁止、要求先詢問主持人，或由主持人授權後允許執行。",
      options: { "never": "從不", "ask": "先詢問", "free": "允許（由主持人決定）" },
    },
    "copilot.agentOrganizationAgentSpaces": {
      label: "在聊天室委派機構代理程式",
      description: "是否允許聊天室管理員委派已分配給該聊天室的機構代理程式。關閉後，只可委派個人代理程式。",
    },
    "copilot.agentSpaceAdmit": {
      label: "聊天室代理程式 · 批准加入申請及建議新增成員",
      description: "設定聊天室代理程式「按聊天室准入規則批准加入申請或建議新增成員」的權限上限。可禁止、要求先詢問管理員，或由管理員授權後允許執行。",
      options: { "never": "從不", "ask": "先詢問", "free": "允許（由管理員決定）" },
    },
    "copilot.agentSpaceAnswer": {
      label: "聊天室代理程式 · 回答問題及歡迎新成員",
      description: "設定聊天室代理程式「回答問題及歡迎新成員」的權限上限。可禁止、要求先詢問管理員，或由管理員授權後允許執行。",
      options: { "never": "從不", "ask": "先詢問", "free": "允許（由管理員決定）" },
    },
    "copilot.agentSpaceDecisionLog": {
      label: "聊天室代理程式 · 將決策寫入聊天室決策記錄",
      description: "設定聊天室代理程式「將決策寫入聊天室決策記錄」的權限上限。可禁止、要求先詢問管理員，或由管理員授權後允許執行。",
      options: { "never": "從不", "ask": "先詢問", "free": "允許（由管理員決定）" },
    },
    "copilot.agentSpaceManagedMode": {
      label: "聊天室代理程式的託管模式",
      description: "是否允許聊天室管理員開啟託管模式，讓代理程式即使未被提及也可主動工作。關閉後，只會在被提及時回應。",
    },
    "copilot.agentSpacePin": {
      label: "聊天室代理程式 · 置頂及取消置頂訊息",
      description: "設定聊天室代理程式「置頂及取消置頂訊息」的權限上限。可禁止、要求先詢問管理員，或由管理員授權後允許執行。",
      options: { "never": "從不", "ask": "先詢問", "free": "允許（由管理員決定）" },
    },
    "copilot.agentSpaceSummaries": {
      label: "聊天室代理程式 · 發佈聊天室摘要及討論串結論",
      description: "設定聊天室代理程式「發佈聊天室摘要及討論串結論」的權限上限。可禁止、要求先詢問管理員，或由管理員授權後允許執行。",
      options: { "never": "從不", "ask": "先詢問", "free": "允許（由管理員決定）" },
    },
    "copilot.agentSpaceTodos": {
      label: "聊天室代理程式 · 建議個人待辦事項及發送提醒",
      description: "設定聊天室代理程式「建議個人待辦事項及發送提醒」的權限上限。可禁止、要求先詢問管理員，或由管理員授權後允許執行。",
      options: { "never": "從不", "ask": "先詢問", "free": "允許（由管理員決定）" },
    },
    "copilot.agentWakeConcurrency": {
      label: "每個機構可同時主動喚醒的數量",
      description: "機構在 copilot.agents 佇列中可同時執行的主動喚醒工作數（預設 4，最多 64）。團隊每 1 分鐘喚醒一次時可調高。",
    },
    "copilot.agentWakeMinMinutes": {
      label: "允許的最短喚醒間隔（分鐘）",
      description: "下層可選的最短主動檢查間隔（1 至 1440 分鐘，預設 10）。下層只可提高下限。在機構層級調低下限（例如 1），即可讓部門、群組或個人縮短間隔至此下限。",
    },
    "copilot.agentWakeMinutes": {
      label: "代理程式檢查間隔（分鐘）",
      description: "個人代理程式在工作時段內每隔幾分鐘檢查一次（1 至 1440，預設 10）。除非上層允許，否則下層只可降低頻率。",
    },
    "copilot.agentWakeSchedule": {
      label: "代理程式定期檢查",
      description: "個人代理程式在每位員工的工作時段內檢查待辦工作的頻率。相關的工作區事件亦可喚醒代理程式。",
    },
    "copilot.callBargeInMs": {
      label: "打斷代理程式所需的說話時間（毫秒）",
      description: "參與者持續說話多久才會打斷主持代理程式的發言，以免短暫雜音造成干擾。",
    },
    "copilot.callSpeakingShare": {
      label: "代理程式發言時間上限（%）",
      description: "不計簡報時段，主持代理程式可佔發言總時間的最高百分比。",
    },
    "copilot.callTurnPauseMs": {
      label: "通話中發言前的停頓（毫秒）",
      description: "參與者停止說話後，主持代理程式開始發言前等待的毫秒數。",
    },
    "copilot.callUnpromptedCooldownSeconds": {
      label: "主持代理程式主動發言間隔（秒）",
      description: "通話中主持代理程式兩次主動發言之間最少須相隔的秒數（AGH-032）。",
    },
    "copilot.callUnpromptedPerHour": {
      label: "主持代理程式每小時主動發言次數",
      description: "主持代理程式在同一次通話中每小時主動發言的次數上限（AGH-032）。直接向代理程式提問仍會得到回答。",
    },
    "copilot.maxTurns": {
      label: "每次回答的模型調用次數",
      description: "Copilot 回答一則提示時調用模型的次數上限，每次之後都會執行模型要求的工具。預設為 10，與 OpenAI Agents SDK 的 max_turns 相同。機構可調低上限。",
    },
    "copilot.meetingRecaps": {
      label: "缺席會議摘要",
      description: "如你獲邀但未出席會議，且有權閱讀會議記錄，記錄完成後，工作區代理程式會私下向你發送摘要。",
    },
    "copilot.policy": {
      label: "機構的助理政策",
      description: "機構的所有助理都優先遵守的指示，例如哪些資料須保密、如何處理客戶資料。個人的 agent.md 無法更改這些指示，指示亦不會授予存取權。",
    },
    "copilot.profile": {
      label: "指示",
      description: "以 Markdown 撰寫的助理指示，即 agent.md 的內文，說明服務對象、運作方式及偏好。這些指示不會授予存取權或啟用工具。",
    },
    "copilot.profile.language": {
      label: "回覆語言",
      description: "助理回覆所用的語言標籤，例如 en-US 或 zh-CN。留空時以提問的語言回覆。",
    },
    "copilot.profile.name": {
      label: "助理名稱",
      description: "助理自稱的名稱。預設使用機構設定，除非機構已鎖定，否則每個人都可自訂。",
    },
    "copilot.profile.style": {
      label: "風格",
      description: "助理的寫作風格，可選均衡、簡潔、詳細、友善或正式。",
      options: { "balanced": "平衡", "concise": "簡潔", "detailed": "詳細", "friendly": "友善", "formal": "正式" },
    },
    "copilot.readAloud": {
      label: "朗讀 Copilot 的回答",
      description: "收到 Copilot 的新回答時，使用機構的語音模型朗讀。如允許使用裝置端引擎，亦可使用裝置語音。預設關閉，由本人開啟。隨時可按回答下方的按鈕朗讀該回答。",
    },
    "copilot.retentionDays": {
      label: "對話保留日數",
      description: "與 Copilot 的對話在最後一次互動後保留多久。預設為 548 日，相當於 Google 預設保留 Gemini 應用程式活動的 18 個月，用戶另有選擇時除外。",
    },
    "copilot.pendingChanges.ownRequests": {
      label: "直接交予個人秘書的文件修改",
      description: "在對話中直接要求個人秘書修改文件時，可直接寫入並一步復原（direct），或寫入工作樹等待確認（pending）。下層只可收緊限制。",
      options: { "pending": "待確認的更改（工作樹）", "direct": "直接修改，可一步復原" },
    },
    "copilot.pendingChanges.autonomous": {
      label: "代理程式自主修改文件",
      description: "個人秘書或個人流程自主修改私人文件時，預設寫入工作樹等待確認（pending），亦可在規則允許時直接寫入（direct）。外部 MCP、OAuth、瀏覽器代理程式及共用雲端硬碟的修改一律須確認。機構下層只可收緊限制。",
      options: { "pending": "待確認的更改（工作樹）", "direct": "規則允許時直接修改" },
    },
    "copilot.pendingChanges.detailDeleteCells": {
      label: "須查看詳情的儲存格刪除門檻",
      description: "待確認的更改刪除的試算表儲存格數超過此值（預設 50）時，必須先開啟詳情才可確認。下層只可調低此門檻。",
    },
    "copilot.pendingChanges.detailDeleteParagraphs": {
      label: "須查看詳情的段落刪除門檻",
      description: "待確認的更改刪除的文件段落數超過此值（預設 10）時，必須先開啟詳情才可確認。下層只可調低此門檻。",
    },
    "copilot.personalSkills": {
      label: "成員自訂技能",
      description: "允許成員在 Copilot 及流程的「提問」步驟使用為工作區代理程式編寫的技能。關閉後，個人技能仍保留在雲端硬碟，但不會被使用。機構發佈的技能不受影響。",
    },
    "copilot.agentAutonomy": {
      label: "代理程式自主程度",
      description: "設定代理程式可自行執行的範圍（WSA-011）。suggest 只提供建議，forMe 只執行影響本人的操作，其餘先作建議，forMeAndOthers 亦可按個人規則執行影響他人的操作。上層可設定上限或鎖定層級。未選擇時預設為 forMe。",
      options: { "suggest": "提供建議", "forMe": "為我執行", "forMeAndOthers": "按我的規則為我和其他人執行" },
    },
    "copilot.agentProactive": {
      label: "代理程式主動模式",
      description: "除了在 Copilot 回覆，是否允許個人代理程式按排程及事件主動工作。除非上層關閉，否則預設開啟。",
    },
    "copilot.agentMemory": {
      label: "代理程式記憶",
      description: "是否允許個人代理程式記錄用戶的工作及偏好，供本人查看、修正或清除。",
    },
    "copilot.agentReadActions": {
      label: "代理程式讀取權限",
      description: "個人代理程式可否使用唯讀功能？可選擇允許、先詢問或禁止。",
      options: { "forbidden": "禁止", "ask": "先詢問", "allowed": "已允許" },
    },
    "copilot.agentWriteActions": {
      label: "代理程式修改權限",
      description: "個人代理程式可否使用會更改工作區內容的功能？可選擇允許、先詢問或禁止。",
      options: { "forbidden": "禁止", "ask": "先詢問", "allowed": "已允許" },
    },
    "copilot.agentDestructiveActions": {
      label: "代理程式無法復原的操作",
      description: "對於永久刪除等無法復原的操作，個人代理程式預設須先詢問。亦可禁止這類操作。",
      options: { "forbidden": "禁止", "ask": "先詢問", "allowed": "已允許" },
    },
    "copilot.agentOutsideMail": {
      label: "代理程式向機構外發送電郵",
      description: "個人代理程式可否發送電郵給機構外的收件人？可選擇允許、先詢問或禁止。",
      options: { "forbidden": "禁止", "ask": "先詢問", "allowed": "已允許" },
    },
    "copilot.agentSpeaksChat": {
      label: "代理程式在即時通訊中代為發言",
      description: "個人代理程式可否在即時通訊中代為發言？可選擇允許、先詢問或禁止。選擇「為我執行」時，影響他人的操作仍只會提供建議。",
      options: { "forbidden": "禁止", "ask": "先詢問", "allowed": "已允許" },
    },
    "copilot.agentSpeaksMail": {
      label: "代理程式代為發送電郵",
      description: "個人代理程式可否代為發送電郵？可選擇允許、先詢問或禁止。選擇「為我執行」時，影響他人的操作仍只會提供建議。",
      options: { "forbidden": "禁止", "ask": "先詢問", "allowed": "已允許" },
    },
    "copilot.agentSpeaksInvitations": {
      label: "代理程式代為發送邀請",
      description: "個人代理程式可否代為發送邀請？可選擇允許、先詢問或禁止。選擇「為我執行」時，影響他人的操作仍只會提供建議。",
      options: { "forbidden": "禁止", "ask": "先詢問", "allowed": "已允許" },
    },
    "copilot.agentSpeaksComments": {
      label: "代理程式代為發表評論",
      description: "個人代理程式可否代為發表評論？可選擇允許、先詢問或禁止。選擇「為我執行」時，影響他人的操作仍只會提供建議。",
      options: { "forbidden": "禁止", "ask": "先詢問", "allowed": "已允許" },
    },
    "copilot.agentAppDrive": {
      label: "代理程式使用「雲端硬碟」",
      description: "設定個人代理程式在「雲端硬碟」的權限，可關閉、設為唯讀或允許修改。權限不得超過用戶本人。",
      options: { "off": "關閉", "read": "唯讀", "change": "可以更改" },
    },
    "copilot.agentAppOffice": {
      label: "代理程式使用「文件、試算表及簡報」",
      description: "設定個人代理程式在「文件、試算表及簡報」的權限，可關閉、設為唯讀或允許修改。權限不得超過用戶本人。",
      options: { "off": "關閉", "read": "唯讀", "change": "可以更改" },
    },
    "copilot.agentAppChat": {
      label: "代理程式使用「Chat」",
      description: "設定個人代理程式在「Chat」的權限，可關閉、設為唯讀或允許修改。權限不得超過用戶本人。",
      options: { "off": "關閉", "read": "唯讀", "change": "可以更改" },
    },
    "copilot.agentAppMail": {
      label: "代理程式使用「郵件」",
      description: "設定個人代理程式在「郵件」的權限，可關閉、設為唯讀或允許修改。權限不得超過用戶本人。",
      options: { "off": "關閉", "read": "唯讀", "change": "可以更改" },
    },
    "copilot.agentAppCalendar": {
      label: "代理程式使用「日曆」",
      description: "設定個人代理程式在「日曆」的權限，可關閉、設為唯讀或允許修改。權限不得超過用戶本人。",
      options: { "off": "關閉", "read": "唯讀", "change": "可以更改" },
    },
    "copilot.agentAppContacts": {
      label: "代理程式使用「聯絡人」",
      description: "設定個人代理程式在「聯絡人」的權限，可關閉、設為唯讀或允許修改。權限不得超過用戶本人。",
      options: { "off": "關閉", "read": "唯讀", "change": "可以更改" },
    },
    "copilot.agentAppMeet": {
      label: "代理程式使用「Meet」",
      description: "設定個人代理程式在「Meet」的權限，可關閉、設為唯讀或允許修改。權限不得超過用戶本人。",
      options: { "off": "關閉", "read": "唯讀", "change": "可以更改" },
    },
    "copilot.agentAppSites": {
      label: "代理程式使用「網站」",
      description: "設定個人代理程式在「網站」的權限，可關閉、設為唯讀或允許修改。權限不得超過用戶本人。",
      options: { "off": "關閉", "read": "唯讀", "change": "可以更改" },
    },
    "copilot.agentAppAutomation": {
      label: "代理程式使用「工作流程」",
      description: "設定個人代理程式在「工作流程」的權限，可關閉、設為唯讀或允許修改。權限不得超過用戶本人。",
      options: { "off": "關閉", "read": "唯讀", "change": "可以更改" },
    },
    "copilot.agentAppKnowledge": {
      label: "代理程式使用「知識庫」",
      description: "設定個人代理程式在「知識庫」的權限，可關閉、設為唯讀或允許修改。權限不得超過用戶本人。",
      options: { "off": "關閉", "read": "唯讀", "change": "可以更改" },
    },
    "copilot.agentAppMedia": {
      label: "代理程式使用「圖片及影片」",
      description: "設定個人代理程式在「圖片及影片」的權限，可關閉、設為唯讀或允許修改。權限不得超過用戶本人。",
      options: { "off": "關閉", "read": "唯讀", "change": "可以更改" },
    },
    "copilot.agentHosts": {
      label: "代理程式主持會議",
      description: "是否可委派個人代理程式主持自己的會議。除非上層關閉，否則預設開啟。關閉後，委派選項會停用並顯示這項規則。",
    },
    "copilot.agentAttends": {
      label: "代理程式代為出席會議",
      description: "是否允許個人代理程式在用戶缺席時代為出席會議。除非上層關閉，否則預設開啟。",
    },
    "copilot.agentManagesSpaces": {
      label: "代理程式管理聊天室",
      description: "是否可委派個人代理程式管理即時通訊聊天室。除非上層關閉，否則預設開啟。",
    },
    "copilot.agentNames": {
      label: "代理程式候選名稱",
      description: "新代理程式的候選名稱會改用此清單，取代工作區按語言提供的清單。系統不會建議成員姓名。",
    },
    "copilot.agentDailyBudget": {
      label: "代理程式每日預算（模型調用次數）",
      description: "按用戶所在時區計算代理程式每日自主調用模型的次數。用完後暫停自主工作至翌日，仍會在 Copilot 回答。預設為 250 次，對應 Google 的 Gemini API 免費計劃中 Gemini 2.5 Flash 的每日要求數。",
    },
    "copilot.prepareMyMeetings": {
      label: "為我的會議作準備",
      description: "在你主辦或出席的會議開始前 30 分鐘，建立註明來源的私人會前文件。",
    },
    "copilot.lightMeetingPreparation": {
      label: "顯示簡短會前預覽",
      description: "會前在私人即時通訊中顯示最多三點附來源的重點。只在你要求時建立可編輯的會前文件。",
    },
    "copilot.allowMeetingPreparation": {
      label: "允許個人準備會議",
      description: "允許員工為自己日曆中的會議開啟私人會前文件功能。",
    },
    "copilot.agentApprovalFlows": {
      label: "由代理程式代我審批的流程",
      description: "輸入流程 ID，讓工作區代理程式代你審批指派給你的步驟，或用 * 表示所有流程。回覆會註明由代理程式審批，機構的代理程式規則仍適用。",
    },
  },
  "ja-JP": {
    "copilot.agentExternalActions": {
      label: "ワークスペース外でのエージェントの操作",
      description: "ワークスペース外でのエージェントの権限の上限です。許可、事前確認、禁止から選択します。",
      options: { "forbidden": "禁止", "ask": "先に確認する", "allowed": "許可" },
    },
    "copilot.agentSubmitForms": {
      label: "エージェントによるフォーム送信",
      description: "個人のエージェントが本人に代わってフォームの回答を送信する前に、既定で内容を表示し確認します。許可または禁止も選べます。",
      options: { "forbidden": "禁止", "ask": "先に確認する", "allowed": "許可" },
    },
    "copilot.agentHearsMeetings": {
      label: "会議の音声を聞く権限のルール",
      description: "任命されたエージェントが通話をリアルタイムで聞けるかどうかを設定します。上位層で無効にしない限り有効です。",
    },
    "copilot.agentHearsWithGuests": {
      label: "ゲストがいる会議の音声を聞く権限のルール",
      description: "ゲストがいる通話を任命されたエージェントがリアルタイムで聞けるかを設定します。オフの場合、ゲストがいると開始できず、途中で参加すると停止します。",
    },
    "copilot.agentHostAdmit": {
      label: "主催エージェント · 待機室からの入室を許可",
      description: "主催エージェントの権限の上限（待機室からの入室を許可）を設定します。禁止、主催者への事前確認、主催者の承認のもとで許可から選択します。",
      options: { "never": "しない", "ask": "先に確認する", "free": "許可（主催者が決定）" },
    },
    "copilot.agentHostAgenda": {
      label: "主催エージェント · 議題とメモの管理",
      description: "主催エージェントの権限の上限（議題の進行、話題の保留、決定事項と未解決の質問の記録）を設定します。禁止、主催者への事前確認、主催者の承認のもとで許可から選択します。",
      options: { "never": "しない", "ask": "先に確認する", "free": "許可（主催者が決定）" },
    },
    "copilot.agentHostEndCall": {
      label: "主催エージェント · 全員の通話を終了",
      description: "主催エージェントの権限の上限（全員の通話を終了）を設定します。禁止、主催者への事前確認、主催者の承認のもとで許可から選択します。",
      options: { "never": "しない", "ask": "先に確認する", "free": "許可（主催者が決定）" },
    },
    "copilot.agentHostLock": {
      label: "主催エージェント · 会議のロックまたは配信権限の変更",
      description: "主催エージェントの権限の上限（会議のロックまたは配信権限の変更）を設定します。禁止、主催者への事前確認、主催者の承認のもとで許可から選択します。",
      options: { "never": "しない", "ask": "先に確認する", "free": "許可（主催者が決定）" },
    },
    "copilot.agentHostMessage": {
      label: "主催エージェント · 音声での発言と通話チャットへの投稿",
      description: "主催エージェントの権限の上限（音声での発言と通話チャットへの投稿）を設定します。禁止、主催者への事前確認、主催者の承認のもとで許可から選択します。",
      options: { "never": "しない", "ask": "先に確認する", "free": "許可（主催者が決定）" },
    },
    "copilot.agentHostMute": {
      label: "主催エージェント · 参加者のミュートと挙手の解除",
      description: "主催エージェントの権限の上限（参加者のミュートと挙手の解除）を設定します。禁止、主催者への事前確認、主催者の承認のもとで許可から選択します。",
      options: { "never": "しない", "ask": "先に確認する", "free": "許可（主催者が決定）" },
    },
    "copilot.agentHostRecord": {
      label: "主催エージェント · 会議の録画を開始または停止",
      description: "主催エージェントの権限の上限（会議の録画を開始または停止）を設定します。禁止、主催者への事前確認、主催者の承認のもとで許可から選択します。",
      options: { "never": "しない", "ask": "先に確認する", "free": "許可（主催者が決定）" },
    },
    "copilot.agentHostRemoveParticipant": {
      label: "主催エージェント · 通話から参加者を削除",
      description: "主催エージェントの権限の上限（通話から参加者を削除）を設定します。禁止、主催者への事前確認、主催者の承認のもとで許可から選択します。",
      options: { "never": "しない", "ask": "先に確認する", "free": "許可（主催者が決定）" },
    },
    "copilot.agentOrganizationAgentSpaces": {
      label: "スペースへの組織エージェントの任命",
      description: "管理者がそのスペースに割り当て済みの組織エージェントを任命できるかを設定します。オフの場合、個人のエージェントのみ任命できます。",
    },
    "copilot.agentSpaceAdmit": {
      label: "スペースのエージェント · 参加申請の承認とメンバーの提案",
      description: "スペースのエージェントの権限の上限（スペースの参加ルールに従った参加申請の承認またはメンバーの提案）を設定します。禁止、管理者への事前確認、管理者の承認のもとで許可から選択します。",
      options: { "never": "しない", "ask": "先に確認する", "free": "許可（管理者が決定）" },
    },
    "copilot.agentSpaceAnswer": {
      label: "スペースのエージェント · 質問への回答と新メンバーの歓迎",
      description: "スペースのエージェントの権限の上限（質問への回答と新メンバーの歓迎）を設定します。禁止、管理者への事前確認、管理者の承認のもとで許可から選択します。",
      options: { "never": "しない", "ask": "先に確認する", "free": "許可（管理者が決定）" },
    },
    "copilot.agentSpaceDecisionLog": {
      label: "スペースのエージェント · スペースの決定ログへの記録",
      description: "スペースのエージェントの権限の上限（スペースの決定ログへの記録）を設定します。禁止、管理者への事前確認、管理者の承認のもとで許可から選択します。",
      options: { "never": "しない", "ask": "先に確認する", "free": "許可（管理者が決定）" },
    },
    "copilot.agentSpaceManagedMode": {
      label: "スペースのエージェントの管理モード",
      description: "スペースの管理者が管理モードをオンにすると、エージェントはメンションがなくても作業できます。この設定がオフの場合、メンションされたときのみ応答します。",
    },
    "copilot.agentSpacePin": {
      label: "スペースのエージェント · メッセージの固定と固定解除",
      description: "スペースのエージェントの権限の上限（メッセージの固定と固定解除）を設定します。禁止、管理者への事前確認、管理者の承認のもとで許可から選択します。",
      options: { "never": "しない", "ask": "先に確認する", "free": "許可（管理者が決定）" },
    },
    "copilot.agentSpaceSummaries": {
      label: "スペースのエージェント · スペースの要約とスレッドの結論の投稿",
      description: "スペースのエージェントの権限の上限（スペースの要約とスレッドの結論の投稿）を設定します。禁止、管理者への事前確認、管理者の承認のもとで許可から選択します。",
      options: { "never": "しない", "ask": "先に確認する", "free": "許可（管理者が決定）" },
    },
    "copilot.agentSpaceTodos": {
      label: "スペースのエージェント · 個人のタスクの提案とリマインダーの投稿",
      description: "スペースのエージェントの権限の上限（個人のタスクの提案とリマインダーの投稿）を設定します。禁止、管理者への事前確認、管理者の承認のもとで許可から選択します。",
      options: { "never": "しない", "ask": "先に確認する", "free": "許可（管理者が決定）" },
    },
    "copilot.agentWakeConcurrency": {
      label: "組織ごとの同時自発起動数",
      description: "組織が copilot.agents キューで同時に実行できる自発起動タスク数です（既定 4、最大 64）。チームが 1 分間隔を使う場合は増やせます。",
    },
    "copilot.agentWakeMinMinutes": {
      label: "許可する最短起動間隔（分）",
      description: "下位層で選べる自発チェックの最短間隔です（1～1440 分、既定は 10 分）。下位層では最小値を増やすことのみ可能です。組織で 1 分などに設定すると、部門、グループ、個人でその値まで短縮できます。",
    },
    "copilot.agentWakeMinutes": {
      label: "エージェントのチェック間隔（分）",
      description: "勤務時間内に個人のエージェントが確認する間隔です（1～1440 分、既定は 10 分）。上位層の許可がない限り、下位層では頻度を下げることしかできません。",
    },
    "copilot.agentWakeSchedule": {
      label: "エージェントの定期チェック",
      description: "各従業員の勤務時間中に個人のエージェントが作業の有無を確認する頻度です。関連するワークスペースのイベントでも起動します。",
    },
    "copilot.callBargeInMs": {
      label: "エージェントを遮るための発話時間（ミリ秒）",
      description: "短い雑音で中断しないよう、人の声がどれだけ続いたら主催エージェントの発言を止めるかを指定します。",
    },
    "copilot.callSpeakingShare": {
      label: "エージェントの最大発言時間割合（%）",
      description: "プレゼン中を除き、主催エージェントの発言が全発言時間に占められる上限をパーセントで指定します。",
    },
    "copilot.callTurnPauseMs": {
      label: "通話で発言する前の待ち時間（ミリ秒）",
      description: "人が話し終えてから主催エージェントが発言するまでの待ち時間（ミリ秒）です。",
    },
    "copilot.callUnpromptedCooldownSeconds": {
      label: "主催エージェントの自発発言の間隔（秒）",
      description: "通話で主催エージェントが自発的に発言してから次の自発発言までの最短秒数です（AGH-032）。",
    },
    "copilot.callUnpromptedPerHour": {
      label: "主催エージェントの 1 時間あたりの自発発言数",
      description: "1 回の通話で主催エージェントが自発的に発言できる 1 時間あたりの上限です（AGH-032）。直接尋ねられた質問には引き続き回答します。",
    },
    "copilot.maxTurns": {
      label: "回答ごとのモデル呼び出し回数",
      description: "Copilot が 1 件のプロンプトに回答する際にモデルを呼び出す上限です。毎回その後に要求されたツールを実行します。既定値は OpenAI Agents SDK の max_turns と同じ 10 です。組織で引き下げられます。",
    },
    "copilot.meetingRecaps": {
      label: "欠席した会議の要約",
      description: "招待された会議を欠席し、議事録の閲覧権限がある場合、議事録ができるとワークスペースのエージェントが非公開で要約を送ります。",
    },
    "copilot.policy": {
      label: "組織のアシスタント ポリシー",
      description: "機密にする情報や顧客データの扱いなど、組織の全アシスタントが個人の指示より優先する指示です。個人の agent.md では変更できず、アクセス権も付与しません。",
    },
    "copilot.profile": {
      label: "指示",
      description: "agent.md の本文にあたる Markdown 形式の指示です。アシスタントの対象者、動作、好みを記述します。権限の付与やツールの有効化はできません。",
    },
    "copilot.profile.language": {
      label: "回答の言語",
      description: "回答に使う言語を en-US や zh-CN などの言語タグで指定します。空欄なら質問と同じ言語で回答します。",
    },
    "copilot.profile.name": {
      label: "アシスタント名",
      description: "アシスタントが名乗る名前です。組織の設定が既定で、ロックされていなければ各自で変更できます。",
    },
    "copilot.profile.style": {
      label: "スタイル",
      description: "アシスタントの文体をバランス重視、簡潔、詳細、親しみやすい、フォーマルから選びます。",
      options: { "balanced": "バランス重視", "concise": "簡潔", "detailed": "詳細", "friendly": "親しみやすい", "formal": "フォーマル" },
    },
    "copilot.readAloud": {
      label: "Copilot の回答を読み上げる",
      description: "Copilot の新しい回答を受信時に組織の音声モデルで読み上げます。端末の音声エンジンが許可されている場合は端末の音声も使えます。本人が有効にするまでオフです。回答下のボタンでは設定にかかわらずその回答を読み上げられます。",
    },
    "copilot.retentionDays": {
      label: "会話の保持期間（日）",
      description: "Copilot との最後のやり取りから会話を保持する期間です。既定は 548 日で、本人が変更しない場合に Google が Gemini アプリのアクティビティを保持する 18 か月に相当します。",
    },
    "copilot.pendingChanges.ownRequests": {
      label: "自分の秘書に直接依頼した文書編集",
      description: "自分の秘書に会話で直接依頼した文書編集を、1 回で元に戻せる形で直接保存するか（direct）、確認用のワークツリーに送るか（pending）を選びます。下位層では制限を強めることのみ可能です。",
      options: { "pending": "確認待ちの変更（ワークツリー）", "direct": "直接変更して 1 回で元に戻す" },
    },
    "copilot.pendingChanges.autonomous": {
      label: "エージェントによる自律的な文書編集",
      description: "個人の秘書やフローが自律的に個人文書を編集すると、既定で確認用のワークツリーに入ります（pending）。ルールが許せば直接保存も可能です（direct）。外部の MCP、OAuth、ブラウザのエージェントや共有ドライブの編集は常に確認が必要です。組織より下の層は制限の強化のみ可能です。",
      options: { "pending": "確認待ちの変更（ワークツリー）", "direct": "ルールで許可された場合に直接変更" },
    },
    "copilot.pendingChanges.detailDeleteCells": {
      label: "詳細確認が必要なセル削除数のしきい値",
      description: "保留中の変更で削除するシートのセル数がこの値（既定 50）を超えると、確定前に詳細を開く必要があります。下位層ではしきい値を下げることのみ可能です。",
    },
    "copilot.pendingChanges.detailDeleteParagraphs": {
      label: "詳細確認が必要な段落削除数のしきい値",
      description: "保留中の変更で削除する文書の段落数がこの値（既定 10）を超えると、確定前に詳細を開く必要があります。下位層ではしきい値を下げることのみ可能です。",
    },
    "copilot.personalSkills": {
      label: "個人が作成したスキル",
      description: "ワークスペースのエージェント用に自作したスキルを Copilot とフローの「質問する」ステップで使用できます。オフにするとドライブに残りますが使用されません。組織が公開したスキルには影響しません。",
    },
    "copilot.agentAutonomy": {
      label: "エージェントの自律性",
      description: "エージェントが確認なしで行える範囲です（WSA-011）。suggest はすべて提案のみ、forMe は本人だけに影響する操作を実行し、他は提案します。forMeAndOthers は本人のルールで許可された他者に関わる操作も実行します。上位層で上限を設定するか、値を固定できます。未選択時は forMe です。",
      options: { "suggest": "提案する", "forMe": "自分のために実行", "forMeAndOthers": "自分のルールで自分と他の人のために実行" },
    },
    "copilot.agentProactive": {
      label: "エージェントの自発動作モード",
      description: "Copilot での回答に加えて、個人のエージェントが予定やイベントに応じて自発的に作業できるかを設定します。上位層で無効にしない限り有効です。",
    },
    "copilot.agentMemory": {
      label: "エージェントのメモリ",
      description: "個人のエージェントが仕事や好みを記録できるかどうかを設定します。本人が記録を確認、修正、消去できます。",
    },
    "copilot.agentReadActions": {
      label: "エージェントの読み取り",
      description: "個人のエージェントによる読み取り専用機能の利用を制御します。許可、事前確認、禁止から選択します。",
      options: { "forbidden": "禁止", "ask": "先に確認する", "allowed": "許可" },
    },
    "copilot.agentWriteActions": {
      label: "エージェントによる変更",
      description: "個人のエージェントによるワークスペースを変更する機能の利用を制御します。許可、事前確認、禁止から選択します。",
      options: { "forbidden": "禁止", "ask": "先に確認する", "allowed": "許可" },
    },
    "copilot.agentDestructiveActions": {
      label: "エージェントの取り消せない操作",
      description: "完全削除など取り消せない操作は、既定で個人のエージェントが事前に確認します。禁止することもできます。",
      options: { "forbidden": "禁止", "ask": "先に確認する", "allowed": "許可" },
    },
    "copilot.agentOutsideMail": {
      label: "エージェントによる組織外へのメール送信",
      description: "個人のエージェントによる組織外へのメール送信を制御します。許可、事前確認、禁止から選択します。",
      options: { "forbidden": "禁止", "ask": "先に確認する", "allowed": "許可" },
    },
    "copilot.agentSpeaksChat": {
      label: "エージェントによるチャットでの代理発言",
      description: "個人のエージェントによるチャットでの代理発言を制御します。許可、事前確認、禁止から選択します。「自分のために実行」では他の人に影響する操作は提案にとどまります。",
      options: { "forbidden": "禁止", "ask": "先に確認する", "allowed": "許可" },
    },
    "copilot.agentSpeaksMail": {
      label: "エージェントによるメールでの代理連絡",
      description: "個人のエージェントによるメールでの代理連絡を制御します。許可、事前確認、禁止から選択します。「自分のために実行」では他の人に影響する操作は提案にとどまります。",
      options: { "forbidden": "禁止", "ask": "先に確認する", "allowed": "許可" },
    },
    "copilot.agentSpeaksInvitations": {
      label: "エージェントによる招待の代理送信",
      description: "個人のエージェントによる招待の代理送信を制御します。許可、事前確認、禁止から選択します。「自分のために実行」では他の人に影響する操作は提案にとどまります。",
      options: { "forbidden": "禁止", "ask": "先に確認する", "allowed": "許可" },
    },
    "copilot.agentSpeaksComments": {
      label: "エージェントによるコメントの代理投稿",
      description: "個人のエージェントによるコメントの代理投稿を制御します。許可、事前確認、禁止から選択します。「自分のために実行」では他の人に影響する操作は提案にとどまります。",
      options: { "forbidden": "禁止", "ask": "先に確認する", "allowed": "許可" },
    },
    "copilot.agentAppDrive": {
      label: "エージェントによる「ドライブ」の利用",
      description: "個人のエージェントによる「ドライブ」の利用をオフ、読み取り専用、変更可から選択します。本人の権限を超えることはありません。",
      options: { "off": "オフ", "read": "読み取り専用", "change": "変更可能" },
    },
    "copilot.agentAppOffice": {
      label: "エージェントによる「ドキュメント、スプレッドシート、スライド」の利用",
      description: "個人のエージェントによる「ドキュメント、スプレッドシート、スライド」の利用をオフ、読み取り専用、変更可から選択します。本人の権限を超えることはありません。",
      options: { "off": "オフ", "read": "読み取り専用", "change": "変更可能" },
    },
    "copilot.agentAppChat": {
      label: "エージェントによる「Chat」の利用",
      description: "個人のエージェントによる「Chat」の利用をオフ、読み取り専用、変更可から選択します。本人の権限を超えることはありません。",
      options: { "off": "オフ", "read": "読み取り専用", "change": "変更可能" },
    },
    "copilot.agentAppMail": {
      label: "エージェントによる「メール」の利用",
      description: "個人のエージェントによる「メール」の利用をオフ、読み取り専用、変更可から選択します。本人の権限を超えることはありません。",
      options: { "off": "オフ", "read": "読み取り専用", "change": "変更可能" },
    },
    "copilot.agentAppCalendar": {
      label: "エージェントによる「カレンダー」の利用",
      description: "個人のエージェントによる「カレンダー」の利用をオフ、読み取り専用、変更可から選択します。本人の権限を超えることはありません。",
      options: { "off": "オフ", "read": "読み取り専用", "change": "変更可能" },
    },
    "copilot.agentAppContacts": {
      label: "エージェントによる「連絡先」の利用",
      description: "個人のエージェントによる「連絡先」の利用をオフ、読み取り専用、変更可から選択します。本人の権限を超えることはありません。",
      options: { "off": "オフ", "read": "読み取り専用", "change": "変更可能" },
    },
    "copilot.agentAppMeet": {
      label: "エージェントによる「Meet」の利用",
      description: "個人のエージェントによる「Meet」の利用をオフ、読み取り専用、変更可から選択します。本人の権限を超えることはありません。",
      options: { "off": "オフ", "read": "読み取り専用", "change": "変更可能" },
    },
    "copilot.agentAppSites": {
      label: "エージェントによる「サイト」の利用",
      description: "個人のエージェントによる「サイト」の利用をオフ、読み取り専用、変更可から選択します。本人の権限を超えることはありません。",
      options: { "off": "オフ", "read": "読み取り専用", "change": "変更可能" },
    },
    "copilot.agentAppAutomation": {
      label: "エージェントによる「フロー」の利用",
      description: "個人のエージェントによる「フロー」の利用をオフ、読み取り専用、変更可から選択します。本人の権限を超えることはありません。",
      options: { "off": "オフ", "read": "読み取り専用", "change": "変更可能" },
    },
    "copilot.agentAppKnowledge": {
      label: "エージェントによる「ナレッジ」の利用",
      description: "個人のエージェントによる「ナレッジ」の利用をオフ、読み取り専用、変更可から選択します。本人の権限を超えることはありません。",
      options: { "off": "オフ", "read": "読み取り専用", "change": "変更可能" },
    },
    "copilot.agentAppMedia": {
      label: "エージェントによる「画像と動画」の利用",
      description: "個人のエージェントによる「画像と動画」の利用をオフ、読み取り専用、変更可から選択します。本人の権限を超えることはありません。",
      options: { "off": "オフ", "read": "読み取り専用", "change": "変更可能" },
    },
    "copilot.agentHosts": {
      label: "エージェントによる会議の主催",
      description: "自分の会議の主催を個人のエージェントに任せられるかを設定します。上位層で無効にしない限り有効です。無効の場合は任命できず、このルールが表示されます。",
    },
    "copilot.agentAttends": {
      label: "エージェントの会議代理出席",
      description: "本人が不在のときに個人のエージェントが代わりに会議に出席できるかを設定します。上位層で無効にしない限り有効です。",
    },
    "copilot.agentManagesSpaces": {
      label: "エージェントによるスペース管理",
      description: "個人のエージェントにチャットのスペース管理を任せられるかを設定します。上位層で無効にしない限り有効です。",
    },
    "copilot.agentNames": {
      label: "エージェント名の候補",
      description: "新しいエージェントの名前の候補として、ワークスペースの言語別リストの代わりにこのリストを使います。メンバーの名前は提案しません。",
    },
    "copilot.agentDailyBudget": {
      label: "エージェントの 1 日の予算（モデル呼び出し回数）",
      description: "本人のタイムゾーンで数える自律的なモデル呼び出しの 1 日の上限です。使い切ると翌日まで自律動作を休止しますが、Copilot での回答は続けます。既定の 250 回は Google の Gemini API 無料枠での Gemini 2.5 Flash の 1 日のリクエスト数に基づきます。",
    },
    "copilot.prepareMyMeetings": {
      label: "自分の会議の準備",
      description: "主催または参加する会議の 30 分前に、出典付きの非公開の準備資料を作成します。",
    },
    "copilot.lightMeetingPreparation": {
      label: "会議前の短いプレビューを表示",
      description: "会議前に非公開チャットで出典付きの要点を最大 3 件表示します。編集可能な準備資料は依頼があった場合のみ作成します。",
    },
    "copilot.allowMeetingPreparation": {
      label: "個人の会議準備を許可",
      description: "従業員が自分のカレンダーの会議に非公開の準備資料を有効にできるようにします。",
    },
    "copilot.agentApprovalFlows": {
      label: "エージェントが代理承認するフロー",
      description: "自分宛ての承認ステップをワークスペースのエージェントに任せるフローの ID を指定します。すべてのフローは * です。回答には代理承認と明記され、組織のルールも適用されます。",
    },
  },
  "ko-KR": {
    "copilot.agentExternalActions": {
      label: "작업공간 외부의 에이전트 작업",
      description: "작업공간 밖에서 에이전트가 가질 수 있는 최대 권한입니다. 허용, 먼저 확인, 금지 중에서 선택합니다.",
      options: { "forbidden": "금지됨", "ask": "먼저 묻기", "allowed": "허용됨" },
    },
    "copilot.agentSubmitForms": {
      label: "에이전트 양식 제출",
      description: "개인 에이전트가 사용자를 대신해 양식 응답을 제출할 때 기본적으로 내용을 먼저 보여 주고 확인을 요청합니다. 허용하거나 금지할 수도 있습니다.",
      options: { "forbidden": "금지됨", "ask": "먼저 묻기", "allowed": "허용됨" },
    },
    "copilot.agentHearsMeetings": {
      label: "에이전트 회의 청취 규칙",
      description: "지정된 에이전트가 통화를 실시간으로 들을 수 있는지 설정합니다. 상위 수준에서 끄지 않는 한 켜져 있습니다.",
    },
    "copilot.agentHearsWithGuests": {
      label: "게스트가 있는 회의의 에이전트 청취 규칙",
      description: "지정된 에이전트가 게스트가 있는 통화를 실시간으로 들을 수 있는지 설정합니다. 끄면 게스트가 있을 때 청취할 수 없고 게스트가 참여하면 청취가 중단됩니다.",
    },
    "copilot.agentHostAdmit": {
      label: "회의 진행 에이전트 · 대기실 참여자 입장 허용",
      description: "회의 진행 에이전트의 ‘대기실 참여자 입장 허용’ 최대 권한입니다. 금지, 호스트에게 먼저 묻기, 호스트 승인 시 허용 중에서 선택합니다.",
      options: { "never": "안 함", "ask": "먼저 묻기", "free": "허용(호스트가 결정)" },
    },
    "copilot.agentHostAgenda": {
      label: "회의 진행 에이전트 · 안건 및 회의록 관리",
      description: "회의 진행 에이전트의 ‘안건 진행, 주제 보류, 결정 사항 및 미해결 질문 기록’ 최대 권한입니다. 금지, 호스트에게 먼저 묻기, 호스트 승인 시 허용 중에서 선택합니다.",
      options: { "never": "안 함", "ask": "먼저 묻기", "free": "허용(호스트가 결정)" },
    },
    "copilot.agentHostEndCall": {
      label: "회의 진행 에이전트 · 모든 참여자의 통화 종료",
      description: "회의 진행 에이전트의 ‘모든 참여자의 통화 종료’ 최대 권한입니다. 금지, 호스트에게 먼저 묻기, 호스트 승인 시 허용 중에서 선택합니다.",
      options: { "never": "안 함", "ask": "먼저 묻기", "free": "허용(호스트가 결정)" },
    },
    "copilot.agentHostLock": {
      label: "회의 진행 에이전트 · 회의 잠금 또는 송출 권한 변경",
      description: "회의 진행 에이전트의 ‘회의 잠금 또는 송출 권한 변경’ 최대 권한입니다. 금지, 호스트에게 먼저 묻기, 호스트 승인 시 허용 중에서 선택합니다.",
      options: { "never": "안 함", "ask": "먼저 묻기", "free": "허용(호스트가 결정)" },
    },
    "copilot.agentHostMessage": {
      label: "회의 진행 에이전트 · 음성 발언 및 통화 채팅에 메시지 게시",
      description: "회의 진행 에이전트의 ‘음성 발언 및 통화 채팅에 메시지 게시’ 최대 권한입니다. 금지, 호스트에게 먼저 묻기, 호스트 승인 시 허용 중에서 선택합니다.",
      options: { "never": "안 함", "ask": "먼저 묻기", "free": "허용(호스트가 결정)" },
    },
    "copilot.agentHostMute": {
      label: "회의 진행 에이전트 · 참여자 음소거 및 손 내리기",
      description: "회의 진행 에이전트의 ‘참여자 음소거 및 손 내리기’ 최대 권한입니다. 금지, 호스트에게 먼저 묻기, 호스트 승인 시 허용 중에서 선택합니다.",
      options: { "never": "안 함", "ask": "먼저 묻기", "free": "허용(호스트가 결정)" },
    },
    "copilot.agentHostRecord": {
      label: "회의 진행 에이전트 · 회의 녹화 시작 또는 중지",
      description: "회의 진행 에이전트의 ‘회의 녹화 시작 또는 중지’ 최대 권한입니다. 금지, 호스트에게 먼저 묻기, 호스트 승인 시 허용 중에서 선택합니다.",
      options: { "never": "안 함", "ask": "먼저 묻기", "free": "허용(호스트가 결정)" },
    },
    "copilot.agentHostRemoveParticipant": {
      label: "회의 진행 에이전트 · 통화에서 참여자 내보내기",
      description: "회의 진행 에이전트의 ‘통화에서 참여자 내보내기’ 최대 권한입니다. 금지, 호스트에게 먼저 묻기, 호스트 승인 시 허용 중에서 선택합니다.",
      options: { "never": "안 함", "ask": "먼저 묻기", "free": "허용(호스트가 결정)" },
    },
    "copilot.agentOrganizationAgentSpaces": {
      label: "스페이스에 조직 에이전트 지정",
      description: "관리자가 해당 스페이스에 할당된 조직 에이전트를 지정할 수 있는지 설정합니다. 끄면 개인 에이전트만 지정할 수 있습니다.",
    },
    "copilot.agentSpaceAdmit": {
      label: "스페이스 에이전트 · 가입 요청 승인 및 멤버 제안",
      description: "스페이스 에이전트의 ‘스페이스 가입 규칙에 따른 가입 요청 승인 또는 멤버 제안’ 최대 권한입니다. 금지, 관리자에게 먼저 묻기, 관리자 승인 시 허용 중에서 선택합니다.",
      options: { "never": "안 함", "ask": "먼저 묻기", "free": "허용(관리자가 결정)" },
    },
    "copilot.agentSpaceAnswer": {
      label: "스페이스 에이전트 · 질문 답변 및 새 멤버 환영",
      description: "스페이스 에이전트의 ‘질문 답변 및 새 멤버 환영’ 최대 권한입니다. 금지, 관리자에게 먼저 묻기, 관리자 승인 시 허용 중에서 선택합니다.",
      options: { "never": "안 함", "ask": "먼저 묻기", "free": "허용(관리자가 결정)" },
    },
    "copilot.agentSpaceDecisionLog": {
      label: "스페이스 에이전트 · 스페이스 결정 로그에 기록",
      description: "스페이스 에이전트의 ‘스페이스 결정 로그에 기록’ 최대 권한입니다. 금지, 관리자에게 먼저 묻기, 관리자 승인 시 허용 중에서 선택합니다.",
      options: { "never": "안 함", "ask": "먼저 묻기", "free": "허용(관리자가 결정)" },
    },
    "copilot.agentSpaceManagedMode": {
      label: "스페이스 에이전트 관리 모드",
      description: "스페이스 관리자가 관리 모드를 켜서 멘션 없이도 에이전트가 작업하도록 허용합니다. 끄면 에이전트는 멘션될 때만 응답합니다.",
    },
    "copilot.agentSpacePin": {
      label: "스페이스 에이전트 · 메시지 고정 및 고정 해제",
      description: "스페이스 에이전트의 ‘메시지 고정 및 고정 해제’ 최대 권한입니다. 금지, 관리자에게 먼저 묻기, 관리자 승인 시 허용 중에서 선택합니다.",
      options: { "never": "안 함", "ask": "먼저 묻기", "free": "허용(관리자가 결정)" },
    },
    "copilot.agentSpaceSummaries": {
      label: "스페이스 에이전트 · 스페이스 요약 및 스레드 결론 게시",
      description: "스페이스 에이전트의 ‘스페이스 요약 및 스레드 결론 게시’ 최대 권한입니다. 금지, 관리자에게 먼저 묻기, 관리자 승인 시 허용 중에서 선택합니다.",
      options: { "never": "안 함", "ask": "먼저 묻기", "free": "허용(관리자가 결정)" },
    },
    "copilot.agentSpaceTodos": {
      label: "스페이스 에이전트 · 개인 할 일 제안 및 알림 게시",
      description: "스페이스 에이전트의 ‘개인 할 일 제안 및 알림 게시’ 최대 권한입니다. 금지, 관리자에게 먼저 묻기, 관리자 승인 시 허용 중에서 선택합니다.",
      options: { "never": "안 함", "ask": "먼저 묻기", "free": "허용(관리자가 결정)" },
    },
    "copilot.agentWakeConcurrency": {
      label: "조직별 동시 자동 깨우기 수",
      description: "조직이 copilot.agents 대기열에서 동시에 실행할 수 있는 자동 깨우기 작업 수입니다(기본 4, 최대 64). 팀이 1분 간격을 사용한다면 늘리세요.",
    },
    "copilot.agentWakeMinMinutes": {
      label: "허용되는 최소 깨우기 간격(분)",
      description: "하위 범위가 선택할 수 있는 최소 자동 확인 간격입니다(1~1440분, 기본 10분). 하위 범위는 최솟값을 늘릴 수만 있습니다. 조직에서 예를 들어 1분으로 설정하면 부서, 그룹, 개인이 그 한도까지 간격을 줄일 수 있습니다.",
    },
    "copilot.agentWakeMinutes": {
      label: "에이전트 확인 간격(분)",
      description: "근무 시간 중 개인 에이전트의 확인 간격입니다(1~1440분, 기본 10분). 상위 범위의 허가 없이 하위 범위에서는 빈도를 낮출 수만 있습니다.",
    },
    "copilot.agentWakeSchedule": {
      label: "에이전트 정기 확인",
      description: "직원의 근무 시간에 개인 에이전트가 할 일을 확인하는 빈도입니다. 관련 작업공간 이벤트로도 에이전트가 깨어납니다.",
    },
    "copilot.callBargeInMs": {
      label: "에이전트 발언 중단에 필요한 음성 길이(밀리초)",
      description: "짧은 잡음에 끊기지 않도록 사람이 얼마나 오래 말하면 회의 진행 에이전트가 발언을 멈출지 설정합니다.",
    },
    "copilot.callSpeakingShare": {
      label: "에이전트 최대 발언 비율(%)",
      description: "발표 중인 시간을 제외하고 전체 발언 시간 중 회의 진행 에이전트가 차지할 수 있는 최대 비율입니다.",
    },
    "copilot.callTurnPauseMs": {
      label: "통화 중 발언 전 대기 시간(밀리초)",
      description: "참여자가 말을 멈춘 후 회의 진행 에이전트가 발언하기까지 기다리는 시간(밀리초)입니다.",
    },
    "copilot.callUnpromptedCooldownSeconds": {
      label: "회의 진행 에이전트의 자발적 발언 간격(초)",
      description: "통화에서 회의 진행 에이전트가 자발적으로 발언한 뒤 다음 자발적 발언까지의 최소 간격(초)입니다(AGH-032).",
    },
    "copilot.callUnpromptedPerHour": {
      label: "회의 진행 에이전트의 시간당 자발적 발언 횟수",
      description: "통화 한 건에서 회의 진행 에이전트가 시간당 자발적으로 발언할 수 있는 최대 횟수입니다(AGH-032). 직접 받은 질문에는 계속 답합니다.",
    },
    "copilot.maxTurns": {
      label: "답변당 모델 호출 횟수",
      description: "Copilot이 프롬프트 하나에 답할 때 모델을 호출할 수 있는 최대 횟수입니다. 각 호출 후 요청된 도구를 실행합니다. 기본값은 OpenAI Agents SDK의 max_turns와 같은 10이며 조직에서 낮출 수 있습니다.",
    },
    "copilot.meetingRecaps": {
      label: "불참한 회의 요약",
      description: "초대받고 불참한 회의의 회의록을 읽을 권한이 있으면 회의록이 준비될 때 작업공간 에이전트가 비공개로 요약을 보냅니다.",
    },
    "copilot.policy": {
      label: "조직의 어시스턴트 정책",
      description: "기밀 유지 대상이나 고객 데이터 처리 방법 등 조직의 모든 어시스턴트가 개인 지침보다 우선하는 지침입니다. 개인의 agent.md로 변경할 수 없으며 접근 권한도 부여하지 않습니다.",
    },
    "copilot.profile": {
      label: "지침",
      description: "agent.md 본문에 Markdown으로 작성하는 어시스턴트 지침입니다. 누구를 위해 어떻게 일하고 무엇을 선호하는지 설명합니다. 접근 권한을 부여하거나 도구를 활성화하지 않습니다.",
    },
    "copilot.profile.language": {
      label: "답변 언어",
      description: "답변 언어를 en-US 또는 zh-CN 같은 언어 태그로 지정합니다. 비우면 질문한 언어로 답합니다.",
    },
    "copilot.profile.name": {
      label: "어시스턴트 이름",
      description: "어시스턴트가 자신을 부르는 이름입니다. 조직 설정이 기본이며 조직에서 잠그지 않으면 개인이 바꿀 수 있습니다.",
    },
    "copilot.profile.style": {
      label: "문체",
      description: "어시스턴트 문체를 균형 있게, 간결하게, 자세하게, 친근하게 또는 격식 있게 중에서 선택합니다.",
      options: { "balanced": "균형 잡힌 문체", "concise": "간결함", "detailed": "자세함", "friendly": "친근함", "formal": "격식 있음" },
    },
    "copilot.readAloud": {
      label: "Copilot 답변 소리 내어 읽기",
      description: "Copilot의 새 답변이 도착할 때 조직의 음성 모델이나 기기 엔진이 허용된 경우 기기 음성으로 읽어 줍니다. 본인이 켜기 전에는 꺼져 있습니다. 답변 아래 버튼으로 언제든 해당 답변만 들을 수 있습니다.",
    },
    "copilot.retentionDays": {
      label: "대화 보관 기간(일)",
      description: "Copilot과의 마지막 대화 후 보관 기간입니다. 기본값은 548일로, 사용자가 달리 선택하지 않으면 Google에서 Gemini 앱 활동을 보관하는 18개월에 해당합니다.",
    },
    "copilot.pendingChanges.ownRequests": {
      label: "내 비서에게 직접 요청한 문서 수정",
      description: "대화에서 개인 비서에게 직접 요청한 문서 수정을 한 번에 실행 취소할 수 있게 바로 저장하거나(direct) 작업 트리로 보내 확인을 기다립니다(pending). 하위 수준에서는 제한을 강화할 수만 있습니다.",
      options: { "pending": "확인 대기 중인 변경(작업 트리)", "direct": "직접 수정하고 한 번에 실행 취소" },
    },
    "copilot.pendingChanges.autonomous": {
      label: "에이전트의 자율 문서 수정",
      description: "개인 비서나 개인 흐름이 스스로 개인 문서를 수정하면 기본적으로 작업 트리에서 확인을 기다리며(pending) 규칙이 허용하면 바로 저장할 수 있습니다(direct). 외부 MCP, OAuth, 브라우저 에이전트와 공유 드라이브의 수정은 항상 확인해야 합니다. 조직 아래에서는 제한을 강화할 수만 있습니다.",
      options: { "pending": "확인 대기 중인 변경(작업 트리)", "direct": "규칙이 허용할 때 직접 수정" },
    },
    "copilot.pendingChanges.detailDeleteCells": {
      label: "세부 검토가 필요한 셀 삭제 기준",
      description: "대기 중인 변경으로 삭제되는 스프레드시트 셀 수가 이 값(기본 50)을 초과하면 확정하기 전에 세부정보를 열어야 합니다. 하위 수준에서는 기준을 낮출 수만 있습니다.",
    },
    "copilot.pendingChanges.detailDeleteParagraphs": {
      label: "세부 검토가 필요한 문단 삭제 기준",
      description: "대기 중인 변경으로 삭제되는 문서 단락 수가 이 값(기본 10)을 초과하면 확정하기 전에 세부정보를 열어야 합니다. 하위 수준에서는 기준을 낮출 수만 있습니다.",
    },
    "copilot.personalSkills": {
      label: "직접 작성한 스킬",
      description: "직접 작성한 작업공간 에이전트 스킬을 Copilot과 흐름의 ‘질문하기’ 단계에서 사용할 수 있도록 허용합니다. 끄면 개인 스킬은 드라이브에 남지만 사용되지 않습니다. 조직이 게시한 스킬에는 영향이 없습니다.",
    },
    "copilot.agentAutonomy": {
      label: "에이전트 자율성",
      description: "확인 없이 실행할 수 있는 범위입니다(WSA-011). suggest는 제안만 하고 forMe는 본인에게만 영향을 주는 작업을 수행하고 나머지는 제안합니다. forMeAndOthers는 개인 규칙에 따라 다른 사람에게 영향을 주는 작업도 수행합니다. 상위 수준에서 한도를 정하거나 값을 잠글 수 있습니다. 미선택 시 forMe가 적용됩니다.",
      options: { "suggest": "추천", "forMe": "나를 위해 실행", "forMeAndOthers": "내 규칙에 따라 나와 다른 사람을 위해 실행" },
    },
    "copilot.agentProactive": {
      label: "에이전트 선제적 작업 모드",
      description: "개인 에이전트가 Copilot에서 답변하는 것 외에 일정과 이벤트에 따라 스스로 작업할 수 있는지 설정합니다. 상위 수준에서 끄지 않는 한 켜져 있습니다.",
    },
    "copilot.agentMemory": {
      label: "에이전트 메모리",
      description: "개인 에이전트가 사용자의 업무와 선호 사항을 기록할 수 있는지 설정합니다. 사용자는 기록을 읽고 수정하거나 지울 수 있습니다.",
    },
    "copilot.agentReadActions": {
      label: "에이전트 읽기 권한",
      description: "개인 에이전트의 읽기 전용 기능 사용을 제어합니다. 허용, 먼저 확인, 금지 중에서 선택합니다.",
      options: { "forbidden": "금지됨", "ask": "먼저 묻기", "allowed": "허용됨" },
    },
    "copilot.agentWriteActions": {
      label: "에이전트 변경 권한",
      description: "개인 에이전트가 작업공간을 변경하는 기능을 사용할 수 있는지 설정합니다. 허용, 먼저 확인, 금지 중에서 선택합니다.",
      options: { "forbidden": "금지됨", "ask": "먼저 묻기", "allowed": "허용됨" },
    },
    "copilot.agentDestructiveActions": {
      label: "에이전트의 되돌릴 수 없는 작업",
      description: "영구 삭제처럼 되돌릴 수 없는 작업은 기본적으로 개인 에이전트가 먼저 확인해야 합니다. 작업을 금지할 수도 있습니다.",
      options: { "forbidden": "금지됨", "ask": "먼저 묻기", "allowed": "허용됨" },
    },
    "copilot.agentOutsideMail": {
      label: "에이전트의 조직 외부 메일 발송",
      description: "개인 에이전트가 조직 외부로 메일을 보낼 수 있는지 설정합니다. 허용, 먼저 확인, 금지 중에서 선택합니다.",
      options: { "forbidden": "금지됨", "ask": "먼저 묻기", "allowed": "허용됨" },
    },
    "copilot.agentSpeaksChat": {
      label: "에이전트 작업 · 채팅에서 대신 발언하기",
      description: "개인 에이전트의 ‘채팅에서 대신 발언하기’ 권한입니다. 허용, 먼저 확인, 금지 중에서 선택합니다. ‘나를 위해 실행’에서는 타인에게 영향을 주는 작업은 제안만 합니다.",
      options: { "forbidden": "금지됨", "ask": "먼저 묻기", "allowed": "허용됨" },
    },
    "copilot.agentSpeaksMail": {
      label: "에이전트 작업 · 대신 이메일 보내기",
      description: "개인 에이전트의 ‘대신 이메일 보내기’ 권한입니다. 허용, 먼저 확인, 금지 중에서 선택합니다. ‘나를 위해 실행’에서는 타인에게 영향을 주는 작업은 제안만 합니다.",
      options: { "forbidden": "금지됨", "ask": "먼저 묻기", "allowed": "허용됨" },
    },
    "copilot.agentSpeaksInvitations": {
      label: "에이전트 작업 · 대신 초대 보내기",
      description: "개인 에이전트의 ‘대신 초대 보내기’ 권한입니다. 허용, 먼저 확인, 금지 중에서 선택합니다. ‘나를 위해 실행’에서는 타인에게 영향을 주는 작업은 제안만 합니다.",
      options: { "forbidden": "금지됨", "ask": "먼저 묻기", "allowed": "허용됨" },
    },
    "copilot.agentSpeaksComments": {
      label: "에이전트 작업 · 대신 댓글 달기",
      description: "개인 에이전트의 ‘대신 댓글 달기’ 권한입니다. 허용, 먼저 확인, 금지 중에서 선택합니다. ‘나를 위해 실행’에서는 타인에게 영향을 주는 작업은 제안만 합니다.",
      options: { "forbidden": "금지됨", "ask": "먼저 묻기", "allowed": "허용됨" },
    },
    "copilot.agentAppDrive": {
      label: "에이전트의 ‘드라이브’ 사용",
      description: "‘드라이브’에서 개인 에이전트가 사용할 권한을 끄기, 읽기 전용, 변경 허용 중에서 선택합니다. 사용자의 권한을 초과할 수 없습니다.",
      options: { "off": "꺼짐", "read": "읽기 전용", "change": "변경 가능" },
    },
    "copilot.agentAppOffice": {
      label: "에이전트의 ‘문서, 스프레드시트 및 프레젠테이션’ 사용",
      description: "‘문서, 스프레드시트 및 프레젠테이션’에서 개인 에이전트가 사용할 권한을 끄기, 읽기 전용, 변경 허용 중에서 선택합니다. 사용자의 권한을 초과할 수 없습니다.",
      options: { "off": "꺼짐", "read": "읽기 전용", "change": "변경 가능" },
    },
    "copilot.agentAppChat": {
      label: "에이전트의 ‘Chat’ 사용",
      description: "‘Chat’에서 개인 에이전트가 사용할 권한을 끄기, 읽기 전용, 변경 허용 중에서 선택합니다. 사용자의 권한을 초과할 수 없습니다.",
      options: { "off": "꺼짐", "read": "읽기 전용", "change": "변경 가능" },
    },
    "copilot.agentAppMail": {
      label: "에이전트의 ‘메일’ 사용",
      description: "‘메일’에서 개인 에이전트가 사용할 권한을 끄기, 읽기 전용, 변경 허용 중에서 선택합니다. 사용자의 권한을 초과할 수 없습니다.",
      options: { "off": "꺼짐", "read": "읽기 전용", "change": "변경 가능" },
    },
    "copilot.agentAppCalendar": {
      label: "에이전트의 ‘캘린더’ 사용",
      description: "‘캘린더’에서 개인 에이전트가 사용할 권한을 끄기, 읽기 전용, 변경 허용 중에서 선택합니다. 사용자의 권한을 초과할 수 없습니다.",
      options: { "off": "꺼짐", "read": "읽기 전용", "change": "변경 가능" },
    },
    "copilot.agentAppContacts": {
      label: "에이전트의 ‘연락처’ 사용",
      description: "‘연락처’에서 개인 에이전트가 사용할 권한을 끄기, 읽기 전용, 변경 허용 중에서 선택합니다. 사용자의 권한을 초과할 수 없습니다.",
      options: { "off": "꺼짐", "read": "읽기 전용", "change": "변경 가능" },
    },
    "copilot.agentAppMeet": {
      label: "에이전트의 ‘Meet’ 사용",
      description: "‘Meet’에서 개인 에이전트가 사용할 권한을 끄기, 읽기 전용, 변경 허용 중에서 선택합니다. 사용자의 권한을 초과할 수 없습니다.",
      options: { "off": "꺼짐", "read": "읽기 전용", "change": "변경 가능" },
    },
    "copilot.agentAppSites": {
      label: "에이전트의 ‘사이트’ 사용",
      description: "‘사이트’에서 개인 에이전트가 사용할 권한을 끄기, 읽기 전용, 변경 허용 중에서 선택합니다. 사용자의 권한을 초과할 수 없습니다.",
      options: { "off": "꺼짐", "read": "읽기 전용", "change": "변경 가능" },
    },
    "copilot.agentAppAutomation": {
      label: "에이전트의 ‘흐름’ 사용",
      description: "‘흐름’에서 개인 에이전트가 사용할 권한을 끄기, 읽기 전용, 변경 허용 중에서 선택합니다. 사용자의 권한을 초과할 수 없습니다.",
      options: { "off": "꺼짐", "read": "읽기 전용", "change": "변경 가능" },
    },
    "copilot.agentAppKnowledge": {
      label: "에이전트의 ‘지식’ 사용",
      description: "‘지식’에서 개인 에이전트가 사용할 권한을 끄기, 읽기 전용, 변경 허용 중에서 선택합니다. 사용자의 권한을 초과할 수 없습니다.",
      options: { "off": "꺼짐", "read": "읽기 전용", "change": "변경 가능" },
    },
    "copilot.agentAppMedia": {
      label: "에이전트의 ‘이미지 및 동영상’ 사용",
      description: "‘이미지 및 동영상’에서 개인 에이전트가 사용할 권한을 끄기, 읽기 전용, 변경 허용 중에서 선택합니다. 사용자의 권한을 초과할 수 없습니다.",
      options: { "off": "꺼짐", "read": "읽기 전용", "change": "변경 가능" },
    },
    "copilot.agentHosts": {
      label: "에이전트의 회의 진행",
      description: "개인 에이전트에게 본인의 회의 진행을 맡길 수 있는지 설정합니다. 상위 수준에서 끄지 않는 한 켜져 있습니다. 끄면 지정 옵션이 비활성화되고 이 규칙이 표시됩니다.",
    },
    "copilot.agentAttends": {
      label: "에이전트의 회의 대리 참석",
      description: "사용자 부재 시 개인 에이전트가 대신 회의에 참석할 수 있는지 설정합니다. 상위 수준에서 끄지 않는 한 켜져 있습니다.",
    },
    "copilot.agentManagesSpaces": {
      label: "에이전트의 스페이스 관리",
      description: "개인 에이전트에게 채팅 스페이스 관리를 맡길 수 있는지 설정합니다. 상위 수준에서 끄지 않는 한 켜져 있습니다.",
    },
    "copilot.agentNames": {
      label: "에이전트 이름 후보",
      description: "새 에이전트의 이름을 제안할 때 작업공간의 언어별 목록 대신 이 목록을 사용합니다. 멤버 이름은 제안하지 않습니다.",
    },
    "copilot.agentDailyBudget": {
      label: "에이전트 일일 예산(모델 호출 횟수)",
      description: "사용자 시간대를 기준으로 에이전트가 스스로 모델을 호출할 수 있는 하루 한도입니다. 소진하면 다음 날까지 자율 작업을 멈추지만 Copilot에서는 계속 답합니다. 기본값 250회는 Google Gemini API 무료 등급의 Gemini 2.5 Flash 일일 요청 수를 기준으로 합니다.",
    },
    "copilot.prepareMyMeetings": {
      label: "내 회의 준비",
      description: "주최하거나 참석하는 회의 시작 30분 전에 출처가 표시된 비공개 준비 문서를 만듭니다.",
    },
    "copilot.lightMeetingPreparation": {
      label: "간단한 회의 미리보기 표시",
      description: "회의 전에 비공개 채팅에서 출처가 표시된 요점을 최대 3개 보여 줍니다. 편집 가능한 준비 문서는 요청할 때만 만듭니다.",
    },
    "copilot.allowMeetingPreparation": {
      label: "개인 회의 준비 허용",
      description: "직원이 자신의 캘린더에 있는 회의에 비공개 준비 문서 기능을 켤 수 있도록 허용합니다.",
    },
    "copilot.agentApprovalFlows": {
      label: "에이전트가 대신 승인할 흐름",
      description: "작업공간 에이전트가 나에게 할당된 승인 단계를 대신 승인할 흐름의 ID를 입력하세요. 전체 흐름은 *로 지정합니다. 응답에 에이전트가 승인했다고 표시되며 조직의 규칙도 적용됩니다.",
    },
  },
  "fr-FR": {
    "copilot.agentExternalActions": {
      label: "Actions de l’agent hors de l’espace de travail",
      description: "Limite les actions de l’agent hors de l’espace de travail. Vous pouvez autoriser, exiger une confirmation ou interdire cette action.",
      options: { "forbidden": "Interdit", "ask": "Demander d’abord", "allowed": "Autorisé" },
    },
    "copilot.agentSubmitForms": {
      label: "Envoi de formulaires par l’agent",
      description: "Par défaut, l’agent personnel montre la réponse au formulaire et demande confirmation avant de l’envoyer au nom de la personne. Vous pouvez aussi autoriser ou interdire l’envoi.",
      options: { "forbidden": "Interdit", "ask": "Demander d’abord", "allowed": "Autorisé" },
    },
    "copilot.agentHearsMeetings": {
      label: "Écoute des réunions par les agents (règle)",
      description: "Permet à un agent désigné d’écouter un appel en direct. Activé sauf si un niveau supérieur le désactive.",
    },
    "copilot.agentHearsWithGuests": {
      label: "Écoute des réunions avec invités par les agents (règle)",
      description: "Permet à l’agent désigné d’écouter l’appel en direct en présence d’invités. Si l’option est désactivée, leur présence empêche l’écoute et leur arrivée l’interrompt.",
    },
    "copilot.agentHostAdmit": {
      label: "Agent hôte · Admettre les participants de la salle d’attente",
      description: "Droit maximal de l’agent pour « Admettre les participants de la salle d’attente ». Interdire, demander d’abord à l’hôte ou autoriser si l’hôte l’accepte.",
      options: { "never": "Jamais", "ask": "Demander d’abord", "free": "Autorisé si l’hôte l’accepte" },
    },
    "copilot.agentHostAgenda": {
      label: "Agent hôte · Gérer l’ordre du jour et les notes",
      description: "Droit maximal de l’agent pour « Faire avancer l’ordre du jour, reporter des sujets et noter les décisions et questions en suspens ». Interdire, demander d’abord à l’hôte ou autoriser si l’hôte l’accepte.",
      options: { "never": "Jamais", "ask": "Demander d’abord", "free": "Autorisé si l’hôte l’accepte" },
    },
    "copilot.agentHostEndCall": {
      label: "Agent hôte · Mettre fin à l’appel pour tous",
      description: "Droit maximal de l’agent pour « Mettre fin à l’appel pour tous ». Interdire, demander d’abord à l’hôte ou autoriser si l’hôte l’accepte.",
      options: { "never": "Jamais", "ask": "Demander d’abord", "free": "Autorisé si l’hôte l’accepte" },
    },
    "copilot.agentHostLock": {
      label: "Agent hôte · Verrouiller la réunion ou modifier les droits de diffusion",
      description: "Droit maximal de l’agent pour « Verrouiller la réunion ou modifier les droits de diffusion ». Interdire, demander d’abord à l’hôte ou autoriser si l’hôte l’accepte.",
      options: { "never": "Jamais", "ask": "Demander d’abord", "free": "Autorisé si l’hôte l’accepte" },
    },
    "copilot.agentHostMessage": {
      label: "Agent hôte · Prendre la parole et écrire dans le chat de l’appel",
      description: "Droit maximal de l’agent pour « Prendre la parole et écrire dans le chat de l’appel ». Interdire, demander d’abord à l’hôte ou autoriser si l’hôte l’accepte.",
      options: { "never": "Jamais", "ask": "Demander d’abord", "free": "Autorisé si l’hôte l’accepte" },
    },
    "copilot.agentHostMute": {
      label: "Agent hôte · Couper les micros et baisser les mains levées",
      description: "Droit maximal de l’agent pour « Couper les micros et baisser les mains levées ». Interdire, demander d’abord à l’hôte ou autoriser si l’hôte l’accepte.",
      options: { "never": "Jamais", "ask": "Demander d’abord", "free": "Autorisé si l’hôte l’accepte" },
    },
    "copilot.agentHostRecord": {
      label: "Agent hôte · Démarrer ou arrêter l’enregistrement de la réunion",
      description: "Droit maximal de l’agent pour « Démarrer ou arrêter l’enregistrement de la réunion ». Interdire, demander d’abord à l’hôte ou autoriser si l’hôte l’accepte.",
      options: { "never": "Jamais", "ask": "Demander d’abord", "free": "Autorisé si l’hôte l’accepte" },
    },
    "copilot.agentHostRemoveParticipant": {
      label: "Agent hôte · Exclure un participant de l’appel",
      description: "Droit maximal de l’agent pour « Exclure un participant de l’appel ». Interdire, demander d’abord à l’hôte ou autoriser si l’hôte l’accepte.",
      options: { "never": "Jamais", "ask": "Demander d’abord", "free": "Autorisé si l’hôte l’accepte" },
    },
    "copilot.agentOrganizationAgentSpaces": {
      label: "Agents de l’organisation dans les espaces",
      description: "Permet au gestionnaire de désigner un agent de l’organisation affecté à cet espace. Sinon, seuls les agents personnels peuvent être désignés.",
    },
    "copilot.agentSpaceAdmit": {
      label: "Agent d’espace · Accepter les demandes et proposer des membres",
      description: "Droit maximal de l’agent pour « Accepter les demandes ou proposer des membres selon les règles d’admission de l’espace ». Interdire, demander d’abord à un gestionnaire ou autoriser avec son accord.",
      options: { "never": "Jamais", "ask": "Demander d’abord", "free": "Autorisé si un gestionnaire l’accepte" },
    },
    "copilot.agentSpaceAnswer": {
      label: "Agent d’espace · Répondre aux questions et accueillir les nouveaux membres",
      description: "Droit maximal de l’agent pour « Répondre aux questions et accueillir les nouveaux membres ». Interdire, demander d’abord à un gestionnaire ou autoriser avec son accord.",
      options: { "never": "Jamais", "ask": "Demander d’abord", "free": "Autorisé si un gestionnaire l’accepte" },
    },
    "copilot.agentSpaceDecisionLog": {
      label: "Agent d’espace · Consigner les décisions dans le journal de l’espace",
      description: "Droit maximal de l’agent pour « Consigner les décisions dans le journal de l’espace ». Interdire, demander d’abord à un gestionnaire ou autoriser avec son accord.",
      options: { "never": "Jamais", "ask": "Demander d’abord", "free": "Autorisé si un gestionnaire l’accepte" },
    },
    "copilot.agentSpaceManagedMode": {
      label: "Mode géré des agents d’espace",
      description: "Permet aux gestionnaires d’activer le mode géré pour que l’agent de l’espace agisse sans mention. Si l’option est désactivée, il répond uniquement aux mentions.",
    },
    "copilot.agentSpacePin": {
      label: "Agent d’espace · Épingler et désépingler des messages",
      description: "Droit maximal de l’agent pour « Épingler et désépingler des messages ». Interdire, demander d’abord à un gestionnaire ou autoriser avec son accord.",
      options: { "never": "Jamais", "ask": "Demander d’abord", "free": "Autorisé si un gestionnaire l’accepte" },
    },
    "copilot.agentSpaceSummaries": {
      label: "Agent d’espace · Publier des résumés de l’espace et des conclusions de fils",
      description: "Droit maximal de l’agent pour « Publier des résumés de l’espace et des conclusions de fils ». Interdire, demander d’abord à un gestionnaire ou autoriser avec son accord.",
      options: { "never": "Jamais", "ask": "Demander d’abord", "free": "Autorisé si un gestionnaire l’accepte" },
    },
    "copilot.agentSpaceTodos": {
      label: "Agent d’espace · Proposer des tâches personnelles et publier des rappels",
      description: "Droit maximal de l’agent pour « Proposer des tâches personnelles et publier des rappels ». Interdire, demander d’abord à un gestionnaire ou autoriser avec son accord.",
      options: { "never": "Jamais", "ask": "Demander d’abord", "free": "Autorisé si un gestionnaire l’accepte" },
    },
    "copilot.agentWakeConcurrency": {
      label: "Réveils proactifs simultanés par organisation",
      description: "Nombre de réveils proactifs que l’organisation peut exécuter en parallèle dans la file copilot.agents (4 par défaut, 64 au maximum). Augmentez-le pour les équipes utilisant un intervalle de 1 minute.",
    },
    "copilot.agentWakeMinMinutes": {
      label: "Intervalle minimal de réveil autorisé (minutes)",
      description: "Intervalle minimal des vérifications proactives (1 à 1440 minutes, 10 par défaut). Les niveaux inférieurs ne peuvent que relever ce minimum. Fixez-le dans l’organisation, par exemple à 1, pour que services, groupes et personnes puissent raccourcir l’intervalle jusqu’à cette limite.",
    },
    "copilot.agentWakeMinutes": {
      label: "Intervalle des vérifications de l’agent (minutes)",
      description: "Intervalle des vérifications pendant les heures de travail (1 à 1440 minutes, 10 par défaut). Sans autorisation supérieure, les niveaux inférieurs peuvent seulement les espacer.",
    },
    "copilot.agentWakeSchedule": {
      label: "Vérifications planifiées de l’agent",
      description: "Fréquence de recherche de tâches par l’agent personnel pendant les heures de travail de chaque employé. Les événements pertinents de l’espace peuvent aussi le réveiller.",
    },
    "copilot.callBargeInMs": {
      label: "Durée de parole pour interrompre l’agent (ms)",
      description: "Durée de voix nécessaire pour interrompre l’agent hôte, afin qu’un bref bruit ne lui coupe pas la parole.",
    },
    "copilot.callSpeakingShare": {
      label: "Part maximale de parole de l’agent (%)",
      description: "Pourcentage maximal du temps de parole que peut occuper l’agent hôte hors présentation.",
    },
    "copilot.callTurnPauseMs": {
      label: "Pause avant de parler en appel (ms)",
      description: "Durée en millisecondes que l’agent hôte attend après la fin d’une intervention avant de prendre la parole.",
    },
    "copilot.callUnpromptedCooldownSeconds": {
      label: "Délai entre interventions spontanées de l’agent hôte (secondes)",
      description: "Délai minimal en secondes entre deux interventions spontanées de l’agent hôte pendant un appel (AGH-032).",
    },
    "copilot.callUnpromptedPerHour": {
      label: "Interventions spontanées de l’agent hôte par heure",
      description: "Nombre maximal d’interventions vocales spontanées par heure et par appel (AGH-032). L’agent hôte répond toujours aux questions qui lui sont adressées.",
    },
    "copilot.maxTurns": {
      label: "Appels au modèle par réponse",
      description: "Nombre maximal d’appels au modèle par Copilot pour une demande, chacun suivi de l’exécution des outils demandés. Par défaut, 10, comme max_turns dans OpenAI Agents SDK. L’organisation peut réduire ce plafond.",
    },
    "copilot.meetingRecaps": {
      label: "Résumés des réunions manquées",
      description: "Si vous avez manqué une réunion sur invitation et avez accès au compte rendu, votre agent d’espace de travail vous envoie un résumé privé dès qu’il est prêt.",
    },
    "copilot.policy": {
      label: "Règles de l’organisation pour l’assistant",
      description: "Tous les assistants de l’organisation suivent ces instructions en priorité, par exemple pour la confidentialité et le traitement des données clients. Aucun fichier agent.md personnel ne peut les modifier. Elles n’accordent aucun accès.",
    },
    "copilot.profile": {
      label: "Instructions",
      description: "Instructions de l’assistant en Markdown (corps du fichier agent.md). Elles précisent pour qui il travaille, comment il procède et ses préférences. Elles ne donnent aucun accès et n’activent aucun outil.",
    },
    "copilot.profile.language": {
      label: "Langue des réponses",
      description: "Langue des réponses sous forme de balise comme en-US ou zh-CN. Si vide, l’assistant répond dans la langue de la question.",
    },
    "copilot.profile.name": {
      label: "Nom de l’assistant",
      description: "Nom que l’assistant se donne. Celui de l’organisation s’applique par défaut et chacun peut le modifier sauf verrouillage.",
    },
    "copilot.profile.style": {
      label: "Style",
      description: "Style de rédaction de l’assistant, au choix équilibré, concis, détaillé, amical ou formel.",
      options: { "balanced": "Équilibré", "concise": "Concis", "detailed": "Détaillé", "friendly": "Amical", "formal": "Formel" },
    },
    "copilot.readAloud": {
      label: "Lire à voix haute les réponses de Copilot",
      description: "Lit les nouvelles réponses de Copilot dès leur arrivée avec le modèle vocal de l’organisation ou la voix de l’appareil si les moteurs locaux sont autorisés. Désactivé tant que la personne ne l’active pas. Le bouton sous une réponse permet toujours de l’écouter.",
    },
    "copilot.retentionDays": {
      label: "Conservation des conversations (jours)",
      description: "Durée de conservation après le dernier échange avec Copilot. Par défaut, 548 jours, soit les 18 mois pendant lesquels Google conserve l’activité des applications Gemini sauf choix contraire.",
    },
    "copilot.pendingChanges.ownRequests": {
      label: "Modifications demandées à mon secrétaire personnel",
      description: "Les modifications demandées en conversation à votre secrétaire personnel sont écrites directement avec annulation en une étape (direct) ou envoyées dans un arbre de travail pour confirmation (pending). Les niveaux inférieurs peuvent seulement renforcer la restriction.",
      options: { "pending": "Modifications en attente (arbre de travail)", "direct": "Modifier directement et annuler en un clic" },
    },
    "copilot.pendingChanges.autonomous": {
      label: "Modifications autonomes de documents par l’agent",
      description: "Les modifications autonomes des documents personnels par le secrétaire ou un flux personnel passent par un arbre de travail pour confirmation (pending par défaut) ou sont directes si les règles le permettent (direct). Les agents externes MCP, OAuth ou de navigateur et les modifications sur Drive partagé passent toujours par cet arbre. Sous l’organisation, les règles ne peuvent être que renforcées.",
      options: { "pending": "Modifications en attente (arbre de travail)", "direct": "Modifier directement si les règles le permettent" },
    },
    "copilot.pendingChanges.detailDeleteCells": {
      label: "Seuil de cellules supprimées imposant un examen détaillé",
      description: "Si une modification en attente supprime plus de cellules du tableur que ce seuil (50 par défaut), il faut ouvrir les détails avant de confirmer. Les niveaux inférieurs peuvent seulement abaisser ce seuil.",
    },
    "copilot.pendingChanges.detailDeleteParagraphs": {
      label: "Seuil de paragraphes supprimés imposant un examen détaillé",
      description: "Si une modification en attente supprime plus de paragraphes du document que ce seuil (10 par défaut), il faut ouvrir les détails avant de confirmer. Les niveaux inférieurs peuvent seulement abaisser ce seuil.",
    },
    "copilot.personalSkills": {
      label: "Compétences personnelles",
      description: "Permet d’utiliser les compétences créées pour son agent d’espace de travail dans Copilot et les étapes « Poser une question » des flux. Sinon, elles restent dans Drive sans être utilisées. Les compétences publiées par l’organisation ne changent pas.",
    },
    "copilot.agentAutonomy": {
      label: "Autonomie de l’agent",
      description: "Jusqu’où l’agent peut agir sans demander (WSA-011). Avec suggest, il propose tout. Avec forMe, il effectue ce qui ne concerne que la personne et propose le reste. Avec forMeAndOthers, il agit aussi envers autrui selon les règles de la personne. Chaque niveau peut plafonner ou verrouiller le choix des niveaux inférieurs. Par défaut, forMe s’applique.",
      options: { "suggest": "Suggérer", "forMe": "Pour moi", "forMeAndOthers": "Pour moi et les autres, selon mes règles" },
    },
    "copilot.agentProactive": {
      label: "Mode proactif de l’agent",
      description: "L’agent personnel peut agir de lui-même selon un calendrier ou en réponse à des événements, en plus de répondre dans Copilot. Activé sauf si un niveau supérieur le désactive.",
    },
    "copilot.agentMemory": {
      label: "Mémoire de l’agent",
      description: "Permet à l’agent de prendre des notes sur le travail et les préférences de la personne, qui peut les lire, les corriger et les effacer.",
    },
    "copilot.agentReadActions": {
      label: "Lecture par l’agent",
      description: "L’agent personnel peut-il utiliser des fonctions en lecture seule ? Vous pouvez autoriser, exiger une confirmation ou interdire cette action.",
      options: { "forbidden": "Interdit", "ask": "Demander d’abord", "allowed": "Autorisé" },
    },
    "copilot.agentWriteActions": {
      label: "Modifications par l’agent",
      description: "L’agent personnel peut-il utiliser des fonctions qui modifient l’espace de travail ? Vous pouvez autoriser, exiger une confirmation ou interdire cette action.",
      options: { "forbidden": "Interdit", "ask": "Demander d’abord", "allowed": "Autorisé" },
    },
    "copilot.agentDestructiveActions": {
      label: "Actions irréversibles de l’agent",
      description: "Pour les actions irréversibles comme la suppression définitive, l’agent personnel demande confirmation par défaut. Vous pouvez aussi les interdire.",
      options: { "forbidden": "Interdit", "ask": "Demander d’abord", "allowed": "Autorisé" },
    },
    "copilot.agentOutsideMail": {
      label: "E-mails de l’agent hors de l’organisation",
      description: "L’agent personnel peut-il envoyer des e-mails hors de l’organisation ? Vous pouvez autoriser, exiger une confirmation ou interdire cette action.",
      options: { "forbidden": "Interdit", "ask": "Demander d’abord", "allowed": "Autorisé" },
    },
    "copilot.agentSpeaksChat": {
      label: "Agent — Écrire dans Chat au nom de la personne",
      description: "Droit de l’agent personnel « Écrire dans Chat au nom de la personne ». Vous pouvez autoriser, exiger une confirmation ou interdire cette action. Avec « Pour moi », les actions qui touchent autrui restent des propositions.",
      options: { "forbidden": "Interdit", "ask": "Demander d’abord", "allowed": "Autorisé" },
    },
    "copilot.agentSpeaksMail": {
      label: "Agent — Écrire des e-mails au nom de la personne",
      description: "Droit de l’agent personnel « Écrire des e-mails au nom de la personne ». Vous pouvez autoriser, exiger une confirmation ou interdire cette action. Avec « Pour moi », les actions qui touchent autrui restent des propositions.",
      options: { "forbidden": "Interdit", "ask": "Demander d’abord", "allowed": "Autorisé" },
    },
    "copilot.agentSpeaksInvitations": {
      label: "Agent — Envoyer des invitations au nom de la personne",
      description: "Droit de l’agent personnel « Envoyer des invitations au nom de la personne ». Vous pouvez autoriser, exiger une confirmation ou interdire cette action. Avec « Pour moi », les actions qui touchent autrui restent des propositions.",
      options: { "forbidden": "Interdit", "ask": "Demander d’abord", "allowed": "Autorisé" },
    },
    "copilot.agentSpeaksComments": {
      label: "Agent — Commenter au nom de la personne",
      description: "Droit de l’agent personnel « Commenter au nom de la personne ». Vous pouvez autoriser, exiger une confirmation ou interdire cette action. Avec « Pour moi », les actions qui touchent autrui restent des propositions.",
      options: { "forbidden": "Interdit", "ask": "Demander d’abord", "allowed": "Autorisé" },
    },
    "copilot.agentAppDrive": {
      label: "Accès de l’agent à « Drive »",
      description: "Choisissez l’accès de l’agent personnel à « Drive » (aucun, lecture seule ou modification). Ses droits ne dépassent jamais ceux de la personne.",
      options: { "off": "Désactivé", "read": "Lecture seule", "change": "Modification autorisée" },
    },
    "copilot.agentAppOffice": {
      label: "Accès de l’agent à « Documents, feuilles de calcul et présentations »",
      description: "Choisissez l’accès de l’agent personnel à « Documents, feuilles de calcul et présentations » (aucun, lecture seule ou modification). Ses droits ne dépassent jamais ceux de la personne.",
      options: { "off": "Désactivé", "read": "Lecture seule", "change": "Modification autorisée" },
    },
    "copilot.agentAppChat": {
      label: "Accès de l’agent à « Chat »",
      description: "Choisissez l’accès de l’agent personnel à « Chat » (aucun, lecture seule ou modification). Ses droits ne dépassent jamais ceux de la personne.",
      options: { "off": "Désactivé", "read": "Lecture seule", "change": "Modification autorisée" },
    },
    "copilot.agentAppMail": {
      label: "Accès de l’agent à « Messagerie »",
      description: "Choisissez l’accès de l’agent personnel à « Messagerie » (aucun, lecture seule ou modification). Ses droits ne dépassent jamais ceux de la personne.",
      options: { "off": "Désactivé", "read": "Lecture seule", "change": "Modification autorisée" },
    },
    "copilot.agentAppCalendar": {
      label: "Accès de l’agent à « Agenda »",
      description: "Choisissez l’accès de l’agent personnel à « Agenda » (aucun, lecture seule ou modification). Ses droits ne dépassent jamais ceux de la personne.",
      options: { "off": "Désactivé", "read": "Lecture seule", "change": "Modification autorisée" },
    },
    "copilot.agentAppContacts": {
      label: "Accès de l’agent à « Contacts »",
      description: "Choisissez l’accès de l’agent personnel à « Contacts » (aucun, lecture seule ou modification). Ses droits ne dépassent jamais ceux de la personne.",
      options: { "off": "Désactivé", "read": "Lecture seule", "change": "Modification autorisée" },
    },
    "copilot.agentAppMeet": {
      label: "Accès de l’agent à « Meet »",
      description: "Choisissez l’accès de l’agent personnel à « Meet » (aucun, lecture seule ou modification). Ses droits ne dépassent jamais ceux de la personne.",
      options: { "off": "Désactivé", "read": "Lecture seule", "change": "Modification autorisée" },
    },
    "copilot.agentAppSites": {
      label: "Accès de l’agent à « Sites »",
      description: "Choisissez l’accès de l’agent personnel à « Sites » (aucun, lecture seule ou modification). Ses droits ne dépassent jamais ceux de la personne.",
      options: { "off": "Désactivé", "read": "Lecture seule", "change": "Modification autorisée" },
    },
    "copilot.agentAppAutomation": {
      label: "Accès de l’agent à « Flux »",
      description: "Choisissez l’accès de l’agent personnel à « Flux » (aucun, lecture seule ou modification). Ses droits ne dépassent jamais ceux de la personne.",
      options: { "off": "Désactivé", "read": "Lecture seule", "change": "Modification autorisée" },
    },
    "copilot.agentAppKnowledge": {
      label: "Accès de l’agent à « Connaissances »",
      description: "Choisissez l’accès de l’agent personnel à « Connaissances » (aucun, lecture seule ou modification). Ses droits ne dépassent jamais ceux de la personne.",
      options: { "off": "Désactivé", "read": "Lecture seule", "change": "Modification autorisée" },
    },
    "copilot.agentAppMedia": {
      label: "Accès de l’agent à « Images et vidéos »",
      description: "Choisissez l’accès de l’agent personnel à « Images et vidéos » (aucun, lecture seule ou modification). Ses droits ne dépassent jamais ceux de la personne.",
      options: { "off": "Désactivé", "read": "Lecture seule", "change": "Modification autorisée" },
    },
    "copilot.agentHosts": {
      label: "Animation de réunions par les agents",
      description: "Permet de confier l’animation de sa réunion à son agent personnel. Si un niveau supérieur désactive l’option, la désignation est grisée et cette règle s’affiche. Sinon, elle est activée.",
    },
    "copilot.agentAttends": {
      label: "Participation de l’agent en cas d’absence",
      description: "Permet à l’agent personnel d’assister à une réunion à la place de la personne absente. Activé sauf si un niveau supérieur le désactive.",
    },
    "copilot.agentManagesSpaces": {
      label: "Gestion des espaces par les agents",
      description: "Permet de confier la gestion d’un espace Chat à un agent personnel. Activé sauf si un niveau supérieur le désactive.",
    },
    "copilot.agentNames": {
      label: "Noms proposés aux agents",
      description: "Cette liste de noms pour les nouveaux agents remplace les listes par langue de l’espace de travail. Les noms des membres ne sont jamais proposés.",
    },
    "copilot.agentDailyBudget": {
      label: "Budget quotidien de l’agent (appels au modèle)",
      description: "Nombre d’appels autonomes au modèle par jour dans le fuseau de la personne. À la limite, l’agent attend le lendemain mais répond dans Copilot. Le défaut de 250 reprend le quota quotidien de Gemini 2.5 Flash dans l’offre gratuite de Gemini API de Google.",
    },
    "copilot.prepareMyMeetings": {
      label: "Préparer mes réunions",
      description: "Crée un document privé avec ses sources 30 minutes avant une réunion que vous organisez ou à laquelle vous participez.",
    },
    "copilot.lightMeetingPreparation": {
      label: "Afficher un bref aperçu avant la réunion",
      description: "Affiche avant la réunion jusqu’à trois points avec sources en privé dans Chat. Le document de préparation modifiable n’est créé que sur demande.",
    },
    "copilot.allowMeetingPreparation": {
      label: "Autoriser la préparation individuelle des réunions",
      description: "Permet aux employés d’activer les documents privés de préparation pour les réunions de leur agenda.",
    },
    "copilot.agentApprovalFlows": {
      label: "Approbations déléguées à mon agent",
      description: "Indiquez les ID des flux où votre agent approuve les étapes qui vous sont adressées, ou * pour tous. La réponse identifie l’agent. Les règles de l’organisation restent applicables.",
    },
  },
  "de-DE": {
    "copilot.agentExternalActions": {
      label: "Agentenaktionen außerhalb des Arbeitsbereichs",
      description: "Begrenzt die Rechte des Agenten außerhalb des Arbeitsbereichs. Sie können die Aktion erlauben, eine Rückfrage verlangen oder sie verbieten.",
      options: { "forbidden": "Verboten", "ask": "Zuerst fragen", "allowed": "Zulässig" },
    },
    "copilot.agentSubmitForms": {
      label: "Formularversand durch den Agenten",
      description: "Standardmäßig zeigt der persönliche Agent die Formularantwort vor dem Absenden im Namen der Person an und fragt nach. Sie können den Versand auch erlauben oder verbieten.",
      options: { "forbidden": "Verboten", "ask": "Zuerst fragen", "allowed": "Zulässig" },
    },
    "copilot.agentHearsMeetings": {
      label: "Regel zum Mithören von Besprechungen",
      description: "Darf ein beauftragter Agent ein Gespräch live mithören? Aktiv, sofern keine höhere Ebene dies deaktiviert.",
    },
    "copilot.agentHearsWithGuests": {
      label: "Regel zum Mithören bei Gästen",
      description: "Darf der beauftragte Agent bei Gästen live mithören? Ist die Option aus, kann er bei anwesenden Gästen nicht zuhören und hört beim Beitritt eines Gastes auf.",
    },
    "copilot.agentHostAdmit": {
      label: "Moderationsagent · Personen aus dem Warteraum einlassen",
      description: "Maximale Berechtigung des Agenten für „Personen aus dem Warteraum einlassen“. Verbieten, zuerst die Leitung fragen oder mit deren Zustimmung erlauben.",
      options: { "never": "Nie", "ask": "Zuerst fragen", "free": "Erlaubt, wenn die Leitung zustimmt" },
    },
    "copilot.agentHostAgenda": {
      label: "Moderationsagent · Tagesordnung und Notizen verwalten",
      description: "Maximale Berechtigung des Agenten für „Tagesordnung fortführen, Themen zurückstellen, Entscheidungen und offene Fragen festhalten“. Verbieten, zuerst die Leitung fragen oder mit deren Zustimmung erlauben.",
      options: { "never": "Nie", "ask": "Zuerst fragen", "free": "Erlaubt, wenn die Leitung zustimmt" },
    },
    "copilot.agentHostEndCall": {
      label: "Moderationsagent · Anruf für alle beenden",
      description: "Maximale Berechtigung des Agenten für „Anruf für alle beenden“. Verbieten, zuerst die Leitung fragen oder mit deren Zustimmung erlauben.",
      options: { "never": "Nie", "ask": "Zuerst fragen", "free": "Erlaubt, wenn die Leitung zustimmt" },
    },
    "copilot.agentHostLock": {
      label: "Moderationsagent · Besprechung sperren oder Senderechte ändern",
      description: "Maximale Berechtigung des Agenten für „Besprechung sperren oder Senderechte ändern“. Verbieten, zuerst die Leitung fragen oder mit deren Zustimmung erlauben.",
      options: { "never": "Nie", "ask": "Zuerst fragen", "free": "Erlaubt, wenn die Leitung zustimmt" },
    },
    "copilot.agentHostMessage": {
      label: "Moderationsagent · Sprechen und im Anrufchat schreiben",
      description: "Maximale Berechtigung des Agenten für „Sprechen und im Anrufchat schreiben“. Verbieten, zuerst die Leitung fragen oder mit deren Zustimmung erlauben.",
      options: { "never": "Nie", "ask": "Zuerst fragen", "free": "Erlaubt, wenn die Leitung zustimmt" },
    },
    "copilot.agentHostMute": {
      label: "Moderationsagent · Teilnehmende stummschalten und Hände senken",
      description: "Maximale Berechtigung des Agenten für „Teilnehmende stummschalten und Hände senken“. Verbieten, zuerst die Leitung fragen oder mit deren Zustimmung erlauben.",
      options: { "never": "Nie", "ask": "Zuerst fragen", "free": "Erlaubt, wenn die Leitung zustimmt" },
    },
    "copilot.agentHostRecord": {
      label: "Moderationsagent · Besprechungsaufzeichnung starten oder stoppen",
      description: "Maximale Berechtigung des Agenten für „Besprechungsaufzeichnung starten oder stoppen“. Verbieten, zuerst die Leitung fragen oder mit deren Zustimmung erlauben.",
      options: { "never": "Nie", "ask": "Zuerst fragen", "free": "Erlaubt, wenn die Leitung zustimmt" },
    },
    "copilot.agentHostRemoveParticipant": {
      label: "Moderationsagent · Teilnehmende aus dem Anruf entfernen",
      description: "Maximale Berechtigung des Agenten für „Teilnehmende aus dem Anruf entfernen“. Verbieten, zuerst die Leitung fragen oder mit deren Zustimmung erlauben.",
      options: { "never": "Nie", "ask": "Zuerst fragen", "free": "Erlaubt, wenn die Leitung zustimmt" },
    },
    "copilot.agentOrganizationAgentSpaces": {
      label: "Organisationsagenten in Bereichen",
      description: "Darf die Bereichsverwaltung einen diesem Bereich zugewiesenen Organisationsagenten einsetzen? Bei deaktivierter Option sind nur persönliche Agenten möglich.",
    },
    "copilot.agentSpaceAdmit": {
      label: "Bereichsagent · Beitrittsanfragen annehmen und Mitglieder vorschlagen",
      description: "Maximale Berechtigung des Agenten für „Beitrittsanfragen annehmen oder Mitglieder gemäß den Beitrittsregeln des Bereichs vorschlagen“. Verbieten, zuerst die Bereichsverwaltung fragen oder mit deren Zustimmung erlauben.",
      options: { "never": "Nie", "ask": "Zuerst fragen", "free": "Erlaubt, wenn die Verwaltung zustimmt" },
    },
    "copilot.agentSpaceAnswer": {
      label: "Bereichsagent · Fragen beantworten und neue Mitglieder begrüßen",
      description: "Maximale Berechtigung des Agenten für „Fragen beantworten und neue Mitglieder begrüßen“. Verbieten, zuerst die Bereichsverwaltung fragen oder mit deren Zustimmung erlauben.",
      options: { "never": "Nie", "ask": "Zuerst fragen", "free": "Erlaubt, wenn die Verwaltung zustimmt" },
    },
    "copilot.agentSpaceDecisionLog": {
      label: "Bereichsagent · Entscheidungen im Bereichsprotokoll festhalten",
      description: "Maximale Berechtigung des Agenten für „Entscheidungen im Bereichsprotokoll festhalten“. Verbieten, zuerst die Bereichsverwaltung fragen oder mit deren Zustimmung erlauben.",
      options: { "never": "Nie", "ask": "Zuerst fragen", "free": "Erlaubt, wenn die Verwaltung zustimmt" },
    },
    "copilot.agentSpaceManagedMode": {
      label: "Verwalteter Modus für Bereichsagenten",
      description: "Die Bereichsverwaltung darf den verwalteten Modus einschalten, damit der Agent ohne Erwähnung tätig wird. Ist die Option aus, reagiert er nur auf Erwähnungen.",
    },
    "copilot.agentSpacePin": {
      label: "Bereichsagent · Nachrichten anheften und lösen",
      description: "Maximale Berechtigung des Agenten für „Nachrichten anheften und lösen“. Verbieten, zuerst die Bereichsverwaltung fragen oder mit deren Zustimmung erlauben.",
      options: { "never": "Nie", "ask": "Zuerst fragen", "free": "Erlaubt, wenn die Verwaltung zustimmt" },
    },
    "copilot.agentSpaceSummaries": {
      label: "Bereichsagent · Zusammenfassungen des Bereichs und Ergebnisse aus Threads posten",
      description: "Maximale Berechtigung des Agenten für „Zusammenfassungen des Bereichs und Ergebnisse aus Threads posten“. Verbieten, zuerst die Bereichsverwaltung fragen oder mit deren Zustimmung erlauben.",
      options: { "never": "Nie", "ask": "Zuerst fragen", "free": "Erlaubt, wenn die Verwaltung zustimmt" },
    },
    "copilot.agentSpaceTodos": {
      label: "Bereichsagent · Persönliche Aufgaben vorschlagen und Erinnerungen posten",
      description: "Maximale Berechtigung des Agenten für „Persönliche Aufgaben vorschlagen und Erinnerungen posten“. Verbieten, zuerst die Bereichsverwaltung fragen oder mit deren Zustimmung erlauben.",
      options: { "never": "Nie", "ask": "Zuerst fragen", "free": "Erlaubt, wenn die Verwaltung zustimmt" },
    },
    "copilot.agentWakeConcurrency": {
      label: "Gleichzeitige proaktive Aktivierungen pro Organisation",
      description: "Gleichzeitige proaktive Aktivierungsaufgaben der Organisation in der Warteschlange copilot.agents (Standard 4, höchstens 64). Bei Intervallen von 1 Minute kann der Wert erhöht werden.",
    },
    "copilot.agentWakeMinMinutes": {
      label: "Kürzestes erlaubtes Aktivierungsintervall (Minuten)",
      description: "Kürzestes wählbares Intervall für proaktive Prüfungen (1 bis 1440 Minuten, Standard 10). Untere Ebenen dürfen das Minimum nur erhöhen. Setzen Sie es in der Organisation etwa auf 1, damit Abteilungen, Gruppen und Personen das Intervall bis dahin verkürzen können.",
    },
    "copilot.agentWakeMinutes": {
      label: "Prüfintervall des Agenten (Minuten)",
      description: "Prüfintervall persönlicher Agenten während der Arbeitszeit (1 bis 1440 Minuten, Standard 10). Ohne Erlaubnis von oben dürfen untere Ebenen nur seltener prüfen.",
    },
    "copilot.agentWakeSchedule": {
      label: "Geplante Agentenprüfungen",
      description: "Wie oft persönliche Agenten während der jeweiligen Arbeitszeiten nach Aufgaben suchen. Passende Ereignisse im Arbeitsbereich können sie ebenfalls wecken.",
    },
    "copilot.callBargeInMs": {
      label: "Sprechdauer zum Unterbrechen des Agenten (ms)",
      description: "Wie lange eine Person sprechen muss, um den Moderationsagenten zu unterbrechen. So stoppen ihn keine kurzen Geräusche.",
    },
    "copilot.callSpeakingShare": {
      label: "Maximaler Redeanteil des Agenten (%)",
      description: "Maximaler prozentualer Anteil des Moderationsagenten an der Redezeit außerhalb von Präsentationen.",
    },
    "copilot.callTurnPauseMs": {
      label: "Pause vor dem Sprechen im Anruf (ms)",
      description: "Millisekunden, die der Moderationsagent nach dem letzten Wort einer Person wartet, bevor er spricht.",
    },
    "copilot.callUnpromptedCooldownSeconds": {
      label: "Abstand zwischen selbstständigen Wortmeldungen (Sekunden)",
      description: "Mindestabstand in Sekunden zwischen zwei unaufgeforderten Wortmeldungen des Moderationsagenten im Anruf (AGH-032).",
    },
    "copilot.callUnpromptedPerHour": {
      label: "Unaufgeforderte Wortmeldungen des Moderationsagenten pro Stunde",
      description: "Wie oft der Moderationsagent pro Stunde im selben Anruf von sich aus sprechen darf (AGH-032). Direkt an ihn gerichtete Fragen beantwortet er weiterhin.",
    },
    "copilot.maxTurns": {
      label: "Modellaufrufe pro Antwort",
      description: "Wie oft Copilot pro Eingabe das Modell aufrufen darf. Nach jedem Aufruf laufen die angeforderten Tools. Standard ist 10 wie bei max_turns im OpenAI Agents SDK. Die Organisation kann den Wert senken.",
    },
    "copilot.meetingRecaps": {
      label: "Zusammenfassungen verpasster Besprechungen",
      description: "Haben Sie eine Besprechung trotz Einladung verpasst und dürfen das Protokoll lesen, sendet Ihr Arbeitsbereichsagent Ihnen privat eine Zusammenfassung, sobald es vorliegt.",
    },
    "copilot.policy": {
      label: "Organisationsrichtlinie für den Assistenten",
      description: "Alle Assistenten der Organisation befolgen diese Vorgaben vor persönlichen Anweisungen, etwa zur Vertraulichkeit und zum Umgang mit Kundendaten. Eine persönliche agent.md kann sie nicht ändern. Sie gewähren keinen Zugriff.",
    },
    "copilot.profile": {
      label: "Anweisungen",
      description: "Die Anweisungen für den Assistenten bilden den Markdown-Text in agent.md. Sie beschreiben Zielgruppe, Arbeitsweise und Vorlieben. Sie gewähren keinen Zugriff und schalten keine Tools frei.",
    },
    "copilot.profile.language": {
      label: "Antwortsprache",
      description: "Sprachkennung für Antworten, etwa en-US oder zh-CN. Ohne Angabe antwortet der Assistent in der Sprache der Frage.",
    },
    "copilot.profile.name": {
      label: "Name des Assistenten",
      description: "Name, mit dem sich der Assistent vorstellt. Vorgabe ist der Name der Organisationseinstellung. Sofern nicht gesperrt, lässt er sich persönlich ändern.",
    },
    "copilot.profile.style": {
      label: "Stil",
      description: "Schreibstil des Assistenten. Zur Auswahl stehen ausgewogen, knapp, ausführlich, freundlich und formell.",
      options: { "balanced": "Ausgewogen", "concise": "Knapp", "detailed": "Ausführlich", "friendly": "Freundlich", "formal": "Formell" },
    },
    "copilot.readAloud": {
      label: "Antworten von Copilot vorlesen",
      description: "Liest neue Antworten von Copilot sofort mit dem Sprachmodell der Organisation oder, falls lokale Engines erlaubt sind, der Gerätestimme vor. Erst nach persönlicher Aktivierung eingeschaltet. Die Schaltfläche unter einer Antwort liest diese jederzeit vor.",
    },
    "copilot.retentionDays": {
      label: "Aufbewahrungsdauer für Unterhaltungen (Tage)",
      description: "Wie lange eine Unterhaltung nach dem letzten Austausch mit Copilot erhalten bleibt. Standard sind 548 Tage, also die 18 Monate, die Google Aktivitäten in Gemini-Apps ohne abweichende Auswahl speichert.",
    },
    "copilot.pendingChanges.ownRequests": {
      label: "Direkte Dokumentaufträge an die eigene Assistenz",
      description: "Im Gespräch direkt angeforderte Dokumentänderungen der eigenen Assistenz sofort mit einstufigem Rückgängigmachen speichern (direct) oder im Arbeitsbaum bestätigen lassen (pending). Untere Ebenen dürfen die Regel nur verschärfen.",
      options: { "pending": "Ausstehende Änderungen (Arbeitsbaum)", "direct": "Direkt ändern, in einem Schritt rückgängig machen" },
    },
    "copilot.pendingChanges.autonomous": {
      label: "Eigenständige Dokumentänderungen durch Agenten",
      description: "Eigenständige Änderungen persönlicher Dokumente durch Assistenz oder persönlichen Ablauf im Arbeitsbaum bestätigen (Standard pending) oder bei Erlaubnis direkt speichern (direct). Änderungen externer MCP-, OAuth- oder Browseragenten und in geteilten Ablagen gehen immer in den Arbeitsbaum. Unterhalb der Organisation darf die Regel nur strenger werden.",
      options: { "pending": "Ausstehende Änderungen (Arbeitsbaum)", "direct": "Direkt ändern, wenn die Regeln es erlauben" },
    },
    "copilot.pendingChanges.detailDeleteCells": {
      label: "Schwelle für die Detailprüfung gelöschter Zellen",
      description: "Löscht eine ausstehende Änderung mehr Tabellenzellen als dieser Wert (Standard 50), müssen vor der Bestätigung die Details geöffnet werden. Untere Ebenen dürfen diesen Schwellenwert nur senken.",
    },
    "copilot.pendingChanges.detailDeleteParagraphs": {
      label: "Schwelle für die Detailprüfung gelöschter Absätze",
      description: "Löscht eine ausstehende Änderung mehr Dokumentabsätze als dieser Wert (Standard 10), müssen vor der Bestätigung die Details geöffnet werden. Untere Ebenen dürfen diesen Schwellenwert nur senken.",
    },
    "copilot.personalSkills": {
      label: "Eigene Fähigkeiten",
      description: "Eigene Fähigkeiten für den Arbeitsbereichsagenten dürfen in Copilot und in Schritten „Fragen“ von Abläufen verwendet werden. Andernfalls bleiben sie ungenutzt in Drive. Von der Organisation veröffentlichte Fähigkeiten sind nicht betroffen.",
    },
    "copilot.agentAutonomy": {
      label: "Autonomie des Agenten",
      description: "Legt fest, wann der Agent nachfragt (WSA-011). Bei suggest schlägt er alles vor. Bei forMe erledigt er, was nur die eigene Person betrifft, und schlägt den Rest vor. Bei forMeAndOthers handelt er nach persönlichen Regeln auch gegenüber anderen. Jede Ebene kann die Wahl darunter begrenzen oder sperren. Ohne Auswahl gilt forMe.",
      options: { "suggest": "Vorschlagen", "forMe": "Für mich", "forMeAndOthers": "Für mich und andere nach meinen Regeln" },
    },
    "copilot.agentProactive": {
      label: "Proaktiver Agentenmodus",
      description: "Darf der persönliche Agent neben Antworten in Copilot auch nach Zeitplan und bei Ereignissen selbst tätig werden? Aktiv, sofern keine höhere Ebene dies deaktiviert.",
    },
    "copilot.agentMemory": {
      label: "Gedächtnis des Agenten",
      description: "Darf der persönliche Agent Notizen zu Arbeit und Vorlieben anlegen, die die betreffende Person lesen, korrigieren und löschen kann?",
    },
    "copilot.agentReadActions": {
      label: "Lesezugriff des Agenten",
      description: "Darf der persönliche Agent reine Lesefunktionen aufrufen? Sie können die Aktion erlauben, eine Rückfrage verlangen oder sie verbieten.",
      options: { "forbidden": "Verboten", "ask": "Zuerst fragen", "allowed": "Zulässig" },
    },
    "copilot.agentWriteActions": {
      label: "Änderungen durch den Agenten",
      description: "Darf der persönliche Agent Funktionen aufrufen, die den Arbeitsbereich ändern? Sie können die Aktion erlauben, eine Rückfrage verlangen oder sie verbieten.",
      options: { "forbidden": "Verboten", "ask": "Zuerst fragen", "allowed": "Zulässig" },
    },
    "copilot.agentDestructiveActions": {
      label: "Unwiderrufliche Agentenaktionen",
      description: "Bei unwiderruflichen Aktionen wie endgültigem Löschen fragt der persönliche Agent standardmäßig nach. Sie können diese Aktionen auch verbieten.",
      options: { "forbidden": "Verboten", "ask": "Zuerst fragen", "allowed": "Zulässig" },
    },
    "copilot.agentOutsideMail": {
      label: "Externer Mailversand durch den Agenten",
      description: "Darf der persönliche Agent E-Mails aus der Organisation heraus senden? Sie können die Aktion erlauben, eine Rückfrage verlangen oder sie verbieten.",
      options: { "forbidden": "Verboten", "ask": "Zuerst fragen", "allowed": "Zulässig" },
    },
    "copilot.agentSpeaksChat": {
      label: "Agent – Stellvertretend im Chat schreiben",
      description: "Berechtigung des persönlichen Agenten „Stellvertretend im Chat schreiben“. Sie können die Aktion erlauben, eine Rückfrage verlangen oder sie verbieten. Bei „Für mich“ schlägt der Agent Aktionen, die andere betreffen, weiterhin nur vor.",
      options: { "forbidden": "Verboten", "ask": "Zuerst fragen", "allowed": "Zulässig" },
    },
    "copilot.agentSpeaksMail": {
      label: "Agent – Stellvertretend E-Mails schreiben",
      description: "Berechtigung des persönlichen Agenten „Stellvertretend E-Mails schreiben“. Sie können die Aktion erlauben, eine Rückfrage verlangen oder sie verbieten. Bei „Für mich“ schlägt der Agent Aktionen, die andere betreffen, weiterhin nur vor.",
      options: { "forbidden": "Verboten", "ask": "Zuerst fragen", "allowed": "Zulässig" },
    },
    "copilot.agentSpeaksInvitations": {
      label: "Agent – Stellvertretend Einladungen senden",
      description: "Berechtigung des persönlichen Agenten „Stellvertretend Einladungen senden“. Sie können die Aktion erlauben, eine Rückfrage verlangen oder sie verbieten. Bei „Für mich“ schlägt der Agent Aktionen, die andere betreffen, weiterhin nur vor.",
      options: { "forbidden": "Verboten", "ask": "Zuerst fragen", "allowed": "Zulässig" },
    },
    "copilot.agentSpeaksComments": {
      label: "Agent – Stellvertretend kommentieren",
      description: "Berechtigung des persönlichen Agenten „Stellvertretend kommentieren“. Sie können die Aktion erlauben, eine Rückfrage verlangen oder sie verbieten. Bei „Für mich“ schlägt der Agent Aktionen, die andere betreffen, weiterhin nur vor.",
      options: { "forbidden": "Verboten", "ask": "Zuerst fragen", "allowed": "Zulässig" },
    },
    "copilot.agentAppDrive": {
      label: "Agentenzugriff auf „Drive“",
      description: "Wählen Sie für „Drive“ zwischen keinem Zugriff, Lesezugriff und Bearbeitung. Der persönliche Agent hat höchstens die Rechte der zugehörigen Person.",
      options: { "off": "Aus", "read": "Schreibgeschützt", "change": "Änderungen erlaubt" },
    },
    "copilot.agentAppOffice": {
      label: "Agentenzugriff auf „Dokumente, Tabellen und Präsentationen“",
      description: "Wählen Sie für „Dokumente, Tabellen und Präsentationen“ zwischen keinem Zugriff, Lesezugriff und Bearbeitung. Der persönliche Agent hat höchstens die Rechte der zugehörigen Person.",
      options: { "off": "Aus", "read": "Schreibgeschützt", "change": "Änderungen erlaubt" },
    },
    "copilot.agentAppChat": {
      label: "Agentenzugriff auf „Chat“",
      description: "Wählen Sie für „Chat“ zwischen keinem Zugriff, Lesezugriff und Bearbeitung. Der persönliche Agent hat höchstens die Rechte der zugehörigen Person.",
      options: { "off": "Aus", "read": "Schreibgeschützt", "change": "Änderungen erlaubt" },
    },
    "copilot.agentAppMail": {
      label: "Agentenzugriff auf „E-Mail“",
      description: "Wählen Sie für „E-Mail“ zwischen keinem Zugriff, Lesezugriff und Bearbeitung. Der persönliche Agent hat höchstens die Rechte der zugehörigen Person.",
      options: { "off": "Aus", "read": "Schreibgeschützt", "change": "Änderungen erlaubt" },
    },
    "copilot.agentAppCalendar": {
      label: "Agentenzugriff auf „Kalender“",
      description: "Wählen Sie für „Kalender“ zwischen keinem Zugriff, Lesezugriff und Bearbeitung. Der persönliche Agent hat höchstens die Rechte der zugehörigen Person.",
      options: { "off": "Aus", "read": "Schreibgeschützt", "change": "Änderungen erlaubt" },
    },
    "copilot.agentAppContacts": {
      label: "Agentenzugriff auf „Kontakte“",
      description: "Wählen Sie für „Kontakte“ zwischen keinem Zugriff, Lesezugriff und Bearbeitung. Der persönliche Agent hat höchstens die Rechte der zugehörigen Person.",
      options: { "off": "Aus", "read": "Schreibgeschützt", "change": "Änderungen erlaubt" },
    },
    "copilot.agentAppMeet": {
      label: "Agentenzugriff auf „Meet“",
      description: "Wählen Sie für „Meet“ zwischen keinem Zugriff, Lesezugriff und Bearbeitung. Der persönliche Agent hat höchstens die Rechte der zugehörigen Person.",
      options: { "off": "Aus", "read": "Schreibgeschützt", "change": "Änderungen erlaubt" },
    },
    "copilot.agentAppSites": {
      label: "Agentenzugriff auf „Websites“",
      description: "Wählen Sie für „Websites“ zwischen keinem Zugriff, Lesezugriff und Bearbeitung. Der persönliche Agent hat höchstens die Rechte der zugehörigen Person.",
      options: { "off": "Aus", "read": "Schreibgeschützt", "change": "Änderungen erlaubt" },
    },
    "copilot.agentAppAutomation": {
      label: "Agentenzugriff auf „Abläufe“",
      description: "Wählen Sie für „Abläufe“ zwischen keinem Zugriff, Lesezugriff und Bearbeitung. Der persönliche Agent hat höchstens die Rechte der zugehörigen Person.",
      options: { "off": "Aus", "read": "Schreibgeschützt", "change": "Änderungen erlaubt" },
    },
    "copilot.agentAppKnowledge": {
      label: "Agentenzugriff auf „Wissen“",
      description: "Wählen Sie für „Wissen“ zwischen keinem Zugriff, Lesezugriff und Bearbeitung. Der persönliche Agent hat höchstens die Rechte der zugehörigen Person.",
      options: { "off": "Aus", "read": "Schreibgeschützt", "change": "Änderungen erlaubt" },
    },
    "copilot.agentAppMedia": {
      label: "Agentenzugriff auf „Bilder und Videos“",
      description: "Wählen Sie für „Bilder und Videos“ zwischen keinem Zugriff, Lesezugriff und Bearbeitung. Der persönliche Agent hat höchstens die Rechte der zugehörigen Person.",
      options: { "off": "Aus", "read": "Schreibgeschützt", "change": "Änderungen erlaubt" },
    },
    "copilot.agentHosts": {
      label: "Besprechungsleitung durch Agenten",
      description: "Erlaubt, dem persönlichen Agenten die Leitung eigener Besprechungen zu übertragen. Deaktiviert eine höhere Ebene dies, ist die Zuweisung gesperrt und diese Regel wird angezeigt. Sonst ist sie aktiv.",
    },
    "copilot.agentAttends": {
      label: "Stellvertretende Teilnahme an Besprechungen",
      description: "Darf der persönliche Agent bei Abwesenheit stellvertretend an einer Besprechung teilnehmen? Aktiv, sofern keine höhere Ebene dies deaktiviert.",
    },
    "copilot.agentManagesSpaces": {
      label: "Bereichsverwaltung durch Agenten",
      description: "Darf ein persönlicher Agent einen Bereich im Chat verwalten? Aktiv, sofern keine höhere Ebene dies deaktiviert.",
    },
    "copilot.agentNames": {
      label: "Namensvorschläge für Agenten",
      description: "Diese Vorschläge für neue Agenten ersetzen die Sprachlisten des Arbeitsbereichs. Namen von Mitgliedern werden nie vorgeschlagen.",
    },
    "copilot.agentDailyBudget": {
      label: "Tagesbudget des Agenten (Modellaufrufe)",
      description: "Tägliche eigenständige Modellaufrufe in der Zeitzone der Person. Ist das Budget aufgebraucht, pausiert der Agent bis zum nächsten Tag, antwortet in Copilot aber weiter. Standard sind 250, angelehnt an das Tageskontingent für Gemini 2.5 Flash in der kostenlosen Gemini API von Google.",
    },
    "copilot.prepareMyMeetings": {
      label: "Meine Besprechungen vorbereiten",
      description: "Erstellt 30 Minuten vor einer Besprechung, die Sie organisieren oder an der Sie teilnehmen, ein privates Dokument mit Quellen.",
    },
    "copilot.lightMeetingPreparation": {
      label: "Kurze Besprechungsvorschau anzeigen",
      description: "Zeigt vor der Besprechung bis zu drei Punkte mit Quellen im privaten Chat. Ein bearbeitbares Vorbereitungsdokument entsteht nur auf Anfrage.",
    },
    "copilot.allowMeetingPreparation": {
      label: "Persönliche Besprechungsvorbereitung erlauben",
      description: "Beschäftigte können für Besprechungen im eigenen Kalender private Vorbereitungsdokumente aktivieren.",
    },
    "copilot.agentApprovalFlows": {
      label: "Freigaben durch meinen Agenten",
      description: "Geben Sie die IDs der Abläufe an, in denen Ihr Agent Ihnen zugewiesene Freigaben übernimmt, oder * für alle. Die Antwort nennt den Agenten. Die Organisationsregeln gelten weiterhin.",
    },
  },
  "es-ES": {
    "copilot.agentExternalActions": {
      label: "Acciones del agente fuera del espacio de trabajo",
      description: "Limita lo que puede hacer el agente fuera del espacio de trabajo. Puedes permitir la acción, exigir confirmación previa o prohibirla.",
      options: { "forbidden": "Prohibido", "ask": "Preguntar antes", "allowed": "Permitido" },
    },
    "copilot.agentSubmitForms": {
      label: "Envío de formularios por el agente",
      description: "Por defecto, el agente personal muestra la respuesta y pide confirmación antes de enviar el formulario en nombre de la persona. También puedes permitir o prohibir el envío.",
      options: { "forbidden": "Prohibido", "ask": "Preguntar antes", "allowed": "Permitido" },
    },
    "copilot.agentHearsMeetings": {
      label: "Escucha de reuniones por agentes (regla)",
      description: "Permite al agente designado escuchar una llamada en directo. Se activa salvo que un nivel superior lo desactive.",
    },
    "copilot.agentHearsWithGuests": {
      label: "Escucha de reuniones con invitados por agentes (regla)",
      description: "Permite al agente designado escuchar la llamada en directo con invitados. Si se desactiva, no puede escuchar si hay invitados y deja de hacerlo al unirse uno.",
    },
    "copilot.agentHostAdmit": {
      label: "Agente anfitrión · Admitir participantes de la sala de espera",
      description: "Permiso máximo del agente para «Admitir participantes de la sala de espera». Prohibir, preguntar primero al anfitrión o permitir con su autorización.",
      options: { "never": "Nunca", "ask": "Preguntar antes", "free": "Permitido si el anfitrión lo autoriza" },
    },
    "copilot.agentHostAgenda": {
      label: "Agente anfitrión · Gestionar la agenda y las notas",
      description: "Permiso máximo del agente para «Avanzar en la agenda, aplazar temas y registrar decisiones y cuestiones pendientes». Prohibir, preguntar primero al anfitrión o permitir con su autorización.",
      options: { "never": "Nunca", "ask": "Preguntar antes", "free": "Permitido si el anfitrión lo autoriza" },
    },
    "copilot.agentHostEndCall": {
      label: "Agente anfitrión · Finalizar la llamada para todos",
      description: "Permiso máximo del agente para «Finalizar la llamada para todos». Prohibir, preguntar primero al anfitrión o permitir con su autorización.",
      options: { "never": "Nunca", "ask": "Preguntar antes", "free": "Permitido si el anfitrión lo autoriza" },
    },
    "copilot.agentHostLock": {
      label: "Agente anfitrión · Bloquear la reunión o cambiar los permisos de transmisión",
      description: "Permiso máximo del agente para «Bloquear la reunión o cambiar los permisos de transmisión». Prohibir, preguntar primero al anfitrión o permitir con su autorización.",
      options: { "never": "Nunca", "ask": "Preguntar antes", "free": "Permitido si el anfitrión lo autoriza" },
    },
    "copilot.agentHostMessage": {
      label: "Agente anfitrión · Hablar y escribir en el chat de la llamada",
      description: "Permiso máximo del agente para «Hablar y escribir en el chat de la llamada». Prohibir, preguntar primero al anfitrión o permitir con su autorización.",
      options: { "never": "Nunca", "ask": "Preguntar antes", "free": "Permitido si el anfitrión lo autoriza" },
    },
    "copilot.agentHostMute": {
      label: "Agente anfitrión · Silenciar participantes y bajar manos levantadas",
      description: "Permiso máximo del agente para «Silenciar participantes y bajar manos levantadas». Prohibir, preguntar primero al anfitrión o permitir con su autorización.",
      options: { "never": "Nunca", "ask": "Preguntar antes", "free": "Permitido si el anfitrión lo autoriza" },
    },
    "copilot.agentHostRecord": {
      label: "Agente anfitrión · Iniciar o detener la grabación de la reunión",
      description: "Permiso máximo del agente para «Iniciar o detener la grabación de la reunión». Prohibir, preguntar primero al anfitrión o permitir con su autorización.",
      options: { "never": "Nunca", "ask": "Preguntar antes", "free": "Permitido si el anfitrión lo autoriza" },
    },
    "copilot.agentHostRemoveParticipant": {
      label: "Agente anfitrión · Quitar participantes de la llamada",
      description: "Permiso máximo del agente para «Quitar participantes de la llamada». Prohibir, preguntar primero al anfitrión o permitir con su autorización.",
      options: { "never": "Nunca", "ask": "Preguntar antes", "free": "Permitido si el anfitrión lo autoriza" },
    },
    "copilot.agentOrganizationAgentSpaces": {
      label: "Agentes de la organización en espacios",
      description: "Permite al administrador designar un agente de la organización asignado al espacio. Si se desactiva, solo se pueden designar agentes personales.",
    },
    "copilot.agentSpaceAdmit": {
      label: "Agente del espacio · Aceptar solicitudes de acceso y proponer miembros",
      description: "Permiso máximo del agente para «Aceptar solicitudes o proponer miembros conforme a las reglas de admisión del espacio». Prohibir, preguntar primero a un administrador o permitir con su autorización.",
      options: { "never": "Nunca", "ask": "Preguntar antes", "free": "Permitido si lo autoriza un administrador" },
    },
    "copilot.agentSpaceAnswer": {
      label: "Agente del espacio · Responder preguntas y dar la bienvenida a nuevos miembros",
      description: "Permiso máximo del agente para «Responder preguntas y dar la bienvenida a nuevos miembros». Prohibir, preguntar primero a un administrador o permitir con su autorización.",
      options: { "never": "Nunca", "ask": "Preguntar antes", "free": "Permitido si lo autoriza un administrador" },
    },
    "copilot.agentSpaceDecisionLog": {
      label: "Agente del espacio · Anotar decisiones en el registro del espacio",
      description: "Permiso máximo del agente para «Anotar decisiones en el registro del espacio». Prohibir, preguntar primero a un administrador o permitir con su autorización.",
      options: { "never": "Nunca", "ask": "Preguntar antes", "free": "Permitido si lo autoriza un administrador" },
    },
    "copilot.agentSpaceManagedMode": {
      label: "Modo gestionado de agentes del espacio",
      description: "Permite que los administradores activen el modo gestionado para que el agente del espacio actúe sin menciones. Si se desactiva, solo responde a menciones.",
    },
    "copilot.agentSpacePin": {
      label: "Agente del espacio · Fijar y desfijar mensajes",
      description: "Permiso máximo del agente para «Fijar y desfijar mensajes». Prohibir, preguntar primero a un administrador o permitir con su autorización.",
      options: { "never": "Nunca", "ask": "Preguntar antes", "free": "Permitido si lo autoriza un administrador" },
    },
    "copilot.agentSpaceSummaries": {
      label: "Agente del espacio · Publicar resúmenes del espacio y conclusiones de hilos",
      description: "Permiso máximo del agente para «Publicar resúmenes del espacio y conclusiones de hilos». Prohibir, preguntar primero a un administrador o permitir con su autorización.",
      options: { "never": "Nunca", "ask": "Preguntar antes", "free": "Permitido si lo autoriza un administrador" },
    },
    "copilot.agentSpaceTodos": {
      label: "Agente del espacio · Proponer tareas personales y publicar recordatorios",
      description: "Permiso máximo del agente para «Proponer tareas personales y publicar recordatorios». Prohibir, preguntar primero a un administrador o permitir con su autorización.",
      options: { "never": "Nunca", "ask": "Preguntar antes", "free": "Permitido si lo autoriza un administrador" },
    },
    "copilot.agentWakeConcurrency": {
      label: "Activaciones proactivas simultáneas por organización",
      description: "Máximo de activaciones proactivas simultáneas de la organización en la cola copilot.agents (4 por defecto, hasta 64). Auméntalo si los equipos usan intervalos de 1 minuto.",
    },
    "copilot.agentWakeMinMinutes": {
      label: "Intervalo mínimo de activación permitido (minutos)",
      description: "Intervalo mínimo entre comprobaciones proactivas (1 a 1440 minutos, 10 por defecto). Los niveles inferiores solo pueden aumentar este mínimo. Fíjalo en la organización, por ejemplo en 1, para permitir a departamentos, grupos y personas reducir el intervalo hasta ese límite.",
    },
    "copilot.agentWakeMinutes": {
      label: "Intervalo de comprobación del agente (minutos)",
      description: "Intervalo entre comprobaciones en horario laboral (1 a 1440 minutos, 10 por defecto). Los niveles inferiores solo pueden reducir la frecuencia salvo autorización superior.",
    },
    "copilot.agentWakeSchedule": {
      label: "Comprobaciones programadas del agente",
      description: "Frecuencia con que los agentes personales buscan trabajo durante el horario de cada empleado. Los eventos relevantes del espacio también pueden activarlos.",
    },
    "copilot.callBargeInMs": {
      label: "Duración de voz para interrumpir al agente (ms)",
      description: "Tiempo que debe durar la voz de alguien para interrumpir al agente anfitrión y evitar cortes por ruidos breves.",
    },
    "copilot.callSpeakingShare": {
      label: "Porcentaje máximo de intervención del agente (%)",
      description: "Porcentaje máximo del tiempo de palabra del agente anfitrión fuera de las presentaciones.",
    },
    "copilot.callTurnPauseMs": {
      label: "Pausa antes de hablar en la llamada (ms)",
      description: "Milisegundos que espera el agente anfitrión para hablar cuando alguien deja de hacerlo.",
    },
    "copilot.callUnpromptedCooldownSeconds": {
      label: "Intervalo entre intervenciones espontáneas del agente anfitrión (segundos)",
      description: "Segundos mínimos entre dos intervenciones espontáneas del agente anfitrión en una llamada (AGH-032).",
    },
    "copilot.callUnpromptedPerHour": {
      label: "Intervenciones espontáneas del agente anfitrión por hora",
      description: "Máximo de intervenciones espontáneas del agente anfitrión por hora en una misma llamada (AGH-032). Sigue respondiendo a preguntas directas.",
    },
    "copilot.maxTurns": {
      label: "Llamadas al modelo por respuesta",
      description: "Máximo de llamadas al modelo que puede hacer Copilot para responder a una petición. Tras cada llamada ejecuta las herramientas solicitadas. El valor predeterminado es 10, como max_turns de OpenAI Agents SDK. La organización puede reducirlo.",
    },
    "copilot.meetingRecaps": {
      label: "Resúmenes de reuniones a las que faltaste",
      description: "Si faltaste a una reunión a la que te invitaron y puedes leer el acta, tu agente del espacio de trabajo te envía un resumen privado cuando está lista.",
    },
    "copilot.policy": {
      label: "Política de la organización para el asistente",
      description: "Todos los asistentes de la organización dan prioridad a estas instrucciones sobre confidencialidad y tratamiento de datos de clientes. Ningún archivo agent.md personal puede cambiarlas. No conceden acceso.",
    },
    "copilot.profile": {
      label: "Instrucciones",
      description: "Instrucciones del asistente en Markdown que forman el cuerpo de agent.md. Indican a quién ayuda, cómo trabaja y sus preferencias. No conceden acceso ni habilitan herramientas.",
    },
    "copilot.profile.language": {
      label: "Idioma de las respuestas",
      description: "Etiqueta del idioma de respuesta, como en-US o zh-CN. Si se deja en blanco, responde en el idioma de la pregunta.",
    },
    "copilot.profile.name": {
      label: "Nombre del asistente",
      description: "Nombre con el que se presenta el asistente. Se usa el definido por la organización salvo que cada persona lo cambie, si no está bloqueado.",
    },
    "copilot.profile.style": {
      label: "Estilo",
      description: "Estilo de escritura del asistente, equilibrado, conciso, detallado, cercano o formal.",
      options: { "balanced": "Equilibrado", "concise": "Conciso", "detailed": "Detallado", "friendly": "Cercano", "formal": "Formal" },
    },
    "copilot.readAloud": {
      label: "Leer en voz alta las respuestas de Copilot",
      description: "Lee cada respuesta nueva de Copilot al recibirla con el modelo de voz de la organización o la voz del dispositivo si se permiten motores locales. Cada persona debe activarlo. El botón bajo una respuesta siempre permite escucharla.",
    },
    "copilot.retentionDays": {
      label: "Conservación de conversaciones (días)",
      description: "Tiempo que se conserva la conversación tras el último intercambio con Copilot. Por defecto son 548 días, los 18 meses que Google guarda la actividad de las aplicaciones de Gemini salvo que se elija otro plazo.",
    },
    "copilot.pendingChanges.ownRequests": {
      label: "Cambios de documentos solicitados a mi asistente personal",
      description: "Los cambios pedidos directamente a tu asistente en una conversación se guardan con opción de deshacer en un paso (direct) o pasan a un árbol de trabajo para confirmar (pending). Los niveles inferiores solo pueden restringir más.",
      options: { "pending": "Cambios pendientes (árbol de trabajo)", "direct": "Editar directamente y deshacer en un paso" },
    },
    "copilot.pendingChanges.autonomous": {
      label: "Ediciones autónomas de documentos por el agente",
      description: "Las ediciones autónomas de documentos personales del asistente o un flujo personal pasan al árbol de trabajo para confirmar (pending por defecto) o se guardan si las reglas lo permiten (direct). Los agentes externos de MCP, OAuth o navegador y los cambios en unidades compartidas siempre pasan al árbol. Los niveles inferiores a la organización solo pueden restringir más.",
      options: { "pending": "Cambios pendientes (árbol de trabajo)", "direct": "Editar directamente si las reglas lo permiten" },
    },
    "copilot.pendingChanges.detailDeleteCells": {
      label: "Umbral de celdas eliminadas para revisar detalles",
      description: "Si un cambio pendiente elimina más celdas de la hoja de cálculo que este valor (50 por defecto), hay que abrir los detalles antes de confirmar. Los niveles inferiores solo pueden reducir este umbral.",
    },
    "copilot.pendingChanges.detailDeleteParagraphs": {
      label: "Umbral de párrafos eliminados para revisar detalles",
      description: "Si un cambio pendiente elimina más párrafos del documento que este valor (10 por defecto), hay que abrir los detalles antes de confirmar. Los niveles inferiores solo pueden reducir este umbral.",
    },
    "copilot.personalSkills": {
      label: "Habilidades personales",
      description: "Permite usar las habilidades creadas para el agente del espacio de trabajo en Copilot y en los pasos «Preguntar» de los flujos. Si se desactiva, quedan en Drive sin usarse. No afecta a las publicadas por la organización.",
    },
    "copilot.agentAutonomy": {
      label: "Autonomía del agente",
      description: "Define cuándo debe preguntar el agente (WSA-011). Con suggest solo propone. Con forMe ejecuta lo que afecta únicamente a la persona y propone el resto. Con forMeAndOthers también actúa sobre otras personas según las reglas personales. Cada nivel puede limitar o fijar la elección de los inferiores. El valor predeterminado es forMe.",
      options: { "suggest": "Sugerir", "forMe": "Para mí", "forMeAndOthers": "Para mí y otros según mis reglas" },
    },
    "copilot.agentProactive": {
      label: "Modo proactivo del agente",
      description: "Permite que el agente personal actúe por su cuenta según una programación o ante eventos, además de responder en Copilot. Se activa salvo que un nivel superior lo desactive.",
    },
    "copilot.agentMemory": {
      label: "Memoria del agente",
      description: "Permite al agente tomar notas sobre el trabajo y las preferencias de la persona, que puede leerlas, corregirlas y borrarlas.",
    },
    "copilot.agentReadActions": {
      label: "Lectura por el agente",
      description: "¿Puede el agente personal usar funciones de solo lectura? Puedes permitir la acción, exigir confirmación previa o prohibirla.",
      options: { "forbidden": "Prohibido", "ask": "Preguntar antes", "allowed": "Permitido" },
    },
    "copilot.agentWriteActions": {
      label: "Cambios del agente",
      description: "¿Puede el agente personal usar funciones que modifican el espacio de trabajo? Puedes permitir la acción, exigir confirmación previa o prohibirla.",
      options: { "forbidden": "Prohibido", "ask": "Preguntar antes", "allowed": "Permitido" },
    },
    "copilot.agentDestructiveActions": {
      label: "Acciones irreversibles del agente",
      description: "El agente personal pide confirmación de forma predeterminada para acciones irreversibles, como eliminar definitivamente. También puedes prohibirlas.",
      options: { "forbidden": "Prohibido", "ask": "Preguntar antes", "allowed": "Permitido" },
    },
    "copilot.agentOutsideMail": {
      label: "Correos del agente a destinatarios externos",
      description: "¿Puede el agente personal enviar correos fuera de la organización? Puedes permitir la acción, exigir confirmación previa o prohibirla.",
      options: { "forbidden": "Prohibido", "ask": "Preguntar antes", "allowed": "Permitido" },
    },
    "copilot.agentSpeaksChat": {
      label: "Agente · Escribir en Chat en nombre de la persona",
      description: "Permiso del agente personal «Escribir en Chat en nombre de la persona». Puedes permitir la acción, exigir confirmación previa o prohibirla. Con «Para mí», las acciones que afectan a otras personas solo se proponen.",
      options: { "forbidden": "Prohibido", "ask": "Preguntar antes", "allowed": "Permitido" },
    },
    "copilot.agentSpeaksMail": {
      label: "Agente · Enviar correos en nombre de la persona",
      description: "Permiso del agente personal «Enviar correos en nombre de la persona». Puedes permitir la acción, exigir confirmación previa o prohibirla. Con «Para mí», las acciones que afectan a otras personas solo se proponen.",
      options: { "forbidden": "Prohibido", "ask": "Preguntar antes", "allowed": "Permitido" },
    },
    "copilot.agentSpeaksInvitations": {
      label: "Agente · Enviar invitaciones en nombre de la persona",
      description: "Permiso del agente personal «Enviar invitaciones en nombre de la persona». Puedes permitir la acción, exigir confirmación previa o prohibirla. Con «Para mí», las acciones que afectan a otras personas solo se proponen.",
      options: { "forbidden": "Prohibido", "ask": "Preguntar antes", "allowed": "Permitido" },
    },
    "copilot.agentSpeaksComments": {
      label: "Agente · Comentar en nombre de la persona",
      description: "Permiso del agente personal «Comentar en nombre de la persona». Puedes permitir la acción, exigir confirmación previa o prohibirla. Con «Para mí», las acciones que afectan a otras personas solo se proponen.",
      options: { "forbidden": "Prohibido", "ask": "Preguntar antes", "allowed": "Permitido" },
    },
    "copilot.agentAppDrive": {
      label: "Acceso del agente a «Drive»",
      description: "Elige el acceso del agente personal a «Drive» (sin acceso, solo lectura o edición). Nunca supera los permisos de la persona.",
      options: { "off": "Desactivado", "read": "Solo lectura", "change": "Puede modificar" },
    },
    "copilot.agentAppOffice": {
      label: "Acceso del agente a «Documentos, hojas de cálculo y presentaciones»",
      description: "Elige el acceso del agente personal a «Documentos, hojas de cálculo y presentaciones» (sin acceso, solo lectura o edición). Nunca supera los permisos de la persona.",
      options: { "off": "Desactivado", "read": "Solo lectura", "change": "Puede modificar" },
    },
    "copilot.agentAppChat": {
      label: "Acceso del agente a «Chat»",
      description: "Elige el acceso del agente personal a «Chat» (sin acceso, solo lectura o edición). Nunca supera los permisos de la persona.",
      options: { "off": "Desactivado", "read": "Solo lectura", "change": "Puede modificar" },
    },
    "copilot.agentAppMail": {
      label: "Acceso del agente a «Correo»",
      description: "Elige el acceso del agente personal a «Correo» (sin acceso, solo lectura o edición). Nunca supera los permisos de la persona.",
      options: { "off": "Desactivado", "read": "Solo lectura", "change": "Puede modificar" },
    },
    "copilot.agentAppCalendar": {
      label: "Acceso del agente a «Calendario»",
      description: "Elige el acceso del agente personal a «Calendario» (sin acceso, solo lectura o edición). Nunca supera los permisos de la persona.",
      options: { "off": "Desactivado", "read": "Solo lectura", "change": "Puede modificar" },
    },
    "copilot.agentAppContacts": {
      label: "Acceso del agente a «Contactos»",
      description: "Elige el acceso del agente personal a «Contactos» (sin acceso, solo lectura o edición). Nunca supera los permisos de la persona.",
      options: { "off": "Desactivado", "read": "Solo lectura", "change": "Puede modificar" },
    },
    "copilot.agentAppMeet": {
      label: "Acceso del agente a «Meet»",
      description: "Elige el acceso del agente personal a «Meet» (sin acceso, solo lectura o edición). Nunca supera los permisos de la persona.",
      options: { "off": "Desactivado", "read": "Solo lectura", "change": "Puede modificar" },
    },
    "copilot.agentAppSites": {
      label: "Acceso del agente a «Sitios»",
      description: "Elige el acceso del agente personal a «Sitios» (sin acceso, solo lectura o edición). Nunca supera los permisos de la persona.",
      options: { "off": "Desactivado", "read": "Solo lectura", "change": "Puede modificar" },
    },
    "copilot.agentAppAutomation": {
      label: "Acceso del agente a «Flujos»",
      description: "Elige el acceso del agente personal a «Flujos» (sin acceso, solo lectura o edición). Nunca supera los permisos de la persona.",
      options: { "off": "Desactivado", "read": "Solo lectura", "change": "Puede modificar" },
    },
    "copilot.agentAppKnowledge": {
      label: "Acceso del agente a «Conocimiento»",
      description: "Elige el acceso del agente personal a «Conocimiento» (sin acceso, solo lectura o edición). Nunca supera los permisos de la persona.",
      options: { "off": "Desactivado", "read": "Solo lectura", "change": "Puede modificar" },
    },
    "copilot.agentAppMedia": {
      label: "Acceso del agente a «Imágenes y vídeos»",
      description: "Elige el acceso del agente personal a «Imágenes y vídeos» (sin acceso, solo lectura o edición). Nunca supera los permisos de la persona.",
      options: { "off": "Desactivado", "read": "Solo lectura", "change": "Puede modificar" },
    },
    "copilot.agentHosts": {
      label: "Reuniones dirigidas por agentes",
      description: "Permite designar al agente personal para dirigir una reunión propia. Está activado salvo que un nivel superior lo desactive. En ese caso se inhabilita la designación y se muestra esta regla.",
    },
    "copilot.agentAttends": {
      label: "Asistencia del agente en caso de ausencia",
      description: "Permite al agente personal asistir a una reunión en lugar de la persona ausente. Se activa salvo que un nivel superior lo desactive.",
    },
    "copilot.agentManagesSpaces": {
      label: "Gestión de espacios por agentes",
      description: "Permite asignar a un agente personal la gestión de un espacio de Chat. Se activa salvo que un nivel superior lo desactive.",
    },
    "copilot.agentNames": {
      label: "Nombres sugeridos para agentes",
      description: "Esta lista de nombres para agentes nuevos sustituye a las listas por idioma del espacio de trabajo. Nunca se proponen nombres de miembros.",
    },
    "copilot.agentDailyBudget": {
      label: "Presupuesto diario del agente (llamadas al modelo)",
      description: "Límite diario de llamadas autónomas al modelo en la zona horaria de la persona. Al agotarse, el agente espera al día siguiente pero sigue respondiendo en Copilot. Por defecto son 250, según la cuota diaria de Gemini 2.5 Flash en el nivel gratuito de Gemini API de Google.",
    },
    "copilot.prepareMyMeetings": {
      label: "Preparar mis reuniones",
      description: "Prepara un documento privado con fuentes 30 minutos antes de una reunión que organices o a la que asistas.",
    },
    "copilot.lightMeetingPreparation": {
      label: "Mostrar una vista previa breve de la reunión",
      description: "Muestra hasta tres puntos con fuentes en un chat privado antes de la reunión. Solo crea el documento de preparación editable si lo solicitas.",
    },
    "copilot.allowMeetingPreparation": {
      label: "Permitir la preparación personal de reuniones",
      description: "Permite al personal activar documentos privados de preparación para las reuniones de su calendario.",
    },
    "copilot.agentApprovalFlows": {
      label: "Aprobaciones que delego en mi agente",
      description: "Indica los ID de los flujos donde tu agente aprobará los pasos que te correspondan, o * para todos. La respuesta indica que aprobó el agente. Siguen vigentes las reglas de tu organización.",
    },
  },
  "ca-ES": {
    "copilot.agentExternalActions": {
      label: "Accions de l’agent fora de l’espai de treball",
      description: "Limita què pot fer l’agent fora de l’espai de treball. Pots permetre l’acció, exigir confirmació prèvia o prohibir-la.",
      options: { "forbidden": "Prohibit", "ask": "Pregunta abans", "allowed": "Permès" },
    },
    "copilot.agentSubmitForms": {
      label: "Enviament de formularis per part de l’agent",
      description: "Per defecte, l’agent personal mostra la resposta i demana confirmació abans d’enviar el formulari en nom de la persona. També pots permetre o prohibir l’enviament.",
      options: { "forbidden": "Prohibit", "ask": "Pregunta abans", "allowed": "Permès" },
    },
    "copilot.agentHearsMeetings": {
      label: "Escolta de reunions per agents (regla)",
      description: "Permet a l’agent designat escoltar una trucada en directe. S’activa tret que un nivell superior ho desactivi.",
    },
    "copilot.agentHearsWithGuests": {
      label: "Escolta de reunions amb convidats per agents (regla)",
      description: "Permet a l’agent designat escoltar la trucada en directe amb convidats. Si es desactiva, no pot escoltar si hi ha convidats i deixa de fer-ho quan se n’hi uneix un.",
    },
    "copilot.agentHostAdmit": {
      label: "Agent amfitrió · Admetre participants de la sala d’espera",
      description: "Permís màxim de l’agent per a «Admetre participants de la sala d’espera». Prohibeix, pregunta primer a l’amfitrió o permet amb la seva autorització.",
      options: { "never": "Mai", "ask": "Pregunta abans", "free": "Permès si l’amfitrió ho autoritza" },
    },
    "copilot.agentHostAgenda": {
      label: "Agent amfitrió · Gestionar l’ordre del dia i les notes",
      description: "Permís màxim de l’agent per a «Avançar en l’ordre del dia, ajornar temes i registrar decisions i qüestions pendents». Prohibeix, pregunta primer a l’amfitrió o permet amb la seva autorització.",
      options: { "never": "Mai", "ask": "Pregunta abans", "free": "Permès si l’amfitrió ho autoritza" },
    },
    "copilot.agentHostEndCall": {
      label: "Agent amfitrió · Finalitzar la trucada per a tothom",
      description: "Permís màxim de l’agent per a «Finalitzar la trucada per a tothom». Prohibeix, pregunta primer a l’amfitrió o permet amb la seva autorització.",
      options: { "never": "Mai", "ask": "Pregunta abans", "free": "Permès si l’amfitrió ho autoritza" },
    },
    "copilot.agentHostLock": {
      label: "Agent amfitrió · Bloquejar la reunió o canviar els permisos d’emissió",
      description: "Permís màxim de l’agent per a «Bloquejar la reunió o canviar els permisos d’emissió». Prohibeix, pregunta primer a l’amfitrió o permet amb la seva autorització.",
      options: { "never": "Mai", "ask": "Pregunta abans", "free": "Permès si l’amfitrió ho autoritza" },
    },
    "copilot.agentHostMessage": {
      label: "Agent amfitrió · Parlar i escriure al xat de la trucada",
      description: "Permís màxim de l’agent per a «Parlar i escriure al xat de la trucada». Prohibeix, pregunta primer a l’amfitrió o permet amb la seva autorització.",
      options: { "never": "Mai", "ask": "Pregunta abans", "free": "Permès si l’amfitrió ho autoritza" },
    },
    "copilot.agentHostMute": {
      label: "Agent amfitrió · Silenciar participants i abaixar mans alçades",
      description: "Permís màxim de l’agent per a «Silenciar participants i abaixar mans alçades». Prohibeix, pregunta primer a l’amfitrió o permet amb la seva autorització.",
      options: { "never": "Mai", "ask": "Pregunta abans", "free": "Permès si l’amfitrió ho autoritza" },
    },
    "copilot.agentHostRecord": {
      label: "Agent amfitrió · Iniciar o aturar la gravació de la reunió",
      description: "Permís màxim de l’agent per a «Iniciar o aturar la gravació de la reunió». Prohibeix, pregunta primer a l’amfitrió o permet amb la seva autorització.",
      options: { "never": "Mai", "ask": "Pregunta abans", "free": "Permès si l’amfitrió ho autoritza" },
    },
    "copilot.agentHostRemoveParticipant": {
      label: "Agent amfitrió · Treure participants de la trucada",
      description: "Permís màxim de l’agent per a «Treure participants de la trucada». Prohibeix, pregunta primer a l’amfitrió o permet amb la seva autorització.",
      options: { "never": "Mai", "ask": "Pregunta abans", "free": "Permès si l’amfitrió ho autoritza" },
    },
    "copilot.agentOrganizationAgentSpaces": {
      label: "Agents de l’organització en espais",
      description: "Permet a l’administrador designar un agent de l’organització assignat a l’espai. Si es desactiva, només es poden designar agents personals.",
    },
    "copilot.agentSpaceAdmit": {
      label: "Agent de l’espai · Acceptar sol·licituds d’accés i proposar membres",
      description: "Permís màxim de l’agent per a «Acceptar sol·licituds o proposar membres segons les normes d’admissió de l’espai». Prohibeix, pregunta primer a un administrador o permet amb la seva autorització.",
      options: { "never": "Mai", "ask": "Pregunta abans", "free": "Permès si ho autoritza un administrador" },
    },
    "copilot.agentSpaceAnswer": {
      label: "Agent de l’espai · Respondre preguntes i donar la benvinguda a nous membres",
      description: "Permís màxim de l’agent per a «Respondre preguntes i donar la benvinguda a nous membres». Prohibeix, pregunta primer a un administrador o permet amb la seva autorització.",
      options: { "never": "Mai", "ask": "Pregunta abans", "free": "Permès si ho autoritza un administrador" },
    },
    "copilot.agentSpaceDecisionLog": {
      label: "Agent de l’espai · Anotar decisions al registre de l’espai",
      description: "Permís màxim de l’agent per a «Anotar decisions al registre de l’espai». Prohibeix, pregunta primer a un administrador o permet amb la seva autorització.",
      options: { "never": "Mai", "ask": "Pregunta abans", "free": "Permès si ho autoritza un administrador" },
    },
    "copilot.agentSpaceManagedMode": {
      label: "Mode gestionat dels agents de l’espai",
      description: "Permet als administradors activar el mode gestionat perquè l’agent de l’espai actuï sense mencions. Si es desactiva, només respon a mencions.",
    },
    "copilot.agentSpacePin": {
      label: "Agent de l’espai · Fixar i desfixar missatges",
      description: "Permís màxim de l’agent per a «Fixar i desfixar missatges». Prohibeix, pregunta primer a un administrador o permet amb la seva autorització.",
      options: { "never": "Mai", "ask": "Pregunta abans", "free": "Permès si ho autoritza un administrador" },
    },
    "copilot.agentSpaceSummaries": {
      label: "Agent de l’espai · Publicar resums de l’espai i conclusions de fils",
      description: "Permís màxim de l’agent per a «Publicar resums de l’espai i conclusions de fils». Prohibeix, pregunta primer a un administrador o permet amb la seva autorització.",
      options: { "never": "Mai", "ask": "Pregunta abans", "free": "Permès si ho autoritza un administrador" },
    },
    "copilot.agentSpaceTodos": {
      label: "Agent de l’espai · Proposar tasques personals i publicar recordatoris",
      description: "Permís màxim de l’agent per a «Proposar tasques personals i publicar recordatoris». Prohibeix, pregunta primer a un administrador o permet amb la seva autorització.",
      options: { "never": "Mai", "ask": "Pregunta abans", "free": "Permès si ho autoritza un administrador" },
    },
    "copilot.agentWakeConcurrency": {
      label: "Activacions proactives simultànies per organització",
      description: "Màxim d’activacions proactives simultànies de l’organització a la cua copilot.agents (4 per defecte, fins a 64). Augmenta’l si els equips fan servir intervals d’1 minut.",
    },
    "copilot.agentWakeMinMinutes": {
      label: "Interval mínim d’activació permès (minuts)",
      description: "Interval mínim de comprovacions proactives (d’1 a 1440 minuts, 10 per defecte). Els nivells inferiors només poden augmentar aquest mínim. Fixa’l a l’organització, per exemple a 1, perquè departaments, grups i persones puguin escurçar l’interval fins al límit.",
    },
    "copilot.agentWakeMinutes": {
      label: "Interval de comprovació de l’agent (minuts)",
      description: "Interval entre comprovacions durant l’horari laboral (d’1 a 1440 minuts, 10 per defecte). Els nivells inferiors només poden reduir la freqüència si no tenen permís superior.",
    },
    "copilot.agentWakeSchedule": {
      label: "Comprovacions programades de l’agent",
      description: "Freqüència amb què els agents personals cerquen feina durant l’horari de cada empleat. Els esdeveniments rellevants de l’espai també els poden activar.",
    },
    "copilot.callBargeInMs": {
      label: "Durada de veu per interrompre l’agent (ms)",
      description: "Temps que ha de durar la veu d’algú per interrompre l’agent amfitrió i evitar talls per sorolls breus.",
    },
    "copilot.callSpeakingShare": {
      label: "Percentatge màxim de parla de l’agent (%)",
      description: "Percentatge màxim del temps de paraula de l’agent amfitrió fora de les presentacions.",
    },
    "copilot.callTurnPauseMs": {
      label: "Pausa abans de parlar a la trucada (ms)",
      description: "Mil·lisegons que espera l’agent amfitrió per parlar quan algú acaba de fer-ho.",
    },
    "copilot.callUnpromptedCooldownSeconds": {
      label: "Interval entre intervencions espontànies de l’agent amfitrió (segons)",
      description: "Segons mínims entre dues intervencions espontànies de l’agent amfitrió en una trucada (AGH-032).",
    },
    "copilot.callUnpromptedPerHour": {
      label: "Intervencions espontànies de l’agent amfitrió per hora",
      description: "Màxim d’intervencions espontànies de l’agent amfitrió per hora en una mateixa trucada (AGH-032). Continua responent a preguntes directes.",
    },
    "copilot.maxTurns": {
      label: "Crides al model per resposta",
      description: "Màxim de crides al model que pot fer Copilot per respondre a una petició. Després de cada crida executa les eines sol·licitades. Per defecte és 10, com max_turns d’OpenAI Agents SDK. L’organització el pot reduir.",
    },
    "copilot.meetingRecaps": {
      label: "Resums de reunions a les quals no has assistit",
      description: "Si no has assistit a una reunió a la qual t’han convidat i pots llegir-ne l’acta, l’agent de l’espai de treball t’envia un resum privat quan està a punt.",
    },
    "copilot.policy": {
      label: "Política de l’organització per a l’assistent",
      description: "Tots els assistents de l’organització prioritzen aquestes instruccions sobre confidencialitat i tractament de dades dels clients. Cap fitxer agent.md personal les pot canviar. No concedeixen accés.",
    },
    "copilot.profile": {
      label: "Instruccions",
      description: "Instruccions de l’assistent en Markdown que formen el cos d’agent.md. Indiquen a qui ajuda, com treballa i què prefereix. No concedeixen accés ni activen eines.",
    },
    "copilot.profile.language": {
      label: "Idioma de les respostes",
      description: "Etiqueta de l’idioma de resposta, com ara en-US o zh-CN. Si es deixa en blanc, respon en l’idioma de la pregunta.",
    },
    "copilot.profile.name": {
      label: "Nom de l’assistent",
      description: "Nom amb què es presenta l’assistent. Per defecte s’utilitza el que fixa l’organització. Si no està bloquejat, cadascú el pot canviar.",
    },
    "copilot.profile.style": {
      label: "Estil",
      description: "Estil d’escriptura de l’assistent, equilibrat, concís, detallat, proper o formal.",
      options: { "balanced": "Equilibrat", "concise": "Concís", "detailed": "Detallat", "friendly": "Proper", "formal": "Formal" },
    },
    "copilot.readAloud": {
      label: "Llegeix en veu alta les respostes de Copilot",
      description: "Llegeix les noves respostes de Copilot en rebre-les amb el model de veu de l’organització o la veu del dispositiu si es permeten motors locals. Cada persona ho ha d’activar. El botó sota cada resposta sempre permet escoltar-la.",
    },
    "copilot.retentionDays": {
      label: "Conservació de converses (dies)",
      description: "Temps de conservació després del darrer intercanvi amb Copilot. Per defecte són 548 dies, els 18 mesos que Google desa l’activitat de les aplicacions Gemini si no es tria un altre termini.",
    },
    "copilot.pendingChanges.ownRequests": {
      label: "Canvis en documents demanats a l’assistent personal",
      description: "Els canvis demanats directament a l’assistent en una conversa es desen amb opció de desfer en un pas (direct) o passen a un arbre de treball per confirmar (pending). Els nivells inferiors només poden restringir més.",
      options: { "pending": "Canvis pendents (arbre de treball)", "direct": "Edita directament i desfés en un pas" },
    },
    "copilot.pendingChanges.autonomous": {
      label: "Edicions autònomes de documents per l’agent",
      description: "Les edicions autònomes de documents personals de l’assistent o un flux personal passen a l’arbre de treball per confirmar (pending per defecte) o es desen si les regles ho permeten (direct). Els agents externs de MCP, OAuth o navegador i els canvis en unitats compartides sempre passen per l’arbre. Per sota de l’organització només es pot restringir més.",
      options: { "pending": "Canvis pendents (arbre de treball)", "direct": "Edita directament si les regles ho permeten" },
    },
    "copilot.pendingChanges.detailDeleteCells": {
      label: "Llindar de cel·les suprimides per revisar detalls",
      description: "Si un canvi pendent suprimeix més cel·les del full de càlcul que aquest valor (50 per defecte), cal obrir els detalls abans de confirmar. Els nivells inferiors només poden reduir aquest llindar.",
    },
    "copilot.pendingChanges.detailDeleteParagraphs": {
      label: "Llindar de paràgrafs suprimits per revisar detalls",
      description: "Si un canvi pendent suprimeix més paràgrafs del document que aquest valor (10 per defecte), cal obrir els detalls abans de confirmar. Els nivells inferiors només poden reduir aquest llindar.",
    },
    "copilot.personalSkills": {
      label: "Habilitats personals",
      description: "Permet usar les habilitats creades per a l’agent de l’espai de treball a Copilot i als passos «Pregunta» dels fluxos. Si es desactiva, queden a Drive sense utilitzar-se. No afecta les publicades per l’organització.",
    },
    "copilot.agentAutonomy": {
      label: "Autonomia de l’agent",
      description: "Determina quan ha de preguntar l’agent (WSA-011). Amb suggest només proposa. Amb forMe executa el que afecta només la persona i proposa la resta. Amb forMeAndOthers també actua respecte d’altres persones segons les regles personals. Cada nivell pot limitar o fixar la tria dels inferiors. Per defecte s’aplica forMe.",
      options: { "suggest": "Suggereix", "forMe": "Per a mi", "forMeAndOthers": "Per a mi i els altres segons les meves regles" },
    },
    "copilot.agentProactive": {
      label: "Mode proactiu de l’agent",
      description: "Permet que l’agent personal actuï pel seu compte segons una programació o arran d’esdeveniments, a més de respondre a Copilot. S’activa tret que un nivell superior ho desactivi.",
    },
    "copilot.agentMemory": {
      label: "Memòria de l’agent",
      description: "Permet a l’agent prendre notes sobre la feina i les preferències de la persona, que les pot llegir, corregir i esborrar.",
    },
    "copilot.agentReadActions": {
      label: "Lectura per part de l’agent",
      description: "L’agent personal pot utilitzar funcions de només lectura? Pots permetre l’acció, exigir confirmació prèvia o prohibir-la.",
      options: { "forbidden": "Prohibit", "ask": "Pregunta abans", "allowed": "Permès" },
    },
    "copilot.agentWriteActions": {
      label: "Canvis de l’agent",
      description: "L’agent personal pot utilitzar funcions que modifiquen l’espai de treball? Pots permetre l’acció, exigir confirmació prèvia o prohibir-la.",
      options: { "forbidden": "Prohibit", "ask": "Pregunta abans", "allowed": "Permès" },
    },
    "copilot.agentDestructiveActions": {
      label: "Accions irreversibles de l’agent",
      description: "Per defecte, l’agent personal demana confirmació per a accions irreversibles, com ara suprimir definitivament. També les pots prohibir.",
      options: { "forbidden": "Prohibit", "ask": "Pregunta abans", "allowed": "Permès" },
    },
    "copilot.agentOutsideMail": {
      label: "Correus de l’agent a destinataris externs",
      description: "L’agent personal pot enviar correus fora de l’organització? Pots permetre l’acció, exigir confirmació prèvia o prohibir-la.",
      options: { "forbidden": "Prohibit", "ask": "Pregunta abans", "allowed": "Permès" },
    },
    "copilot.agentSpeaksChat": {
      label: "Agent · Escriure al Xat en nom de la persona",
      description: "Permís de l’agent personal «Escriure al Xat en nom de la persona». Pots permetre l’acció, exigir confirmació prèvia o prohibir-la. Amb «Per a mi», les accions que afecten altres persones només es proposen.",
      options: { "forbidden": "Prohibit", "ask": "Pregunta abans", "allowed": "Permès" },
    },
    "copilot.agentSpeaksMail": {
      label: "Agent · Enviar correus en nom de la persona",
      description: "Permís de l’agent personal «Enviar correus en nom de la persona». Pots permetre l’acció, exigir confirmació prèvia o prohibir-la. Amb «Per a mi», les accions que afecten altres persones només es proposen.",
      options: { "forbidden": "Prohibit", "ask": "Pregunta abans", "allowed": "Permès" },
    },
    "copilot.agentSpeaksInvitations": {
      label: "Agent · Enviar invitacions en nom de la persona",
      description: "Permís de l’agent personal «Enviar invitacions en nom de la persona». Pots permetre l’acció, exigir confirmació prèvia o prohibir-la. Amb «Per a mi», les accions que afecten altres persones només es proposen.",
      options: { "forbidden": "Prohibit", "ask": "Pregunta abans", "allowed": "Permès" },
    },
    "copilot.agentSpeaksComments": {
      label: "Agent · Comentar en nom de la persona",
      description: "Permís de l’agent personal «Comentar en nom de la persona». Pots permetre l’acció, exigir confirmació prèvia o prohibir-la. Amb «Per a mi», les accions que afecten altres persones només es proposen.",
      options: { "forbidden": "Prohibit", "ask": "Pregunta abans", "allowed": "Permès" },
    },
    "copilot.agentAppDrive": {
      label: "Accés de l’agent a «Drive»",
      description: "Tria l’accés de l’agent personal a «Drive» (sense accés, només lectura o edició). Mai no supera els permisos de la persona.",
      options: { "off": "Desactivat", "read": "Només lectura", "change": "Pot modificar" },
    },
    "copilot.agentAppOffice": {
      label: "Accés de l’agent a «Documents, fulls de càlcul i presentacions»",
      description: "Tria l’accés de l’agent personal a «Documents, fulls de càlcul i presentacions» (sense accés, només lectura o edició). Mai no supera els permisos de la persona.",
      options: { "off": "Desactivat", "read": "Només lectura", "change": "Pot modificar" },
    },
    "copilot.agentAppChat": {
      label: "Accés de l’agent a «Chat»",
      description: "Tria l’accés de l’agent personal a «Chat» (sense accés, només lectura o edició). Mai no supera els permisos de la persona.",
      options: { "off": "Desactivat", "read": "Només lectura", "change": "Pot modificar" },
    },
    "copilot.agentAppMail": {
      label: "Accés de l’agent a «Correu»",
      description: "Tria l’accés de l’agent personal a «Correu» (sense accés, només lectura o edició). Mai no supera els permisos de la persona.",
      options: { "off": "Desactivat", "read": "Només lectura", "change": "Pot modificar" },
    },
    "copilot.agentAppCalendar": {
      label: "Accés de l’agent a «Calendari»",
      description: "Tria l’accés de l’agent personal a «Calendari» (sense accés, només lectura o edició). Mai no supera els permisos de la persona.",
      options: { "off": "Desactivat", "read": "Només lectura", "change": "Pot modificar" },
    },
    "copilot.agentAppContacts": {
      label: "Accés de l’agent a «Contactes»",
      description: "Tria l’accés de l’agent personal a «Contactes» (sense accés, només lectura o edició). Mai no supera els permisos de la persona.",
      options: { "off": "Desactivat", "read": "Només lectura", "change": "Pot modificar" },
    },
    "copilot.agentAppMeet": {
      label: "Accés de l’agent a «Meet»",
      description: "Tria l’accés de l’agent personal a «Meet» (sense accés, només lectura o edició). Mai no supera els permisos de la persona.",
      options: { "off": "Desactivat", "read": "Només lectura", "change": "Pot modificar" },
    },
    "copilot.agentAppSites": {
      label: "Accés de l’agent a «Llocs web»",
      description: "Tria l’accés de l’agent personal a «Llocs web» (sense accés, només lectura o edició). Mai no supera els permisos de la persona.",
      options: { "off": "Desactivat", "read": "Només lectura", "change": "Pot modificar" },
    },
    "copilot.agentAppAutomation": {
      label: "Accés de l’agent a «Fluxos»",
      description: "Tria l’accés de l’agent personal a «Fluxos» (sense accés, només lectura o edició). Mai no supera els permisos de la persona.",
      options: { "off": "Desactivat", "read": "Només lectura", "change": "Pot modificar" },
    },
    "copilot.agentAppKnowledge": {
      label: "Accés de l’agent a «Coneixement»",
      description: "Tria l’accés de l’agent personal a «Coneixement» (sense accés, només lectura o edició). Mai no supera els permisos de la persona.",
      options: { "off": "Desactivat", "read": "Només lectura", "change": "Pot modificar" },
    },
    "copilot.agentAppMedia": {
      label: "Accés de l’agent a «Imatges i vídeos»",
      description: "Tria l’accés de l’agent personal a «Imatges i vídeos» (sense accés, només lectura o edició). Mai no supera els permisos de la persona.",
      options: { "off": "Desactivat", "read": "Només lectura", "change": "Pot modificar" },
    },
    "copilot.agentHosts": {
      label: "Reunions dirigides per agents",
      description: "Permet designar l’agent personal per dirigir una reunió pròpia. Està activat tret que un nivell superior ho desactivi. En aquest cas es desactiva la designació i es mostra aquesta regla.",
    },
    "copilot.agentAttends": {
      label: "Assistència de l’agent en cas d’absència",
      description: "Permet a l’agent personal assistir a una reunió en lloc de la persona absent. S’activa tret que un nivell superior ho desactivi.",
    },
    "copilot.agentManagesSpaces": {
      label: "Gestió d’espais per agents",
      description: "Permet assignar a un agent personal la gestió d’un espai del Xat. S’activa tret que un nivell superior ho desactivi.",
    },
    "copilot.agentNames": {
      label: "Noms suggerits per als agents",
      description: "Aquesta llista de noms per a agents nous substitueix les llistes per idioma de l’espai de treball. Mai no es proposen noms de membres.",
    },
    "copilot.agentDailyBudget": {
      label: "Pressupost diari de l’agent (crides al model)",
      description: "Límit diari de crides autònomes al model segons el fus horari de la persona. Quan s’esgota, l’agent espera fins l’endemà però continua responent a Copilot. Per defecte són 250, segons la quota diària de Gemini 2.5 Flash al nivell gratuït de Gemini API de Google.",
    },
    "copilot.prepareMyMeetings": {
      label: "Prepara les meves reunions",
      description: "Prepara un document privat amb fonts 30 minuts abans d’una reunió que organitzis o a la qual assisteixis.",
    },
    "copilot.lightMeetingPreparation": {
      label: "Mostra una previsualització breu de la reunió",
      description: "Mostra fins a tres punts amb fonts en un xat privat abans de la reunió. Només crea el document de preparació editable si el demanes.",
    },
    "copilot.allowMeetingPreparation": {
      label: "Permet la preparació personal de reunions",
      description: "Permet al personal activar documents privats de preparació per a les reunions del seu calendari.",
    },
    "copilot.agentApprovalFlows": {
      label: "Aprovacions que delego al meu agent",
      description: "Indica els ID dels fluxos on l’agent aprovarà els passos que et corresponen, o * per a tots. La resposta identifica l’agent. Les regles de l’organització continuen vigents.",
    },
  },
  "it-IT": {
    "copilot.agentExternalActions": {
      label: "Azioni dell’agente fuori dallo spazio di lavoro",
      description: "Limita le azioni dell’agente fuori dallo spazio di lavoro. Puoi consentire l’azione, richiedere conferma o vietarla.",
      options: { "forbidden": "Vietato", "ask": "Chiedi prima", "allowed": "Consentito" },
    },
    "copilot.agentSubmitForms": {
      label: "Invio di moduli da parte dell’agente",
      description: "Per impostazione predefinita, l’agente personale mostra la risposta e chiede conferma prima di inviare il modulo per conto della persona. Puoi anche consentire o vietare l’invio.",
      options: { "forbidden": "Vietato", "ask": "Chiedi prima", "allowed": "Consentito" },
    },
    "copilot.agentHearsMeetings": {
      label: "Ascolto delle riunioni da parte degli agenti (regola)",
      description: "Consente all’agente designato di ascoltare una chiamata in diretta. Attivo salvo disattivazione a un livello superiore.",
    },
    "copilot.agentHearsWithGuests": {
      label: "Ascolto delle riunioni con ospiti da parte degli agenti (regola)",
      description: "Consente all’agente designato di ascoltare la chiamata in diretta in presenza di ospiti. Se disattivata, la presenza di ospiti impedisce l’ascolto e l’arrivo di un ospite lo interrompe.",
    },
    "copilot.agentHostAdmit": {
      label: "Agente organizzatore · Ammettere partecipanti dalla sala d’attesa",
      description: "Autorizzazione massima dell’agente per «Ammettere partecipanti dalla sala d’attesa». Puoi vietare, chiedere prima all’organizzatore o consentire con la sua autorizzazione.",
      options: { "never": "Mai", "ask": "Chiedi prima", "free": "Consentito se autorizzato dall’organizzatore" },
    },
    "copilot.agentHostAgenda": {
      label: "Agente organizzatore · Gestire l’ordine del giorno e le note",
      description: "Autorizzazione massima dell’agente per «Far avanzare l’ordine del giorno, rinviare argomenti e annotare decisioni e questioni aperte». Puoi vietare, chiedere prima all’organizzatore o consentire con la sua autorizzazione.",
      options: { "never": "Mai", "ask": "Chiedi prima", "free": "Consentito se autorizzato dall’organizzatore" },
    },
    "copilot.agentHostEndCall": {
      label: "Agente organizzatore · Terminare la chiamata per tutti",
      description: "Autorizzazione massima dell’agente per «Terminare la chiamata per tutti». Puoi vietare, chiedere prima all’organizzatore o consentire con la sua autorizzazione.",
      options: { "never": "Mai", "ask": "Chiedi prima", "free": "Consentito se autorizzato dall’organizzatore" },
    },
    "copilot.agentHostLock": {
      label: "Agente organizzatore · Bloccare la riunione o cambiare i permessi di trasmissione",
      description: "Autorizzazione massima dell’agente per «Bloccare la riunione o cambiare i permessi di trasmissione». Puoi vietare, chiedere prima all’organizzatore o consentire con la sua autorizzazione.",
      options: { "never": "Mai", "ask": "Chiedi prima", "free": "Consentito se autorizzato dall’organizzatore" },
    },
    "copilot.agentHostMessage": {
      label: "Agente organizzatore · Parlare e scrivere nella chat della chiamata",
      description: "Autorizzazione massima dell’agente per «Parlare e scrivere nella chat della chiamata». Puoi vietare, chiedere prima all’organizzatore o consentire con la sua autorizzazione.",
      options: { "never": "Mai", "ask": "Chiedi prima", "free": "Consentito se autorizzato dall’organizzatore" },
    },
    "copilot.agentHostMute": {
      label: "Agente organizzatore · Disattivare i microfoni e abbassare le mani alzate",
      description: "Autorizzazione massima dell’agente per «Disattivare i microfoni e abbassare le mani alzate». Puoi vietare, chiedere prima all’organizzatore o consentire con la sua autorizzazione.",
      options: { "never": "Mai", "ask": "Chiedi prima", "free": "Consentito se autorizzato dall’organizzatore" },
    },
    "copilot.agentHostRecord": {
      label: "Agente organizzatore · Avviare o interrompere la registrazione della riunione",
      description: "Autorizzazione massima dell’agente per «Avviare o interrompere la registrazione della riunione». Puoi vietare, chiedere prima all’organizzatore o consentire con la sua autorizzazione.",
      options: { "never": "Mai", "ask": "Chiedi prima", "free": "Consentito se autorizzato dall’organizzatore" },
    },
    "copilot.agentHostRemoveParticipant": {
      label: "Agente organizzatore · Rimuovere partecipanti dalla chiamata",
      description: "Autorizzazione massima dell’agente per «Rimuovere partecipanti dalla chiamata». Puoi vietare, chiedere prima all’organizzatore o consentire con la sua autorizzazione.",
      options: { "never": "Mai", "ask": "Chiedi prima", "free": "Consentito se autorizzato dall’organizzatore" },
    },
    "copilot.agentOrganizationAgentSpaces": {
      label: "Agenti dell’organizzazione negli spazi",
      description: "Consente al gestore di nominare un agente dell’organizzazione assegnato allo spazio. Se disattivata, si possono nominare solo agenti personali.",
    },
    "copilot.agentSpaceAdmit": {
      label: "Agente dello spazio · Accettare richieste di accesso e proporre membri",
      description: "Autorizzazione massima dell’agente per «Accettare richieste o proporre membri nei limiti delle regole di accesso allo spazio». Puoi vietare, chiedere prima a un gestore o consentire con la sua autorizzazione.",
      options: { "never": "Mai", "ask": "Chiedi prima", "free": "Consentito se autorizzato da un gestore" },
    },
    "copilot.agentSpaceAnswer": {
      label: "Agente dello spazio · Rispondere alle domande e accogliere i nuovi membri",
      description: "Autorizzazione massima dell’agente per «Rispondere alle domande e accogliere i nuovi membri». Puoi vietare, chiedere prima a un gestore o consentire con la sua autorizzazione.",
      options: { "never": "Mai", "ask": "Chiedi prima", "free": "Consentito se autorizzato da un gestore" },
    },
    "copilot.agentSpaceDecisionLog": {
      label: "Agente dello spazio · Annotare le decisioni nel registro dello spazio",
      description: "Autorizzazione massima dell’agente per «Annotare le decisioni nel registro dello spazio». Puoi vietare, chiedere prima a un gestore o consentire con la sua autorizzazione.",
      options: { "never": "Mai", "ask": "Chiedi prima", "free": "Consentito se autorizzato da un gestore" },
    },
    "copilot.agentSpaceManagedMode": {
      label: "Modalità gestita degli agenti degli spazi",
      description: "Consente ai gestori di attivare la modalità gestita per far agire l’agente dello spazio anche senza menzioni. Se disattivata, l’agente risponde solo alle menzioni.",
    },
    "copilot.agentSpacePin": {
      label: "Agente dello spazio · Fissare e rimuovere messaggi in evidenza",
      description: "Autorizzazione massima dell’agente per «Fissare e rimuovere messaggi in evidenza». Puoi vietare, chiedere prima a un gestore o consentire con la sua autorizzazione.",
      options: { "never": "Mai", "ask": "Chiedi prima", "free": "Consentito se autorizzato da un gestore" },
    },
    "copilot.agentSpaceSummaries": {
      label: "Agente dello spazio · Pubblicare riepiloghi dello spazio e conclusioni delle discussioni",
      description: "Autorizzazione massima dell’agente per «Pubblicare riepiloghi dello spazio e conclusioni delle discussioni». Puoi vietare, chiedere prima a un gestore o consentire con la sua autorizzazione.",
      options: { "never": "Mai", "ask": "Chiedi prima", "free": "Consentito se autorizzato da un gestore" },
    },
    "copilot.agentSpaceTodos": {
      label: "Agente dello spazio · Proporre attività personali e pubblicare promemoria",
      description: "Autorizzazione massima dell’agente per «Proporre attività personali e pubblicare promemoria». Puoi vietare, chiedere prima a un gestore o consentire con la sua autorizzazione.",
      options: { "never": "Mai", "ask": "Chiedi prima", "free": "Consentito se autorizzato da un gestore" },
    },
    "copilot.agentWakeConcurrency": {
      label: "Attivazioni proattive simultanee per organizzazione",
      description: "Attivazioni proattive simultanee consentite all’organizzazione nella coda copilot.agents (4 per impostazione predefinita, fino a 64). Aumenta il valore se i team usano intervalli di 1 minuto.",
    },
    "copilot.agentWakeMinMinutes": {
      label: "Intervallo minimo di attivazione consentito (minuti)",
      description: "Intervallo minimo dei controlli proattivi (da 1 a 1440 minuti, predefinito 10). I livelli inferiori possono solo aumentare il minimo. Impostalo per l’organizzazione, ad esempio a 1, per permettere a reparti, gruppi e persone di ridurre l’intervallo fino a tale limite.",
    },
    "copilot.agentWakeMinutes": {
      label: "Intervallo dei controlli dell’agente (minuti)",
      description: "Intervallo dei controlli durante l’orario di lavoro (da 1 a 1440 minuti, predefinito 10). Senza autorizzazione superiore, i livelli inferiori possono solo ridurre la frequenza.",
    },
    "copilot.agentWakeSchedule": {
      label: "Controlli pianificati dell’agente",
      description: "Frequenza con cui gli agenti personali cercano attività durante l’orario di ciascun dipendente. Anche gli eventi pertinenti dello spazio possono attivarli.",
    },
    "copilot.callBargeInMs": {
      label: "Durata della voce per interrompere l’agente (ms)",
      description: "Durata della voce necessaria per interrompere l’agente organizzatore ed evitare interruzioni dovute a brevi rumori.",
    },
    "copilot.callSpeakingShare": {
      label: "Quota massima di parola dell’agente (%)",
      description: "Percentuale massima del tempo di parola dell’agente organizzatore al di fuori delle presentazioni.",
    },
    "copilot.callTurnPauseMs": {
      label: "Pausa prima di parlare in chiamata (ms)",
      description: "Millisecondi di attesa dell’agente organizzatore prima di parlare dopo che una persona ha finito.",
    },
    "copilot.callUnpromptedCooldownSeconds": {
      label: "Intervallo tra interventi spontanei dell’agente organizzatore (secondi)",
      description: "Secondi minimi tra due interventi spontanei dell’agente organizzatore in una chiamata (AGH-032).",
    },
    "copilot.callUnpromptedPerHour": {
      label: "Interventi spontanei dell’agente organizzatore all’ora",
      description: "Numero massimo di interventi vocali spontanei dell’agente organizzatore per ora in una stessa chiamata (AGH-032). Continua a rispondere alle domande dirette.",
    },
    "copilot.maxTurns": {
      label: "Chiamate al modello per risposta",
      description: "Numero massimo di chiamate al modello che Copilot può fare per una richiesta. Dopo ciascuna esegue gli strumenti richiesti. Il valore predefinito è 10 come max_turns di OpenAI Agents SDK. L’organizzazione può ridurlo.",
    },
    "copilot.meetingRecaps": {
      label: "Riepiloghi delle riunioni perse",
      description: "Se non hai partecipato a una riunione a cui hai ricevuto un invito e puoi leggere il verbale, il tuo agente dello spazio di lavoro ti invia un riepilogo privato appena è pronto.",
    },
    "copilot.policy": {
      label: "Criteri dell’organizzazione per l’assistente",
      description: "Tutti gli assistenti dell’organizzazione danno priorità a queste istruzioni sulla riservatezza e sul trattamento dei dati dei clienti. Nessun file agent.md personale può modificarle. Non concedono accessi.",
    },
    "copilot.profile": {
      label: "Istruzioni",
      description: "Istruzioni dell’assistente in Markdown nel corpo di agent.md. Indicano per chi lavora, come opera e cosa preferisce. Non concedono accessi né abilitano strumenti.",
    },
    "copilot.profile.language": {
      label: "Lingua delle risposte",
      description: "Tag della lingua delle risposte, come en-US o zh-CN. Se vuoto, l’assistente risponde nella lingua della domanda.",
    },
    "copilot.profile.name": {
      label: "Nome dell’assistente",
      description: "Nome con cui l’assistente si presenta. Si usa quello scelto dall’organizzazione, modificabile da ciascuno salvo blocco.",
    },
    "copilot.profile.style": {
      label: "Stile",
      description: "Stile di scrittura dell’assistente, equilibrato, conciso, dettagliato, amichevole o formale.",
      options: { "balanced": "Equilibrato", "concise": "Conciso", "detailed": "Dettagliato", "friendly": "Amichevole", "formal": "Formale" },
    },
    "copilot.readAloud": {
      label: "Leggi ad alta voce le risposte di Copilot",
      description: "Legge le nuove risposte di Copilot all’arrivo con il modello vocale dell’organizzazione o la voce del dispositivo se sono ammessi motori locali. Ogni persona deve attivare l’opzione. Il pulsante sotto la risposta consente sempre di ascoltarla.",
    },
    "copilot.retentionDays": {
      label: "Conservazione delle conversazioni (giorni)",
      description: "Durata di conservazione dopo l’ultimo scambio con Copilot. Il valore predefinito è 548 giorni, pari ai 18 mesi per cui Google conserva l’attività delle app Gemini salvo diversa scelta.",
    },
    "copilot.pendingChanges.ownRequests": {
      label: "Modifiche richieste al proprio assistente personale",
      description: "Le modifiche chieste direttamente all’assistente in una conversazione vengono salvate con annullamento in un passaggio (direct) o inviate a un albero di lavoro per conferma (pending). I livelli inferiori possono solo aumentare i vincoli.",
      options: { "pending": "Modifiche in attesa (albero di lavoro)", "direct": "Modifica diretta annullabile in un passaggio" },
    },
    "copilot.pendingChanges.autonomous": {
      label: "Modifiche autonome ai documenti da parte dell’agente",
      description: "Le modifiche autonome ai documenti personali dell’assistente o di un flusso personale passano all’albero di lavoro per conferma (pending predefinito) o vengono salvate se consentito (direct). Agenti esterni MCP, OAuth o del browser e modifiche nei Drive condivisi passano sempre dall’albero. Sotto l’organizzazione si possono solo aumentare i vincoli.",
      options: { "pending": "Modifiche in attesa (albero di lavoro)", "direct": "Modifica diretta se consentita dalle regole" },
    },
    "copilot.pendingChanges.detailDeleteCells": {
      label: "Soglia di celle eliminate per la revisione dei dettagli",
      description: "Se una modifica in sospeso elimina più celle del foglio di questo valore (50 per impostazione predefinita), occorre aprire i dettagli prima di confermare. I livelli inferiori possono solo abbassare questa soglia.",
    },
    "copilot.pendingChanges.detailDeleteParagraphs": {
      label: "Soglia di paragrafi eliminati per la revisione dei dettagli",
      description: "Se una modifica in sospeso elimina più paragrafi del documento di questo valore (10 per impostazione predefinita), occorre aprire i dettagli prima di confermare. I livelli inferiori possono solo abbassare questa soglia.",
    },
    "copilot.personalSkills": {
      label: "Competenze personali",
      description: "Consente di usare le competenze create per il proprio agente dello spazio di lavoro in Copilot e nei passaggi «Chiedi» dei flussi. Altrimenti restano inutilizzate in Drive. Le competenze pubblicate dall’organizzazione non cambiano.",
    },
    "copilot.agentAutonomy": {
      label: "Autonomia dell’agente",
      description: "Stabilisce quando l’agente deve chiedere conferma (WSA-011). Con suggest fa solo proposte. Con forMe esegue le azioni che riguardano solo la persona e propone le altre. Con forMeAndOthers agisce anche verso gli altri secondo le regole personali. Ogni livello può limitare o bloccare la scelta dei livelli inferiori. Il valore predefinito è forMe.",
      options: { "suggest": "Suggerisci", "forMe": "Per me", "forMeAndOthers": "Per me e altri, secondo le mie regole" },
    },
    "copilot.agentProactive": {
      label: "Modalità proattiva dell’agente",
      description: "Consente all’agente personale di agire in autonomia a orari prestabiliti o in risposta a eventi, oltre a rispondere in Copilot. Attivo salvo disattivazione a un livello superiore.",
    },
    "copilot.agentMemory": {
      label: "Memoria dell’agente",
      description: "Consente all’agente di prendere appunti sul lavoro e sulle preferenze della persona, che può leggerli, correggerli ed eliminarli.",
    },
    "copilot.agentReadActions": {
      label: "Lettura da parte dell’agente",
      description: "L’agente personale può usare funzioni di sola lettura? Puoi consentire l’azione, richiedere conferma o vietarla.",
      options: { "forbidden": "Vietato", "ask": "Chiedi prima", "allowed": "Consentito" },
    },
    "copilot.agentWriteActions": {
      label: "Modifiche dell’agente",
      description: "L’agente personale può usare funzioni che modificano lo spazio di lavoro? Puoi consentire l’azione, richiedere conferma o vietarla.",
      options: { "forbidden": "Vietato", "ask": "Chiedi prima", "allowed": "Consentito" },
    },
    "copilot.agentDestructiveActions": {
      label: "Azioni irreversibili dell’agente",
      description: "Per azioni irreversibili come l’eliminazione definitiva, l’agente personale chiede conferma per impostazione predefinita. Puoi anche vietarle.",
      options: { "forbidden": "Vietato", "ask": "Chiedi prima", "allowed": "Consentito" },
    },
    "copilot.agentOutsideMail": {
      label: "Email dell’agente all’esterno dell’organizzazione",
      description: "L’agente personale può inviare email fuori dall’organizzazione? Puoi consentire l’azione, richiedere conferma o vietarla.",
      options: { "forbidden": "Vietato", "ask": "Chiedi prima", "allowed": "Consentito" },
    },
    "copilot.agentSpeaksChat": {
      label: "Agente · Scrivere in Chat per conto della persona",
      description: "Permesso dell’agente personale «Scrivere in Chat per conto della persona». Puoi consentire l’azione, richiedere conferma o vietarla. Con «Per me» le azioni che riguardano altre persone vengono solo proposte.",
      options: { "forbidden": "Vietato", "ask": "Chiedi prima", "allowed": "Consentito" },
    },
    "copilot.agentSpeaksMail": {
      label: "Agente · Inviare email per conto della persona",
      description: "Permesso dell’agente personale «Inviare email per conto della persona». Puoi consentire l’azione, richiedere conferma o vietarla. Con «Per me» le azioni che riguardano altre persone vengono solo proposte.",
      options: { "forbidden": "Vietato", "ask": "Chiedi prima", "allowed": "Consentito" },
    },
    "copilot.agentSpeaksInvitations": {
      label: "Agente · Inviare inviti per conto della persona",
      description: "Permesso dell’agente personale «Inviare inviti per conto della persona». Puoi consentire l’azione, richiedere conferma o vietarla. Con «Per me» le azioni che riguardano altre persone vengono solo proposte.",
      options: { "forbidden": "Vietato", "ask": "Chiedi prima", "allowed": "Consentito" },
    },
    "copilot.agentSpeaksComments": {
      label: "Agente · Commentare per conto della persona",
      description: "Permesso dell’agente personale «Commentare per conto della persona». Puoi consentire l’azione, richiedere conferma o vietarla. Con «Per me» le azioni che riguardano altre persone vengono solo proposte.",
      options: { "forbidden": "Vietato", "ask": "Chiedi prima", "allowed": "Consentito" },
    },
    "copilot.agentAppDrive": {
      label: "Accesso dell’agente a «Drive»",
      description: "Scegli l’accesso dell’agente personale a «Drive» (nessun accesso, sola lettura o modifica). Non può superare le autorizzazioni della persona.",
      options: { "off": "Disattivato", "read": "Sola lettura", "change": "Può modificare" },
    },
    "copilot.agentAppOffice": {
      label: "Accesso dell’agente a «Documenti, fogli di lavoro e presentazioni»",
      description: "Scegli l’accesso dell’agente personale a «Documenti, fogli di lavoro e presentazioni» (nessun accesso, sola lettura o modifica). Non può superare le autorizzazioni della persona.",
      options: { "off": "Disattivato", "read": "Sola lettura", "change": "Può modificare" },
    },
    "copilot.agentAppChat": {
      label: "Accesso dell’agente a «Chat»",
      description: "Scegli l’accesso dell’agente personale a «Chat» (nessun accesso, sola lettura o modifica). Non può superare le autorizzazioni della persona.",
      options: { "off": "Disattivato", "read": "Sola lettura", "change": "Può modificare" },
    },
    "copilot.agentAppMail": {
      label: "Accesso dell’agente a «Posta»",
      description: "Scegli l’accesso dell’agente personale a «Posta» (nessun accesso, sola lettura o modifica). Non può superare le autorizzazioni della persona.",
      options: { "off": "Disattivato", "read": "Sola lettura", "change": "Può modificare" },
    },
    "copilot.agentAppCalendar": {
      label: "Accesso dell’agente a «Calendario»",
      description: "Scegli l’accesso dell’agente personale a «Calendario» (nessun accesso, sola lettura o modifica). Non può superare le autorizzazioni della persona.",
      options: { "off": "Disattivato", "read": "Sola lettura", "change": "Può modificare" },
    },
    "copilot.agentAppContacts": {
      label: "Accesso dell’agente a «Contatti»",
      description: "Scegli l’accesso dell’agente personale a «Contatti» (nessun accesso, sola lettura o modifica). Non può superare le autorizzazioni della persona.",
      options: { "off": "Disattivato", "read": "Sola lettura", "change": "Può modificare" },
    },
    "copilot.agentAppMeet": {
      label: "Accesso dell’agente a «Meet»",
      description: "Scegli l’accesso dell’agente personale a «Meet» (nessun accesso, sola lettura o modifica). Non può superare le autorizzazioni della persona.",
      options: { "off": "Disattivato", "read": "Sola lettura", "change": "Può modificare" },
    },
    "copilot.agentAppSites": {
      label: "Accesso dell’agente a «Siti»",
      description: "Scegli l’accesso dell’agente personale a «Siti» (nessun accesso, sola lettura o modifica). Non può superare le autorizzazioni della persona.",
      options: { "off": "Disattivato", "read": "Sola lettura", "change": "Può modificare" },
    },
    "copilot.agentAppAutomation": {
      label: "Accesso dell’agente a «Flussi»",
      description: "Scegli l’accesso dell’agente personale a «Flussi» (nessun accesso, sola lettura o modifica). Non può superare le autorizzazioni della persona.",
      options: { "off": "Disattivato", "read": "Sola lettura", "change": "Può modificare" },
    },
    "copilot.agentAppKnowledge": {
      label: "Accesso dell’agente a «Conoscenze»",
      description: "Scegli l’accesso dell’agente personale a «Conoscenze» (nessun accesso, sola lettura o modifica). Non può superare le autorizzazioni della persona.",
      options: { "off": "Disattivato", "read": "Sola lettura", "change": "Può modificare" },
    },
    "copilot.agentAppMedia": {
      label: "Accesso dell’agente a «Immagini e video»",
      description: "Scegli l’accesso dell’agente personale a «Immagini e video» (nessun accesso, sola lettura o modifica). Non può superare le autorizzazioni della persona.",
      options: { "off": "Disattivato", "read": "Sola lettura", "change": "Può modificare" },
    },
    "copilot.agentHosts": {
      label: "Riunioni gestite dagli agenti",
      description: "Consente di affidare una propria riunione all’agente personale. È attivo salvo disattivazione a un livello superiore. In tal caso la nomina è disabilitata e compare questa regola.",
    },
    "copilot.agentAttends": {
      label: "Partecipazione dell’agente in caso di assenza",
      description: "Consente all’agente personale di partecipare a una riunione al posto della persona assente. Attivo salvo disattivazione a un livello superiore.",
    },
    "copilot.agentManagesSpaces": {
      label: "Gestione degli spazi da parte degli agenti",
      description: "Consente di affidare a un agente personale la gestione di uno spazio di Chat. Attivo salvo disattivazione a un livello superiore.",
    },
    "copilot.agentNames": {
      label: "Nomi suggeriti per gli agenti",
      description: "Questo elenco di nomi per i nuovi agenti sostituisce quelli per lingua dello spazio di lavoro. I nomi dei membri non vengono mai proposti.",
    },
    "copilot.agentDailyBudget": {
      label: "Budget giornaliero dell’agente (chiamate al modello)",
      description: "Limite giornaliero di chiamate autonome al modello nel fuso della persona. Una volta esaurito, l’agente attende il giorno dopo ma continua a rispondere in Copilot. Il valore predefinito di 250 riprende la quota giornaliera di Gemini 2.5 Flash nel piano gratuito di Gemini API di Google.",
    },
    "copilot.prepareMyMeetings": {
      label: "Prepara le mie riunioni",
      description: "Prepara un documento privato con le fonti 30 minuti prima di una riunione che organizzi o a cui partecipi.",
    },
    "copilot.lightMeetingPreparation": {
      label: "Mostra una breve anteprima della riunione",
      description: "Mostra fino a tre punti con le fonti in una chat privata prima della riunione. Crea il documento di preparazione modificabile solo su richiesta.",
    },
    "copilot.allowMeetingPreparation": {
      label: "Consenti la preparazione personale delle riunioni",
      description: "Consente ai dipendenti di attivare documenti privati di preparazione per le riunioni del proprio calendario.",
    },
    "copilot.agentApprovalFlows": {
      label: "Approvazioni delegate al mio agente",
      description: "Indica gli ID dei flussi in cui l’agente approva per te i passaggi assegnati a te, oppure * per tutti. La risposta indica l’agente. Restano valide le regole dell’organizzazione.",
    },
  },
  "pt-BR": {
    "copilot.agentExternalActions": {
      label: "Ações do agente fora do espaço de trabalho",
      description: "Limita as ações do agente fora do espaço de trabalho. Você pode permitir a ação, exigir confirmação prévia ou proibi-la.",
      options: { "forbidden": "Proibido", "ask": "Perguntar antes", "allowed": "Permitido" },
    },
    "copilot.agentSubmitForms": {
      label: "Envio de formulários pelo agente",
      description: "Por padrão, o agente pessoal mostra a resposta e pede confirmação antes de enviar o formulário em nome da pessoa. Você também pode permitir ou proibir o envio.",
      options: { "forbidden": "Proibido", "ask": "Perguntar antes", "allowed": "Permitido" },
    },
    "copilot.agentHearsMeetings": {
      label: "Escuta de reuniões por agentes (regra)",
      description: "Permite que o agente designado ouça uma chamada ao vivo. Ativado, a menos que um nível superior desative a opção.",
    },
    "copilot.agentHearsWithGuests": {
      label: "Escuta de reuniões com convidados por agentes (regra)",
      description: "Permite que o agente designado ouça a chamada ao vivo com convidados. Se desativado, não pode ouvir quando há convidados e para de ouvir quando um entra.",
    },
    "copilot.agentHostAdmit": {
      label: "Agente anfitrião · Admitir participantes da sala de espera",
      description: "Permissão máxima do agente para “Admitir participantes da sala de espera”. Proíba, pergunte primeiro ao anfitrião ou permita com a autorização dele.",
      options: { "never": "Nunca", "ask": "Perguntar antes", "free": "Permitido com autorização do anfitrião" },
    },
    "copilot.agentHostAgenda": {
      label: "Agente anfitrião · Gerenciar pauta e notas",
      description: "Permissão máxima do agente para “Avançar na pauta, adiar tópicos e registrar decisões e questões em aberto”. Proíba, pergunte primeiro ao anfitrião ou permita com a autorização dele.",
      options: { "never": "Nunca", "ask": "Perguntar antes", "free": "Permitido com autorização do anfitrião" },
    },
    "copilot.agentHostEndCall": {
      label: "Agente anfitrião · Encerrar a chamada para todos",
      description: "Permissão máxima do agente para “Encerrar a chamada para todos”. Proíba, pergunte primeiro ao anfitrião ou permita com a autorização dele.",
      options: { "never": "Nunca", "ask": "Perguntar antes", "free": "Permitido com autorização do anfitrião" },
    },
    "copilot.agentHostLock": {
      label: "Agente anfitrião · Bloquear a reunião ou alterar as permissões de transmissão",
      description: "Permissão máxima do agente para “Bloquear a reunião ou alterar as permissões de transmissão”. Proíba, pergunte primeiro ao anfitrião ou permita com a autorização dele.",
      options: { "never": "Nunca", "ask": "Perguntar antes", "free": "Permitido com autorização do anfitrião" },
    },
    "copilot.agentHostMessage": {
      label: "Agente anfitrião · Falar e enviar mensagens no chat da chamada",
      description: "Permissão máxima do agente para “Falar e enviar mensagens no chat da chamada”. Proíba, pergunte primeiro ao anfitrião ou permita com a autorização dele.",
      options: { "never": "Nunca", "ask": "Perguntar antes", "free": "Permitido com autorização do anfitrião" },
    },
    "copilot.agentHostMute": {
      label: "Agente anfitrião · Silenciar participantes e abaixar mãos levantadas",
      description: "Permissão máxima do agente para “Silenciar participantes e abaixar mãos levantadas”. Proíba, pergunte primeiro ao anfitrião ou permita com a autorização dele.",
      options: { "never": "Nunca", "ask": "Perguntar antes", "free": "Permitido com autorização do anfitrião" },
    },
    "copilot.agentHostRecord": {
      label: "Agente anfitrião · Iniciar ou parar a gravação da reunião",
      description: "Permissão máxima do agente para “Iniciar ou parar a gravação da reunião”. Proíba, pergunte primeiro ao anfitrião ou permita com a autorização dele.",
      options: { "never": "Nunca", "ask": "Perguntar antes", "free": "Permitido com autorização do anfitrião" },
    },
    "copilot.agentHostRemoveParticipant": {
      label: "Agente anfitrião · Remover participantes da chamada",
      description: "Permissão máxima do agente para “Remover participantes da chamada”. Proíba, pergunte primeiro ao anfitrião ou permita com a autorização dele.",
      options: { "never": "Nunca", "ask": "Perguntar antes", "free": "Permitido com autorização do anfitrião" },
    },
    "copilot.agentOrganizationAgentSpaces": {
      label: "Agentes da organização em espaços",
      description: "Permite que um administrador designe um agente da organização atribuído ao espaço. Se desativado, só é possível designar agentes pessoais.",
    },
    "copilot.agentSpaceAdmit": {
      label: "Agente do espaço · Aceitar solicitações de entrada e sugerir membros",
      description: "Permissão máxima do agente para “Aceitar solicitações ou sugerir membros conforme as regras de entrada do espaço”. Proíba, pergunte primeiro a um administrador ou permita com a autorização dele.",
      options: { "never": "Nunca", "ask": "Perguntar antes", "free": "Permitido com autorização de um administrador" },
    },
    "copilot.agentSpaceAnswer": {
      label: "Agente do espaço · Responder a perguntas e dar boas-vindas a novos membros",
      description: "Permissão máxima do agente para “Responder a perguntas e dar boas-vindas a novos membros”. Proíba, pergunte primeiro a um administrador ou permita com a autorização dele.",
      options: { "never": "Nunca", "ask": "Perguntar antes", "free": "Permitido com autorização de um administrador" },
    },
    "copilot.agentSpaceDecisionLog": {
      label: "Agente do espaço · Registrar decisões no histórico do espaço",
      description: "Permissão máxima do agente para “Registrar decisões no histórico do espaço”. Proíba, pergunte primeiro a um administrador ou permita com a autorização dele.",
      options: { "never": "Nunca", "ask": "Perguntar antes", "free": "Permitido com autorização de um administrador" },
    },
    "copilot.agentSpaceManagedMode": {
      label: "Modo gerenciado de agentes de espaços",
      description: "Permite que os administradores ativem o modo gerenciado para o agente do espaço agir mesmo sem menções. Se desativado, o agente só responde quando mencionado.",
    },
    "copilot.agentSpacePin": {
      label: "Agente do espaço · Fixar e desafixar mensagens",
      description: "Permissão máxima do agente para “Fixar e desafixar mensagens”. Proíba, pergunte primeiro a um administrador ou permita com a autorização dele.",
      options: { "never": "Nunca", "ask": "Perguntar antes", "free": "Permitido com autorização de um administrador" },
    },
    "copilot.agentSpaceSummaries": {
      label: "Agente do espaço · Publicar resumos do espaço e conclusões das conversas",
      description: "Permissão máxima do agente para “Publicar resumos do espaço e conclusões das conversas”. Proíba, pergunte primeiro a um administrador ou permita com a autorização dele.",
      options: { "never": "Nunca", "ask": "Perguntar antes", "free": "Permitido com autorização de um administrador" },
    },
    "copilot.agentSpaceTodos": {
      label: "Agente do espaço · Sugerir tarefas pessoais e publicar lembretes",
      description: "Permissão máxima do agente para “Sugerir tarefas pessoais e publicar lembretes”. Proíba, pergunte primeiro a um administrador ou permita com a autorização dele.",
      options: { "never": "Nunca", "ask": "Perguntar antes", "free": "Permitido com autorização de um administrador" },
    },
    "copilot.agentWakeConcurrency": {
      label: "Ativações proativas simultâneas por organização",
      description: "Máximo de ativações proativas simultâneas da organização na fila copilot.agents (padrão 4, até 64). Aumente se as equipes usarem intervalos de 1 minuto.",
    },
    "copilot.agentWakeMinMinutes": {
      label: "Intervalo mínimo de ativação permitido (minutos)",
      description: "Intervalo mínimo entre verificações proativas (1 a 1440 minutos, padrão 10). Os níveis inferiores só podem aumentar esse mínimo. Defina-o na organização, por exemplo como 1, para que departamentos, grupos e pessoas possam encurtar o intervalo até esse limite.",
    },
    "copilot.agentWakeMinutes": {
      label: "Intervalo de verificação do agente (minutos)",
      description: "Intervalo das verificações durante o expediente (1 a 1440 minutos, padrão 10). Os níveis inferiores só podem reduzir a frequência, salvo autorização superior.",
    },
    "copilot.agentWakeSchedule": {
      label: "Verificações programadas do agente",
      description: "Frequência com que os agentes pessoais verificam tarefas durante o expediente de cada funcionário. Eventos relevantes do espaço também podem ativá-los.",
    },
    "copilot.callBargeInMs": {
      label: "Tempo de fala para interromper o agente (ms)",
      description: "Por quanto tempo uma pessoa deve falar para interromper o agente anfitrião, evitando interrupções por ruídos breves.",
    },
    "copilot.callSpeakingShare": {
      label: "Percentual máximo de fala do agente (%)",
      description: "Percentual máximo de tempo de fala do agente anfitrião fora das apresentações.",
    },
    "copilot.callTurnPauseMs": {
      label: "Pausa antes de falar na chamada (ms)",
      description: "Milissegundos que o agente anfitrião espera para falar depois que alguém termina de falar.",
    },
    "copilot.callUnpromptedCooldownSeconds": {
      label: "Intervalo entre intervenções espontâneas do agente anfitrião (segundos)",
      description: "Mínimo de segundos entre duas intervenções espontâneas do agente anfitrião em uma chamada (AGH-032).",
    },
    "copilot.callUnpromptedPerHour": {
      label: "Intervenções espontâneas do agente anfitrião por hora",
      description: "Máximo de intervenções espontâneas do agente anfitrião por hora em uma mesma chamada (AGH-032). Ele continua respondendo a perguntas diretas.",
    },
    "copilot.maxTurns": {
      label: "Chamadas ao modelo por resposta",
      description: "Máximo de chamadas ao modelo que o Copilot pode fazer ao responder a uma solicitação. Após cada chamada, executa as ferramentas solicitadas. O padrão é 10, como max_turns do OpenAI Agents SDK. A organização pode reduzir o limite.",
    },
    "copilot.meetingRecaps": {
      label: "Resumos de reuniões perdidas",
      description: "Se você perdeu uma reunião para a qual recebeu convite e pode ler a ata, seu agente do espaço de trabalho envia um resumo particular quando ela fica pronta.",
    },
    "copilot.policy": {
      label: "Política da organização para o assistente",
      description: "Todos os assistentes da organização priorizam estas instruções sobre sigilo e tratamento de dados de clientes. Nenhum arquivo agent.md pessoal pode alterá-las. Elas não concedem acesso.",
    },
    "copilot.profile": {
      label: "Instruções",
      description: "Instruções do assistente em Markdown no corpo de agent.md. Indicam para quem trabalha, como atua e suas preferências. Não concedem acesso nem ativam ferramentas.",
    },
    "copilot.profile.language": {
      label: "Idioma das respostas",
      description: "Código do idioma das respostas, como en-US ou zh-CN. Se vazio, o assistente responde no idioma da pergunta.",
    },
    "copilot.profile.name": {
      label: "Nome do assistente",
      description: "Nome usado pelo assistente ao se apresentar. O padrão é definido pela organização e cada pessoa pode alterá-lo se não estiver bloqueado.",
    },
    "copilot.profile.style": {
      label: "Estilo",
      description: "Estilo de escrita do assistente, equilibrado, conciso, detalhado, amigável ou formal.",
      options: { "balanced": "Equilibrado", "concise": "Conciso", "detailed": "Detalhado", "friendly": "Amigável", "formal": "Formal" },
    },
    "copilot.readAloud": {
      label: "Ler as respostas do Copilot em voz alta",
      description: "Lê cada nova resposta do Copilot assim que chega, com o modelo de voz da organização ou a voz do dispositivo se os mecanismos locais forem permitidos. Cada pessoa deve ativar a opção. O botão abaixo da resposta sempre permite ouvi-la.",
    },
    "copilot.retentionDays": {
      label: "Retenção de conversas (dias)",
      description: "Tempo de retenção após a última interação com o Copilot. O padrão é 548 dias, os 18 meses que o Google mantém a atividade nos apps do Gemini salvo escolha diferente.",
    },
    "copilot.pendingChanges.ownRequests": {
      label: "Alterações em documentos solicitadas ao assistente pessoal",
      description: "As edições solicitadas diretamente ao assistente pessoal em conversa são salvas com opção de desfazer em uma etapa (direct) ou enviadas a uma árvore de trabalho para confirmação (pending). Os níveis inferiores só podem reforçar as restrições.",
      options: { "pending": "Alterações pendentes (árvore de trabalho)", "direct": "Editar diretamente e desfazer em uma etapa" },
    },
    "copilot.pendingChanges.autonomous": {
      label: "Edições autônomas de documentos pelo agente",
      description: "As edições autônomas em documentos pessoais pelo assistente ou fluxo pessoal vão para a árvore de trabalho para confirmação (padrão pending) ou são salvas se permitido (direct). Agentes externos MCP, OAuth ou de navegador e edições em drives compartilhados sempre passam pela árvore. Abaixo da organização só se podem reforçar as restrições.",
      options: { "pending": "Alterações pendentes (árvore de trabalho)", "direct": "Editar diretamente se as regras permitirem" },
    },
    "copilot.pendingChanges.detailDeleteCells": {
      label: "Limite de células excluídas para revisão detalhada",
      description: "Se uma alteração pendente excluir mais células da planilha do que esse valor (padrão 50), será preciso abrir os detalhes antes de confirmar. Os níveis inferiores só podem reduzir esse limite.",
    },
    "copilot.pendingChanges.detailDeleteParagraphs": {
      label: "Limite de parágrafos excluídos para revisão detalhada",
      description: "Se uma alteração pendente excluir mais parágrafos do documento do que esse valor (padrão 10), será preciso abrir os detalhes antes de confirmar. Os níveis inferiores só podem reduzir esse limite.",
    },
    "copilot.personalSkills": {
      label: "Habilidades pessoais",
      description: "Permite usar as habilidades criadas para o agente do espaço de trabalho no Copilot e nas etapas “Perguntar” dos fluxos. Se desativado, ficam no Drive sem uso. Não afeta as publicadas pela organização.",
    },
    "copilot.agentAutonomy": {
      label: "Autonomia do agente",
      description: "Define quando o agente deve perguntar (WSA-011). Com suggest, apenas sugere. Com forMe, executa o que afeta somente a pessoa e sugere o restante. Com forMeAndOthers, também age em relação a outras pessoas conforme as regras pessoais. Cada nível pode limitar ou fixar a escolha dos níveis inferiores. O padrão é forMe.",
      options: { "suggest": "Sugerir", "forMe": "Para mim", "forMeAndOthers": "Para mim e outras pessoas, conforme minhas regras" },
    },
    "copilot.agentProactive": {
      label: "Modo proativo do agente",
      description: "Permite que o agente pessoal trabalhe por conta própria conforme uma programação ou em resposta a eventos, além de responder no Copilot. Ativado, a menos que um nível superior desative a opção.",
    },
    "copilot.agentMemory": {
      label: "Memória do agente",
      description: "Permite que o agente tome notas sobre o trabalho e as preferências da pessoa, que pode ler, corrigir e apagar essas notas.",
    },
    "copilot.agentReadActions": {
      label: "Leitura pelo agente",
      description: "O agente pessoal pode usar funções somente de leitura? Você pode permitir a ação, exigir confirmação prévia ou proibi-la.",
      options: { "forbidden": "Proibido", "ask": "Perguntar antes", "allowed": "Permitido" },
    },
    "copilot.agentWriteActions": {
      label: "Alterações pelo agente",
      description: "O agente pessoal pode usar funções que alteram o espaço de trabalho? Você pode permitir a ação, exigir confirmação prévia ou proibi-la.",
      options: { "forbidden": "Proibido", "ask": "Perguntar antes", "allowed": "Permitido" },
    },
    "copilot.agentDestructiveActions": {
      label: "Ações irreversíveis do agente",
      description: "Por padrão, o agente pessoal pede confirmação para ações irreversíveis, como a exclusão permanente. Você também pode proibi-las.",
      options: { "forbidden": "Proibido", "ask": "Perguntar antes", "allowed": "Permitido" },
    },
    "copilot.agentOutsideMail": {
      label: "E-mails do agente para fora da organização",
      description: "O agente pessoal pode enviar e-mails para fora da organização? Você pode permitir a ação, exigir confirmação prévia ou proibi-la.",
      options: { "forbidden": "Proibido", "ask": "Perguntar antes", "allowed": "Permitido" },
    },
    "copilot.agentSpeaksChat": {
      label: "Agente · Escrever no Chat em nome da pessoa",
      description: "Permissão do agente pessoal “Escrever no Chat em nome da pessoa”. Você pode permitir a ação, exigir confirmação prévia ou proibi-la. Com “Para mim”, as ações que afetam outras pessoas são apenas sugeridas.",
      options: { "forbidden": "Proibido", "ask": "Perguntar antes", "allowed": "Permitido" },
    },
    "copilot.agentSpeaksMail": {
      label: "Agente · Enviar e-mails em nome da pessoa",
      description: "Permissão do agente pessoal “Enviar e-mails em nome da pessoa”. Você pode permitir a ação, exigir confirmação prévia ou proibi-la. Com “Para mim”, as ações que afetam outras pessoas são apenas sugeridas.",
      options: { "forbidden": "Proibido", "ask": "Perguntar antes", "allowed": "Permitido" },
    },
    "copilot.agentSpeaksInvitations": {
      label: "Agente · Enviar convites em nome da pessoa",
      description: "Permissão do agente pessoal “Enviar convites em nome da pessoa”. Você pode permitir a ação, exigir confirmação prévia ou proibi-la. Com “Para mim”, as ações que afetam outras pessoas são apenas sugeridas.",
      options: { "forbidden": "Proibido", "ask": "Perguntar antes", "allowed": "Permitido" },
    },
    "copilot.agentSpeaksComments": {
      label: "Agente · Comentar em nome da pessoa",
      description: "Permissão do agente pessoal “Comentar em nome da pessoa”. Você pode permitir a ação, exigir confirmação prévia ou proibi-la. Com “Para mim”, as ações que afetam outras pessoas são apenas sugeridas.",
      options: { "forbidden": "Proibido", "ask": "Perguntar antes", "allowed": "Permitido" },
    },
    "copilot.agentAppDrive": {
      label: "Acesso do agente a “Drive”",
      description: "Escolha o acesso do agente pessoal a “Drive” (sem acesso, somente leitura ou edição). Ele nunca excede as permissões da pessoa.",
      options: { "off": "Desativado", "read": "Somente leitura", "change": "Pode alterar" },
    },
    "copilot.agentAppOffice": {
      label: "Acesso do agente a “Documentos, planilhas e apresentações”",
      description: "Escolha o acesso do agente pessoal a “Documentos, planilhas e apresentações” (sem acesso, somente leitura ou edição). Ele nunca excede as permissões da pessoa.",
      options: { "off": "Desativado", "read": "Somente leitura", "change": "Pode alterar" },
    },
    "copilot.agentAppChat": {
      label: "Acesso do agente a “Chat”",
      description: "Escolha o acesso do agente pessoal a “Chat” (sem acesso, somente leitura ou edição). Ele nunca excede as permissões da pessoa.",
      options: { "off": "Desativado", "read": "Somente leitura", "change": "Pode alterar" },
    },
    "copilot.agentAppMail": {
      label: "Acesso do agente a “E-mail”",
      description: "Escolha o acesso do agente pessoal a “E-mail” (sem acesso, somente leitura ou edição). Ele nunca excede as permissões da pessoa.",
      options: { "off": "Desativado", "read": "Somente leitura", "change": "Pode alterar" },
    },
    "copilot.agentAppCalendar": {
      label: "Acesso do agente a “Agenda”",
      description: "Escolha o acesso do agente pessoal a “Agenda” (sem acesso, somente leitura ou edição). Ele nunca excede as permissões da pessoa.",
      options: { "off": "Desativado", "read": "Somente leitura", "change": "Pode alterar" },
    },
    "copilot.agentAppContacts": {
      label: "Acesso do agente a “Contatos”",
      description: "Escolha o acesso do agente pessoal a “Contatos” (sem acesso, somente leitura ou edição). Ele nunca excede as permissões da pessoa.",
      options: { "off": "Desativado", "read": "Somente leitura", "change": "Pode alterar" },
    },
    "copilot.agentAppMeet": {
      label: "Acesso do agente a “Meet”",
      description: "Escolha o acesso do agente pessoal a “Meet” (sem acesso, somente leitura ou edição). Ele nunca excede as permissões da pessoa.",
      options: { "off": "Desativado", "read": "Somente leitura", "change": "Pode alterar" },
    },
    "copilot.agentAppSites": {
      label: "Acesso do agente a “Sites”",
      description: "Escolha o acesso do agente pessoal a “Sites” (sem acesso, somente leitura ou edição). Ele nunca excede as permissões da pessoa.",
      options: { "off": "Desativado", "read": "Somente leitura", "change": "Pode alterar" },
    },
    "copilot.agentAppAutomation": {
      label: "Acesso do agente a “Fluxos”",
      description: "Escolha o acesso do agente pessoal a “Fluxos” (sem acesso, somente leitura ou edição). Ele nunca excede as permissões da pessoa.",
      options: { "off": "Desativado", "read": "Somente leitura", "change": "Pode alterar" },
    },
    "copilot.agentAppKnowledge": {
      label: "Acesso do agente a “Conhecimento”",
      description: "Escolha o acesso do agente pessoal a “Conhecimento” (sem acesso, somente leitura ou edição). Ele nunca excede as permissões da pessoa.",
      options: { "off": "Desativado", "read": "Somente leitura", "change": "Pode alterar" },
    },
    "copilot.agentAppMedia": {
      label: "Acesso do agente a “Imagens e vídeos”",
      description: "Escolha o acesso do agente pessoal a “Imagens e vídeos” (sem acesso, somente leitura ou edição). Ele nunca excede as permissões da pessoa.",
      options: { "off": "Desativado", "read": "Somente leitura", "change": "Pode alterar" },
    },
    "copilot.agentHosts": {
      label: "Reuniões conduzidas por agentes",
      description: "Permite designar o agente pessoal para conduzir uma reunião própria. Fica ativo até que um nível superior o desative. Nesse caso, a designação é desabilitada e esta regra é exibida.",
    },
    "copilot.agentAttends": {
      label: "Participação do agente em caso de ausência",
      description: "Permite que o agente pessoal participe de uma reunião no lugar da pessoa ausente. Ativado, a menos que um nível superior desative a opção.",
    },
    "copilot.agentManagesSpaces": {
      label: "Gerenciamento de espaços por agentes",
      description: "Permite designar um agente pessoal para gerenciar um espaço no Chat. Ativado, a menos que um nível superior desative a opção.",
    },
    "copilot.agentNames": {
      label: "Nomes sugeridos para agentes",
      description: "Esta lista de nomes para novos agentes substitui as listas por idioma do espaço de trabalho. Nomes de membros nunca são sugeridos.",
    },
    "copilot.agentDailyBudget": {
      label: "Orçamento diário do agente (chamadas ao modelo)",
      description: "Limite diário de chamadas autônomas ao modelo no fuso horário da pessoa. Ao esgotá-lo, o agente aguarda o dia seguinte, mas continua respondendo no Copilot. O padrão de 250 segue a cota diária do Gemini 2.5 Flash no nível gratuito da Gemini API do Google.",
    },
    "copilot.prepareMyMeetings": {
      label: "Preparar minhas reuniões",
      description: "Prepara um documento particular com fontes 30 minutos antes de uma reunião que você organiza ou da qual participa.",
    },
    "copilot.lightMeetingPreparation": {
      label: "Mostrar uma breve prévia da reunião",
      description: "Mostra até três pontos com fontes em um chat particular antes da reunião. Cria o documento de preparação editável só quando solicitado.",
    },
    "copilot.allowMeetingPreparation": {
      label: "Permitir preparação pessoal para reuniões",
      description: "Permite que funcionários ativem documentos particulares de preparação para as reuniões da própria agenda.",
    },
    "copilot.agentApprovalFlows": {
      label: "Aprovações delegadas ao meu agente",
      description: "Informe os IDs dos fluxos em que o agente aprovará as etapas atribuídas a você ou * para todos. A resposta identifica o agente. As regras da organização continuam valendo.",
    },
  },
  "ru-RU": {
    "copilot.agentExternalActions": {
      label: "Действия агента вне рабочей области",
      description: "Ограничивает действия агента за пределами рабочей области. Можно разрешить действие, требовать подтверждения или запретить его.",
      options: { "forbidden": "Запрещено", "ask": "Сначала спросить", "allowed": "Разрешено" },
    },
    "copilot.agentSubmitForms": {
      label: "Отправка форм агентом",
      description: "По умолчанию личный агент показывает ответ и запрашивает подтверждение перед отправкой формы от имени владельца. Отправку также можно разрешить или запретить.",
      options: { "forbidden": "Запрещено", "ask": "Сначала спросить", "allowed": "Разрешено" },
    },
    "copilot.agentHearsMeetings": {
      label: "Прослушивание встреч агентами (правило)",
      description: "Разрешает назначенному агенту слушать звонок в реальном времени. Включено, если не отключено на более высоком уровне.",
    },
    "copilot.agentHearsWithGuests": {
      label: "Прослушивание встреч с гостями агентами (правило)",
      description: "Разрешает назначенному агенту слушать звонок в реальном времени при гостях. Если отключить, агент не сможет слушать при гостях и прекратит прослушивание при входе гостя.",
    },
    "copilot.agentHostAdmit": {
      label: "Ведущий агент · Допуск участников из зала ожидания",
      description: "Предел полномочий агента для действия «Допуск участников из зала ожидания». Можно запретить, сначала спросить организатора или разрешить с его согласия.",
      options: { "never": "Никогда", "ask": "Сначала спросить", "free": "Разрешено с согласия организатора" },
    },
    "copilot.agentHostAgenda": {
      label: "Ведущий агент · Ведение повестки и заметок",
      description: "Предел полномочий агента для действия «Ведение повестки, перенос тем, запись решений и открытых вопросов». Можно запретить, сначала спросить организатора или разрешить с его согласия.",
      options: { "never": "Никогда", "ask": "Сначала спросить", "free": "Разрешено с согласия организатора" },
    },
    "copilot.agentHostEndCall": {
      label: "Ведущий агент · Завершение звонка для всех",
      description: "Предел полномочий агента для действия «Завершение звонка для всех». Можно запретить, сначала спросить организатора или разрешить с его согласия.",
      options: { "never": "Никогда", "ask": "Сначала спросить", "free": "Разрешено с согласия организатора" },
    },
    "copilot.agentHostLock": {
      label: "Ведущий агент · Блокировка встречи или изменение прав на трансляцию",
      description: "Предел полномочий агента для действия «Блокировка встречи или изменение прав на трансляцию». Можно запретить, сначала спросить организатора или разрешить с его согласия.",
      options: { "never": "Никогда", "ask": "Сначала спросить", "free": "Разрешено с согласия организатора" },
    },
    "copilot.agentHostMessage": {
      label: "Ведущий агент · Голосовые выступления и сообщения в чате звонка",
      description: "Предел полномочий агента для действия «Голосовые выступления и сообщения в чате звонка». Можно запретить, сначала спросить организатора или разрешить с его согласия.",
      options: { "never": "Никогда", "ask": "Сначала спросить", "free": "Разрешено с согласия организатора" },
    },
    "copilot.agentHostMute": {
      label: "Ведущий агент · Отключение микрофонов и опускание поднятых рук",
      description: "Предел полномочий агента для действия «Отключение микрофонов и опускание поднятых рук». Можно запретить, сначала спросить организатора или разрешить с его согласия.",
      options: { "never": "Никогда", "ask": "Сначала спросить", "free": "Разрешено с согласия организатора" },
    },
    "copilot.agentHostRecord": {
      label: "Ведущий агент · Запуск и остановка записи встречи",
      description: "Предел полномочий агента для действия «Запуск и остановка записи встречи». Можно запретить, сначала спросить организатора или разрешить с его согласия.",
      options: { "never": "Никогда", "ask": "Сначала спросить", "free": "Разрешено с согласия организатора" },
    },
    "copilot.agentHostRemoveParticipant": {
      label: "Ведущий агент · Удаление участников из звонка",
      description: "Предел полномочий агента для действия «Удаление участников из звонка». Можно запретить, сначала спросить организатора или разрешить с его согласия.",
      options: { "never": "Никогда", "ask": "Сначала спросить", "free": "Разрешено с согласия организатора" },
    },
    "copilot.agentOrganizationAgentSpaces": {
      label: "Агенты организации в пространствах",
      description: "Разрешает администратору назначить агента организации, выделенного этому пространству. Если отключить, можно назначать только личных агентов.",
    },
    "copilot.agentSpaceAdmit": {
      label: "Агент пространства · Одобрение заявок на вступление и предложение участников",
      description: "Предел полномочий агента для действия «Одобрение заявок или предложение участников в рамках правил приёма в пространство». Можно запретить, сначала спросить администратора или разрешить с его согласия.",
      options: { "never": "Никогда", "ask": "Сначала спросить", "free": "Разрешено с согласия администратора" },
    },
    "copilot.agentSpaceAnswer": {
      label: "Агент пространства · Ответы на вопросы и приветствие новых участников",
      description: "Предел полномочий агента для действия «Ответы на вопросы и приветствие новых участников». Можно запретить, сначала спросить администратора или разрешить с его согласия.",
      options: { "never": "Никогда", "ask": "Сначала спросить", "free": "Разрешено с согласия администратора" },
    },
    "copilot.agentSpaceDecisionLog": {
      label: "Агент пространства · Внесение решений в журнал пространства",
      description: "Предел полномочий агента для действия «Внесение решений в журнал пространства». Можно запретить, сначала спросить администратора или разрешить с его согласия.",
      options: { "never": "Никогда", "ask": "Сначала спросить", "free": "Разрешено с согласия администратора" },
    },
    "copilot.agentSpaceManagedMode": {
      label: "Режим управления для агентов пространств",
      description: "Разрешает администраторам включить режим управления, чтобы агент пространства действовал без упоминаний. Если отключить, агент отвечает только на упоминания.",
    },
    "copilot.agentSpacePin": {
      label: "Агент пространства · Закрепление и открепление сообщений",
      description: "Предел полномочий агента для действия «Закрепление и открепление сообщений». Можно запретить, сначала спросить администратора или разрешить с его согласия.",
      options: { "never": "Никогда", "ask": "Сначала спросить", "free": "Разрешено с согласия администратора" },
    },
    "copilot.agentSpaceSummaries": {
      label: "Агент пространства · Публикация сводок пространства и итогов обсуждений",
      description: "Предел полномочий агента для действия «Публикация сводок пространства и итогов обсуждений». Можно запретить, сначала спросить администратора или разрешить с его согласия.",
      options: { "never": "Никогда", "ask": "Сначала спросить", "free": "Разрешено с согласия администратора" },
    },
    "copilot.agentSpaceTodos": {
      label: "Агент пространства · Предложение личных задач и отправка напоминаний",
      description: "Предел полномочий агента для действия «Предложение личных задач и отправка напоминаний». Можно запретить, сначала спросить администратора или разрешить с его согласия.",
      options: { "never": "Никогда", "ask": "Сначала спросить", "free": "Разрешено с согласия администратора" },
    },
    "copilot.agentWakeConcurrency": {
      label: "Одновременные проактивные запуски на организацию",
      description: "Число одновременных задач проактивного запуска организации в очереди copilot.agents (по умолчанию 4, не более 64). Увеличьте, если команды используют интервал 1 минута.",
    },
    "copilot.agentWakeMinMinutes": {
      label: "Минимальный интервал активации (минуты)",
      description: "Минимальный интервал инициативных проверок (1–1440 минут, по умолчанию 10). На нижних уровнях минимум можно только увеличить. Задайте его для организации, например 1, чтобы отделы, группы и сотрудники могли сократить интервал до этого предела.",
    },
    "copilot.agentWakeMinutes": {
      label: "Интервал проверок агента (минуты)",
      description: "Интервал проверок в рабочие часы (от 1 до 1440 минут, по умолчанию 10). Без разрешения сверху на нижних уровнях можно только снизить частоту.",
    },
    "copilot.agentWakeSchedule": {
      label: "Плановые проверки агента",
      description: "Как часто личные агенты проверяют задачи в рабочие часы каждого сотрудника. Их также могут активировать связанные события в рабочей области.",
    },
    "copilot.callBargeInMs": {
      label: "Длительность речи для прерывания агента (мс)",
      description: "Сколько нужно говорить, чтобы прервать ведущего агента. Так короткие шумы не прервут его речь.",
    },
    "copilot.callSpeakingShare": {
      label: "Предельная доля речи агента (%)",
      description: "Максимальная доля времени речи ведущего агента в процентах без учёта презентаций.",
    },
    "copilot.callTurnPauseMs": {
      label: "Пауза перед речью в звонке (мс)",
      description: "Сколько миллисекунд ведущий агент ждёт после окончания речи участника, прежде чем заговорить.",
    },
    "copilot.callUnpromptedCooldownSeconds": {
      label: "Пауза между самостоятельными репликами агента (секунды)",
      description: "Минимальное число секунд между самостоятельными репликами ведущего агента в звонке (AGH-032).",
    },
    "copilot.callUnpromptedPerHour": {
      label: "Самостоятельные реплики ведущего агента в час",
      description: "Сколько раз в час ведущий агент может сам взять слово в одном звонке (AGH-032). На прямые вопросы он по-прежнему отвечает.",
    },
    "copilot.maxTurns": {
      label: "Вызовы модели на один ответ",
      description: "Сколько раз Copilot может вызвать модель для ответа на один запрос. После каждого вызова запускаются запрошенные инструменты. По умолчанию 10, как у max_turns в OpenAI Agents SDK. Организация может снизить предел.",
    },
    "copilot.meetingRecaps": {
      label: "Обзоры пропущенных встреч",
      description: "Если вы пропустили встречу, на которую вас пригласили, и можете читать протокол, ваш агент рабочей области пришлёт личную сводку, как только протокол будет готов.",
    },
    "copilot.policy": {
      label: "Правила организации для помощника",
      description: "Все помощники организации следуют этим инструкциям о конфиденциальности и работе с данными клиентов в первую очередь. Личный файл agent.md не может их изменить. Они не дают прав доступа.",
    },
    "copilot.profile": {
      label: "Инструкции",
      description: "Инструкции для помощника в формате Markdown составляют основное содержимое agent.md. Они описывают, кому и как он помогает и что предпочитает. Инструкции не дают прав доступа и не включают инструменты.",
    },
    "copilot.profile.language": {
      label: "Язык ответов",
      description: "Языковой тег для ответов, например en-US или zh-CN. Если поле пустое, помощник отвечает на языке вопроса.",
    },
    "copilot.profile.name": {
      label: "Имя помощника",
      description: "Имя, которым представляется помощник. По умолчанию задаётся организацией. Если нет блокировки, каждый может выбрать своё.",
    },
    "copilot.profile.style": {
      label: "Стиль",
      description: "Стиль ответов помощника — сбалансированный, краткий, подробный, дружелюбный или официальный.",
      options: { "balanced": "Сбалансированный", "concise": "Краткий", "detailed": "Подробный", "friendly": "Дружелюбный", "formal": "Официальный" },
    },
    "copilot.readAloud": {
      label: "Озвучивать ответы Copilot",
      description: "Озвучивает новые ответы Copilot сразу после получения с помощью голосовой модели организации или голоса устройства, если разрешены локальные движки. Включается самим пользователем. Кнопка под ответом позволяет прослушать его в любом случае.",
    },
    "copilot.retentionDays": {
      label: "Срок хранения бесед (дни)",
      description: "Срок хранения после последнего обмена сообщениями с Copilot. По умолчанию 548 дней, то есть 18 месяцев, в течение которых Google хранит историю действий в приложениях Gemini, если не выбран другой срок.",
    },
    "copilot.pendingChanges.ownRequests": {
      label: "Правки документов по запросу личному секретарю",
      description: "Правки, заказанные личному секретарю в беседе, сразу записываются с отменой в один шаг (direct) или поступают в рабочее дерево для подтверждения (pending). На нижних уровнях правило можно только ужесточить.",
      options: { "pending": "Изменения на проверке (рабочее дерево)", "direct": "Изменять напрямую с отменой в один шаг" },
    },
    "copilot.pendingChanges.autonomous": {
      label: "Самостоятельная правка документов агентом",
      description: "Самостоятельные правки личных документов секретарём или личным процессом идут в рабочее дерево на подтверждение (по умолчанию pending) или при разрешении записываются сразу (direct). Правки внешних агентов MCP, OAuth и браузера, а также правки на общих дисках всегда идут в дерево. Ниже уровня организации правило можно только ужесточить.",
      options: { "pending": "Изменения на проверке (рабочее дерево)", "direct": "Изменять напрямую, если правила разрешают" },
    },
    "copilot.pendingChanges.detailDeleteCells": {
      label: "Порог удаления ячеек для подробной проверки",
      description: "Если число удаляемых ячеек таблицы в ожидающем изменении превышает порог (по умолчанию 50), перед подтверждением нужно открыть подробности. На нижних уровнях порог можно только уменьшить.",
    },
    "copilot.pendingChanges.detailDeleteParagraphs": {
      label: "Порог удаления абзацев для подробной проверки",
      description: "Если число удаляемых абзацев документа в ожидающем изменении превышает порог (по умолчанию 10), перед подтверждением нужно открыть подробности. На нижних уровнях порог можно только уменьшить.",
    },
    "copilot.personalSkills": {
      label: "Собственные навыки пользователей",
      description: "Разрешает использовать собственные навыки агента рабочей области в Copilot и на шагах «Спросить» в процессах. При отключении они остаются на Диске, но не используются. Навыки, опубликованные организацией, не затрагиваются.",
    },
    "copilot.agentAutonomy": {
      label: "Самостоятельность агента",
      description: "Когда агенту нужно подтверждение (WSA-011). В режиме suggest он только предлагает действия, в forMe выполняет то, что касается лишь владельца, и предлагает остальное. В forMeAndOthers он действует и в отношении других по правилам владельца. Каждый уровень может ограничить или зафиксировать выбор нижних уровней. По умолчанию действует forMe.",
      options: { "suggest": "Предложить", "forMe": "Для меня", "forMeAndOthers": "Для меня и других по моим правилам" },
    },
    "copilot.agentProactive": {
      label: "Проактивный режим агента",
      description: "Разрешает личному агенту помимо ответов в Copilot действовать самостоятельно по расписанию и при наступлении событий. Включено, если не отключено на более высоком уровне.",
    },
    "copilot.agentMemory": {
      label: "Память агента",
      description: "Может ли личный агент вести заметки о работе и предпочтениях владельца. Владелец может читать, исправлять и удалять их.",
    },
    "copilot.agentReadActions": {
      label: "Чтение агентом",
      description: "Может ли личный агент вызывать функции только для чтения? Можно разрешить действие, требовать подтверждения или запретить его.",
      options: { "forbidden": "Запрещено", "ask": "Сначала спросить", "allowed": "Разрешено" },
    },
    "copilot.agentWriteActions": {
      label: "Изменения агентом",
      description: "Может ли личный агент использовать функции, меняющие рабочую область? Можно разрешить действие, требовать подтверждения или запретить его.",
      options: { "forbidden": "Запрещено", "ask": "Сначала спросить", "allowed": "Разрешено" },
    },
    "copilot.agentDestructiveActions": {
      label: "Необратимые действия агента",
      description: "Перед необратимыми действиями, например безвозвратным удалением, личный агент по умолчанию запрашивает подтверждение. Их можно запретить.",
      options: { "forbidden": "Запрещено", "ask": "Сначала спросить", "allowed": "Разрешено" },
    },
    "copilot.agentOutsideMail": {
      label: "Письма агента за пределы организации",
      description: "Может ли личный агент отправлять письма за пределы организации? Можно разрешить действие, требовать подтверждения или запретить его.",
      options: { "forbidden": "Запрещено", "ask": "Сначала спросить", "allowed": "Разрешено" },
    },
    "copilot.agentSpeaksChat": {
      label: "Агент · Сообщения в чате от имени владельца",
      description: "Право личного агента «Сообщения в чате от имени владельца». Можно разрешить действие, требовать подтверждения или запретить его. В режиме «Для меня» действия, затрагивающие других, по-прежнему только предлагаются.",
      options: { "forbidden": "Запрещено", "ask": "Сначала спросить", "allowed": "Разрешено" },
    },
    "copilot.agentSpeaksMail": {
      label: "Агент · Письма от имени владельца",
      description: "Право личного агента «Письма от имени владельца». Можно разрешить действие, требовать подтверждения или запретить его. В режиме «Для меня» действия, затрагивающие других, по-прежнему только предлагаются.",
      options: { "forbidden": "Запрещено", "ask": "Сначала спросить", "allowed": "Разрешено" },
    },
    "copilot.agentSpeaksInvitations": {
      label: "Агент · Приглашения от имени владельца",
      description: "Право личного агента «Приглашения от имени владельца». Можно разрешить действие, требовать подтверждения или запретить его. В режиме «Для меня» действия, затрагивающие других, по-прежнему только предлагаются.",
      options: { "forbidden": "Запрещено", "ask": "Сначала спросить", "allowed": "Разрешено" },
    },
    "copilot.agentSpeaksComments": {
      label: "Агент · Комментарии от имени владельца",
      description: "Право личного агента «Комментарии от имени владельца». Можно разрешить действие, требовать подтверждения или запретить его. В режиме «Для меня» действия, затрагивающие других, по-прежнему только предлагаются.",
      options: { "forbidden": "Запрещено", "ask": "Сначала спросить", "allowed": "Разрешено" },
    },
    "copilot.agentAppDrive": {
      label: "Доступ агента к разделу «Диск»",
      description: "Выберите уровень доступа личного агента к разделу «Диск» (нет доступа, только чтение или изменение). Права агента не превышают прав владельца.",
      options: { "off": "Выкл.", "read": "Только чтение", "change": "Можно изменять" },
    },
    "copilot.agentAppOffice": {
      label: "Доступ агента к разделу «Документы, таблицы и презентации»",
      description: "Выберите уровень доступа личного агента к разделу «Документы, таблицы и презентации» (нет доступа, только чтение или изменение). Права агента не превышают прав владельца.",
      options: { "off": "Выкл.", "read": "Только чтение", "change": "Можно изменять" },
    },
    "copilot.agentAppChat": {
      label: "Доступ агента к разделу «Chat»",
      description: "Выберите уровень доступа личного агента к разделу «Chat» (нет доступа, только чтение или изменение). Права агента не превышают прав владельца.",
      options: { "off": "Выкл.", "read": "Только чтение", "change": "Можно изменять" },
    },
    "copilot.agentAppMail": {
      label: "Доступ агента к разделу «Почта»",
      description: "Выберите уровень доступа личного агента к разделу «Почта» (нет доступа, только чтение или изменение). Права агента не превышают прав владельца.",
      options: { "off": "Выкл.", "read": "Только чтение", "change": "Можно изменять" },
    },
    "copilot.agentAppCalendar": {
      label: "Доступ агента к разделу «Календарь»",
      description: "Выберите уровень доступа личного агента к разделу «Календарь» (нет доступа, только чтение или изменение). Права агента не превышают прав владельца.",
      options: { "off": "Выкл.", "read": "Только чтение", "change": "Можно изменять" },
    },
    "copilot.agentAppContacts": {
      label: "Доступ агента к разделу «Контакты»",
      description: "Выберите уровень доступа личного агента к разделу «Контакты» (нет доступа, только чтение или изменение). Права агента не превышают прав владельца.",
      options: { "off": "Выкл.", "read": "Только чтение", "change": "Можно изменять" },
    },
    "copilot.agentAppMeet": {
      label: "Доступ агента к разделу «Meet»",
      description: "Выберите уровень доступа личного агента к разделу «Meet» (нет доступа, только чтение или изменение). Права агента не превышают прав владельца.",
      options: { "off": "Выкл.", "read": "Только чтение", "change": "Можно изменять" },
    },
    "copilot.agentAppSites": {
      label: "Доступ агента к разделу «Сайты»",
      description: "Выберите уровень доступа личного агента к разделу «Сайты» (нет доступа, только чтение или изменение). Права агента не превышают прав владельца.",
      options: { "off": "Выкл.", "read": "Только чтение", "change": "Можно изменять" },
    },
    "copilot.agentAppAutomation": {
      label: "Доступ агента к разделу «Потоки»",
      description: "Выберите уровень доступа личного агента к разделу «Потоки» (нет доступа, только чтение или изменение). Права агента не превышают прав владельца.",
      options: { "off": "Выкл.", "read": "Только чтение", "change": "Можно изменять" },
    },
    "copilot.agentAppKnowledge": {
      label: "Доступ агента к разделу «Знания»",
      description: "Выберите уровень доступа личного агента к разделу «Знания» (нет доступа, только чтение или изменение). Права агента не превышают прав владельца.",
      options: { "off": "Выкл.", "read": "Только чтение", "change": "Можно изменять" },
    },
    "copilot.agentAppMedia": {
      label: "Доступ агента к разделу «Изображения и видео»",
      description: "Выберите уровень доступа личного агента к разделу «Изображения и видео» (нет доступа, только чтение или изменение). Права агента не превышают прав владельца.",
      options: { "off": "Выкл.", "read": "Только чтение", "change": "Можно изменять" },
    },
    "copilot.agentHosts": {
      label: "Проведение встреч агентами",
      description: "Разрешает поручить личному агенту проведение своей встречи. Если на уровне выше это не отключено, опция включена. При отключении назначение недоступно и показано это правило.",
    },
    "copilot.agentAttends": {
      label: "Участие агента во встречах вместо владельца",
      description: "Разрешает личному агенту присутствовать на встрече вместо отсутствующего владельца. Включено, если не отключено на более высоком уровне.",
    },
    "copilot.agentManagesSpaces": {
      label: "Управление пространствами агентами",
      description: "Разрешает поручить личному агенту управление пространством в чате. Включено, если не отключено на более высоком уровне.",
    },
    "copilot.agentNames": {
      label: "Предлагаемые имена агентов",
      description: "Этот список имён для новых агентов заменяет языковые списки рабочей области. Имена участников не предлагаются.",
    },
    "copilot.agentDailyBudget": {
      label: "Дневной лимит агента (вызовы модели)",
      description: "Дневной лимит самостоятельных вызовов модели в часовом поясе владельца. Исчерпав его, агент ждёт следующего дня, но продолжает отвечать в Copilot. По умолчанию 250, по дневной квоте Gemini 2.5 Flash в бесплатном тарифе Gemini API от Google.",
    },
    "copilot.prepareMyMeetings": {
      label: "Готовить мои встречи",
      description: "За 30 минут до встречи, которую вы организуете или посещаете, создаёт личный документ со ссылками на источники.",
    },
    "copilot.lightMeetingPreparation": {
      label: "Показывать краткий обзор до встречи",
      description: "Перед встречей показывает в личном чате до трёх тезисов с источниками. Редактируемый документ для подготовки создаётся только по запросу.",
    },
    "copilot.allowMeetingPreparation": {
      label: "Разрешить личную подготовку к встречам",
      description: "Разрешает сотрудникам включать личные документы для подготовки к встречам в своём календаре.",
    },
    "copilot.agentApprovalFlows": {
      label: "Согласования, порученные моему агенту",
      description: "Укажите ID процессов, в которых агент одобряет порученные вам этапы, или * для всех. В ответе будет указано, что согласование дал агент. Правила организации по-прежнему действуют.",
    },
  },
  "pl-PL": {
    "copilot.agentExternalActions": {
      label: "Działania agenta poza obszarem roboczym",
      description: "Ogranicza działania agenta poza obszarem roboczym. Możesz zezwolić na działanie, wymagać potwierdzenia lub go zabronić.",
      options: { "forbidden": "Zabronione", "ask": "Najpierw zapytaj", "allowed": "Dozwolone" },
    },
    "copilot.agentSubmitForms": {
      label: "Przesyłanie formularzy przez agenta",
      description: "Domyślnie osobisty agent pokazuje odpowiedź i prosi o potwierdzenie przed przesłaniem formularza w imieniu właściciela. Możesz też zezwolić na wysyłkę lub jej zabronić.",
      options: { "forbidden": "Zabronione", "ask": "Najpierw zapytaj", "allowed": "Dozwolone" },
    },
    "copilot.agentHearsMeetings": {
      label: "Słuchanie spotkań przez agentów (reguła)",
      description: "Pozwala wyznaczonemu agentowi słuchać trwającej rozmowy. Opcja jest włączona, chyba że wyłączono ją na wyższym poziomie.",
    },
    "copilot.agentHearsWithGuests": {
      label: "Słuchanie spotkań z gośćmi przez agentów (reguła)",
      description: "Pozwala wyznaczonemu agentowi słuchać rozmowy na żywo przy gościach. Po wyłączeniu obecność gości uniemożliwia słuchanie, a dołączenie gościa je przerywa.",
    },
    "copilot.agentHostAdmit": {
      label: "Agent prowadzący · Wpuszczanie uczestników z poczekalni",
      description: "Maksymalne uprawnienia agenta do działania „Wpuszczanie uczestników z poczekalni”. Możesz zabronić, wymagać wcześniejszego zapytania prowadzącego lub pozwolić za jego zgodą.",
      options: { "never": "Nigdy", "ask": "Najpierw zapytaj", "free": "Dozwolone za zgodą prowadzącego" },
    },
    "copilot.agentHostAgenda": {
      label: "Agent prowadzący · Zarządzanie porządkiem spotkania i notatkami",
      description: "Maksymalne uprawnienia agenta do działania „Realizowanie porządku spotkania, odkładanie tematów oraz zapisywanie decyzji i otwartych pytań”. Możesz zabronić, wymagać wcześniejszego zapytania prowadzącego lub pozwolić za jego zgodą.",
      options: { "never": "Nigdy", "ask": "Najpierw zapytaj", "free": "Dozwolone za zgodą prowadzącego" },
    },
    "copilot.agentHostEndCall": {
      label: "Agent prowadzący · Kończenie rozmowy dla wszystkich",
      description: "Maksymalne uprawnienia agenta do działania „Kończenie rozmowy dla wszystkich”. Możesz zabronić, wymagać wcześniejszego zapytania prowadzącego lub pozwolić za jego zgodą.",
      options: { "never": "Nigdy", "ask": "Najpierw zapytaj", "free": "Dozwolone za zgodą prowadzącego" },
    },
    "copilot.agentHostLock": {
      label: "Agent prowadzący · Blokowanie spotkania lub zmiana uprawnień do nadawania",
      description: "Maksymalne uprawnienia agenta do działania „Blokowanie spotkania lub zmiana uprawnień do nadawania”. Możesz zabronić, wymagać wcześniejszego zapytania prowadzącego lub pozwolić za jego zgodą.",
      options: { "never": "Nigdy", "ask": "Najpierw zapytaj", "free": "Dozwolone za zgodą prowadzącego" },
    },
    "copilot.agentHostMessage": {
      label: "Agent prowadzący · Zabieranie głosu i pisanie na czacie rozmowy",
      description: "Maksymalne uprawnienia agenta do działania „Zabieranie głosu i pisanie na czacie rozmowy”. Możesz zabronić, wymagać wcześniejszego zapytania prowadzącego lub pozwolić za jego zgodą.",
      options: { "never": "Nigdy", "ask": "Najpierw zapytaj", "free": "Dozwolone za zgodą prowadzącego" },
    },
    "copilot.agentHostMute": {
      label: "Agent prowadzący · Wyciszanie uczestników i opuszczanie podniesionych rąk",
      description: "Maksymalne uprawnienia agenta do działania „Wyciszanie uczestników i opuszczanie podniesionych rąk”. Możesz zabronić, wymagać wcześniejszego zapytania prowadzącego lub pozwolić za jego zgodą.",
      options: { "never": "Nigdy", "ask": "Najpierw zapytaj", "free": "Dozwolone za zgodą prowadzącego" },
    },
    "copilot.agentHostRecord": {
      label: "Agent prowadzący · Rozpoczynanie i zatrzymywanie nagrywania spotkania",
      description: "Maksymalne uprawnienia agenta do działania „Rozpoczynanie i zatrzymywanie nagrywania spotkania”. Możesz zabronić, wymagać wcześniejszego zapytania prowadzącego lub pozwolić za jego zgodą.",
      options: { "never": "Nigdy", "ask": "Najpierw zapytaj", "free": "Dozwolone za zgodą prowadzącego" },
    },
    "copilot.agentHostRemoveParticipant": {
      label: "Agent prowadzący · Usuwanie uczestników z rozmowy",
      description: "Maksymalne uprawnienia agenta do działania „Usuwanie uczestników z rozmowy”. Możesz zabronić, wymagać wcześniejszego zapytania prowadzącego lub pozwolić za jego zgodą.",
      options: { "never": "Nigdy", "ask": "Najpierw zapytaj", "free": "Dozwolone za zgodą prowadzącego" },
    },
    "copilot.agentOrganizationAgentSpaces": {
      label: "Agenci organizacji w pokojach",
      description: "Pozwala menedżerowi wyznaczyć agenta organizacji przypisanego do tego pokoju. Po wyłączeniu można wyznaczać tylko agentów osobistych.",
    },
    "copilot.agentSpaceAdmit": {
      label: "Agent pokoju · Przyjmowanie próśb o dołączenie i proponowanie członków",
      description: "Maksymalne uprawnienia agenta do działania „Przyjmowanie próśb lub proponowanie członków zgodnie z zasadami przyjmowania do pokoju”. Możesz zabronić, wymagać wcześniejszego zapytania menedżera lub pozwolić za jego zgodą.",
      options: { "never": "Nigdy", "ask": "Najpierw zapytaj", "free": "Dozwolone za zgodą menedżera" },
    },
    "copilot.agentSpaceAnswer": {
      label: "Agent pokoju · Odpowiadanie na pytania i witanie nowych członków",
      description: "Maksymalne uprawnienia agenta do działania „Odpowiadanie na pytania i witanie nowych członków”. Możesz zabronić, wymagać wcześniejszego zapytania menedżera lub pozwolić za jego zgodą.",
      options: { "never": "Nigdy", "ask": "Najpierw zapytaj", "free": "Dozwolone za zgodą menedżera" },
    },
    "copilot.agentSpaceDecisionLog": {
      label: "Agent pokoju · Zapisywanie decyzji w dzienniku pokoju",
      description: "Maksymalne uprawnienia agenta do działania „Zapisywanie decyzji w dzienniku pokoju”. Możesz zabronić, wymagać wcześniejszego zapytania menedżera lub pozwolić za jego zgodą.",
      options: { "never": "Nigdy", "ask": "Najpierw zapytaj", "free": "Dozwolone za zgodą menedżera" },
    },
    "copilot.agentSpaceManagedMode": {
      label: "Tryb zarządzany agentów pokoju",
      description: "Pozwala menedżerom włączyć tryb zarządzany, by agent pokoju działał bez wzmianki. Po wyłączeniu agent reaguje tylko na wzmianki.",
    },
    "copilot.agentSpacePin": {
      label: "Agent pokoju · Przypinanie i odpinanie wiadomości",
      description: "Maksymalne uprawnienia agenta do działania „Przypinanie i odpinanie wiadomości”. Możesz zabronić, wymagać wcześniejszego zapytania menedżera lub pozwolić za jego zgodą.",
      options: { "never": "Nigdy", "ask": "Najpierw zapytaj", "free": "Dozwolone za zgodą menedżera" },
    },
    "copilot.agentSpaceSummaries": {
      label: "Agent pokoju · Publikowanie podsumowań pokoju i wniosków z wątków",
      description: "Maksymalne uprawnienia agenta do działania „Publikowanie podsumowań pokoju i wniosków z wątków”. Możesz zabronić, wymagać wcześniejszego zapytania menedżera lub pozwolić za jego zgodą.",
      options: { "never": "Nigdy", "ask": "Najpierw zapytaj", "free": "Dozwolone za zgodą menedżera" },
    },
    "copilot.agentSpaceTodos": {
      label: "Agent pokoju · Proponowanie zadań osobistych i publikowanie przypomnień",
      description: "Maksymalne uprawnienia agenta do działania „Proponowanie zadań osobistych i publikowanie przypomnień”. Możesz zabronić, wymagać wcześniejszego zapytania menedżera lub pozwolić za jego zgodą.",
      options: { "never": "Nigdy", "ask": "Najpierw zapytaj", "free": "Dozwolone za zgodą menedżera" },
    },
    "copilot.agentWakeConcurrency": {
      label: "Jednoczesne proaktywne wybudzenia na organizację",
      description: "Limit równoczesnych zadań proaktywnego wybudzania organizacji w kolejce copilot.agents (domyślnie 4, najwyżej 64). Zwiększ go, gdy zespoły używają odstępu 1 minuty.",
    },
    "copilot.agentWakeMinMinutes": {
      label: "Minimalny dozwolony odstęp między wybudzeniami (minuty)",
      description: "Minimalny odstęp między samoczynnymi kontrolami (1–1440 minut, domyślnie 10). Niższe poziomy mogą tylko zwiększyć minimum. Ustaw je w organizacji np. na 1, aby działy, grupy i osoby mogły skrócić odstęp do tej granicy.",
    },
    "copilot.agentWakeMinutes": {
      label: "Odstęp między kontrolami agenta (minuty)",
      description: "Odstęp między kontrolami w godzinach pracy (od 1 do 1440 minut, domyślnie 10). Bez zgody wyższego poziomu niższe poziomy mogą tylko zmniejszać częstotliwość.",
    },
    "copilot.agentWakeSchedule": {
      label: "Zaplanowane kontrole agenta",
      description: "Jak często agenci osobiści sprawdzają zadania w godzinach pracy danego pracownika. Mogą ich też budzić istotne zdarzenia w obszarze roboczym.",
    },
    "copilot.callBargeInMs": {
      label: "Czas mówienia potrzebny do przerwania agentowi (ms)",
      description: "Jak długo trzeba mówić, aby przerwać agentowi prowadzącemu. Dzięki temu krótkie odgłosy go nie przerywają.",
    },
    "copilot.callSpeakingShare": {
      label: "Maksymalny udział agenta w rozmowie (%)",
      description: "Maksymalny procent czasu wypowiedzi agenta prowadzącego poza prezentacjami.",
    },
    "copilot.callTurnPauseMs": {
      label: "Przerwa przed zabraniem głosu (ms)",
      description: "Ile milisekund agent prowadzący czeka po zakończeniu wypowiedzi uczestnika, zanim sam zabierze głos.",
    },
    "copilot.callUnpromptedCooldownSeconds": {
      label: "Przerwa między samodzielnymi wypowiedziami agenta (sekundy)",
      description: "Minimalna liczba sekund między samodzielnymi wypowiedziami agenta prowadzącego w rozmowie (AGH-032).",
    },
    "copilot.callUnpromptedPerHour": {
      label: "Samodzielne wypowiedzi agenta prowadzącego na godzinę",
      description: "Ile razy na godzinę agent prowadzący może sam zabrać głos w tej samej rozmowie (AGH-032). Nadal odpowiada na bezpośrednie pytania.",
    },
    "copilot.maxTurns": {
      label: "Wywołania modelu na odpowiedź",
      description: "Maksymalna liczba wywołań modelu przez Copilot dla jednego polecenia. Po każdym wywołaniu uruchamiane są wskazane narzędzia. Domyślnie 10 jak w max_turns w OpenAI Agents SDK. Organizacja może obniżyć limit.",
    },
    "copilot.meetingRecaps": {
      label: "Podsumowania opuszczonych spotkań",
      description: "Jeśli nie udało Ci się wziąć udziału w spotkaniu mimo zaproszenia i masz dostęp do protokołu, agent obszaru roboczego wyśle Ci prywatne podsumowanie, gdy protokół będzie gotowy.",
    },
    "copilot.policy": {
      label: "Zasady organizacji dotyczące asystenta",
      description: "Wszyscy asystenci organizacji stosują te instrukcje w pierwszej kolejności, np. w kwestii poufności i danych klientów. Osobisty plik agent.md nie może ich zmienić. Nie przyznają dostępu.",
    },
    "copilot.profile": {
      label: "Instrukcje",
      description: "Instrukcje dla asystenta w formacie Markdown stanowią treść pliku agent.md. Określają, komu pomaga, jak działa i co preferuje. Nie przyznają dostępu ani nie włączają narzędzi.",
    },
    "copilot.profile.language": {
      label: "Język odpowiedzi",
      description: "Tag języka odpowiedzi, np. en-US lub zh-CN. Puste pole oznacza odpowiedź w języku pytania.",
    },
    "copilot.profile.name": {
      label: "Nazwa asystenta",
      description: "Nazwa, którą przedstawia się asystent. Domyślnie ustala ją organizacja. Każdy może ją zmienić, o ile nie jest zablokowana.",
    },
    "copilot.profile.style": {
      label: "Styl",
      description: "Styl pisania asystenta — wyważony, zwięzły, szczegółowy, przyjazny lub formalny.",
      options: { "balanced": "Wyważony", "concise": "Zwięzły", "detailed": "Szczegółowy", "friendly": "Przyjazny", "formal": "Formalny" },
    },
    "copilot.readAloud": {
      label: "Odczytuj odpowiedzi Copilot na głos",
      description: "Czyta nowe odpowiedzi Copilot po otrzymaniu, używając modelu głosowego organizacji lub głosu urządzenia, jeśli dozwolone są lokalne silniki. Każda osoba włącza opcję samodzielnie. Przycisk pod odpowiedzią zawsze pozwala jej posłuchać.",
    },
    "copilot.retentionDays": {
      label: "Przechowywanie rozmów (dni)",
      description: "Czas przechowywania po ostatniej wymianie wiadomości z Copilot. Domyślnie 548 dni, czyli 18 miesięcy, przez które Google przechowuje aktywność w aplikacjach Gemini, o ile nie wybrano inaczej.",
    },
    "copilot.pendingChanges.ownRequests": {
      label: "Zmiany dokumentów zlecone osobistemu asystentowi",
      description: "Zmiany zlecone asystentowi bezpośrednio w rozmowie są zapisywane z możliwością cofnięcia w jednym kroku (direct) lub trafiają do drzewa roboczego do potwierdzenia (pending). Niższe poziomy mogą tylko zaostrzyć regułę.",
      options: { "pending": "Zmiany do potwierdzenia (drzewo robocze)", "direct": "Zapis bezpośredni z cofnięciem w jednym kroku" },
    },
    "copilot.pendingChanges.autonomous": {
      label: "Samodzielne zmiany dokumentów przez agenta",
      description: "Samodzielne zmiany dokumentów osobistych przez asystenta lub przepływ osobisty trafiają do drzewa roboczego do potwierdzenia (domyślnie pending) albo są zapisywane, jeśli reguły pozwalają (direct). Zmiany zewnętrznych agentów MCP, OAuth i przeglądarki oraz zmiany na dyskach współdzielonych zawsze trafiają do drzewa. Poniżej organizacji można tylko zaostrzyć regułę.",
      options: { "pending": "Zmiany do potwierdzenia (drzewo robocze)", "direct": "Zapis bezpośredni, jeśli reguły pozwalają" },
    },
    "copilot.pendingChanges.detailDeleteCells": {
      label: "Próg usuwania komórek wymagający sprawdzenia szczegółów",
      description: "Gdy oczekująca zmiana usuwa więcej komórek arkusza niż ten próg (domyślnie 50), przed potwierdzeniem trzeba otworzyć szczegóły. Niższe poziomy mogą tylko obniżyć ten próg.",
    },
    "copilot.pendingChanges.detailDeleteParagraphs": {
      label: "Próg usuwania akapitów wymagający sprawdzenia szczegółów",
      description: "Gdy oczekująca zmiana usuwa więcej akapitów dokumentu niż ten próg (domyślnie 10), przed potwierdzeniem trzeba otworzyć szczegóły. Niższe poziomy mogą tylko obniżyć ten próg.",
    },
    "copilot.personalSkills": {
      label: "Własne umiejętności użytkowników",
      description: "Pozwala korzystać z własnych umiejętności agenta obszaru roboczego w Copilot i krokach „Zapytaj” w przepływach. Po wyłączeniu pozostają na Dysku i nie są używane. Nie wpływa to na umiejętności opublikowane przez organizację.",
    },
    "copilot.agentAutonomy": {
      label: "Samodzielność agenta",
      description: "Określa, kiedy agent ma pytać o zgodę (WSA-011). W trybie suggest tylko proponuje działania. W forMe wykonuje te dotyczące wyłącznie właściciela, a pozostałe proponuje. W forMeAndOthers działa też wobec innych zgodnie z regułami właściciela. Każdy poziom może ograniczyć lub zablokować wybór niższych poziomów. Domyślnie obowiązuje forMe.",
      options: { "suggest": "Zaproponuj", "forMe": "Dla mnie", "forMeAndOthers": "Dla mnie i innych według moich reguł" },
    },
    "copilot.agentProactive": {
      label: "Tryb proaktywny agenta",
      description: "Pozwala osobistemu agentowi, poza odpowiadaniem w Copilot, działać samodzielnie zgodnie z harmonogramem i w reakcji na zdarzenia. Opcja jest włączona, chyba że wyłączono ją na wyższym poziomie.",
    },
    "copilot.agentMemory": {
      label: "Pamięć agenta",
      description: "Pozwala agentowi zapisywać notatki o pracy i preferencjach właściciela. Właściciel może je czytać, poprawiać i usuwać.",
    },
    "copilot.agentReadActions": {
      label: "Odczyt przez agenta",
      description: "Czy osobisty agent może używać funkcji tylko do odczytu? Możesz zezwolić na działanie, wymagać potwierdzenia lub go zabronić.",
      options: { "forbidden": "Zabronione", "ask": "Najpierw zapytaj", "allowed": "Dozwolone" },
    },
    "copilot.agentWriteActions": {
      label: "Zmiany wprowadzane przez agenta",
      description: "Czy osobisty agent może używać funkcji zmieniających obszar roboczy? Możesz zezwolić na działanie, wymagać potwierdzenia lub go zabronić.",
      options: { "forbidden": "Zabronione", "ask": "Najpierw zapytaj", "allowed": "Dozwolone" },
    },
    "copilot.agentDestructiveActions": {
      label: "Nieodwracalne działania agenta",
      description: "Przed nieodwracalnymi działaniami, np. trwałym usunięciem, osobisty agent domyślnie prosi o potwierdzenie. Możesz też ich zabronić.",
      options: { "forbidden": "Zabronione", "ask": "Najpierw zapytaj", "allowed": "Dozwolone" },
    },
    "copilot.agentOutsideMail": {
      label: "Wysyłanie przez agenta poczty poza organizację",
      description: "Czy osobisty agent może wysyłać e-maile poza organizację? Możesz zezwolić na działanie, wymagać potwierdzenia lub go zabronić.",
      options: { "forbidden": "Zabronione", "ask": "Najpierw zapytaj", "allowed": "Dozwolone" },
    },
    "copilot.agentSpeaksChat": {
      label: "Agent · Pisanie na czacie w imieniu właściciela",
      description: "Uprawnienie osobistego agenta „Pisanie na czacie w imieniu właściciela”. Możesz zezwolić na działanie, wymagać potwierdzenia lub go zabronić. W trybie „Dla mnie” agent nadal tylko proponuje działania dotyczące innych osób.",
      options: { "forbidden": "Zabronione", "ask": "Najpierw zapytaj", "allowed": "Dozwolone" },
    },
    "copilot.agentSpeaksMail": {
      label: "Agent · Wysyłanie poczty w imieniu właściciela",
      description: "Uprawnienie osobistego agenta „Wysyłanie poczty w imieniu właściciela”. Możesz zezwolić na działanie, wymagać potwierdzenia lub go zabronić. W trybie „Dla mnie” agent nadal tylko proponuje działania dotyczące innych osób.",
      options: { "forbidden": "Zabronione", "ask": "Najpierw zapytaj", "allowed": "Dozwolone" },
    },
    "copilot.agentSpeaksInvitations": {
      label: "Agent · Wysyłanie zaproszeń w imieniu właściciela",
      description: "Uprawnienie osobistego agenta „Wysyłanie zaproszeń w imieniu właściciela”. Możesz zezwolić na działanie, wymagać potwierdzenia lub go zabronić. W trybie „Dla mnie” agent nadal tylko proponuje działania dotyczące innych osób.",
      options: { "forbidden": "Zabronione", "ask": "Najpierw zapytaj", "allowed": "Dozwolone" },
    },
    "copilot.agentSpeaksComments": {
      label: "Agent · Komentowanie w imieniu właściciela",
      description: "Uprawnienie osobistego agenta „Komentowanie w imieniu właściciela”. Możesz zezwolić na działanie, wymagać potwierdzenia lub go zabronić. W trybie „Dla mnie” agent nadal tylko proponuje działania dotyczące innych osób.",
      options: { "forbidden": "Zabronione", "ask": "Najpierw zapytaj", "allowed": "Dozwolone" },
    },
    "copilot.agentAppDrive": {
      label: "Dostęp agenta do „Dysk”",
      description: "Wybierz uprawnienia osobistego agenta w „Dysk” (brak dostępu, tylko odczyt lub edycja). Nie mogą przekraczać uprawnień właściciela.",
      options: { "off": "Wyłączone", "read": "Tylko do odczytu", "change": "Może zmieniać" },
    },
    "copilot.agentAppOffice": {
      label: "Dostęp agenta do „Dokumenty, arkusze i prezentacje”",
      description: "Wybierz uprawnienia osobistego agenta w „Dokumenty, arkusze i prezentacje” (brak dostępu, tylko odczyt lub edycja). Nie mogą przekraczać uprawnień właściciela.",
      options: { "off": "Wyłączone", "read": "Tylko do odczytu", "change": "Może zmieniać" },
    },
    "copilot.agentAppChat": {
      label: "Dostęp agenta do „Chat”",
      description: "Wybierz uprawnienia osobistego agenta w „Chat” (brak dostępu, tylko odczyt lub edycja). Nie mogą przekraczać uprawnień właściciela.",
      options: { "off": "Wyłączone", "read": "Tylko do odczytu", "change": "Może zmieniać" },
    },
    "copilot.agentAppMail": {
      label: "Dostęp agenta do „Poczta”",
      description: "Wybierz uprawnienia osobistego agenta w „Poczta” (brak dostępu, tylko odczyt lub edycja). Nie mogą przekraczać uprawnień właściciela.",
      options: { "off": "Wyłączone", "read": "Tylko do odczytu", "change": "Może zmieniać" },
    },
    "copilot.agentAppCalendar": {
      label: "Dostęp agenta do „Kalendarz”",
      description: "Wybierz uprawnienia osobistego agenta w „Kalendarz” (brak dostępu, tylko odczyt lub edycja). Nie mogą przekraczać uprawnień właściciela.",
      options: { "off": "Wyłączone", "read": "Tylko do odczytu", "change": "Może zmieniać" },
    },
    "copilot.agentAppContacts": {
      label: "Dostęp agenta do „Kontakty”",
      description: "Wybierz uprawnienia osobistego agenta w „Kontakty” (brak dostępu, tylko odczyt lub edycja). Nie mogą przekraczać uprawnień właściciela.",
      options: { "off": "Wyłączone", "read": "Tylko do odczytu", "change": "Może zmieniać" },
    },
    "copilot.agentAppMeet": {
      label: "Dostęp agenta do „Meet”",
      description: "Wybierz uprawnienia osobistego agenta w „Meet” (brak dostępu, tylko odczyt lub edycja). Nie mogą przekraczać uprawnień właściciela.",
      options: { "off": "Wyłączone", "read": "Tylko do odczytu", "change": "Może zmieniać" },
    },
    "copilot.agentAppSites": {
      label: "Dostęp agenta do „Witryny”",
      description: "Wybierz uprawnienia osobistego agenta w „Witryny” (brak dostępu, tylko odczyt lub edycja). Nie mogą przekraczać uprawnień właściciela.",
      options: { "off": "Wyłączone", "read": "Tylko do odczytu", "change": "Może zmieniać" },
    },
    "copilot.agentAppAutomation": {
      label: "Dostęp agenta do „Przepływy”",
      description: "Wybierz uprawnienia osobistego agenta w „Przepływy” (brak dostępu, tylko odczyt lub edycja). Nie mogą przekraczać uprawnień właściciela.",
      options: { "off": "Wyłączone", "read": "Tylko do odczytu", "change": "Może zmieniać" },
    },
    "copilot.agentAppKnowledge": {
      label: "Dostęp agenta do „Wiedza”",
      description: "Wybierz uprawnienia osobistego agenta w „Wiedza” (brak dostępu, tylko odczyt lub edycja). Nie mogą przekraczać uprawnień właściciela.",
      options: { "off": "Wyłączone", "read": "Tylko do odczytu", "change": "Może zmieniać" },
    },
    "copilot.agentAppMedia": {
      label: "Dostęp agenta do „Obrazy i filmy”",
      description: "Wybierz uprawnienia osobistego agenta w „Obrazy i filmy” (brak dostępu, tylko odczyt lub edycja). Nie mogą przekraczać uprawnień właściciela.",
      options: { "off": "Wyłączone", "read": "Tylko do odczytu", "change": "Może zmieniać" },
    },
    "copilot.agentHosts": {
      label: "Prowadzenie spotkań przez agentów",
      description: "Pozwala powierzyć osobistemu agentowi prowadzenie własnego spotkania. Opcja jest domyślnie włączona. Po wyłączeniu jej na wyższym poziomie przypisanie jest niedostępne i widać tę regułę.",
    },
    "copilot.agentAttends": {
      label: "Udział agenta w spotkaniach w zastępstwie",
      description: "Pozwala osobistemu agentowi uczestniczyć w spotkaniu zamiast nieobecnego właściciela. Opcja jest włączona, chyba że wyłączono ją na wyższym poziomie.",
    },
    "copilot.agentManagesSpaces": {
      label: "Zarządzanie pokojami przez agentów",
      description: "Pozwala powierzyć osobistemu agentowi zarządzanie pokojem na czacie. Opcja jest włączona, chyba że wyłączono ją na wyższym poziomie.",
    },
    "copilot.agentNames": {
      label: "Proponowane nazwy agentów",
      description: "Ta lista nazw dla nowych agentów zastępuje listy językowe obszaru roboczego. Imiona członków nigdy nie są proponowane.",
    },
    "copilot.agentDailyBudget": {
      label: "Dzienny budżet agenta (wywołania modelu)",
      description: "Dzienny limit samodzielnych wywołań modelu w strefie czasowej właściciela. Po wyczerpaniu agent czeka do następnego dnia, ale nadal odpowiada w Copilot. Domyślnie 250, zgodnie z dziennym limitem Gemini 2.5 Flash w bezpłatnym planie Gemini API firmy Google.",
    },
    "copilot.prepareMyMeetings": {
      label: "Przygotuj moje spotkania",
      description: "Tworzy prywatny dokument ze źródłami 30 minut przed spotkaniem, które organizujesz lub w którym uczestniczysz.",
    },
    "copilot.lightMeetingPreparation": {
      label: "Pokaż krótki podgląd spotkania",
      description: "Przed spotkaniem pokazuje na prywatnym czacie do trzech punktów ze źródłami. Edytowalny dokument przygotowawczy tworzy tylko na żądanie.",
    },
    "copilot.allowMeetingPreparation": {
      label: "Zezwól na osobiste przygotowanie do spotkań",
      description: "Pozwala pracownikom włączyć prywatne dokumenty przygotowawcze dla spotkań we własnym kalendarzu.",
    },
    "copilot.agentApprovalFlows": {
      label: "Zatwierdzenia w moim imieniu przez agenta",
      description: "Podaj identyfikatory przepływów, w których agent zatwierdzi przypisane Ci kroki, lub * dla wszystkich. Odpowiedź wskaże agenta. Reguły organizacji nadal obowiązują.",
    },
  },
  "sk-SK": {
    "copilot.agentExternalActions": {
      label: "Činnosti agenta mimo pracovného priestoru",
      description: "Obmedzuje činnosti agenta mimo pracovného priestoru. Akciu môžete povoliť, vyžiadať si potvrdenie alebo ju zakázať.",
      options: { "forbidden": "Zakázané", "ask": "Najprv sa opýtať", "allowed": "Povolené" },
    },
    "copilot.agentSubmitForms": {
      label: "Odosielanie formulárov agentom",
      description: "Osobný agent predvolene ukáže odpoveď a požiada o potvrdenie pred odoslaním formulára v mene vlastníka. Odoslanie môžete aj povoliť alebo zakázať.",
      options: { "forbidden": "Zakázané", "ask": "Najprv sa opýtať", "allowed": "Povolené" },
    },
    "copilot.agentHearsMeetings": {
      label: "Počúvanie stretnutí agentmi (pravidlo)",
      description: "Poverený agent môže počúvať prebiehajúci hovor. Možnosť je zapnutá, ak ju vyššia úroveň nevypla.",
    },
    "copilot.agentHearsWithGuests": {
      label: "Počúvanie stretnutí s hosťami agentmi (pravidlo)",
      description: "Umožní poverenému agentovi počúvať hovor s hosťami naživo. Po vypnutí nemožno počúvať v prítomnosti hostí a príchod hosťa počúvanie zastaví.",
    },
    "copilot.agentHostAdmit": {
      label: "Hostiteľský agent · Vpúšťanie účastníkov z čakárne",
      description: "Maximálne oprávnenie agenta na činnosť „Vpúšťanie účastníkov z čakárne“. Akciu zakážte, vyžiadajte si najprv súhlas hostiteľa alebo ju povoľte podľa jeho oprávnenia.",
      options: { "never": "Nikdy", "ask": "Najprv sa opýtať", "free": "Povolené so súhlasom hostiteľa" },
    },
    "copilot.agentHostAgenda": {
      label: "Hostiteľský agent · Správa programu a poznámok",
      description: "Maximálne oprávnenie agenta na činnosť „Pokračovanie v programe, odklad tém a zaznamenávanie rozhodnutí a otvorených otázok“. Akciu zakážte, vyžiadajte si najprv súhlas hostiteľa alebo ju povoľte podľa jeho oprávnenia.",
      options: { "never": "Nikdy", "ask": "Najprv sa opýtať", "free": "Povolené so súhlasom hostiteľa" },
    },
    "copilot.agentHostEndCall": {
      label: "Hostiteľský agent · Ukončenie hovoru pre všetkých",
      description: "Maximálne oprávnenie agenta na činnosť „Ukončenie hovoru pre všetkých“. Akciu zakážte, vyžiadajte si najprv súhlas hostiteľa alebo ju povoľte podľa jeho oprávnenia.",
      options: { "never": "Nikdy", "ask": "Najprv sa opýtať", "free": "Povolené so súhlasom hostiteľa" },
    },
    "copilot.agentHostLock": {
      label: "Hostiteľský agent · Uzamknutie stretnutia alebo zmena povolení na vysielanie",
      description: "Maximálne oprávnenie agenta na činnosť „Uzamknutie stretnutia alebo zmena povolení na vysielanie“. Akciu zakážte, vyžiadajte si najprv súhlas hostiteľa alebo ju povoľte podľa jeho oprávnenia.",
      options: { "never": "Nikdy", "ask": "Najprv sa opýtať", "free": "Povolené so súhlasom hostiteľa" },
    },
    "copilot.agentHostMessage": {
      label: "Hostiteľský agent · Hovorenie a písanie správ v čete hovoru",
      description: "Maximálne oprávnenie agenta na činnosť „Hovorenie a písanie správ v čete hovoru“. Akciu zakážte, vyžiadajte si najprv súhlas hostiteľa alebo ju povoľte podľa jeho oprávnenia.",
      options: { "never": "Nikdy", "ask": "Najprv sa opýtať", "free": "Povolené so súhlasom hostiteľa" },
    },
    "copilot.agentHostMute": {
      label: "Hostiteľský agent · Stíšenie účastníkov a spustenie zdvihnutých rúk",
      description: "Maximálne oprávnenie agenta na činnosť „Stíšenie účastníkov a spustenie zdvihnutých rúk“. Akciu zakážte, vyžiadajte si najprv súhlas hostiteľa alebo ju povoľte podľa jeho oprávnenia.",
      options: { "never": "Nikdy", "ask": "Najprv sa opýtať", "free": "Povolené so súhlasom hostiteľa" },
    },
    "copilot.agentHostRecord": {
      label: "Hostiteľský agent · Spustenie a zastavenie nahrávania stretnutia",
      description: "Maximálne oprávnenie agenta na činnosť „Spustenie a zastavenie nahrávania stretnutia“. Akciu zakážte, vyžiadajte si najprv súhlas hostiteľa alebo ju povoľte podľa jeho oprávnenia.",
      options: { "never": "Nikdy", "ask": "Najprv sa opýtať", "free": "Povolené so súhlasom hostiteľa" },
    },
    "copilot.agentHostRemoveParticipant": {
      label: "Hostiteľský agent · Odstránenie účastníkov z hovoru",
      description: "Maximálne oprávnenie agenta na činnosť „Odstránenie účastníkov z hovoru“. Akciu zakážte, vyžiadajte si najprv súhlas hostiteľa alebo ju povoľte podľa jeho oprávnenia.",
      options: { "never": "Nikdy", "ask": "Najprv sa opýtať", "free": "Povolené so súhlasom hostiteľa" },
    },
    "copilot.agentOrganizationAgentSpaces": {
      label: "Agenti organizácie v priestoroch",
      description: "Správca môže poveriť agenta organizácie prideleného tomuto priestoru. Po vypnutí možno poveriť iba osobných agentov.",
    },
    "copilot.agentSpaceAdmit": {
      label: "Agent priestoru · Prijímanie žiadostí o vstup a navrhovanie členov",
      description: "Maximálne oprávnenie agenta na činnosť „Prijímanie žiadostí alebo navrhovanie členov v súlade s pravidlami vstupu do priestoru“. Akciu zakážte, vyžiadajte si najprv súhlas správcu alebo ju povoľte podľa jeho oprávnenia.",
      options: { "never": "Nikdy", "ask": "Najprv sa opýtať", "free": "Povolené so súhlasom správcu" },
    },
    "copilot.agentSpaceAnswer": {
      label: "Agent priestoru · Odpovedanie na otázky a vítanie nových členov",
      description: "Maximálne oprávnenie agenta na činnosť „Odpovedanie na otázky a vítanie nových členov“. Akciu zakážte, vyžiadajte si najprv súhlas správcu alebo ju povoľte podľa jeho oprávnenia.",
      options: { "never": "Nikdy", "ask": "Najprv sa opýtať", "free": "Povolené so súhlasom správcu" },
    },
    "copilot.agentSpaceDecisionLog": {
      label: "Agent priestoru · Zapisovanie rozhodnutí do denníka priestoru",
      description: "Maximálne oprávnenie agenta na činnosť „Zapisovanie rozhodnutí do denníka priestoru“. Akciu zakážte, vyžiadajte si najprv súhlas správcu alebo ju povoľte podľa jeho oprávnenia.",
      options: { "never": "Nikdy", "ask": "Najprv sa opýtať", "free": "Povolené so súhlasom správcu" },
    },
    "copilot.agentSpaceManagedMode": {
      label: "Spravovaný režim agentov priestoru",
      description: "Správca môže zapnúť spravovaný režim, aby agent priestoru konal aj bez zmienky. Po vypnutí agent reaguje iba na zmienky.",
    },
    "copilot.agentSpacePin": {
      label: "Agent priestoru · Pripnutie a odopnutie správ",
      description: "Maximálne oprávnenie agenta na činnosť „Pripnutie a odopnutie správ“. Akciu zakážte, vyžiadajte si najprv súhlas správcu alebo ju povoľte podľa jeho oprávnenia.",
      options: { "never": "Nikdy", "ask": "Najprv sa opýtať", "free": "Povolené so súhlasom správcu" },
    },
    "copilot.agentSpaceSummaries": {
      label: "Agent priestoru · Zverejňovanie súhrnov priestoru a záverov vlákien",
      description: "Maximálne oprávnenie agenta na činnosť „Zverejňovanie súhrnov priestoru a záverov vlákien“. Akciu zakážte, vyžiadajte si najprv súhlas správcu alebo ju povoľte podľa jeho oprávnenia.",
      options: { "never": "Nikdy", "ask": "Najprv sa opýtať", "free": "Povolené so súhlasom správcu" },
    },
    "copilot.agentSpaceTodos": {
      label: "Agent priestoru · Navrhovanie osobných úloh a zverejňovanie pripomienok",
      description: "Maximálne oprávnenie agenta na činnosť „Navrhovanie osobných úloh a zverejňovanie pripomienok“. Akciu zakážte, vyžiadajte si najprv súhlas správcu alebo ju povoľte podľa jeho oprávnenia.",
      options: { "never": "Nikdy", "ask": "Najprv sa opýtať", "free": "Povolené so súhlasom správcu" },
    },
    "copilot.agentWakeConcurrency": {
      label: "Súbežné proaktívne prebudenia na organizáciu",
      description: "Počet súbežných úloh proaktívneho prebudenia organizácie vo fronte copilot.agents (predvolene 4, najviac 64). Zvýšte ho, ak tímy používajú interval 1 minúty.",
    },
    "copilot.agentWakeMinMinutes": {
      label: "Najkratší povolený interval prebudenia (minúty)",
      description: "Najkratší interval proaktívnych kontrol (1 až 1440 minút, predvolene 10). Nižšie úrovne môžu minimum len zvýšiť. Nastavte ho v organizácii napríklad na 1, aby oddelenia, skupiny alebo osoby mohli skrátiť interval až po túto hranicu.",
    },
    "copilot.agentWakeMinutes": {
      label: "Interval kontrol agenta (minúty)",
      description: "Interval kontrol v pracovnom čase (1 až 1440 minút, predvolene 10). Bez súhlasu vyššej úrovne môžu nižšie úrovne frekvenciu len znížiť.",
    },
    "copilot.agentWakeSchedule": {
      label: "Plánované kontroly agenta",
      description: "Ako často osobní agenti kontrolujú úlohy počas pracovného času každého zamestnanca. Prebudiť ich môžu aj súvisiace udalosti v pracovnom priestore.",
    },
    "copilot.callBargeInMs": {
      label: "Dĺžka reči na prerušenie agenta (ms)",
      description: "Ako dlho musí osoba hovoriť, aby prerušila hostiteľského agenta a krátke zvuky ho nevyrušili.",
    },
    "copilot.callSpeakingShare": {
      label: "Maximálny podiel reči agenta (%)",
      description: "Najvyšší percentuálny podiel hostiteľského agenta na čase hovorenia mimo prezentácií.",
    },
    "copilot.callTurnPauseMs": {
      label: "Pauza pred prehovorením v hovore (ms)",
      description: "Koľko milisekúnd hostiteľský agent počká, kým prehovorí po skončení prejavu účastníka.",
    },
    "copilot.callUnpromptedCooldownSeconds": {
      label: "Odstup spontánnych vstupov hostiteľského agenta (sekundy)",
      description: "Najkratší odstup v sekundách medzi spontánnymi vstupmi hostiteľského agenta v hovore (AGH-032).",
    },
    "copilot.callUnpromptedPerHour": {
      label: "Spontánne vstupy hostiteľského agenta za hodinu",
      description: "Koľkokrát za hodinu môže hostiteľský agent v jednom hovore sám prehovoriť (AGH-032). Na priame otázky naďalej odpovedá.",
    },
    "copilot.maxTurns": {
      label: "Volania modelu na odpoveď",
      description: "Koľkokrát môže Copilot zavolať model pri odpovedi na jednu požiadavku. Po každom volaní spustí vyžiadané nástroje. Predvolená hodnota je 10 ako pri max_turns v OpenAI Agents SDK. Organizácia ju môže znížiť.",
    },
    "copilot.meetingRecaps": {
      label: "Súhrny zmeškaných stretnutí",
      description: "Ak ste zmeškali stretnutie, na ktoré ste dostali pozvánku, a máte prístup k zápisnici, agent pracovného priestoru vám po jej dokončení pošle súkromný súhrn.",
    },
    "copilot.policy": {
      label: "Pravidlá organizácie pre asistenta",
      description: "Všetci asistenti organizácie uprednostňujú tieto pokyny napríklad o dôvernosti a práci s údajmi zákazníkov pred osobnými pokynmi. Osobný súbor agent.md ich nemôže zmeniť. Neudeľujú prístup.",
    },
    "copilot.profile": {
      label: "Pokyny",
      description: "Pokyny pre asistenta vo formáte Markdown tvoria obsah súboru agent.md. Určujú, komu pomáha, ako pracuje a čo uprednostňuje. Neudeľujú prístup ani nezapínajú nástroje.",
    },
    "copilot.profile.language": {
      label: "Jazyk odpovedí",
      description: "Značka jazyka odpovedí, napríklad en-US alebo zh-CN. Pri prázdnom poli asistent odpovie v jazyku otázky.",
    },
    "copilot.profile.name": {
      label: "Meno asistenta",
      description: "Meno, ktorým sa asistent predstavuje. Predvolené meno určí organizácia. Ak ho nezamkne, každý si ho môže zmeniť.",
    },
    "copilot.profile.style": {
      label: "Štýl",
      description: "Štýl písania asistenta môže byť vyvážený, stručný, podrobný, priateľský alebo formálny.",
      options: { "balanced": "Vyvážený", "concise": "Stručný", "detailed": "Podrobný", "friendly": "Priateľský", "formal": "Formálny" },
    },
    "copilot.readAloud": {
      label: "Čítať odpovede Copilot nahlas",
      description: "Po prijatí prečíta každú novú odpoveď Copilot hlasovým modelom organizácie alebo hlasom zariadenia, ak sú povolené miestne nástroje. Možnosť si musí každý zapnúť sám. Tlačidlo pod odpoveďou ju prečíta vždy.",
    },
    "copilot.retentionDays": {
      label: "Uchovávanie konverzácií (dni)",
      description: "Ako dlho sa konverzácia uchováva od poslednej výmeny správ s Copilot. Predvolene 548 dní, čo je 18 mesiacov, počas ktorých Google uchováva aktivitu v aplikáciách Gemini, ak si osoba nezvolí inak.",
    },
    "copilot.pendingChanges.ownRequests": {
      label: "Úpravy dokumentov zadané osobnému asistentovi",
      description: "Úpravy zadané asistentovi priamo v rozhovore sa zapíšu s možnosťou vrátenia v jednom kroku (direct) alebo sa odošlú do pracovného stromu na potvrdenie (pending). Nižšie úrovne môžu pravidlo len sprísniť.",
      options: { "pending": "Zmeny čakajúce na potvrdenie (pracovný strom)", "direct": "Priama úprava s vrátením v jednom kroku" },
    },
    "copilot.pendingChanges.autonomous": {
      label: "Samostatné úpravy dokumentov agentom",
      description: "Samostatné úpravy osobných dokumentov asistentom alebo osobným postupom idú do pracovného stromu na potvrdenie (predvolene pending) alebo sa zapíšu, ak to pravidlá povoľujú (direct). Úpravy externých agentov MCP, OAuth či prehliadača a úpravy na zdieľaných diskoch idú vždy do stromu. Pod úrovňou organizácie možno pravidlo len sprísniť.",
      options: { "pending": "Zmeny čakajúce na potvrdenie (pracovný strom)", "direct": "Priama úprava, ak to pravidlá povoľujú" },
    },
    "copilot.pendingChanges.detailDeleteCells": {
      label: "Prah vymazaných buniek na podrobnú kontrolu",
      description: "Ak čakajúca zmena odstráni viac buniek tabuľky, ako je táto hodnota (predvolene 50), pred potvrdením treba otvoriť podrobnosti. Nižšie úrovne môžu tento prah len znížiť.",
    },
    "copilot.pendingChanges.detailDeleteParagraphs": {
      label: "Prah vymazaných odsekov na podrobnú kontrolu",
      description: "Ak čakajúca zmena odstráni viac odsekov dokumentu, ako je táto hodnota (predvolene 10), pred potvrdením treba otvoriť podrobnosti. Nižšie úrovne môžu tento prah len znížiť.",
    },
    "copilot.personalSkills": {
      label: "Vlastné zručnosti používateľov",
      description: "Vlastné zručnosti agenta pracovného priestoru možno používať v Copilot a v krokoch „Opýtať sa“ v postupoch. Po vypnutí zostanú na Disku nevyužité. Zručnosti zverejnené organizáciou to neovplyvní.",
    },
    "copilot.agentAutonomy": {
      label: "Samostatnosť agenta",
      description: "Určuje, kedy si agent vyžiada súhlas (WSA-011). Pri suggest iba navrhuje, pri forMe vykoná to, čo sa týka iba vlastníka, a zvyšok navrhne. Pri forMeAndOthers koná aj voči iným podľa pravidiel vlastníka. Každá úroveň môže obmedziť alebo uzamknúť výber nižších úrovní. Predvolene platí forMe.",
      options: { "suggest": "Navrhnúť", "forMe": "Pre mňa", "forMeAndOthers": "Pre mňa a ostatných podľa mojich pravidiel" },
    },
    "copilot.agentProactive": {
      label: "Proaktívny režim agenta",
      description: "Osobný agent môže okrem odpovedí v Copilot pracovať samostatne podľa plánu aj v reakcii na udalosti. Možnosť je zapnutá, ak ju vyššia úroveň nevypla.",
    },
    "copilot.agentMemory": {
      label: "Pamäť agenta",
      description: "Umožní agentovi viesť poznámky o práci a preferenciách vlastníka, ktorý ich môže čítať, upravovať a vymazať.",
    },
    "copilot.agentReadActions": {
      label: "Čítanie agentom",
      description: "Môže osobný agent používať funkcie iba na čítanie? Akciu môžete povoliť, vyžiadať si potvrdenie alebo ju zakázať.",
      options: { "forbidden": "Zakázané", "ask": "Najprv sa opýtať", "allowed": "Povolené" },
    },
    "copilot.agentWriteActions": {
      label: "Zmeny vykonané agentom",
      description: "Môže osobný agent používať funkcie, ktoré menia pracovný priestor? Akciu môžete povoliť, vyžiadať si potvrdenie alebo ju zakázať.",
      options: { "forbidden": "Zakázané", "ask": "Najprv sa opýtať", "allowed": "Povolené" },
    },
    "copilot.agentDestructiveActions": {
      label: "Nezvratné činnosti agenta",
      description: "Pri nezvratných činnostiach, napríklad pri trvalom odstránení, osobný agent predvolene žiada o potvrdenie. Môžete ich aj zakázať.",
      options: { "forbidden": "Zakázané", "ask": "Najprv sa opýtať", "allowed": "Povolené" },
    },
    "copilot.agentOutsideMail": {
      label: "Odosielanie pošty agentom mimo organizácie",
      description: "Môže osobný agent posielať správy mimo organizácie? Akciu môžete povoliť, vyžiadať si potvrdenie alebo ju zakázať.",
      options: { "forbidden": "Zakázané", "ask": "Najprv sa opýtať", "allowed": "Povolené" },
    },
    "copilot.agentSpeaksChat": {
      label: "Agent · Písanie v čete v mene vlastníka",
      description: "Oprávnenie osobného agenta „Písanie v čete v mene vlastníka“. Akciu môžete povoliť, vyžiadať si potvrdenie alebo ju zakázať. V režime „Pre mňa“ agent činnosti, ktoré ovplyvňujú iných, naďalej iba navrhuje.",
      options: { "forbidden": "Zakázané", "ask": "Najprv sa opýtať", "allowed": "Povolené" },
    },
    "copilot.agentSpeaksMail": {
      label: "Agent · Odosielanie pošty v mene vlastníka",
      description: "Oprávnenie osobného agenta „Odosielanie pošty v mene vlastníka“. Akciu môžete povoliť, vyžiadať si potvrdenie alebo ju zakázať. V režime „Pre mňa“ agent činnosti, ktoré ovplyvňujú iných, naďalej iba navrhuje.",
      options: { "forbidden": "Zakázané", "ask": "Najprv sa opýtať", "allowed": "Povolené" },
    },
    "copilot.agentSpeaksInvitations": {
      label: "Agent · Odosielanie pozvánok v mene vlastníka",
      description: "Oprávnenie osobného agenta „Odosielanie pozvánok v mene vlastníka“. Akciu môžete povoliť, vyžiadať si potvrdenie alebo ju zakázať. V režime „Pre mňa“ agent činnosti, ktoré ovplyvňujú iných, naďalej iba navrhuje.",
      options: { "forbidden": "Zakázané", "ask": "Najprv sa opýtať", "allowed": "Povolené" },
    },
    "copilot.agentSpeaksComments": {
      label: "Agent · Komentovanie v mene vlastníka",
      description: "Oprávnenie osobného agenta „Komentovanie v mene vlastníka“. Akciu môžete povoliť, vyžiadať si potvrdenie alebo ju zakázať. V režime „Pre mňa“ agent činnosti, ktoré ovplyvňujú iných, naďalej iba navrhuje.",
      options: { "forbidden": "Zakázané", "ask": "Najprv sa opýtať", "allowed": "Povolené" },
    },
    "copilot.agentAppDrive": {
      label: "Prístup agenta k aplikácii „Disk“",
      description: "Vyberte prístup osobného agenta k aplikácii „Disk“ (žiadny, iba čítanie alebo úpravy). Nikdy neprekročí práva vlastníka.",
      options: { "off": "Vypnuté", "read": "Iba na čítanie", "change": "Môže meniť" },
    },
    "copilot.agentAppOffice": {
      label: "Prístup agenta k aplikácii „Dokumenty, tabuľky a prezentácie“",
      description: "Vyberte prístup osobného agenta k aplikácii „Dokumenty, tabuľky a prezentácie“ (žiadny, iba čítanie alebo úpravy). Nikdy neprekročí práva vlastníka.",
      options: { "off": "Vypnuté", "read": "Iba na čítanie", "change": "Môže meniť" },
    },
    "copilot.agentAppChat": {
      label: "Prístup agenta k aplikácii „Chat“",
      description: "Vyberte prístup osobného agenta k aplikácii „Chat“ (žiadny, iba čítanie alebo úpravy). Nikdy neprekročí práva vlastníka.",
      options: { "off": "Vypnuté", "read": "Iba na čítanie", "change": "Môže meniť" },
    },
    "copilot.agentAppMail": {
      label: "Prístup agenta k aplikácii „Pošta“",
      description: "Vyberte prístup osobného agenta k aplikácii „Pošta“ (žiadny, iba čítanie alebo úpravy). Nikdy neprekročí práva vlastníka.",
      options: { "off": "Vypnuté", "read": "Iba na čítanie", "change": "Môže meniť" },
    },
    "copilot.agentAppCalendar": {
      label: "Prístup agenta k aplikácii „Kalendár“",
      description: "Vyberte prístup osobného agenta k aplikácii „Kalendár“ (žiadny, iba čítanie alebo úpravy). Nikdy neprekročí práva vlastníka.",
      options: { "off": "Vypnuté", "read": "Iba na čítanie", "change": "Môže meniť" },
    },
    "copilot.agentAppContacts": {
      label: "Prístup agenta k aplikácii „Kontakty“",
      description: "Vyberte prístup osobného agenta k aplikácii „Kontakty“ (žiadny, iba čítanie alebo úpravy). Nikdy neprekročí práva vlastníka.",
      options: { "off": "Vypnuté", "read": "Iba na čítanie", "change": "Môže meniť" },
    },
    "copilot.agentAppMeet": {
      label: "Prístup agenta k aplikácii „Meet“",
      description: "Vyberte prístup osobného agenta k aplikácii „Meet“ (žiadny, iba čítanie alebo úpravy). Nikdy neprekročí práva vlastníka.",
      options: { "off": "Vypnuté", "read": "Iba na čítanie", "change": "Môže meniť" },
    },
    "copilot.agentAppSites": {
      label: "Prístup agenta k aplikácii „Webové lokality“",
      description: "Vyberte prístup osobného agenta k aplikácii „Webové lokality“ (žiadny, iba čítanie alebo úpravy). Nikdy neprekročí práva vlastníka.",
      options: { "off": "Vypnuté", "read": "Iba na čítanie", "change": "Môže meniť" },
    },
    "copilot.agentAppAutomation": {
      label: "Prístup agenta k aplikácii „Postupy“",
      description: "Vyberte prístup osobného agenta k aplikácii „Postupy“ (žiadny, iba čítanie alebo úpravy). Nikdy neprekročí práva vlastníka.",
      options: { "off": "Vypnuté", "read": "Iba na čítanie", "change": "Môže meniť" },
    },
    "copilot.agentAppKnowledge": {
      label: "Prístup agenta k aplikácii „Znalosti“",
      description: "Vyberte prístup osobného agenta k aplikácii „Znalosti“ (žiadny, iba čítanie alebo úpravy). Nikdy neprekročí práva vlastníka.",
      options: { "off": "Vypnuté", "read": "Iba na čítanie", "change": "Môže meniť" },
    },
    "copilot.agentAppMedia": {
      label: "Prístup agenta k aplikácii „Obrázky a videá“",
      description: "Vyberte prístup osobného agenta k aplikácii „Obrázky a videá“ (žiadny, iba čítanie alebo úpravy). Nikdy neprekročí práva vlastníka.",
      options: { "off": "Vypnuté", "read": "Iba na čítanie", "change": "Môže meniť" },
    },
    "copilot.agentHosts": {
      label: "Vedenie stretnutí agentmi",
      description: "Osobný agent môže viesť stretnutie svojho vlastníka. Ak vyššia úroveň túto možnosť vypne, poverenie nebude dostupné a zobrazí sa toto pravidlo. Inak je zapnutá.",
    },
    "copilot.agentAttends": {
      label: "Účasť agenta na stretnutiach v zastúpení",
      description: "Osobný agent sa môže zúčastniť stretnutia namiesto neprítomného vlastníka. Možnosť je zapnutá, ak ju vyššia úroveň nevypla.",
    },
    "copilot.agentManagesSpaces": {
      label: "Správa priestorov agentmi",
      description: "Správu priestoru v čete možno zveriť osobnému agentovi. Možnosť je zapnutá, ak ju vyššia úroveň nevypla.",
    },
    "copilot.agentNames": {
      label: "Navrhované mená agentov",
      description: "Tento zoznam mien pre nových agentov nahrádza jazykové zoznamy pracovného priestoru. Mená členov sa nikdy nenavrhujú.",
    },
    "copilot.agentDailyBudget": {
      label: "Denný rozpočet agenta (volania modelu)",
      description: "Denný limit samostatných volaní modelu v časovom pásme vlastníka. Po vyčerpaní agent počká do ďalšieho dňa, ale ďalej odpovedá v Copilot. Predvolených 250 vychádza z dennej kvóty Gemini 2.5 Flash v bezplatnom programe Gemini API od Google.",
    },
    "copilot.prepareMyMeetings": {
      label: "Pripraviť moje stretnutia",
      description: "Pripraví súkromný dokument so zdrojmi 30 minút pred stretnutím, ktoré organizujete alebo na ktorom sa zúčastňujete.",
    },
    "copilot.lightMeetingPreparation": {
      label: "Zobraziť krátky náhľad stretnutia",
      description: "Pred stretnutím zobrazí v súkromnom čete najviac tri body so zdrojmi. Upraviteľný prípravný dokument vytvorí len na požiadanie.",
    },
    "copilot.allowMeetingPreparation": {
      label: "Povoliť osobnú prípravu na stretnutia",
      description: "Zamestnanci si môžu zapnúť súkromné prípravné dokumenty pre stretnutia vo svojom kalendári.",
    },
    "copilot.agentApprovalFlows": {
      label: "Schválenia zverené môjmu agentovi",
      description: "Zadajte ID postupov, v ktorých agent za vás schváli vám priradené kroky, alebo * pre všetky. Odpoveď uvedie agenta. Pravidlá organizácie naďalej platia.",
    },
  },
  "id-ID": {
    "copilot.agentExternalActions": {
      label: "Tindakan agen di luar ruang kerja",
      description: "Membatasi tindakan agen di luar ruang kerja. Anda dapat mengizinkan tindakan ini, mewajibkan konfirmasi dahulu, atau melarangnya.",
      options: { "forbidden": "Dilarang", "ask": "Tanya dahulu", "allowed": "Diizinkan" },
    },
    "copilot.agentSubmitForms": {
      label: "Pengiriman formulir oleh agen",
      description: "Secara default, agen pribadi menampilkan jawaban dan meminta konfirmasi sebelum mengirim formulir atas nama pemilik. Anda juga dapat mengizinkan atau melarang pengiriman.",
      options: { "forbidden": "Dilarang", "ask": "Tanya dahulu", "allowed": "Diizinkan" },
    },
    "copilot.agentHearsMeetings": {
      label: "Aturan agen menyimak rapat",
      description: "Mengizinkan agen yang ditunjuk menyimak panggilan secara langsung. Aktif kecuali dinonaktifkan di tingkat yang lebih tinggi.",
    },
    "copilot.agentHearsWithGuests": {
      label: "Aturan agen menyimak rapat dengan tamu",
      description: "Mengizinkan agen yang ditunjuk menyimak panggilan langsung bersama tamu. Jika nonaktif, agen tidak bisa menyimak saat ada tamu dan berhenti saat tamu bergabung.",
    },
    "copilot.agentHostAdmit": {
      label: "Agen pemandu rapat · Menerima peserta dari ruang tunggu",
      description: "Batas izin agen untuk “Menerima peserta dari ruang tunggu”. Larang, tanyakan dahulu kepada penyelenggara, atau izinkan dengan persetujuannya.",
      options: { "never": "Tidak pernah", "ask": "Tanya dahulu", "free": "Diizinkan jika disetujui penyelenggara" },
    },
    "copilot.agentHostAgenda": {
      label: "Agen pemandu rapat · Mengelola agenda dan catatan",
      description: "Batas izin agen untuk “Melanjutkan agenda, menunda topik, mencatat keputusan dan pertanyaan terbuka”. Larang, tanyakan dahulu kepada penyelenggara, atau izinkan dengan persetujuannya.",
      options: { "never": "Tidak pernah", "ask": "Tanya dahulu", "free": "Diizinkan jika disetujui penyelenggara" },
    },
    "copilot.agentHostEndCall": {
      label: "Agen pemandu rapat · Mengakhiri panggilan untuk semua orang",
      description: "Batas izin agen untuk “Mengakhiri panggilan untuk semua orang”. Larang, tanyakan dahulu kepada penyelenggara, atau izinkan dengan persetujuannya.",
      options: { "never": "Tidak pernah", "ask": "Tanya dahulu", "free": "Diizinkan jika disetujui penyelenggara" },
    },
    "copilot.agentHostLock": {
      label: "Agen pemandu rapat · Mengunci rapat atau mengubah izin siaran",
      description: "Batas izin agen untuk “Mengunci rapat atau mengubah izin siaran”. Larang, tanyakan dahulu kepada penyelenggara, atau izinkan dengan persetujuannya.",
      options: { "never": "Tidak pernah", "ask": "Tanya dahulu", "free": "Diizinkan jika disetujui penyelenggara" },
    },
    "copilot.agentHostMessage": {
      label: "Agen pemandu rapat · Berbicara dan mengirim pesan di chat panggilan",
      description: "Batas izin agen untuk “Berbicara dan mengirim pesan di chat panggilan”. Larang, tanyakan dahulu kepada penyelenggara, atau izinkan dengan persetujuannya.",
      options: { "never": "Tidak pernah", "ask": "Tanya dahulu", "free": "Diizinkan jika disetujui penyelenggara" },
    },
    "copilot.agentHostMute": {
      label: "Agen pemandu rapat · Membisukan peserta dan menurunkan tangan yang terangkat",
      description: "Batas izin agen untuk “Membisukan peserta dan menurunkan tangan yang terangkat”. Larang, tanyakan dahulu kepada penyelenggara, atau izinkan dengan persetujuannya.",
      options: { "never": "Tidak pernah", "ask": "Tanya dahulu", "free": "Diizinkan jika disetujui penyelenggara" },
    },
    "copilot.agentHostRecord": {
      label: "Agen pemandu rapat · Memulai atau menghentikan perekaman rapat",
      description: "Batas izin agen untuk “Memulai atau menghentikan perekaman rapat”. Larang, tanyakan dahulu kepada penyelenggara, atau izinkan dengan persetujuannya.",
      options: { "never": "Tidak pernah", "ask": "Tanya dahulu", "free": "Diizinkan jika disetujui penyelenggara" },
    },
    "copilot.agentHostRemoveParticipant": {
      label: "Agen pemandu rapat · Mengeluarkan peserta dari panggilan",
      description: "Batas izin agen untuk “Mengeluarkan peserta dari panggilan”. Larang, tanyakan dahulu kepada penyelenggara, atau izinkan dengan persetujuannya.",
      options: { "never": "Tidak pernah", "ask": "Tanya dahulu", "free": "Diizinkan jika disetujui penyelenggara" },
    },
    "copilot.agentOrganizationAgentSpaces": {
      label: "Agen organisasi di ruang",
      description: "Mengizinkan pengelola menunjuk agen organisasi yang dialokasikan ke ruang itu. Jika nonaktif, hanya agen pribadi yang dapat ditunjuk.",
    },
    "copilot.agentSpaceAdmit": {
      label: "Agen ruang · Menerima permintaan bergabung dan mengusulkan anggota",
      description: "Batas izin agen untuk “Menerima permintaan atau mengusulkan anggota sesuai aturan masuk ruang”. Larang, tanyakan dahulu kepada pengelola, atau izinkan dengan persetujuannya.",
      options: { "never": "Tidak pernah", "ask": "Tanya dahulu", "free": "Diizinkan jika disetujui pengelola" },
    },
    "copilot.agentSpaceAnswer": {
      label: "Agen ruang · Menjawab pertanyaan dan menyambut anggota baru",
      description: "Batas izin agen untuk “Menjawab pertanyaan dan menyambut anggota baru”. Larang, tanyakan dahulu kepada pengelola, atau izinkan dengan persetujuannya.",
      options: { "never": "Tidak pernah", "ask": "Tanya dahulu", "free": "Diizinkan jika disetujui pengelola" },
    },
    "copilot.agentSpaceDecisionLog": {
      label: "Agen ruang · Mencatat keputusan dalam log ruang",
      description: "Batas izin agen untuk “Mencatat keputusan dalam log ruang”. Larang, tanyakan dahulu kepada pengelola, atau izinkan dengan persetujuannya.",
      options: { "never": "Tidak pernah", "ask": "Tanya dahulu", "free": "Diizinkan jika disetujui pengelola" },
    },
    "copilot.agentSpaceManagedMode": {
      label: "Mode terkelola agen ruang",
      description: "Pengelola dapat mengaktifkan mode terkelola agar agen ruang bertindak tanpa disebut. Jika nonaktif, agen hanya merespons saat disebut.",
    },
    "copilot.agentSpacePin": {
      label: "Agen ruang · Menyematkan dan melepas sematan pesan",
      description: "Batas izin agen untuk “Menyematkan dan melepas sematan pesan”. Larang, tanyakan dahulu kepada pengelola, atau izinkan dengan persetujuannya.",
      options: { "never": "Tidak pernah", "ask": "Tanya dahulu", "free": "Diizinkan jika disetujui pengelola" },
    },
    "copilot.agentSpaceSummaries": {
      label: "Agen ruang · Memposting ringkasan ruang dan kesimpulan utas",
      description: "Batas izin agen untuk “Memposting ringkasan ruang dan kesimpulan utas”. Larang, tanyakan dahulu kepada pengelola, atau izinkan dengan persetujuannya.",
      options: { "never": "Tidak pernah", "ask": "Tanya dahulu", "free": "Diizinkan jika disetujui pengelola" },
    },
    "copilot.agentSpaceTodos": {
      label: "Agen ruang · Mengusulkan tugas pribadi dan mengirim pengingat",
      description: "Batas izin agen untuk “Mengusulkan tugas pribadi dan mengirim pengingat”. Larang, tanyakan dahulu kepada pengelola, atau izinkan dengan persetujuannya.",
      options: { "never": "Tidak pernah", "ask": "Tanya dahulu", "free": "Diizinkan jika disetujui pengelola" },
    },
    "copilot.agentWakeConcurrency": {
      label: "Aktivasi proaktif serentak per organisasi",
      description: "Batas tugas aktivasi proaktif serentak organisasi dalam antrean copilot.agents (default 4, maksimum 64). Naikkan jika tim menggunakan interval 1 menit.",
    },
    "copilot.agentWakeMinMinutes": {
      label: "Interval bangun minimum yang diizinkan (menit)",
      description: "Interval minimum pemeriksaan proaktif (1 hingga 1440 menit, default 10). Tingkat yang lebih rendah hanya dapat menaikkan batas minimum. Atur di tingkat organisasi, misalnya ke 1, agar departemen, grup, atau individu dapat memperpendek interval hingga batas itu.",
    },
    "copilot.agentWakeMinutes": {
      label: "Interval pemeriksaan agen (menit)",
      description: "Interval pemeriksaan selama jam kerja (1 hingga 1440 menit, default 10). Tingkat lebih rendah hanya dapat mengurangi frekuensi kecuali diizinkan oleh tingkat di atasnya.",
    },
    "copilot.agentWakeSchedule": {
      label: "Pemeriksaan agen terjadwal",
      description: "Seberapa sering agen pribadi memeriksa tugas selama jam kerja masing-masing karyawan. Peristiwa terkait di ruang kerja juga dapat membangunkan agen.",
    },
    "copilot.callBargeInMs": {
      label: "Durasi bicara untuk menyela agen (ms)",
      description: "Berapa lama seseorang harus berbicara untuk menyela agen pemandu rapat agar bunyi singkat tidak menyelanya.",
    },
    "copilot.callSpeakingShare": {
      label: "Porsi bicara maksimum agen (%)",
      description: "Persentase maksimum waktu bicara agen pemandu rapat di luar presentasi.",
    },
    "copilot.callTurnPauseMs": {
      label: "Jeda sebelum berbicara di panggilan (ms)",
      description: "Waktu tunggu dalam milidetik sebelum agen pemandu rapat mulai berbicara setelah seseorang selesai berbicara.",
    },
    "copilot.callUnpromptedCooldownSeconds": {
      label: "Jeda bicara spontan agen pemandu (detik)",
      description: "Jeda minimum dalam detik antara dua giliran bicara spontan agen pemandu dalam panggilan (AGH-032).",
    },
    "copilot.callUnpromptedPerHour": {
      label: "Giliran bicara spontan agen pemandu per jam",
      description: "Batas giliran bicara spontan agen pemandu per jam dalam satu panggilan (AGH-032). Pertanyaan langsung kepada agen tetap dijawab.",
    },
    "copilot.maxTurns": {
      label: "Panggilan model per jawaban",
      description: "Batas panggilan model oleh Copilot untuk menjawab satu perintah. Setelah setiap panggilan, alat yang diminta dijalankan. Nilai default 10, sama dengan max_turns di OpenAI Agents SDK. Organisasi dapat menurunkannya.",
    },
    "copilot.meetingRecaps": {
      label: "Ringkasan rapat yang terlewat",
      description: "Jika Anda melewatkan rapat yang mengundang Anda dan memiliki akses ke notulennya, agen ruang kerja akan mengirim ringkasan pribadi saat notulen siap.",
    },
    "copilot.policy": {
      label: "Kebijakan organisasi untuk asisten",
      description: "Semua asisten organisasi mendahulukan petunjuk ini, misalnya tentang kerahasiaan dan penanganan data pelanggan. File agent.md pribadi tidak dapat mengubahnya. Petunjuk ini tidak memberikan akses.",
    },
    "copilot.profile": {
      label: "Petunjuk",
      description: "Petunjuk asisten dalam format Markdown di bagian isi agent.md menjelaskan siapa yang dibantu, cara kerja, dan preferensinya. Petunjuk ini tidak memberikan akses atau mengaktifkan alat.",
    },
    "copilot.profile.language": {
      label: "Bahasa jawaban",
      description: "Tag bahasa jawaban, misalnya en-US atau zh-CN. Jika kosong, asisten menjawab dalam bahasa pertanyaan.",
    },
    "copilot.profile.name": {
      label: "Nama asisten",
      description: "Nama yang dipakai asisten untuk memperkenalkan diri. Nama dari organisasi menjadi default dan bisa diubah setiap orang jika tidak dikunci.",
    },
    "copilot.profile.style": {
      label: "Gaya",
      description: "Gaya penulisan asisten dapat seimbang, ringkas, terperinci, ramah, atau formal.",
      options: { "balanced": "Seimbang", "concise": "Ringkas", "detailed": "Terperinci", "friendly": "Ramah", "formal": "Formal" },
    },
    "copilot.readAloud": {
      label: "Bacakan jawaban Copilot",
      description: "Membacakan jawaban baru Copilot saat diterima dengan model suara organisasi atau suara perangkat jika mesin lokal diizinkan. Nonaktif sampai diaktifkan sendiri. Tombol di bawah jawaban selalu dapat membacakan jawaban tersebut.",
    },
    "copilot.retentionDays": {
      label: "Lama penyimpanan percakapan (hari)",
      description: "Lama penyimpanan percakapan setelah interaksi terakhir dengan Copilot. Defaultnya 548 hari, setara 18 bulan penyimpanan aktivitas aplikasi Gemini oleh Google kecuali pengguna memilih durasi lain.",
    },
    "copilot.pendingChanges.ownRequests": {
      label: "Permintaan pengeditan dokumen kepada sekretaris pribadi",
      description: "Perubahan dokumen yang diminta langsung kepada sekretaris dalam percakapan disimpan dengan opsi batal satu langkah (direct) atau dikirim ke pohon kerja untuk konfirmasi (pending). Tingkat bawah hanya dapat memperketat aturan.",
      options: { "pending": "Perubahan tertunda (pohon kerja)", "direct": "Edit langsung dengan pembatalan satu langkah" },
    },
    "copilot.pendingChanges.autonomous": {
      label: "Pengeditan dokumen mandiri oleh agen",
      description: "Perubahan mandiri pada dokumen pribadi oleh sekretaris atau alur pribadi masuk ke pohon kerja untuk konfirmasi (default pending) atau disimpan jika diizinkan (direct). Perubahan oleh agen eksternal MCP, OAuth, atau browser serta perubahan di drive bersama selalu masuk ke pohon kerja. Tingkat di bawah organisasi hanya boleh memperketat aturan.",
      options: { "pending": "Perubahan tertunda (pohon kerja)", "direct": "Edit langsung jika aturan mengizinkan" },
    },
    "copilot.pendingChanges.detailDeleteCells": {
      label: "Ambang penghapusan sel untuk tinjauan terperinci",
      description: "Jika jumlah sel spreadsheet yang dihapus oleh perubahan tertunda melebihi nilai ini (default 50), detail harus dibuka sebelum konfirmasi. Tingkat di bawahnya hanya boleh menurunkan ambang ini.",
    },
    "copilot.pendingChanges.detailDeleteParagraphs": {
      label: "Ambang penghapusan paragraf untuk tinjauan terperinci",
      description: "Jika jumlah paragraf dokumen yang dihapus oleh perubahan tertunda melebihi nilai ini (default 10), detail harus dibuka sebelum konfirmasi. Tingkat di bawahnya hanya boleh menurunkan ambang ini.",
    },
    "copilot.personalSkills": {
      label: "Keterampilan pribadi",
      description: "Mengizinkan penggunaan keterampilan buatan sendiri untuk agen ruang kerja di Copilot dan langkah “Tanya” dalam alur. Jika nonaktif, keterampilan pribadi tetap di Drive tanpa digunakan. Keterampilan terbitan organisasi tidak terpengaruh.",
    },
    "copilot.agentAutonomy": {
      label: "Otonomi agen",
      description: "Batas tindakan agen tanpa bertanya (WSA-011). Dalam mode suggest, agen hanya mengusulkan. Dengan forMe, agen menjalankan tindakan yang hanya berdampak pada pemilik dan mengusulkan sisanya. Dengan forMeAndOthers, agen juga dapat bertindak terhadap orang lain sesuai aturan pemilik. Tiap tingkat dapat membatasi atau mengunci pilihan di bawahnya. Jika tidak dipilih, berlaku forMe.",
      options: { "suggest": "Sarankan", "forMe": "Untuk saya", "forMeAndOthers": "Untuk saya dan orang lain sesuai aturan saya" },
    },
    "copilot.agentProactive": {
      label: "Mode proaktif agen",
      description: "Mengizinkan agen pribadi bekerja sendiri sesuai jadwal dan saat terjadi peristiwa, selain menjawab di Copilot. Aktif kecuali dinonaktifkan di tingkat yang lebih tinggi.",
    },
    "copilot.agentMemory": {
      label: "Memori agen",
      description: "Mengizinkan agen mencatat pekerjaan dan preferensi pemilik. Pemilik dapat membaca, mengoreksi, dan menghapus catatan itu.",
    },
    "copilot.agentReadActions": {
      label: "Akses baca agen",
      description: "Bolehkah agen pribadi menggunakan fungsi hanya baca? Anda dapat mengizinkan tindakan ini, mewajibkan konfirmasi dahulu, atau melarangnya.",
      options: { "forbidden": "Dilarang", "ask": "Tanya dahulu", "allowed": "Diizinkan" },
    },
    "copilot.agentWriteActions": {
      label: "Perubahan oleh agen",
      description: "Bolehkah agen pribadi menggunakan fungsi yang mengubah ruang kerja? Anda dapat mengizinkan tindakan ini, mewajibkan konfirmasi dahulu, atau melarangnya.",
      options: { "forbidden": "Dilarang", "ask": "Tanya dahulu", "allowed": "Diizinkan" },
    },
    "copilot.agentDestructiveActions": {
      label: "Tindakan agen yang tidak dapat diurungkan",
      description: "Untuk tindakan yang tidak dapat diurungkan, seperti penghapusan permanen, secara default agen pribadi meminta konfirmasi dahulu. Anda juga dapat melarangnya.",
      options: { "forbidden": "Dilarang", "ask": "Tanya dahulu", "allowed": "Diizinkan" },
    },
    "copilot.agentOutsideMail": {
      label: "Email agen ke luar organisasi",
      description: "Bolehkah agen pribadi mengirim email ke luar organisasi? Anda dapat mengizinkan tindakan ini, mewajibkan konfirmasi dahulu, atau melarangnya.",
      options: { "forbidden": "Dilarang", "ask": "Tanya dahulu", "allowed": "Diizinkan" },
    },
    "copilot.agentSpeaksChat": {
      label: "Agen · Berbicara di Chat atas nama pemilik",
      description: "Izin agen pribadi untuk “Berbicara di Chat atas nama pemilik”. Anda dapat mengizinkan tindakan ini, mewajibkan konfirmasi dahulu, atau melarangnya. Dalam mode “Untuk saya”, tindakan yang berdampak pada orang lain tetap hanya diusulkan.",
      options: { "forbidden": "Dilarang", "ask": "Tanya dahulu", "allowed": "Diizinkan" },
    },
    "copilot.agentSpeaksMail": {
      label: "Agen · Mengirim email atas nama pemilik",
      description: "Izin agen pribadi untuk “Mengirim email atas nama pemilik”. Anda dapat mengizinkan tindakan ini, mewajibkan konfirmasi dahulu, atau melarangnya. Dalam mode “Untuk saya”, tindakan yang berdampak pada orang lain tetap hanya diusulkan.",
      options: { "forbidden": "Dilarang", "ask": "Tanya dahulu", "allowed": "Diizinkan" },
    },
    "copilot.agentSpeaksInvitations": {
      label: "Agen · Mengirim undangan atas nama pemilik",
      description: "Izin agen pribadi untuk “Mengirim undangan atas nama pemilik”. Anda dapat mengizinkan tindakan ini, mewajibkan konfirmasi dahulu, atau melarangnya. Dalam mode “Untuk saya”, tindakan yang berdampak pada orang lain tetap hanya diusulkan.",
      options: { "forbidden": "Dilarang", "ask": "Tanya dahulu", "allowed": "Diizinkan" },
    },
    "copilot.agentSpeaksComments": {
      label: "Agen · Berkomentar atas nama pemilik",
      description: "Izin agen pribadi untuk “Berkomentar atas nama pemilik”. Anda dapat mengizinkan tindakan ini, mewajibkan konfirmasi dahulu, atau melarangnya. Dalam mode “Untuk saya”, tindakan yang berdampak pada orang lain tetap hanya diusulkan.",
      options: { "forbidden": "Dilarang", "ask": "Tanya dahulu", "allowed": "Diizinkan" },
    },
    "copilot.agentAppDrive": {
      label: "Akses agen ke “Drive”",
      description: "Pilih akses agen pribadi ke “Drive” (nonaktif, hanya baca, atau boleh mengubah). Hak akses agen tidak pernah melebihi hak pemiliknya.",
      options: { "off": "Nonaktif", "read": "Hanya baca", "change": "Boleh mengubah" },
    },
    "copilot.agentAppOffice": {
      label: "Akses agen ke “Dokumen, spreadsheet, dan slide”",
      description: "Pilih akses agen pribadi ke “Dokumen, spreadsheet, dan slide” (nonaktif, hanya baca, atau boleh mengubah). Hak akses agen tidak pernah melebihi hak pemiliknya.",
      options: { "off": "Nonaktif", "read": "Hanya baca", "change": "Boleh mengubah" },
    },
    "copilot.agentAppChat": {
      label: "Akses agen ke “Chat”",
      description: "Pilih akses agen pribadi ke “Chat” (nonaktif, hanya baca, atau boleh mengubah). Hak akses agen tidak pernah melebihi hak pemiliknya.",
      options: { "off": "Nonaktif", "read": "Hanya baca", "change": "Boleh mengubah" },
    },
    "copilot.agentAppMail": {
      label: "Akses agen ke “Email”",
      description: "Pilih akses agen pribadi ke “Email” (nonaktif, hanya baca, atau boleh mengubah). Hak akses agen tidak pernah melebihi hak pemiliknya.",
      options: { "off": "Nonaktif", "read": "Hanya baca", "change": "Boleh mengubah" },
    },
    "copilot.agentAppCalendar": {
      label: "Akses agen ke “Kalender”",
      description: "Pilih akses agen pribadi ke “Kalender” (nonaktif, hanya baca, atau boleh mengubah). Hak akses agen tidak pernah melebihi hak pemiliknya.",
      options: { "off": "Nonaktif", "read": "Hanya baca", "change": "Boleh mengubah" },
    },
    "copilot.agentAppContacts": {
      label: "Akses agen ke “Kontak”",
      description: "Pilih akses agen pribadi ke “Kontak” (nonaktif, hanya baca, atau boleh mengubah). Hak akses agen tidak pernah melebihi hak pemiliknya.",
      options: { "off": "Nonaktif", "read": "Hanya baca", "change": "Boleh mengubah" },
    },
    "copilot.agentAppMeet": {
      label: "Akses agen ke “Meet”",
      description: "Pilih akses agen pribadi ke “Meet” (nonaktif, hanya baca, atau boleh mengubah). Hak akses agen tidak pernah melebihi hak pemiliknya.",
      options: { "off": "Nonaktif", "read": "Hanya baca", "change": "Boleh mengubah" },
    },
    "copilot.agentAppSites": {
      label: "Akses agen ke “Situs”",
      description: "Pilih akses agen pribadi ke “Situs” (nonaktif, hanya baca, atau boleh mengubah). Hak akses agen tidak pernah melebihi hak pemiliknya.",
      options: { "off": "Nonaktif", "read": "Hanya baca", "change": "Boleh mengubah" },
    },
    "copilot.agentAppAutomation": {
      label: "Akses agen ke “Alur”",
      description: "Pilih akses agen pribadi ke “Alur” (nonaktif, hanya baca, atau boleh mengubah). Hak akses agen tidak pernah melebihi hak pemiliknya.",
      options: { "off": "Nonaktif", "read": "Hanya baca", "change": "Boleh mengubah" },
    },
    "copilot.agentAppKnowledge": {
      label: "Akses agen ke “Pengetahuan”",
      description: "Pilih akses agen pribadi ke “Pengetahuan” (nonaktif, hanya baca, atau boleh mengubah). Hak akses agen tidak pernah melebihi hak pemiliknya.",
      options: { "off": "Nonaktif", "read": "Hanya baca", "change": "Boleh mengubah" },
    },
    "copilot.agentAppMedia": {
      label: "Akses agen ke “Gambar dan video”",
      description: "Pilih akses agen pribadi ke “Gambar dan video” (nonaktif, hanya baca, atau boleh mengubah). Hak akses agen tidak pernah melebihi hak pemiliknya.",
      options: { "off": "Nonaktif", "read": "Hanya baca", "change": "Boleh mengubah" },
    },
    "copilot.agentHosts": {
      label: "Agen memandu rapat",
      description: "Mengizinkan pemilik menunjuk agen pribadi untuk memandu rapatnya. Aktif kecuali dinonaktifkan di tingkat yang lebih tinggi. Jika nonaktif, opsi penunjukan tidak tersedia dan aturan ini ditampilkan.",
    },
    "copilot.agentAttends": {
      label: "Agen menghadiri rapat mewakili pemilik",
      description: "Mengizinkan agen pribadi mewakili pemilik yang berhalangan hadir dalam rapat. Aktif kecuali dinonaktifkan di tingkat yang lebih tinggi.",
    },
    "copilot.agentManagesSpaces": {
      label: "Pengelolaan ruang oleh agen",
      description: "Mengizinkan penunjukan agen pribadi untuk mengelola ruang di Chat. Aktif kecuali dinonaktifkan di tingkat yang lebih tinggi.",
    },
    "copilot.agentNames": {
      label: "Usulan nama agen",
      description: "Daftar usulan nama agen baru ini menggantikan daftar per bahasa di ruang kerja. Nama anggota tidak pernah diusulkan.",
    },
    "copilot.agentDailyBudget": {
      label: "Anggaran harian agen (panggilan model)",
      description: "Batas harian panggilan model mandiri menurut zona waktu pemilik. Setelah habis, agen menunggu hingga esok tetapi tetap menjawab di Copilot. Default 250 mengikuti kuota harian Gemini 2.5 Flash pada paket gratis Gemini API dari Google.",
    },
    "copilot.prepareMyMeetings": {
      label: "Siapkan rapat saya",
      description: "Menyiapkan dokumen pribadi beserta sumbernya 30 menit sebelum rapat yang Anda selenggarakan atau hadiri.",
    },
    "copilot.lightMeetingPreparation": {
      label: "Tampilkan pratinjau rapat singkat",
      description: "Menampilkan hingga tiga poin beserta sumber di chat pribadi sebelum rapat. Dokumen persiapan yang dapat diedit hanya dibuat jika diminta.",
    },
    "copilot.allowMeetingPreparation": {
      label: "Izinkan persiapan rapat pribadi",
      description: "Mengizinkan karyawan mengaktifkan dokumen persiapan pribadi untuk rapat di kalender mereka.",
    },
    "copilot.agentApprovalFlows": {
      label: "Persetujuan yang saya wakilkan kepada agen",
      description: "Masukkan ID alur yang langkah persetujuannya ditujukan kepada Anda dan akan disetujui agen atas nama Anda, atau * untuk semuanya. Jawaban menyebutkan agen. Aturan organisasi tetap berlaku.",
    },
  },
  "vi-VN": {
    "copilot.agentExternalActions": {
      label: "Thao tác của tác nhân ngoài không gian làm việc",
      description: "Giới hạn thao tác của tác nhân bên ngoài không gian làm việc. Bạn có thể cho phép, yêu cầu hỏi trước hoặc cấm thao tác này.",
      options: { "forbidden": "Bị cấm", "ask": "Hỏi trước", "allowed": "Được phép" },
    },
    "copilot.agentSubmitForms": {
      label: "Tác nhân gửi biểu mẫu",
      description: "Theo mặc định, tác nhân cá nhân hiển thị câu trả lời và hỏi trước khi thay mặt chủ sở hữu gửi biểu mẫu. Bạn cũng có thể cho phép hoặc cấm gửi.",
      options: { "forbidden": "Bị cấm", "ask": "Hỏi trước", "allowed": "Được phép" },
    },
    "copilot.agentHearsMeetings": {
      label: "Quy tắc cho tác nhân nghe cuộc họp",
      description: "Cho phép tác nhân được chỉ định nghe cuộc gọi trực tiếp. Mặc định bật trừ khi cấp trên tắt.",
    },
    "copilot.agentHearsWithGuests": {
      label: "Quy tắc cho tác nhân nghe cuộc họp có khách",
      description: "Cho phép tác nhân được chỉ định nghe trực tiếp cuộc gọi có khách. Nếu tắt, tác nhân không thể nghe khi có khách và ngừng nghe khi khách tham gia.",
    },
    "copilot.agentHostAdmit": {
      label: "Tác nhân chủ trì · Cho người tham gia vào từ phòng chờ",
      description: "Quyền tối đa của tác nhân đối với “Cho người tham gia vào từ phòng chờ”. Có thể cấm, hỏi chủ trì trước hoặc cho phép khi chủ trì đồng ý.",
      options: { "never": "Không bao giờ", "ask": "Hỏi trước", "free": "Cho phép nếu chủ trì đồng ý" },
    },
    "copilot.agentHostAgenda": {
      label: "Tác nhân chủ trì · Quản lý chương trình họp và ghi chú",
      description: "Quyền tối đa của tác nhân đối với “Chuyển mục họp, tạm gác chủ đề, ghi quyết định và câu hỏi còn bỏ ngỏ”. Có thể cấm, hỏi chủ trì trước hoặc cho phép khi chủ trì đồng ý.",
      options: { "never": "Không bao giờ", "ask": "Hỏi trước", "free": "Cho phép nếu chủ trì đồng ý" },
    },
    "copilot.agentHostEndCall": {
      label: "Tác nhân chủ trì · Kết thúc cuộc gọi cho mọi người",
      description: "Quyền tối đa của tác nhân đối với “Kết thúc cuộc gọi cho mọi người”. Có thể cấm, hỏi chủ trì trước hoặc cho phép khi chủ trì đồng ý.",
      options: { "never": "Không bao giờ", "ask": "Hỏi trước", "free": "Cho phép nếu chủ trì đồng ý" },
    },
    "copilot.agentHostLock": {
      label: "Tác nhân chủ trì · Khóa cuộc họp hoặc đổi quyền phát",
      description: "Quyền tối đa của tác nhân đối với “Khóa cuộc họp hoặc đổi quyền phát”. Có thể cấm, hỏi chủ trì trước hoặc cho phép khi chủ trì đồng ý.",
      options: { "never": "Không bao giờ", "ask": "Hỏi trước", "free": "Cho phép nếu chủ trì đồng ý" },
    },
    "copilot.agentHostMessage": {
      label: "Tác nhân chủ trì · Phát biểu và nhắn tin trong cuộc gọi",
      description: "Quyền tối đa của tác nhân đối với “Phát biểu và nhắn tin trong cuộc gọi”. Có thể cấm, hỏi chủ trì trước hoặc cho phép khi chủ trì đồng ý.",
      options: { "never": "Không bao giờ", "ask": "Hỏi trước", "free": "Cho phép nếu chủ trì đồng ý" },
    },
    "copilot.agentHostMute": {
      label: "Tác nhân chủ trì · Tắt tiếng người tham gia và hạ tay đã giơ",
      description: "Quyền tối đa của tác nhân đối với “Tắt tiếng người tham gia và hạ tay đã giơ”. Có thể cấm, hỏi chủ trì trước hoặc cho phép khi chủ trì đồng ý.",
      options: { "never": "Không bao giờ", "ask": "Hỏi trước", "free": "Cho phép nếu chủ trì đồng ý" },
    },
    "copilot.agentHostRecord": {
      label: "Tác nhân chủ trì · Bắt đầu hoặc dừng ghi cuộc họp",
      description: "Quyền tối đa của tác nhân đối với “Bắt đầu hoặc dừng ghi cuộc họp”. Có thể cấm, hỏi chủ trì trước hoặc cho phép khi chủ trì đồng ý.",
      options: { "never": "Không bao giờ", "ask": "Hỏi trước", "free": "Cho phép nếu chủ trì đồng ý" },
    },
    "copilot.agentHostRemoveParticipant": {
      label: "Tác nhân chủ trì · Xóa người tham gia khỏi cuộc gọi",
      description: "Quyền tối đa của tác nhân đối với “Xóa người tham gia khỏi cuộc gọi”. Có thể cấm, hỏi chủ trì trước hoặc cho phép khi chủ trì đồng ý.",
      options: { "never": "Không bao giờ", "ask": "Hỏi trước", "free": "Cho phép nếu chủ trì đồng ý" },
    },
    "copilot.agentOrganizationAgentSpaces": {
      label: "Tác nhân tổ chức trong không gian",
      description: "Cho phép quản lý chỉ định tác nhân của tổ chức đã được phân bổ cho không gian đó. Nếu tắt, chỉ có thể chỉ định tác nhân cá nhân.",
    },
    "copilot.agentSpaceAdmit": {
      label: "Tác nhân không gian · Duyệt yêu cầu tham gia và đề xuất thành viên",
      description: "Quyền tối đa của tác nhân đối với “Duyệt yêu cầu hoặc đề xuất thành viên theo quy tắc tham gia không gian”. Có thể cấm, hỏi quản lý trước hoặc cho phép khi quản lý đồng ý.",
      options: { "never": "Không bao giờ", "ask": "Hỏi trước", "free": "Cho phép nếu quản lý đồng ý" },
    },
    "copilot.agentSpaceAnswer": {
      label: "Tác nhân không gian · Trả lời câu hỏi và chào đón thành viên mới",
      description: "Quyền tối đa của tác nhân đối với “Trả lời câu hỏi và chào đón thành viên mới”. Có thể cấm, hỏi quản lý trước hoặc cho phép khi quản lý đồng ý.",
      options: { "never": "Không bao giờ", "ask": "Hỏi trước", "free": "Cho phép nếu quản lý đồng ý" },
    },
    "copilot.agentSpaceDecisionLog": {
      label: "Tác nhân không gian · Ghi quyết định vào nhật ký của không gian",
      description: "Quyền tối đa của tác nhân đối với “Ghi quyết định vào nhật ký của không gian”. Có thể cấm, hỏi quản lý trước hoặc cho phép khi quản lý đồng ý.",
      options: { "never": "Không bao giờ", "ask": "Hỏi trước", "free": "Cho phép nếu quản lý đồng ý" },
    },
    "copilot.agentSpaceManagedMode": {
      label: "Chế độ quản lý của tác nhân không gian",
      description: "Cho phép quản lý bật chế độ quản lý để tác nhân không gian hoạt động ngay cả khi không được nhắc tên. Nếu tắt, tác nhân chỉ phản hồi khi được nhắc tên.",
    },
    "copilot.agentSpacePin": {
      label: "Tác nhân không gian · Ghim và bỏ ghim tin nhắn",
      description: "Quyền tối đa của tác nhân đối với “Ghim và bỏ ghim tin nhắn”. Có thể cấm, hỏi quản lý trước hoặc cho phép khi quản lý đồng ý.",
      options: { "never": "Không bao giờ", "ask": "Hỏi trước", "free": "Cho phép nếu quản lý đồng ý" },
    },
    "copilot.agentSpaceSummaries": {
      label: "Tác nhân không gian · Đăng tóm tắt không gian và kết luận của chuỗi thảo luận",
      description: "Quyền tối đa của tác nhân đối với “Đăng tóm tắt không gian và kết luận của chuỗi thảo luận”. Có thể cấm, hỏi quản lý trước hoặc cho phép khi quản lý đồng ý.",
      options: { "never": "Không bao giờ", "ask": "Hỏi trước", "free": "Cho phép nếu quản lý đồng ý" },
    },
    "copilot.agentSpaceTodos": {
      label: "Tác nhân không gian · Đề xuất việc cá nhân và đăng lời nhắc",
      description: "Quyền tối đa của tác nhân đối với “Đề xuất việc cá nhân và đăng lời nhắc”. Có thể cấm, hỏi quản lý trước hoặc cho phép khi quản lý đồng ý.",
      options: { "never": "Không bao giờ", "ask": "Hỏi trước", "free": "Cho phép nếu quản lý đồng ý" },
    },
    "copilot.agentWakeConcurrency": {
      label: "Số lần đánh thức chủ động đồng thời mỗi tổ chức",
      description: "Số tác vụ đánh thức chủ động tối đa mà tổ chức có thể chạy đồng thời trong hàng đợi copilot.agents (mặc định 4, tối đa 64). Tăng khi các nhóm dùng khoảng 1 phút.",
    },
    "copilot.agentWakeMinMinutes": {
      label: "Khoảng đánh thức tối thiểu cho phép (phút)",
      description: "Khoảng cách tối thiểu giữa các lần chủ động kiểm tra (1 đến 1440 phút, mặc định 10). Cấp dưới chỉ được tăng mức tối thiểu. Đặt ở cấp tổ chức, ví dụ 1, để phòng ban, nhóm hoặc cá nhân được rút ngắn khoảng cách đến giới hạn này.",
    },
    "copilot.agentWakeMinutes": {
      label: "Khoảng cách giữa các lần kiểm tra của tác nhân (phút)",
      description: "Khoảng cách giữa các lần kiểm tra trong giờ làm (1 đến 1440 phút, mặc định 10). Cấp dưới chỉ được giảm tần suất trừ khi cấp trên cho phép.",
    },
    "copilot.agentWakeSchedule": {
      label: "Lịch kiểm tra của tác nhân",
      description: "Tần suất tác nhân cá nhân kiểm tra công việc trong giờ làm của từng nhân viên. Sự kiện liên quan trong không gian làm việc cũng có thể đánh thức tác nhân.",
    },
    "copilot.callBargeInMs": {
      label: "Thời lượng nói để ngắt lời tác nhân (ms)",
      description: "Thời gian người tham gia phải nói liên tục để ngắt lời tác nhân chủ trì, tránh bị ngắt bởi tiếng ồn ngắn.",
    },
    "copilot.callSpeakingShare": {
      label: "Tỷ lệ phát biểu tối đa của tác nhân (%)",
      description: "Tỷ lệ phần trăm tối đa của thời gian phát biểu dành cho tác nhân chủ trì ngoài lúc trình bày.",
    },
    "copilot.callTurnPauseMs": {
      label: "Thời gian chờ trước khi nói trong cuộc gọi (ms)",
      description: "Số mili giây tác nhân chủ trì chờ sau khi người tham gia nói xong trước khi bắt đầu nói.",
    },
    "copilot.callUnpromptedCooldownSeconds": {
      label: "Khoảng cách giữa các lần chủ trì chủ động phát biểu (giây)",
      description: "Số giây tối thiểu giữa hai lần tác nhân chủ trì chủ động phát biểu trong cuộc gọi (AGH-032).",
    },
    "copilot.callUnpromptedPerHour": {
      label: "Số lần tác nhân chủ trì chủ động phát biểu mỗi giờ",
      description: "Số lần tối đa tác nhân chủ trì được chủ động phát biểu mỗi giờ trong cùng cuộc gọi (AGH-032). Tác nhân vẫn trả lời câu hỏi trực tiếp.",
    },
    "copilot.maxTurns": {
      label: "Lượt gọi mô hình cho mỗi câu trả lời",
      description: "Số lần tối đa Copilot gọi mô hình để trả lời một yêu cầu. Sau mỗi lần gọi, các công cụ được yêu cầu sẽ chạy. Mặc định là 10 như max_turns của OpenAI Agents SDK. Tổ chức có thể giảm giới hạn.",
    },
    "copilot.meetingRecaps": {
      label: "Tóm tắt cuộc họp đã bỏ lỡ",
      description: "Nếu bạn được mời nhưng vắng mặt và có quyền đọc biên bản, tác nhân không gian làm việc sẽ gửi riêng bản tóm tắt khi có biên bản.",
    },
    "copilot.policy": {
      label: "Chính sách của tổ chức đối với trợ lý",
      description: "Mọi trợ lý trong tổ chức ưu tiên các chỉ dẫn này, chẳng hạn về thông tin cần bảo mật và cách xử lý dữ liệu khách hàng. Tệp agent.md cá nhân không thể thay đổi chỉ dẫn. Chỉ dẫn không cấp quyền truy cập.",
    },
    "copilot.profile": {
      label: "Chỉ dẫn",
      description: "Chỉ dẫn cho trợ lý viết bằng Markdown trong phần nội dung của agent.md, nêu rõ đối tượng phục vụ, cách làm việc và ưu tiên. Chỉ dẫn không cấp quyền truy cập hay bật công cụ.",
    },
    "copilot.profile.language": {
      label: "Ngôn ngữ trả lời",
      description: "Thẻ ngôn ngữ trả lời như en-US hoặc zh-CN. Nếu để trống, trợ lý trả lời theo ngôn ngữ của câu hỏi.",
    },
    "copilot.profile.name": {
      label: "Tên trợ lý",
      description: "Tên trợ lý dùng để tự giới thiệu. Mặc định dùng tên do tổ chức đặt. Mỗi người có thể đổi nếu tổ chức không khoá.",
    },
    "copilot.profile.style": {
      label: "Văn phong",
      description: "Văn phong của trợ lý có thể cân bằng, súc tích, chi tiết, thân thiện hoặc trang trọng.",
      options: { "balanced": "Cân bằng", "concise": "Ngắn gọn", "detailed": "Chi tiết", "friendly": "Thân thiện", "formal": "Trang trọng" },
    },
    "copilot.readAloud": {
      label: "Đọc to câu trả lời của Copilot",
      description: "Đọc to mỗi câu trả lời mới của Copilot khi nhận bằng mô hình giọng nói của tổ chức hoặc giọng của thiết bị nếu được phép dùng bộ máy cục bộ. Mỗi người phải tự bật. Nút dưới câu trả lời luôn có thể đọc riêng câu đó.",
    },
    "copilot.retentionDays": {
      label: "Thời gian lưu cuộc trò chuyện (ngày)",
      description: "Thời gian lưu sau lượt trao đổi cuối với Copilot. Mặc định 548 ngày, tương đương 18 tháng Google lưu hoạt động trong ứng dụng Gemini nếu người dùng không chọn khác.",
    },
    "copilot.pendingChanges.ownRequests": {
      label: "Yêu cầu sửa tài liệu gửi trực tiếp cho thư ký cá nhân",
      description: "Nội dung sửa tài liệu yêu cầu trực tiếp với thư ký trong cuộc trò chuyện được ghi ngay và có thể hoàn tác một bước (direct) hoặc đưa vào cây làm việc để xác nhận (pending). Cấp dưới chỉ có thể siết chặt quy tắc.",
      options: { "pending": "Thay đổi chờ xác nhận (cây làm việc)", "direct": "Sửa trực tiếp và hoàn tác trong một bước" },
    },
    "copilot.pendingChanges.autonomous": {
      label: "Tác nhân tự sửa tài liệu",
      description: "Thay đổi tự động trên tài liệu cá nhân do thư ký hoặc quy trình cá nhân thực hiện sẽ vào cây làm việc để xác nhận (mặc định pending) hoặc ghi ngay khi quy tắc cho phép (direct). Thay đổi của tác nhân MCP, OAuth, trình duyệt bên ngoài và trên bộ nhớ dùng chung luôn vào cây làm việc. Cấp dưới tổ chức chỉ được siết chặt quy tắc.",
      options: { "pending": "Thay đổi chờ xác nhận (cây làm việc)", "direct": "Sửa trực tiếp nếu quy tắc cho phép" },
    },
    "copilot.pendingChanges.detailDeleteCells": {
      label: "Ngưỡng xóa ô cần xem chi tiết",
      description: "Nếu số ô bảng tính bị xóa trong thay đổi đang chờ vượt quá giá trị này (mặc định 50), phải mở chi tiết trước khi xác nhận. Cấp dưới chỉ có thể hạ ngưỡng này.",
    },
    "copilot.pendingChanges.detailDeleteParagraphs": {
      label: "Ngưỡng xóa đoạn văn cần xem chi tiết",
      description: "Nếu số đoạn văn bị xóa trong thay đổi tài liệu đang chờ vượt quá giá trị này (mặc định 10), phải mở chi tiết trước khi xác nhận. Cấp dưới chỉ có thể hạ ngưỡng này.",
    },
    "copilot.personalSkills": {
      label: "Kỹ năng tự tạo",
      description: "Cho phép dùng kỹ năng tự viết cho tác nhân không gian làm việc trong Copilot và bước “Hỏi” của quy trình. Nếu tắt, kỹ năng cá nhân vẫn ở Drive nhưng không được dùng. Kỹ năng tổ chức đã phát hành không bị ảnh hưởng.",
    },
    "copilot.agentAutonomy": {
      label: "Mức tự chủ của tác nhân",
      description: "Phạm vi tác nhân tự thực hiện trước khi hỏi (WSA-011). Với suggest, tác nhân chỉ đề xuất. Với forMe, tác nhân thực hiện việc chỉ ảnh hưởng đến chủ sở hữu và đề xuất phần còn lại. Với forMeAndOthers, tác nhân còn có thể tác động đến người khác theo quy tắc cá nhân. Mỗi cấp có thể giới hạn hoặc khóa lựa chọn của cấp dưới. Mặc định là forMe.",
      options: { "suggest": "Gợi ý", "forMe": "Cho tôi", "forMeAndOthers": "Cho tôi và người khác theo quy tắc của tôi" },
    },
    "copilot.agentProactive": {
      label: "Chế độ chủ động của tác nhân",
      description: "Cho phép tác nhân cá nhân tự làm việc theo lịch và sự kiện ngoài việc trả lời trong Copilot. Mặc định bật trừ khi cấp trên tắt.",
    },
    "copilot.agentMemory": {
      label: "Bộ nhớ của tác nhân",
      description: "Cho phép tác nhân ghi chú về công việc và sở thích của chủ sở hữu. Chủ sở hữu có thể đọc, sửa và xóa ghi chú.",
    },
    "copilot.agentReadActions": {
      label: "Quyền đọc của tác nhân",
      description: "Tác nhân cá nhân có thể dùng chức năng chỉ đọc không? Bạn có thể cho phép, yêu cầu hỏi trước hoặc cấm thao tác này.",
      options: { "forbidden": "Bị cấm", "ask": "Hỏi trước", "allowed": "Được phép" },
    },
    "copilot.agentWriteActions": {
      label: "Quyền thay đổi của tác nhân",
      description: "Tác nhân cá nhân có thể dùng chức năng thay đổi không gian làm việc không? Bạn có thể cho phép, yêu cầu hỏi trước hoặc cấm thao tác này.",
      options: { "forbidden": "Bị cấm", "ask": "Hỏi trước", "allowed": "Được phép" },
    },
    "copilot.agentDestructiveActions": {
      label: "Thao tác không thể hoàn tác của tác nhân",
      description: "Theo mặc định, tác nhân cá nhân hỏi trước khi thực hiện thao tác không thể hoàn tác như xóa vĩnh viễn. Bạn cũng có thể cấm các thao tác này.",
      options: { "forbidden": "Bị cấm", "ask": "Hỏi trước", "allowed": "Được phép" },
    },
    "copilot.agentOutsideMail": {
      label: "Tác nhân gửi thư ra ngoài tổ chức",
      description: "Tác nhân cá nhân có thể gửi thư ra ngoài tổ chức không? Bạn có thể cho phép, yêu cầu hỏi trước hoặc cấm thao tác này.",
      options: { "forbidden": "Bị cấm", "ask": "Hỏi trước", "allowed": "Được phép" },
    },
    "copilot.agentSpeaksChat": {
      label: "Tác nhân · Trò chuyện thay mặt chủ sở hữu",
      description: "Quyền “Trò chuyện thay mặt chủ sở hữu” của tác nhân cá nhân. Bạn có thể cho phép, yêu cầu hỏi trước hoặc cấm thao tác này. Ở chế độ “Cho tôi”, tác nhân vẫn chỉ đề xuất những việc ảnh hưởng đến người khác.",
      options: { "forbidden": "Bị cấm", "ask": "Hỏi trước", "allowed": "Được phép" },
    },
    "copilot.agentSpeaksMail": {
      label: "Tác nhân · Gửi thư thay mặt chủ sở hữu",
      description: "Quyền “Gửi thư thay mặt chủ sở hữu” của tác nhân cá nhân. Bạn có thể cho phép, yêu cầu hỏi trước hoặc cấm thao tác này. Ở chế độ “Cho tôi”, tác nhân vẫn chỉ đề xuất những việc ảnh hưởng đến người khác.",
      options: { "forbidden": "Bị cấm", "ask": "Hỏi trước", "allowed": "Được phép" },
    },
    "copilot.agentSpeaksInvitations": {
      label: "Tác nhân · Gửi lời mời thay mặt chủ sở hữu",
      description: "Quyền “Gửi lời mời thay mặt chủ sở hữu” của tác nhân cá nhân. Bạn có thể cho phép, yêu cầu hỏi trước hoặc cấm thao tác này. Ở chế độ “Cho tôi”, tác nhân vẫn chỉ đề xuất những việc ảnh hưởng đến người khác.",
      options: { "forbidden": "Bị cấm", "ask": "Hỏi trước", "allowed": "Được phép" },
    },
    "copilot.agentSpeaksComments": {
      label: "Tác nhân · Bình luận thay mặt chủ sở hữu",
      description: "Quyền “Bình luận thay mặt chủ sở hữu” của tác nhân cá nhân. Bạn có thể cho phép, yêu cầu hỏi trước hoặc cấm thao tác này. Ở chế độ “Cho tôi”, tác nhân vẫn chỉ đề xuất những việc ảnh hưởng đến người khác.",
      options: { "forbidden": "Bị cấm", "ask": "Hỏi trước", "allowed": "Được phép" },
    },
    "copilot.agentAppDrive": {
      label: "Quyền của tác nhân trong “Drive”",
      description: "Chọn quyền của tác nhân cá nhân trong “Drive” (tắt, chỉ đọc hoặc cho phép thay đổi). Quyền của tác nhân không bao giờ vượt quá quyền của chủ sở hữu.",
      options: { "off": "Tắt", "read": "Chỉ đọc", "change": "Có thể thay đổi" },
    },
    "copilot.agentAppOffice": {
      label: "Quyền của tác nhân trong “Tài liệu, bảng tính và trang trình bày”",
      description: "Chọn quyền của tác nhân cá nhân trong “Tài liệu, bảng tính và trang trình bày” (tắt, chỉ đọc hoặc cho phép thay đổi). Quyền của tác nhân không bao giờ vượt quá quyền của chủ sở hữu.",
      options: { "off": "Tắt", "read": "Chỉ đọc", "change": "Có thể thay đổi" },
    },
    "copilot.agentAppChat": {
      label: "Quyền của tác nhân trong “Chat”",
      description: "Chọn quyền của tác nhân cá nhân trong “Chat” (tắt, chỉ đọc hoặc cho phép thay đổi). Quyền của tác nhân không bao giờ vượt quá quyền của chủ sở hữu.",
      options: { "off": "Tắt", "read": "Chỉ đọc", "change": "Có thể thay đổi" },
    },
    "copilot.agentAppMail": {
      label: "Quyền của tác nhân trong “Thư”",
      description: "Chọn quyền của tác nhân cá nhân trong “Thư” (tắt, chỉ đọc hoặc cho phép thay đổi). Quyền của tác nhân không bao giờ vượt quá quyền của chủ sở hữu.",
      options: { "off": "Tắt", "read": "Chỉ đọc", "change": "Có thể thay đổi" },
    },
    "copilot.agentAppCalendar": {
      label: "Quyền của tác nhân trong “Lịch”",
      description: "Chọn quyền của tác nhân cá nhân trong “Lịch” (tắt, chỉ đọc hoặc cho phép thay đổi). Quyền của tác nhân không bao giờ vượt quá quyền của chủ sở hữu.",
      options: { "off": "Tắt", "read": "Chỉ đọc", "change": "Có thể thay đổi" },
    },
    "copilot.agentAppContacts": {
      label: "Quyền của tác nhân trong “Danh bạ”",
      description: "Chọn quyền của tác nhân cá nhân trong “Danh bạ” (tắt, chỉ đọc hoặc cho phép thay đổi). Quyền của tác nhân không bao giờ vượt quá quyền của chủ sở hữu.",
      options: { "off": "Tắt", "read": "Chỉ đọc", "change": "Có thể thay đổi" },
    },
    "copilot.agentAppMeet": {
      label: "Quyền của tác nhân trong “Meet”",
      description: "Chọn quyền của tác nhân cá nhân trong “Meet” (tắt, chỉ đọc hoặc cho phép thay đổi). Quyền của tác nhân không bao giờ vượt quá quyền của chủ sở hữu.",
      options: { "off": "Tắt", "read": "Chỉ đọc", "change": "Có thể thay đổi" },
    },
    "copilot.agentAppSites": {
      label: "Quyền của tác nhân trong “Trang web”",
      description: "Chọn quyền của tác nhân cá nhân trong “Trang web” (tắt, chỉ đọc hoặc cho phép thay đổi). Quyền của tác nhân không bao giờ vượt quá quyền của chủ sở hữu.",
      options: { "off": "Tắt", "read": "Chỉ đọc", "change": "Có thể thay đổi" },
    },
    "copilot.agentAppAutomation": {
      label: "Quyền của tác nhân trong “Luồng”",
      description: "Chọn quyền của tác nhân cá nhân trong “Luồng” (tắt, chỉ đọc hoặc cho phép thay đổi). Quyền của tác nhân không bao giờ vượt quá quyền của chủ sở hữu.",
      options: { "off": "Tắt", "read": "Chỉ đọc", "change": "Có thể thay đổi" },
    },
    "copilot.agentAppKnowledge": {
      label: "Quyền của tác nhân trong “Kiến thức”",
      description: "Chọn quyền của tác nhân cá nhân trong “Kiến thức” (tắt, chỉ đọc hoặc cho phép thay đổi). Quyền của tác nhân không bao giờ vượt quá quyền của chủ sở hữu.",
      options: { "off": "Tắt", "read": "Chỉ đọc", "change": "Có thể thay đổi" },
    },
    "copilot.agentAppMedia": {
      label: "Quyền của tác nhân trong “Hình ảnh và video”",
      description: "Chọn quyền của tác nhân cá nhân trong “Hình ảnh và video” (tắt, chỉ đọc hoặc cho phép thay đổi). Quyền của tác nhân không bao giờ vượt quá quyền của chủ sở hữu.",
      options: { "off": "Tắt", "read": "Chỉ đọc", "change": "Có thể thay đổi" },
    },
    "copilot.agentHosts": {
      label: "Tác nhân chủ trì cuộc họp",
      description: "Cho phép chỉ định tác nhân cá nhân chủ trì cuộc họp của mình. Mặc định bật trừ khi cấp trên tắt. Khi tắt, tùy chọn chỉ định bị vô hiệu hóa và quy tắc này hiển thị.",
    },
    "copilot.agentAttends": {
      label: "Tác nhân dự họp thay người dùng",
      description: "Cho phép tác nhân cá nhân dự họp thay khi chủ sở hữu vắng mặt. Mặc định bật trừ khi cấp trên tắt.",
    },
    "copilot.agentManagesSpaces": {
      label: "Tác nhân quản lý không gian",
      description: "Cho phép chỉ định tác nhân cá nhân quản lý một không gian trong Trò chuyện. Mặc định bật trừ khi cấp trên tắt.",
    },
    "copilot.agentNames": {
      label: "Tên đề xuất cho tác nhân",
      description: "Danh sách tên gợi ý cho tác nhân mới này thay thế các danh sách theo ngôn ngữ của không gian làm việc. Hệ thống không đề xuất tên thành viên.",
    },
    "copilot.agentDailyBudget": {
      label: "Ngân sách mỗi ngày của tác nhân (lượt gọi mô hình)",
      description: "Giới hạn lượt tự gọi mô hình mỗi ngày theo múi giờ của chủ sở hữu. Khi hết, tác nhân tạm dừng việc tự làm đến ngày mai nhưng vẫn trả lời trong Copilot. Mặc định 250 lượt theo hạn mức hằng ngày của Gemini 2.5 Flash trên gói Gemini API miễn phí của Google.",
    },
    "copilot.prepareMyMeetings": {
      label: "Chuẩn bị cuộc họp của tôi",
      description: "Chuẩn bị tài liệu riêng tư có dẫn nguồn 30 phút trước cuộc họp bạn tổ chức hoặc tham gia.",
    },
    "copilot.lightMeetingPreparation": {
      label: "Hiện bản xem trước ngắn gọn về cuộc họp",
      description: "Hiển thị tối đa ba ý có dẫn nguồn trong cuộc trò chuyện riêng trước buổi họp. Chỉ tạo tài liệu chuẩn bị có thể chỉnh sửa khi được yêu cầu.",
    },
    "copilot.allowMeetingPreparation": {
      label: "Cho phép chuẩn bị họp cá nhân",
      description: "Cho phép nhân viên bật tài liệu chuẩn bị riêng tư cho các cuộc họp trên lịch của mình.",
    },
    "copilot.agentApprovalFlows": {
      label: "Phê duyệt mà tác nhân thực hiện thay tôi",
      description: "Nhập ID quy trình để tác nhân thay bạn phê duyệt các bước được giao cho bạn, hoặc * cho tất cả. Câu trả lời ghi rõ tác nhân đã phê duyệt. Quy tắc của tổ chức vẫn áp dụng.",
    },
  },
  "ar-SA": {
    "copilot.agentExternalActions": {
      label: "إجراءات الوكيل خارج مساحة العمل",
      description: "يحدّد أقصى صلاحيات الوكيل خارج مساحة العمل. يمكن السماح بالإجراء أو اشتراط طلب الإذن أولًا أو منعه.",
      options: { "forbidden": "محظور", "ask": "السؤال أولًا", "allowed": "مسموح" },
    },
    "copilot.agentSubmitForms": {
      label: "إرسال النماذج بواسطة الوكيل",
      description: "يعرض الوكيل الشخصي الإجابة ويطلب تأكيدًا تلقائيًا قبل إرسال النموذج نيابة عن صاحبه. ويمكنك أيضًا السماح بالإرسال أو منعه.",
      options: { "forbidden": "محظور", "ask": "السؤال أولًا", "allowed": "مسموح" },
    },
    "copilot.agentHearsMeetings": {
      label: "قاعدة استماع الوكلاء للاجتماعات",
      description: "يتيح للوكيل المعيّن الاستماع إلى المكالمة مباشرةً. مفعّل ما لم يعطّله مستوى أعلى.",
    },
    "copilot.agentHearsWithGuests": {
      label: "قاعدة استماع الوكلاء لاجتماعات بها ضيوف",
      description: "يسمح للوكيل المعيّن بالاستماع إلى المكالمة مباشرةً بوجود ضيف. عند الإيقاف لا يبدأ الاستماع بوجود ضيف ويتوقف فور انضمام ضيف.",
    },
    "copilot.agentHostAdmit": {
      label: "الوكيل المضيف · السماح للمشاركين بالدخول من غرفة الانتظار",
      description: "الحد الأقصى لصلاحية الوكيل في «السماح للمشاركين بالدخول من غرفة الانتظار». يمكن المنع أو سؤال المضيف أولًا أو السماح بموافقته.",
      options: { "never": "أبدًا", "ask": "السؤال أولًا", "free": "مسموح بموافقة المضيف" },
    },
    "copilot.agentHostAgenda": {
      label: "الوكيل المضيف · إدارة جدول الأعمال والملاحظات",
      description: "الحد الأقصى لصلاحية الوكيل في «متابعة جدول الأعمال وتأجيل المواضيع وتسجيل القرارات والأسئلة المعلّقة». يمكن المنع أو سؤال المضيف أولًا أو السماح بموافقته.",
      options: { "never": "أبدًا", "ask": "السؤال أولًا", "free": "مسموح بموافقة المضيف" },
    },
    "copilot.agentHostEndCall": {
      label: "الوكيل المضيف · إنهاء المكالمة للجميع",
      description: "الحد الأقصى لصلاحية الوكيل في «إنهاء المكالمة للجميع». يمكن المنع أو سؤال المضيف أولًا أو السماح بموافقته.",
      options: { "never": "أبدًا", "ask": "السؤال أولًا", "free": "مسموح بموافقة المضيف" },
    },
    "copilot.agentHostLock": {
      label: "الوكيل المضيف · قفل الاجتماع أو تغيير أذونات البث",
      description: "الحد الأقصى لصلاحية الوكيل في «قفل الاجتماع أو تغيير أذونات البث». يمكن المنع أو سؤال المضيف أولًا أو السماح بموافقته.",
      options: { "never": "أبدًا", "ask": "السؤال أولًا", "free": "مسموح بموافقة المضيف" },
    },
    "copilot.agentHostMessage": {
      label: "الوكيل المضيف · التحدث ونشر الرسائل في دردشة المكالمة",
      description: "الحد الأقصى لصلاحية الوكيل في «التحدث ونشر الرسائل في دردشة المكالمة». يمكن المنع أو سؤال المضيف أولًا أو السماح بموافقته.",
      options: { "never": "أبدًا", "ask": "السؤال أولًا", "free": "مسموح بموافقة المضيف" },
    },
    "copilot.agentHostMute": {
      label: "الوكيل المضيف · كتم صوت المشاركين وخفض الأيدي المرفوعة",
      description: "الحد الأقصى لصلاحية الوكيل في «كتم صوت المشاركين وخفض الأيدي المرفوعة». يمكن المنع أو سؤال المضيف أولًا أو السماح بموافقته.",
      options: { "never": "أبدًا", "ask": "السؤال أولًا", "free": "مسموح بموافقة المضيف" },
    },
    "copilot.agentHostRecord": {
      label: "الوكيل المضيف · بدء تسجيل الاجتماع أو إيقافه",
      description: "الحد الأقصى لصلاحية الوكيل في «بدء تسجيل الاجتماع أو إيقافه». يمكن المنع أو سؤال المضيف أولًا أو السماح بموافقته.",
      options: { "never": "أبدًا", "ask": "السؤال أولًا", "free": "مسموح بموافقة المضيف" },
    },
    "copilot.agentHostRemoveParticipant": {
      label: "الوكيل المضيف · إزالة المشاركين من المكالمة",
      description: "الحد الأقصى لصلاحية الوكيل في «إزالة المشاركين من المكالمة». يمكن المنع أو سؤال المضيف أولًا أو السماح بموافقته.",
      options: { "never": "أبدًا", "ask": "السؤال أولًا", "free": "مسموح بموافقة المضيف" },
    },
    "copilot.agentOrganizationAgentSpaces": {
      label: "وكلاء المؤسسة في المساحات",
      description: "يتيح للمدير تعيين وكيل المؤسسة المخصّص لتلك المساحة. عند الإيقاف لا يمكن تعيين سوى الوكلاء الشخصيين.",
    },
    "copilot.agentSpaceAdmit": {
      label: "وكيل المساحة · قبول طلبات الانضمام واقتراح الأعضاء",
      description: "الحد الأقصى لصلاحية الوكيل في «قبول الطلبات أو اقتراح الأعضاء ضمن قواعد الانضمام إلى المساحة». يمكن المنع أو سؤال المدير أولًا أو السماح بموافقته.",
      options: { "never": "أبدًا", "ask": "السؤال أولًا", "free": "مسموح بموافقة المدير" },
    },
    "copilot.agentSpaceAnswer": {
      label: "وكيل المساحة · الإجابة عن الأسئلة والترحيب بالأعضاء الجدد",
      description: "الحد الأقصى لصلاحية الوكيل في «الإجابة عن الأسئلة والترحيب بالأعضاء الجدد». يمكن المنع أو سؤال المدير أولًا أو السماح بموافقته.",
      options: { "never": "أبدًا", "ask": "السؤال أولًا", "free": "مسموح بموافقة المدير" },
    },
    "copilot.agentSpaceDecisionLog": {
      label: "وكيل المساحة · تدوين القرارات في سجل المساحة",
      description: "الحد الأقصى لصلاحية الوكيل في «تدوين القرارات في سجل المساحة». يمكن المنع أو سؤال المدير أولًا أو السماح بموافقته.",
      options: { "never": "أبدًا", "ask": "السؤال أولًا", "free": "مسموح بموافقة المدير" },
    },
    "copilot.agentSpaceManagedMode": {
      label: "الوضع المُدار لوكلاء المساحة",
      description: "يتيح للمدير تفعيل الوضع المُدار ليتصرف وكيل المساحة دون الإشارة إليه. عند الإيقاف لا يردّ الوكيل إلا عند الإشارة إليه.",
    },
    "copilot.agentSpacePin": {
      label: "وكيل المساحة · تثبيت الرسائل وإلغاء تثبيتها",
      description: "الحد الأقصى لصلاحية الوكيل في «تثبيت الرسائل وإلغاء تثبيتها». يمكن المنع أو سؤال المدير أولًا أو السماح بموافقته.",
      options: { "never": "أبدًا", "ask": "السؤال أولًا", "free": "مسموح بموافقة المدير" },
    },
    "copilot.agentSpaceSummaries": {
      label: "وكيل المساحة · نشر ملخصات المساحة ونتائج سلاسل النقاش",
      description: "الحد الأقصى لصلاحية الوكيل في «نشر ملخصات المساحة ونتائج سلاسل النقاش». يمكن المنع أو سؤال المدير أولًا أو السماح بموافقته.",
      options: { "never": "أبدًا", "ask": "السؤال أولًا", "free": "مسموح بموافقة المدير" },
    },
    "copilot.agentSpaceTodos": {
      label: "وكيل المساحة · اقتراح مهام شخصية ونشر التذكيرات",
      description: "الحد الأقصى لصلاحية الوكيل في «اقتراح مهام شخصية ونشر التذكيرات». يمكن المنع أو سؤال المدير أولًا أو السماح بموافقته.",
      options: { "never": "أبدًا", "ask": "السؤال أولًا", "free": "مسموح بموافقة المدير" },
    },
    "copilot.agentWakeConcurrency": {
      label: "عمليات الإيقاظ الاستباقي المتزامنة لكل مؤسسة",
      description: "أقصى عدد من مهام الإيقاظ الاستباقي المتزامنة للمؤسسة في قائمة copilot.agents (تلقائيًا 4 وبحد أقصى 64). زِده عندما تستخدم الفرق فاصلًا قدره 1 دقيقة.",
    },
    "copilot.agentWakeMinMinutes": {
      label: "أقصر فاصل مسموح بين مرات الإيقاظ (بالدقائق)",
      description: "أقصر فاصل للفحوصات الاستباقية (من 1 إلى 1440 دقيقة، تلقائيًا 10). لا يمكن للمستويات الأدنى إلا رفع الحد الأدنى. اضبطه على مستوى المؤسسة، مثلًا على 1، لتتمكن الأقسام والمجموعات والأفراد من تقصير الفاصل حتى هذا الحد.",
    },
    "copilot.agentWakeMinutes": {
      label: "الفاصل بين فحوصات الوكيل (بالدقائق)",
      description: "الفاصل بين الفحوصات خلال ساعات العمل (من 1 إلى 1440 دقيقة، تلقائيًا 10). لا يمكن للمستويات الأدنى زيادة التكرار إلا بإذن من مستوى أعلى.",
    },
    "copilot.agentWakeSchedule": {
      label: "الفحوصات المجدولة للوكيل",
      description: "معدل تفقّد الوكلاء الشخصيين للمهام خلال ساعات عمل كل موظف. يمكن لأحداث مساحة العمل ذات الصلة أيضًا إيقاظ الوكيل.",
    },
    "copilot.callBargeInMs": {
      label: "مدة الكلام لمقاطعة الوكيل (مللي ثانية)",
      description: "المدة التي يجب أن يستمر فيها صوت المتحدث ليُوقف كلام الوكيل المضيف، كي لا تقاطعه الأصوات العابرة.",
    },
    "copilot.callSpeakingShare": {
      label: "النسبة القصوى لوقت كلام الوكيل (%)",
      description: "أقصى نسبة مئوية من وقت الكلام يمكن للوكيل المضيف استخدامها خارج العروض التقديمية.",
    },
    "copilot.callTurnPauseMs": {
      label: "مهلة قبل التحدث في المكالمة (مللي ثانية)",
      description: "عدد المللي ثانية التي ينتظرها الوكيل المضيف بعد أن يتوقف شخص عن الكلام قبل أن يبدأ حديثه.",
    },
    "copilot.callUnpromptedCooldownSeconds": {
      label: "الفاصل بين مداخلات الوكيل المضيف التلقائية (بالثواني)",
      description: "أقل عدد من الثواني بين مداخلتين تلقائيتين للوكيل المضيف في المكالمة (AGH-032).",
    },
    "copilot.callUnpromptedPerHour": {
      label: "مداخلات الوكيل المضيف التلقائية في الساعة",
      description: "أقصى عدد للمداخلات الصوتية التلقائية للوكيل المضيف في الساعة ضمن مكالمة واحدة (AGH-032). يظل الوكيل يجيب عن الأسئلة الموجّهة إليه مباشرةً.",
    },
    "copilot.maxTurns": {
      label: "عدد استدعاءات النموذج لكل إجابة",
      description: "أقصى عدد لاستدعاءات النموذج التي يجريها Copilot للرد على طلب واحد. تُشغّل الأدوات المطلوبة بعد كل استدعاء. القيمة التلقائية 10 مثل max_turns في OpenAI Agents SDK، ويمكن للمؤسسة خفضها.",
    },
    "copilot.meetingRecaps": {
      label: "ملخصات الاجتماعات الفائتة",
      description: "إذا فاتك اجتماع دُعيت إليه وكان يحق لك قراءة محضره، يرسل لك وكيل مساحة العمل ملخصًا خاصًا عند جاهزية المحضر.",
    },
    "copilot.policy": {
      label: "سياسة المؤسسة للمساعد",
      description: "يتّبع جميع مساعدي المؤسسة هذه التعليمات قبل التعليمات الشخصية، مثل ما يجب إبقاؤه سريًا وكيفية التعامل مع بيانات العملاء. لا يمكن لملف agent.md شخصي تغييرها، ولا تمنح صلاحيات وصول.",
    },
    "copilot.profile": {
      label: "التعليمات",
      description: "تعليمات المساعد بتنسيق Markdown في متن ملف agent.md. تحدد من يخدم وكيف يعمل وما يفضله. لا تمنح أي صلاحيات وصول ولا تفعّل أي أدوات.",
    },
    "copilot.profile.language": {
      label: "لغة الردود",
      description: "وسم لغة الرد مثل en-US أو zh-CN. إذا تركته فارغًا يردّ المساعد بلغة السؤال.",
    },
    "copilot.profile.name": {
      label: "اسم المساعد",
      description: "الاسم الذي يعرّف به المساعد نفسه. يُستخدم الاسم الذي تحدّده المؤسسة تلقائيًا ويمكن لكل شخص تغييره ما لم تقفله المؤسسة.",
    },
    "copilot.profile.style": {
      label: "الأسلوب",
      description: "أسلوب كتابة المساعد، متوازن أو موجز أو مفصّل أو ودّي أو رسمي.",
      options: { "balanced": "متوازن", "concise": "موجز", "detailed": "مفصّل", "friendly": "ودّي", "formal": "رسمي" },
    },
    "copilot.readAloud": {
      label: "قراءة إجابات Copilot بصوت عالٍ",
      description: "يقرأ إجابات Copilot الجديدة عند وصولها بنموذج الصوت الخاص بالمؤسسة أو بصوت الجهاز إذا سُمح بالمحركات المحلية. يظل متوقفًا حتى يفعّله الشخص لنفسه. يمكن دائمًا سماع إجابة بعينها من الزر أسفلها.",
    },
    "copilot.retentionDays": {
      label: "مدة الاحتفاظ بالمحادثات (بالأيام)",
      description: "مدة الاحتفاظ بالمحادثة بعد آخر تفاعل مع Copilot. المدة التلقائية 548 يومًا، أي 18 شهرًا مثل مدة احتفاظ Google بنشاط تطبيقات Gemini ما لم يختر المستخدم غير ذلك.",
    },
    "copilot.pendingChanges.ownRequests": {
      label: "طلبات تعديل المستندات الموجّهة للمساعد الشخصي",
      description: "تُحفظ تعديلات المستند المطلوبة مباشرة من المساعد الشخصي في المحادثة مع إمكانية التراجع بخطوة واحدة (direct)، أو تُرسل إلى شجرة العمل للتأكيد (pending). لا يمكن للمستويات الأدنى إلا تشديد القاعدة.",
      options: { "pending": "تغييرات بانتظار التأكيد (شجرة العمل)", "direct": "تعديل مباشر مع التراجع بخطوة واحدة" },
    },
    "copilot.pendingChanges.autonomous": {
      label: "تعديلات الوكيل المستقلة للمستندات",
      description: "تذهب تعديلات المساعد أو التدفق الشخصي المستقلة للمستندات الشخصية إلى شجرة العمل للتأكيد (pending تلقائيًا)، أو تُحفظ مباشرة إذا سمحت القواعد (direct). تمر تعديلات وكلاء MCP وOAuth والمتصفح الخارجيين وتعديلات مساحات التخزين المشتركة دائمًا بالشجرة. لا يمكن لما دون المؤسسة إلا تشديد القاعدة.",
      options: { "pending": "تغييرات بانتظار التأكيد (شجرة العمل)", "direct": "تعديل مباشر إذا سمحت القواعد" },
    },
    "copilot.pendingChanges.detailDeleteCells": {
      label: "عتبة حذف الخلايا التي تتطلب مراجعة التفاصيل",
      description: "إذا تجاوز عدد خلايا جدول البيانات المحذوفة في تغيير معلّق هذه القيمة (تلقائيًا 50)، يجب فتح التفاصيل قبل التأكيد. لا يمكن للمستويات الأدنى إلا خفض هذه العتبة.",
    },
    "copilot.pendingChanges.detailDeleteParagraphs": {
      label: "عتبة حذف الفقرات التي تتطلب مراجعة التفاصيل",
      description: "إذا تجاوز عدد فقرات المستند المحذوفة في تغيير معلّق هذه القيمة (تلقائيًا 10)، يجب فتح التفاصيل قبل التأكيد. لا يمكن للمستويات الأدنى إلا خفض هذه العتبة.",
    },
    "copilot.personalSkills": {
      label: "المهارات الشخصية",
      description: "يتيح استخدام المهارات التي يكتبها الشخص لوكيل مساحة العمل في Copilot وخطوات «طرح سؤال» في التدفقات. عند الإيقاف تبقى في Drive دون استخدام. لا تتأثر مهارات المؤسسة المنشورة.",
    },
    "copilot.agentAutonomy": {
      label: "استقلالية الوكيل",
      description: "حدود تصرّف الوكيل قبل طلب الإذن (WSA-011). في وضع suggest يقترح كل شيء. وفي forMe ينفّذ ما يخص صاحبه وحده ويقترح الباقي. وفي forMeAndOthers يتصرف أيضًا تجاه الآخرين وفق قواعد صاحبه. يمكن لكل مستوى تقييد اختيار المستويات الأدنى أو تثبيته. الخيار التلقائي هو forMe.",
      options: { "suggest": "اقتراح", "forMe": "لأجلي", "forMeAndOthers": "لي وللآخرين وفق قواعدي" },
    },
    "copilot.agentProactive": {
      label: "وضع الوكيل الاستباقي",
      description: "يتيح للوكيل الشخصي العمل تلقائيًا وفق جدول وعند وقوع أحداث، إلى جانب الرد في Copilot. مفعّل ما لم يعطّله مستوى أعلى.",
    },
    "copilot.agentMemory": {
      label: "ذاكرة الوكيل",
      description: "يتيح للوكيل تدوين ملاحظات عن عمل صاحبه وتفضيلاته، ويمكن لصاحبه قراءتها وتصحيحها ومسحها.",
    },
    "copilot.agentReadActions": {
      label: "صلاحية القراءة للوكيل",
      description: "هل يستطيع الوكيل الشخصي استخدام وظائف القراءة فقط؟ يمكن السماح بالإجراء أو اشتراط طلب الإذن أولًا أو منعه.",
      options: { "forbidden": "محظور", "ask": "السؤال أولًا", "allowed": "مسموح" },
    },
    "copilot.agentWriteActions": {
      label: "التغييرات التي يجريها الوكيل",
      description: "هل يستطيع الوكيل الشخصي استخدام وظائف تغيّر مساحة العمل؟ يمكن السماح بالإجراء أو اشتراط طلب الإذن أولًا أو منعه.",
      options: { "forbidden": "محظور", "ask": "السؤال أولًا", "allowed": "مسموح" },
    },
    "copilot.agentDestructiveActions": {
      label: "إجراءات الوكيل التي لا يمكن التراجع عنها",
      description: "يطلب الوكيل الشخصي تأكيدًا تلقائيًا قبل الإجراءات التي لا يمكن التراجع عنها، مثل الحذف النهائي. ويمكنك منع هذه الإجراءات.",
      options: { "forbidden": "محظور", "ask": "السؤال أولًا", "allowed": "مسموح" },
    },
    "copilot.agentOutsideMail": {
      label: "بريد الوكيل إلى خارج المؤسسة",
      description: "هل يمكن للوكيل الشخصي إرسال بريد إلكتروني إلى خارج المؤسسة؟ يمكن السماح بالإجراء أو اشتراط طلب الإذن أولًا أو منعه.",
      options: { "forbidden": "محظور", "ask": "السؤال أولًا", "allowed": "مسموح" },
    },
    "copilot.agentSpeaksChat": {
      label: "الوكيل · التحدث في الدردشة نيابة عن صاحب الوكيل",
      description: "إذن الوكيل الشخصي «التحدث في الدردشة نيابة عن صاحب الوكيل». يمكن السماح بالإجراء أو اشتراط طلب الإذن أولًا أو منعه. في وضع «لأجلي» يكتفي الوكيل باقتراح الإجراءات التي تؤثر في الآخرين.",
      options: { "forbidden": "محظور", "ask": "السؤال أولًا", "allowed": "مسموح" },
    },
    "copilot.agentSpeaksMail": {
      label: "الوكيل · إرسال البريد نيابة عن صاحب الوكيل",
      description: "إذن الوكيل الشخصي «إرسال البريد نيابة عن صاحب الوكيل». يمكن السماح بالإجراء أو اشتراط طلب الإذن أولًا أو منعه. في وضع «لأجلي» يكتفي الوكيل باقتراح الإجراءات التي تؤثر في الآخرين.",
      options: { "forbidden": "محظور", "ask": "السؤال أولًا", "allowed": "مسموح" },
    },
    "copilot.agentSpeaksInvitations": {
      label: "الوكيل · إرسال الدعوات نيابة عن صاحب الوكيل",
      description: "إذن الوكيل الشخصي «إرسال الدعوات نيابة عن صاحب الوكيل». يمكن السماح بالإجراء أو اشتراط طلب الإذن أولًا أو منعه. في وضع «لأجلي» يكتفي الوكيل باقتراح الإجراءات التي تؤثر في الآخرين.",
      options: { "forbidden": "محظور", "ask": "السؤال أولًا", "allowed": "مسموح" },
    },
    "copilot.agentSpeaksComments": {
      label: "الوكيل · التعليق نيابة عن صاحب الوكيل",
      description: "إذن الوكيل الشخصي «التعليق نيابة عن صاحب الوكيل». يمكن السماح بالإجراء أو اشتراط طلب الإذن أولًا أو منعه. في وضع «لأجلي» يكتفي الوكيل باقتراح الإجراءات التي تؤثر في الآخرين.",
      options: { "forbidden": "محظور", "ask": "السؤال أولًا", "allowed": "مسموح" },
    },
    "copilot.agentAppDrive": {
      label: "وصول الوكيل إلى «Drive»",
      description: "اختر مستوى وصول الوكيل الشخصي إلى «Drive» (إيقاف أو قراءة فقط أو تعديل). لا تتجاوز صلاحياته صلاحيات صاحبه أبدًا.",
      options: { "off": "متوقف", "read": "للقراءة فقط", "change": "يمكنه التغيير" },
    },
    "copilot.agentAppOffice": {
      label: "وصول الوكيل إلى «المستندات وجداول البيانات والعروض»",
      description: "اختر مستوى وصول الوكيل الشخصي إلى «المستندات وجداول البيانات والعروض» (إيقاف أو قراءة فقط أو تعديل). لا تتجاوز صلاحياته صلاحيات صاحبه أبدًا.",
      options: { "off": "متوقف", "read": "للقراءة فقط", "change": "يمكنه التغيير" },
    },
    "copilot.agentAppChat": {
      label: "وصول الوكيل إلى «Chat»",
      description: "اختر مستوى وصول الوكيل الشخصي إلى «Chat» (إيقاف أو قراءة فقط أو تعديل). لا تتجاوز صلاحياته صلاحيات صاحبه أبدًا.",
      options: { "off": "متوقف", "read": "للقراءة فقط", "change": "يمكنه التغيير" },
    },
    "copilot.agentAppMail": {
      label: "وصول الوكيل إلى «البريد»",
      description: "اختر مستوى وصول الوكيل الشخصي إلى «البريد» (إيقاف أو قراءة فقط أو تعديل). لا تتجاوز صلاحياته صلاحيات صاحبه أبدًا.",
      options: { "off": "متوقف", "read": "للقراءة فقط", "change": "يمكنه التغيير" },
    },
    "copilot.agentAppCalendar": {
      label: "وصول الوكيل إلى «التقويم»",
      description: "اختر مستوى وصول الوكيل الشخصي إلى «التقويم» (إيقاف أو قراءة فقط أو تعديل). لا تتجاوز صلاحياته صلاحيات صاحبه أبدًا.",
      options: { "off": "متوقف", "read": "للقراءة فقط", "change": "يمكنه التغيير" },
    },
    "copilot.agentAppContacts": {
      label: "وصول الوكيل إلى «جهات الاتصال»",
      description: "اختر مستوى وصول الوكيل الشخصي إلى «جهات الاتصال» (إيقاف أو قراءة فقط أو تعديل). لا تتجاوز صلاحياته صلاحيات صاحبه أبدًا.",
      options: { "off": "متوقف", "read": "للقراءة فقط", "change": "يمكنه التغيير" },
    },
    "copilot.agentAppMeet": {
      label: "وصول الوكيل إلى «Meet»",
      description: "اختر مستوى وصول الوكيل الشخصي إلى «Meet» (إيقاف أو قراءة فقط أو تعديل). لا تتجاوز صلاحياته صلاحيات صاحبه أبدًا.",
      options: { "off": "متوقف", "read": "للقراءة فقط", "change": "يمكنه التغيير" },
    },
    "copilot.agentAppSites": {
      label: "وصول الوكيل إلى «المواقع»",
      description: "اختر مستوى وصول الوكيل الشخصي إلى «المواقع» (إيقاف أو قراءة فقط أو تعديل). لا تتجاوز صلاحياته صلاحيات صاحبه أبدًا.",
      options: { "off": "متوقف", "read": "للقراءة فقط", "change": "يمكنه التغيير" },
    },
    "copilot.agentAppAutomation": {
      label: "وصول الوكيل إلى «مسارات العمل»",
      description: "اختر مستوى وصول الوكيل الشخصي إلى «مسارات العمل» (إيقاف أو قراءة فقط أو تعديل). لا تتجاوز صلاحياته صلاحيات صاحبه أبدًا.",
      options: { "off": "متوقف", "read": "للقراءة فقط", "change": "يمكنه التغيير" },
    },
    "copilot.agentAppKnowledge": {
      label: "وصول الوكيل إلى «المعرفة»",
      description: "اختر مستوى وصول الوكيل الشخصي إلى «المعرفة» (إيقاف أو قراءة فقط أو تعديل). لا تتجاوز صلاحياته صلاحيات صاحبه أبدًا.",
      options: { "off": "متوقف", "read": "للقراءة فقط", "change": "يمكنه التغيير" },
    },
    "copilot.agentAppMedia": {
      label: "وصول الوكيل إلى «الصور والفيديوهات»",
      description: "اختر مستوى وصول الوكيل الشخصي إلى «الصور والفيديوهات» (إيقاف أو قراءة فقط أو تعديل). لا تتجاوز صلاحياته صلاحيات صاحبه أبدًا.",
      options: { "off": "متوقف", "read": "للقراءة فقط", "change": "يمكنه التغيير" },
    },
    "copilot.agentHosts": {
      label: "استضافة الوكلاء للاجتماعات",
      description: "يتيح تعيين الوكيل الشخصي لاستضافة اجتماع صاحبه. يظل مفعّلًا ما لم يعطّله مستوى أعلى. عند الإيقاف يتعذّر التعيين وتظهر هذه القاعدة.",
    },
    "copilot.agentAttends": {
      label: "حضور الوكيل الاجتماعات نيابة عن صاحبه",
      description: "يتيح للوكيل الشخصي حضور اجتماع نيابة عن صاحبه عند غيابه. مفعّل ما لم يعطّله مستوى أعلى.",
    },
    "copilot.agentManagesSpaces": {
      label: "إدارة المساحات بواسطة الوكلاء",
      description: "يتيح تكليف وكيل شخصي بإدارة مساحة في الدردشة. مفعّل ما لم يعطّله مستوى أعلى.",
    },
    "copilot.agentNames": {
      label: "أسماء مقترحة للوكلاء",
      description: "تحلّ قائمة الأسماء المقترحة للوكلاء الجدد هذه محل قوائم مساحة العمل حسب اللغة. لا تُقترح أسماء الأعضاء أبدًا.",
    },
    "copilot.agentDailyBudget": {
      label: "ميزانية الوكيل اليومية (استدعاءات النموذج)",
      description: "الحد اليومي لاستدعاءات النموذج المستقلة حسب توقيت صاحب الوكيل. عند نفاده يتوقف العمل المستقل إلى اليوم التالي ويستمر الرد في Copilot. القيمة التلقائية 250 استنادًا إلى الحصة اليومية لنموذج Gemini 2.5 Flash ضمن خطة Gemini API المجانية من Google.",
    },
    "copilot.prepareMyMeetings": {
      label: "تحضير اجتماعاتي",
      description: "يُعدّ مستندًا خاصًا موثّق المصادر قبل 30 دقيقة من اجتماع تنظمه أو تحضره.",
    },
    "copilot.lightMeetingPreparation": {
      label: "عرض معاينة موجزة للاجتماع",
      description: "يعرض قبل الاجتماع ما يصل إلى ثلاث نقاط بمصادرها في دردشة خاصة. لا ينشئ مستند تحضير قابلًا للتعديل إلا عند الطلب.",
    },
    "copilot.allowMeetingPreparation": {
      label: "السماح بالتحضير الشخصي للاجتماعات",
      description: "يتيح للموظفين تفعيل مستندات التحضير الخاصة لاجتماعات تقاويمهم.",
    },
    "copilot.agentApprovalFlows": {
      label: "الموافقات التي يفوّض بها وكيلي",
      description: "أدخل معرّفات التدفقات التي يوافق فيها وكيلك نيابة عنك على الخطوات المسندة إليك، أو * لجميع التدفقات. يوضّح الرد أن الوكيل هو من وافق. تظل قواعد المؤسسة سارية.",
    },
  },
  "fa-IR": {
    "copilot.agentExternalActions": {
      label: "اقدامات عامل خارج از فضای کاری",
      description: "سقف اختیارات عامل خارج از فضای کاری را تعیین می‌کند. می‌توانید این کار را مجاز کنید، تأیید قبلی بخواهید یا آن را ممنوع کنید.",
      options: { "forbidden": "ممنوع", "ask": "ابتدا بپرس", "allowed": "مجاز" },
    },
    "copilot.agentSubmitForms": {
      label: "ارسال فرم توسط عامل",
      description: "عامل شخصی به‌طور پیش‌فرض پیش از ارسال فرم از طرف صاحبش، پاسخ را نشان می‌دهد و تأیید می‌گیرد. می‌توانید ارسال را مجاز یا ممنوع کنید.",
      options: { "forbidden": "ممنوع", "ask": "ابتدا بپرس", "allowed": "مجاز" },
    },
    "copilot.agentHearsMeetings": {
      label: "قاعدهٔ شنیدن جلسه توسط عامل‌ها",
      description: "عامل منصوب‌شده می‌تواند به تماس زنده گوش دهد. فعال است مگر اینکه در سطح بالاتر غیرفعال شود.",
    },
    "copilot.agentHearsWithGuests": {
      label: "قاعدهٔ شنیدن جلسات دارای مهمان توسط عامل‌ها",
      description: "عامل منصوب‌شده می‌تواند در حضور مهمان به تماس زنده گوش دهد. اگر خاموش باشد، در حضور مهمان شنیدن آغاز نمی‌شود و با ورود مهمان متوقف می‌شود.",
    },
    "copilot.agentHostAdmit": {
      label: "عامل میزبان · پذیرش شرکت‌کنندگان از اتاق انتظار",
      description: "بالاترین مجوز عامل برای «پذیرش شرکت‌کنندگان از اتاق انتظار». می‌توانید ممنوع کنید، ابتدا از میزبان بپرسید یا با موافقت او اجازه دهید.",
      options: { "never": "هرگز", "ask": "ابتدا بپرس", "free": "مجاز با موافقت میزبان" },
    },
    "copilot.agentHostAgenda": {
      label: "عامل میزبان · مدیریت دستور جلسه و یادداشت‌ها",
      description: "بالاترین مجوز عامل برای «پیش بردن دستور جلسه، به تعویق انداختن موضوعات و ثبت تصمیم‌ها و پرسش‌های باز». می‌توانید ممنوع کنید، ابتدا از میزبان بپرسید یا با موافقت او اجازه دهید.",
      options: { "never": "هرگز", "ask": "ابتدا بپرس", "free": "مجاز با موافقت میزبان" },
    },
    "copilot.agentHostEndCall": {
      label: "عامل میزبان · پایان دادن به تماس برای همه",
      description: "بالاترین مجوز عامل برای «پایان دادن به تماس برای همه». می‌توانید ممنوع کنید، ابتدا از میزبان بپرسید یا با موافقت او اجازه دهید.",
      options: { "never": "هرگز", "ask": "ابتدا بپرس", "free": "مجاز با موافقت میزبان" },
    },
    "copilot.agentHostLock": {
      label: "عامل میزبان · قفل کردن جلسه یا تغییر مجوزهای پخش",
      description: "بالاترین مجوز عامل برای «قفل کردن جلسه یا تغییر مجوزهای پخش». می‌توانید ممنوع کنید، ابتدا از میزبان بپرسید یا با موافقت او اجازه دهید.",
      options: { "never": "هرگز", "ask": "ابتدا بپرس", "free": "مجاز با موافقت میزبان" },
    },
    "copilot.agentHostMessage": {
      label: "عامل میزبان · صحبت کردن و ارسال پیام در گپ تماس",
      description: "بالاترین مجوز عامل برای «صحبت کردن و ارسال پیام در گپ تماس». می‌توانید ممنوع کنید، ابتدا از میزبان بپرسید یا با موافقت او اجازه دهید.",
      options: { "never": "هرگز", "ask": "ابتدا بپرس", "free": "مجاز با موافقت میزبان" },
    },
    "copilot.agentHostMute": {
      label: "عامل میزبان · بی‌صدا کردن شرکت‌کنندگان و پایین آوردن دست‌های بالا‌رفته",
      description: "بالاترین مجوز عامل برای «بی‌صدا کردن شرکت‌کنندگان و پایین آوردن دست‌های بالا‌رفته». می‌توانید ممنوع کنید، ابتدا از میزبان بپرسید یا با موافقت او اجازه دهید.",
      options: { "never": "هرگز", "ask": "ابتدا بپرس", "free": "مجاز با موافقت میزبان" },
    },
    "copilot.agentHostRecord": {
      label: "عامل میزبان · آغاز یا توقف ضبط جلسه",
      description: "بالاترین مجوز عامل برای «آغاز یا توقف ضبط جلسه». می‌توانید ممنوع کنید، ابتدا از میزبان بپرسید یا با موافقت او اجازه دهید.",
      options: { "never": "هرگز", "ask": "ابتدا بپرس", "free": "مجاز با موافقت میزبان" },
    },
    "copilot.agentHostRemoveParticipant": {
      label: "عامل میزبان · حذف شرکت‌کننده از تماس",
      description: "بالاترین مجوز عامل برای «حذف شرکت‌کننده از تماس». می‌توانید ممنوع کنید، ابتدا از میزبان بپرسید یا با موافقت او اجازه دهید.",
      options: { "never": "هرگز", "ask": "ابتدا بپرس", "free": "مجاز با موافقت میزبان" },
    },
    "copilot.agentOrganizationAgentSpaces": {
      label: "عامل‌های سازمان در فضاها",
      description: "مدیر می‌تواند عامل سازمانی تخصیص‌یافته به آن فضا را منصوب کند. در صورت خاموش بودن، فقط عامل‌های شخصی قابل انتصاب‌اند.",
    },
    "copilot.agentSpaceAdmit": {
      label: "عامل فضا · پذیرش درخواست عضویت و پیشنهاد اعضا",
      description: "بالاترین مجوز عامل برای «پذیرش درخواست‌ها یا پیشنهاد اعضا طبق قواعد عضویت در فضا». می‌توانید ممنوع کنید، ابتدا از مدیر بپرسید یا با موافقت او اجازه دهید.",
      options: { "never": "هرگز", "ask": "ابتدا بپرس", "free": "مجاز با موافقت مدیر" },
    },
    "copilot.agentSpaceAnswer": {
      label: "عامل فضا · پاسخ به پرسش‌ها و خوشامدگویی به اعضای جدید",
      description: "بالاترین مجوز عامل برای «پاسخ به پرسش‌ها و خوشامدگویی به اعضای جدید». می‌توانید ممنوع کنید، ابتدا از مدیر بپرسید یا با موافقت او اجازه دهید.",
      options: { "never": "هرگز", "ask": "ابتدا بپرس", "free": "مجاز با موافقت مدیر" },
    },
    "copilot.agentSpaceDecisionLog": {
      label: "عامل فضا · ثبت تصمیم‌ها در دفتر تصمیم‌های فضا",
      description: "بالاترین مجوز عامل برای «ثبت تصمیم‌ها در دفتر تصمیم‌های فضا». می‌توانید ممنوع کنید، ابتدا از مدیر بپرسید یا با موافقت او اجازه دهید.",
      options: { "never": "هرگز", "ask": "ابتدا بپرس", "free": "مجاز با موافقت مدیر" },
    },
    "copilot.agentSpaceManagedMode": {
      label: "حالت مدیریت‌شدهٔ عامل‌های فضا",
      description: "مدیر می‌تواند حالت مدیریت‌شده را روشن کند تا عامل فضا بدون اشاره به نامش هم کار کند. در صورت خاموش بودن، عامل فقط به اشاره‌ها پاسخ می‌دهد.",
    },
    "copilot.agentSpacePin": {
      label: "عامل فضا · سنجاق و برداشتن سنجاق پیام‌ها",
      description: "بالاترین مجوز عامل برای «سنجاق و برداشتن سنجاق پیام‌ها». می‌توانید ممنوع کنید، ابتدا از مدیر بپرسید یا با موافقت او اجازه دهید.",
      options: { "never": "هرگز", "ask": "ابتدا بپرس", "free": "مجاز با موافقت مدیر" },
    },
    "copilot.agentSpaceSummaries": {
      label: "عامل فضا · انتشار خلاصه‌های فضا و نتیجهٔ رشته‌گفتگوها",
      description: "بالاترین مجوز عامل برای «انتشار خلاصه‌های فضا و نتیجهٔ رشته‌گفتگوها». می‌توانید ممنوع کنید، ابتدا از مدیر بپرسید یا با موافقت او اجازه دهید.",
      options: { "never": "هرگز", "ask": "ابتدا بپرس", "free": "مجاز با موافقت مدیر" },
    },
    "copilot.agentSpaceTodos": {
      label: "عامل فضا · پیشنهاد کارهای شخصی و ارسال یادآورها",
      description: "بالاترین مجوز عامل برای «پیشنهاد کارهای شخصی و ارسال یادآورها». می‌توانید ممنوع کنید، ابتدا از مدیر بپرسید یا با موافقت او اجازه دهید.",
      options: { "never": "هرگز", "ask": "ابتدا بپرس", "free": "مجاز با موافقت مدیر" },
    },
    "copilot.agentWakeConcurrency": {
      label: "بیدارسازی‌های پیش‌دستانهٔ هم‌زمان در هر سازمان",
      description: "سقف کارهای بیدارسازی پیش‌دستانهٔ هم‌زمان سازمان در صف copilot.agents (پیش‌فرض 4، حداکثر 64). اگر تیم‌ها فاصلهٔ 1 دقیقه‌ای دارند، آن را افزایش دهید.",
    },
    "copilot.agentWakeMinMinutes": {
      label: "کمترین فاصلهٔ مجاز بیدارسازی (دقیقه)",
      description: "کمترین فاصلهٔ بررسی‌های پیش‌دستانه (1 تا 1440 دقیقه، پیش‌فرض 10). سطوح پایین‌تر فقط می‌توانند این حداقل را افزایش دهند. آن را در سطح سازمان مثلاً روی 1 بگذارید تا بخش‌ها، گروه‌ها و افراد بتوانند فاصله را تا این حد کم کنند.",
    },
    "copilot.agentWakeMinutes": {
      label: "فاصلهٔ بررسی‌های عامل (دقیقه)",
      description: "فاصلهٔ بررسی‌ها در ساعات کاری (1 تا 1440 دقیقه، پیش‌فرض 10). سطوح پایین‌تر بدون مجوز سطح بالاتر فقط می‌توانند دفعات را کاهش دهند.",
    },
    "copilot.agentWakeSchedule": {
      label: "بررسی‌های زمان‌بندی‌شدهٔ عامل",
      description: "بسامد بررسی کارها توسط عامل شخصی در ساعات کاری هر کارمند. رویدادهای مرتبط در فضای کاری هم می‌توانند عامل را بیدار کنند.",
    },
    "copilot.callBargeInMs": {
      label: "مدت گفتار برای قطع صحبت عامل (میلی‌ثانیه)",
      description: "مدتی که صدای شخص باید ادامه یابد تا صحبت عامل میزبان متوقف شود و صداهای کوتاه مزاحم نشوند.",
    },
    "copilot.callSpeakingShare": {
      label: "حداکثر سهم گفتار عامل (%)",
      description: "بیشترین درصد زمان گفتار که عامل میزبان خارج از زمان ارائه می‌تواند به خود اختصاص دهد.",
    },
    "copilot.callTurnPauseMs": {
      label: "مکث پیش از صحبت در تماس (میلی‌ثانیه)",
      description: "زمان انتظار عامل میزبان به میلی‌ثانیه از پایان صحبت یک نفر تا آغاز صحبت خودش.",
    },
    "copilot.callUnpromptedCooldownSeconds": {
      label: "فاصلهٔ صحبت‌های خودجوش عامل میزبان (ثانیه)",
      description: "کمترین فاصله به ثانیه بین دو نوبت صحبت خودجوش عامل میزبان در تماس (AGH-032).",
    },
    "copilot.callUnpromptedPerHour": {
      label: "دفعات صحبت خودجوش عامل میزبان در ساعت",
      description: "بیشترین دفعاتی که عامل میزبان در هر ساعت از یک تماس می‌تواند خودجوش صحبت کند (AGH-032). همچنان به پرسش‌های مستقیم پاسخ می‌دهد.",
    },
    "copilot.maxTurns": {
      label: "تعداد فراخوانی مدل در هر پاسخ",
      description: "حداکثر دفعاتی که Copilot برای پاسخ به یک درخواست مدل را فراخوانی می‌کند. پس از هر بار، ابزارهای درخواستی اجرا می‌شوند. پیش‌فرض مانند max_turns در OpenAI Agents SDK برابر 10 است و سازمان می‌تواند آن را کاهش دهد.",
    },
    "copilot.meetingRecaps": {
      label: "خلاصهٔ جلسات ازدست‌رفته",
      description: "اگر در جلسه‌ای که دعوت شده‌اید شرکت نکنید و اجازهٔ خواندن صورت‌جلسه را داشته باشید، عامل فضای کاری به‌محض آماده شدن صورت‌جلسه خلاصه‌ای خصوصی برایتان می‌فرستد.",
    },
    "copilot.policy": {
      label: "خط‌مشی سازمان برای دستیار",
      description: "همهٔ دستیارهای سازمان این دستورالعمل‌ها را پیش از دستورالعمل‌های شخصی رعایت می‌کنند، از جمله دربارهٔ محرمانگی و نحوهٔ برخورد با داده‌های مشتریان. فایل شخصی agent.md نمی‌تواند آن‌ها را تغییر دهد و این دستورالعمل‌ها دسترسی نمی‌دهند.",
    },
    "copilot.profile": {
      label: "دستورالعمل‌ها",
      description: "دستورالعمل‌های دستیار به قالب Markdown در متن agent.md مشخص می‌کنند برای چه کسی و چگونه کار می‌کند و چه ترجیحاتی دارد. این دستورالعمل‌ها دسترسی نمی‌دهند و ابزاری را فعال نمی‌کنند.",
    },
    "copilot.profile.language": {
      label: "زبان پاسخ",
      description: "برچسب زبان پاسخ مانند en-US یا zh-CN. اگر خالی باشد، دستیار به زبان پرسش پاسخ می‌دهد.",
    },
    "copilot.profile.name": {
      label: "نام دستیار",
      description: "نامی که دستیار خود را با آن معرفی می‌کند. پیش‌فرض را سازمان تعیین می‌کند و اگر قفل نشده باشد هرکس می‌تواند آن را تغییر دهد.",
    },
    "copilot.profile.style": {
      label: "سبک",
      description: "سبک نوشتن دستیار می‌تواند متعادل، مختصر، مفصل، دوستانه یا رسمی باشد.",
      options: { "balanced": "متعادل", "concise": "مختصر", "detailed": "مفصل", "friendly": "دوستانه", "formal": "رسمی" },
    },
    "copilot.readAloud": {
      label: "خواندن پاسخ‌های Copilot با صدای بلند",
      description: "هر پاسخ تازهٔ Copilot را به‌محض دریافت با مدل صوتی سازمان یا در صورت مجاز بودن موتورهای محلی با صدای دستگاه می‌خواند. تا زمانی که خود شخص آن را روشن نکند خاموش است. دکمهٔ زیر هر پاسخ همیشه همان پاسخ را می‌خواند.",
    },
    "copilot.retentionDays": {
      label: "مدت نگهداری گفتگوها (روز)",
      description: "مدت نگهداری گفتگو پس از آخرین تبادل با Copilot. پیش‌فرض 548 روز است، معادل 18 ماهی که Google فعالیت برنامه‌های Gemini را نگه می‌دارد مگر کاربر مدت دیگری انتخاب کند.",
    },
    "copilot.pendingChanges.ownRequests": {
      label: "درخواست‌های ویرایش سند از منشی شخصی",
      description: "ویرایش‌های سند که در گفتگو مستقیماً از منشی شخصی می‌خواهید با امکان واگرد یک‌مرحله‌ای ذخیره می‌شوند (direct) یا برای تأیید به درخت کاری می‌روند (pending). سطوح پایین‌تر فقط می‌توانند قاعده را سخت‌گیرانه‌تر کنند.",
      options: { "pending": "تغییرات در انتظار تأیید (درخت کاری)", "direct": "ویرایش مستقیم با واگرد یک‌مرحله‌ای" },
    },
    "copilot.pendingChanges.autonomous": {
      label: "ویرایش مستقل اسناد توسط عامل",
      description: "تغییر مستقل اسناد شخصی توسط منشی یا جریان شخصی برای تأیید به درخت کاری می‌رود (پیش‌فرض pending) یا در صورت مجاز بودن مستقیم ذخیره می‌شود (direct). تغییرات عامل‌های خارجی MCP، OAuth و مرورگر و تغییرات درایوهای مشترک همیشه به درخت کاری می‌روند. سطوح زیر سازمان فقط می‌توانند قاعده را سخت‌گیرانه‌تر کنند.",
      options: { "pending": "تغییرات در انتظار تأیید (درخت کاری)", "direct": "ویرایش مستقیم در صورت مجاز بودن طبق قواعد" },
    },
    "copilot.pendingChanges.detailDeleteCells": {
      label: "آستانهٔ حذف سلول برای بررسی جزئیات",
      description: "اگر شمار سلول‌های حذف‌شدهٔ صفحه‌گسترده در تغییر در انتظار از این مقدار (پیش‌فرض 50) بیشتر باشد، پیش از تأیید باید جزئیات را باز کنید. سطوح پایین‌تر فقط می‌توانند این آستانه را کاهش دهند.",
    },
    "copilot.pendingChanges.detailDeleteParagraphs": {
      label: "آستانهٔ حذف بند برای بررسی جزئیات",
      description: "اگر شمار بندهای حذف‌شدهٔ سند در تغییر در انتظار از این مقدار (پیش‌فرض 10) بیشتر باشد، پیش از تأیید باید جزئیات را باز کنید. سطوح پایین‌تر فقط می‌توانند این آستانه را کاهش دهند.",
    },
    "copilot.personalSkills": {
      label: "مهارت‌های شخصی",
      description: "مهارت‌های نوشته‌شده برای عامل فضای کاری را می‌توان در Copilot و گام‌های «پرسیدن» در جریان‌ها به کار برد. در صورت غیرفعال‌سازی، مهارت‌های شخصی در درایو باقی می‌مانند و استفاده نمی‌شوند. مهارت‌های منتشرشدهٔ سازمان تغییری نمی‌کنند.",
    },
    "copilot.agentAutonomy": {
      label: "استقلال عامل",
      description: "محدودهٔ عمل عامل پیش از کسب اجازه (WSA-011). در حالت suggest فقط پیشنهاد می‌دهد. در forMe کارهایی را که فقط بر صاحبش اثر دارند انجام می‌دهد و بقیه را پیشنهاد می‌کند. در forMeAndOthers طبق قواعد صاحبش در قبال دیگران هم اقدام می‌کند. هر سطح می‌تواند انتخاب سطوح پایین‌تر را محدود یا قفل کند. پیش‌فرض forMe است.",
      options: { "suggest": "پیشنهاد", "forMe": "برای من", "forMeAndOthers": "برای من و دیگران طبق قواعد من" },
    },
    "copilot.agentProactive": {
      label: "حالت پیش‌دستانهٔ عامل",
      description: "عامل شخصی می‌تواند افزون بر پاسخ در Copilot، طبق زمان‌بندی یا در واکنش به رویدادها مستقلاً کار کند. فعال است مگر اینکه در سطح بالاتر غیرفعال شود.",
    },
    "copilot.agentMemory": {
      label: "حافظهٔ عامل",
      description: "عامل می‌تواند دربارهٔ کار و ترجیحات صاحبش یادداشت بردارد. صاحب عامل می‌تواند این یادداشت‌ها را بخواند، اصلاح یا پاک کند.",
    },
    "copilot.agentReadActions": {
      label: "دسترسی خواندن عامل",
      description: "آیا عامل شخصی می‌تواند از قابلیت‌های فقط‌خواندنی استفاده کند؟ می‌توانید این کار را مجاز کنید، تأیید قبلی بخواهید یا آن را ممنوع کنید.",
      options: { "forbidden": "ممنوع", "ask": "ابتدا بپرس", "allowed": "مجاز" },
    },
    "copilot.agentWriteActions": {
      label: "تغییرات عامل",
      description: "آیا عامل شخصی می‌تواند از قابلیت‌هایی استفاده کند که فضای کاری را تغییر می‌دهند؟ می‌توانید این کار را مجاز کنید، تأیید قبلی بخواهید یا آن را ممنوع کنید.",
      options: { "forbidden": "ممنوع", "ask": "ابتدا بپرس", "allowed": "مجاز" },
    },
    "copilot.agentDestructiveActions": {
      label: "اقدامات برگشت‌ناپذیر عامل",
      description: "عامل شخصی به‌طور پیش‌فرض پیش از اقدامات برگشت‌ناپذیر مانند حذف دائمی تأیید می‌گیرد. می‌توانید این کارها را ممنوع کنید.",
      options: { "forbidden": "ممنوع", "ask": "ابتدا بپرس", "allowed": "مجاز" },
    },
    "copilot.agentOutsideMail": {
      label: "ایمیل عامل به خارج از سازمان",
      description: "آیا عامل شخصی می‌تواند به بیرون از سازمان ایمیل بفرستد؟ می‌توانید این کار را مجاز کنید، تأیید قبلی بخواهید یا آن را ممنوع کنید.",
      options: { "forbidden": "ممنوع", "ask": "ابتدا بپرس", "allowed": "مجاز" },
    },
    "copilot.agentSpeaksChat": {
      label: "عامل · گفتگو در گپ از طرف صاحب عامل",
      description: "مجوز «گفتگو در گپ از طرف صاحب عامل» برای عامل شخصی. می‌توانید این کار را مجاز کنید، تأیید قبلی بخواهید یا آن را ممنوع کنید. در حالت «برای من»، عامل همچنان کارهای مؤثر بر دیگران را فقط پیشنهاد می‌دهد.",
      options: { "forbidden": "ممنوع", "ask": "ابتدا بپرس", "allowed": "مجاز" },
    },
    "copilot.agentSpeaksMail": {
      label: "عامل · ارسال ایمیل از طرف صاحب عامل",
      description: "مجوز «ارسال ایمیل از طرف صاحب عامل» برای عامل شخصی. می‌توانید این کار را مجاز کنید، تأیید قبلی بخواهید یا آن را ممنوع کنید. در حالت «برای من»، عامل همچنان کارهای مؤثر بر دیگران را فقط پیشنهاد می‌دهد.",
      options: { "forbidden": "ممنوع", "ask": "ابتدا بپرس", "allowed": "مجاز" },
    },
    "copilot.agentSpeaksInvitations": {
      label: "عامل · ارسال دعوت‌نامه از طرف صاحب عامل",
      description: "مجوز «ارسال دعوت‌نامه از طرف صاحب عامل» برای عامل شخصی. می‌توانید این کار را مجاز کنید، تأیید قبلی بخواهید یا آن را ممنوع کنید. در حالت «برای من»، عامل همچنان کارهای مؤثر بر دیگران را فقط پیشنهاد می‌دهد.",
      options: { "forbidden": "ممنوع", "ask": "ابتدا بپرس", "allowed": "مجاز" },
    },
    "copilot.agentSpeaksComments": {
      label: "عامل · ثبت نظر از طرف صاحب عامل",
      description: "مجوز «ثبت نظر از طرف صاحب عامل» برای عامل شخصی. می‌توانید این کار را مجاز کنید، تأیید قبلی بخواهید یا آن را ممنوع کنید. در حالت «برای من»، عامل همچنان کارهای مؤثر بر دیگران را فقط پیشنهاد می‌دهد.",
      options: { "forbidden": "ممنوع", "ask": "ابتدا بپرس", "allowed": "مجاز" },
    },
    "copilot.agentAppDrive": {
      label: "دسترسی عامل به «درایو»",
      description: "دسترسی عامل شخصی به «درایو» را از میان غیرفعال، فقط خواندن یا امکان ویرایش انتخاب کنید. دسترسی عامل هرگز از دسترسی صاحبش فراتر نمی‌رود.",
      options: { "off": "خاموش", "read": "فقط خواندنی", "change": "امکان تغییر دارد" },
    },
    "copilot.agentAppOffice": {
      label: "دسترسی عامل به «سندها، صفحه‌گسترده‌ها و ارائه‌ها»",
      description: "دسترسی عامل شخصی به «سندها، صفحه‌گسترده‌ها و ارائه‌ها» را از میان غیرفعال، فقط خواندن یا امکان ویرایش انتخاب کنید. دسترسی عامل هرگز از دسترسی صاحبش فراتر نمی‌رود.",
      options: { "off": "خاموش", "read": "فقط خواندنی", "change": "امکان تغییر دارد" },
    },
    "copilot.agentAppChat": {
      label: "دسترسی عامل به «Chat»",
      description: "دسترسی عامل شخصی به «Chat» را از میان غیرفعال، فقط خواندن یا امکان ویرایش انتخاب کنید. دسترسی عامل هرگز از دسترسی صاحبش فراتر نمی‌رود.",
      options: { "off": "خاموش", "read": "فقط خواندنی", "change": "امکان تغییر دارد" },
    },
    "copilot.agentAppMail": {
      label: "دسترسی عامل به «ایمیل»",
      description: "دسترسی عامل شخصی به «ایمیل» را از میان غیرفعال، فقط خواندن یا امکان ویرایش انتخاب کنید. دسترسی عامل هرگز از دسترسی صاحبش فراتر نمی‌رود.",
      options: { "off": "خاموش", "read": "فقط خواندنی", "change": "امکان تغییر دارد" },
    },
    "copilot.agentAppCalendar": {
      label: "دسترسی عامل به «تقویم»",
      description: "دسترسی عامل شخصی به «تقویم» را از میان غیرفعال، فقط خواندن یا امکان ویرایش انتخاب کنید. دسترسی عامل هرگز از دسترسی صاحبش فراتر نمی‌رود.",
      options: { "off": "خاموش", "read": "فقط خواندنی", "change": "امکان تغییر دارد" },
    },
    "copilot.agentAppContacts": {
      label: "دسترسی عامل به «مخاطبان»",
      description: "دسترسی عامل شخصی به «مخاطبان» را از میان غیرفعال، فقط خواندن یا امکان ویرایش انتخاب کنید. دسترسی عامل هرگز از دسترسی صاحبش فراتر نمی‌رود.",
      options: { "off": "خاموش", "read": "فقط خواندنی", "change": "امکان تغییر دارد" },
    },
    "copilot.agentAppMeet": {
      label: "دسترسی عامل به «Meet»",
      description: "دسترسی عامل شخصی به «Meet» را از میان غیرفعال، فقط خواندن یا امکان ویرایش انتخاب کنید. دسترسی عامل هرگز از دسترسی صاحبش فراتر نمی‌رود.",
      options: { "off": "خاموش", "read": "فقط خواندنی", "change": "امکان تغییر دارد" },
    },
    "copilot.agentAppSites": {
      label: "دسترسی عامل به «سایت‌ها»",
      description: "دسترسی عامل شخصی به «سایت‌ها» را از میان غیرفعال، فقط خواندن یا امکان ویرایش انتخاب کنید. دسترسی عامل هرگز از دسترسی صاحبش فراتر نمی‌رود.",
      options: { "off": "خاموش", "read": "فقط خواندنی", "change": "امکان تغییر دارد" },
    },
    "copilot.agentAppAutomation": {
      label: "دسترسی عامل به «گردش‌کارها»",
      description: "دسترسی عامل شخصی به «گردش‌کارها» را از میان غیرفعال، فقط خواندن یا امکان ویرایش انتخاب کنید. دسترسی عامل هرگز از دسترسی صاحبش فراتر نمی‌رود.",
      options: { "off": "خاموش", "read": "فقط خواندنی", "change": "امکان تغییر دارد" },
    },
    "copilot.agentAppKnowledge": {
      label: "دسترسی عامل به «دانش»",
      description: "دسترسی عامل شخصی به «دانش» را از میان غیرفعال، فقط خواندن یا امکان ویرایش انتخاب کنید. دسترسی عامل هرگز از دسترسی صاحبش فراتر نمی‌رود.",
      options: { "off": "خاموش", "read": "فقط خواندنی", "change": "امکان تغییر دارد" },
    },
    "copilot.agentAppMedia": {
      label: "دسترسی عامل به «تصاویر و ویدیوها»",
      description: "دسترسی عامل شخصی به «تصاویر و ویدیوها» را از میان غیرفعال، فقط خواندن یا امکان ویرایش انتخاب کنید. دسترسی عامل هرگز از دسترسی صاحبش فراتر نمی‌رود.",
      options: { "off": "خاموش", "read": "فقط خواندنی", "change": "امکان تغییر دارد" },
    },
    "copilot.agentHosts": {
      label: "میزبانی جلسه توسط عامل‌ها",
      description: "می‌توان میزبانی جلسهٔ خود را به عامل شخصی سپرد. این گزینه فعال است مگر در سطح بالاتر غیرفعال شود. در این صورت گزینهٔ انتصاب غیرفعال است و این قاعده نمایش داده می‌شود.",
    },
    "copilot.agentAttends": {
      label: "شرکت عامل در جلسه به نمایندگی از صاحبش",
      description: "عامل شخصی می‌تواند در غیاب صاحبش به‌جای او در جلسه شرکت کند. فعال است مگر اینکه در سطح بالاتر غیرفعال شود.",
    },
    "copilot.agentManagesSpaces": {
      label: "مدیریت فضاها توسط عامل‌ها",
      description: "می‌توان مدیریت یک فضا در گپ را به عامل شخصی سپرد. فعال است مگر اینکه در سطح بالاتر غیرفعال شود.",
    },
    "copilot.agentNames": {
      label: "نام‌های پیشنهادی عامل‌ها",
      description: "این فهرست نام‌های پیشنهادی عامل‌های جدید جایگزین فهرست‌های زبانی فضای کاری می‌شود. نام اعضا هرگز پیشنهاد نمی‌شود.",
    },
    "copilot.agentDailyBudget": {
      label: "بودجهٔ روزانهٔ عامل (فراخوانی مدل)",
      description: "حد روزانهٔ فراخوانی مستقل مدل بر اساس منطقهٔ زمانی صاحب عامل است. پس از اتمام، کار مستقل تا روز بعد متوقف می‌شود ولی پاسخ در Copilot ادامه دارد. پیش‌فرض 250 بر مبنای سهمیهٔ روزانهٔ Gemini 2.5 Flash در طرح رایگان Gemini API از Google است.",
    },
    "copilot.prepareMyMeetings": {
      label: "آماده‌سازی جلسات من",
      description: "30 دقیقه پیش از جلسه‌ای که برگزار می‌کنید یا در آن شرکت دارید، سندی خصوصی با ذکر منابع آماده می‌کند.",
    },
    "copilot.lightMeetingPreparation": {
      label: "نمایش پیش‌نمایش کوتاه جلسه",
      description: "پیش از جلسه تا سه نکته را با ذکر منبع در گپ خصوصی نشان می‌دهد. سند آمادگی قابل ویرایش را فقط در صورت درخواست می‌سازد.",
    },
    "copilot.allowMeetingPreparation": {
      label: "اجازهٔ آماده‌سازی شخصی جلسه",
      description: "کارکنان می‌توانند سندهای خصوصی آمادگی برای جلسه‌های تقویم خود را فعال کنند.",
    },
    "copilot.agentApprovalFlows": {
      label: "تأییدهایی که عاملم از طرف من انجام می‌دهد",
      description: "شناسهٔ جریان‌هایی را وارد کنید که عامل باید مراحل تأیید محول‌شده به شما را از طرفتان تأیید کند، یا برای همه * بگذارید. پاسخ مشخص می‌کند عامل تأیید کرده است. قواعد سازمان همچنان برقرار است.",
    },
  },
} satisfies Record<string, typeof zhCN>;
