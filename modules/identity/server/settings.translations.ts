import zhCN from "./settings.zh-CN.ts";

export default {
  "zh-CN": zhCN,
  "zh-TW": {
    "identity.defaultAvatarStyle": {
      label: "預設成員頭像",
      description: "選擇未設定個人相片的成員要顯示的頭像。",
      options: { "portraits": "3D 人像", "initials": "姓名縮寫" },
    },
    "identity.administratorLinkHours": {
      label: "管理員核發的復原連結效期",
      description: "管理員核發的單次復原連結有效幾小時。",
    },
    "identity.credentialAttempts": {
      label: "觸發帳戶登入延遲的失敗次數",
      description: "密碼、驗證碼或服務帳戶憑證連續輸入錯誤幾次後，暫時拒絕後續嘗試。同一位址的上限為此值的十倍。",
    },
    "identity.credentialLockoutSeconds": {
      label: "嘗試失敗過多後的首次等待時間",
      description: "密碼、驗證碼或服務帳戶憑證錯誤次數過多後，暫停登入幾秒。之後每失敗一次，等待時間加倍，最長 15 分鐘。",
    },
    "identity.credentialOverlapHours": {
      label: "服務帳戶憑證輪替的重疊時間",
      description: "服務帳戶取得新憑證後，舊憑證最多還能使用幾小時。每次輪替只能縮短此期限。設為 0 會立即失效。",
    },
    "identity.desktopAccess": {
      label: "允許成員使用電腦版應用程式",
      description: "開啟後，已在網頁登入的成員可連結自己電腦上的電腦版應用程式，應用程式會取得其本人的工作階段。關閉後無法再連結電腦，已連結的應用程式會在下次提出要求時停止運作。",
    },
    "identity.memberCanEditAvatar": {
      label: "允許成員變更自己的個人相片",
      description: "成員可選擇內建頭像、上傳相片（PNG、JPEG、GIF 或 WebP），或還原組織預設值。",
    },
    "identity.memberCanEditName": {
      label: "允許成員編輯自己的顯示名稱",
      description: "控制成員能否在個人資料中修改顯示名稱。未設定且組織已啟用 SSO 或 SCIM 佈建時，名稱由組織集中管理，除非管理員明確允許修改。",
    },
    "identity.ownSignIn": {
      label: "允許成員使用工作區密碼或通行金鑰登入",
      description: "關閉後，已連結公司登入服務的帳戶只能透過該服務登入。系統會拒絕工作區密碼和通行金鑰並說明原因。未連結的帳戶不受影響。",
    },
    "identity.providerBinding": {
      label: "將帳戶連結至公司登入服務",
      description: "選擇 address 時，首次透過公司服務登入且已驗證的電子郵件地址與成員相符，即沿用該成員的工作區帳戶、檔案和成員資格。選擇 off 時不連結，另建帳戶。",
      options: { "off": "不連結", "address": "依已驗證的電子郵件地址連結" },
    },
    "identity.recoveryLinkMinutes": {
      label: "電子郵件復原連結效期",
      description: "透過電子郵件傳送的單次帳戶復原連結有效幾分鐘。",
    },
    "identity.scim.ownsDepartmentTree": {
      label: "由 SCIM 管理部門樹狀結構",
      description: "開啟後若有有效的 SCIM 2.0 佈建權杖，傳入的 SCIM 同步會接管組織部門樹。管理員無法手動建立、編輯、移動或封存部門。",
    },
    "identity.platform.deliveryRetentionDays": {
      label: "聊天投遞記錄保留天數",
      description: "此組織保留已簽署的聊天投遞記錄及提及文字的時間。",
    },
    "identity.platform.linkLifetimeMinutes": {
      label: "聊天帳戶連結有效期（分鐘）",
      description: "發言者的一次性確認網址有效期。依 RFC 6749 第 4.1.2 節預設為 10 分鐘。",
    },
    "identity.platform.taskInputHours": {
      label: "聊天任務等候回覆的時數",
      description: "在聊天平台提及 Workspace Agent 而建立的任務，等候使用者回答多久才會停止。預設 24 小時，與工作區 Chat 提及相同（automation.mentionInputHours）。Google Chat 應用程式未公布此時限。",
    },
    "identity.grantDefault": {
      label: "預設授權期限",
      description: "授予資源存取權時預先選取的期限。",
      options: { "once": "僅一次", "P1D": "1 天", "P7D": "7 天", "P30D": "30 天", "P90D": "90 天", "until_revoked": "直到撤銷為止" },
    },
    "identity.grantMaximum": {
      label: "限時授權最長期限",
      description: "使用者可選擇的最長有限期限。",
      options: { "once": "僅一次", "P1D": "1 天", "P7D": "7 天", "P30D": "30 天", "P90D": "90 天" },
    },
    "identity.grantUntilRevoked": {
      label: "允許授權至撤銷為止",
      description: "提供不限時的授權選項。",
    },
    "identity.grantAppRules": {
      label: "各應用程式的授權期限",
      description: "為每個應用程式指定 ID、預設期限、限時授權上限，以及是否可授權至撤銷為止。",
    },
    "identity.terminalTrustDefault": {
      label: "終端機信任預設期限",
      description: "信任用來登入程式的終端機時，最先建議的期限（PT1H, PT8H, P1D, P7D）。信任期間，原本要先詢問的操作無須再詢問，禁止的操作仍不可用。",
      options: { "PT1H": "1 小時", "PT8H": "8 小時", "P1D": "1 天", "P7D": "7 天" },
    },
    "identity.terminalTrustMaximum": {
      label: "終端機信任最長期限",
      description: "從信任終端機時起算的最長期限（PT1H, PT8H, P1D, P7D）。縮短上限會一併縮短預設值，現有信任從下次呼叫起縮短。off 禁止新信任並終止所有現有信任。",
      options: { "PT1H": "1 小時", "PT8H": "8 小時", "P1D": "1 天", "P7D": "7 天", "off": "關閉" },
    },
    "identity.appAccess": {
      label: "成員可使用的應用程式",
      description: "any 允許成員授予任何未被管理員封鎖的應用程式帳戶存取權。trusted 則僅允許管理員信任的應用程式。",
      options: { "any": "所有未被封鎖的應用程式", "trusted": "僅限信任的應用程式" },
    },
    "identity.taskCredentialMaxSeconds": {
      label: "提及任務的憑證最長效期",
      description: "從換取憑證到到期的最長秒數，不得超過存取權杖的一小時效期。",
    },
    "identity.signingKeyRotationDays": {
      label: "ID 權杖簽署金鑰輪替間隔（天）",
      description: "每把金鑰用於簽署 ID 權杖的天數。新金鑰會提前一小時公布，舊金鑰仍會公布，以便驗證已簽署的權杖。",
    },
    "identity.sessionMaxHours": {
      label: "工作階段最長時間（小時）",
      description: "登入此組織幾小時後必須重新登入。Google Workspace 預設為 14 天（336 小時）。",
    },
    "identity.appSessionMaxHours": {
      label: "已連結應用程式重新登入間隔（小時）",
      description: "identity.appSessionScope 指定的應用程式到期後須重新登入才能使用或更新權杖，原有授權仍有效。Google Cloud 工作階段控制預設為 16 小時。使用自有憑證的服務帳戶不受影響。",
    },
    "identity.appSessionScope": {
      label: "須定期重新登入的應用程式",
      description: "選擇 administration 時，只有獲授管理權限的應用程式需重新登入，類似 Google Cloud 控制台和工具。其他應用程式沿用網頁工作階段時限。選擇 all 時，所有應用程式都需重新登入，信任終端機不會延長時限。",
      options: { "administration": "獲授管理權限的應用程式", "all": "所有應用程式" },
    },
    "identity.appSessionTrustedExempt": {
      label: "受信任的應用程式免重新登入",
      description: "如同 Google Cloud 工作階段控制，允許管理員在應用程式存取控制中標為受信任的應用程式使用至授權結束。預設關閉。",
    },
    "identity.secondStep": {
      label: "登入時的兩步驟驗證",
      description: "設為必要時，須使用工作區密碼加上驗證器應用程式的驗證碼，或使用通行金鑰。未設定者須於下次登入時先設定。選用時由個人決定，群組仍可要求。透過公司登入服務登入的成員不受影響。",
      options: { "required": "必要", "optional": "選用" },
    },
    "identity.secondStepApplies": {
      label: "此群組適用兩步驟驗證",
      description: "預設開啟。與 Google Workspace 一樣，群組設定優先。只要成員所屬的任一群組關閉此設定，即使組織要求也能免驗證。群組的安全金鑰要求仍適用。",
    },
    "identity.secondStepFrom": {
      label: "兩步驟驗證生效日",
      description: "請以 YYYY-MM-DD 格式輸入生效日。留空或日期無效時立即生效。",
    },
    "identity.secondStepEnrollmentDays": {
      label: "新成員設定兩步驟驗證的寬限天數",
      description: "帳戶建立後，可暫時免用兩步驟驗證或安全金鑰登入以完成設定的天數。與 Google Workspace 一樣，預設為 0，無寬限期。",
    },
    "identity.securityKey": {
      label: "使用安全金鑰登入",
      description: "設為必要時，須使用無法備份或同步的通行金鑰。密碼、驗證碼和已同步的通行金鑰都不符合要求。可依群組設定。透過公司登入服務登入的成員不受影響。",
      options: { "required": "必要", "optional": "選用" },
    },
    "identity.passwordMinLength": {
      label: "密碼長度下限",
      description: "組織的工作區密碼字元數下限。與 Google Workspace 一樣，預設為 8，最多可設為 100。",
    },
    "identity.passwordMaxLength": {
      label: "密碼長度上限",
      description: "組織的工作區密碼字元數上限，預設為 128。",
    },
    "identity.passwordStrong": {
      label: "強制使用高強度密碼",
      description: "與 Google Workspace 一樣，預設開啟。無論長度，一律拒絕常見、過於簡單或由成員姓名或電子郵件地址組成的密碼。",
    },
    "identity.passwordReuse": {
      label: "允許重複使用密碼",
      description: "預設關閉。關閉時，新密碼不得與目前密碼或保留的歷史密碼相同。",
    },
    "identity.passwordHistory": {
      label: "記住的密碼",
      description: "禁止重複使用時，新密碼不得重複的密碼數（含目前密碼），可設為 1 至 24。Google 未公布預設值，因此採用 Microsoft 的預設值 24。",
    },
    "identity.passwordExpiryDays": {
      label: "密碼有效天數",
      description: "從上次設定密碼起算，到期後須在下次登入時變更。與 Google Workspace 一樣，預設為 0，永不到期。",
    },
    "identity.passwordEnforceNextSignIn": {
      label: "下次登入時強制執行密碼政策",
      description: "開啟後，密碼長度不符合政策的成員須於下次登入時變更密碼。關閉時，政策會在下次設定密碼時生效。",
    },
    "identity.requireEncryptedConnections": {
      label: "要求使用加密連線（HTTPS）",
      description: "拒絕未使用 TLS 的登入和 API 要求並說明原因。只有反向 Proxy 位址列入 WORKSPACE_TRUSTED_PROXIES 時，才會採信 X-Forwarded-Proto。",
    },
    "identity.browserRevokeSignInMinutes": {
      label: "撤銷其他瀏覽器存取權前的重新登入時限（分鐘）",
      description: "登入後幾分鐘內可撤銷其他瀏覽器的存取權。逾時須先重新登入。",
    },
  },
  "zh-HK": {
    "identity.defaultAvatarStyle": {
      label: "預設成員頭像",
      description: "選擇未設定個人相片的成員所顯示的頭像。",
      options: { "portraits": "3D 人像", "initials": "姓名首字母" },
    },
    "identity.administratorLinkHours": {
      label: "管理員發出的復原連結有效期",
      description: "管理員發出的一次性復原連結有效多少小時。",
    },
    "identity.credentialAttempts": {
      label: "觸發帳戶登入延遲的失敗次數",
      description: "密碼、驗證碼或服務帳戶憑證連續輸入錯誤多少次後，暫時拒絕後續嘗試。同一地址的上限為此值的十倍。",
    },
    "identity.credentialLockoutSeconds": {
      label: "嘗試失敗次數過多後的首次等候時間",
      description: "密碼、驗證碼或服務帳戶憑證錯誤次數過多後，暫停登入多少秒。之後每失敗一次，等候時間加倍，最長 15 分鐘。",
    },
    "identity.credentialOverlapHours": {
      label: "服務帳戶憑證輪換的重疊時間",
      description: "服務帳戶取得新憑證後，舊憑證最多仍可使用多少小時。每次輪換只可縮短此期限。設為 0 即時失效。",
    },
    "identity.desktopAccess": {
      label: "允許成員使用桌面應用程式",
      description: "開啟後，已在網頁登入的成員可連接自己電腦上的桌面應用程式，應用程式會取得其本人的工作階段。關閉後無法再連接電腦，已連接的應用程式會在下次提出要求時停止運作。",
    },
    "identity.memberCanEditAvatar": {
      label: "允許成員更改自己的個人相片",
      description: "成員可選擇內置頭像、上載相片（PNG、JPEG、GIF 或 WebP），或還原機構預設值。",
    },
    "identity.memberCanEditName": {
      label: "允許成員編輯自己的顯示名稱",
      description: "控制成員能否在個人資料中修改顯示名稱。未設定且機構已啟用 SSO 或 SCIM 佈建時，名稱由機構集中管理，除非管理員明確允許修改。",
    },
    "identity.ownSignIn": {
      label: "允許成員使用工作區密碼或通行密鑰登入",
      description: "關閉後，已連結公司登入服務的帳戶只可透過該服務登入。系統會拒絕工作區密碼和通行密鑰並說明原因。未連結的帳戶不受影響。",
    },
    "identity.providerBinding": {
      label: "將帳戶連結至公司登入服務",
      description: "選擇 address 時，首次透過公司服務登入且已驗證的電郵地址與成員相符，即沿用該成員的工作區帳戶、檔案和成員資格。選擇 off 時不作連結，另建帳戶。",
      options: { "off": "不連結", "address": "按已驗證的電郵地址連結" },
    },
    "identity.recoveryLinkMinutes": {
      label: "電郵復原連結有效期",
      description: "透過電郵傳送的一次性帳戶復原連結有效多少分鐘。",
    },
    "identity.scim.ownsDepartmentTree": {
      label: "由 SCIM 管理部門樹",
      description: "開啟後如有有效的 SCIM 2.0 佈建權杖，傳入的 SCIM 同步會接管機構部門樹。管理員無法手動建立、編輯、移動或封存部門。",
    },
    "identity.platform.deliveryRetentionDays": {
      label: "聊天傳送記錄保留日數",
      description: "此機構保留已簽署的聊天傳送記錄和提及文字的時間。",
    },
    "identity.platform.linkLifetimeMinutes": {
      label: "聊天帳戶連結有效期（分鐘）",
      description: "發言者的一次性確認網址有效期。依 RFC 6749 第 4.1.2 節預設為 10 分鐘。",
    },
    "identity.platform.taskInputHours": {
      label: "聊天工作等候回覆的時數",
      description: "在聊天平台提及 Workspace Agent 而建立的工作，等候用戶回答多久才會停止。預設 24 小時，與工作區 Chat 提及相同（automation.mentionInputHours）。Google Chat 應用程式未有公佈此時限。",
    },
    "identity.grantDefault": {
      label: "預設授權期限",
      description: "授予資源存取權時預先選取的期限。",
      options: { "once": "只限一次", "P1D": "1 天", "P7D": "7 天", "P30D": "30 天", "P90D": "90 天", "until_revoked": "直至撤銷為止" },
    },
    "identity.grantMaximum": {
      label: "限時授權最長期限",
      description: "用戶可選擇的最長有限期限。",
      options: { "once": "只限一次", "P1D": "1 天", "P7D": "7 天", "P30D": "30 天", "P90D": "90 天" },
    },
    "identity.grantUntilRevoked": {
      label: "允許授權直至撤銷",
      description: "提供不限時的授權選項。",
    },
    "identity.grantAppRules": {
      label: "各應用程式的授權期限",
      description: "為每個應用程式指定 ID、預設期限、限時授權上限，以及是否可授權至撤銷為止。",
    },
    "identity.terminalTrustDefault": {
      label: "終端機信任預設期限",
      description: "信任用來登入程式的終端機時，預先建議的期限（PT1H, PT8H, P1D, P7D）。信任期間，原本須先詢問的操作不會再次詢問，禁止的操作仍不可用。",
      options: { "PT1H": "1 小時", "PT8H": "8 小時", "P1D": "1 天", "P7D": "7 天" },
    },
    "identity.terminalTrustMaximum": {
      label: "終端機信任最長期限",
      description: "從信任終端機時起計的最長期限（PT1H, PT8H, P1D, P7D）。縮短上限會一併縮短預設值，現有信任由下次呼叫起縮短。off 禁止新增信任並終止所有現有信任。",
      options: { "PT1H": "1 小時", "PT8H": "8 小時", "P1D": "1 天", "P7D": "7 天", "off": "停用" },
    },
    "identity.appAccess": {
      label: "成員可使用的應用程式",
      description: "any 允許成員授予任何未被管理員封鎖的應用程式帳戶存取權。trusted 則僅允許管理員信任的應用程式。",
      options: { "any": "所有未被封鎖的應用程式", "trusted": "只限受信任的應用程式" },
    },
    "identity.taskCredentialMaxSeconds": {
      label: "提及任務的憑證最長有效期",
      description: "由換取憑證至到期的最長秒數，不可超過存取權杖的一小時有效期。",
    },
    "identity.signingKeyRotationDays": {
      label: "ID 權杖簽署密鑰輪換間隔（日）",
      description: "每把密鑰用於簽署 ID 權杖的日數。新密鑰會提前一小時公佈，舊密鑰仍會公佈，以便驗證已簽署的權杖。",
    },
    "identity.sessionMaxHours": {
      label: "工作階段最長時間（小時）",
      description: "登入此機構多少小時後須重新登入。Google Workspace 預設為 14 日（336 小時）。",
    },
    "identity.appSessionMaxHours": {
      label: "已連結應用程式重新登入間隔（小時）",
      description: "identity.appSessionScope 指定的應用程式到期後須重新登入才可使用或更新權杖，原有授權仍有效。Google Cloud 工作階段控制預設為 16 小時。使用自有憑證的服務帳戶不受影響。",
    },
    "identity.appSessionScope": {
      label: "須定期重新登入的應用程式",
      description: "選擇 administration 時，只有獲授管理權限的應用程式須重新登入，類似 Google Cloud 控制台和工具。其他應用程式沿用網頁工作階段時限。選擇 all 時，所有應用程式都須重新登入，信任終端機不會延長時限。",
      options: { "administration": "獲授管理權限的應用程式", "all": "所有應用程式" },
    },
    "identity.appSessionTrustedExempt": {
      label: "受信任的應用程式毋須重新登入",
      description: "如同 Google Cloud 工作階段控制，允許管理員在應用程式存取控制中標為受信任的應用程式使用至授權結束。預設關閉。",
    },
    "identity.secondStep": {
      label: "登入時的兩步驗證",
      description: "設為必須時，須使用工作區密碼加上驗證器應用程式的驗證碼，或使用通行密鑰。未設定者須於下次登入時先設定。可選時由個人決定，群組仍可要求。透過公司登入服務登入的成員不受影響。",
      options: { "required": "必須", "optional": "可選" },
    },
    "identity.secondStepApplies": {
      label: "此群組適用兩步驗證",
      description: "預設開啟。與 Google Workspace 一樣，群組設定優先。只要成員所屬的任何群組關閉此設定，即使機構要求也可免驗證。群組的保安密鑰要求仍適用。",
    },
    "identity.secondStepFrom": {
      label: "兩步驗證生效日期",
      description: "請以 YYYY-MM-DD 格式輸入生效日期。留空或日期無效時即時生效。",
    },
    "identity.secondStepEnrollmentDays": {
      label: "新成員設定兩步驗證的寬限日數",
      description: "帳戶建立後，可暫時免用兩步驗證或保安密鑰登入以完成設定的日數。與 Google Workspace 一樣，預設為 0，沒有寬限期。",
    },
    "identity.securityKey": {
      label: "使用保安密鑰登入",
      description: "設為必須時，須使用無法備份或同步的通行密鑰。密碼、驗證碼和已同步的通行密鑰均不符合要求。可按群組設定。透過公司登入服務登入的成員不受影響。",
      options: { "required": "必須", "optional": "可選" },
    },
    "identity.passwordMinLength": {
      label: "密碼最短長度",
      description: "機構的工作區密碼最少字元數。與 Google Workspace 一樣，預設為 8，最多可設為 100。",
    },
    "identity.passwordMaxLength": {
      label: "密碼最長長度",
      description: "機構的工作區密碼最多字元數，預設為 128。",
    },
    "identity.passwordStrong": {
      label: "強制使用高強度密碼",
      description: "與 Google Workspace 一樣，預設開啟。不論長度，一律拒絕常見、過於簡單或由成員姓名或電郵地址組成的密碼。",
    },
    "identity.passwordReuse": {
      label: "允許重複使用密碼",
      description: "預設關閉。關閉時，新密碼不可與現有密碼或保留的舊密碼相同。",
    },
    "identity.passwordHistory": {
      label: "記住的密碼",
      description: "禁止重用時，新密碼不可重複的密碼數目（包括現有密碼），可設為 1 至 24。Google 未公佈預設值，因此採用 Microsoft 的預設值 24。",
    },
    "identity.passwordExpiryDays": {
      label: "密碼有效日數",
      description: "由上次設定密碼起計，到期後須於下次登入時更改。與 Google Workspace 一樣，預設為 0，永不過期。",
    },
    "identity.passwordEnforceNextSignIn": {
      label: "下次登入時強制執行密碼政策",
      description: "開啟後，密碼長度不符合政策的成員須於下次登入時更改密碼。關閉時，政策會在下次設定密碼時生效。",
    },
    "identity.requireEncryptedConnections": {
      label: "要求使用加密連接（HTTPS）",
      description: "拒絕未使用 TLS 的登入及 API 請求並說明原因。只有反向代理地址列入 WORKSPACE_TRUSTED_PROXIES 時，才會採信 X-Forwarded-Proto。",
    },
    "identity.browserRevokeSignInMinutes": {
      label: "撤銷其他瀏覽器存取權前的重新登入時限（分鐘）",
      description: "登入後多少分鐘內可撤銷其他瀏覽器的存取權。逾時須先重新登入。",
    },
  },
  "ja-JP": {
    "identity.defaultAvatarStyle": {
      label: "メンバーのデフォルトのアバター",
      description: "プロフィール写真のないメンバーに表示する画像を選択します。",
      options: { "portraits": "3D ポートレート", "initials": "名前のイニシャル" },
    },
    "identity.administratorLinkHours": {
      label: "管理者が発行した復旧リンクの有効期間",
      description: "管理者が発行した使い切りの復旧リンクの有効期間（時間）です。",
    },
    "identity.credentialAttempts": {
      label: "アカウントのログインを制限する失敗回数",
      description: "パスワード、確認コード、サービスアカウントの認証情報を連続で何回間違えると、一時的にログインを拒否するかを指定します。同一アドレスの上限はこの 10 倍です。",
    },
    "identity.credentialLockoutSeconds": {
      label: "失敗回数の上限に達した後の初回待機時間",
      description: "パスワード、コード、サービスアカウントの認証情報の誤りが続いたときにログインを拒否する秒数です。以降は失敗するたびに倍になり、最長 15 分です。",
    },
    "identity.credentialOverlapHours": {
      label: "サービスアカウントの認証情報の切り替え猶予期間",
      description: "新しい認証情報の発行後に古い認証情報を使える最長時間です。切り替え時に短縮のみ可能です。0 で即時失効します。",
    },
    "identity.desktopAccess": {
      label: "メンバーによるデスクトップ アプリの使用を許可",
      description: "オンにすると、ウェブでログイン中のメンバーが自分のパソコンのデスクトップ アプリを接続でき、アプリはそのメンバーのセッションを取得します。オフにすると、パソコンを接続できなくなり、接続済みのアプリも次のリクエストから利用できなくなります。",
    },
    "identity.memberCanEditAvatar": {
      label: "メンバーによる自分のプロフィール写真の変更を許可",
      description: "用意された画像の選択、写真（PNG、JPEG、GIF、WebP）のアップロード、組織の既定画像への復元を許可します。",
    },
    "identity.memberCanEditName": {
      label: "メンバーによる自分の表示名の変更を許可",
      description: "プロフィールでの表示名の変更を許可します。組織で SSO または SCIM プロビジョニングが有効な場合、管理者が明示的に許可するまで名前は一元管理されます。",
    },
    "identity.ownSignIn": {
      label: "ワークスペースのパスワードまたはパスキーでのログインを許可",
      description: "オフにすると、会社のログインサービスと連携したアカウントはそのサービスでのみログインできます。ワークスペースのパスワードやパスキーは拒否され、理由が表示されます。未連携のアカウントには影響しません。",
    },
    "identity.providerBinding": {
      label: "アカウントと会社のログインサービスの連携",
      description: "address では会社のサービスでの初回ログイン時に確認済みメールアドレスがメンバーと一致すると、既存のワークスペースアカウントとそのファイル、所属を引き継ぎます。off では連携せず新規アカウントを作成します。",
      options: { "off": "連携しない", "address": "確認済みメールアドレスで連携" },
    },
    "identity.recoveryLinkMinutes": {
      label: "メールで送信した復旧リンクの有効期間",
      description: "メールで届く使い切りのアカウント復旧リンクの有効期間（分）です。",
    },
    "identity.scim.ownsDepartmentTree": {
      label: "部門ツリーを SCIM で管理する",
      description: "有効な SCIM 2.0 プロビジョニングトークンがある状態でオンにすると、受信した SCIM 同期が組織の部門ツリーを管理し、管理者による手動の作成、編集、移動、アーカイブは拒否されます。",
    },
    "identity.platform.deliveryRetentionDays": {
      label: "チャット配信記録の保持日数",
      description: "この組織の署名付きチャット配信記録とメンション本文を保持する期間です。",
    },
    "identity.platform.linkLifetimeMinutes": {
      label: "チャットアカウント連携リンクの有効期間（分）",
      description: "発言者用の 1 回限りの確認 URL の有効期間です。RFC 6749 の 4.1.2 節に従い既定は 10 分です。",
    },
    "identity.platform.taskInputHours": {
      label: "チャットタスクの回答待ち時間（時間）",
      description: "チャットでのメンションから始まった Workspace Agent のタスクが、質問への回答を待って停止するまでの時間です。既定はワークスペースの Chat と同じ 24 時間（automation.mentionInputHours）です。Google Chat アプリはこの値を公開していません。",
    },
    "identity.grantDefault": {
      label: "許可の既定期間",
      description: "リソースへのアクセスを許可する際に最初に選択される期間です。",
      options: { "once": "1 回のみ", "P1D": "1 日", "P7D": "7 日", "P30D": "30 日", "P90D": "90 日", "until_revoked": "取り消すまで" },
    },
    "identity.grantMaximum": {
      label: "期限付き許可の最長期間",
      description: "利用者が選択できる有期限の許可の最長期間です。",
      options: { "once": "1 回のみ", "P1D": "1 日", "P7D": "7 日", "P30D": "30 日", "P90D": "90 日" },
    },
    "identity.grantUntilRevoked": {
      label: "取り消すまで有効な許可を認める",
      description: "期限を設けずに許可できるようにします。",
    },
    "identity.grantAppRules": {
      label: "アプリ別の許可期間",
      description: "アプリごとに ID、既定期間、期限付き許可の上限、取り消すまでの許可を認めるかどうかを指定します。",
    },
    "identity.terminalTrustDefault": {
      label: "端末を信頼する既定期間",
      description: "プログラムのログインに使う端末を信頼するときに最初に提示する期間（PT1H, PT8H, P1D, P7D）です。信頼期間中は事前確認が不要になりますが、禁止された操作は引き続き禁止されます。",
      options: { "PT1H": "1 時間", "PT8H": "8 時間", "P1D": "1 日", "P7D": "7 日" },
    },
    "identity.terminalTrustMaximum": {
      label: "端末を信頼する最長期間",
      description: "端末を信頼した時点からの上限（PT1H, PT8H, P1D, P7D）です。短縮すると既定期間も短くなり、既存の信頼には次の呼び出しから反映されます。off は新規の信頼を禁止し既存の信頼もすべて終了します。",
      options: { "PT1H": "1 時間", "PT8H": "8 時間", "P1D": "1 日", "P7D": "7 日", "off": "オフ" },
    },
    "identity.appAccess": {
      label: "メンバーが利用できるアプリ",
      description: "any は管理者がブロックしたものを除くすべてのアプリにアカウントへのアクセスを許可できます。trusted は管理者が信頼するアプリに限ります。",
      options: { "any": "ブロックされていないすべてのアプリ", "trusted": "信頼できるアプリのみ" },
    },
    "identity.taskCredentialMaxSeconds": {
      label: "メンションタスクの認証情報の最長有効期間",
      description: "交換から失効までの最長秒数です。アクセストークンの有効期間（1 時間）を超えることはできません。",
    },
    "identity.signingKeyRotationDays": {
      label: "ID トークンの署名鍵の更新間隔（日）",
      description: "同じ鍵で ID トークンに署名する日数です。新しい鍵は切り替えの 1 時間前に公開し、古い鍵も署名済みトークンの検証用に公開を続けます。",
    },
    "identity.sessionMaxHours": {
      label: "セッションの最長時間",
      description: "この組織へのログインから再ログインが必要になるまでの時間です。Google Workspace の既定値は 14 日（336 時間）です。",
    },
    "identity.appSessionMaxHours": {
      label: "連携アプリの再ログイン間隔（時間）",
      description: "identity.appSessionScope の対象アプリは期限後、再ログインまでトークンを使用・更新できません。許可は保持されます。Google Cloud のセッション制御の既定値は 16 時間です。独自の認証情報を使うサービスアカウントは対象外です。",
    },
    "identity.appSessionScope": {
      label: "定期的な再ログインが必要なアプリ",
      description: "administration は Google Cloud コンソールやツールと同様、管理権限を付与したアプリのみが対象です。他のアプリはウェブセッションの期限に従います。all は全アプリが対象で、信頼済みの端末でも期限は延びません。",
      options: { "administration": "管理権限を付与したアプリ", "all": "すべてのアプリ" },
    },
    "identity.appSessionTrustedExempt": {
      label: "信頼済みアプリの再ログインを免除",
      description: "Google Cloud のセッション制御と同様、管理者がアプリのアクセス制御で信頼済みにしたアプリを許可の終了まで利用できます。既定ではオフです。",
    },
    "identity.secondStep": {
      label: "ログイン時の 2 段階認証",
      description: "必須の場合はワークスペースのパスワードと認証アプリのコード、またはパスキーが必要です。未設定の場合は次回ログイン時にまず設定します。任意の場合は各自で選べますが、グループ単位で必須にできます。会社のログインサービスを利用するメンバーは対象外です。",
      options: { "required": "必須", "optional": "任意" },
    },
    "identity.secondStepApplies": {
      label: "このグループに 2 段階認証を適用",
      description: "既定はオンです。Google Workspace と同様にグループ設定が優先され、所属先のいずれかでオフなら組織で必須でも免除されます。グループのセキュリティキー要件は変わりません。",
    },
    "identity.secondStepFrom": {
      label: "2 段階認証の必須化開始日",
      description: "開始日を YYYY-MM-DD 形式で入力します。空欄または無効な日付の場合は直ちに適用されます。",
    },
    "identity.secondStepEnrollmentDays": {
      label: "新規メンバーの 2 段階認証設定の猶予日数",
      description: "アカウント作成後、設定のため 2 段階認証やセキュリティキーなしでログインできる日数です。Google Workspace と同じく既定は 0（猶予なし）です。",
    },
    "identity.securityKey": {
      label: "ログイン時のセキュリティキー",
      description: "必須にすると、バックアップも同期もできないパスキーが必要です。パスワード、コード、同期済みパスキーは使えません。グループごとに指定できます。会社のログインサービスを利用するメンバーは対象外です。",
      options: { "required": "必須", "optional": "任意" },
    },
    "identity.passwordMinLength": {
      label: "パスワードの最小文字数",
      description: "組織のワークスペースで必要なパスワードの最小文字数です。Google Workspace と同じく既定は 8 で、100 まで設定できます。",
    },
    "identity.passwordMaxLength": {
      label: "パスワードの最大文字数",
      description: "組織のワークスペースで使えるパスワードの最大文字数です。既定は 128 です。",
    },
    "identity.passwordStrong": {
      label: "強力なパスワードを必須にする",
      description: "Google Workspace と同じく既定はオンです。長さを問わず、よく使われるもの、単純なもの、本人の名前やメールアドレスからなるパスワードを拒否します。",
    },
    "identity.passwordReuse": {
      label: "パスワードの再利用を許可",
      description: "既定はオフです。オフの場合、現在のパスワードと履歴に残る過去のパスワードは再使用できません。",
    },
    "identity.passwordHistory": {
      label: "記憶するパスワード",
      description: "再使用を禁止するパスワードの数（現在のものを含む）を 1～24 で指定します。Google は既定値を公表していないため Microsoft と同じ 24 が既定です。",
    },
    "identity.passwordExpiryDays": {
      label: "パスワードの有効日数",
      description: "設定からこの日数を過ぎると次回ログイン時に変更が必要です。Google Workspace と同じく既定は 0（無期限）です。",
    },
    "identity.passwordEnforceNextSignIn": {
      label: "次回ログイン時にパスワードポリシーを適用",
      description: "オンの場合、長さが規定外のパスワードは次回ログイン時に変更する必要があります。オフの場合、次に設定するパスワードから適用されます。",
    },
    "identity.requireEncryptedConnections": {
      label: "暗号化された接続（HTTPS）を必須にする",
      description: "TLS を使わないログインと API 呼び出しを理由とともに拒否します。X-Forwarded-Proto はリバースプロキシのアドレスが WORKSPACE_TRUSTED_PROXIES にある場合のみ信頼します。",
    },
    "identity.browserRevokeSignInMinutes": {
      label: "別のブラウザのアクセスを取り消す際の再ログイン期限（分）",
      description: "ログイン後に別のブラウザのアクセスを取り消せる分数です。期限を過ぎると先に再ログインが必要です。",
    },
  },
  "ko-KR": {
    "identity.defaultAvatarStyle": {
      label: "기본 구성원 아바타",
      description: "프로필 사진이 없는 구성원에게 표시할 아바타를 선택합니다.",
      options: { "portraits": "3D 인물 사진", "initials": "이름 이니셜" },
    },
    "identity.administratorLinkHours": {
      label: "관리자 발급 복구 링크 유효 기간",
      description: "관리자가 발급한 일회용 복구 링크의 유효 시간입니다.",
    },
    "identity.credentialAttempts": {
      label: "계정 로그인 지연이 시작되는 실패 횟수",
      description: "비밀번호, 인증 코드 또는 서비스 계정 인증 정보를 연속으로 몇 번 틀리면 추가 시도를 일시 차단할지 정합니다. 주소별 한도는 이 값의 10배입니다.",
    },
    "identity.credentialLockoutSeconds": {
      label: "실패 횟수 초과 후 첫 대기 시간",
      description: "비밀번호, 코드 또는 서비스 계정 인증 정보를 너무 자주 틀리면 로그인을 차단하는 시간(초)입니다. 이후 실패할 때마다 두 배로 늘어나며 최대 15분입니다.",
    },
    "identity.credentialOverlapHours": {
      label: "서비스 계정 인증 정보 교체 시 중복 유효 기간",
      description: "서비스 계정에 새 인증 정보를 발급한 뒤 기존 정보를 쓸 수 있는 최대 시간입니다. 교체 시 더 짧게만 설정할 수 있습니다. 0이면 즉시 만료됩니다.",
    },
    "identity.desktopAccess": {
      label: "구성원이 데스크톱 앱을 사용하도록 허용",
      description: "켜면 웹에 로그인한 구성원이 자신의 컴퓨터에 있는 데스크톱 앱을 연결할 수 있고, 앱은 해당 구성원의 세션을 받습니다. 끄면 컴퓨터를 연결할 수 없으며 이미 연결된 앱은 다음 요청부터 작동하지 않습니다.",
    },
    "identity.memberCanEditAvatar": {
      label: "구성원이 자신의 프로필 사진을 변경하도록 허용",
      description: "기본 초상화를 선택하거나 사진(PNG, JPEG, GIF, WebP)을 업로드하거나 조직 기본값으로 복원할 수 있습니다.",
    },
    "identity.memberCanEditName": {
      label: "구성원이 자신의 표시 이름을 수정하도록 허용",
      description: "프로필에서 표시 이름을 수정할 수 있는지 정합니다. 조직에서 SSO 또는 SCIM 프로비저닝을 사용 중이면 관리자가 명시적으로 허용할 때까지 이름을 중앙에서 관리합니다.",
    },
    "identity.ownSignIn": {
      label: "워크스페이스 비밀번호 또는 패스키로 로그인 허용",
      description: "끄면 회사 로그인 서비스에 연결된 계정은 해당 서비스로만 로그인할 수 있습니다. 워크스페이스 비밀번호와 패스키는 거부되며 이유가 표시됩니다. 연결되지 않은 계정에는 영향이 없습니다.",
    },
    "identity.providerBinding": {
      label: "회사 로그인 서비스에 계정 연결",
      description: "address는 회사 서비스로 처음 로그인할 때 확인된 이메일이 일치하는 구성원의 워크스페이스 계정과 파일, 소속을 그대로 사용합니다. off는 연결 없이 새 계정을 만듭니다.",
      options: { "off": "연결 안 함", "address": "확인된 이메일 주소로 연결" },
    },
    "identity.recoveryLinkMinutes": {
      label: "이메일 복구 링크 유효 기간",
      description: "이메일로 보낸 일회용 계정 복구 링크의 유효 시간(분)입니다.",
    },
    "identity.scim.ownsDepartmentTree": {
      label: "SCIM으로 부서 트리 관리",
      description: "유효한 SCIM 2.0 프로비저닝 토큰이 있을 때 켜면 인바운드 SCIM 동기화가 조직의 부서 트리를 관리하고 관리자의 수동 생성, 수정, 이동, 보관을 차단합니다.",
    },
    "identity.platform.deliveryRetentionDays": {
      label: "채팅 전송 기록 보관 일수",
      description: "조직에서 서명된 채팅 전송 기록과 멘션 텍스트를 보관하는 기간입니다.",
    },
    "identity.platform.linkLifetimeMinutes": {
      label: "채팅 계정 연결 링크 유효 시간(분)",
      description: "발언자의 일회용 확인 주소 유효 시간입니다. RFC 6749 4.1.2절에 따라 기본값은 10분입니다.",
    },
    "identity.platform.taskInputHours": {
      label: "채팅 작업 응답 대기 시간(시간)",
      description: "채팅 플랫폼 멘션으로 시작한 Workspace Agent 작업이 사용자 답변을 기다리다 중지하기까지의 시간입니다. 기본값은 워크스페이스 Chat 멘션과 같은 24시간입니다(automation.mentionInputHours). Google Chat 앱은 이 값을 공개하지 않습니다.",
    },
    "identity.grantDefault": {
      label: "기본 권한 부여 기간",
      description: "리소스 액세스 권한을 부여할 때 처음 선택되는 기간입니다.",
      options: { "once": "한 번", "P1D": "1일", "P7D": "7일", "P30D": "30일", "P90D": "90일", "until_revoked": "취소할 때까지" },
    },
    "identity.grantMaximum": {
      label: "기간제 권한의 최대 유효 기간",
      description: "사용자가 선택할 수 있는 가장 긴 유한 기간입니다.",
      options: { "once": "한 번", "P1D": "1일", "P7D": "7일", "P30D": "30일", "P90D": "90일" },
    },
    "identity.grantUntilRevoked": {
      label: "취소할 때까지 권한 부여 허용",
      description: "기간 제한 없이 권한을 부여할 수 있게 합니다.",
    },
    "identity.grantAppRules": {
      label: "앱별 권한 부여 기간",
      description: "앱별로 ID, 기본 기간, 기간제 권한의 최대 기간 및 취소 시까지 허용할지 지정합니다.",
    },
    "identity.terminalTrustDefault": {
      label: "기본 터미널 신뢰 기간",
      description: "프로그램 로그인에 쓰는 터미널을 신뢰할 때 처음 제안하는 기간입니다(PT1H, PT8H, P1D, P7D). 신뢰하는 동안 사전 확인은 생략하지만 금지된 작업은 계속 차단됩니다.",
      options: { "PT1H": "1시간", "PT8H": "8시간", "P1D": "1일", "P7D": "7일" },
    },
    "identity.terminalTrustMaximum": {
      label: "최대 터미널 신뢰 기간",
      description: "터미널을 신뢰한 시점부터 최대 기간입니다(PT1H, PT8H, P1D, P7D). 줄이면 기본값도 줄고 기존 신뢰에는 다음 호출부터 적용됩니다. off는 새 신뢰를 막고 기존 신뢰도 모두 종료합니다.",
      options: { "PT1H": "1시간", "PT8H": "8시간", "P1D": "1일", "P7D": "7일", "off": "사용 안 함" },
    },
    "identity.appAccess": {
      label: "구성원이 사용할 수 있는 앱",
      description: "any는 관리자가 차단한 앱을 제외한 모든 앱에 계정 액세스를 허용합니다. trusted는 관리자가 신뢰하는 앱만 허용합니다.",
      options: { "any": "차단되지 않은 모든 앱", "trusted": "신뢰할 수 있는 앱만" },
    },
    "identity.taskCredentialMaxSeconds": {
      label: "멘션 작업 인증 정보의 최대 유효 기간",
      description: "교환 후 만료까지의 최대 시간(초)입니다. 액세스 토큰의 유효 기간인 1시간을 넘을 수 없습니다.",
    },
    "identity.signingKeyRotationDays": {
      label: "ID 토큰 서명 키 교체 주기(일)",
      description: "한 키로 ID 토큰에 서명하는 일수입니다. 새 키는 교체 1시간 전에 공개하며 이전 키도 기존 토큰 검증을 위해 계속 공개합니다.",
    },
    "identity.sessionMaxHours": {
      label: "최대 세션 시간",
      description: "이 조직에 로그인한 후 다시 로그인해야 할 때까지의 시간입니다. Google Workspace 기본값은 14일(336시간)입니다.",
    },
    "identity.appSessionMaxHours": {
      label: "연결된 앱의 재로그인 주기(시간)",
      description: "identity.appSessionScope 대상 앱은 만료 후 다시 로그인해야 토큰을 사용하거나 갱신할 수 있습니다. 기존 승인은 유지됩니다. Google Cloud 세션 제어 기본값은 16시간입니다. 자체 인증 정보를 쓰는 서비스 계정은 제외됩니다.",
    },
    "identity.appSessionScope": {
      label: "주기적으로 다시 로그인해야 하는 앱",
      description: "administration은 Google Cloud 콘솔 및 도구처럼 관리 권한을 부여한 앱에만 적용됩니다. 나머지는 웹 세션 기간을 따릅니다. all은 모든 앱에 적용되며 신뢰하는 터미널도 기간을 늘리지 않습니다.",
      options: { "administration": "관리 권한을 부여한 앱", "all": "모든 앱" },
    },
    "identity.appSessionTrustedExempt": {
      label: "신뢰하는 앱 재로그인 면제",
      description: "Google Cloud 세션 제어처럼 관리자가 앱 액세스 제어에서 신뢰하도록 지정한 앱은 승인 만료까지 사용할 수 있습니다. 기본적으로 꺼져 있습니다.",
    },
    "identity.secondStep": {
      label: "로그인 시 2단계 인증",
      description: "필수인 경우 워크스페이스 비밀번호와 인증 앱 코드 또는 패스키가 필요합니다. 미설정자는 다음 로그인 시 먼저 설정해야 합니다. 선택 사항이면 각자 결정하지만 그룹이 요구할 수 있습니다. 회사 로그인 서비스를 사용하는 구성원은 제외됩니다.",
      options: { "required": "필수", "optional": "선택 사항" },
    },
    "identity.secondStepApplies": {
      label: "이 그룹에 2단계 인증 적용",
      description: "기본적으로 켜져 있습니다. Google Workspace처럼 그룹 설정이 우선하므로 소속 그룹 중 하나라도 끄면 조직에서 요구해도 면제됩니다. 그룹의 보안 키 요구 사항은 유지됩니다.",
    },
    "identity.secondStepFrom": {
      label: "2단계 인증 필수 시작일",
      description: "시작일을 YYYY-MM-DD 형식으로 입력하세요. 비어 있거나 잘못된 날짜면 즉시 적용됩니다.",
    },
    "identity.secondStepEnrollmentDays": {
      label: "새 구성원의 2단계 인증 설정 유예 일수",
      description: "계정 생성 후 설정을 위해 2단계 인증이나 보안 키 없이 로그인할 수 있는 일수입니다. Google Workspace처럼 기본값은 0(유예 없음)입니다.",
    },
    "identity.securityKey": {
      label: "로그인 시 보안 키",
      description: "필수로 설정하면 백업이나 동기화가 불가능한 패스키가 필요합니다. 비밀번호, 코드, 동기화된 패스키로는 부족합니다. 그룹별로 설정할 수 있습니다. 회사 로그인 서비스를 사용하는 구성원은 제외됩니다.",
      options: { "required": "필수", "optional": "선택 사항" },
    },
    "identity.passwordMinLength": {
      label: "최소 비밀번호 길이",
      description: "조직의 워크스페이스 비밀번호 최소 글자 수입니다. Google Workspace처럼 기본값은 8이며 최대 100까지 설정할 수 있습니다.",
    },
    "identity.passwordMaxLength": {
      label: "최대 비밀번호 길이",
      description: "조직의 워크스페이스 비밀번호 최대 글자 수입니다. 기본값은 128입니다.",
    },
    "identity.passwordStrong": {
      label: "안전한 비밀번호 사용 의무화",
      description: "Google Workspace처럼 기본적으로 켜져 있습니다. 길이에 상관없이 흔하거나 단순하거나 구성원의 이름 또는 이메일 주소로 된 비밀번호를 거부합니다.",
    },
    "identity.passwordReuse": {
      label: "비밀번호 재사용 허용",
      description: "기본적으로 꺼져 있습니다. 끄면 현재 비밀번호나 기록에 남은 이전 비밀번호를 다시 쓸 수 없습니다.",
    },
    "identity.passwordHistory": {
      label: "기억할 비밀번호",
      description: "재사용 금지 시 현재 비밀번호를 포함해 다시 쓸 수 없는 비밀번호 개수입니다(1~24). Google이 기본값을 공개하지 않아 Microsoft의 기본값인 24를 사용합니다.",
    },
    "identity.passwordExpiryDays": {
      label: "비밀번호 유효 기간(일)",
      description: "설정 후 이 일수가 지나면 다음 로그인 시 변경해야 합니다. Google Workspace처럼 기본값은 0(만료 안 됨)입니다.",
    },
    "identity.passwordEnforceNextSignIn": {
      label: "다음 로그인 시 비밀번호 정책 적용",
      description: "켜면 비밀번호 길이가 정책에 맞지 않는 구성원은 다음 로그인 시 변경해야 합니다. 끄면 다음에 설정하는 비밀번호부터 적용됩니다.",
    },
    "identity.requireEncryptedConnections": {
      label: "암호화된 연결(HTTPS) 필수",
      description: "TLS를 사용하지 않는 로그인과 API 호출을 사유와 함께 거부합니다. 역방향 프록시 주소가 WORKSPACE_TRUSTED_PROXIES에 등록된 경우에만 X-Forwarded-Proto를 신뢰합니다.",
    },
    "identity.browserRevokeSignInMinutes": {
      label: "다른 브라우저 액세스 취소 시 재로그인 기한(분)",
      description: "로그인 후 다른 브라우저의 액세스를 취소할 수 있는 시간(분)입니다. 이후에는 먼저 다시 로그인해야 합니다.",
    },
  },
  "fr-FR": {
    "identity.defaultAvatarStyle": {
      label: "Avatar par défaut des membres",
      description: "Choisissez l’avatar des membres sans photo de profil.",
      options: { "portraits": "Portraits 3D", "initials": "Initiales du nom" },
    },
    "identity.administratorLinkHours": {
      label: "Validité du lien de récupération émis par un administrateur",
      description: "Durée en heures du lien de récupération à usage unique émis par un administrateur.",
    },
    "identity.credentialAttempts": {
      label: "Échecs avant limitation des connexions au compte",
      description: "Nombre d’erreurs consécutives de mot de passe, de code ou d’identifiants de compte de service avant un blocage temporaire. La limite par adresse est dix fois plus élevée.",
    },
    "identity.credentialLockoutSeconds": {
      label: "Délai initial après trop d’échecs",
      description: "Secondes de blocage après trop d’erreurs de mot de passe, de code ou d’identifiants de compte de service. Chaque nouvel échec double le délai, jusqu’à 15 minutes.",
    },
    "identity.credentialOverlapHours": {
      label: "Chevauchement des identifiants d’un compte de service",
      description: "Nombre maximal d’heures de validité des anciens identifiants après émission des nouveaux. Chaque rotation peut réduire ce délai. 0 les invalide immédiatement.",
    },
    "identity.desktopAccess": {
      label: "Autoriser les membres à utiliser l’application de bureau",
      description: "Si activé, un membre connecté sur le Web peut connecter l’application de bureau de son ordinateur, qui obtient alors une session à son nom. Si désactivé, aucun ordinateur ne peut être connecté et les applications déjà connectées cessent de fonctionner à leur prochaine requête.",
    },
    "identity.memberCanEditAvatar": {
      label: "Autoriser les membres à modifier leur photo de profil",
      description: "Les membres peuvent choisir un portrait intégré, importer une photo (PNG, JPEG, GIF ou WebP) ou rétablir l’image par défaut de l’organisation.",
    },
    "identity.memberCanEditName": {
      label: "Autoriser les membres à modifier leur nom affiché",
      description: "Autorise la modification du nom dans le profil. Si le SSO ou le provisionnement SCIM est actif, les noms restent gérés de façon centralisée sauf autorisation explicite d’un administrateur.",
    },
    "identity.ownSignIn": {
      label: "Autoriser la connexion par mot de passe ou clé d’accès de l’espace de travail",
      description: "Si désactivé, seuls les comptes liés au service de connexion de l’entreprise doivent passer par ce service. Le mot de passe et la clé d’accès de l’espace sont refusés avec une explication.",
    },
    "identity.providerBinding": {
      label: "Associer les comptes au service de connexion de l’entreprise",
      description: "Avec address, à la première connexion via l’entreprise, une adresse vérifiée identique à celle d’un membre donne accès à son compte existant, avec ses fichiers et appartenances. Avec off, un compte distinct est créé.",
      options: { "off": "Ne pas associer", "address": "Associer par adresse e-mail vérifiée" },
    },
    "identity.recoveryLinkMinutes": {
      label: "Validité du lien de récupération envoyé par e-mail",
      description: "Durée en minutes du lien à usage unique envoyé par e-mail pour récupérer le compte.",
    },
    "identity.scim.ownsDepartmentTree": {
      label: "Confier la gestion de l’arborescence des services à SCIM",
      description: "Avec un jeton de provisionnement SCIM 2.0 actif, la synchronisation entrante SCIM gère l’arborescence des services. Les administrateurs ne peuvent plus créer, modifier, déplacer ni archiver de service manuellement.",
    },
    "identity.platform.deliveryRetentionDays": {
      label: "Conservation des envois de chat en jours",
      description: "Durée de conservation des envois de chat signés et du texte des mentions de cette organisation.",
    },
    "identity.platform.linkLifetimeMinutes": {
      label: "Validité du lien d’association du compte de chat (minutes)",
      description: "Validité de l’adresse de confirmation à usage unique de l’intervenant. Par défaut 10 minutes selon la section 4.1.2 de RFC 6749.",
    },
    "identity.platform.taskInputHours": {
      label: "Attente d’une réponse à une tâche de chat (heures)",
      description: "Délai avant l’arrêt d’une tâche Workspace Agent lancée par une mention sur une plateforme de chat et en attente de réponse. Par défaut 24 h comme dans Chat (automation.mentionInputHours). Les applications Google Chat ne publient pas cette durée.",
    },
    "identity.grantDefault": {
      label: "Durée d’autorisation par défaut",
      description: "Durée présélectionnée lors de l’autorisation d’accès à une ressource.",
      options: { "once": "Une fois", "P1D": "1 jour", "P7D": "7 jours", "P30D": "30 jours", "P90D": "90 jours", "until_revoked": "Jusqu’à révocation" },
    },
    "identity.grantMaximum": {
      label: "Durée maximale d’une autorisation temporaire",
      description: "Durée limitée la plus longue que l’utilisateur peut choisir.",
      options: { "once": "Une fois", "P1D": "1 jour", "P7D": "7 jours", "P30D": "30 jours", "P90D": "90 jours" },
    },
    "identity.grantUntilRevoked": {
      label: "Autoriser l’accès jusqu’à révocation",
      description: "Proposer des autorisations sans limite de durée.",
    },
    "identity.grantAppRules": {
      label: "Durées d’autorisation par application",
      description: "Pour chaque application, indiquez son ID, la durée par défaut, la durée maximale limitée et si l’accès jusqu’à révocation est permis.",
    },
    "identity.terminalTrustDefault": {
      label: "Durée de confiance par défaut pour un terminal",
      description: "Durée proposée pour faire confiance au terminal de connexion d’un programme (PT1H, PT8H, P1D, P7D). Les demandes de confirmation sont suspendues, les interdictions restent en vigueur.",
      options: { "PT1H": "1 heure", "PT8H": "8 heures", "P1D": "1 jour", "P7D": "7 jours" },
    },
    "identity.terminalTrustMaximum": {
      label: "Durée maximale de confiance pour un terminal",
      description: "Durée maximale dès l’approbation du terminal (PT1H, PT8H, P1D, P7D). Une réduction limite aussi la durée par défaut et, au prochain appel, les approbations existantes. off désactive la confiance et annule toutes les approbations.",
      options: { "PT1H": "1 heure", "PT8H": "8 heures", "P1D": "1 jour", "P7D": "7 jours", "off": "Désactivé" },
    },
    "identity.appAccess": {
      label: "Applications autorisées",
      description: "any permet d’autoriser toute application non bloquée par les administrateurs à accéder au compte. trusted limite l’accès aux applications qu’ils approuvent.",
      options: { "any": "Toutes les applications non bloquées", "trusted": "Applications de confiance uniquement" },
    },
    "identity.taskCredentialMaxSeconds": {
      label: "Durée maximale des identifiants de tâche par mention",
      description: "Durée maximale en secondes entre l’échange et l’expiration, dans la limite d’une heure de validité du jeton d’accès.",
    },
    "identity.signingKeyRotationDays": {
      label: "Intervalle de rotation des clés de signature des jetons ID (jours)",
      description: "Nombre de jours de signature des jetons ID par clé. La suivante est publiée une heure à l’avance. L’ancienne reste publiée pour vérifier les jetons signés.",
    },
    "identity.sessionMaxHours": {
      label: "Durée maximale d’une session",
      description: "Heures avant de devoir se reconnecter à cette organisation. La valeur par défaut de Google Workspace est de 14 jours (336 heures).",
    },
    "identity.appSessionMaxHours": {
      label: "Délai de reconnexion des applications associées (heures)",
      description: "À échéance, les applications de identity.appSessionScope doivent se reconnecter pour utiliser ou renouveler leurs jetons. Les autorisations restent valides. Google Cloud prévoit 16 heures par défaut. Les comptes de service avec leurs propres identifiants sont exclus.",
    },
    "identity.appSessionScope": {
      label: "Applications nécessitant une reconnexion périodique",
      description: "Avec administration, seules les applications autorisées à administrer sont concernées, comme la console et les outils Google Cloud. Les autres suivent la session Web. Avec all, toutes sont concernées, sans prolongation pour les terminaux de confiance.",
      options: { "administration": "Applications dotées de droits d’administration", "all": "Toutes les applications" },
    },
    "identity.appSessionTrustedExempt": {
      label: "Dispenser les applications de confiance de reconnexion",
      description: "Comme dans Google Cloud, les applications déclarées fiables par les administrateurs dans le contrôle d’accès restent utilisables jusqu’à la fin de l’autorisation. Désactivé par défaut.",
    },
    "identity.secondStep": {
      label: "Validation en deux étapes à la connexion",
      description: "Si obligatoire, utilisez le mot de passe de l’espace et un code d’application d’authentification, ou une clé d’accès. Configurez cette étape dès la prochaine connexion. Si facultative, chacun choisit, sauf exigence d’un groupe. Les membres utilisant le service de connexion de l’entreprise ne sont pas concernés.",
      options: { "required": "Obligatoire", "optional": "Facultatif" },
    },
    "identity.secondStepApplies": {
      label: "Appliquer la validation en deux étapes à ce groupe",
      description: "Activé par défaut. Comme dans Google Workspace, la désactivation dans un seul groupe dispense ses membres même si l’organisation exige cette étape. Les clés de sécurité imposées par un groupe restent obligatoires.",
    },
    "identity.secondStepFrom": {
      label: "Date d’obligation de la validation en deux étapes",
      description: "Date d’effet au format YYYY-MM-DD. Application immédiate si la date est absente ou incorrecte.",
    },
    "identity.secondStepEnrollmentDays": {
      label: "Jours accordés aux nouveaux membres pour activer la validation en deux étapes",
      description: "Jours après création du compte où la connexion sans deuxième étape ni clé de sécurité permet de les configurer. Comme dans Google Workspace, 0 par défaut, sans délai.",
    },
    "identity.securityKey": {
      label: "Clé de sécurité à la connexion",
      description: "Si obligatoire, exige une clé d’accès non sauvegardable et non synchronisable. Un mot de passe, un code ou une clé synchronisée ne suffit pas. Réglable par groupe. Les membres utilisant le service de connexion de l’entreprise ne sont pas concernés.",
      options: { "required": "Obligatoire", "optional": "Facultatif" },
    },
    "identity.passwordMinLength": {
      label: "Longueur minimale du mot de passe",
      description: "Nombre minimal de caractères des mots de passe de l’espace de l’organisation. Par défaut 8, comme dans Google Workspace, réglable jusqu’à 100.",
    },
    "identity.passwordMaxLength": {
      label: "Longueur maximale du mot de passe",
      description: "Nombre maximal de caractères des mots de passe de l’espace de l’organisation. Par défaut 128.",
    },
    "identity.passwordStrong": {
      label: "Exiger des mots de passe robustes",
      description: "Activé par défaut comme dans Google Workspace. Refuse les mots de passe courants, simples ou formés du nom ou de l’adresse e-mail du membre, quelle que soit leur longueur.",
    },
    "identity.passwordReuse": {
      label: "Autoriser la réutilisation des mots de passe",
      description: "Désactivé par défaut. Dans ce cas, le nouveau mot de passe doit différer du mot de passe actuel et de ceux de l’historique.",
    },
    "identity.passwordHistory": {
      label: "Mots de passe mémorisés",
      description: "Si la réutilisation est interdite, nombre de mots de passe exclus, actuel compris (1 à 24). Google ne publiant aucune valeur par défaut, celle de Microsoft est retenue (24).",
    },
    "identity.passwordExpiryDays": {
      label: "Validité du mot de passe en jours",
      description: "Jours depuis la définition du mot de passe avant d’imposer son changement à la prochaine connexion. Comme dans Google Workspace, 0 par défaut, sans expiration.",
    },
    "identity.passwordEnforceNextSignIn": {
      label: "Appliquer la règle de mot de passe à la prochaine connexion",
      description: "Si activé, les membres dont le mot de passe n’a pas la longueur requise doivent le changer à la prochaine connexion. Sinon, la règle vaut pour le prochain mot de passe choisi.",
    },
    "identity.requireEncryptedConnections": {
      label: "Exiger des connexions chiffrées (HTTPS)",
      description: "Refuse les connexions et appels API sans TLS en précisant la raison. X-Forwarded-Proto n’est pris en compte que si l’adresse du proxy inverse figure dans WORKSPACE_TRUSTED_PROXIES.",
    },
    "identity.browserRevokeSignInMinutes": {
      label: "Délai de reconnexion pour révoquer un navigateur (minutes)",
      description: "Minutes après connexion pendant lesquelles il est possible de révoquer l’accès d’un autre navigateur. Au-delà, reconnectez-vous d’abord.",
    },
  },
  "de-DE": {
    "identity.defaultAvatarStyle": {
      label: "Standardavatar für Mitglieder",
      description: "Wählen Sie den Avatar für Mitglieder ohne Profilbild aus.",
      options: { "portraits": "3D-Porträts", "initials": "Initialen" },
    },
    "identity.administratorLinkHours": {
      label: "Gültigkeit des vom Administrator erstellten Wiederherstellungslinks",
      description: "Gültigkeit des vom Administrator ausgestellten einmaligen Wiederherstellungslinks in Stunden.",
    },
    "identity.credentialAttempts": {
      label: "Fehlversuche bis zur Anmeldeverzögerung für ein Konto",
      description: "Anzahl aufeinanderfolgender falscher Passwörter, Codes oder Dienstkonto-Zugangsdaten bis zur vorübergehenden Sperre. Pro Adresse gilt der zehnfache Wert.",
    },
    "identity.credentialLockoutSeconds": {
      label: "Erste Wartezeit nach zu vielen Fehlversuchen",
      description: "Sperrdauer in Sekunden nach zu vielen falschen Passwörtern, Codes oder Dienstkonto-Zugangsdaten. Jeder weitere Fehlversuch verdoppelt sie auf bis zu 15 Minuten.",
    },
    "identity.credentialOverlapHours": {
      label: "Übergangszeit beim Wechsel der Dienstkonto-Zugangsdaten",
      description: "Wie viele Stunden alte Zugangsdaten nach Ausgabe neuer Daten höchstens gelten. Beim Wechsel lässt sich die Frist nur verkürzen. 0 macht sie sofort ungültig.",
    },
    "identity.desktopAccess": {
      label: "Mitgliedern erlauben, die Desktop-App zu nutzen",
      description: "Ist die Option aktiv, können im Web angemeldete Mitglieder die Desktop-App auf ihrem Computer verbinden, die dann eine Sitzung in ihrem Namen erhält. Ist sie aus, kann kein Computer verbunden werden und bereits verbundene Apps funktionieren ab der nächsten Anfrage nicht mehr.",
    },
    "identity.memberCanEditAvatar": {
      label: "Mitgliedern erlauben, ihr Profilbild zu ändern",
      description: "Mitglieder können ein vorhandenes Porträt wählen, ein Foto (PNG, JPEG, GIF oder WebP) hochladen oder den Organisationsstandard wiederherstellen.",
    },
    "identity.memberCanEditName": {
      label: "Mitgliedern erlauben, ihren Anzeigenamen zu ändern",
      description: "Erlaubt Namensänderungen im Profil. Bei aktivem SSO oder aktiver SCIM-Bereitstellung bleiben Namen zentral verwaltet, bis ein Administrator Änderungen ausdrücklich erlaubt.",
    },
    "identity.ownSignIn": {
      label: "Anmeldung mit Arbeitsbereichspasswort oder Passkey erlauben",
      description: "Ist die Option aus, müssen verknüpfte Konten den Anmeldedienst des Unternehmens nutzen. Passwort und Passkey des Arbeitsbereichs werden mit Begründung abgelehnt. Andere Konten sind nicht betroffen.",
    },
    "identity.providerBinding": {
      label: "Konten mit dem Anmeldedienst des Unternehmens verknüpfen",
      description: "Bei address wird bei der ersten Firmenanmeldung mit passender bestätigter E-Mail-Adresse das bestehende Mitgliedskonto mit Dateien und Mitgliedschaften genutzt. Bei off entsteht ein neues, unverknüpftes Konto.",
      options: { "off": "Nicht verknüpfen", "address": "Über bestätigte E-Mail-Adresse verknüpfen" },
    },
    "identity.recoveryLinkMinutes": {
      label: "Gültigkeit des Wiederherstellungslinks per E-Mail",
      description: "Gültigkeit des per E-Mail gesendeten Einmallinks zur Kontowiederherstellung in Minuten.",
    },
    "identity.scim.ownsDepartmentTree": {
      label: "Abteilungsstruktur mit SCIM verwalten",
      description: "Mit aktivem SCIM 2.0-Bereitstellungstoken verwaltet die eingehende SCIM-Synchronisierung den Abteilungsbaum. Administratoren können Abteilungen dann nicht manuell erstellen, bearbeiten, verschieben oder archivieren.",
    },
    "identity.platform.deliveryRetentionDays": {
      label: "Aufbewahrungsdauer von Chatzustellungen in Tagen",
      description: "Wie lange signierte Chatzustellungen und ihre Erwähnungstexte für diese Organisation gespeichert bleiben.",
    },
    "identity.platform.linkLifetimeMinutes": {
      label: "Gültigkeit des Chat-Kontolinks in Minuten",
      description: "Gültigkeit der einmaligen Bestätigungsadresse für den Absender. Standardmäßig 10 Minuten gemäß RFC 6749 Abschnitt 4.1.2.",
    },
    "identity.platform.taskInputHours": {
      label: "Wartezeit auf Antworten bei Chataufgaben in Stunden",
      description: "So lange wartet eine per Chat-Erwähnung gestartete Aufgabe von Workspace Agent auf die Antwort der Person, bevor sie endet. Standard 24 Stunden wie in Chat (automation.mentionInputHours). Google Chat-Apps veröffentlichen dazu keinen Wert.",
    },
    "identity.grantDefault": {
      label: "Standarddauer einer Berechtigung",
      description: "Vorausgewählte Dauer für Zugriff auf eine Ressource.",
      options: { "once": "Einmal", "P1D": "1 Tag", "P7D": "7 Tage", "P30D": "30 Tage", "P90D": "90 Tage", "until_revoked": "Bis zum Widerruf" },
    },
    "identity.grantMaximum": {
      label: "Maximale Dauer befristeter Berechtigungen",
      description: "Längste auswählbare Befristung.",
      options: { "once": "Einmal", "P1D": "1 Tag", "P7D": "7 Tage", "P30D": "30 Tage", "P90D": "90 Tage" },
    },
    "identity.grantUntilRevoked": {
      label: "Berechtigungen bis zum Widerruf zulassen",
      description: "Unbefristete Berechtigungen anbieten.",
    },
    "identity.grantAppRules": {
      label: "Berechtigungsdauer pro App",
      description: "Pro App ID, Standarddauer, maximale Befristung und Zulässigkeit von Berechtigungen bis zum Widerruf angeben.",
    },
    "identity.terminalTrustDefault": {
      label: "Standarddauer des Vertrauens in ein Terminal",
      description: "Vorgeschlagene Vertrauensdauer für das Terminal der Programmanmeldung (PT1H, PT8H, P1D, P7D). Währenddessen entfallen Rückfragen. Verbotene Aktionen bleiben gesperrt.",
      options: { "PT1H": "1 Stunde", "PT8H": "8 Stunden", "P1D": "1 Tag", "P7D": "7 Tage" },
    },
    "identity.terminalTrustMaximum": {
      label: "Maximale Vertrauensdauer für Terminals",
      description: "Höchstdauer ab Vertrauensbeginn (PT1H, PT8H, P1D, P7D). Eine Kürzung begrenzt auch den Standard und ab dem nächsten Aufruf bestehende Zusagen. off verhindert neue und beendet alle bestehenden Zusagen.",
      options: { "PT1H": "1 Stunde", "PT8H": "8 Stunden", "P1D": "1 Tag", "P7D": "7 Tage", "off": "Aus" },
    },
    "identity.appAccess": {
      label: "Zulässige Apps",
      description: "Mit any können Nutzer jeder nicht gesperrten App Kontozugriff geben. trusted erlaubt nur von der Administration als vertrauenswürdig eingestufte Apps.",
      options: { "any": "Alle nicht gesperrten Apps", "trusted": "Nur vertrauenswürdige Apps" },
    },
    "identity.taskCredentialMaxSeconds": {
      label: "Maximale Gültigkeit der Zugangsdaten für Erwähnungsaufgaben",
      description: "Höchstdauer in Sekunden vom Austausch bis zum Ablauf, begrenzt auf die einstündige Gültigkeit des Zugriffstokens.",
    },
    "identity.signingKeyRotationDays": {
      label: "Wechselintervall für Signaturschlüssel von ID-Tokens (Tage)",
      description: "Tage, an denen ein Schlüssel ID-Tokens signiert. Der neue wird eine Stunde im Voraus veröffentlicht. Der alte bleibt zur Prüfung signierter Tokens verfügbar.",
    },
    "identity.sessionMaxHours": {
      label: "Maximale Sitzungsdauer",
      description: "Stunden bis zur erneuten Anmeldung in dieser Organisation. Bei Google Workspace sind 14 Tage (336 Stunden) voreingestellt.",
    },
    "identity.appSessionMaxHours": {
      label: "Stunden bis zur erneuten Anmeldung verbundener Apps",
      description: "Apps aus identity.appSessionScope müssen sich nach Ablauf neu anmelden, um Tokens zu nutzen oder zu erneuern. Berechtigungen bleiben erhalten. Google Cloud sieht 16 Stunden vor. Dienstkonten mit eigenen Zugangsdaten sind ausgenommen.",
    },
    "identity.appSessionScope": {
      label: "Apps mit regelmäßiger Neuanmeldung",
      description: "Bei administration gilt die Frist wie bei Konsole und Tools von Google Cloud nur für Apps mit Verwaltungsrechten. Sonst gilt die Websitzung. Bei all gilt sie für alle Apps, auch vertrauenswürdige Terminals ohne Verlängerung.",
      options: { "administration": "Apps mit Verwaltungsrechten", "all": "Alle Apps" },
    },
    "identity.appSessionTrustedExempt": {
      label: "Vertrauenswürdige Apps von der Neuanmeldung ausnehmen",
      description: "Wie bei Google Cloud bleiben von Administratoren in der App-Zugriffssteuerung als vertrauenswürdig markierte Apps bis zum Ende der Berechtigung nutzbar. Standardmäßig aus.",
    },
    "identity.secondStep": {
      label: "Bestätigung in zwei Schritten bei der Anmeldung",
      description: "Bei Pflicht gelten Arbeitsbereichspasswort plus Code aus der Authenticator-App oder ein Passkey. Fehlende Einrichtung ist bei der nächsten Anmeldung nachzuholen. Sonst entscheidet jede Person, sofern keine Gruppe die Prüfung verlangt. Mitglieder, die den Anmeldedienst des Unternehmens nutzen, sind ausgenommen.",
      options: { "required": "Erforderlich", "optional": "Optional" },
    },
    "identity.secondStepApplies": {
      label: "Bestätigung in zwei Schritten für diese Gruppe",
      description: "Standardmäßig ein. Wie bei Google Workspace befreit die Deaktivierung in einer Gruppe deren Mitglieder auch bei Organisationspflicht. Von Gruppen vorgeschriebene Sicherheitsschlüssel bleiben erforderlich.",
    },
    "identity.secondStepFrom": {
      label: "Bestätigung in zwei Schritten erforderlich ab",
      description: "Startdatum im Format YYYY-MM-DD. Bei fehlendem oder ungültigem Datum gilt die Pflicht sofort.",
    },
    "identity.secondStepEnrollmentDays": {
      label: "Einrichtungsfrist für neue Mitglieder in Tagen",
      description: "Tage ab Kontoerstellung, an denen zur Einrichtung eine Anmeldung ohne zweiten Schritt oder Sicherheitsschlüssel möglich ist. Wie bei Google Workspace standardmäßig 0, keine Frist.",
    },
    "identity.securityKey": {
      label: "Sicherheitsschlüssel bei der Anmeldung",
      description: "Bei Pflicht muss der Passkey von Sicherung und Synchronisierung ausgeschlossen sein. Passwort, Code oder synchronisierter Passkey reichen nicht aus. Pro Gruppe einstellbar. Mitglieder, die den Anmeldedienst des Unternehmens nutzen, sind ausgenommen.",
      options: { "required": "Erforderlich", "optional": "Optional" },
    },
    "identity.passwordMinLength": {
      label: "Mindestlänge des Passworts",
      description: "Mindestzeichenzahl für Arbeitsbereichspasswörter dieser Organisation. Wie bei Google Workspace standardmäßig 8, einstellbar bis 100.",
    },
    "identity.passwordMaxLength": {
      label: "Maximallänge des Passworts",
      description: "Höchstzahl der Zeichen für Arbeitsbereichspasswörter dieser Organisation. Standardmäßig 128.",
    },
    "identity.passwordStrong": {
      label: "Starke Passwörter erzwingen",
      description: "Wie bei Google Workspace standardmäßig ein. Gängige oder einfache Passwörter und solche aus Namen oder E-Mail-Adresse des Mitglieds werden unabhängig von der Länge abgelehnt.",
    },
    "identity.passwordReuse": {
      label: "Wiederverwendung von Passwörtern erlauben",
      description: "Standardmäßig aus. Dann darf das neue Passwort weder dem aktuellen noch einem im Verlauf gespeicherten entsprechen.",
    },
    "identity.passwordHistory": {
      label: "Gespeicherte Passwörter",
      description: "Bei verbotener Wiederverwendung gesperrte Passwörter einschließlich des aktuellen (1 bis 24). Da Google keinen Standard nennt, gilt der von Microsoft (24).",
    },
    "identity.passwordExpiryDays": {
      label: "Passwortgültigkeit in Tagen",
      description: "Tage ab Festlegung bis zum Pflichtwechsel bei der nächsten Anmeldung. Wie bei Google Workspace standardmäßig 0, kein Ablauf.",
    },
    "identity.passwordEnforceNextSignIn": {
      label: "Passwortrichtlinie bei nächster Anmeldung durchsetzen",
      description: "Ist die Option ein, müssen Mitglieder Passwörter unzulässiger Länge bei der nächsten Anmeldung ändern. Sonst gilt die Richtlinie beim nächsten Festlegen eines Passworts.",
    },
    "identity.requireEncryptedConnections": {
      label: "Verschlüsselte Verbindungen (HTTPS) verlangen",
      description: "Lehnt Anmeldungen und API-Aufrufe ohne TLS mit Begründung ab. X-Forwarded-Proto gilt nur, wenn die Adresse des Reverse-Proxys in WORKSPACE_TRUSTED_PROXIES steht.",
    },
    "identity.browserRevokeSignInMinutes": {
      label: "Frist zur Neuanmeldung beim Entzug des Browserzugriffs (Minuten)",
      description: "Minuten nach der Anmeldung, in denen sich einem anderen Browser der Zugriff entziehen lässt. Danach ist zuerst eine erneute Anmeldung nötig.",
    },
  },
  "es-ES": {
    "identity.defaultAvatarStyle": {
      label: "Avatar predeterminado de los miembros",
      description: "Elige el avatar de los miembros sin foto de perfil.",
      options: { "portraits": "Retratos 3D", "initials": "Iniciales del nombre" },
    },
    "identity.administratorLinkHours": {
      label: "Vigencia del enlace de recuperación del administrador",
      description: "Horas de validez del enlace de recuperación de un solo uso emitido por un administrador.",
    },
    "identity.credentialAttempts": {
      label: "Intentos fallidos antes de limitar el acceso a la cuenta",
      description: "Número de contraseñas, códigos o credenciales de cuenta de servicio incorrectos seguidos antes del bloqueo temporal. El límite por dirección es diez veces mayor.",
    },
    "identity.credentialLockoutSeconds": {
      label: "Espera inicial tras demasiados intentos fallidos",
      description: "Segundos de bloqueo tras demasiados errores de contraseña, código o credencial de cuenta de servicio. Cada fallo posterior duplica la espera hasta 15 minutos.",
    },
    "identity.credentialOverlapHours": {
      label: "Solapamiento al rotar las credenciales de una cuenta de servicio",
      description: "Horas máximas de validez de las credenciales anteriores tras emitir las nuevas. Cada rotación solo puede acortar el plazo. Con 0 caducan de inmediato.",
    },
    "identity.desktopAccess": {
      label: "Permitir a los miembros usar la aplicación de escritorio",
      description: "Si se activa, quien haya iniciado sesión en la web puede conectar la aplicación de su ordenador, que obtiene una sesión de esa persona. Si se desactiva, no se puede conectar ningún ordenador y las aplicaciones ya conectadas dejan de funcionar en su siguiente solicitud.",
    },
    "identity.memberCanEditAvatar": {
      label: "Permitir a los miembros cambiar su foto de perfil",
      description: "Los miembros pueden elegir un retrato integrado, subir una foto (PNG, JPEG, GIF o WebP) o restaurar la imagen predeterminada de la organización.",
    },
    "identity.memberCanEditName": {
      label: "Permitir a los miembros editar su nombre visible",
      description: "Controla si se puede cambiar el nombre en el perfil. Con SSO o aprovisionamiento SCIM activo, se gestiona de forma centralizada salvo permiso expreso del administrador.",
    },
    "identity.ownSignIn": {
      label: "Permitir el acceso con contraseña o llave de acceso del espacio de trabajo",
      description: "Si se desactiva, las cuentas vinculadas al servicio de acceso de la empresa solo pueden entrar por él. Se explica el rechazo de la contraseña o llave del espacio. Las demás cuentas no cambian.",
    },
    "identity.providerBinding": {
      label: "Vincular cuentas al servicio de acceso de la empresa",
      description: "Con address, si el correo verificado coincide al acceder por primera vez desde la empresa, se usa la cuenta del miembro con sus archivos y pertenencias. Con off se crea una cuenta sin vincularla.",
      options: { "off": "No vincular", "address": "Vincular por correo verificado" },
    },
    "identity.recoveryLinkMinutes": {
      label: "Vigencia del enlace de recuperación por correo",
      description: "Minutos de validez del enlace de un solo uso enviado por correo para recuperar la cuenta.",
    },
    "identity.scim.ownsDepartmentTree": {
      label: "SCIM gestiona el árbol de departamentos",
      description: "Al activarlo con un token de aprovisionamiento SCIM 2.0 activo, la sincronización entrante SCIM controla el árbol de departamentos. Los administradores no pueden crearlos, editarlos, moverlos ni archivarlos manualmente.",
    },
    "identity.platform.deliveryRetentionDays": {
      label: "Días de conservación de entregas de chat",
      description: "Cuánto tiempo se guardan las entregas firmadas del chat y el texto de sus menciones para esta organización.",
    },
    "identity.platform.linkLifetimeMinutes": {
      label: "Validez del enlace para vincular el chat (minutos)",
      description: "Validez del enlace de confirmación de un solo uso de quien escribe. Por defecto 10 minutos según RFC 6749, sección 4.1.2.",
    },
    "identity.platform.taskInputHours": {
      label: "Horas de espera de respuesta de una tarea de chat",
      description: "Tiempo que una tarea de Workspace Agent iniciada por una mención en un chat espera la respuesta del usuario antes de detenerse. Por defecto 24 horas como en Chat (automation.mentionInputHours). Las apps de Google Chat no publican este dato.",
    },
    "identity.grantDefault": {
      label: "Duración predeterminada del permiso",
      description: "Duración preseleccionada al dar acceso a un recurso.",
      options: { "once": "Una vez", "P1D": "1 día", "P7D": "7 días", "P30D": "30 días", "P90D": "90 días", "until_revoked": "Hasta que se revoque" },
    },
    "identity.grantMaximum": {
      label: "Duración máxima de un permiso temporal",
      description: "Plazo limitado más largo que se puede elegir.",
      options: { "once": "Una vez", "P1D": "1 día", "P7D": "7 días", "P30D": "30 días", "P90D": "90 días" },
    },
    "identity.grantUntilRevoked": {
      label: "Permitir permisos hasta su revocación",
      description: "Ofrecer permisos sin límite de tiempo.",
    },
    "identity.grantAppRules": {
      label: "Duración de permisos por aplicación",
      description: "Para cada aplicación, indica el ID, la duración predeterminada, el plazo máximo y si se permite el acceso hasta revocarlo.",
    },
    "identity.terminalTrustDefault": {
      label: "Duración predeterminada de confianza en un terminal",
      description: "Plazo inicial de confianza en el terminal desde el que se inicia sesión en un programa (PT1H, PT8H, P1D, P7D). Se omiten las confirmaciones, pero se mantienen las prohibiciones.",
      options: { "PT1H": "1 hora", "PT8H": "8 horas", "P1D": "1 día", "P7D": "7 días" },
    },
    "identity.terminalTrustMaximum": {
      label: "Confianza máxima en un terminal",
      description: "Máximo desde que se confía en el terminal (PT1H, PT8H, P1D, P7D). Reducirlo acorta también el valor predeterminado y las autorizaciones vigentes desde la próxima llamada. off impide nuevas autorizaciones y cancela todas las existentes.",
      options: { "PT1H": "1 hora", "PT8H": "8 horas", "P1D": "1 día", "P7D": "7 días", "off": "Desactivado" },
    },
    "identity.appAccess": {
      label: "Aplicaciones permitidas",
      description: "any permite dar acceso a la cuenta a cualquier app no bloqueada por los administradores. trusted lo limita a las que consideran de confianza.",
      options: { "any": "Todas las aplicaciones no bloqueadas", "trusted": "Solo aplicaciones de confianza" },
    },
    "identity.taskCredentialMaxSeconds": {
      label: "Vigencia máxima de la credencial de una tarea por mención",
      description: "Máximo de segundos desde el intercambio hasta la caducidad, sin superar la hora de validez del token de acceso.",
    },
    "identity.signingKeyRotationDays": {
      label: "Rotación de la clave de firma de tokens de ID (días)",
      description: "Días que se firman tokens de ID con una clave. La nueva se publica una hora antes y la anterior sigue publicada para verificar los tokens ya firmados.",
    },
    "identity.sessionMaxHours": {
      label: "Duración máxima de la sesión",
      description: "Horas hasta tener que volver a acceder a esta organización. El valor predeterminado de Google Workspace es de 14 días (336 horas).",
    },
    "identity.appSessionMaxHours": {
      label: "Horas hasta volver a iniciar sesión en apps vinculadas",
      description: "Al vencer el plazo, las apps de identity.appSessionScope deben volver a iniciar sesión para usar o renovar tokens. Conservan los permisos. Google Cloud usa 16 horas de forma predeterminada. Se excluyen las cuentas de servicio con credenciales propias.",
    },
    "identity.appSessionScope": {
      label: "Apps que requieren volver a iniciar sesión periódicamente",
      description: "Con administration solo se incluyen apps con permisos de administración, como la consola y herramientas de Google Cloud. Las demás siguen la sesión web. Con all se incluyen todas, sin prórroga para terminales de confianza.",
      options: { "administration": "Apps con permisos de administración", "all": "Todas las apps" },
    },
    "identity.appSessionTrustedExempt": {
      label: "Eximir a las apps de confianza de volver a iniciar sesión",
      description: "Como en Google Cloud, las apps marcadas como fiables por los administradores en el control de acceso se usan hasta que termina la autorización. Desactivado de forma predeterminada.",
    },
    "identity.secondStep": {
      label: "Verificación en dos pasos al iniciar sesión",
      description: "Si es obligatoria, se requiere contraseña del espacio y código de la app de autenticación, o una llave de acceso. Debe configurarse al iniciar sesión de nuevo. Si es opcional, cada persona decide salvo que un grupo la exija. No afecta a quienes usan el servicio de acceso de la empresa.",
      options: { "required": "Obligatorio", "optional": "Opcional" },
    },
    "identity.secondStepApplies": {
      label: "Aplicar la verificación en dos pasos a este grupo",
      description: "Activada de forma predeterminada. Como en Google Workspace, desactivarla en un solo grupo exime a sus miembros aunque la organización la exija. Las llaves de seguridad exigidas por grupos siguen siendo obligatorias.",
    },
    "identity.secondStepFrom": {
      label: "Fecha de inicio de la verificación obligatoria en dos pasos",
      description: "Fecha de inicio en formato YYYY-MM-DD. Si falta o no es válida, se aplica de inmediato.",
    },
    "identity.secondStepEnrollmentDays": {
      label: "Días para que los nuevos miembros configuren la verificación en dos pasos",
      description: "Días tras crear la cuenta para acceder sin segundo paso ni llave de seguridad y configurarlos. Como en Google Workspace, el valor predeterminado es 0, sin prórroga.",
    },
    "identity.securityKey": {
      label: "Llave de seguridad al iniciar sesión",
      description: "Si se exige, la llave de acceso no debe admitir copias de seguridad ni sincronización. No basta con contraseñas, códigos ni llaves sincronizadas. Configurable por grupo. No afecta a quienes usan el servicio de acceso de la empresa.",
      options: { "required": "Obligatorio", "optional": "Opcional" },
    },
    "identity.passwordMinLength": {
      label: "Longitud mínima de la contraseña",
      description: "Mínimo de caracteres de las contraseñas del espacio de la organización. Por defecto 8, como en Google Workspace, configurable hasta 100.",
    },
    "identity.passwordMaxLength": {
      label: "Longitud máxima de la contraseña",
      description: "Máximo de caracteres de las contraseñas del espacio de la organización. Por defecto 128.",
    },
    "identity.passwordStrong": {
      label: "Exigir contraseñas seguras",
      description: "Activado por defecto como en Google Workspace. Rechaza contraseñas comunes, simples o formadas por el nombre o correo del miembro, sin importar la longitud.",
    },
    "identity.passwordReuse": {
      label: "Permitir reutilizar contraseñas",
      description: "Desactivado por defecto. En ese caso, la nueva contraseña no puede coincidir con la actual ni con las del historial.",
    },
    "identity.passwordHistory": {
      label: "Contraseñas recordadas",
      description: "Si no se permite reutilizar, número de contraseñas excluidas, incluida la actual (1 a 24). Google no publica un valor predeterminado, así que se usa el de Microsoft (24).",
    },
    "identity.passwordExpiryDays": {
      label: "Días de validez de la contraseña",
      description: "Días desde el último cambio hasta exigir otro al volver a iniciar sesión. Como en Google Workspace, el valor predeterminado es 0, sin caducidad.",
    },
    "identity.passwordEnforceNextSignIn": {
      label: "Aplicar la política de contraseñas en el siguiente inicio de sesión",
      description: "Si se activa, quien tenga una contraseña de longitud no válida deberá cambiarla al volver a iniciar sesión. Si no, se aplica a la próxima contraseña que elija.",
    },
    "identity.requireEncryptedConnections": {
      label: "Exigir conexiones cifradas (HTTPS)",
      description: "Rechaza accesos y llamadas API sin TLS e indica el motivo. Solo se acepta X-Forwarded-Proto si la dirección del proxy inverso figura en WORKSPACE_TRUSTED_PROXIES.",
    },
    "identity.browserRevokeSignInMinutes": {
      label: "Plazo para volver a iniciar sesión antes de revocar un navegador (minutos)",
      description: "Minutos tras iniciar sesión para revocar el acceso de otro navegador. Después hay que volver a iniciar sesión primero.",
    },
  },
  "ca-ES": {
    "identity.defaultAvatarStyle": {
      label: "Avatar predeterminat dels membres",
      description: "Tria l’avatar dels membres sense foto de perfil.",
      options: { "portraits": "Retrats 3D", "initials": "Inicials del nom" },
    },
    "identity.administratorLinkHours": {
      label: "Vigència de l’enllaç de recuperació de l’administrador",
      description: "Hores de validesa de l’enllaç de recuperació d’un sol ús emès per un administrador.",
    },
    "identity.credentialAttempts": {
      label: "Intents fallits abans de limitar l’accés al compte",
      description: "Nombre d’errors consecutius de contrasenya, codi o credencials de compte de servei abans del bloqueig temporal. El límit per adreça és deu vegades més alt.",
    },
    "identity.credentialLockoutSeconds": {
      label: "Espera inicial després de massa intents fallits",
      description: "Segons de bloqueig després de massa errors de contrasenya, codi o credencial de compte de servei. Cada nou error duplica l’espera fins a 15 minuts.",
    },
    "identity.credentialOverlapHours": {
      label: "Solapament en renovar les credencials d’un compte de servei",
      description: "Hores màximes de validesa de les credencials anteriors un cop emeses les noves. Cada renovació només pot reduir el termini. Amb 0 caduquen de seguida.",
    },
    "identity.desktopAccess": {
      label: "Permet als membres utilitzar l’aplicació d’escriptori",
      description: "Si s’activa, qui hagi iniciat la sessió al web pot connectar l’aplicació del seu ordinador, que obté una sessió d’aquesta persona. Si es desactiva, no es pot connectar cap ordinador i les aplicacions ja connectades deixen de funcionar a la sol·licitud següent.",
    },
    "identity.memberCanEditAvatar": {
      label: "Permet als membres canviar la foto de perfil",
      description: "Els membres poden triar un retrat integrat, pujar una foto (PNG, JPEG, GIF o WebP) o restaurar la imatge predeterminada de l’organització.",
    },
    "identity.memberCanEditName": {
      label: "Permet als membres editar el nom visible",
      description: "Controla si es pot canviar el nom al perfil. Amb SSO o aprovisionament SCIM actiu, es gestiona de manera centralitzada tret que l’administrador ho permeti expressament.",
    },
    "identity.ownSignIn": {
      label: "Permet iniciar la sessió amb la contrasenya o la clau d’accés de l’espai de treball",
      description: "Si es desactiva, els comptes vinculats al servei d’accés de l’empresa només hi poden entrar per aquest servei. S’explica per què es rebutgen la contrasenya i la clau de l’espai. La resta de comptes no canvien.",
    },
    "identity.providerBinding": {
      label: "Vincula els comptes al servei d’accés de l’empresa",
      description: "Amb address, si el correu verificat coincideix en el primer accés des de l’empresa, s’utilitza el compte del membre amb els fitxers i les pertinences. Amb off es crea un compte sense vincular.",
      options: { "off": "No vinculis", "address": "Vincula per correu verificat" },
    },
    "identity.recoveryLinkMinutes": {
      label: "Vigència de l’enllaç de recuperació per correu",
      description: "Minuts de validesa de l’enllaç d’un sol ús enviat per correu per recuperar el compte.",
    },
    "identity.scim.ownsDepartmentTree": {
      label: "SCIM gestiona l’arbre de departaments",
      description: "En activar-ho amb un testimoni d’aprovisionament SCIM 2.0 actiu, la sincronització entrant SCIM controla l’arbre de departaments. Els administradors no poden crear-los, editar-los, moure’ls ni arxivar-los manualment.",
    },
    "identity.platform.deliveryRetentionDays": {
      label: "Dies de conservació dels lliuraments de xat",
      description: "Quant de temps es desen els lliuraments signats del xat i el text de les mencions d’aquesta organització.",
    },
    "identity.platform.linkLifetimeMinutes": {
      label: "Validesa de l’enllaç per vincular el xat (minuts)",
      description: "Validesa de l’enllaç de confirmació d’un sol ús de qui escriu. Per defecte 10 minuts segons RFC 6749, secció 4.1.2.",
    },
    "identity.platform.taskInputHours": {
      label: "Hores d’espera de resposta d’una tasca de xat",
      description: "Temps que una tasca de Workspace Agent iniciada per una menció en un xat espera la resposta abans d’aturar-se. Per defecte 24 hores com a Chat (automation.mentionInputHours). Les aplicacions de Google Chat no publiquen aquesta dada.",
    },
    "identity.grantDefault": {
      label: "Durada predeterminada del permís",
      description: "Durada preseleccionada en donar accés a un recurs.",
      options: { "once": "Una vegada", "P1D": "1 dia", "P7D": "7 dies", "P30D": "30 dies", "P90D": "90 dies", "until_revoked": "Fins que es revoqui" },
    },
    "identity.grantMaximum": {
      label: "Durada màxima d’un permís temporal",
      description: "Termini limitat més llarg que es pot triar.",
      options: { "once": "Una vegada", "P1D": "1 dia", "P7D": "7 dies", "P30D": "30 dies", "P90D": "90 dies" },
    },
    "identity.grantUntilRevoked": {
      label: "Permet permisos fins que es revoquin",
      description: "Ofereix permisos sense límit de temps.",
    },
    "identity.grantAppRules": {
      label: "Durada dels permisos per aplicació",
      description: "Per a cada aplicació, indica l’ID, la durada per defecte, el termini màxim i si es permet l’accés fins a la revocació.",
    },
    "identity.terminalTrustDefault": {
      label: "Durada predeterminada de confiança en un terminal",
      description: "Termini inicial de confiança en el terminal des d’on s’inicia sessió en un programa (PT1H, PT8H, P1D, P7D). S’ometen les confirmacions, però es mantenen les prohibicions.",
      options: { "PT1H": "1 hora", "PT8H": "8 hores", "P1D": "1 dia", "P7D": "7 dies" },
    },
    "identity.terminalTrustMaximum": {
      label: "Durada màxima de confiança en un terminal",
      description: "Màxim des que es confia en el terminal (PT1H, PT8H, P1D, P7D). Reduir-lo escurça també el valor per defecte i les autoritzacions vigents a partir de la propera crida. off les anul·la totes i n’impedeix de noves.",
      options: { "PT1H": "1 hora", "PT8H": "8 hores", "P1D": "1 dia", "P7D": "7 dies", "off": "Desactivat" },
    },
    "identity.appAccess": {
      label: "Aplicacions permeses",
      description: "any permet donar accés al compte a qualsevol aplicació no blocada pels administradors. trusted ho limita a les de confiança.",
      options: { "any": "Totes les aplicacions no blocades", "trusted": "Només aplicacions de confiança" },
    },
    "identity.taskCredentialMaxSeconds": {
      label: "Vigència màxima de la credencial d’una tasca per menció",
      description: "Màxim de segons des del bescanvi fins que caduca, sense superar l’hora de validesa del testimoni d’accés.",
    },
    "identity.signingKeyRotationDays": {
      label: "Rotació de la clau de signatura dels testimonis d’ID (dies)",
      description: "Dies que es firmen testimonis d’ID amb una clau. La nova es publica una hora abans i l’anterior continua publicada per verificar els testimonis ja signats.",
    },
    "identity.sessionMaxHours": {
      label: "Durada màxima de la sessió",
      description: "Hores fins que cal tornar a iniciar la sessió a l’organització. El valor predeterminat de Google Workspace és de 14 dies (336 hores).",
    },
    "identity.appSessionMaxHours": {
      label: "Hores fins al nou inici de sessió de les aplicacions vinculades",
      description: "En vèncer el termini, les aplicacions d’identity.appSessionScope han de tornar a iniciar la sessió per usar o renovar testimonis. Conserven els permisos. Google Cloud estableix 16 hores per defecte. Se n’exclouen els comptes de servei amb credencials pròpies.",
    },
    "identity.appSessionScope": {
      label: "Aplicacions que requereixen iniciar la sessió periòdicament",
      description: "Amb administration només s’hi inclouen aplicacions amb permisos d’administració, com la consola i les eines de Google Cloud. Les altres segueixen la sessió web. Amb all s’hi inclouen totes, sense pròrroga per als terminals de confiança.",
      options: { "administration": "Aplicacions amb permisos d’administració", "all": "Totes les aplicacions" },
    },
    "identity.appSessionTrustedExempt": {
      label: "Eximeix les aplicacions de confiança de tornar a iniciar la sessió",
      description: "Com a Google Cloud, les aplicacions marcades com a fiables pels administradors al control d’accés es poden usar fins que acabi l’autorització. Desactivat per defecte.",
    },
    "identity.secondStep": {
      label: "Verificació en dos passos en iniciar la sessió",
      description: "Si és obligatòria, cal la contrasenya de l’espai i el codi de l’aplicació d’autenticació, o una clau d’accés. Cal configurar-la en tornar a iniciar la sessió. Si és opcional, cadascú decideix tret que un grup l’exigeixi. No afecta qui utilitza el servei d’accés de l’empresa.",
      options: { "required": "Obligatori", "optional": "Opcional" },
    },
    "identity.secondStepApplies": {
      label: "Aplica la verificació en dos passos a aquest grup",
      description: "Activada per defecte. Com a Google Workspace, desactivar-la en un sol grup n’eximeix els membres encara que l’organització l’exigeixi. Les claus de seguretat exigides pels grups continuen sent obligatòries.",
    },
    "identity.secondStepFrom": {
      label: "Data d’inici de la verificació obligatòria en dos passos",
      description: "Data d’inici en format YYYY-MM-DD. Si falta o no és vàlida, s’aplica immediatament.",
    },
    "identity.secondStepEnrollmentDays": {
      label: "Dies perquè els membres nous configurin la verificació en dos passos",
      description: "Dies després de crear el compte per accedir sense segon pas ni clau de seguretat i configurar-los. Com a Google Workspace, el valor per defecte és 0, sense pròrroga.",
    },
    "identity.securityKey": {
      label: "Clau de seguretat en iniciar la sessió",
      description: "Si s’exigeix, la clau d’accés no ha d’admetre còpies de seguretat ni sincronització. No n’hi ha prou amb contrasenyes, codis ni claus sincronitzades. Configurable per grup. No afecta qui utilitza el servei d’accés de l’empresa.",
      options: { "required": "Obligatori", "optional": "Opcional" },
    },
    "identity.passwordMinLength": {
      label: "Longitud mínima de la contrasenya",
      description: "Mínim de caràcters de les contrasenyes de l’espai de l’organització. Per defecte 8, com a Google Workspace, configurable fins a 100.",
    },
    "identity.passwordMaxLength": {
      label: "Longitud màxima de la contrasenya",
      description: "Màxim de caràcters de les contrasenyes de l’espai de l’organització. Per defecte 128.",
    },
    "identity.passwordStrong": {
      label: "Exigeix contrasenyes segures",
      description: "Activat per defecte com a Google Workspace. Rebutja contrasenyes habituals, simples o formades pel nom o el correu del membre, independentment de la longitud.",
    },
    "identity.passwordReuse": {
      label: "Permet reutilitzar contrasenyes",
      description: "Desactivat per defecte. En aquest cas, la contrasenya nova no pot coincidir amb l’actual ni amb les de l’historial.",
    },
    "identity.passwordHistory": {
      label: "Contrasenyes recordades",
      description: "Si no es permet reutilitzar, nombre de contrasenyes excloses, inclosa l’actual (1 a 24). Google no publica cap valor per defecte, per això s’utilitza el de Microsoft (24).",
    },
    "identity.passwordExpiryDays": {
      label: "Dies de validesa de la contrasenya",
      description: "Dies des de l’últim canvi fins que se n’exigeix un altre en tornar a iniciar la sessió. Com a Google Workspace, per defecte 0, sense caducitat.",
    },
    "identity.passwordEnforceNextSignIn": {
      label: "Aplica la política de contrasenyes al següent inici de sessió",
      description: "Si s’activa, qui tingui una contrasenya de longitud no vàlida l’haurà de canviar en tornar a iniciar la sessió. Si no, s’aplica a la pròxima contrasenya que triï.",
    },
    "identity.requireEncryptedConnections": {
      label: "Exigeix connexions xifrades (HTTPS)",
      description: "Rebutja accessos i crides API sense TLS i n’indica el motiu. Només s’accepta X-Forwarded-Proto si l’adreça del servidor intermediari invers figura a WORKSPACE_TRUSTED_PROXIES.",
    },
    "identity.browserRevokeSignInMinutes": {
      label: "Termini per tornar a iniciar la sessió abans de revocar un navegador (minuts)",
      description: "Minuts després d’iniciar la sessió per revocar l’accés d’un altre navegador. Passat aquest temps cal tornar a iniciar la sessió.",
    },
  },
  "it-IT": {
    "identity.defaultAvatarStyle": {
      label: "Avatar predefinito dei membri",
      description: "Scegli l’avatar dei membri senza foto del profilo.",
      options: { "portraits": "Ritratti 3D", "initials": "Iniziali del nome" },
    },
    "identity.administratorLinkHours": {
      label: "Validità del link di recupero dell’amministratore",
      description: "Ore di validità del link di recupero monouso emesso da un amministratore.",
    },
    "identity.credentialAttempts": {
      label: "Tentativi non riusciti prima di limitare l’accesso all’account",
      description: "Numero di errori consecutivi nella password, nel codice o nelle credenziali di un account di servizio prima del blocco temporaneo. Per indirizzo il limite è dieci volte tanto.",
    },
    "identity.credentialLockoutSeconds": {
      label: "Attesa iniziale dopo troppi tentativi falliti",
      description: "Secondi di blocco dopo troppi errori nella password, nel codice o nelle credenziali di un account di servizio. Ogni altro errore raddoppia l’attesa, fino a 15 minuti.",
    },
    "identity.credentialOverlapHours": {
      label: "Sovrapposizione delle credenziali dell’account di servizio",
      description: "Ore massime di validità delle vecchie credenziali dopo il rilascio delle nuove. A ogni rotazione si può solo ridurre il periodo. Con 0 scadono subito.",
    },
    "identity.desktopAccess": {
      label: "Consenti ai membri di usare l’app desktop",
      description: "Se attivata, chi ha effettuato l’accesso sul Web può collegare l’app desktop del proprio computer, che ottiene una sessione a suo nome. Se disattivata, non è possibile collegare computer e le app già collegate smettono di funzionare alla richiesta successiva.",
    },
    "identity.memberCanEditAvatar": {
      label: "Consenti ai membri di cambiare la foto del profilo",
      description: "I membri possono scegliere un ritratto integrato, caricare una foto (PNG, JPEG, GIF o WebP) o ripristinare l’immagine predefinita dell’organizzazione.",
    },
    "identity.memberCanEditName": {
      label: "Consenti ai membri di modificare il proprio nome visualizzato",
      description: "Consente di cambiare il nome nel profilo. Con SSO o provisioning SCIM attivo, i nomi restano gestiti centralmente salvo autorizzazione esplicita dell’amministratore.",
    },
    "identity.ownSignIn": {
      label: "Consenti l’accesso con password o passkey dell’area di lavoro",
      description: "Se disattivata, gli account collegati al servizio di accesso aziendale possono accedere solo tramite quel servizio. Il rifiuto di password e passkey dell’area viene motivato. Gli altri account non cambiano.",
    },
    "identity.providerBinding": {
      label: "Collega gli account al servizio di accesso aziendale",
      description: "Con address, al primo accesso aziendale un indirizzo verificato corrispondente dà accesso all’account del membro, con file e appartenenze. Con off si crea un account separato.",
      options: { "off": "Non collegare", "address": "Collega per indirizzo email verificato" },
    },
    "identity.recoveryLinkMinutes": {
      label: "Validità del link di recupero via email",
      description: "Minuti di validità del link monouso di recupero dell’account inviato via email.",
    },
    "identity.scim.ownsDepartmentTree": {
      label: "SCIM gestisce l’albero dei reparti",
      description: "Se attivo con un token di provisioning SCIM 2.0 valido, la sincronizzazione SCIM in ingresso gestisce la gerarchia dei reparti. Gli amministratori non possono crearli, modificarli, spostarli o archiviarli manualmente.",
    },
    "identity.platform.deliveryRetentionDays": {
      label: "Giorni di conservazione delle consegne chat",
      description: "Per quanto tempo conservare le consegne firmate della chat e il testo delle menzioni per questa organizzazione.",
    },
    "identity.platform.linkLifetimeMinutes": {
      label: "Validità del link di collegamento dell’account chat (minuti)",
      description: "Validità dell’indirizzo di conferma monouso di chi scrive. Di norma 10 minuti secondo RFC 6749, sezione 4.1.2.",
    },
    "identity.platform.taskInputHours": {
      label: "Ore di attesa della risposta per un’attività di chat",
      description: "Tempo di attesa della risposta prima di fermare un’attività di Workspace Agent avviata da una menzione su una piattaforma di chat. Di norma 24 ore come in Chat (automation.mentionInputHours). Le app Google Chat non pubblicano questo dato.",
    },
    "identity.grantDefault": {
      label: "Durata predefinita dell’autorizzazione",
      description: "Durata preselezionata quando si concede l’accesso a una risorsa.",
      options: { "once": "Una volta", "P1D": "1 giorno", "P7D": "7 giorni", "P30D": "30 giorni", "P90D": "90 giorni", "until_revoked": "Fino alla revoca" },
    },
    "identity.grantMaximum": {
      label: "Durata massima delle autorizzazioni temporanee",
      description: "Intervallo di tempo massimo selezionabile.",
      options: { "once": "Una volta", "P1D": "1 giorno", "P7D": "7 giorni", "P30D": "30 giorni", "P90D": "90 giorni" },
    },
    "identity.grantUntilRevoked": {
      label: "Consenti autorizzazioni fino alla revoca",
      description: "Offri autorizzazioni senza limiti di tempo.",
    },
    "identity.grantAppRules": {
      label: "Durata delle autorizzazioni per app",
      description: "Per ogni app specifica ID, durata predefinita, durata massima a termine e se consentire l’accesso fino alla revoca.",
    },
    "identity.terminalTrustDefault": {
      label: "Durata predefinita dell’attendibilità del terminale",
      description: "Durata proposta per considerare attendibile il terminale di accesso a un programma (PT1H, PT8H, P1D, P7D). Le conferme vengono omesse, i divieti rimangono validi.",
      options: { "PT1H": "1 ora", "PT8H": "8 ore", "P1D": "1 giorno", "P7D": "7 giorni" },
    },
    "identity.terminalTrustMaximum": {
      label: "Durata massima dell’attendibilità del terminale",
      description: "Durata massima dall’approvazione del terminale (PT1H, PT8H, P1D, P7D). Se ridotta, limita anche il valore predefinito e dalla chiamata successiva le autorizzazioni attive. off impedisce nuove autorizzazioni e revoca quelle attive.",
      options: { "PT1H": "1 ora", "PT8H": "8 ore", "P1D": "1 giorno", "P7D": "7 giorni", "off": "Disattivata" },
    },
    "identity.appAccess": {
      label: "App consentite",
      description: "any permette di dare accesso all’account a ogni app non bloccata dagli amministratori. trusted lo limita alle app ritenute attendibili.",
      options: { "any": "Tutte le app non bloccate", "trusted": "Solo app attendibili" },
    },
    "identity.taskCredentialMaxSeconds": {
      label: "Durata massima della credenziale per attività da menzione",
      description: "Secondi massimi tra lo scambio e la scadenza, entro l’ora di validità del token di accesso.",
    },
    "identity.signingKeyRotationDays": {
      label: "Rotazione della chiave di firma dei token ID (giorni)",
      description: "Giorni di firma dei token ID con una chiave. La nuova viene pubblicata un’ora prima e la precedente resta pubblicata per verificare i token già firmati.",
    },
    "identity.sessionMaxHours": {
      label: "Durata massima della sessione",
      description: "Ore prima di dover accedere di nuovo a questa organizzazione. Il valore predefinito di Google Workspace è di 14 giorni (336 ore).",
    },
    "identity.appSessionMaxHours": {
      label: "Ore prima del nuovo accesso delle app collegate",
      description: "Alla scadenza, le app in identity.appSessionScope devono accedere di nuovo per usare o rinnovare i token. Le autorizzazioni restano valide. Google Cloud prevede 16 ore per impostazione predefinita. Sono esclusi gli account di servizio con credenziali proprie.",
    },
    "identity.appSessionScope": {
      label: "App che richiedono un nuovo accesso periodico",
      description: "Con administration sono incluse solo le app con permessi amministrativi, come la console e gli strumenti Google Cloud. Le altre seguono la sessione web. Con all sono incluse tutte, senza proroghe per terminali attendibili.",
      options: { "administration": "App con permessi amministrativi", "all": "Tutte le app" },
    },
    "identity.appSessionTrustedExempt": {
      label: "Esenta le app attendibili dal nuovo accesso",
      description: "Come in Google Cloud, le app indicate come attendibili dagli amministratori nel controllo degli accessi restano utilizzabili fino al termine dell’autorizzazione. Disattivato per impostazione predefinita.",
    },
    "identity.secondStep": {
      label: "Verifica in due passaggi all’accesso",
      description: "Se obbligatoria, richiede password dell’area e codice dell’app di autenticazione oppure una passkey. Va configurata al prossimo accesso. Se facoltativa, decide ogni persona salvo obblighi del gruppo. Sono esclusi i membri che usano il servizio di accesso aziendale.",
      options: { "required": "Obbligatorio", "optional": "Facoltativo" },
    },
    "identity.secondStepApplies": {
      label: "Applica la verifica in due passaggi a questo gruppo",
      description: "Attiva per impostazione predefinita. Come in Google Workspace, disattivarla in un solo gruppo esenta i membri anche se l’organizzazione la richiede. Restano obbligatorie le chiavi di sicurezza richieste dai gruppi.",
    },
    "identity.secondStepFrom": {
      label: "Verifica in due passaggi obbligatoria dal",
      description: "Data di inizio in formato YYYY-MM-DD. Se assente o non valida, l’obbligo è immediato.",
    },
    "identity.secondStepEnrollmentDays": {
      label: "Giorni per configurare la verifica in due passaggi per i nuovi membri",
      description: "Giorni dalla creazione dell’account in cui accedere senza secondo passaggio o chiave di sicurezza per configurarli. Come in Google Workspace, il valore predefinito è 0, senza proroga.",
    },
    "identity.securityKey": {
      label: "Chiave di sicurezza all’accesso",
      description: "Se obbligatoria, richiede una passkey che non consenta backup né sincronizzazione. Password, codici e passkey sincronizzate non bastano. Configurabile per gruppo. Sono esclusi i membri che usano il servizio di accesso aziendale.",
      options: { "required": "Obbligatorio", "optional": "Facoltativo" },
    },
    "identity.passwordMinLength": {
      label: "Lunghezza minima della password",
      description: "Numero minimo di caratteri delle password dell’area dell’organizzazione. Come in Google Workspace, il valore predefinito è 8, impostabile fino a 100.",
    },
    "identity.passwordMaxLength": {
      label: "Lunghezza massima della password",
      description: "Numero massimo di caratteri delle password dell’area dell’organizzazione. Valore predefinito 128.",
    },
    "identity.passwordStrong": {
      label: "Richiedi password complesse",
      description: "Attivo per impostazione predefinita come in Google Workspace. Rifiuta password comuni, banali o composte dal nome o dall’email del membro, a prescindere dalla lunghezza.",
    },
    "identity.passwordReuse": {
      label: "Consenti il riutilizzo delle password",
      description: "Disattivato per impostazione predefinita. In tal caso, la nuova password deve essere diversa da quella attuale e da quelle nella cronologia.",
    },
    "identity.passwordHistory": {
      label: "Password memorizzate",
      description: "Se il riutilizzo è vietato, numero di password escluse, attuale compresa (da 1 a 24). Poiché Google non pubblica un valore predefinito, si usa quello di Microsoft (24).",
    },
    "identity.passwordExpiryDays": {
      label: "Durata della password in giorni",
      description: "Giorni dall’impostazione della password prima di richiedere la modifica al prossimo accesso. Come in Google Workspace, il valore predefinito è 0, senza scadenza.",
    },
    "identity.passwordEnforceNextSignIn": {
      label: "Applica i criteri per le password al prossimo accesso",
      description: "Se attivo, chi ha una password di lunghezza non consentita deve cambiarla al prossimo accesso. Altrimenti i criteri valgono per la prossima password scelta.",
    },
    "identity.requireEncryptedConnections": {
      label: "Richiedi connessioni crittografate (HTTPS)",
      description: "Rifiuta accessi e chiamate API senza TLS indicando il motivo. X-Forwarded-Proto viene accettato solo se l’indirizzo del proxy inverso è in WORKSPACE_TRUSTED_PROXIES.",
    },
    "identity.browserRevokeSignInMinutes": {
      label: "Intervallo di nuovo accesso per revocare un browser (minuti)",
      description: "Minuti dopo l’accesso in cui è possibile revocare un altro browser. In seguito occorre prima accedere di nuovo.",
    },
  },
  "pt-BR": {
    "identity.defaultAvatarStyle": {
      label: "Avatar padrão dos membros",
      description: "Escolha o avatar dos membros sem foto de perfil.",
      options: { "portraits": "Retratos 3D", "initials": "Iniciais do nome" },
    },
    "identity.administratorLinkHours": {
      label: "Validade do link de recuperação do administrador",
      description: "Horas de validade do link de recuperação de uso único emitido por um administrador.",
    },
    "identity.credentialAttempts": {
      label: "Falhas antes de limitar o login na conta",
      description: "Quantidade de erros consecutivos na senha, código ou credencial da conta de serviço antes do bloqueio temporário. O limite por endereço é dez vezes maior.",
    },
    "identity.credentialLockoutSeconds": {
      label: "Espera inicial após muitas tentativas sem sucesso",
      description: "Segundos de bloqueio após muitos erros de senha, código ou credencial de conta de serviço. Cada nova falha dobra a espera até 15 minutos.",
    },
    "identity.credentialOverlapHours": {
      label: "Sobreposição na rotação de credenciais da conta de serviço",
      description: "Máximo de horas de validade das credenciais antigas após a emissão das novas. A rotação só pode reduzir esse prazo. Com 0, expiram na hora.",
    },
    "identity.desktopAccess": {
      label: "Permitir que os membros usem o app para computador",
      description: "Se ativada, quem fez login na Web pode conectar o app do próprio computador, que recebe uma sessão dessa pessoa. Se desativada, nenhum computador pode ser conectado, e os apps já conectados param de funcionar na próxima solicitação.",
    },
    "identity.memberCanEditAvatar": {
      label: "Permitir que os membros mudem a foto do perfil",
      description: "Os membros podem escolher um retrato integrado, enviar uma foto (PNG, JPEG, GIF ou WebP) ou restaurar o padrão da organização.",
    },
    "identity.memberCanEditName": {
      label: "Permitir que os membros editem o nome de exibição",
      description: "Permite alterar o nome no perfil. Com SSO ou provisionamento SCIM ativo, os nomes são gerenciados centralmente até que um administrador permita a alteração explicitamente.",
    },
    "identity.ownSignIn": {
      label: "Permitir login com senha ou chave de acesso do espaço de trabalho",
      description: "Se desativada, as contas vinculadas ao serviço de login da empresa só podem entrar por ele. A recusa da senha ou chave de acesso do espaço é explicada. As outras contas não são afetadas.",
    },
    "identity.providerBinding": {
      label: "Vincular contas ao serviço de login da empresa",
      description: "Com address, se o e-mail verificado coincidir no primeiro login pela empresa, será usada a conta do membro com seus arquivos e vínculos. Com off, será criada outra conta sem vínculo.",
      options: { "off": "Não vincular", "address": "Vincular por e-mail verificado" },
    },
    "identity.recoveryLinkMinutes": {
      label: "Validade do link de recuperação por e-mail",
      description: "Minutos de validade do link de uso único enviado por e-mail para recuperar a conta.",
    },
    "identity.scim.ownsDepartmentTree": {
      label: "O SCIM gerencia a árvore de departamentos",
      description: "Com um token de provisionamento SCIM 2.0 ativo, a sincronização de entrada SCIM controla a árvore de departamentos. Os administradores não podem criar, editar, mover nem arquivar departamentos manualmente.",
    },
    "identity.platform.deliveryRetentionDays": {
      label: "Dias de retenção das entregas de chat",
      description: "Por quanto tempo manter as entregas assinadas do chat e o texto das menções desta organização.",
    },
    "identity.platform.linkLifetimeMinutes": {
      label: "Validade do link para vincular a conta de chat (minutos)",
      description: "Validade do link de confirmação de uso único de quem escreve. O padrão é 10 minutos conforme RFC 6749, seção 4.1.2.",
    },
    "identity.platform.taskInputHours": {
      label: "Horas de espera por resposta em uma tarefa de chat",
      description: "Tempo até interromper uma tarefa do Workspace Agent iniciada por menção em uma plataforma de chat e aguardando resposta. Padrão de 24 horas como no Chat (automation.mentionInputHours). Os apps do Google Chat não publicam esse dado.",
    },
    "identity.grantDefault": {
      label: "Duração padrão da concessão",
      description: "Duração pré-selecionada ao conceder acesso a um recurso.",
      options: { "once": "Uma vez", "P1D": "1 dia", "P7D": "7 dias", "P30D": "30 dias", "P90D": "90 dias", "until_revoked": "Até a revogação" },
    },
    "identity.grantMaximum": {
      label: "Duração máxima da concessão temporária",
      description: "Maior prazo limitado que uma pessoa pode selecionar.",
      options: { "once": "Uma vez", "P1D": "1 dia", "P7D": "7 dias", "P30D": "30 dias", "P90D": "90 dias" },
    },
    "identity.grantUntilRevoked": {
      label: "Permitir concessões até a revogação",
      description: "Oferecer concessões sem limite de tempo.",
    },
    "identity.grantAppRules": {
      label: "Prazos de concessão por app",
      description: "Para cada app, informe ID, prazo padrão, duração máxima limitada e se permite acesso até a revogação.",
    },
    "identity.terminalTrustDefault": {
      label: "Prazo padrão de confiança no terminal",
      description: "Prazo inicial de confiança no terminal de login de um programa (PT1H, PT8H, P1D, P7D). As confirmações são dispensadas, mas as proibições continuam válidas.",
      options: { "PT1H": "1 hora", "PT8H": "8 horas", "P1D": "1 dia", "P7D": "7 dias" },
    },
    "identity.terminalTrustMaximum": {
      label: "Prazo máximo de confiança no terminal",
      description: "Máximo desde que se confia no terminal (PT1H, PT8H, P1D, P7D). Reduzir limita também o padrão e, na próxima chamada, as autorizações em vigor. off impede novas autorizações e encerra as atuais.",
      options: { "PT1H": "1 hora", "PT8H": "8 horas", "P1D": "1 dia", "P7D": "7 dias", "off": "Desativado" },
    },
    "identity.appAccess": {
      label: "Apps permitidos",
      description: "any permite dar acesso à conta a qualquer app não bloqueado pelos administradores. trusted permite apenas apps em que eles confiam.",
      options: { "any": "Todos os apps não bloqueados", "trusted": "Apenas apps confiáveis" },
    },
    "identity.taskCredentialMaxSeconds": {
      label: "Validade máxima da credencial de tarefa por menção",
      description: "Máximo de segundos da troca até a expiração, limitado à validade de uma hora do token de acesso.",
    },
    "identity.signingKeyRotationDays": {
      label: "Rotação da chave de assinatura de tokens de ID (dias)",
      description: "Dias de assinatura de tokens de ID com a mesma chave. A nova é publicada uma hora antes e a anterior continua publicada para validar os tokens já assinados.",
    },
    "identity.sessionMaxHours": {
      label: "Duração máxima da sessão",
      description: "Horas até ser necessário entrar novamente nesta organização. O padrão do Google Workspace é de 14 dias (336 horas).",
    },
    "identity.appSessionMaxHours": {
      label: "Horas até o próximo login dos apps conectados",
      description: "Ao vencer o prazo, os apps de identity.appSessionScope precisam de novo login para usar ou renovar tokens. As permissões permanecem. O padrão do Google Cloud é de 16 horas. Contas de serviço com credenciais próprias ficam de fora.",
    },
    "identity.appSessionScope": {
      label: "Apps que exigem login periódico",
      description: "Com administration, só entram os apps com permissões administrativas, como o console e as ferramentas do Google Cloud. Os demais seguem a sessão da Web. Com all, entram todos, sem prorrogação para terminais confiáveis.",
      options: { "administration": "Apps com permissões administrativas", "all": "Todos os apps" },
    },
    "identity.appSessionTrustedExempt": {
      label: "Dispensar apps confiáveis de novo login",
      description: "Como no Google Cloud, os apps marcados como confiáveis pelos administradores no controle de acesso funcionam até o fim da autorização. Desativado por padrão.",
    },
    "identity.secondStep": {
      label: "Verificação em duas etapas no login",
      description: "Se obrigatória, exige senha do espaço e código do app autenticador ou uma chave de acesso. A configuração deve ser feita no próximo login. Se opcional, cada pessoa decide, salvo exigência do grupo. Quem usa o serviço de login da empresa não é afetado.",
      options: { "required": "Obrigatório", "optional": "Opcional" },
    },
    "identity.secondStepApplies": {
      label: "Aplicar a verificação em duas etapas a este grupo",
      description: "Ativada por padrão. Como no Google Workspace, desativá-la em um único grupo isenta seus membros mesmo se a organização a exigir. As chaves de segurança exigidas por grupos continuam obrigatórias.",
    },
    "identity.secondStepFrom": {
      label: "Início da verificação obrigatória em duas etapas",
      description: "Data de início no formato YYYY-MM-DD. Se estiver em branco ou for inválida, a regra entra em vigor na hora.",
    },
    "identity.secondStepEnrollmentDays": {
      label: "Dias para novos membros configurarem a verificação em duas etapas",
      description: "Dias após criar a conta para entrar sem segunda etapa ou chave de segurança e configurá-las. Como no Google Workspace, o padrão é 0, sem carência.",
    },
    "identity.securityKey": {
      label: "Chave de segurança no login",
      description: "Se obrigatória, exige uma chave de acesso que não permita backup nem sincronização. Senhas, códigos e chaves sincronizadas não bastam. Configurável por grupo. Quem usa o serviço de login da empresa não é afetado.",
      options: { "required": "Obrigatório", "optional": "Opcional" },
    },
    "identity.passwordMinLength": {
      label: "Comprimento mínimo da senha",
      description: "Mínimo de caracteres para senhas do espaço da organização. Como no Google Workspace, o padrão é 8, ajustável até 100.",
    },
    "identity.passwordMaxLength": {
      label: "Comprimento máximo da senha",
      description: "Máximo de caracteres para senhas do espaço da organização. O padrão é 128.",
    },
    "identity.passwordStrong": {
      label: "Exigir senhas fortes",
      description: "Ativado por padrão como no Google Workspace. Recusa senhas comuns, simples ou formadas pelo nome ou e-mail do membro, independentemente do tamanho.",
    },
    "identity.passwordReuse": {
      label: "Permitir reutilização de senhas",
      description: "Desativado por padrão. Nesse caso, a nova senha deve ser diferente da atual e das que estão no histórico.",
    },
    "identity.passwordHistory": {
      label: "Senhas lembradas",
      description: "Se a reutilização for proibida, número de senhas bloqueadas, incluindo a atual (1 a 24). Como o Google não publica um padrão, usa-se o da Microsoft (24).",
    },
    "identity.passwordExpiryDays": {
      label: "Validade da senha em dias",
      description: "Dias desde a definição da senha até exigir a troca no próximo login. Como no Google Workspace, o padrão é 0, sem expiração.",
    },
    "identity.passwordEnforceNextSignIn": {
      label: "Aplicar a política de senhas no próximo login",
      description: "Se ativada, quem tiver uma senha de tamanho inválido deverá alterá-la no próximo login. Caso contrário, a política vale para a próxima senha escolhida.",
    },
    "identity.requireEncryptedConnections": {
      label: "Exigir conexões criptografadas (HTTPS)",
      description: "Recusa logins e chamadas de API sem TLS e informa o motivo. Só aceita X-Forwarded-Proto se o endereço do proxy reverso estiver em WORKSPACE_TRUSTED_PROXIES.",
    },
    "identity.browserRevokeSignInMinutes": {
      label: "Prazo de novo login para revogar o acesso de outro navegador (minutos)",
      description: "Minutos após o login em que é possível revogar o acesso de outro navegador. Depois é preciso entrar novamente.",
    },
  },
  "ru-RU": {
    "identity.defaultAvatarStyle": {
      label: "Аватар участников по умолчанию",
      description: "Выберите аватар участников без фотографии профиля.",
      options: { "portraits": "3D-портреты", "initials": "Инициалы" },
    },
    "identity.administratorLinkHours": {
      label: "Срок действия ссылки для восстановления от администратора",
      description: "Сколько часов действует одноразовая ссылка для восстановления от администратора.",
    },
    "identity.credentialAttempts": {
      label: "Число ошибок до задержки входа в аккаунт",
      description: "Сколько раз подряд можно ошибиться в пароле, коде или данных сервисного аккаунта до временной блокировки. Для одного адреса лимит в десять раз выше.",
    },
    "identity.credentialLockoutSeconds": {
      label: "Первая задержка после превышения числа попыток",
      description: "Сколько секунд длится блокировка после частых ошибок в пароле, коде или данных сервисного аккаунта. Каждая новая ошибка удваивает задержку до 15 минут.",
    },
    "identity.credentialOverlapHours": {
      label: "Период перекрытия при смене учётных данных сервисного аккаунта",
      description: "Сколько часов после выдачи новых данных ещё действуют прежние. При смене срок можно только сократить. 0 сразу отменяет их действие.",
    },
    "identity.desktopAccess": {
      label: "Разрешить участникам использовать приложение для компьютера",
      description: "Если включено, участник, вошедший в веб-версии, может подключить приложение на своём компьютере, и оно получит сеанс от его имени. Если отключено, подключить компьютер нельзя, а уже подключённые приложения перестанут работать при следующем запросе.",
    },
    "identity.memberCanEditAvatar": {
      label: "Разрешить участникам менять фото профиля",
      description: "Участники могут выбрать готовый портрет, загрузить фото (PNG, JPEG, GIF или WebP) или вернуть стандартное изображение организации.",
    },
    "identity.memberCanEditName": {
      label: "Разрешить участникам менять отображаемое имя",
      description: "Определяет, можно ли менять имя в профиле. При активном SSO или подготовке учётных записей через SCIM имена управляются централизованно, пока администратор явно не разрешит изменения.",
    },
    "identity.ownSignIn": {
      label: "Разрешить вход с паролем или ключом доступа рабочей области",
      description: "Если отключено, связанные с корпоративной службой входа аккаунты могут входить только через неё. Пароль и ключ доступа рабочей области отклоняются с объяснением причины. Остальные аккаунты не затрагиваются.",
    },
    "identity.providerBinding": {
      label: "Связать аккаунты с корпоративной службой входа",
      description: "При address первый вход через компанию с совпадающей подтверждённой почтой открывает аккаунт участника со всеми файлами и членствами. При off создаётся новый аккаунт без привязки.",
      options: { "off": "Не связывать", "address": "Связать по подтверждённой почте" },
    },
    "identity.recoveryLinkMinutes": {
      label: "Срок действия ссылки для восстановления из письма",
      description: "Сколько минут действует одноразовая ссылка для восстановления аккаунта из письма.",
    },
    "identity.scim.ownsDepartmentTree": {
      label: "SCIM управляет деревом отделов",
      description: "При включении с активным токеном подготовки SCIM 2.0 деревом отделов управляет входящая синхронизация SCIM. Администраторы не могут вручную создавать, изменять, перемещать или архивировать отделы.",
    },
    "identity.platform.deliveryRetentionDays": {
      label: "Срок хранения записей доставки чата в днях",
      description: "Сколько хранить подписанные записи доставки чата и текст упоминаний для этой организации.",
    },
    "identity.platform.linkLifetimeMinutes": {
      label: "Срок действия ссылки привязки чата в минутах",
      description: "Срок действия одноразовой ссылки подтверждения для автора сообщения. По умолчанию 10 минут согласно RFC 6749, раздел 4.1.2.",
    },
    "identity.platform.taskInputHours": {
      label: "Ожидание ответа по задаче из чата в часах",
      description: "Сколько задача Workspace Agent, запущенная упоминанием в чате, ждёт ответа пользователя до остановки. По умолчанию 24 часа, как в Chat (automation.mentionInputHours). Приложения Google Chat не публикуют этот срок.",
    },
    "identity.grantDefault": {
      label: "Срок разрешения по умолчанию",
      description: "Изначально выбранный срок доступа к ресурсу.",
      options: { "once": "Один раз", "P1D": "1 день", "P7D": "7 дней", "P30D": "30 дней", "P90D": "90 дней", "until_revoked": "До отзыва" },
    },
    "identity.grantMaximum": {
      label: "Максимальный срок временного разрешения",
      description: "Самый долгий ограниченный срок, который можно выбрать.",
      options: { "once": "Один раз", "P1D": "1 день", "P7D": "7 дней", "P30D": "30 дней", "P90D": "90 дней" },
    },
    "identity.grantUntilRevoked": {
      label: "Разрешить доступ до отзыва",
      description: "Предлагать разрешения без срока действия.",
    },
    "identity.grantAppRules": {
      label: "Сроки разрешений по приложениям",
      description: "Для каждого приложения укажите ID, срок по умолчанию, максимальный конечный срок и допустимость доступа до отзыва.",
    },
    "identity.terminalTrustDefault": {
      label: "Срок доверия терминалу по умолчанию",
      description: "Предлагаемый срок доверия терминалу для входа в программу (PT1H, PT8H, P1D, P7D). В это время подтверждения не запрашиваются, запреты остаются в силе.",
      options: { "PT1H": "1 час", "PT8H": "8 часов", "P1D": "1 день", "P7D": "7 дней" },
    },
    "identity.terminalTrustMaximum": {
      label: "Максимальный срок доверия терминалу",
      description: "Срок с момента установления доверия (PT1H, PT8H, P1D, P7D). Сокращение ограничит и срок по умолчанию, а со следующего вызова — уже выданное доверие. off запрещает новое доверие и отменяет всё действующее.",
      options: { "PT1H": "1 час", "PT8H": "8 часов", "P1D": "1 день", "P7D": "7 дней", "off": "Отключено" },
    },
    "identity.appAccess": {
      label: "Доступные приложения",
      description: "any позволяет открыть доступ к аккаунту любому приложению, не заблокированному администраторами. trusted — только тем, которым они доверяют.",
      options: { "any": "Все незаблокированные приложения", "trusted": "Только доверенные приложения" },
    },
    "identity.taskCredentialMaxSeconds": {
      label: "Срок действия учётных данных задачи по упоминанию",
      description: "Максимальное время от обмена до истечения срока в секундах, в пределах часа действия токена доступа.",
    },
    "identity.signingKeyRotationDays": {
      label: "Интервал смены ключей подписи ID-токенов в днях",
      description: "Сколько дней один ключ подписывает ID-токены. Новый публикуется за час до смены, старый остаётся доступным для проверки подписанных токенов.",
    },
    "identity.sessionMaxHours": {
      label: "Максимальная длительность сеанса",
      description: "Через сколько часов потребуется снова войти в организацию. В Google Workspace по умолчанию 14 дней (336 часов).",
    },
    "identity.appSessionMaxHours": {
      label: "Интервал между входами в подключённые приложения в часах",
      description: "По истечении срока приложения из identity.appSessionScope требуют повторного входа для использования или обновления токенов. Разрешения сохраняются. В Google Cloud по умолчанию 16 часов. Сервисные аккаунты со своими данными для входа не затрагиваются.",
    },
    "identity.appSessionScope": {
      label: "Приложения с периодическим повторным входом",
      description: "При administration срок действует только для приложений с правами управления, как для консоли и инструментов Google Cloud. Для остальных действует веб-сеанс. При all срок общий для всех, даже доверенные терминалы его не продлевают.",
      options: { "administration": "Приложения с правами управления", "all": "Все приложения" },
    },
    "identity.appSessionTrustedExempt": {
      label: "Не требовать повторного входа для доверенных приложений",
      description: "Как в Google Cloud, приложения, отмеченные администраторами как доверенные в управлении доступом, работают до конца срока разрешения. По умолчанию выключено.",
    },
    "identity.secondStep": {
      label: "Двухэтапная аутентификация при входе",
      description: "Если обязательна, нужен пароль рабочей области и код из приложения-аутентификатора либо ключ доступа. Настройка обязательна при следующем входе. Если необязательна, решает сам участник, но группа может её потребовать. Не касается тех, кто входит через корпоративную службу.",
      options: { "required": "Обязательно", "optional": "Необязательно" },
    },
    "identity.secondStepApplies": {
      label: "Применять двухэтапную аутентификацию к этой группе",
      description: "По умолчанию включено. Как в Google Workspace, отключение в любой группе освобождает её участников от требования организации. Требование группы использовать электронный ключ сохраняется.",
    },
    "identity.secondStepFrom": {
      label: "Дата введения обязательной двухэтапной аутентификации",
      description: "Дата начала в формате YYYY-MM-DD. При пустой или неверной дате требование вступает в силу сразу.",
    },
    "identity.secondStepEnrollmentDays": {
      label: "Срок настройки двухэтапной аутентификации для новых участников в днях",
      description: "Сколько дней после создания аккаунта можно входить без второго этапа или электронного ключа для их настройки. Как в Google Workspace, по умолчанию 0, без отсрочки.",
    },
    "identity.securityKey": {
      label: "Электронный ключ при входе",
      description: "Если требуется, нужен ключ доступа без возможности резервного копирования и синхронизации. Пароли, коды и синхронизированные ключи не подходят. Настраивается для группы. Не касается тех, кто входит через корпоративную службу.",
      options: { "required": "Обязательно", "optional": "Необязательно" },
    },
    "identity.passwordMinLength": {
      label: "Минимальная длина пароля",
      description: "Минимум символов в пароле рабочей области организации. Как в Google Workspace, по умолчанию 8, можно установить до 100.",
    },
    "identity.passwordMaxLength": {
      label: "Максимальная длина пароля",
      description: "Максимум символов в пароле рабочей области организации. По умолчанию 128.",
    },
    "identity.passwordStrong": {
      label: "Требовать надёжные пароли",
      description: "По умолчанию включено, как в Google Workspace. Отклоняет частые и простые пароли, а также пароли из имени или почтового адреса участника независимо от длины.",
    },
    "identity.passwordReuse": {
      label: "Разрешить повторное использование паролей",
      description: "По умолчанию выключено. В этом случае новый пароль не может совпадать с текущим или сохранёнными в истории.",
    },
    "identity.passwordHistory": {
      label: "История паролей",
      description: "Если повторы запрещены, сколько паролей нельзя использовать снова, включая текущий (от 1 до 24). Google не публикует значение по умолчанию, поэтому принято значение Microsoft (24).",
    },
    "identity.passwordExpiryDays": {
      label: "Срок действия пароля в днях",
      description: "Через сколько дней после установки пароля его потребуется сменить при следующем входе. Как в Google Workspace, по умолчанию 0, без срока действия.",
    },
    "identity.passwordEnforceNextSignIn": {
      label: "Применить политику паролей при следующем входе",
      description: "Если включено, пароль недопустимой длины нужно сменить при следующем входе. Иначе политика применится при следующем выборе пароля.",
    },
    "identity.requireEncryptedConnections": {
      label: "Требовать шифрование соединений (HTTPS)",
      description: "Отклоняет вход и вызовы API без TLS с указанием причины. X-Forwarded-Proto учитывается, только если адрес обратного прокси указан в WORKSPACE_TRUSTED_PROXIES.",
    },
    "identity.browserRevokeSignInMinutes": {
      label: "Срок повторного входа для отзыва доступа браузера в минутах",
      description: "Сколько минут после входа можно отозвать доступ другого браузера. Затем сначала потребуется войти повторно.",
    },
  },
  "pl-PL": {
    "identity.defaultAvatarStyle": {
      label: "Domyślny awatar członka",
      description: "Wybierz awatar członków bez zdjęcia profilowego.",
      options: { "portraits": "Portrety 3D", "initials": "Inicjały" },
    },
    "identity.administratorLinkHours": {
      label: "Ważność linku do odzyskiwania od administratora",
      description: "Ile godzin działa jednorazowy link do odzyskiwania wydany przez administratora.",
    },
    "identity.credentialAttempts": {
      label: "Liczba nieudanych prób przed ograniczeniem logowania do konta",
      description: "Liczba kolejnych błędów hasła, kodu lub danych konta usługi przed tymczasową blokadą. Limit dla adresu jest dziesięć razy wyższy.",
    },
    "identity.credentialLockoutSeconds": {
      label: "Pierwsza przerwa po zbyt wielu nieudanych próbach",
      description: "Czas blokady w sekundach po zbyt wielu błędach hasła, kodu lub danych konta usługi. Każdy kolejny błąd podwaja ten czas do 15 minut.",
    },
    "identity.credentialOverlapHours": {
      label: "Okres przejściowy przy zmianie danych logowania konta usługi",
      description: "Maksymalna liczba godzin ważności poprzednich danych po wydaniu nowych. Przy zmianie można tylko skrócić ten okres. 0 unieważnia je od razu.",
    },
    "identity.desktopAccess": {
      label: "Zezwól członkom na korzystanie z aplikacji na komputer",
      description: "Po włączeniu osoba zalogowana w przeglądarce może połączyć aplikację na swoim komputerze, która otrzyma sesję tej osoby. Po wyłączeniu nie można połączyć żadnego komputera, a połączone aplikacje przestaną działać przy następnym żądaniu.",
    },
    "identity.memberCanEditAvatar": {
      label: "Zezwól członkom na zmianę zdjęcia profilowego",
      description: "Członkowie mogą wybrać gotowy portret, przesłać zdjęcie (PNG, JPEG, GIF lub WebP) lub przywrócić domyślny obraz organizacji.",
    },
    "identity.memberCanEditName": {
      label: "Zezwól członkom na zmianę swojej nazwy wyświetlanej",
      description: "Pozwala zmieniać nazwę w profilu. Gdy działa SSO lub udostępnianie kont przez SCIM, nazwy są zarządzane centralnie, dopóki administrator wyraźnie nie zezwoli na zmianę.",
    },
    "identity.ownSignIn": {
      label: "Zezwalaj na logowanie hasłem lub kluczem dostępu obszaru roboczego",
      description: "Po wyłączeniu powiązane konta mogą logować się tylko przez firmową usługę logowania. Hasło i klucz dostępu obszaru zostaną odrzucone z wyjaśnieniem. Pozostałe konta działają jak dotąd.",
    },
    "identity.providerBinding": {
      label: "Połącz konta z firmową usługą logowania",
      description: "W trybie address przy pierwszym logowaniu firmowym zgodny zweryfikowany e-mail daje dostęp do konta członka z plikami i członkostwami. W trybie off powstaje osobne konto bez powiązania.",
      options: { "off": "Nie łącz", "address": "Połącz według zweryfikowanego adresu e-mail" },
    },
    "identity.recoveryLinkMinutes": {
      label: "Ważność linku do odzyskiwania z e-maila",
      description: "Ile minut działa jednorazowy link do odzyskania konta wysłany e-mailem.",
    },
    "identity.scim.ownsDepartmentTree": {
      label: "SCIM zarządza drzewem działów",
      description: "Po włączeniu z aktywnym tokenem aprowizacji SCIM 2.0 synchronizacja przychodząca SCIM zarządza drzewem działów. Administratorzy nie mogą ręcznie tworzyć, edytować, przenosić ani archiwizować działów.",
    },
    "identity.platform.deliveryRetentionDays": {
      label: "Dni przechowywania doręczeń czatu",
      description: "Jak długo przechowywać podpisane doręczenia czatu i treść wzmianek tej organizacji.",
    },
    "identity.platform.linkLifetimeMinutes": {
      label: "Ważność linku do połączenia konta czatu w minutach",
      description: "Ważność jednorazowego adresu potwierdzenia dla autora wiadomości. Domyślnie 10 minut zgodnie z RFC 6749, sekcja 4.1.2.",
    },
    "identity.platform.taskInputHours": {
      label: "Godziny oczekiwania na odpowiedź w zadaniu z czatu",
      description: "Jak długo zadanie Workspace Agent zainicjowane wzmianką na czacie czeka na odpowiedź przed zatrzymaniem. Domyślnie 24 godziny jak w Chat (automation.mentionInputHours). Aplikacje Google Chat nie publikują tej wartości.",
    },
    "identity.grantDefault": {
      label: "Domyślny okres uprawnienia",
      description: "Wstępnie wybrany okres dostępu do zasobu.",
      options: { "once": "Raz", "P1D": "1 dzień", "P7D": "7 dni", "P30D": "30 dni", "P90D": "90 dni", "until_revoked": "Do odwołania" },
    },
    "identity.grantMaximum": {
      label: "Maksymalny okres uprawnienia czasowego",
      description: "Najdłuższy okres zamknięty, jaki można wybrać.",
      options: { "once": "Raz", "P1D": "1 dzień", "P7D": "7 dni", "P30D": "30 dni", "P90D": "90 dni" },
    },
    "identity.grantUntilRevoked": {
      label: "Zezwól na dostęp do odwołania",
      description: "Oferuj uprawnienia bez ograniczeń czasowych.",
    },
    "identity.grantAppRules": {
      label: "Okresy uprawnień według aplikacji",
      description: "Dla każdej aplikacji podaj ID, okres domyślny, maksymalny czas określony i czy zezwalać na dostęp do odwołania.",
    },
    "identity.terminalTrustDefault": {
      label: "Domyślny okres zaufania do terminala",
      description: "Proponowany okres zaufania do terminala logowania programu (PT1H, PT8H, P1D, P7D). W tym czasie pytania o zgodę są pomijane, a zakazy pozostają w mocy.",
      options: { "PT1H": "1 godzina", "PT8H": "8 godzin", "P1D": "1 dzień", "P7D": "7 dni" },
    },
    "identity.terminalTrustMaximum": {
      label: "Maksymalny okres zaufania do terminala",
      description: "Maksymalny czas od udzielenia zaufania (PT1H, PT8H, P1D, P7D). Skrócenie ogranicza też wartość domyślną i od następnego wywołania aktywne zgody. off blokuje nowe zgody i cofa wszystkie obecne.",
      options: { "PT1H": "1 godzina", "PT8H": "8 godzin", "P1D": "1 dzień", "P7D": "7 dni", "off": "Wyłączone" },
    },
    "identity.appAccess": {
      label: "Dozwolone aplikacje",
      description: "any pozwala udostępnić konto każdej aplikacji niezablokowanej przez administratorów. trusted ogranicza dostęp do zaufanych aplikacji administratorów.",
      options: { "any": "Wszystkie niezablokowane aplikacje", "trusted": "Tylko zaufane aplikacje" },
    },
    "identity.taskCredentialMaxSeconds": {
      label: "Maksymalna ważność danych logowania zadania ze wzmianki",
      description: "Maksymalna liczba sekund od wymiany do wygaśnięcia, w granicach godzinnej ważności tokena dostępu.",
    },
    "identity.signingKeyRotationDays": {
      label: "Częstotliwość zmiany klucza podpisu tokenów ID w dniach",
      description: "Ile dni jeden klucz podpisuje tokeny ID. Nowy jest publikowany godzinę wcześniej, a stary pozostaje dostępny do weryfikacji podpisanych tokenów.",
    },
    "identity.sessionMaxHours": {
      label: "Maksymalny czas sesji",
      description: "Po ilu godzinach trzeba ponownie zalogować się w organizacji. Domyślnie w Google Workspace jest to 14 dni (336 godzin).",
    },
    "identity.appSessionMaxHours": {
      label: "Odstęp między logowaniami połączonych aplikacji w godzinach",
      description: "Po upływie czasu aplikacje z identity.appSessionScope wymagają ponownego logowania do użycia lub odnowienia tokenów. Uprawnienia pozostają. W Google Cloud domyślnie jest to 16 godzin. Nie dotyczy kont usług z własnymi danymi logowania.",
    },
    "identity.appSessionScope": {
      label: "Aplikacje wymagające okresowego logowania",
      description: "Opcja administration obejmuje tylko aplikacje z uprawnieniami administracyjnymi, jak konsola i narzędzia Google Cloud. Pozostałe stosują czas sesji WWW. Opcja all obejmuje wszystkie, bez wydłużenia dla zaufanych terminali.",
      options: { "administration": "Aplikacje z uprawnieniami administracyjnymi", "all": "Wszystkie aplikacje" },
    },
    "identity.appSessionTrustedExempt": {
      label: "Nie wymagaj ponownego logowania w zaufanych aplikacjach",
      description: "Jak w Google Cloud, aplikacje oznaczone przez administratorów w kontroli dostępu jako zaufane działają do końca ważności uprawnień. Domyślnie wyłączone.",
    },
    "identity.secondStep": {
      label: "Weryfikacja dwuetapowa przy logowaniu",
      description: "Gdy jest wymagana, użyj hasła obszaru i kodu z aplikacji uwierzytelniającej lub klucza dostępu. Skonfiguruj przy następnym logowaniu. Gdy jest opcjonalna, decyduje użytkownik, chyba że wymaga jej grupa. Nie dotyczy osób korzystających z firmowej usługi logowania.",
      options: { "required": "Wymagane", "optional": "Opcjonalne" },
    },
    "identity.secondStepApplies": {
      label: "Stosuj weryfikację dwuetapową w tej grupie",
      description: "Domyślnie włączone. Jak w Google Workspace, wyłączenie w dowolnej grupie zwalnia jej członków z wymogu organizacji. Nadal obowiązuje wymóg klucza bezpieczeństwa nałożony przez grupę.",
    },
    "identity.secondStepFrom": {
      label: "Weryfikacja dwuetapowa wymagana od",
      description: "Data rozpoczęcia w formacie YYYY-MM-DD. Pusta lub błędna data oznacza natychmiastowe zastosowanie.",
    },
    "identity.secondStepEnrollmentDays": {
      label: "Liczba dni na skonfigurowanie weryfikacji dwuetapowej przez nowych członków",
      description: "Przez ile dni po utworzeniu konta można logować się bez drugiego kroku lub klucza bezpieczeństwa, aby je skonfigurować. Jak w Google Workspace, domyślnie 0, bez okresu przejściowego.",
    },
    "identity.securityKey": {
      label: "Klucz bezpieczeństwa przy logowaniu",
      description: "Jeśli wymagany, trzeba użyć klucza dostępu, którego nie można archiwizować ani synchronizować. Hasło, kod i synchronizowany klucz nie wystarczą. Można ustawić dla grupy. Nie dotyczy osób korzystających z firmowej usługi logowania.",
      options: { "required": "Wymagane", "optional": "Opcjonalne" },
    },
    "identity.passwordMinLength": {
      label: "Minimalna długość hasła",
      description: "Minimalna liczba znaków w haśle obszaru organizacji. Jak w Google Workspace, domyślnie 8, można ustawić do 100.",
    },
    "identity.passwordMaxLength": {
      label: "Maksymalna długość hasła",
      description: "Maksymalna liczba znaków w haśle obszaru organizacji. Domyślnie 128.",
    },
    "identity.passwordStrong": {
      label: "Wymagaj silnych haseł",
      description: "Domyślnie włączone jak w Google Workspace. Niezależnie od długości odrzuca hasła popularne, proste i utworzone z imienia i nazwiska lub adresu e-mail członka.",
    },
    "identity.passwordReuse": {
      label: "Zezwalaj na ponowne użycie haseł",
      description: "Domyślnie wyłączone. Wtedy nowe hasło nie może być takie samo jak bieżące ani żadne z zapisanych w historii.",
    },
    "identity.passwordHistory": {
      label: "Zapamiętane hasła",
      description: "Przy zakazie ponownego użycia liczba wykluczonych haseł wraz z bieżącym (od 1 do 24). Google nie podaje wartości domyślnej, więc stosowana jest wartość Microsoft (24).",
    },
    "identity.passwordExpiryDays": {
      label: "Ważność hasła w dniach",
      description: "Po ilu dniach od ustawienia hasła trzeba je zmienić przy następnym logowaniu. Jak w Google Workspace, domyślnie 0, bez wygaśnięcia.",
    },
    "identity.passwordEnforceNextSignIn": {
      label: "Wymuś zasady haseł przy następnym logowaniu",
      description: "Po włączeniu hasło niewłaściwej długości trzeba zmienić przy kolejnym logowaniu. Po wyłączeniu zasady obowiązują przy następnym ustawianiu hasła.",
    },
    "identity.requireEncryptedConnections": {
      label: "Wymagaj szyfrowanych połączeń (HTTPS)",
      description: "Odrzuca logowania i wywołania API bez TLS, podając powód. X-Forwarded-Proto jest uwzględniany tylko wtedy, gdy adres odwrotnego serwera proxy jest w WORKSPACE_TRUSTED_PROXIES.",
    },
    "identity.browserRevokeSignInMinutes": {
      label: "Czas do ponownego logowania przy cofnięciu dostępu przeglądarki w minutach",
      description: "Przez ile minut po zalogowaniu można cofnąć dostęp innej przeglądarki. Potem trzeba najpierw ponownie się zalogować.",
    },
  },
  "sk-SK": {
    "identity.defaultAvatarStyle": {
      label: "Predvolený avatar člena",
      description: "Vyberte avatar členov bez profilovej fotky.",
      options: { "portraits": "3D portréty", "initials": "Iniciály" },
    },
    "identity.administratorLinkHours": {
      label: "Platnosť odkazu na obnovenie od správcu",
      description: "Koľko hodín platí jednorazový odkaz na obnovenie vydaný správcom.",
    },
    "identity.credentialAttempts": {
      label: "Počet neúspešných pokusov pred obmedzením prihlásenia do účtu",
      description: "Počet po sebe idúcich chýb v hesle, kóde alebo povereniach účtu služby pred dočasným blokovaním. Limit na adresu je desaťnásobný.",
    },
    "identity.credentialLockoutSeconds": {
      label: "Prvé čakanie po priveľa neúspešných pokusoch",
      description: "Dĺžka blokovania v sekundách po príliš mnohých chybách hesla, kódu alebo poverení účtu služby. Každá ďalšia chyba ju zdvojnásobí až na 15 minút.",
    },
    "identity.credentialOverlapHours": {
      label: "Prekrytie pri výmene poverení účtu služby",
      description: "Koľko hodín najviac platia staré poverenia po vydaní nových. Pri výmene sa dá lehota len skrátiť. Pri 0 stratia platnosť hneď.",
    },
    "identity.desktopAccess": {
      label: "Povoliť členom používať aplikáciu pre počítač",
      description: "Po zapnutí môžu členovia prihlásení na webe pripojiť aplikáciu vo svojom počítači, ktorá získa reláciu v ich mene. Po vypnutí nemožno pripojiť žiadny počítač a pripojené aplikácie prestanú fungovať pri ďalšej požiadavke.",
    },
    "identity.memberCanEditAvatar": {
      label: "Povoliť členom zmeniť si profilovú fotku",
      description: "Členovia si môžu vybrať pripravený portrét, nahrať fotku (PNG, JPEG, GIF alebo WebP) alebo obnoviť predvolený obrázok organizácie.",
    },
    "identity.memberCanEditName": {
      label: "Povoliť členom upraviť si zobrazované meno",
      description: "Určuje, či možno zmeniť meno v profile. Pri aktívnom SSO alebo zriaďovaní účtov cez SCIM sa mená spravujú centrálne, kým správca výslovne nepovolí zmeny.",
    },
    "identity.ownSignIn": {
      label: "Povoliť prihlásenie heslom alebo prístupovým kľúčom pracovného priestoru",
      description: "Po vypnutí sa prepojené účty môžu prihlásiť len cez firemnú prihlasovaciu službu. Heslo a prístupový kľúč priestoru sa odmietnu s vysvetlením. Ostatných účtov sa to netýka.",
    },
    "identity.providerBinding": {
      label: "Prepojiť účty s firemnou prihlasovacou službou",
      description: "Pri address sa pri prvom firemnom prihlásení so zhodnou overenou adresou použije účet člena so súbormi a členstvami. Pri off sa vytvorí samostatný účet bez prepojenia.",
      options: { "off": "Neprepájať", "address": "Prepojiť podľa overenej e-mailovej adresy" },
    },
    "identity.recoveryLinkMinutes": {
      label: "Platnosť odkazu na obnovenie z e-mailu",
      description: "Koľko minút platí jednorazový odkaz na obnovenie účtu odoslaný e-mailom.",
    },
    "identity.scim.ownsDepartmentTree": {
      label: "SCIM spravuje strom oddelení",
      description: "Po zapnutí s aktívnym tokenom zriaďovania SCIM 2.0 prevezme prichádzajúca synchronizácia SCIM strom oddelení. Správcovia ich nemôžu ručne vytvárať, upravovať, presúvať ani archivovať.",
    },
    "identity.platform.deliveryRetentionDays": {
      label: "Dni uchovávania doručení četu",
      description: "Ako dlho uchovať podpísané doručenia četu a text zmienok organizácie.",
    },
    "identity.platform.linkLifetimeMinutes": {
      label: "Platnosť odkazu na prepojenie účtu četu v minútach",
      description: "Platnosť jednorazovej potvrdzovacej adresy odosielateľa. Predvolene 10 minút podľa RFC 6749, časť 4.1.2.",
    },
    "identity.platform.taskInputHours": {
      label: "Hodiny čakania na odpoveď pri úlohe z četu",
      description: "Ako dlho úloha Workspace Agent vyvolaná zmienkou na čete čaká na odpoveď pred zastavením. Predvolene 24 hodín ako v Chat (automation.mentionInputHours). Aplikácie Google Chat túto hodnotu nezverejňujú.",
    },
    "identity.grantDefault": {
      label: "Predvolená platnosť povolenia",
      description: "Vopred zvolená doba prístupu k zdroju.",
      options: { "once": "Raz", "P1D": "1 deň", "P7D": "7 dní", "P30D": "30 dní", "P90D": "90 dní", "until_revoked": "Až do odvolania" },
    },
    "identity.grantMaximum": {
      label: "Najdlhšia platnosť dočasného povolenia",
      description: "Najdlhšia časovo obmedzená možnosť na výber.",
      options: { "once": "Raz", "P1D": "1 deň", "P7D": "7 dní", "P30D": "30 dní", "P90D": "90 dní" },
    },
    "identity.grantUntilRevoked": {
      label: "Povoliť prístup až do odvolania",
      description: "Ponúkať povolenia bez časového obmedzenia.",
    },
    "identity.grantAppRules": {
      label: "Platnosť povolení podľa aplikácie",
      description: "Pre každú aplikáciu uveďte ID, predvolenú dobu, najdlhšiu obmedzenú dobu a či povoliť prístup do odvolania.",
    },
    "identity.terminalTrustDefault": {
      label: "Predvolené trvanie dôvery terminálu",
      description: "Ponúkaná doba dôvery terminálu na prihlásenie programu (PT1H, PT8H, P1D, P7D). Potvrdenia sa počas nej vynechajú, zákazy platia naďalej.",
      options: { "PT1H": "1 hodina", "PT8H": "8 hodín", "P1D": "1 deň", "P7D": "7 dní" },
    },
    "identity.terminalTrustMaximum": {
      label: "Najdlhšie trvanie dôvery terminálu",
      description: "Najdlhšia doba od udelenia dôvery (PT1H, PT8H, P1D, P7D). Skrátenie obmedzí aj predvolenú hodnotu a od ďalšieho volania aj existujúce povolenia. off zabráni novým povoleniam a ukončí všetky platné.",
      options: { "PT1H": "1 hodina", "PT8H": "8 hodín", "P1D": "1 deň", "P7D": "7 dní", "off": "Vypnuté" },
    },
    "identity.appAccess": {
      label: "Povolené aplikácie",
      description: "any umožní udeliť prístup k účtu všetkým aplikáciám, ktoré správcovia nezablokovali. trusted len tým, ktorým dôverujú.",
      options: { "any": "Všetky nezablokované aplikácie", "trusted": "Len dôveryhodné aplikácie" },
    },
    "identity.taskCredentialMaxSeconds": {
      label: "Maximálna platnosť poverení úlohy zo zmienky",
      description: "Najviac sekúnd od výmeny po vypršanie platnosti, najviac však hodina platnosti prístupového tokenu.",
    },
    "identity.signingKeyRotationDays": {
      label: "Interval výmeny podpisového kľúča tokenov ID v dňoch",
      description: "Koľko dní sa jedným kľúčom podpisujú tokeny ID. Nový sa zverejní hodinu vopred a starý ostane dostupný na overenie podpísaných tokenov.",
    },
    "identity.sessionMaxHours": {
      label: "Maximálne trvanie relácie",
      description: "Po koľkých hodinách sa treba v organizácii znova prihlásiť. V Google Workspace je to predvolene 14 dní (336 hodín).",
    },
    "identity.appSessionMaxHours": {
      label: "Interval prihlásenia pripojených aplikácií v hodinách",
      description: "Po uplynutí času sa aplikácie z identity.appSessionScope musia znova prihlásiť, aby mohli používať či obnoviť tokeny. Oprávnenia ostávajú. Google Cloud má predvolene 16 hodín. Neplatí pre účty služieb s vlastnými povereniami.",
    },
    "identity.appSessionScope": {
      label: "Aplikácie vyžadujúce pravidelné prihlásenie",
      description: "Pri administration sú zahrnuté len aplikácie s právami správcu, ako konzola a nástroje Google Cloud. Ostatné sa riadia webovou reláciou. Pri all platí lehota pre všetky, bez predĺženia pre dôveryhodné terminály.",
      options: { "administration": "Aplikácie s právami správcu", "all": "Všetky aplikácie" },
    },
    "identity.appSessionTrustedExempt": {
      label: "Nevyžadovať opätovné prihlásenie dôveryhodných aplikácií",
      description: "Podobne ako v Google Cloud budú aplikácie označené správcami v riadení prístupu ako dôveryhodné fungovať do konca platnosti oprávnenia. Predvolene vypnuté.",
    },
    "identity.secondStep": {
      label: "Dvojstupňové overenie pri prihlásení",
      description: "Ak je povinné, treba heslo priestoru a kód z overovacej aplikácie alebo prístupový kľúč. Nastavte ho pri ďalšom prihlásení. Ak je voliteľné, rozhoduje člen, pokiaľ ho nevyžaduje skupina. Neplatí pre členov využívajúcich firemné prihlasovanie.",
      options: { "required": "Povinné", "optional": "Voliteľné" },
    },
    "identity.secondStepApplies": {
      label: "Použiť dvojstupňové overenie pre túto skupinu",
      description: "Predvolene zapnuté. Rovnako ako v Google Workspace vypnutie v jedinej skupine oslobodí členov od požiadavky organizácie. Požiadavka skupiny na bezpečnostný kľúč ostáva v platnosti.",
    },
    "identity.secondStepFrom": {
      label: "Dvojstupňové overenie povinné od",
      description: "Dátum začiatku vo formáte YYYY-MM-DD. Pri prázdnom alebo neplatnom dátume platí ihneď.",
    },
    "identity.secondStepEnrollmentDays": {
      label: "Počet dní na nastavenie dvojstupňového overenia pre nových členov",
      description: "Počet dní po vytvorení účtu, keď sa dá prihlásiť bez druhého kroku alebo bezpečnostného kľúča na ich nastavenie. Ako v Google Workspace je predvolená hodnota 0, bez odkladu.",
    },
    "identity.securityKey": {
      label: "Bezpečnostný kľúč pri prihlásení",
      description: "Ak je povinný, treba prístupový kľúč, ktorý sa nedá zálohovať ani synchronizovať. Heslo, kód ani synchronizovaný kľúč nestačia. Dá sa nastaviť pre skupinu. Neplatí pre členov využívajúcich firemné prihlasovanie.",
      options: { "required": "Povinné", "optional": "Voliteľné" },
    },
    "identity.passwordMinLength": {
      label: "Minimálna dĺžka hesla",
      description: "Najmenší počet znakov hesla pracovného priestoru organizácie. Ako v Google Workspace predvolene 8, dá sa nastaviť až 100.",
    },
    "identity.passwordMaxLength": {
      label: "Maximálna dĺžka hesla",
      description: "Najväčší počet znakov hesla pracovného priestoru organizácie. Predvolene 128.",
    },
    "identity.passwordStrong": {
      label: "Vyžadovať silné heslá",
      description: "Predvolene zapnuté ako v Google Workspace. Bez ohľadu na dĺžku odmieta bežné a jednoduché heslá aj heslá z mena alebo e-mailovej adresy člena.",
    },
    "identity.passwordReuse": {
      label: "Povoliť opätovné použitie hesiel",
      description: "Predvolene vypnuté. Nové heslo sa vtedy nesmie zhodovať s aktuálnym ani s heslami v histórii.",
    },
    "identity.passwordHistory": {
      label: "Zapamätané heslá",
      description: "Pri zákaze opakovania počet vylúčených hesiel vrátane aktuálneho (1 až 24). Google predvolenú hodnotu neuvádza, preto sa používa hodnota Microsoft (24).",
    },
    "identity.passwordExpiryDays": {
      label: "Platnosť hesla v dňoch",
      description: "Po koľkých dňoch od nastavenia hesla ho treba pri ďalšom prihlásení zmeniť. Ako v Google Workspace predvolene 0, bez vypršania.",
    },
    "identity.passwordEnforceNextSignIn": {
      label: "Vynútiť pravidlá hesiel pri ďalšom prihlásení",
      description: "Po zapnutí treba heslo nepovolenej dĺžky pri ďalšom prihlásení zmeniť. Po vypnutí sa pravidlá uplatnia pri ďalšom nastavení hesla.",
    },
    "identity.requireEncryptedConnections": {
      label: "Vyžadovať šifrované pripojenia (HTTPS)",
      description: "Odmieta prihlásenia a volania API bez TLS s uvedením dôvodu. X-Forwarded-Proto platí len vtedy, ak je adresa reverzného proxy v WORKSPACE_TRUSTED_PROXIES.",
    },
    "identity.browserRevokeSignInMinutes": {
      label: "Lehota na opätovné prihlásenie pri odobratí prístupu prehliadača v minútach",
      description: "Koľko minút po prihlásení možno odobrať prístup inému prehliadaču. Potom sa treba najprv znova prihlásiť.",
    },
  },
  "id-ID": {
    "identity.defaultAvatarStyle": {
      label: "Avatar default anggota",
      description: "Pilih avatar untuk anggota tanpa foto profil.",
      options: { "portraits": "Potret 3D", "initials": "Inisial nama" },
    },
    "identity.administratorLinkHours": {
      label: "Masa berlaku tautan pemulihan dari admin",
      description: "Masa berlaku dalam jam untuk tautan pemulihan sekali pakai yang diterbitkan admin.",
    },
    "identity.credentialAttempts": {
      label: "Batas kegagalan sebelum login akun diperlambat",
      description: "Jumlah kesalahan sandi, kode, atau kredensial akun layanan berturut-turut sebelum pemblokiran sementara. Batas per alamat sepuluh kali lipat.",
    },
    "identity.credentialLockoutSeconds": {
      label: "Jeda awal setelah terlalu banyak kegagalan",
      description: "Lama pemblokiran dalam detik setelah terlalu banyak kesalahan sandi, kode, atau kredensial akun layanan. Tiap kegagalan berikutnya menggandakan jeda hingga 15 menit.",
    },
    "identity.credentialOverlapHours": {
      label: "Masa tumpang tindih saat rotasi kredensial akun layanan",
      description: "Batas jam berlakunya kredensial lama setelah yang baru diterbitkan. Rotasi hanya boleh memperpendek masa ini. Nilai 0 langsung membatalkannya.",
    },
    "identity.desktopAccess": {
      label: "Izinkan anggota menggunakan aplikasi desktop",
      description: "Jika aktif, anggota yang login di web dapat menghubungkan aplikasi desktop di komputernya, yang kemudian mendapat sesi atas nama anggota tersebut. Jika nonaktif, komputer tidak dapat dihubungkan dan aplikasi yang sudah terhubung berhenti berfungsi pada permintaan berikutnya.",
    },
    "identity.memberCanEditAvatar": {
      label: "Izinkan anggota mengubah foto profil sendiri",
      description: "Anggota dapat memilih potret bawaan, mengunggah foto (PNG, JPEG, GIF, atau WebP), atau memulihkan setelan default organisasi.",
    },
    "identity.memberCanEditName": {
      label: "Izinkan anggota mengubah nama tampilan sendiri",
      description: "Menentukan apakah nama dapat diubah di profil. Jika SSO atau penyediaan SCIM aktif, nama dikelola terpusat sampai admin secara tegas mengizinkan perubahan.",
    },
    "identity.ownSignIn": {
      label: "Izinkan login dengan sandi atau kunci sandi ruang kerja",
      description: "Jika nonaktif, akun yang ditautkan ke layanan login perusahaan hanya bisa masuk melalui layanan itu. Sandi dan kunci sandi ruang kerja ditolak disertai alasan. Akun lain tidak terpengaruh.",
    },
    "identity.providerBinding": {
      label: "Tautkan akun ke layanan login perusahaan",
      description: "Dengan address, saat pertama login lewat perusahaan, email terverifikasi yang cocok akan membuka akun anggota beserta file dan keanggotaannya. Dengan off, akun baru dibuat tanpa ditautkan.",
      options: { "off": "Jangan tautkan", "address": "Tautkan berdasarkan email terverifikasi" },
    },
    "identity.recoveryLinkMinutes": {
      label: "Masa berlaku tautan pemulihan lewat email",
      description: "Durasi dalam menit berlakunya tautan sekali pakai untuk pemulihan akun yang dikirim lewat email.",
    },
    "identity.scim.ownsDepartmentTree": {
      label: "SCIM mengelola hierarki departemen",
      description: "Jika diaktifkan dengan token penyediaan SCIM 2.0 aktif, sinkronisasi masuk SCIM mengelola struktur departemen. Admin tidak dapat membuat, mengedit, memindahkan, atau mengarsipkan departemen secara manual.",
    },
    "identity.platform.deliveryRetentionDays": {
      label: "Hari penyimpanan pengiriman chat",
      description: "Lama penyimpanan pengiriman chat bertanda tangan dan teks sebutan untuk organisasi ini.",
    },
    "identity.platform.linkLifetimeMinutes": {
      label: "Masa berlaku tautan akun chat (menit)",
      description: "Masa berlaku alamat konfirmasi sekali pakai pengirim. Default 10 menit sesuai RFC 6749 bagian 4.1.2.",
    },
    "identity.platform.taskInputHours": {
      label: "Waktu tunggu jawaban tugas chat (jam)",
      description: "Lama tugas Workspace Agent dari sebutan di platform chat menunggu jawaban sebelum dihentikan. Default 24 jam seperti sebutan di Chat (automation.mentionInputHours). Aplikasi Google Chat tidak memublikasikan durasi ini.",
    },
    "identity.grantDefault": {
      label: "Durasi izin default",
      description: "Durasi yang dipilih di awal saat memberi akses ke sumber daya.",
      options: { "once": "Sekali", "P1D": "1 hari", "P7D": "7 hari", "P30D": "30 hari", "P90D": "90 hari", "until_revoked": "Hingga dicabut" },
    },
    "identity.grantMaximum": {
      label: "Durasi maksimum izin sementara",
      description: "Jangka waktu terbatas terpanjang yang dapat dipilih.",
      options: { "once": "Sekali", "P1D": "1 hari", "P7D": "7 hari", "P30D": "30 hari", "P90D": "90 hari" },
    },
    "identity.grantUntilRevoked": {
      label: "Izinkan akses hingga dicabut",
      description: "Tawarkan izin tanpa batas waktu.",
    },
    "identity.grantAppRules": {
      label: "Durasi izin per aplikasi",
      description: "Tentukan ID, durasi default, batas waktu maksimum, dan izin akses hingga dicabut untuk tiap aplikasi.",
    },
    "identity.terminalTrustDefault": {
      label: "Durasi kepercayaan terminal default",
      description: "Durasi awal kepercayaan terminal untuk login program (PT1H, PT8H, P1D, P7D). Selama dipercaya, konfirmasi dilewati, tetapi tindakan terlarang tetap diblokir.",
      options: { "PT1H": "1 jam", "PT8H": "8 jam", "P1D": "1 hari", "P7D": "7 hari" },
    },
    "identity.terminalTrustMaximum": {
      label: "Durasi maksimum kepercayaan terminal",
      description: "Batas sejak terminal dipercaya (PT1H, PT8H, P1D, P7D). Memperpendeknya juga membatasi default dan kepercayaan aktif mulai panggilan berikutnya. off mencegah kepercayaan baru dan mengakhiri semua yang aktif.",
      options: { "PT1H": "1 jam", "PT8H": "8 jam", "P1D": "1 hari", "P7D": "7 hari", "off": "Nonaktif" },
    },
    "identity.appAccess": {
      label: "Aplikasi yang boleh digunakan",
      description: "any mengizinkan akses akun untuk aplikasi apa pun yang tidak diblokir admin. trusted hanya untuk aplikasi yang dipercaya admin.",
      options: { "any": "Semua aplikasi yang tidak diblokir", "trusted": "Hanya aplikasi tepercaya" },
    },
    "identity.taskCredentialMaxSeconds": {
      label: "Masa berlaku maksimum kredensial tugas dari sebutan",
      description: "Batas detik sejak pertukaran hingga kedaluwarsa, maksimal satu jam sesuai masa berlaku token akses.",
    },
    "identity.signingKeyRotationDays": {
      label: "Interval rotasi kunci penandatanganan token ID (hari)",
      description: "Jumlah hari satu kunci menandatangani token ID. Kunci baru dipublikasikan satu jam sebelumnya dan kunci lama tetap tersedia untuk memverifikasi token yang sudah ditandatangani.",
    },
    "identity.sessionMaxHours": {
      label: "Durasi sesi maksimum",
      description: "Jumlah jam hingga harus login lagi di organisasi ini. Setelan default Google Workspace adalah 14 hari (336 jam).",
    },
    "identity.appSessionMaxHours": {
      label: "Interval login ulang aplikasi terhubung (jam)",
      description: "Setelah batas waktu, aplikasi dalam identity.appSessionScope harus login lagi untuk memakai atau memperbarui token. Izin tetap berlaku. Default Google Cloud adalah 16 jam. Akun layanan dengan kredensial sendiri dikecualikan.",
    },
    "identity.appSessionScope": {
      label: "Aplikasi yang memerlukan login ulang berkala",
      description: "Dengan administration, hanya aplikasi berizin admin yang tercakup, seperti konsol dan alat Google Cloud. Yang lain mengikuti sesi web. Dengan all, semua tercakup tanpa perpanjangan untuk terminal tepercaya.",
      options: { "administration": "Aplikasi dengan izin admin", "all": "Semua aplikasi" },
    },
    "identity.appSessionTrustedExempt": {
      label: "Bebaskan aplikasi tepercaya dari login ulang",
      description: "Seperti di Google Cloud, aplikasi yang ditandai tepercaya oleh admin di kontrol akses aplikasi dapat dipakai hingga izin berakhir. Secara default nonaktif.",
    },
    "identity.secondStep": {
      label: "Verifikasi dua langkah saat login",
      description: "Jika wajib, gunakan sandi ruang kerja dan kode aplikasi autentikator atau kunci sandi. Siapkan saat login berikutnya jika belum. Jika opsional, tiap orang memilih kecuali grup mewajibkannya. Pengguna layanan login perusahaan tidak terpengaruh.",
      options: { "required": "Wajib", "optional": "Opsional" },
    },
    "identity.secondStepApplies": {
      label: "Terapkan verifikasi dua langkah untuk grup ini",
      description: "Secara default aktif. Seperti di Google Workspace, jika satu grup menonaktifkannya, anggotanya bebas dari kewajiban organisasi. Persyaratan kunci keamanan dari grup tetap berlaku.",
    },
    "identity.secondStepFrom": {
      label: "Tanggal mulai wajib verifikasi dua langkah",
      description: "Tanggal mulai dalam format YYYY-MM-DD. Jika kosong atau tidak valid, aturan langsung berlaku.",
    },
    "identity.secondStepEnrollmentDays": {
      label: "Batas hari penyiapan verifikasi dua langkah untuk anggota baru",
      description: "Jumlah hari setelah pembuatan akun untuk login tanpa langkah kedua atau kunci keamanan guna menyiapkannya. Seperti Google Workspace, default 0 tanpa masa tenggang.",
    },
    "identity.securityKey": {
      label: "Kunci keamanan saat login",
      description: "Jika wajib, gunakan kunci sandi yang tidak dapat dicadangkan atau disinkronkan. Sandi, kode, dan kunci tersinkron tidak cukup. Dapat diatur per grup. Pengguna layanan login perusahaan tidak terpengaruh.",
      options: { "required": "Wajib", "optional": "Opsional" },
    },
    "identity.passwordMinLength": {
      label: "Panjang sandi minimum",
      description: "Jumlah karakter minimum sandi ruang kerja organisasi. Seperti Google Workspace, default 8 dan bisa diatur hingga 100.",
    },
    "identity.passwordMaxLength": {
      label: "Panjang sandi maksimum",
      description: "Jumlah karakter maksimum sandi ruang kerja organisasi. Default 128.",
    },
    "identity.passwordStrong": {
      label: "Wajibkan sandi kuat",
      description: "Aktif secara default seperti di Google Workspace. Menolak sandi umum, sederhana, atau yang dibuat dari nama atau alamat email anggota, berapa pun panjangnya.",
    },
    "identity.passwordReuse": {
      label: "Izinkan penggunaan ulang sandi",
      description: "Secara default nonaktif. Jika nonaktif, sandi baru harus berbeda dari sandi saat ini dan semua sandi dalam riwayat.",
    },
    "identity.passwordHistory": {
      label: "Sandi yang diingat",
      description: "Jika penggunaan ulang dilarang, jumlah sandi yang tidak boleh diulang termasuk yang sekarang (1 hingga 24). Karena Google tidak memublikasikan nilai default, digunakan nilai Microsoft (24).",
    },
    "identity.passwordExpiryDays": {
      label: "Masa berlaku sandi (hari)",
      description: "Jumlah hari sejak sandi ditetapkan sebelum wajib diganti saat login berikutnya. Seperti Google Workspace, default 0, tidak pernah kedaluwarsa.",
    },
    "identity.passwordEnforceNextSignIn": {
      label: "Terapkan kebijakan sandi saat login berikutnya",
      description: "Jika aktif, anggota dengan panjang sandi yang tidak sesuai harus menggantinya saat login berikutnya. Jika nonaktif, kebijakan berlaku saat memilih sandi selanjutnya.",
    },
    "identity.requireEncryptedConnections": {
      label: "Wajibkan koneksi terenkripsi (HTTPS)",
      description: "Menolak login dan panggilan API tanpa TLS disertai alasan. X-Forwarded-Proto hanya dipercaya jika alamat proksi balik terdaftar di WORKSPACE_TRUSTED_PROXIES.",
    },
    "identity.browserRevokeSignInMinutes": {
      label: "Batas login ulang sebelum mencabut akses browser (menit)",
      description: "Jumlah menit setelah login untuk mencabut akses browser lain. Setelah itu, login kembali terlebih dahulu.",
    },
  },
  "vi-VN": {
    "identity.defaultAvatarStyle": {
      label: "Ảnh đại diện mặc định của thành viên",
      description: "Chọn ảnh đại diện cho thành viên chưa có ảnh hồ sơ.",
      options: { "portraits": "Ảnh chân dung 3D", "initials": "Chữ cái đầu của tên" },
    },
    "identity.administratorLinkHours": {
      label: "Thời hạn liên kết khôi phục do quản trị viên cấp",
      description: "Số giờ liên kết khôi phục dùng một lần do quản trị viên cấp có hiệu lực.",
    },
    "identity.credentialAttempts": {
      label: "Số lần đăng nhập sai trước khi bị giới hạn",
      description: "Số lần liên tiếp nhập sai mật khẩu, mã hoặc thông tin xác thực tài khoản dịch vụ trước khi tạm chặn. Giới hạn cho mỗi địa chỉ gấp mười lần.",
    },
    "identity.credentialLockoutSeconds": {
      label: "Thời gian chờ ban đầu sau quá nhiều lần thử sai",
      description: "Số giây chặn đăng nhập sau quá nhiều lần nhập sai mật khẩu, mã hoặc thông tin xác thực tài khoản dịch vụ. Mỗi lần sai tiếp theo tăng gấp đôi thời gian chờ, tối đa 15 phút.",
    },
    "identity.credentialOverlapHours": {
      label: "Thời gian hiệu lực song song khi thay thông tin xác thực tài khoản dịch vụ",
      description: "Số giờ tối đa thông tin cũ còn hiệu lực sau khi cấp thông tin mới. Mỗi lần thay chỉ có thể rút ngắn thời gian này. Đặt 0 để vô hiệu hóa ngay.",
    },
    "identity.desktopAccess": {
      label: "Cho phép thành viên dùng ứng dụng máy tính",
      description: "Khi bật, thành viên đã đăng nhập trên web có thể kết nối ứng dụng trên máy tính của mình và ứng dụng sẽ nhận phiên đăng nhập của chính họ. Khi tắt, không thể kết nối máy tính nào và các ứng dụng đã kết nối sẽ ngừng hoạt động ở yêu cầu tiếp theo.",
    },
    "identity.memberCanEditAvatar": {
      label: "Cho phép thành viên thay ảnh hồ sơ của mình",
      description: "Thành viên có thể chọn chân dung có sẵn, tải ảnh lên (PNG, JPEG, GIF hoặc WebP) hoặc khôi phục ảnh mặc định của tổ chức.",
    },
    "identity.memberCanEditName": {
      label: "Cho phép thành viên chỉnh sửa tên hiển thị của mình",
      description: "Cho phép sửa tên trong hồ sơ. Khi bật SSO hoặc cấp tài khoản qua SCIM, tên được quản lý tập trung trừ khi quản trị viên cho phép sửa một cách rõ ràng.",
    },
    "identity.ownSignIn": {
      label: "Cho phép đăng nhập bằng mật khẩu hoặc khoá truy cập của không gian làm việc",
      description: "Khi tắt, tài khoản đã liên kết với dịch vụ đăng nhập của công ty chỉ có thể đăng nhập qua dịch vụ đó. Mật khẩu và khoá truy cập của không gian làm việc bị từ chối kèm lý do. Các tài khoản khác không bị ảnh hưởng.",
    },
    "identity.providerBinding": {
      label: "Liên kết tài khoản với dịch vụ đăng nhập của công ty",
      description: "Với address, khi đăng nhập lần đầu qua công ty, nếu email đã xác minh trùng khớp thì dùng tài khoản của thành viên cùng các tệp và tư cách thành viên. Với off, tạo tài khoản mới không liên kết.",
      options: { "off": "Không liên kết", "address": "Liên kết theo địa chỉ email đã xác minh" },
    },
    "identity.recoveryLinkMinutes": {
      label: "Thời hạn liên kết khôi phục qua email",
      description: "Số phút liên kết khôi phục tài khoản dùng một lần gửi qua email có hiệu lực.",
    },
    "identity.scim.ownsDepartmentTree": {
      label: "SCIM quản lý cây phòng ban",
      description: "Khi bật và có mã cấp tài khoản SCIM 2.0 hợp lệ, đồng bộ SCIM đến quản lý cây phòng ban. Quản trị viên không thể tạo, sửa, di chuyển hay lưu trữ phòng ban theo cách thủ công.",
    },
    "identity.platform.deliveryRetentionDays": {
      label: "Số ngày lưu bản ghi gửi tin nhắn",
      description: "Thời gian lưu các lượt gửi tin nhắn đã ký và nội dung lượt nhắc của tổ chức.",
    },
    "identity.platform.linkLifetimeMinutes": {
      label: "Thời hạn liên kết tài khoản trò chuyện (phút)",
      description: "Thời hạn địa chỉ xác nhận dùng một lần của người gửi. Mặc định 10 phút theo mục 4.1.2 của RFC 6749.",
    },
    "identity.platform.taskInputHours": {
      label: "Số giờ tác vụ trò chuyện chờ trả lời",
      description: "Thời gian tác vụ Workspace Agent do lượt nhắc trên nền tảng trò chuyện tạo ra chờ người dùng trả lời trước khi dừng. Mặc định 24 giờ như trong Chat (automation.mentionInputHours). Ứng dụng Google Chat không công bố giá trị này.",
    },
    "identity.grantDefault": {
      label: "Thời hạn cấp quyền mặc định",
      description: "Thời hạn được chọn sẵn khi cấp quyền truy cập tài nguyên.",
      options: { "once": "Một lần", "P1D": "1 ngày", "P7D": "7 ngày", "P30D": "30 ngày", "P90D": "90 ngày", "until_revoked": "Đến khi thu hồi" },
    },
    "identity.grantMaximum": {
      label: "Thời hạn tối đa của quyền tạm thời",
      description: "Thời hạn hữu hạn dài nhất người dùng có thể chọn.",
      options: { "once": "Một lần", "P1D": "1 ngày", "P7D": "7 ngày", "P30D": "30 ngày", "P90D": "90 ngày" },
    },
    "identity.grantUntilRevoked": {
      label: "Cho phép cấp quyền đến khi thu hồi",
      description: "Cung cấp tùy chọn cấp quyền không thời hạn.",
    },
    "identity.grantAppRules": {
      label: "Thời hạn cấp quyền theo ứng dụng",
      description: "Chỉ định ID, thời hạn mặc định, giới hạn tối đa có thời hạn và có cho phép cấp đến khi thu hồi hay không cho từng ứng dụng.",
    },
    "identity.terminalTrustDefault": {
      label: "Thời hạn tin cậy thiết bị đầu cuối mặc định",
      description: "Thời hạn đề xuất khi tin cậy thiết bị đầu cuối để đăng nhập chương trình (PT1H, PT8H, P1D, P7D). Trong thời gian đó, bỏ qua yêu cầu xác nhận nhưng vẫn chặn thao tác bị cấm.",
      options: { "PT1H": "1 giờ", "PT8H": "8 giờ", "P1D": "1 ngày", "P7D": "7 ngày" },
    },
    "identity.terminalTrustMaximum": {
      label: "Thời hạn tin cậy thiết bị đầu cuối tối đa",
      description: "Tối đa kể từ lúc tin cậy thiết bị (PT1H, PT8H, P1D, P7D). Rút ngắn sẽ giảm cả mặc định và áp dụng cho quyền hiện có từ lần gọi sau. off ngăn cấp mới và chấm dứt mọi quyền tin cậy.",
      options: { "PT1H": "1 giờ", "PT8H": "8 giờ", "P1D": "1 ngày", "P7D": "7 ngày", "off": "Tắt" },
    },
    "identity.appAccess": {
      label: "Ứng dụng được phép dùng",
      description: "any cho phép cấp quyền truy cập tài khoản cho mọi ứng dụng quản trị viên không chặn. trusted chỉ cho phép ứng dụng họ tin cậy.",
      options: { "any": "Mọi ứng dụng không bị chặn", "trusted": "Chỉ ứng dụng đáng tin cậy" },
    },
    "identity.taskCredentialMaxSeconds": {
      label: "Thời hạn tối đa của thông tin xác thực tác vụ từ lượt nhắc",
      description: "Số giây tối đa từ lúc trao đổi đến khi hết hạn, trong giới hạn một giờ hiệu lực của mã truy cập.",
    },
    "identity.signingKeyRotationDays": {
      label: "Chu kỳ đổi khoá ký mã thông báo ID (ngày)",
      description: "Số ngày dùng một khoá để ký mã thông báo ID. Khoá mới được công bố trước một giờ và khoá cũ vẫn được công khai để xác minh các mã đã ký.",
    },
    "identity.sessionMaxHours": {
      label: "Thời lượng phiên tối đa",
      description: "Số giờ trước khi phải đăng nhập lại vào tổ chức này. Google Workspace mặc định là 14 ngày (336 giờ).",
    },
    "identity.appSessionMaxHours": {
      label: "Khoảng thời gian đăng nhập lại của ứng dụng đã kết nối (giờ)",
      description: "Khi hết hạn, ứng dụng trong identity.appSessionScope phải đăng nhập lại để dùng hoặc làm mới mã thông báo. Quyền đã cấp vẫn còn. Google Cloud mặc định là 16 giờ. Tài khoản dịch vụ dùng thông tin xác thực riêng không bị ảnh hưởng.",
    },
    "identity.appSessionScope": {
      label: "Ứng dụng cần đăng nhập lại định kỳ",
      description: "Với administration, chỉ áp dụng cho ứng dụng có quyền quản trị như bảng điều khiển và công cụ Google Cloud. Các ứng dụng khác theo phiên web. Với all, áp dụng cho mọi ứng dụng, kể cả thiết bị đầu cuối tin cậy mà không gia hạn.",
      options: { "administration": "Ứng dụng có quyền quản trị", "all": "Tất cả ứng dụng" },
    },
    "identity.appSessionTrustedExempt": {
      label: "Miễn đăng nhập lại cho ứng dụng đáng tin cậy",
      description: "Tương tự Google Cloud, ứng dụng được quản trị viên đánh dấu là đáng tin cậy trong phần kiểm soát truy cập có thể hoạt động đến khi hết quyền. Mặc định tắt.",
    },
    "identity.secondStep": {
      label: "Xác minh hai bước khi đăng nhập",
      description: "Nếu bắt buộc, cần mật khẩu không gian làm việc kèm mã từ ứng dụng xác thực hoặc dùng khoá truy cập. Ai chưa thiết lập phải làm ngay lần đăng nhập sau. Nếu không bắt buộc, mỗi người tự chọn trừ khi nhóm yêu cầu. Không ảnh hưởng đến người dùng dịch vụ đăng nhập của công ty.",
      options: { "required": "Bắt buộc", "optional": "Không bắt buộc" },
    },
    "identity.secondStepApplies": {
      label: "Áp dụng xác minh hai bước cho nhóm này",
      description: "Mặc định bật. Như trong Google Workspace, chỉ cần một nhóm tắt là thành viên được miễn dù tổ chức yêu cầu. Yêu cầu khoá bảo mật của nhóm vẫn áp dụng.",
    },
    "identity.secondStepFrom": {
      label: "Ngày bắt đầu bắt buộc xác minh hai bước",
      description: "Ngày bắt đầu theo định dạng YYYY-MM-DD. Áp dụng ngay nếu bỏ trống hoặc ngày không hợp lệ.",
    },
    "identity.secondStepEnrollmentDays": {
      label: "Số ngày cho thành viên mới thiết lập xác minh hai bước",
      description: "Số ngày sau khi tạo tài khoản cho phép đăng nhập mà không cần bước hai hoặc khoá bảo mật để thiết lập. Như Google Workspace, mặc định là 0, không có thời gian gia hạn.",
    },
    "identity.securityKey": {
      label: "Khoá bảo mật khi đăng nhập",
      description: "Nếu bắt buộc, phải dùng khoá truy cập không thể sao lưu hoặc đồng bộ. Mật khẩu, mã và khoá đã đồng bộ không đáp ứng yêu cầu. Có thể đặt theo nhóm. Không ảnh hưởng đến người dùng dịch vụ đăng nhập của công ty.",
      options: { "required": "Bắt buộc", "optional": "Không bắt buộc" },
    },
    "identity.passwordMinLength": {
      label: "Độ dài mật khẩu tối thiểu",
      description: "Số ký tự tối thiểu cho mật khẩu không gian làm việc của tổ chức. Mặc định là 8 như Google Workspace, có thể đặt tới 100.",
    },
    "identity.passwordMaxLength": {
      label: "Độ dài mật khẩu tối đa",
      description: "Số ký tự tối đa cho mật khẩu không gian làm việc của tổ chức. Mặc định là 128.",
    },
    "identity.passwordStrong": {
      label: "Bắt buộc dùng mật khẩu mạnh",
      description: "Mặc định bật như Google Workspace. Từ chối mật khẩu phổ biến, quá đơn giản hoặc ghép từ tên hay email thành viên bất kể độ dài.",
    },
    "identity.passwordReuse": {
      label: "Cho phép dùng lại mật khẩu",
      description: "Mặc định tắt. Khi tắt, mật khẩu mới không được trùng với mật khẩu hiện tại hoặc mật khẩu lưu trong lịch sử.",
    },
    "identity.passwordHistory": {
      label: "Mật khẩu được ghi nhớ",
      description: "Khi cấm dùng lại, số mật khẩu không được trùng, kể cả mật khẩu hiện tại (1 đến 24). Google không công bố giá trị mặc định nên dùng giá trị của Microsoft (24).",
    },
    "identity.passwordExpiryDays": {
      label: "Thời hạn mật khẩu (ngày)",
      description: "Số ngày từ khi đặt mật khẩu đến khi phải đổi ở lần đăng nhập tiếp theo. Như Google Workspace, mặc định là 0, không bao giờ hết hạn.",
    },
    "identity.passwordEnforceNextSignIn": {
      label: "Áp dụng chính sách mật khẩu ở lần đăng nhập sau",
      description: "Khi bật, thành viên có mật khẩu sai độ dài phải đổi ở lần đăng nhập sau. Khi tắt, chính sách áp dụng vào lần đặt mật khẩu kế tiếp.",
    },
    "identity.requireEncryptedConnections": {
      label: "Yêu cầu kết nối được mã hóa (HTTPS)",
      description: "Từ chối đăng nhập và lệnh gọi API không dùng TLS kèm lý do. Chỉ tin cậy X-Forwarded-Proto nếu địa chỉ proxy ngược có trong WORKSPACE_TRUSTED_PROXIES.",
    },
    "identity.browserRevokeSignInMinutes": {
      label: "Thời hạn đăng nhập lại khi thu hồi quyền trình duyệt (phút)",
      description: "Số phút sau khi đăng nhập có thể thu hồi quyền của trình duyệt khác. Quá hạn phải đăng nhập lại trước.",
    },
  },
  "ar-SA": {
    "identity.defaultAvatarStyle": {
      label: "الصورة الرمزية التلقائية للأعضاء",
      description: "اختر الصورة الرمزية للأعضاء الذين ليس لديهم صورة شخصية.",
      options: { "portraits": "صور شخصية ثلاثية الأبعاد", "initials": "الأحرف الأولى من الاسم" },
    },
    "identity.administratorLinkHours": {
      label: "صلاحية رابط الاسترداد الصادر عن المشرف",
      description: "مدة صلاحية رابط الاسترداد الذي يصدره المشرف بالساعات، ويُستخدم مرة واحدة.",
    },
    "identity.credentialAttempts": {
      label: "عدد المحاولات الفاشلة قبل إبطاء تسجيل الدخول إلى الحساب",
      description: "عدد الأخطاء المتتالية في كلمة المرور أو الرمز أو بيانات اعتماد حساب الخدمة قبل الحظر المؤقت. الحد لكل عنوان يعادل عشرة أضعاف هذا العدد.",
    },
    "identity.credentialLockoutSeconds": {
      label: "مهلة الانتظار الأولى بعد تكرار المحاولات الفاشلة",
      description: "مدة الحظر بالثواني بعد كثرة الأخطاء في كلمة المرور أو الرمز أو بيانات اعتماد حساب الخدمة. تتضاعف المهلة مع كل خطأ لاحق حتى 15 دقيقة.",
    },
    "identity.credentialOverlapHours": {
      label: "مدة تداخل بيانات اعتماد حساب الخدمة عند التدوير",
      description: "أقصى عدد للساعات التي تبقى فيها البيانات السابقة صالحة بعد إصدار الجديدة. يمكن تقصير المهلة فقط عند التدوير. تنتهي فورًا عند ضبطها على 0.",
    },
    "identity.desktopAccess": {
      label: "السماح للأعضاء باستخدام تطبيق الكمبيوتر",
      description: "عند التفعيل، يمكن للأعضاء الذين سجّلوا الدخول على الويب ربط التطبيق على أجهزة الكمبيوتر الخاصة بهم، فيحصل على جلسة باسمهم. عند الإيقاف، لا يمكن ربط أي كمبيوتر، وتتوقف التطبيقات المرتبطة عند طلبها التالي.",
    },
    "identity.memberCanEditAvatar": {
      label: "السماح للأعضاء بتغيير صورة ملفهم الشخصي",
      description: "يمكن للأعضاء اختيار صورة مضمّنة أو رفع صورة (PNG أو JPEG أو GIF أو WebP) أو استعادة صورة المؤسسة التلقائية.",
    },
    "identity.memberCanEditName": {
      label: "السماح للأعضاء بتعديل اسم العرض الخاص بهم",
      description: "يتيح تغيير الاسم في الملف الشخصي. عند تفعيل SSO أو توفير الحسابات عبر SCIM تظل الأسماء مُدارة مركزيًا إلى أن يسمح المشرف بالتعديل صراحةً.",
    },
    "identity.ownSignIn": {
      label: "السماح بتسجيل الدخول بكلمة مرور مساحة العمل أو مفتاح مرورها",
      description: "عند الإيقاف، لا تدخل الحسابات المرتبطة بخدمة تسجيل الدخول في الشركة إلا عبرها. تُرفض كلمة مرور مساحة العمل ومفتاح مرورها مع توضيح السبب. لا تتأثر الحسابات الأخرى.",
    },
    "identity.providerBinding": {
      label: "ربط الحسابات بخدمة تسجيل الدخول في الشركة",
      description: "عند اختيار address، إذا تطابق البريد الموثّق عند أول دخول عبر الشركة يُستخدم حساب العضو بملفاته وعضوياته. عند اختيار off يُنشأ حساب جديد بلا ربط.",
      options: { "off": "عدم الربط", "address": "الربط بالبريد الإلكتروني الموثّق" },
    },
    "identity.recoveryLinkMinutes": {
      label: "صلاحية رابط الاسترداد المرسل بالبريد",
      description: "مدة صلاحية رابط استرداد الحساب المرسل بالبريد بالدقائق، ويُستخدم مرة واحدة.",
    },
    "identity.scim.ownsDepartmentTree": {
      label: "إدارة شجرة الأقسام عبر SCIM",
      description: "عند التفعيل مع رمز توفير SCIM 2.0 نشط، تدير مزامنة SCIM الواردة شجرة الأقسام. لا يمكن للمشرفين إنشاء الأقسام أو تعديلها أو نقلها أو أرشفتها يدويًا.",
    },
    "identity.platform.deliveryRetentionDays": {
      label: "أيام الاحتفاظ بعمليات تسليم المحادثات",
      description: "مدة الاحتفاظ بعمليات تسليم المحادثات الموقّعة ونصوص الإشارات لهذه المؤسسة.",
    },
    "identity.platform.linkLifetimeMinutes": {
      label: "صلاحية رابط ربط حساب المحادثة بالدقائق",
      description: "فترة صلاحية رابط التأكيد لمرة واحدة للمتحدث. القيمة التلقائية 10 دقائق وفق القسم 4.1.2 من RFC 6749.",
    },
    "identity.platform.taskInputHours": {
      label: "عدد ساعات انتظار الإجابة لمهمة محادثة",
      description: "مدة انتظار مهمة Workspace Agent التي بدأت بإشارة على منصة محادثة لرد المستخدم قبل التوقف. المدة التلقائية 24 ساعة كما في Chat ‏(automation.mentionInputHours). لا تنشر تطبيقات Google Chat هذه المدة.",
    },
    "identity.grantDefault": {
      label: "مدة الإذن التلقائية",
      description: "المدة المحدّدة مسبقًا عند منح إذن الوصول إلى مورد.",
      options: { "once": "مرة واحدة", "P1D": "يوم واحد", "P7D": "7 أيام", "P30D": "30 يومًا", "P90D": "90 يومًا", "until_revoked": "حتى الإلغاء" },
    },
    "identity.grantMaximum": {
      label: "أقصى مدة للإذن المؤقت",
      description: "أطول مدة محدودة يمكن للمستخدم اختيارها.",
      options: { "once": "مرة واحدة", "P1D": "يوم واحد", "P7D": "7 أيام", "P30D": "30 يومًا", "P90D": "90 يومًا" },
    },
    "identity.grantUntilRevoked": {
      label: "السماح بمنح الإذن حتى إلغائه",
      description: "إتاحة أذونات دون حد زمني.",
    },
    "identity.grantAppRules": {
      label: "مدد الأذونات لكل تطبيق",
      description: "حدّد لكل تطبيق المعرّف والمدة التلقائية وأقصى مدة محدودة وإمكانية منح الإذن حتى إلغائه.",
    },
    "identity.terminalTrustDefault": {
      label: "مدة الثقة التلقائية في الطرفية",
      description: "مدة الثقة المقترحة للطرفية المستخدمة لتسجيل دخول برنامج (‎PT1H, PT8H, P1D, P7D‎). تتوقف طلبات التأكيد خلالها وتظل الإجراءات المحظورة ممنوعة.",
      options: { "PT1H": "ساعة واحدة", "PT8H": "8 ساعات", "P1D": "يوم واحد", "P7D": "7 أيام" },
    },
    "identity.terminalTrustMaximum": {
      label: "أقصى مدة للثقة في الطرفية",
      description: "الحد الأقصى منذ بدء الثقة (‎PT1H, PT8H, P1D, P7D‎). تقليصه يقلّص المدة التلقائية والثقة القائمة من الاستدعاء التالي. يمنع off أي ثقة جديدة وينهي كل الثقة الحالية.",
      options: { "PT1H": "ساعة واحدة", "PT8H": "8 ساعات", "P1D": "يوم واحد", "P7D": "7 أيام", "off": "إيقاف" },
    },
    "identity.appAccess": {
      label: "التطبيقات المسموح بها",
      description: "يتيح any منح أي تطبيق لم يحظره المشرفون حق الوصول إلى الحساب. يقتصر trusted على التطبيقات التي يثق بها المشرفون.",
      options: { "any": "جميع التطبيقات غير المحظورة", "trusted": "التطبيقات الموثوقة فقط" },
    },
    "identity.taskCredentialMaxSeconds": {
      label: "أقصى مدة لصلاحية بيانات اعتماد مهمة الإشارة",
      description: "أقصى عدد للثواني بين التبادل وانتهاء الصلاحية، ضمن مدة صلاحية رمز الوصول البالغة ساعة واحدة.",
    },
    "identity.signingKeyRotationDays": {
      label: "فترة تدوير مفتاح توقيع رموز ID بالأيام",
      description: "عدد أيام توقيع رموز ID بالمفتاح نفسه. يُنشر المفتاح الجديد قبل ساعة من التبديل ويظل السابق منشورًا للتحقق من الرموز الموقّعة.",
    },
    "identity.sessionMaxHours": {
      label: "أقصى مدة للجلسة",
      description: "عدد الساعات حتى يلزم تسجيل الدخول مجددًا إلى هذه المؤسسة. الإعداد التلقائي في Google Workspace هو 14 يومًا (336 ساعة).",
    },
    "identity.appSessionMaxHours": {
      label: "الفاصل بين عمليات تسجيل الدخول للتطبيقات المرتبطة بالساعات",
      description: "بعد انقضاء المهلة يلزم تسجيل الدخول مجددًا لتطبيقات identity.appSessionScope لاستخدام الرموز أو تجديدها. تبقى الأذونات سارية. المدة التلقائية في Google Cloud هي 16 ساعة. تُستثنى حسابات الخدمة ذات بيانات الاعتماد الخاصة بها.",
    },
    "identity.appSessionScope": {
      label: "التطبيقات التي تتطلب تسجيل الدخول دوريًا",
      description: "يقتصر administration على التطبيقات الممنوحة صلاحيات الإدارة مثل وحدة تحكم Google Cloud وأدواتها. تتبع التطبيقات الأخرى جلسة الويب. يشمل all جميع التطبيقات بلا تمديد للأجهزة الطرفية الموثوقة.",
      options: { "administration": "التطبيقات ذات صلاحيات الإدارة", "all": "جميع التطبيقات" },
    },
    "identity.appSessionTrustedExempt": {
      label: "إعفاء التطبيقات الموثوقة من تسجيل الدخول مجددًا",
      description: "كما في Google Cloud، تستمر التطبيقات التي يحدّد المشرفون أنها موثوقة في إعدادات التحكم بالوصول حتى انتهاء التفويض. الخيار متوقف تلقائيًا.",
    },
    "identity.secondStep": {
      label: "التحقق بخطوتين عند تسجيل الدخول",
      description: "عند الإلزام، يلزم استخدام كلمة مرور مساحة العمل مع رمز من تطبيق المصادقة أو استخدام مفتاح مرور. يجب إتمام الإعداد عند الدخول التالي. عند جعله اختياريًا يقرّر كل شخص ما لم تُلزمه مجموعة. لا يتأثر من يستخدم خدمة تسجيل الدخول في الشركة.",
      options: { "required": "مطلوب", "optional": "اختياري" },
    },
    "identity.secondStepApplies": {
      label: "تطبيق التحقق بخطوتين على هذه المجموعة",
      description: "مفعّل تلقائيًا. كما في Google Workspace، يؤدي إيقافه في أي مجموعة إلى إعفاء أعضائها حتى إن فرضته المؤسسة. يظل شرط مفتاح الأمان الذي تفرضه المجموعة ساريًا.",
    },
    "identity.secondStepFrom": {
      label: "تاريخ بدء إلزام التحقق بخطوتين",
      description: "تاريخ البدء بتنسيق YYYY-MM-DD. يسري الشرط فورًا إذا كان التاريخ فارغًا أو غير صالح.",
    },
    "identity.secondStepEnrollmentDays": {
      label: "مهلة إعداد التحقق بخطوتين للأعضاء الجدد بالأيام",
      description: "عدد الأيام بعد إنشاء الحساب التي يمكن فيها الدخول دون خطوة ثانية أو مفتاح أمان لإتمام الإعداد. كما في Google Workspace، القيمة التلقائية 0 بلا مهلة.",
    },
    "identity.securityKey": {
      label: "مفتاح الأمان عند تسجيل الدخول",
      description: "عند الإلزام، يجب استخدام مفتاح مرور لا يمكن نسخه احتياطيًا أو مزامنته. لا تكفي كلمة مرور أو رمز أو مفتاح متزامن. يمكن ضبطه لكل مجموعة. لا يتأثر من يستخدم خدمة تسجيل الدخول في الشركة.",
      options: { "required": "مطلوب", "optional": "اختياري" },
    },
    "identity.passwordMinLength": {
      label: "الحد الأدنى لطول كلمة المرور",
      description: "أقل عدد من الأحرف لكلمة مرور مساحة عمل المؤسسة. القيمة التلقائية 8 كما في Google Workspace، ويمكن رفعها إلى 100.",
    },
    "identity.passwordMaxLength": {
      label: "الحد الأقصى لطول كلمة المرور",
      description: "أقصى عدد من الأحرف لكلمة مرور مساحة عمل المؤسسة. القيمة التلقائية 128.",
    },
    "identity.passwordStrong": {
      label: "فرض كلمات مرور قوية",
      description: "مفعّل تلقائيًا كما في Google Workspace. يرفض كلمات المرور الشائعة أو البسيطة أو المكوّنة من اسم العضو أو بريده الإلكتروني مهما كان طولها.",
    },
    "identity.passwordReuse": {
      label: "السماح بإعادة استخدام كلمات المرور",
      description: "متوقف تلقائيًا. عند الإيقاف، يجب أن تختلف كلمة المرور الجديدة عن الحالية وعن الكلمات المحفوظة في السجل.",
    },
    "identity.passwordHistory": {
      label: "كلمات المرور المحفوظة",
      description: "عند منع إعادة الاستخدام، عدد كلمات المرور المستبعدة بما فيها الحالية (من 1 إلى 24). لا تنشر Google قيمة تلقائية، لذا تُستخدم قيمة Microsoft وهي 24.",
    },
    "identity.passwordExpiryDays": {
      label: "مدة صلاحية كلمة المرور بالأيام",
      description: "عدد الأيام من تعيين كلمة المرور حتى يلزم تغييرها عند الدخول التالي. كما في Google Workspace، القيمة التلقائية 0 أي بلا انتهاء.",
    },
    "identity.passwordEnforceNextSignIn": {
      label: "فرض سياسة كلمات المرور عند الدخول التالي",
      description: "عند التفعيل يجب تغيير كلمة المرور المخالفة لشرط الطول عند الدخول التالي. عند الإيقاف تسري السياسة عند تعيين كلمة مرور جديدة.",
    },
    "identity.requireEncryptedConnections": {
      label: "اشتراط اتصالات مشفّرة (HTTPS)",
      description: "يرفض تسجيل الدخول وطلبات API دون TLS مع توضيح السبب. لا يُعتدّ بقيمة X-Forwarded-Proto إلا إذا ورد عنوان الوكيل العكسي في WORKSPACE_TRUSTED_PROXIES.",
    },
    "identity.browserRevokeSignInMinutes": {
      label: "مهلة إعادة تسجيل الدخول لإلغاء وصول متصفّح بالدقائق",
      description: "عدد الدقائق التي يمكن خلالها إلغاء وصول متصفّح آخر بعد الدخول. بعد ذلك يلزم تسجيل الدخول مجددًا أولًا.",
    },
  },
  "fa-IR": {
    "identity.defaultAvatarStyle": {
      label: "تصویر پیش‌فرض اعضا",
      description: "نمایهٔ اعضای بدون عکس را انتخاب کنید.",
      options: { "portraits": "تصاویر سه‌بعدی", "initials": "حروف اول نام" },
    },
    "identity.administratorLinkHours": {
      label: "اعتبار پیوند بازیابی صادرشده توسط مدیر",
      description: "مدت اعتبار پیوند بازیابی یک‌بارمصرف مدیر به ساعت.",
    },
    "identity.credentialAttempts": {
      label: "تعداد ورودهای ناموفق پیش از ایجاد وقفه برای حساب",
      description: "تعداد خطاهای پیاپی در گذرواژه، کد یا اطلاعات ورود حساب سرویس پیش از مسدودسازی موقت. سقف هر نشانی ده برابر این مقدار است.",
    },
    "identity.credentialLockoutSeconds": {
      label: "وقفهٔ نخست پس از تلاش‌های ناموفق زیاد",
      description: "مدت مسدودی به ثانیه پس از خطاهای زیاد در گذرواژه، کد یا اطلاعات ورود حساب سرویس. با هر خطای بعدی این زمان دو برابر می‌شود، تا سقف 15 دقیقه.",
    },
    "identity.credentialOverlapHours": {
      label: "مدت هم‌پوشانی هنگام تعویض اطلاعات ورود حساب سرویس",
      description: "حداکثر ساعت اعتبار اطلاعات قبلی پس از صدور اطلاعات جدید. هنگام تعویض فقط می‌توان این زمان را کوتاه‌تر کرد. 0 آن‌ها را بلافاصله باطل می‌کند.",
    },
    "identity.desktopAccess": {
      label: "اجازه به اعضا برای استفاده از برنامهٔ دسکتاپ",
      description: "اگر روشن باشد، عضوی که در وب وارد شده است می‌تواند برنامهٔ دسکتاپ رایانهٔ خود را متصل کند و برنامه نشستی به نام او می‌گیرد. اگر خاموش باشد، هیچ رایانه‌ای متصل نمی‌شود و برنامه‌های متصل از درخواست بعدی کار نمی‌کنند.",
    },
    "identity.memberCanEditAvatar": {
      label: "اجازه به اعضا برای تغییر عکس نمایهٔ خود",
      description: "اعضا می‌توانند یک چهرهٔ آماده انتخاب کنند، عکس (PNG، JPEG، GIF یا WebP) بارگذاری کنند یا تصویر پیش‌فرض سازمان را بازگردانند.",
    },
    "identity.memberCanEditName": {
      label: "اجازه به اعضا برای تغییر نام نمایشی خود",
      description: "امکان تغییر نام در نمایه را تعیین می‌کند. اگر SSO یا ایجاد حساب با SCIM فعال باشد، نام‌ها به‌صورت مرکزی مدیریت می‌شوند تا مدیر صریحاً اجازهٔ تغییر بدهد.",
    },
    "identity.ownSignIn": {
      label: "اجازهٔ ورود با گذرواژه یا کلید عبور فضای کاری",
      description: "با خاموش کردن، حساب‌های متصل به سرویس ورود شرکت فقط از همان راه وارد می‌شوند. گذرواژه و کلید عبور فضای کاری با ذکر دلیل رد می‌شوند. حساب‌های دیگر تغییری نمی‌کنند.",
    },
    "identity.providerBinding": {
      label: "اتصال حساب‌ها به سرویس ورود شرکت",
      description: "با address، اگر ایمیل تأییدشده در نخستین ورود از طریق شرکت مطابقت داشته باشد، حساب عضو با پرونده‌ها و عضویت‌هایش استفاده می‌شود. با off حساب تازه‌ای بدون پیوند ساخته می‌شود.",
      options: { "off": "بدون اتصال", "address": "اتصال با ایمیل تأییدشده" },
    },
    "identity.recoveryLinkMinutes": {
      label: "اعتبار پیوند بازیابی ایمیلی",
      description: "مدت اعتبار پیوند یک‌بارمصرف بازیابی حساب که ایمیل می‌شود، به دقیقه.",
    },
    "identity.scim.ownsDepartmentTree": {
      label: "مدیریت درخت بخش‌ها با SCIM",
      description: "با فعال‌سازی و وجود توکن معتبر تأمین SCIM 2.0، همگام‌سازی ورودی SCIM درخت بخش‌ها را مدیریت می‌کند. مدیران نمی‌توانند بخش‌ها را دستی ایجاد، ویرایش، جابه‌جا یا بایگانی کنند.",
    },
    "identity.platform.deliveryRetentionDays": {
      label: "روزهای نگهداری سوابق تحویل گفت‌وگو",
      description: "مدت نگهداری سوابق امضاشدهٔ تحویل گفت‌وگو و متن اشاره‌ها برای این سازمان.",
    },
    "identity.platform.linkLifetimeMinutes": {
      label: "مدت اعتبار پیوند اتصال حساب گفت‌وگو به دقیقه",
      description: "مدت اعتبار نشانی تأیید یک‌بارمصرف فرستنده. پیش‌فرض ۱۰ دقیقه مطابق بخش 4.1.2 از RFC 6749 است.",
    },
    "identity.platform.taskInputHours": {
      label: "مدت انتظار پاسخ کار گفت‌وگو به ساعت",
      description: "مدتی که کار Workspace Agent پس از اشاره در یک پیام‌رسان پیش از توقف منتظر پاسخ کاربر می‌ماند. پیش‌فرض ۲۴ ساعت مانند Chat است (‎automation.mentionInputHours‎). برنامه‌های Google Chat این مقدار را اعلام نکرده‌اند.",
    },
    "identity.grantDefault": {
      label: "مدت پیش‌فرض مجوز",
      description: "مدت از پیش انتخاب‌شده هنگام اعطای دسترسی به منبع.",
      options: { "once": "یک بار", "P1D": "۱ روز", "P7D": "۷ روز", "P30D": "۳۰ روز", "P90D": "۹۰ روز", "until_revoked": "تا زمان لغو" },
    },
    "identity.grantMaximum": {
      label: "حداکثر مدت مجوز موقت",
      description: "بلندترین دورهٔ محدود قابل انتخاب.",
      options: { "once": "یک بار", "P1D": "۱ روز", "P7D": "۷ روز", "P30D": "۳۰ روز", "P90D": "۹۰ روز" },
    },
    "identity.grantUntilRevoked": {
      label: "اجازهٔ اعطای مجوز تا زمان لغو",
      description: "ارائهٔ مجوزهای بدون محدودیت زمانی.",
    },
    "identity.grantAppRules": {
      label: "مدت مجوزها برای هر برنامه",
      description: "برای هر برنامه شناسه، مدت پیش‌فرض، بیشترین مدت محدود و امکان اعطای مجوز تا زمان لغو را مشخص کنید.",
    },
    "identity.terminalTrustDefault": {
      label: "مدت پیش‌فرض اعتماد به پایانه",
      description: "مدت پیشنهادی اعتماد به پایانه‌ای که برای ورود برنامه استفاده می‌شود (‎PT1H, PT8H, P1D, P7D‎). در این مدت تأیید خواسته نمی‌شود و کارهای ممنوع همچنان مسدود می‌مانند.",
      options: { "PT1H": "۱ ساعت", "PT8H": "۸ ساعت", "P1D": "۱ روز", "P7D": "۷ روز" },
    },
    "identity.terminalTrustMaximum": {
      label: "حداکثر مدت اعتماد به پایانه",
      description: "حداکثر زمان از آغاز اعتماد (‎PT1H, PT8H, P1D, P7D‎). کاهش آن زمان پیش‌فرض را هم کم می‌کند و از فراخوانی بعدی بر اعتمادهای موجود اعمال می‌شود. off جلوی اعتماد جدید را می‌گیرد و همهٔ موارد فعلی را پایان می‌دهد.",
      options: { "PT1H": "۱ ساعت", "PT8H": "۸ ساعت", "P1D": "۱ روز", "P7D": "۷ روز", "off": "خاموش" },
    },
    "identity.appAccess": {
      label: "برنامه‌های مجاز",
      description: "با any می‌توان دسترسی حساب را به هر برنامه‌ای که مدیران مسدود نکرده‌اند داد. trusted فقط برنامه‌های مورد اعتماد مدیران را مجاز می‌کند.",
      options: { "any": "همهٔ برنامه‌های مسدودنشده", "trusted": "فقط برنامه‌های مورد اعتماد" },
    },
    "identity.taskCredentialMaxSeconds": {
      label: "حداکثر اعتبار مجوز کار ناشی از اشاره",
      description: "حداکثر زمان از مبادله تا انقضا به ثانیه، در محدودهٔ اعتبار یک‌ساعتهٔ توکن دسترسی.",
    },
    "identity.signingKeyRotationDays": {
      label: "دورهٔ تعویض کلید امضای توکن ID به روز",
      description: "تعداد روزهای امضای توکن‌های ID با یک کلید. کلید جدید یک ساعت زودتر منتشر می‌شود و کلید قبلی برای بررسی توکن‌های امضاشده در دسترس می‌ماند.",
    },
    "identity.sessionMaxHours": {
      label: "حداکثر مدت نشست",
      description: "تعداد ساعت تا ورود دوباره به این سازمان. مقدار پیش‌فرض در Google Workspace برابر 14 روز (336 ساعت) است.",
    },
    "identity.appSessionMaxHours": {
      label: "فاصلهٔ ورود دوباره به برنامه‌های متصل به ساعت",
      description: "پس از پایان مهلت، برنامه‌های identity.appSessionScope برای استفاده یا نوسازی توکن‌ها به ورود دوباره نیاز دارند. مجوزها حفظ می‌شوند. پیش‌فرض Google Cloud برابر 16 ساعت است. حساب‌های سرویس با اطلاعات ورود جداگانه مستثنا هستند.",
    },
    "identity.appSessionScope": {
      label: "برنامه‌های نیازمند ورود دوره‌ای",
      description: "گزینهٔ administration فقط برنامه‌های دارای مجوز مدیریت مانند کنسول و ابزارهای Google Cloud را در بر می‌گیرد. سایر برنامه‌ها تابع نشست وب‌اند. گزینهٔ all شامل همه است و اعتماد به پایانه مهلت را بیشتر نمی‌کند.",
      options: { "administration": "برنامه‌های دارای مجوز مدیریت", "all": "همهٔ برنامه‌ها" },
    },
    "identity.appSessionTrustedExempt": {
      label: "معافیت برنامه‌های مورد اعتماد از ورود دوباره",
      description: "مانند Google Cloud، برنامه‌هایی که مدیران در کنترل دسترسی قابل اعتماد می‌دانند تا پایان اعتبار مجوز کار می‌کنند. پیش‌فرض خاموش است.",
    },
    "identity.secondStep": {
      label: "تأیید دومرحله‌ای هنگام ورود",
      description: "در حالت الزامی، گذرواژهٔ فضای کاری و کد برنامهٔ تأیید هویت یا یک کلید عبور لازم است. اگر تنظیم نشده، باید در ورود بعدی تنظیم شود. در حالت اختیاری هرکس تصمیم می‌گیرد مگر گروه آن را الزامی کند. این تنظیم بر کاربران سرویس ورود شرکت اثری ندارد.",
      options: { "required": "الزامی", "optional": "اختیاری" },
    },
    "identity.secondStepApplies": {
      label: "اعمال تأیید دومرحله‌ای برای این گروه",
      description: "پیش‌فرض روشن است. مانند Google Workspace، خاموش کردن در هر گروه اعضا را از الزام سازمان معاف می‌کند. الزام گروه به استفاده از کلید امنیتی پابرجاست.",
    },
    "identity.secondStepFrom": {
      label: "تاریخ آغاز الزام تأیید دومرحله‌ای",
      description: "تاریخ شروع به قالب YYYY-MM-DD. در صورت خالی یا نامعتبر بودن تاریخ، الزام فوری است.",
    },
    "identity.secondStepEnrollmentDays": {
      label: "مهلت تنظیم تأیید دومرحله‌ای برای اعضای جدید به روز",
      description: "تعداد روزهای پس از ایجاد حساب که برای تنظیم می‌توان بدون مرحلهٔ دوم یا کلید امنیتی وارد شد. مانند Google Workspace، پیش‌فرض 0 و بدون مهلت است.",
    },
    "identity.securityKey": {
      label: "کلید امنیتی هنگام ورود",
      description: "در حالت الزامی باید از کلید عبوری استفاده شود که پشتیبان‌گیری یا همگام‌سازی نمی‌شود. گذرواژه، کد یا کلید همگام‌شده کافی نیست. برای هر گروه قابل تنظیم است. این تنظیم بر کاربران سرویس ورود شرکت اثری ندارد.",
      options: { "required": "الزامی", "optional": "اختیاری" },
    },
    "identity.passwordMinLength": {
      label: "حداقل طول گذرواژه",
      description: "حداقل تعداد نویسه‌های گذرواژهٔ فضای کاری سازمان. پیش‌فرض مانند Google Workspace برابر 8 و تا 100 قابل تنظیم است.",
    },
    "identity.passwordMaxLength": {
      label: "حداکثر طول گذرواژه",
      description: "حداکثر تعداد نویسه‌های گذرواژهٔ فضای کاری سازمان. پیش‌فرض 128 است.",
    },
    "identity.passwordStrong": {
      label: "الزام گذرواژهٔ قوی",
      description: "مانند Google Workspace به‌طور پیش‌فرض روشن است. گذرواژه‌های رایج، ساده یا ساخته‌شده از نام یا ایمیل عضو با هر طولی رد می‌شوند.",
    },
    "identity.passwordReuse": {
      label: "اجازهٔ استفادهٔ دوباره از گذرواژه",
      description: "پیش‌فرض خاموش است. در این حالت گذرواژهٔ جدید باید با گذرواژهٔ کنونی و موارد ذخیره‌شده در سابقه فرق داشته باشد.",
    },
    "identity.passwordHistory": {
      label: "گذرواژه‌های به‌خاطرسپرده‌شده",
      description: "در صورت منع استفادهٔ دوباره، شمار گذرواژه‌های ممنوع با احتساب گذرواژهٔ کنونی (1 تا 24). چون Google پیش‌فرضی اعلام نکرده، مقدار Microsoft یعنی 24 استفاده می‌شود.",
    },
    "identity.passwordExpiryDays": {
      label: "اعتبار گذرواژه به روز",
      description: "تعداد روزهای پس از تعیین گذرواژه تا الزام تغییر آن در ورود بعدی. مانند Google Workspace پیش‌فرض 0 و بدون انقضاست.",
    },
    "identity.passwordEnforceNextSignIn": {
      label: "اجرای سیاست گذرواژه در ورود بعدی",
      description: "اگر روشن باشد، گذرواژه با طول نامعتبر باید در ورود بعدی تغییر کند. در غیر این صورت سیاست هنگام تعیین گذرواژهٔ بعدی اجرا می‌شود.",
    },
    "identity.requireEncryptedConnections": {
      label: "الزام اتصال رمزگذاری‌شده (HTTPS)",
      description: "ورود و فراخوانی API بدون TLS با ذکر دلیل رد می‌شود. X-Forwarded-Proto فقط وقتی پذیرفته می‌شود که نشانی پراکسی معکوس در WORKSPACE_TRUSTED_PROXIES باشد.",
    },
    "identity.browserRevokeSignInMinutes": {
      label: "مهلت ورود دوباره برای لغو دسترسی مرورگر به دقیقه",
      description: "تعداد دقایق پس از ورود که می‌توان دسترسی مرورگر دیگری را لغو کرد. پس از آن ابتدا باید دوباره وارد شوید.",
    },
  },
} satisfies Record<string, typeof zhCN>;
