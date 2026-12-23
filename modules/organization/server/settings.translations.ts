import type { SettingTranslation } from "@open-workspace/core/configuration";
import zhCN from "./settings.zh-CN.ts";

export default {
  "zh-CN": zhCN,
  "zh-TW": {
    "organization.welcomeLine": {
      label: "新成員歡迎詞",
      description: "新成員加入時，以純文字顯示組織撰寫的歡迎詞。",
    },
    "organization.welcomeSkills": {
      label: "推薦給新成員的技能",
      description: "按顯示順序列出要介紹的已發布組織技能 ID。成員只會看到自己能用的技能。",
    },
    "organization.trustedDomainsOnly": {
      label: "僅與受信任的網域進行外部協作",
      description: "開啟後，與訪客共用檔案、邀請訪客和傳送外部訊息時，僅限組織已驗證的網域及信任清單中的合作夥伴網域。",
    },
    "organization.welcomeSkillDepartments": {
      label: "依部門推薦新成員技能",
      description: "以 JSON 物件將已發布的組織技能 ID 對應至部門 ID 陣列，例如 {\"skill-1\":[\"dept-fin\"]}。只有指定部門及其下屬部門的成員會看到對應技能。未指定部門的推薦技能仍對所有人顯示。",
    },
    "organization.departmentDepthLimit": {
      label: "部門階層上限",
      description: "組織的部門層級上限為 1 到 50 層，預設為 15 層（Feishu 的上限）。若建立或移動部門會使其本身或任一下屬部門超出上限，系統會拒絕操作。",
    },
    "organization.directoryVisibility": {
      label: "通訊錄中的部門可見範圍",
      description: "指定成員可透過通訊錄介面、API、MCP 和匯出功能瀏覽哪些部門。可依組織、部門或群組例外設定（DEP-021）。",
      options: { "everyone": "機構內的所有部門", "own_and_descendants": "僅限自己所屬的部門及其子部門", "selected_departments": "僅限選取的部門" },
    },
    "organization.directoryVisibleDepartments": {
      label: "通訊錄中可見的部門",
      description: "通訊錄僅顯示指定部門時，填入成員可見的部門 ID。其下屬部門也會顯示。",
    },
    "organization.groups.memberCreation": {
      label: "可建立群組的人員",
      description: "允許一般成員建立業務群組與郵寄清單（members），或僅允許組織管理員建立（admins_only）。",
      options: { "admins_only": "僅限系統管理員", "members": "所有成員" },
    },
    "organization.seatLimit": {
      label: "組織授權席次上限",
      description: "授權成員人數上限（1 至 300）。訪客、已停權成員及示範成員不占用席次。",
    },
    "organization.seatEnforcement": {
      label: "席次上限執行方式",
      description: "組織席次用完時，禁止新增或重新啟用非訪客成員（hard），或允許超額並發出容量警示（soft）。",
      options: { "hard": "強制限制（禁止超額新增席次）", "soft": "彈性限制（允許超額並警示）" },
    },
    "organization.seatWarningPercent": {
      label: "席次使用率警示門檻（%）",
      description: "授權席次使用率達到此百分比（50–99）就會顯示警告。",
    },
    "organization.directorySharing": {
      label: "員工通訊錄共用",
      description: "設定是否允許非管理員成員搜尋和瀏覽機構通訊錄。",
      options: { "enabled": "啟用（成員可瀏覽組織通訊錄）", "disabled": "停用（非管理員只能看到自己）" },
    },
    "organization.directoryExternalSharing": {
      label: "對外共用通訊錄",
      description: "指定外部訪客在共用文件、即時通訊或活動中可以看到哪些協作成員的個人資料。",
      options: { "none": "僅姓名（對訪客隱藏電子郵件地址與詳細資料）", "organization_users": "共同協作的組織成員（姓名、電子郵件、職稱、部門）", "all_contacts": "所有共用聯絡人及可見欄位" },
    },
    "organization.directoryVisibleFields": {
      label: "通訊錄可見的個人資料欄位",
      description: "其他成員在通訊錄名片上看得到的個人資料欄位：title, department, manager, phone, location, employeeId, costCenter, customAttributes。",
    },
    "organization.directoryEditableFields": {
      label: "成員可自行編輯的通訊錄欄位",
      description: "成員可在自己的通訊錄個人資料中編輯的欄位：reading, title, phone, location。",
    },
    "organization.privacy.minimumGroupSize": {
      label: "人員報表的最小群體人數",
      description: "群體達到此人數後，資訊主頁和報表才會顯示彙總指標。預設為 10 人，最低為 5 人。",
    },
    "organization.departed.showAvatar": {
      label: "顯示離職成員最後的個人相片",
      description: "開啟後，歷史記錄和個人名片會以灰階顯示已離職且資料尚未清除的成員最後一張相片。關閉時改用姓名首字頭像。",
    },
  },
  "zh-HK": {
    "organization.welcomeLine": {
      label: "新成員歡迎辭",
      description: "新成員加入時，以純文字顯示機構撰寫的歡迎辭。",
    },
    "organization.welcomeSkills": {
      label: "推薦給新成員的技能",
      description: "按顯示次序列出要介紹的已發佈機構技能 ID。成員只會看到自己可使用的技能。",
    },
    "organization.trustedDomainsOnly": {
      label: "只與受信任的網域進行外部協作",
      description: "啟用後，與訪客共用檔案、邀請訪客和傳送外部訊息時，只限機構已驗證的網域及受信任清單上的合作夥伴網域。",
    },
    "organization.welcomeSkillDepartments": {
      label: "按部門推薦新成員技能",
      description: "以 JSON 物件將已發佈的機構技能 ID 對應至部門 ID 陣列，例如 {\"skill-1\":[\"dept-fin\"]}。只有指定部門及其下屬部門的成員會看到對應技能。未指定部門的推薦技能仍會向所有人顯示。",
    },
    "organization.departmentDepthLimit": {
      label: "部門階層上限",
      description: "機構的部門層級上限為 1 至 50 層，預設為 15 層（Feishu 的上限）。如建立或移動部門會令該部門或任何下屬部門超出上限，系統會拒絕操作。",
    },
    "organization.directoryVisibility": {
      label: "通訊錄中的部門可見範圍",
      description: "指定成員可透過通訊錄介面、API、MCP 和匯出功能瀏覽哪些部門。可按機構、部門或群組例外設定（DEP-021）。",
      options: { "everyone": "機構內的所有部門", "own_and_descendants": "只限自己所屬的部門及其下屬部門", "selected_departments": "只限所選部門" },
    },
    "organization.directoryVisibleDepartments": {
      label: "通訊錄中可見的部門",
      description: "通訊錄僅顯示指定部門時，填入成員可見的部門 ID。其下屬部門也會顯示。",
    },
    "organization.groups.memberCreation": {
      label: "誰可以建立群組",
      description: "允許一般成員建立業務群組與郵件通訊群組（members），或只允許機構管理員建立（admins_only）。",
      options: { "admins_only": "只限系統管理員", "members": "所有成員" },
    },
    "organization.seatLimit": {
      label: "機構授權席位上限",
      description: "授權成員人數上限（1 至 300）。訪客、已暫停使用的成員及示範成員不佔用席位。",
    },
    "organization.seatEnforcement": {
      label: "席位上限執行方式",
      description: "機構席位用完時，禁止新增或重新啟用非訪客成員（hard），或允許超額並發出容量警告（soft）。",
      options: { "hard": "強制限制（禁止超額新增席位）", "soft": "彈性限制（允許超額並警告）" },
    },
    "organization.seatWarningPercent": {
      label: "席位使用率警告門檻（%）",
      description: "授權席位使用率達到此百分比（50–99）就會顯示警告。",
    },
    "organization.directorySharing": {
      label: "員工通訊錄共用",
      description: "設定是否允許非管理員成員搜尋及瀏覽機構通訊錄。",
      options: { "enabled": "啟用（成員可瀏覽機構通訊錄）", "disabled": "停用（非管理員只能看到自己）" },
    },
    "organization.directoryExternalSharing": {
      label: "對外分享通訊錄",
      description: "指定外部訪客在共用文件、聊天或活動中可查看哪些成員個人資料。",
      options: { "none": "只顯示姓名（向訪客隱藏電郵地址和詳細資料）", "organization_users": "共同協作的機構成員（姓名、電郵、職銜、部門）", "all_contacts": "所有共用聯絡人及可見欄位" },
    },
    "organization.directoryVisibleFields": {
      label: "通訊錄可見的個人資料欄位",
      description: "其他成員在通訊錄名片上看得到的個人資料欄位：title, department, manager, phone, location, employeeId, costCenter, customAttributes。",
    },
    "organization.directoryEditableFields": {
      label: "成員可自行編輯的通訊錄欄位",
      description: "成員可在自己的通訊錄個人資料中編輯的欄位：reading, title, phone, location。",
    },
    "organization.privacy.minimumGroupSize": {
      label: "人員報表的群體人數下限",
      description: "群體達到此人數後，資訊主頁和報表才會顯示匯總指標。預設為 10 人，最低為 5 人。",
    },
    "organization.departed.showAvatar": {
      label: "顯示已離職成員最後的個人相片",
      description: "啟用後，歷史記錄和個人名片會以灰階顯示已離職且資料尚未清除的成員最後一張相片。停用時則顯示姓名首字頭像。",
    },
  },
  "ja-JP": {
    "organization.welcomeLine": {
      label: "新メンバーへの歓迎メッセージ",
      description: "参加時にプレーンテキストで表示する組織からの歓迎の一言です。",
    },
    "organization.welcomeSkills": {
      label: "新メンバーに紹介するスキル",
      description: "紹介する公開済みの組織スキルの ID を表示順に指定します。各メンバーには利用できるスキルだけが表示されます。",
    },
    "organization.trustedDomainsOnly": {
      label: "外部との共同作業を信頼できるドメインに限定",
      description: "有効にすると、ゲストとのファイル共有、ゲストの招待、組織外へのメッセージ送信は、組織の確認済みドメインと信頼リストのパートナードメインに限られます。",
    },
    "organization.welcomeSkillDepartments": {
      label: "部署別の新メンバー向けスキル",
      description: "公開済みの組織スキル ID と対象部署 ID の配列を対応付ける JSON オブジェクトです（例: {\"skill-1\":[\"dept-fin\"]}）。指定したスキルは対象部署とその下位部署のメンバーだけに、未指定の紹介スキルは全員に表示します。",
    },
    "organization.departmentDepthLimit": {
      label: "部署ツリーの階層数の上限",
      description: "部署の階層数の上限は 1～50 です。既定は 15（Feishu の上限）です。下位部署を含めて上限を超える作成や移動はできません。",
    },
    "organization.directoryVisibility": {
      label: "ディレクトリでの部門の公開範囲",
      description: "メンバーがディレクトリ画面、API、MCP、エクスポートで参照できる部署を指定します。組織、部署、グループの例外ごとに設定できます（DEP-021）。",
      options: { "everyone": "組織内のすべての部門", "own_and_descendants": "所属部門とその下位部門のみ", "selected_departments": "選択した部門のみ" },
    },
    "organization.directoryVisibleDepartments": {
      label: "ディレクトリに表示する部署",
      description: "指定した部署のみを表示する場合に、メンバーに公開する部署の ID を指定します。下位部署も表示されます。",
    },
    "organization.groups.memberCreation": {
      label: "グループを作成できるユーザー",
      description: "業務グループやメーリングリストの作成を、一般メンバーにも許可するか（members）、組織管理者のみに制限するか（admins_only）を指定します。",
      options: { "admins_only": "システム管理者のみ", "members": "すべてのメンバー" },
    },
    "organization.seatLimit": {
      label: "組織のライセンス数の上限",
      description: "ライセンスを割り当てるメンバー数の上限（1～300）です。ゲスト、停止中のメンバー、デモ用メンバーは数に含みません。",
    },
    "organization.seatEnforcement": {
      label: "ライセンス数の上限の適用方法",
      description: "組織の上限に達したとき、ゲスト以外のメンバーの追加と再有効化を禁止するか（hard）、超過を許可して警告するか（soft）を選びます。",
      options: { "hard": "厳格な上限（超過分の追加を禁止）", "soft": "柔軟な上限（超過を許可して警告）" },
    },
    "organization.seatWarningPercent": {
      label: "ライセンス使用率の警告しきい値（%）",
      description: "警告を表示するライセンス枠の使用率（50～99%）です。",
    },
    "organization.directorySharing": {
      label: "社員ディレクトリの共有",
      description: "管理者以外のメンバーに組織のディレクトリの検索と閲覧を許可するか設定します。",
      options: { "enabled": "有効（メンバーは組織のディレクトリを閲覧可能）", "disabled": "無効（管理者以外は自分のみ表示）" },
    },
    "organization.directoryExternalSharing": {
      label: "外部へのディレクトリ共有",
      description: "外部ゲストがドキュメント、チャット、予定を共有するメンバーについて閲覧できるプロフィール項目を指定します。",
      options: { "none": "名前のみ（ゲストにはメールアドレスや詳細を非表示）", "organization_users": "共同作業中の組織メンバー（名前、メール、役職、部署）", "all_contacts": "すべての共有連絡先と表示可能な項目" },
    },
    "organization.directoryVisibleFields": {
      label: "ディレクトリの公開プロフィール項目",
      description: "他のメンバーがディレクトリのカードで閲覧できる項目: title, department, manager, phone, location, employeeId, costCenter, customAttributes。",
    },
    "organization.directoryEditableFields": {
      label: "本人が編集できるディレクトリ項目",
      description: "メンバーが自分で編集できるプロフィール項目: reading, title, phone, location。",
    },
    "organization.privacy.minimumGroupSize": {
      label: "人員レポートの集計に必要な最少人数",
      description: "ダッシュボードやレポートに集計値を表示するために必要なグループごとの人数です。既定は 10 人で、5 人未満には設定できません。",
    },
    "organization.departed.showAvatar": {
      label: "退職者の最後のプロフィール写真を表示",
      description: "有効にすると、データが消去されていない退職者の最後の写真を履歴と人物カードにグレースケールで表示します。無効にするとイニシャルを表示します。",
    },
  },
  "ko-KR": {
    "organization.welcomeLine": {
      label: "새 구성원 환영 문구",
      description: "구성원이 가입할 때 일반 텍스트로 표시되는 조직의 환영 문구입니다.",
    },
    "organization.welcomeSkills": {
      label: "새 구성원 추천 스킬",
      description: "소개할 게시된 조직 스킬 ID를 표시 순서대로 입력합니다. 각 구성원은 사용 가능한 스킬만 봅니다.",
    },
    "organization.trustedDomainsOnly": {
      label: "신뢰할 수 있는 도메인으로 외부 협업 제한",
      description: "사용 설정하면 게스트와 파일 공유, 게스트 초대, 외부 메시지 전송 대상이 조직의 인증된 도메인과 신뢰 목록의 파트너 도메인으로 제한됩니다.",
    },
    "organization.welcomeSkillDepartments": {
      label: "부서별 새 구성원 추천 스킬",
      description: "게시된 조직 스킬 ID를 대상 부서 ID 배열에 매핑하는 JSON 객체입니다(예: {\"skill-1\":[\"dept-fin\"]}). 지정한 스킬은 해당 부서 및 하위 부서 구성원에게만, 나머지 추천 스킬은 모두에게 표시됩니다.",
    },
    "organization.departmentDepthLimit": {
      label: "부서 트리 깊이 제한",
      description: "조직의 부서 트리 깊이 한도는 1~50이며 기본값은 15(Feishu 한도)입니다. 해당 부서나 하위 부서가 한도를 넘는 생성 또는 이동은 거부됩니다.",
    },
    "organization.directoryVisibility": {
      label: "디렉터리 내 부서 공개 범위",
      description: "구성원이 디렉터리 화면, API, MCP 및 내보내기에서 볼 수 있는 부서를 지정합니다. 조직, 부서 또는 그룹 예외별로 설정할 수 있습니다(DEP-021).",
      options: { "everyone": "조직 내 모든 부서", "own_and_descendants": "소속 부서 및 하위 부서만", "selected_departments": "선택한 부서만" },
    },
    "organization.directoryVisibleDepartments": {
      label: "디렉터리에 표시할 부서",
      description: "선택한 부서만 표시할 때 구성원에게 공개할 부서 ID입니다. 하위 부서도 포함됩니다.",
    },
    "organization.groups.memberCreation": {
      label: "그룹을 만들 수 있는 사용자",
      description: "업무 그룹과 메일 그룹을 일반 구성원도 만들 수 있게 하거나(members) 조직 관리자만 만들도록 제한합니다(admins_only).",
      options: { "admins_only": "시스템 관리자만", "members": "모든 구성원" },
    },
    "organization.seatLimit": {
      label: "조직 라이선스 좌석 한도",
      description: "라이선스가 할당된 구성원 수의 상한입니다(1~300명). 게스트, 정지된 구성원, 예시 팀원은 좌석을 사용하지 않습니다.",
    },
    "organization.seatEnforcement": {
      label: "좌석 한도 적용 방식",
      description: "조직의 좌석 한도에 도달하면 게스트 이외의 구성원 추가와 재활성화를 차단하거나(hard) 초과를 허용하고 경고를 표시합니다(soft).",
      options: { "hard": "엄격한 한도(초과 추가 차단)", "soft": "유연한 한도(초과 허용 및 경고)" },
    },
    "organization.seatWarningPercent": {
      label: "좌석 사용률 경고 기준(%)",
      description: "경고 상태로 전환되는 라이선스 좌석 사용률(50~99%)입니다.",
    },
    "organization.directorySharing": {
      label: "직원 디렉터리 공유",
      description: "관리자가 아닌 구성원이 조직 디렉터리를 검색하고 탐색할 수 있는지 설정하세요.",
      options: { "enabled": "사용(구성원이 조직 디렉터리를 볼 수 있음)", "disabled": "사용 안 함(관리자가 아니면 본인만 표시)" },
    },
    "organization.directoryExternalSharing": {
      label: "디렉터리 외부 공유",
      description: "외부 게스트가 문서, 채팅 또는 일정을 공유하는 구성원의 프로필에서 볼 수 있는 정보를 지정합니다.",
      options: { "none": "이름만(게스트에게 이메일 및 세부정보 숨김)", "organization_users": "공동작업 중인 조직 구성원(이름, 이메일, 직책, 부서)", "all_contacts": "모든 공유 연락처 및 표시 가능한 필드" },
    },
    "organization.directoryVisibleFields": {
      label: "디렉터리에 표시할 프로필 필드",
      description: "다른 구성원이 디렉터리 카드에서 볼 수 있는 프로필 필드: title, department, manager, phone, location, employeeId, costCenter, customAttributes.",
    },
    "organization.directoryEditableFields": {
      label: "본인이 수정할 수 있는 디렉터리 필드",
      description: "구성원이 직접 수정할 수 있는 자신의 프로필 필드: reading, title, phone, location.",
    },
    "organization.privacy.minimumGroupSize": {
      label: "인원 보고서의 최소 그룹 크기",
      description: "대시보드나 보고서에 집계 지표를 표시하는 데 필요한 그룹별 최소 인원입니다. 기본값은 10명이며 5명 미만으로 설정할 수 없습니다.",
    },
    "organization.departed.showAvatar": {
      label: "퇴사자의 마지막 프로필 사진 표시",
      description: "사용 설정하면 정보가 삭제되지 않은 퇴사자의 마지막 사진을 기록과 인물 카드에 회색조로 표시합니다. 사용 중지하면 이름 첫 글자를 표시합니다.",
    },
  },
  "fr-FR": {
    "organization.welcomeLine": {
      label: "Message de bienvenue des nouveaux membres",
      description: "Message personnel de l’organisation affiché en texte brut à l’arrivée d’un membre.",
    },
    "organization.welcomeSkills": {
      label: "Compétences pour les nouveaux membres",
      description: "Identifiants des compétences publiées de l’organisation à présenter, dans l’ordre d’affichage. Chaque membre ne voit que celles à sa disposition.",
    },
    "organization.trustedDomainsOnly": {
      label: "Limiter la collaboration externe aux domaines de confiance",
      description: "Si activé, le partage de fichiers avec des invités, les invitations et les messages externes se limitent aux domaines validés de l’organisation et aux domaines partenaires de confiance répertoriés.",
    },
    "organization.welcomeSkillDepartments": {
      label: "Compétences d’accueil par service",
      description: "Objet JSON associant les ID des compétences publiées à des tableaux d’ID de services, par exemple {\"skill-1\":[\"dept-fin\"]}. Seuls les membres des services ciblés et de leurs sous-services voient ces compétences. Les autres compétences d’accueil restent visibles de tous.",
    },
    "organization.departmentDepthLimit": {
      label: "Profondeur maximale de l’arborescence des services",
      description: "Profondeur de 1 à 50 niveaux, 15 par défaut (limite de Feishu). La création ou le déplacement d’un service est refusé si ce service ou un sous-service dépasse la limite.",
    },
    "organization.directoryVisibility": {
      label: "Visibilité des services dans l’annuaire",
      description: "Services que les membres peuvent consulter dans l’annuaire, l’API, MCP et les exports. Réglage par organisation, service ou exception de groupe (DEP-021).",
      options: { "everyone": "Tous les services de l’organisation", "own_and_descendants": "Services d’appartenance et leurs sous-services uniquement", "selected_departments": "Services sélectionnés uniquement" },
    },
    "organization.directoryVisibleDepartments": {
      label: "Services visibles dans l’annuaire",
      description: "ID des services visibles lorsque seuls les services sélectionnés sont affichés. Leurs sous-services sont inclus.",
    },
    "organization.groups.memberCreation": {
      label: "Qui peut créer des groupes",
      description: "Autoriser les membres à créer des groupes professionnels et des listes de diffusion (members) ou réserver cette action aux administrateurs de l’organisation (admins_only).",
      options: { "admins_only": "Administrateurs uniquement", "members": "Tous les membres" },
    },
    "organization.seatLimit": {
      label: "Limite de licences de l’organisation",
      description: "Nombre maximal de membres sous licence (1 à 300). Les invités, les membres suspendus et les collègues fictifs ne consomment aucune licence.",
    },
    "organization.seatEnforcement": {
      label: "Application de la limite de licences",
      description: "Une fois la limite atteinte, bloquer l’ajout et la réactivation des membres hors invités (hard) ou autoriser le dépassement avec alerte (soft).",
      options: { "hard": "Limite stricte (ajouts bloqués au-delà)", "soft": "Limite souple (dépassement avec alerte)" },
    },
    "organization.seatWarningPercent": {
      label: "Seuil d’alerte d’utilisation des licences (%)",
      description: "Pourcentage de places sous licence utilisées (50 à 99) déclenchant l’avertissement.",
    },
    "organization.directorySharing": {
      label: "Partage de l’annuaire du personnel",
      description: "Indiquez si les membres non administrateurs peuvent rechercher et parcourir l’annuaire de l’organisation.",
      options: { "enabled": "Activé (les membres peuvent parcourir l’annuaire)", "disabled": "Désactivé (hors administrateurs, seul son propre profil est visible)" },
    },
    "organization.directoryExternalSharing": {
      label: "Partage externe de l’annuaire",
      description: "Informations de profil que les invités externes peuvent voir sur les membres avec qui ils partagent des documents, discussions ou événements.",
      options: { "none": "Nom seul (e-mail et détails masqués aux invités)", "organization_users": "Collaborateurs de l’organisation (nom, e-mail, poste, service)", "all_contacts": "Tous les contacts partagés et les champs visibles" },
    },
    "organization.directoryVisibleFields": {
      label: "Champs de profil visibles dans l’annuaire",
      description: "Champs visibles par les autres membres sur les fiches de l’annuaire : title, department, manager, phone, location, employeeId, costCenter, customAttributes.",
    },
    "organization.directoryEditableFields": {
      label: "Champs modifiables par les membres dans l’annuaire",
      description: "Champs que chacun peut modifier dans son profil : reading, title, phone, location.",
    },
    "organization.privacy.minimumGroupSize": {
      label: "Effectif minimal des groupes dans les rapports du personnel",
      description: "Nombre minimal de personnes par groupe pour afficher les indicateurs agrégés dans les tableaux de bord et rapports. Par défaut 10, jamais moins de 5.",
    },
    "organization.departed.showAvatar": {
      label: "Afficher la dernière photo des anciens membres",
      description: "Affiche en niveaux de gris la dernière photo des anciens membres non effacés dans l’historique et les fiches. Sinon, leurs initiales s’affichent.",
    },
  },
  "de-DE": {
    "organization.welcomeLine": {
      label: "Willkommensgruß für neue Mitglieder",
      description: "Persönlicher Gruß Ihrer Organisation, der beim Beitritt als reiner Text erscheint.",
    },
    "organization.welcomeSkills": {
      label: "Fähigkeiten für neue Mitglieder",
      description: "IDs veröffentlichter Fähigkeiten der Organisation in Anzeigereihenfolge. Mitglieder sehen nur die für sie verfügbaren Fähigkeiten.",
    },
    "organization.trustedDomainsOnly": {
      label: "Externe Zusammenarbeit auf vertrauenswürdige Domains beschränken",
      description: "Aktiviert sind Dateifreigaben für Gäste, Gasteinladungen und externe Nachrichten auf bestätigte Domains der Organisation und gelistete vertrauenswürdige Partnerdomains beschränkt.",
    },
    "organization.welcomeSkillDepartments": {
      label: "Willkommensfähigkeiten nach Abteilung",
      description: "JSON-Objekt mit IDs veröffentlichter Organisationsfähigkeiten und Arrays von Zielabteilungs-IDs, etwa {\"skill-1\":[\"dept-fin\"]}. Zugeordnete Fähigkeiten sehen nur die genannten Abteilungen und ihre Unterabteilungen. Die übrigen Empfehlungen bleiben für alle sichtbar.",
    },
    "organization.departmentDepthLimit": {
      label: "Maximale Tiefe des Abteilungsbaums",
      description: "1 bis 50 Ebenen, standardmäßig 15 (Grenze bei Feishu). Das Anlegen oder Verschieben einer Abteilung wird abgelehnt, wenn sie oder eine Unterabteilung die Grenze überschreiten würde.",
    },
    "organization.directoryVisibility": {
      label: "Sichtbarkeit der Abteilungen im Verzeichnis",
      description: "Legt sichtbare Abteilungen in Verzeichnis, API, MCP und Exporten fest. Pro Organisation, Abteilung oder Gruppenausnahme einstellbar (DEP-021).",
      options: { "everyone": "Alle Abteilungen der Organisation", "own_and_descendants": "Nur eigene Abteilungen und deren Unterabteilungen", "selected_departments": "Nur ausgewählte Abteilungen" },
    },
    "organization.directoryVisibleDepartments": {
      label: "Sichtbare Abteilungen im Verzeichnis",
      description: "IDs der sichtbaren Abteilungen, wenn nur ausgewählte Abteilungen angezeigt werden. Unterabteilungen sind eingeschlossen.",
    },
    "organization.groups.memberCreation": {
      label: "Wer Gruppen erstellen darf",
      description: "Geschäftsgruppen und Verteiler auch für Mitglieder freigeben (members) oder die Erstellung auf Organisationsadministratoren beschränken (admins_only).",
      options: { "admins_only": "Nur Administratoren", "members": "Alle Mitglieder" },
    },
    "organization.seatLimit": {
      label: "Lizenzlimit der Organisation",
      description: "Maximale Anzahl lizenzierter Mitglieder (1 bis 300). Gäste, gesperrte Mitglieder und Beispielpersonen belegen keine Lizenz.",
    },
    "organization.seatEnforcement": {
      label: "Durchsetzung des Lizenzlimits",
      description: "Bei Erreichen des Limits das Hinzufügen und Reaktivieren von Mitgliedern außer Gästen sperren (hard) oder Überschreitungen mit Warnung zulassen (soft).",
      options: { "hard": "Feste Grenze (keine weiteren Lizenzen)", "soft": "Flexible Grenze (Überschreitung mit Warnung)" },
    },
    "organization.seatWarningPercent": {
      label: "Warnschwelle für die Lizenzauslastung (%)",
      description: "Prozentualer Anteil belegter Lizenzplätze (50–99), ab dem eine Warnung erscheint.",
    },
    "organization.directorySharing": {
      label: "Mitarbeiterverzeichnis freigeben",
      description: "Legen Sie fest, ob Mitglieder ohne Administratorrechte das Organisationsverzeichnis durchsuchen und einsehen dürfen.",
      options: { "enabled": "Aktiviert (Mitglieder sehen das Organisationsverzeichnis)", "disabled": "Deaktiviert (ohne Adminrechte nur eigenes Profil)" },
    },
    "organization.directoryExternalSharing": {
      label: "Externe Verzeichnisfreigabe",
      description: "Welche Profildaten externe Gäste von Mitgliedern sehen, mit denen sie Dokumente, Chats oder Termine teilen.",
      options: { "none": "Nur Name (E-Mail und Details vor Gästen verborgen)", "organization_users": "Beteiligte Mitglieder (Name, E-Mail, Position, Abteilung)", "all_contacts": "Alle geteilten Kontakte und sichtbaren Felder" },
    },
    "organization.directoryVisibleFields": {
      label: "Sichtbare Profilfelder im Verzeichnis",
      description: "Für andere Mitglieder auf Verzeichniskarten sichtbare Profilfelder: title, department, manager, phone, location, employeeId, costCenter, customAttributes.",
    },
    "organization.directoryEditableFields": {
      label: "Selbst bearbeitbare Profilfelder im Verzeichnis",
      description: "Mitglieder dürfen diese Felder ihres Profils selbst ändern: reading, title, phone, location.",
    },
    "organization.privacy.minimumGroupSize": {
      label: "Mindestgruppengröße für Personalberichte",
      description: "Mindestzahl an Personen pro Gruppe für aggregierte Kennzahlen in Dashboards und Berichten. Standard 10, nicht unter 5 einstellbar.",
    },
    "organization.departed.showAvatar": {
      label: "Letztes Profilbild ehemaliger Mitglieder anzeigen",
      description: "Zeigt in Verlauf und Personenkarten das letzte Foto ausgeschiedener, nicht gelöschter Mitglieder in Graustufen. Sonst erscheinen Initialen.",
    },
  },
  "es-ES": {
    "organization.welcomeLine": {
      label: "Mensaje de bienvenida a nuevos miembros",
      description: "Saludo personalizado de tu organización que aparece como texto sin formato al unirse.",
    },
    "organization.welcomeSkills": {
      label: "Habilidades para nuevos miembros",
      description: "IDs de habilidades publicadas de la organización en el orden de presentación. Cada miembro solo ve las que puede usar.",
    },
    "organization.trustedDomainsOnly": {
      label: "Limitar la colaboración externa a dominios de confianza",
      description: "Si se activa, solo se pueden compartir archivos con invitados, invitarlos y enviar mensajes externos a dominios verificados de la organización o de socios de confianza incluidos en la lista.",
    },
    "organization.welcomeSkillDepartments": {
      label: "Habilidades de bienvenida por departamento",
      description: "Objeto JSON que asocia IDs de habilidades publicadas a listas de IDs de departamentos, como {\"skill-1\":[\"dept-fin\"]}. Solo los miembros de esos departamentos y sus subdepartamentos ven las habilidades asignadas. Las demás recomendaciones siguen visibles para todos.",
    },
    "organization.departmentDepthLimit": {
      label: "Profundidad máxima del árbol de departamentos",
      description: "De 1 a 50 niveles, 15 por defecto (límite de Feishu). No se puede crear ni mover un departamento si él o algún subdepartamento supera el límite.",
    },
    "organization.directoryVisibility": {
      label: "Visibilidad de departamentos en el directorio",
      description: "Departamentos visibles en el directorio, la API, MCP y las exportaciones. Se configura por organización, departamento o excepción de grupo (DEP-021).",
      options: { "everyone": "Todos los departamentos de la organización", "own_and_descendants": "Solo departamentos propios y sus subdepartamentos", "selected_departments": "Solo departamentos seleccionados" },
    },
    "organization.directoryVisibleDepartments": {
      label: "Departamentos visibles en el directorio",
      description: "IDs de departamentos visibles si solo se muestran los seleccionados. Se incluyen sus subdepartamentos.",
    },
    "organization.groups.memberCreation": {
      label: "Quién puede crear grupos",
      description: "Permitir que los miembros creen grupos de trabajo y listas de distribución (members) o reservar la creación a los administradores (admins_only).",
      options: { "admins_only": "Solo administradores", "members": "Todos los miembros" },
    },
    "organization.seatLimit": {
      label: "Límite de licencias de la organización",
      description: "Máximo de miembros con licencia (1 a 300). Los invitados, los miembros suspendidos y los de ejemplo no consumen licencias.",
    },
    "organization.seatEnforcement": {
      label: "Aplicación del límite de licencias",
      description: "Al alcanzar el límite, bloquear el alta y la reactivación de miembros que no sean invitados (hard) o permitir el exceso con avisos (soft).",
      options: { "hard": "Límite estricto (bloquea nuevas altas)", "soft": "Límite flexible (permite excederlo con aviso)" },
    },
    "organization.seatWarningPercent": {
      label: "Umbral de aviso de uso de licencias (%)",
      description: "Porcentaje de plazas con licencia usadas (50–99) que activa la advertencia.",
    },
    "organization.directorySharing": {
      label: "Compartir el directorio de empleados",
      description: "Decide si los miembros sin permisos de administrador pueden buscar y explorar el directorio de la organización.",
      options: { "enabled": "Activado (los miembros pueden consultar el directorio)", "disabled": "Desactivado (sin permisos de administración solo se ve el perfil propio)" },
    },
    "organization.directoryExternalSharing": {
      label: "Uso compartido externo del directorio",
      description: "Datos de perfil que los invitados externos pueden ver de quienes comparten con ellos documentos, chats o eventos.",
      options: { "none": "Solo nombre (ocultar correo y detalles a invitados)", "organization_users": "Miembros que colaboran (nombre, correo, puesto y departamento)", "all_contacts": "Todos los contactos compartidos y campos visibles" },
    },
    "organization.directoryVisibleFields": {
      label: "Campos de perfil visibles en el directorio",
      description: "Campos que otros miembros ven en las fichas del directorio: title, department, manager, phone, location, employeeId, costCenter, customAttributes.",
    },
    "organization.directoryEditableFields": {
      label: "Campos del directorio que cada miembro puede editar",
      description: "Campos que los miembros pueden editar en su perfil: reading, title, phone, location.",
    },
    "organization.privacy.minimumGroupSize": {
      label: "Tamaño mínimo de grupo en informes de personal",
      description: "Personas necesarias por grupo para mostrar métricas agregadas en paneles e informes. Por defecto 10, nunca menos de 5.",
    },
    "organization.departed.showAvatar": {
      label: "Mostrar la última foto de antiguos miembros",
      description: "Muestra en gris la última foto de antiguos miembros cuyos datos no se han borrado en el historial y las fichas. Si se desactiva, se muestran iniciales.",
    },
  },
  "ca-ES": {
    "organization.welcomeLine": {
      label: "Missatge de benvinguda per a membres nous",
      description: "Salutació personalitzada de l’organització que apareix en text net en incorporar-s’hi.",
    },
    "organization.welcomeSkills": {
      label: "Habilitats per a membres nous",
      description: "ID de les habilitats publicades de l’organització en ordre de presentació. Cada membre només veu les que pot utilitzar.",
    },
    "organization.trustedDomainsOnly": {
      label: "Limita la col·laboració externa als dominis de confiança",
      description: "Si s’activa, només es poden compartir fitxers amb convidats, convidar-los i enviar missatges externs als dominis verificats de l’organització o de socis de confiança de la llista.",
    },
    "organization.welcomeSkillDepartments": {
      label: "Habilitats de benvinguda per departament",
      description: "Objecte JSON que associa ID d’habilitats publicades a llistes d’ID de departaments, com ara {\"skill-1\":[\"dept-fin\"]}. Només els membres d’aquests departaments i subdepartaments veuen les habilitats assignades. La resta continuen visibles per a tothom.",
    },
    "organization.departmentDepthLimit": {
      label: "Profunditat màxima de l’arbre de departaments",
      description: "D’1 a 50 nivells, 15 per defecte (límit de Feishu). No es pot crear ni moure un departament si aquest o algun subdepartament supera el límit.",
    },
    "organization.directoryVisibility": {
      label: "Visibilitat dels departaments al directori",
      description: "Departaments visibles al directori, a l’API, a MCP i a les exportacions. Configurable per organització, departament o excepció de grup (DEP-021).",
      options: { "everyone": "Tots els departaments de l’organització", "own_and_descendants": "Només els departaments propis i els seus subdepartaments", "selected_departments": "Només els departaments seleccionats" },
    },
    "organization.directoryVisibleDepartments": {
      label: "Departaments visibles al directori",
      description: "ID dels departaments visibles si només es mostren els seleccionats. S’hi inclouen els subdepartaments.",
    },
    "organization.groups.memberCreation": {
      label: "Qui pot crear grups",
      description: "Permet als membres crear grups de treball i llistes de distribució (members) o reserva la creació als administradors (admins_only).",
      options: { "admins_only": "Només administradors", "members": "Tots els membres" },
    },
    "organization.seatLimit": {
      label: "Límit de llicències de l’organització",
      description: "Màxim de membres amb llicència (1 a 300). Els convidats, els membres suspesos i els d’exemple no consumeixen llicències.",
    },
    "organization.seatEnforcement": {
      label: "Aplicació del límit de llicències",
      description: "En arribar al límit, bloqueja l’alta i la reactivació de membres que no siguin convidats (hard) o permet superar-lo amb avisos (soft).",
      options: { "hard": "Límit estricte (bloqueja noves altes)", "soft": "Límit flexible (permet excedir-lo amb avís)" },
    },
    "organization.seatWarningPercent": {
      label: "Llindar d’avís d’ús de llicències (%)",
      description: "Percentatge de places amb llicència utilitzades (50–99) que activa l’avís.",
    },
    "organization.directorySharing": {
      label: "Compartir el directori de personal",
      description: "Decideix si els membres sense permisos d’administrador poden cercar i consultar el directori de l’organització.",
      options: { "enabled": "Activat (els membres poden consultar el directori)", "disabled": "Desactivat (sense permisos d’administració només es veu el perfil propi)" },
    },
    "organization.directoryExternalSharing": {
      label: "Compartició externa del directori",
      description: "Dades de perfil que els convidats externs poden veure dels membres amb qui comparteixen documents, xats o esdeveniments.",
      options: { "none": "Només el nom (amaga el correu i els detalls als convidats)", "organization_users": "Membres que col·laboren (nom, correu, càrrec i departament)", "all_contacts": "Tots els contactes compartits i camps visibles" },
    },
    "organization.directoryVisibleFields": {
      label: "Camps de perfil visibles al directori",
      description: "Camps que els altres membres veuen a les fitxes del directori: title, department, manager, phone, location, employeeId, costCenter, customAttributes.",
    },
    "organization.directoryEditableFields": {
      label: "Camps del directori que cada membre pot editar",
      description: "Camps que els membres poden editar al perfil propi: reading, title, phone, location.",
    },
    "organization.privacy.minimumGroupSize": {
      label: "Mida mínima dels grups als informes de personal",
      description: "Persones necessàries per grup per mostrar mètriques agregades en taulers i informes. Per defecte 10, mai menys de 5.",
    },
    "organization.departed.showAvatar": {
      label: "Mostra l’última foto dels antics membres",
      description: "Mostra en gris l’última foto dels antics membres no esborrats a l’historial i a les fitxes. Si es desactiva, s’hi mostren les inicials.",
    },
  },
  "it-IT": {
    "organization.welcomeLine": {
      label: "Benvenuto ai nuovi membri",
      description: "Saluto personalizzato dell’organizzazione mostrato come testo semplice all’ingresso di un membro.",
    },
    "organization.welcomeSkills": {
      label: "Competenze per i nuovi membri",
      description: "ID delle competenze pubblicate dall’organizzazione in ordine di presentazione. Ogni membro vede solo quelle utilizzabili.",
    },
    "organization.trustedDomainsOnly": {
      label: "Limita la collaborazione esterna ai domini attendibili",
      description: "Se attivo, la condivisione di file con ospiti, gli inviti e i messaggi esterni sono limitati ai domini verificati dell’organizzazione e ai domini dei partner nell’elenco dei domini attendibili.",
    },
    "organization.welcomeSkillDepartments": {
      label: "Competenze di benvenuto per reparto",
      description: "Oggetto JSON che associa gli ID delle competenze pubblicate ad array di ID reparto, ad esempio {\"skill-1\":[\"dept-fin\"]}. Solo i membri dei reparti indicati e dei sottoreparti vedono le competenze associate. Le altre restano visibili a tutti.",
    },
    "organization.departmentDepthLimit": {
      label: "Profondità massima dell’albero dei reparti",
      description: "Da 1 a 50 livelli, 15 per impostazione predefinita (limite di Feishu). Non puoi creare o spostare un reparto se questo o un suo sottoreparto supera il limite.",
    },
    "organization.directoryVisibility": {
      label: "Visibilità dei reparti nella directory",
      description: "Reparti visibili ai membri nella directory, via API e MCP e nelle esportazioni. Configurabile per organizzazione, reparto o eccezione di gruppo (DEP-021).",
      options: { "everyone": "Tutti i reparti dell’organizzazione", "own_and_descendants": "Solo reparti di appartenenza e relativi sottoreparti", "selected_departments": "Solo reparti selezionati" },
    },
    "organization.directoryVisibleDepartments": {
      label: "Reparti visibili nella directory",
      description: "ID dei reparti visibili quando si mostrano solo quelli selezionati. Sono inclusi i sottoreparti.",
    },
    "organization.groups.memberCreation": {
      label: "Chi può creare gruppi",
      description: "Consenti ai membri di creare gruppi di lavoro e liste di distribuzione (members) o riserva la creazione agli amministratori (admins_only).",
      options: { "admins_only": "Solo amministratori", "members": "Tutti i membri" },
    },
    "organization.seatLimit": {
      label: "Limite di licenze dell’organizzazione",
      description: "Numero massimo di membri con licenza (da 1 a 300). Ospiti, membri sospesi e colleghi di esempio non occupano licenze.",
    },
    "organization.seatEnforcement": {
      label: "Applicazione del limite di licenze",
      description: "Al raggiungimento del limite, blocca l’aggiunta e la riattivazione dei membri esclusi gli ospiti (hard) o consenti di superarlo con un avviso (soft).",
      options: { "hard": "Limite rigido (blocca nuove aggiunte)", "soft": "Limite flessibile (superamento con avviso)" },
    },
    "organization.seatWarningPercent": {
      label: "Soglia di avviso per l’uso delle licenze (%)",
      description: "Percentuale di posti con licenza utilizzati (50–99) che attiva l’avviso.",
    },
    "organization.directorySharing": {
      label: "Condivisione della directory del personale",
      description: "Scegli se i membri non amministratori possono effettuare ricerche e consultare la directory dell’organizzazione.",
      options: { "enabled": "Attiva (i membri possono consultare la directory)", "disabled": "Disattiva (chi non è amministratore vede solo il proprio profilo)" },
    },
    "organization.directoryExternalSharing": {
      label: "Condivisione esterna della directory",
      description: "Dati del profilo che gli ospiti esterni vedono dei membri con cui condividono documenti, chat o eventi.",
      options: { "none": "Solo nome (email e dettagli nascosti agli ospiti)", "organization_users": "Collaboratori dell’organizzazione (nome, email, qualifica, reparto)", "all_contacts": "Tutti i contatti condivisi e i campi visibili" },
    },
    "organization.directoryVisibleFields": {
      label: "Campi del profilo visibili nella directory",
      description: "Campi visibili agli altri membri sulle schede della directory: title, department, manager, phone, location, employeeId, costCenter, customAttributes.",
    },
    "organization.directoryEditableFields": {
      label: "Campi della directory modificabili dai membri",
      description: "Campi che i membri possono modificare nel proprio profilo: reading, title, phone, location.",
    },
    "organization.privacy.minimumGroupSize": {
      label: "Dimensione minima dei gruppi nei report sul personale",
      description: "Numero minimo di persone per gruppo per mostrare metriche aggregate in dashboard e report. Il valore predefinito è 10 e non può scendere sotto 5.",
    },
    "organization.departed.showAvatar": {
      label: "Mostra l’ultima foto degli ex membri",
      description: "Mostra in scala di grigi l’ultima foto degli ex membri non cancellati nella cronologia e nelle schede. Se disattivato, mostra le iniziali.",
    },
  },
  "pt-BR": {
    "organization.welcomeLine": {
      label: "Boas-vindas a novos membros",
      description: "Mensagem personalizada da organização exibida em texto simples quando alguém entra.",
    },
    "organization.welcomeSkills": {
      label: "Habilidades para novos membros",
      description: "IDs das habilidades publicadas da organização em ordem de exibição. Cada membro só vê as que pode usar.",
    },
    "organization.trustedDomainsOnly": {
      label: "Limitar a colaboração externa a domínios confiáveis",
      description: "Se ativada, a opção limita o compartilhamento de arquivos com convidados, os convites e as mensagens externas aos domínios verificados da organização e aos domínios de parceiros na lista de confiança.",
    },
    "organization.welcomeSkillDepartments": {
      label: "Habilidades de boas-vindas por departamento",
      description: "Objeto JSON que mapeia IDs de habilidades publicadas para listas de IDs de departamentos, como {\"skill-1\":[\"dept-fin\"]}. Só membros dos departamentos indicados e suas subdivisões veem as habilidades mapeadas. As demais continuam visíveis para todos.",
    },
    "organization.departmentDepthLimit": {
      label: "Profundidade máxima da árvore de departamentos",
      description: "De 1 a 50 níveis, com padrão de 15 (limite do Feishu). Não é possível criar ou mover um departamento se ele ou qualquer uma de suas subdivisões ultrapassar o limite.",
    },
    "organization.directoryVisibility": {
      label: "Visibilidade dos departamentos no diretório",
      description: "Departamentos visíveis no diretório, na API, no MCP e nas exportações. Configurável por organização, departamento ou exceção de grupo (DEP-021).",
      options: { "everyone": "Todos os departamentos da organização", "own_and_descendants": "Apenas os próprios departamentos e suas subdivisões", "selected_departments": "Apenas departamentos selecionados" },
    },
    "organization.directoryVisibleDepartments": {
      label: "Departamentos visíveis no diretório",
      description: "IDs de departamentos visíveis ao exibir apenas os selecionados. Inclui suas subdivisões.",
    },
    "organization.groups.memberCreation": {
      label: "Quem pode criar grupos",
      description: "Permitir que membros criem grupos de trabalho e listas de distribuição (members) ou reservar a criação aos administradores (admins_only).",
      options: { "admins_only": "Somente administradores do sistema", "members": "Todos os membros" },
    },
    "organization.seatLimit": {
      label: "Limite de licenças da organização",
      description: "Máximo de membros com licença (1 a 300). Convidados, membros suspensos e colegas de exemplo não consomem licenças.",
    },
    "organization.seatEnforcement": {
      label: "Aplicação do limite de licenças",
      description: "Ao atingir o limite, bloquear a adição e a reativação de membros que não sejam convidados (hard) ou permitir o excesso com alertas (soft).",
      options: { "hard": "Limite rígido (bloqueia novas inclusões)", "soft": "Limite flexível (excesso com alerta)" },
    },
    "organization.seatWarningPercent": {
      label: "Limite de aviso de uso das licenças (%)",
      description: "Porcentagem de vagas licenciadas em uso (50 a 99) que ativa o aviso.",
    },
    "organization.directorySharing": {
      label: "Compartilhamento do diretório de funcionários",
      description: "Defina se membros sem privilégios de administrador podem pesquisar e consultar o diretório da organização.",
      options: { "enabled": "Ativado (os membros podem consultar o diretório)", "disabled": "Desativado (quem não é administrador vê só o próprio perfil)" },
    },
    "organization.directoryExternalSharing": {
      label: "Compartilhamento externo do diretório",
      description: "Dados de perfil que convidados externos podem ver dos membros com quem compartilham documentos, conversas ou eventos.",
      options: { "none": "Só o nome (ocultar e-mail e detalhes dos convidados)", "organization_users": "Membros que colaboram (nome, e-mail, cargo e departamento)", "all_contacts": "Todos os contatos compartilhados e campos visíveis" },
    },
    "organization.directoryVisibleFields": {
      label: "Campos de perfil visíveis no diretório",
      description: "Campos visíveis para outros membros nos cartões do diretório: title, department, manager, phone, location, employeeId, costCenter, customAttributes.",
    },
    "organization.directoryEditableFields": {
      label: "Campos do diretório editáveis pelo próprio membro",
      description: "Campos que os membros podem editar no próprio perfil: reading, title, phone, location.",
    },
    "organization.privacy.minimumGroupSize": {
      label: "Tamanho mínimo dos grupos nos relatórios de pessoal",
      description: "Pessoas necessárias por grupo para mostrar métricas agregadas nos painéis e relatórios. O padrão é 10 e o mínimo absoluto é 5.",
    },
    "organization.departed.showAvatar": {
      label: "Mostrar a última foto dos ex-membros",
      description: "Mostra em escala de cinza a última foto dos ex-membros não apagados no histórico e nos cartões de perfil. Se desativado, mostra as iniciais.",
    },
  },
  "ru-RU": {
    "organization.welcomeLine": {
      label: "Приветствие новых участников",
      description: "Личное приветствие организации в виде простого текста при вступлении участника.",
    },
    "organization.welcomeSkills": {
      label: "Навыки для новых участников",
      description: "ID опубликованных навыков организации в порядке показа. Участники видят только доступные им навыки.",
    },
    "organization.trustedDomainsOnly": {
      label: "Ограничить внешнюю работу доверенными доменами",
      description: "При включении делиться файлами с гостями, приглашать их и отправлять внешние сообщения можно только в подтверждённые домены организации и домены партнёров из списка доверенных.",
    },
    "organization.welcomeSkillDepartments": {
      label: "Приветственные навыки по отделам",
      description: "Объект JSON связывает ID опубликованных навыков с массивами ID отделов, например {\"skill-1\":[\"dept-fin\"]}. Указанные навыки видны только сотрудникам этих отделов и их подразделений. Остальные приветственные навыки видны всем.",
    },
    "organization.departmentDepthLimit": {
      label: "Глубина дерева отделов",
      description: "От 1 до 50 уровней, по умолчанию 15 (ограничение Feishu). Создание или перенос отдела отклоняется, если он или любой подотдел окажется глубже этого уровня.",
    },
    "organization.directoryVisibility": {
      label: "Видимость отделов в каталоге",
      description: "Какие отделы видны участникам в справочнике, API, MCP и экспорте. Настраивается для организации, отдела или исключения группы (DEP-021).",
      options: { "everyone": "Все отделы организации", "own_and_descendants": "Только свои отделы и их подразделения", "selected_departments": "Только выбранные отделы" },
    },
    "organization.directoryVisibleDepartments": {
      label: "Видимые отделы в справочнике",
      description: "ID отделов, видимых участникам при показе только выбранных отделов. Подотделы тоже видны.",
    },
    "organization.groups.memberCreation": {
      label: "Кто может создавать группы",
      description: "Разрешить создавать рабочие группы и списки рассылки участникам (members) или только администраторам организации (admins_only).",
      options: { "admins_only": "Только администраторы", "members": "Все участники" },
    },
    "organization.seatLimit": {
      label: "Лимит лицензий организации",
      description: "Максимум участников с лицензией (от 1 до 300). Гости, заблокированные участники и демонстрационные сотрудники не занимают места.",
    },
    "organization.seatEnforcement": {
      label: "Режим ограничения лицензий",
      description: "При достижении лимита запретить добавление и повторную активацию участников, кроме гостей (hard), или разрешить превышение с предупреждением (soft).",
      options: { "hard": "Жёсткий лимит (новые места запрещены)", "soft": "Мягкий лимит (превышение с предупреждением)" },
    },
    "organization.seatWarningPercent": {
      label: "Порог предупреждения об использовании лицензий (%)",
      description: "Процент занятых лицензированных мест (50–99), при котором появится предупреждение.",
    },
    "organization.directorySharing": {
      label: "Общий доступ к справочнику сотрудников",
      description: "Укажите, могут ли участники без прав администратора просматривать каталог организации и искать в нём.",
      options: { "enabled": "Включено (участникам доступен справочник)", "disabled": "Отключено (без прав администратора виден только свой профиль)" },
    },
    "organization.directoryExternalSharing": {
      label: "Внешний доступ к каталогу",
      description: "Какие данные профиля видны внешним гостям у участников общих документов, чатов и мероприятий.",
      options: { "none": "Только имя (адрес и детали скрыты от гостей)", "organization_users": "Коллеги по совместной работе (имя, почта, должность, отдел)", "all_contacts": "Все общие контакты и видимые поля" },
    },
    "organization.directoryVisibleFields": {
      label: "Видимые поля профиля в справочнике",
      description: "Поля карточки в справочнике, видимые другим участникам: title, department, manager, phone, location, employeeId, costCenter, customAttributes.",
    },
    "organization.directoryEditableFields": {
      label: "Поля справочника для самостоятельного изменения",
      description: "Поля, которые участники могут менять в своём профиле: reading, title, phone, location.",
    },
    "organization.privacy.minimumGroupSize": {
      label: "Минимальный размер группы в отчётах о сотрудниках",
      description: "Сколько человек должно быть в группе для вывода сводных показателей на панелях и в отчётах. По умолчанию 10, не менее 5.",
    },
    "organization.departed.showAvatar": {
      label: "Показывать последнее фото бывших участников",
      description: "В истории и карточках ушедших участников, чьи данные не стёрты, сохраняется последнее фото в оттенках серого. При отключении видны инициалы.",
    },
  },
  "pl-PL": {
    "organization.welcomeLine": {
      label: "Powitanie nowych członków",
      description: "Osobiste powitanie od organizacji wyświetlane jako zwykły tekst po dołączeniu.",
    },
    "organization.welcomeSkills": {
      label: "Umiejętności dla nowych członków",
      description: "Identyfikatory opublikowanych umiejętności organizacji w kolejności wyświetlania. Każdy widzi tylko dostępne dla siebie umiejętności.",
    },
    "organization.trustedDomainsOnly": {
      label: "Ogranicz współpracę zewnętrzną do zaufanych domen",
      description: "Po włączeniu udostępnianie plików gościom, zapraszanie ich i wysyłanie wiadomości zewnętrznych działa tylko dla zweryfikowanych domen organizacji oraz domen partnerów z listy zaufanych.",
    },
    "organization.welcomeSkillDepartments": {
      label: "Umiejętności na powitanie według działu",
      description: "Obiekt JSON przypisujący identyfikatory opublikowanych umiejętności do tablic identyfikatorów działów, np. {\"skill-1\":[\"dept-fin\"]}. Przypisane umiejętności widzą tylko członkowie tych działów i poddziałów. Pozostałe są widoczne dla wszystkich.",
    },
    "organization.departmentDepthLimit": {
      label: "Limit głębokości drzewa działów",
      description: "Od 1 do 50 poziomów, domyślnie 15 (limit Feishu). Nie można utworzyć ani przenieść działu, jeśli on lub dowolny poddział przekroczyłby limit.",
    },
    "organization.directoryVisibility": {
      label: "Widoczność działów w katalogu",
      description: "Działy widoczne dla członków w katalogu, API, MCP i eksporcie. Ustawienie dla organizacji, działu lub wyjątku grupy (DEP-021).",
      options: { "everyone": "Wszystkie działy organizacji", "own_and_descendants": "Tylko własne działy i ich poddziały", "selected_departments": "Tylko wybrane działy" },
    },
    "organization.directoryVisibleDepartments": {
      label: "Działy widoczne w katalogu",
      description: "Identyfikatory działów widocznych przy wyświetlaniu tylko wybranych działów. Obejmują też poddziały.",
    },
    "organization.groups.memberCreation": {
      label: "Kto może tworzyć grupy",
      description: "Zezwól na tworzenie grup roboczych i list dystrybucyjnych członkom (members) lub tylko administratorom organizacji (admins_only).",
      options: { "admins_only": "Tylko administratorzy", "members": "Wszyscy członkowie" },
    },
    "organization.seatLimit": {
      label: "Limit licencji organizacji",
      description: "Maksymalna liczba członków z licencją (1–300). Goście, zawieszeni członkowie i przykładowi współpracownicy nie zajmują miejsc.",
    },
    "organization.seatEnforcement": {
      label: "Egzekwowanie limitu licencji",
      description: "Po osiągnięciu limitu zablokuj dodawanie i ponowną aktywację członków poza gośćmi (hard) lub dopuść przekroczenie z ostrzeżeniem (soft).",
      options: { "hard": "Limit ścisły (blokada nowych miejsc)", "soft": "Limit elastyczny (przekroczenie z ostrzeżeniem)" },
    },
    "organization.seatWarningPercent": {
      label: "Próg ostrzeżenia o użyciu licencji (%)",
      description: "Procent wykorzystanych miejsc licencjonowanych (50–99), przy którym pojawi się ostrzeżenie.",
    },
    "organization.directorySharing": {
      label: "Udostępnianie katalogu pracowników",
      description: "Określ, czy członkowie bez uprawnień administratora mogą wyszukiwać i przeglądać katalog organizacji.",
      options: { "enabled": "Włączone (członkowie widzą katalog organizacji)", "disabled": "Wyłączone (osoby bez uprawnień administratora widzą tylko siebie)" },
    },
    "organization.directoryExternalSharing": {
      label: "Udostępnianie katalogu na zewnątrz",
      description: "Dane profilu widoczne dla gości zewnętrznych u członków, z którymi dzielą dokumenty, czaty lub wydarzenia.",
      options: { "none": "Tylko imię i nazwisko (bez e-maila i szczegółów dla gości)", "organization_users": "Współpracujący członkowie (imię i nazwisko, e-mail, stanowisko, dział)", "all_contacts": "Wszystkie udostępnione kontakty i widoczne pola" },
    },
    "organization.directoryVisibleFields": {
      label: "Widoczne pola profilu w katalogu",
      description: "Pola widoczne dla innych członków na kartach katalogu: title, department, manager, phone, location, employeeId, costCenter, customAttributes.",
    },
    "organization.directoryEditableFields": {
      label: "Pola katalogu do samodzielnej edycji",
      description: "Pola, które członkowie mogą zmienić we własnym profilu: reading, title, phone, location.",
    },
    "organization.privacy.minimumGroupSize": {
      label: "Minimalna liczebność grupy w raportach kadrowych",
      description: "Minimalna liczba osób w grupie, by pokazać zbiorcze wskaźniki na pulpitach i w raportach. Domyślnie 10, co najmniej 5.",
    },
    "organization.departed.showAvatar": {
      label: "Pokaż ostatnie zdjęcie byłych członków",
      description: "W historii i na kartach byłych członków, których danych nie usunięto, pokazuj ostatnie zdjęcie w odcieniach szarości. Po wyłączeniu widać inicjały.",
    },
  },
  "sk-SK": {
    "organization.welcomeLine": {
      label: "Privítanie nových členov",
      description: "Osobný pozdrav od organizácie zobrazený ako obyčajný text pri vstupe člena.",
    },
    "organization.welcomeSkills": {
      label: "Zručnosti pre nových členov",
      description: "ID zverejnených zručností organizácie v poradí zobrazenia. Člen vidí iba zručnosti, ktoré môže používať.",
    },
    "organization.trustedDomainsOnly": {
      label: "Obmedziť externú spoluprácu na dôveryhodné domény",
      description: "Po zapnutí možno zdieľať súbory s hosťami, pozývať ich a odosielať externé správy len v rámci overených domén organizácie a domén partnerov na zozname dôveryhodných.",
    },
    "organization.welcomeSkillDepartments": {
      label: "Úvodné zručnosti podľa oddelenia",
      description: "Objekt JSON priraďuje ID zverejnených zručností k poliam ID oddelení, napríklad {\"skill-1\":[\"dept-fin\"]}. Priradené zručnosti vidia len členovia určených oddelení a ich pododdelení. Ostatné zostávajú viditeľné všetkým.",
    },
    "organization.departmentDepthLimit": {
      label: "Maximálna hĺbka stromu oddelení",
      description: "1 až 50 úrovní, predvolene 15 (limit Feishu). Vytvorenie alebo presun oddelenia sa zamietne, ak by ono alebo jeho pododdelenie prekročilo limit.",
    },
    "organization.directoryVisibility": {
      label: "Viditeľnosť oddelení v adresári",
      description: "Oddelenia viditeľné pre členov v adresári, cez API, MCP a v exportoch. Nastaviteľné pre organizáciu, oddelenie alebo výnimku skupiny (DEP-021).",
      options: { "everyone": "Všetky oddelenia organizácie", "own_and_descendants": "Len vlastné oddelenia a ich pododdelenia", "selected_departments": "Len vybraté oddelenia" },
    },
    "organization.directoryVisibleDepartments": {
      label: "Viditeľné oddelenia v adresári",
      description: "ID viditeľných oddelení pri zobrazení len vybraných oddelení. Zahŕňajú aj ich pododdelenia.",
    },
    "organization.groups.memberCreation": {
      label: "Kto môže vytvárať skupiny",
      description: "Povoliť vytváranie pracovných skupín a distribučných zoznamov členom (members) alebo iba správcom organizácie (admins_only).",
      options: { "admins_only": "Iba správcovia systému", "members": "Všetci členovia" },
    },
    "organization.seatLimit": {
      label: "Limit licencií organizácie",
      description: "Najviac 1 až 300 členov s licenciou. Hostia, pozastavení členovia a ukážkoví kolegovia nezaberajú miesta.",
    },
    "organization.seatEnforcement": {
      label: "Uplatňovanie limitu licencií",
      description: "Po dosiahnutí limitu zablokovať pridávanie a opätovnú aktiváciu členov okrem hostí (hard) alebo povoliť prekročenie s upozornením (soft).",
      options: { "hard": "Pevný limit (blokovať nové miesta)", "soft": "Pružný limit (prekročenie s upozornením)" },
    },
    "organization.seatWarningPercent": {
      label: "Prah upozornenia na využitie licencií (%)",
      description: "Percento využitia licencovaných miest (50 – 99), pri ktorom sa zobrazí upozornenie.",
    },
    "organization.directorySharing": {
      label: "Zdieľanie adresára zamestnancov",
      description: "Určte, či môžu členovia bez práv správcu vyhľadávať v adresári organizácie a prehliadať ho.",
      options: { "enabled": "Zapnuté (členovia môžu prehliadať adresár)", "disabled": "Vypnuté (členovia bez práv správcu vidia len seba)" },
    },
    "organization.directoryExternalSharing": {
      label: "Externé zdieľanie adresára",
      description: "Údaje profilu členov, ktoré uvidia externí hostia pri zdieľaní dokumentov, četov alebo udalostí.",
      options: { "none": "Len meno (skryť pred hosťami e-mail a podrobnosti)", "organization_users": "Spolupracujúci členovia (meno, e-mail, pozícia, oddelenie)", "all_contacts": "Všetky zdieľané kontakty a viditeľné polia" },
    },
    "organization.directoryVisibleFields": {
      label: "Viditeľné polia profilu v adresári",
      description: "Polia viditeľné ostatným členom na kartách adresára: title, department, manager, phone, location, employeeId, costCenter, customAttributes.",
    },
    "organization.directoryEditableFields": {
      label: "Polia adresára upraviteľné členom",
      description: "Polia, ktoré si môžu členovia upraviť vo vlastnom profile: reading, title, phone, location.",
    },
    "organization.privacy.minimumGroupSize": {
      label: "Minimálna veľkosť skupiny v prehľadoch o ľuďoch",
      description: "Počet osôb v skupine potrebný na zobrazenie súhrnných metrík na paneloch a vo výkazoch. Predvolene 10, najmenej 5.",
    },
    "organization.departed.showAvatar": {
      label: "Zobraziť poslednú fotku bývalých členov",
      description: "V histórii a na kartách bývalých členov, ktorých údaje neboli vymazané, zobraziť poslednú fotku v odtieňoch sivej. Po vypnutí sa zobrazia iniciály.",
    },
  },
  "id-ID": {
    "organization.welcomeLine": {
      label: "Sambutan untuk anggota baru",
      description: "Pesan pribadi dari organisasi yang tampil sebagai teks biasa saat anggota bergabung.",
    },
    "organization.welcomeSkills": {
      label: "Keterampilan untuk anggota baru",
      description: "ID keterampilan organisasi yang telah dipublikasikan sesuai urutan tampilan. Anggota hanya melihat yang dapat digunakan.",
    },
    "organization.trustedDomainsOnly": {
      label: "Batasi kolaborasi eksternal ke domain tepercaya",
      description: "Jika aktif, berbagi file dengan tamu, undangan tamu, dan pesan eksternal dibatasi ke domain terverifikasi organisasi dan domain mitra di daftar tepercaya.",
    },
    "organization.welcomeSkillDepartments": {
      label: "Keterampilan pengenalan per departemen",
      description: "Objek JSON yang memetakan ID keterampilan terbit ke larik ID departemen, misalnya {\"skill-1\":[\"dept-fin\"]}. Hanya anggota departemen tujuan dan subdepartemennya yang melihat keterampilan terkait. Keterampilan pengenalan lain tetap terlihat oleh semua orang.",
    },
    "organization.departmentDepthLimit": {
      label: "Batas kedalaman hierarki departemen",
      description: "1 hingga 50 tingkat, default 15 (batas Feishu). Pembuatan atau pemindahan departemen ditolak jika departemen itu atau subdepartemennya akan melampaui batas.",
    },
    "organization.directoryVisibility": {
      label: "Visibilitas departemen di direktori",
      description: "Departemen yang bisa dilihat anggota di direktori, API, MCP, dan ekspor. Dapat diatur per organisasi, departemen, atau pengecualian grup (DEP-021).",
      options: { "everyone": "Semua departemen di organisasi", "own_and_descendants": "Hanya departemen sendiri dan subdepartemennya", "selected_departments": "Hanya departemen yang dipilih" },
    },
    "organization.directoryVisibleDepartments": {
      label: "Departemen yang terlihat di direktori",
      description: "ID departemen yang terlihat jika hanya departemen terpilih yang ditampilkan. Subdepartemen juga disertakan.",
    },
    "organization.groups.memberCreation": {
      label: "Siapa yang dapat membuat grup",
      description: "Izinkan anggota membuat grup kerja dan milis (members) atau batasi pembuatannya untuk admin organisasi (admins_only).",
      options: { "admins_only": "Hanya administrator", "members": "Semua anggota" },
    },
    "organization.seatLimit": {
      label: "Batas lisensi organisasi",
      description: "Jumlah maksimum anggota berlisensi (1–300). Tamu, anggota yang ditangguhkan, dan rekan contoh tidak memakai lisensi.",
    },
    "organization.seatEnforcement": {
      label: "Penerapan batas lisensi",
      description: "Saat batas tercapai, blokir penambahan atau pengaktifan kembali anggota selain tamu (hard) atau izinkan kelebihan dengan peringatan (soft).",
      options: { "hard": "Batas ketat (blokir penambahan)", "soft": "Batas fleksibel (boleh melebihi dengan peringatan)" },
    },
    "organization.seatWarningPercent": {
      label: "Ambang peringatan penggunaan lisensi (%)",
      description: "Persentase slot berlisensi yang digunakan (50–99) sebelum peringatan muncul.",
    },
    "organization.directorySharing": {
      label: "Berbagi direktori karyawan",
      description: "Tentukan apakah anggota nonadmin dapat menelusuri dan menjelajahi direktori organisasi.",
      options: { "enabled": "Aktif (anggota dapat melihat direktori organisasi)", "disabled": "Nonaktif (selain admin hanya melihat diri sendiri)" },
    },
    "organization.directoryExternalSharing": {
      label: "Berbagi direktori ke pihak eksternal",
      description: "Informasi profil anggota yang dapat dilihat tamu eksternal saat berbagi dokumen, chat, atau acara dengan mereka.",
      options: { "none": "Nama saja (email dan detail disembunyikan dari tamu)", "organization_users": "Anggota yang berkolaborasi (nama, email, jabatan, departemen)", "all_contacts": "Semua kontak bersama dan kolom yang terlihat" },
    },
    "organization.directoryVisibleFields": {
      label: "Kolom profil yang terlihat di direktori",
      description: "Kolom yang terlihat oleh anggota lain pada kartu direktori: title, department, manager, phone, location, employeeId, costCenter, customAttributes.",
    },
    "organization.directoryEditableFields": {
      label: "Kolom direktori yang dapat diedit sendiri",
      description: "Kolom yang boleh diedit anggota di profil sendiri: reading, title, phone, location.",
    },
    "organization.privacy.minimumGroupSize": {
      label: "Ukuran grup minimum untuk laporan personel",
      description: "Jumlah minimum orang per grup agar dasbor dan laporan menampilkan metrik agregat. Default 10, tidak boleh kurang dari 5.",
    },
    "organization.departed.showAvatar": {
      label: "Tampilkan foto profil terakhir mantan anggota",
      description: "Jika aktif, foto terakhir mantan anggota yang datanya belum dihapus tampil dalam skala abu-abu di riwayat dan kartu profil. Jika nonaktif, inisial ditampilkan.",
    },
  },
  "vi-VN": {
    "organization.welcomeLine": {
      label: "Lời chào thành viên mới",
      description: "Lời chào riêng của tổ chức dưới dạng văn bản thuần khi thành viên gia nhập.",
    },
    "organization.welcomeSkills": {
      label: "Kỹ năng cho thành viên mới",
      description: "ID kỹ năng tổ chức đã xuất bản theo thứ tự giới thiệu. Mỗi thành viên chỉ thấy kỹ năng mình có thể dùng.",
    },
    "organization.trustedDomainsOnly": {
      label: "Giới hạn cộng tác bên ngoài ở các miền đáng tin cậy",
      description: "Khi bật, chỉ cho phép chia sẻ tệp với khách, mời khách và gửi tin nhắn ra ngoài tới các miền đã xác minh của tổ chức và miền đối tác trong danh sách tin cậy.",
    },
    "organization.welcomeSkillDepartments": {
      label: "Kỹ năng chào đón theo phòng ban",
      description: "Đối tượng JSON ánh xạ ID kỹ năng đã xuất bản tới mảng ID phòng ban, ví dụ {\"skill-1\":[\"dept-fin\"]}. Chỉ thành viên phòng ban được chỉ định và các đơn vị trực thuộc thấy kỹ năng đã gán. Các kỹ năng khác vẫn hiện với mọi người.",
    },
    "organization.departmentDepthLimit": {
      label: "Độ sâu tối đa của cây phòng ban",
      description: "Từ 1 đến 50 cấp, mặc định 15 (giới hạn của Feishu). Không thể tạo hoặc chuyển phòng ban nếu phòng ban đó hay đơn vị trực thuộc bất kỳ vượt giới hạn.",
    },
    "organization.directoryVisibility": {
      label: "Phạm vi hiển thị phòng ban trong danh bạ",
      description: "Phòng ban mà thành viên có thể xem qua giao diện danh bạ, API, MCP và bản xuất. Đặt theo tổ chức, phòng ban hoặc ngoại lệ nhóm (DEP-021).",
      options: { "everyone": "Tất cả phòng ban trong tổ chức", "own_and_descendants": "Chỉ phòng ban của mình và các đơn vị trực thuộc", "selected_departments": "Chỉ các phòng ban đã chọn" },
    },
    "organization.directoryVisibleDepartments": {
      label: "Phòng ban hiển thị trong danh bạ",
      description: "ID phòng ban hiển thị khi chỉ cho xem các phòng ban đã chọn. Bao gồm cả đơn vị trực thuộc.",
    },
    "organization.groups.memberCreation": {
      label: "Ai có thể tạo nhóm",
      description: "Cho phép thành viên tạo nhóm làm việc và danh sách gửi thư (members) hoặc chỉ quản trị viên tổ chức được tạo (admins_only).",
      options: { "admins_only": "Chỉ quản trị viên", "members": "Tất cả thành viên" },
    },
    "organization.seatLimit": {
      label: "Giới hạn giấy phép của tổ chức",
      description: "Số thành viên có giấy phép tối đa (1–300). Khách, thành viên bị tạm ngưng và đồng đội mẫu không chiếm suất.",
    },
    "organization.seatEnforcement": {
      label: "Cách áp dụng giới hạn giấy phép",
      description: "Khi đạt giới hạn, chặn thêm hoặc kích hoạt lại thành viên không phải khách (hard) hoặc cho phép vượt mức và cảnh báo (soft).",
      options: { "hard": "Giới hạn cứng (chặn thêm suất)", "soft": "Giới hạn mềm (cho phép vượt và cảnh báo)" },
    },
    "organization.seatWarningPercent": {
      label: "Ngưỡng cảnh báo sử dụng giấy phép (%)",
      description: "Tỷ lệ phần trăm chỗ được cấp phép đã dùng (50–99) để kích hoạt cảnh báo.",
    },
    "organization.directorySharing": {
      label: "Chia sẻ danh bạ nhân viên",
      description: "Chọn có cho phép thành viên không phải quản trị viên tìm kiếm và duyệt danh bạ tổ chức hay không.",
      options: { "enabled": "Bật (thành viên xem được danh bạ tổ chức)", "disabled": "Tắt (người không phải quản trị viên chỉ thấy mình)" },
    },
    "organization.directoryExternalSharing": {
      label: "Chia sẻ danh bạ ra ngoài",
      description: "Thông tin hồ sơ mà khách bên ngoài có thể xem về thành viên cùng chia sẻ tài liệu, cuộc trò chuyện hoặc sự kiện.",
      options: { "none": "Chỉ tên (ẩn email và chi tiết với khách)", "organization_users": "Thành viên cùng cộng tác (tên, email, chức danh, phòng ban)", "all_contacts": "Mọi liên hệ dùng chung và trường hiển thị" },
    },
    "organization.directoryVisibleFields": {
      label: "Trường hồ sơ hiển thị trong danh bạ",
      description: "Các trường thành viên khác nhìn thấy trên thẻ danh bạ: title, department, manager, phone, location, employeeId, costCenter, customAttributes.",
    },
    "organization.directoryEditableFields": {
      label: "Trường danh bạ thành viên được tự sửa",
      description: "Các trường thành viên được sửa trong hồ sơ của mình: reading, title, phone, location.",
    },
    "organization.privacy.minimumGroupSize": {
      label: "Quy mô nhóm tối thiểu cho báo cáo nhân sự",
      description: "Số người tối thiểu mỗi nhóm để hiện chỉ số tổng hợp trên trang tổng quan và báo cáo. Mặc định 10, không được dưới 5.",
    },
    "organization.departed.showAvatar": {
      label: "Hiện ảnh hồ sơ cuối của thành viên cũ",
      description: "Khi bật, lịch sử và thẻ cá nhân hiện ảnh cuối ở thang xám cho thành viên đã rời đi nhưng chưa bị xóa dữ liệu. Khi tắt, dùng chữ cái đầu tên.",
    },
  },
  "ar-SA": {
    "organization.welcomeLine": {
      label: "عبارة ترحيب بالأعضاء الجدد",
      description: "رسالة ترحيب خاصة من المؤسسة تظهر كنص عادي عند انضمام العضو.",
    },
    "organization.welcomeSkills": {
      label: "مهارات للأعضاء الجدد",
      description: "معرّفات مهارات المؤسسة المنشورة المراد تقديمها بترتيب العرض. لا يرى العضو إلا المهارات المتاحة له.",
    },
    "organization.trustedDomainsOnly": {
      label: "قصر التعاون الخارجي على النطاقات الموثوقة",
      description: "عند التفعيل، تقتصر مشاركة الملفات مع الضيوف ودعوتهم والمراسلة الخارجية على نطاقات المؤسسة التي تم التحقق منها ونطاقات الشركاء المدرجة في قائمة الثقة.",
    },
    "organization.welcomeSkillDepartments": {
      label: "مهارات الترحيب حسب القسم",
      description: "كائن JSON يربط معرّفات المهارات المنشورة بمصفوفات معرّفات الأقسام، مثل ‎{\"skill-1\":[\"dept-fin\"]}‎. لا يرى المهارات المرتبطة إلا أعضاء الأقسام المحدّدة وفروعها. تظل مهارات الترحيب الأخرى ظاهرة للجميع.",
    },
    "organization.departmentDepthLimit": {
      label: "الحد الأقصى لعمق شجرة الأقسام",
      description: "من 1 إلى 50 مستوى، والقيمة التلقائية 15 (حد Feishu). يُرفض إنشاء قسم أو نقله إن كان سيتجاوز الحد هو أو أي فرع منه.",
    },
    "organization.directoryVisibility": {
      label: "ظهور الأقسام في الدليل",
      description: "الأقسام المتاحة للأعضاء في واجهة الدليل وعبر API وMCP وفي الملفات المصدّرة. يمكن ضبطها حسب المؤسسة أو القسم أو استثناء المجموعة (DEP-021).",
      options: { "everyone": "جميع أقسام المؤسسة", "own_and_descendants": "أقسام العضو وأقسامها الفرعية فقط", "selected_departments": "الأقسام المحددة فقط" },
    },
    "organization.directoryVisibleDepartments": {
      label: "الأقسام الظاهرة في الدليل",
      description: "معرّفات الأقسام الظاهرة عند عرض الأقسام المحدّدة فقط. تشمل الأقسام الفرعية أيضًا.",
    },
    "organization.groups.memberCreation": {
      label: "من يمكنه إنشاء مجموعات",
      description: "السماح للأعضاء بإنشاء مجموعات العمل والقوائم البريدية (members) أو قصر ذلك على مشرفي المؤسسة (admins_only).",
      options: { "admins_only": "المشرفون فقط", "members": "جميع الأعضاء" },
    },
    "organization.seatLimit": {
      label: "الحد الأقصى لمقاعد المؤسسة المرخّصة",
      description: "أقصى عدد للأعضاء المرخّص لهم (من 1 إلى 300). لا يشغل الضيوف والأعضاء الموقوفون والزملاء التجريبيون أي مقاعد.",
    },
    "organization.seatEnforcement": {
      label: "آلية تطبيق الحد الأقصى للمقاعد",
      description: "عند بلوغ الحد، امنع إضافة الأعضاء غير الضيوف أو إعادة تفعيلهم (hard) أو اسمح بتجاوزه مع تنبيهات (soft).",
      options: { "hard": "حد صارم (منع إضافة مقاعد زائدة)", "soft": "حد مرن (السماح بالتجاوز مع تنبيه)" },
    },
    "organization.seatWarningPercent": {
      label: "حد التحذير من نسبة استخدام المقاعد (%)",
      description: "نسبة استخدام المقاعد المرخّصة (٥٠–٩٩) التي تؤدي إلى ظهور التحذير.",
    },
    "organization.directorySharing": {
      label: "مشاركة دليل الموظفين",
      description: "حدّد ما إذا كان بإمكان الأعضاء غير المشرفين البحث في دليل المؤسسة وتصفّحه.",
      options: { "enabled": "مفعّل (يمكن للأعضاء تصفّح دليل المؤسسة)", "disabled": "غير مفعّل (لا يرى غير المشرفين إلا أنفسهم)" },
    },
    "organization.directoryExternalSharing": {
      label: "مشاركة الدليل خارجيًا",
      description: "بيانات الملف الشخصي المتاحة للضيوف الخارجيين عن الأعضاء الذين يشاركونهم مستندات أو محادثات أو أحداثًا.",
      options: { "none": "الاسم فقط (إخفاء البريد والتفاصيل عن الضيوف)", "organization_users": "أعضاء المؤسسة المتعاونون (الاسم والبريد والمسمّى الوظيفي والقسم)", "all_contacts": "كل جهات الاتصال المشتركة والحقول الظاهرة" },
    },
    "organization.directoryVisibleFields": {
      label: "حقول الملف الشخصي الظاهرة في الدليل",
      description: "الحقول التي يراها الأعضاء الآخرون على بطاقات الدليل: ‎title, department, manager, phone, location, employeeId, costCenter, customAttributes‎.",
    },
    "organization.directoryEditableFields": {
      label: "حقول الدليل التي يعدّلها العضو بنفسه",
      description: "الحقول التي يمكن للأعضاء تعديلها في ملفاتهم: ‎reading, title, phone, location‎.",
    },
    "organization.privacy.minimumGroupSize": {
      label: "الحد الأدنى لحجم المجموعة في تقارير الأفراد",
      description: "أقل عدد من الأشخاص في كل مجموعة لعرض المؤشرات المجمّعة في لوحات المعلومات والتقارير. القيمة التلقائية 10 ولا يمكن أن تقل عن 5.",
    },
    "organization.departed.showAvatar": {
      label: "عرض آخر صورة للملف الشخصي للأعضاء السابقين",
      description: "عند التفعيل، تظهر آخر صورة للأعضاء السابقين الذين لم تُمحَ بياناتهم بتدرّج الرمادي في السجل والبطاقات الشخصية. عند التعطيل تظهر الأحرف الأولى.",
    },
  },
  "fa-IR": {
    "organization.welcomeLine": {
      label: "پیام خوشامدگویی به اعضای جدید",
      description: "پیامی از سازمان که هنگام پیوستن عضو به‌صورت متن ساده نشان داده می‌شود.",
    },
    "organization.welcomeSkills": {
      label: "مهارت‌های اعضای جدید",
      description: "شناسهٔ مهارت‌های منتشرشدهٔ سازمان به ترتیب نمایش. هر عضو فقط مهارت‌های در دسترس خود را می‌بیند.",
    },
    "organization.trustedDomainsOnly": {
      label: "محدود کردن همکاری بیرونی به دامنه‌های مورد اعتماد",
      description: "با فعال کردن این گزینه، اشتراک فایل با مهمانان، دعوت آن‌ها و ارسال پیام بیرونی به دامنه‌های تأییدشدهٔ سازمان و فهرست دامنه‌های شرکای مورد اعتماد محدود می‌شود.",
    },
    "organization.welcomeSkillDepartments": {
      label: "مهارت‌های آغازین بر اساس بخش",
      description: "شیء JSON که شناسهٔ مهارت‌های منتشرشده را به آرایهٔ شناسه‌های بخش‌ها نگاشت می‌کند، مانند ‎{\"skill-1\":[\"dept-fin\"]}‎. تنها اعضای بخش‌های تعیین‌شده و زیربخش‌هایشان مهارت‌های مرتبط را می‌بینند. بقیه برای همه نمایان می‌مانند.",
    },
    "organization.departmentDepthLimit": {
      label: "حداکثر عمق درخت بخش‌ها",
      description: "از ۱ تا ۵۰ سطح، با پیش‌فرض ۱۵ (حد Feishu). ایجاد یا جابه‌جایی بخشی که خودش یا یکی از زیربخش‌هایش از حد فراتر رود، رد می‌شود.",
    },
    "organization.directoryVisibility": {
      label: "نمایش بخش‌ها در فهرست",
      description: "بخش‌هایی که اعضا در رابط فهرست، API، ‏MCP و خروجی‌ها می‌بینند. برای هر سازمان، بخش یا استثنای گروه قابل تنظیم است (DEP-021).",
      options: { "everyone": "همهٔ بخش‌های سازمان", "own_and_descendants": "فقط بخش‌های خود فرد و زیربخش‌های آن‌ها", "selected_departments": "فقط بخش‌های انتخابی" },
    },
    "organization.directoryVisibleDepartments": {
      label: "بخش‌های نمایان در فهرست",
      description: "شناسهٔ بخش‌هایی که هنگام نمایش فقط بخش‌های منتخب دیده می‌شوند. زیربخش‌های آن‌ها هم نمایش داده می‌شوند.",
    },
    "organization.groups.memberCreation": {
      label: "چه کسانی می‌توانند گروه بسازند",
      description: "ایجاد گروه کاری و فهرست پستی برای اعضا (members) یا فقط برای مدیران سازمان (admins_only) مجاز باشد.",
      options: { "admins_only": "فقط مدیران سیستم", "members": "همهٔ اعضا" },
    },
    "organization.seatLimit": {
      label: "سقف مجوزهای سازمان",
      description: "حداکثر تعداد اعضای دارای مجوز (۱ تا ۳۰۰). مهمانان، اعضای تعلیق‌شده و هم‌تیمی‌های نمونه مجوز مصرف نمی‌کنند.",
    },
    "organization.seatEnforcement": {
      label: "نحوهٔ اعمال سقف مجوزها",
      description: "وقتی سقف پر شد، افزودن یا فعال‌سازی دوبارهٔ اعضای غیرمهمان را مسدود کنید (hard) یا با هشدار اجازهٔ عبور از سقف بدهید (soft).",
      options: { "hard": "سقف سخت (جلوگیری از افزودن بیشتر)", "soft": "سقف نرم (اجازهٔ عبور با هشدار)" },
    },
    "organization.seatWarningPercent": {
      label: "آستانهٔ هشدار مصرف مجوزها (٪)",
      description: "درصد استفاده از جایگاه‌های دارای مجوز (۵۰ تا ۹۹) که هشدار را فعال می‌کند.",
    },
    "organization.directorySharing": {
      label: "اشتراک‌گذاری فهرست کارکنان",
      description: "تعیین کنید اعضای غیرمدیر بتوانند فهرست سازمان را مرور و در آن جستجو کنند یا خیر.",
      options: { "enabled": "فعال (اعضا می‌توانند فهرست سازمان را ببینند)", "disabled": "غیرفعال (کاربران غیرمدیر فقط خود را می‌بینند)" },
    },
    "organization.directoryExternalSharing": {
      label: "اشتراک‌گذاری فهرست با افراد بیرونی",
      description: "اطلاعات نمایهٔ اعضایی که مهمانان بیرونی هنگام اشتراک سند، گفت‌وگو یا رویداد با آن‌ها می‌بینند.",
      options: { "none": "فقط نام (پنهان کردن ایمیل و جزئیات از مهمانان)", "organization_users": "اعضای همکار سازمان (نام، ایمیل، عنوان شغلی، بخش)", "all_contacts": "همهٔ مخاطبان مشترک و فیلدهای نمایان" },
    },
    "organization.directoryVisibleFields": {
      label: "فیلدهای نمایان نمایه در فهرست",
      description: "فیلدهای قابل مشاهده برای سایر اعضا روی کارت‌های فهرست: ‎title, department, manager, phone, location, employeeId, costCenter, customAttributes‎.",
    },
    "organization.directoryEditableFields": {
      label: "فیلدهای قابل ویرایش توسط خود عضو در فهرست",
      description: "فیلدهایی که اعضا می‌توانند در نمایهٔ خود ویرایش کنند: ‎reading, title, phone, location‎.",
    },
    "organization.privacy.minimumGroupSize": {
      label: "حداقل اندازهٔ گروه در گزارش‌های کارکنان",
      description: "حداقل افراد هر گروه برای نمایش شاخص‌های تجمیعی در داشبورد و گزارش‌ها. مقدار پیش‌فرض ۱۰ است و نمی‌تواند کمتر از ۵ باشد.",
    },
    "organization.departed.showAvatar": {
      label: "نمایش آخرین عکس نمایهٔ اعضای پیشین",
      description: "در صورت فعال بودن، آخرین عکس اعضای پیشین که داده‌هایشان پاک نشده در سوابق و کارت‌های افراد به رنگ خاکستری نمایش داده می‌شود. در غیر این صورت حرف اول نام نمایش داده می‌شود.",
    },
  },
} satisfies Record<string, Record<string, SettingTranslation>>;
