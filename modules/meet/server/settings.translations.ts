import zhCN from "./settings.zh-CN.ts";

export default {
  "zh-CN": zhCN,
  "zh-TW": {
    "meet.actionFollowUpDays": {
      label: "會議待辦事項到期後跟進天數",
      description: "會議待辦事項到期後（未設期限則從會議結束時起），主持會議的代理程式會繼續跟進幾天，然後自動停止。預設為 30 天。",
    },
    "meet.actionReminderLeadHours": {
      label: "會議待辦事項到期前提醒時間（小時）",
      description: "會議待辦事項到期前幾小時，主持會議的代理程式會私下提醒負責人。預設為 24 小時。",
    },
    "meet.agendaClosingMinutes": {
      label: "會議結束前幾分鐘開始收尾",
      description: "主持會議的代理程式在預定結束前幾分鐘開始收尾和總結，預設為 5 分鐘。",
    },
    "meet.agendaOffTopicSeconds": {
      label: "離題多久後建議暫擱（秒）",
      description: "討論偏離目前議程項目多少秒後，主持會議的代理程式會建議暫擱該話題。預設為 120 秒。",
    },
    "meet.agendaWarningPercent": {
      label: "議程項目時間提醒比例（%）",
      description: "議程項目用完預定時間的這個百分比時，主持會議的代理程式會發出時間提醒，預設為 80%。",
    },
    "meet.agentAttending": {
      label: "允許受邀成員派代理程式代為參會",
      description: "受邀的機構成員無法出席時，可選擇「派我的代理程式參加」。關閉後，即使主辦人允許，成員也無法派代理程式代為參會。",
    },
    "meet.agentHearing": {
      label: "允許代理程式收聽會議",
      description: "允許主辦人為指派的代理程式開啟全場收聽。關閉後，任何代理程式都無法收聽通話。",
    },
    "meet.agentHearingWithGuests": {
      label: "有訪客在場時允許代理程式收聽會議",
      description: "預設允許指派的代理程式在有訪客時收聽會議。關閉後，有訪客在場就無法開啟收聽，訪客加入時也會自動停止收聽。",
    },
    "meet.agentHosting": {
      label: "由代理程式主持會議",
      description: "允許主辦人指派自己的工作區代理程式主持會議。關閉後，所有人都無法指派，指派選項會停用並顯示原因。",
    },
    "meet.agentHostingMinutes": {
      label: "指派代理程式主持的最長時間",
      description: "指派代理程式主持單次通話的分鐘數上限。指派隨通話結束而終止。Google Meet 最長的會議時間為 1440 分鐘（一天）。",
    },
    "meet.defaultAccess": {
      label: "會議存取權",
      description: "選擇哪些已登入的使用者可直接加入新會議。預設的「信任」模式允許機構成員和受邀者直接加入，其他人須向主辦人申請。免登入訪客另依訪客連結規則入會。",
      options: { "open": "開放", "restricted": "受限", "trusted": "信任" },
    },
    "meet.allowOpenGuestLinks": {
      label: "允許開放式訪客連結",
      description: "主辦人可選擇開放入會。任何持有這類連結的人只要輸入顯示名稱就能加入，不需要密碼或主辦人核准。預設關閉。",
    },
    "meet.guestPasscodes": {
      label: "以電子郵件傳送專屬訪客邀請",
      description: "透過電子郵件向每位受邀訪客傳送專屬連結與密碼。訪客輸入顯示名稱和密碼即可免登入加入。關閉後，先前寄出的密碼也會失效。",
    },
    "meet.guests": {
      label: "會議訪客",
      description: "允許訪客免登入參會。主辦人可分享有密碼保護的連結，或逐一核准等候室中的訪客。關閉後，所有會議都不允許訪客加入。",
    },
    "meet.mediaApiAccess": {
      label: "允許程式存取會議媒體",
      description: "允許已授權的程式透過 HTTP、MCP 和 CLI 讀取會議媒體中繼資料、錄影及逐字稿。仍會逐項檢查權限，並將每次讀取寫入稽核記錄。",
    },
    "meet.present.followerRights": {
      label: "簡報跟隨者權限",
      description: "跟隨簡報檔案的參與者可依自己的雲端硬碟權限操作（預設），或在所有簡報中僅能查看。",
      options: { "own": "自己的權限", "view_only": "僅限查看" },
    },
    "meet.presentationThrottleMs": {
      label: "簡報檢視操作間隔（毫秒）",
      description: "簡報者向跟隨者傳送同類檢視操作的最短間隔。預設為 200 毫秒，與 Univer 的 SAME_OPERATION_SHARE_INTERVAL 相同。",
    },
  },
  "zh-HK": {
    "meet.actionFollowUpDays": {
      label: "會議待辦事項到期後跟進天數",
      description: "會議待辦事項到期後（未設期限則從會議結束時起），主持會議的代理程式會繼續跟進幾天，然後自動停止。預設為 30 天。",
    },
    "meet.actionReminderLeadHours": {
      label: "會議待辦事項到期前提醒時間（小時）",
      description: "會議待辦事項到期前幾小時，主持會議的代理程式會私下提醒負責人。預設為 24 小時。",
    },
    "meet.agendaClosingMinutes": {
      label: "會議結束前幾分鐘開始收尾",
      description: "主持會議的代理程式在預定結束前幾分鐘開始收尾和總結，預設為 5 分鐘。",
    },
    "meet.agendaOffTopicSeconds": {
      label: "離題多久後建議暫擱（秒）",
      description: "討論偏離當前議程項目多少秒後，主持會議的代理程式會建議暫擱該話題。預設為 120 秒。",
    },
    "meet.agendaWarningPercent": {
      label: "議程項目時間提醒比例（%）",
      description: "議程項目用完預定時間的這個百分比時，主持會議的代理程式會發出時間提醒，預設為 80%。",
    },
    "meet.agentAttending": {
      label: "允許受邀成員派代理程式代為參會",
      description: "獲邀的機構成員無法出席時，可選擇「派我的代理程式參加」。關閉後，即使主持人允許，成員也無法派代理程式代為參會。",
    },
    "meet.agentHearing": {
      label: "允許代理程式收聽會議",
      description: "允許主持人為獲指派的代理程式開啟全場收聽。關閉後，任何代理程式都無法收聽通話。",
    },
    "meet.agentHearingWithGuests": {
      label: "有訪客在場時允許代理程式收聽會議",
      description: "預設允許指派的代理程式在有訪客時收聽會議。關閉後，有訪客在場就無法開啟收聽，訪客加入時也會自動停止收聽。",
    },
    "meet.agentHosting": {
      label: "由代理程式主持會議",
      description: "允許主持人指派自己的工作區代理程式主持會議。關閉後，所有人都無法指派，指派選項會停用並顯示原因。",
    },
    "meet.agentHostingMinutes": {
      label: "指派代理程式主持的最長時間",
      description: "指派代理程式主持單次通話的分鐘數上限。指派隨通話結束而終止。Google Meet 最長的會議時間為 1440 分鐘（一天）。",
    },
    "meet.defaultAccess": {
      label: "會議存取權限",
      description: "選擇哪些已登入的用戶可直接加入新會議。預設的「信任」模式允許機構成員和獲邀者直接加入，其他人須向主持人申請。免登入訪客另按訪客連結規則入會。",
      options: { "open": "開放", "restricted": "受限制", "trusted": "信任" },
    },
    "meet.allowOpenGuestLinks": {
      label: "允許開放式訪客連結",
      description: "主持人可選擇開放入會。任何持有這類連結的人只需輸入顯示名稱即可加入，無需密碼或主持人批准。預設關閉。",
    },
    "meet.guestPasscodes": {
      label: "以電郵發送專屬訪客邀請",
      description: "透過電郵向每位獲邀訪客發送專屬連結與密碼。訪客輸入顯示名稱和密碼即可免登入加入。關閉後，之前發出的密碼亦會失效。",
    },
    "meet.guests": {
      label: "會議訪客",
      description: "允許訪客免登入參會。主持人可分享有密碼保護的連結，或逐一批准等候室中的訪客加入。關閉後，所有會議都不允許訪客加入。",
    },
    "meet.mediaApiAccess": {
      label: "允許程式存取會議媒體",
      description: "允許已授權的程式透過 HTTP、MCP 和 CLI 讀取會議媒體元數據、錄影及轉錄稿。仍會逐項檢查權限，並將每次讀取寫入審計紀錄。",
    },
    "meet.present.followerRights": {
      label: "簡報跟隨者權限",
      description: "跟隨簡報檔案的參與者可依自己的雲端硬碟權限操作（預設），或在所有簡報中僅能查看。",
      options: { "own": "自己的權限", "view_only": "僅限查看" },
    },
    "meet.presentationThrottleMs": {
      label: "簡報檢視操作間隔（毫秒）",
      description: "簡報者向跟隨者發送同類檢視操作的最短間隔。預設為 200 毫秒，與 Univer 的 SAME_OPERATION_SHARE_INTERVAL 相同。",
    },
  },
  "ja-JP": {
    "meet.actionFollowUpDays": {
      label: "会議の対応事項の期限後のフォロー日数",
      description: "会議の対応事項の期限後（期限がなければ会議終了後）、進行役のエージェントがフォローを続けてから自動で停止するまでの日数です。既定は 30 日です。",
    },
    "meet.actionReminderLeadHours": {
      label: "会議の対応事項を期限の何時間前に通知するか",
      description: "追跡中の会議の対応事項について、進行役のエージェントが期限の何時間前に担当者へ個別に通知するかを指定します。既定は 24 時間です。",
    },
    "meet.agendaClosingMinutes": {
      label: "会議終了の何分前からまとめに入るか",
      description: "進行役のエージェントが会議の終了予定時刻の何分前にまとめを始めるかを指定します。既定は 5 分です。",
    },
    "meet.agendaOffTopicSeconds": {
      label: "脱線した話題の保留を提案するまでの時間（秒）",
      description: "現在の議題から話がそれて何秒後に、進行役のエージェントがその話題の保留を提案するかを指定します。既定は 120 秒です。",
    },
    "meet.agendaWarningPercent": {
      label: "議題ごとの時間警告のしきい値（%）",
      description: "議題の割り当て時間のうち、進行役のエージェントが時間を知らせる時点の割合です。既定は 80% です。",
    },
    "meet.agentAttending": {
      label: "招待されたメンバーの代理としてエージェントが出席",
      description: "招待された組織のメンバーは欠席時に「自分のエージェントを参加させる」を選べます。オフの場合は主催者が許可しても代理出席はできません。",
    },
    "meet.agentHearing": {
      label: "エージェントによる会議音声の受信",
      description: "主催者が指名したエージェントに会議室全体の音声を聞かせられます。オフの場合、どのエージェントも通話を聞けません。",
    },
    "meet.agentHearingWithGuests": {
      label: "ゲストがいる会議でのエージェントによる音声の受信",
      description: "既定ではゲストがいても指名されたエージェントが会議を聞けます。オフの場合、ゲストがいる間は受信を開始できず、ゲストが参加すると自動で停止します。",
    },
    "meet.agentHosting": {
      label: "エージェントによる会議の主催",
      description: "主催者が自分のワークスペース エージェントに会議の進行を任せられます。オフの場合は誰も指名できず、指名オプションは無効になり理由が表示されます。",
    },
    "meet.agentHostingMinutes": {
      label: "エージェントに進行を任せる最長時間",
      description: "エージェントに通話の進行を任せる最長時間（分）です。通話終了時に任務も終了します。Google Meet の最長会議時間は 1440 分（1 日）です。",
    },
    "meet.defaultAccess": {
      label: "会議へのアクセス",
      description: "新しい会議に直接参加できるログイン済みユーザーを選びます。既定の「信頼済み」では組織のメンバーと招待された人が直接参加でき、他の人は主催者に許可を求めます。未ログインのゲストにはゲストリンクのルールが適用されます。",
      options: { "open": "オープン", "restricted": "制限付き", "trusted": "信頼済み" },
    },
    "meet.allowOpenGuestLinks": {
      label: "参加自由のゲストリンクを許可",
      description: "主催者が自由参加を選べます。このリンクを持つ人は表示名を入力するだけで、パスワードも主催者の承認も不要です。既定はオフです。",
    },
    "meet.guestPasscodes": {
      label: "ゲスト専用の招待をメールで送信",
      description: "招待した各ゲストに専用リンクとパスコードをメールで送ります。ゲストは表示名とパスコードでログインせずに参加できます。オフにすると送信済みのパスコードも無効になります。",
    },
    "meet.guests": {
      label: "会議のゲスト",
      description: "アカウントのないゲストも参加できます。主催者はパスワード付きリンクを共有するか、待機室で個別に承認できます。オフにすると、すべての会議でゲストの参加を禁止します。",
    },
    "meet.mediaApiAccess": {
      label: "プログラムによる会議メディアへのアクセス",
      description: "認可されたプログラムが HTTP、MCP、CLI で会議メディアのメタデータ、録画、文字起こしを読み取れます。各項目の権限を確認し、読み取りごとに監査ログに記録します。",
    },
    "meet.present.followerRights": {
      label: "プレゼンをフォローする参加者の権限",
      description: "提示中のファイルをフォローする参加者に自分のドライブの権限を適用するか（既定）、すべてのプレゼンで閲覧専用に制限するかを選びます。",
      options: { "own": "自分の権限", "view_only": "閲覧のみ" },
    },
    "meet.presentationThrottleMs": {
      label: "プレゼンの表示操作の送信間隔（ミリ秒）",
      description: "発表者がフォロワーに同じ種類の表示操作を送る最短間隔です。既定は Univer の SAME_OPERATION_SHARE_INTERVAL と同じ 200 ミリ秒です。",
    },
  },
  "ko-KR": {
    "meet.actionFollowUpDays": {
      label: "회의 할 일 기한 이후 후속 확인 기간(일)",
      description: "회의 할 일 기한이 지난 후(기한이 없으면 회의 종료 후) 진행 에이전트가 후속 확인을 계속하다 자동으로 중지하기까지의 기간입니다. 기본값은 30일입니다.",
    },
    "meet.actionReminderLeadHours": {
      label: "회의 할 일 기한 전 알림 시간",
      description: "진행 에이전트가 추적 중인 회의 할 일의 기한 몇 시간 전에 담당자에게 비공개 알림을 보낼지 설정합니다. 기본값은 24시간입니다.",
    },
    "meet.agendaClosingMinutes": {
      label: "회의 종료 전 마무리 시작 시점(분)",
      description: "진행 에이전트가 회의 종료 예정 시각 몇 분 전에 마무리와 요약을 시작할지 설정합니다. 기본값은 5분입니다.",
    },
    "meet.agendaOffTopicSeconds": {
      label: "주제 이탈 후 보류 제안까지 걸리는 시간(초)",
      description: "논의가 현재 안건에서 벗어난 후 진행 에이전트가 해당 주제 보류를 제안하기까지의 시간입니다. 기본값은 120초입니다.",
    },
    "meet.agendaWarningPercent": {
      label: "안건별 시간 알림 기준(%)",
      description: "안건별 배정 시간 중 진행 에이전트가 시간 알림을 보낼 시점의 비율입니다. 기본값은 80%입니다.",
    },
    "meet.agentAttending": {
      label: "초대받은 구성원 대신 에이전트 참석",
      description: "초대받은 조직 구성원이 참석할 수 없을 때 ‘내 에이전트 보내기’를 선택할 수 있습니다. 끄면 호스트가 허용해도 에이전트를 대신 보낼 수 없습니다.",
    },
    "meet.agentHearing": {
      label: "에이전트의 회의 청취 허용",
      description: "호스트가 지정한 에이전트에게 회의실 전체의 음성을 들을 수 있도록 허용합니다. 끄면 어떤 에이전트도 통화를 들을 수 없습니다.",
    },
    "meet.agentHearingWithGuests": {
      label: "게스트가 있는 회의에서 에이전트 청취 허용",
      description: "기본적으로 지정된 에이전트가 게스트가 있는 회의를 들을 수 있습니다. 끄면 게스트가 있는 동안 청취를 시작할 수 없고 게스트가 참여하면 자동으로 중지됩니다.",
    },
    "meet.agentHosting": {
      label: "에이전트의 회의 진행",
      description: "호스트가 자신의 워크스페이스 에이전트에게 회의 진행을 맡길 수 있습니다. 끄면 누구도 지정할 수 없으며 지정 옵션이 비활성화되고 이유가 표시됩니다.",
    },
    "meet.agentHostingMinutes": {
      label: "에이전트의 최대 회의 진행 시간",
      description: "에이전트에게 한 통화의 진행을 맡길 수 있는 최대 시간(분)입니다. 통화가 끝나면 지정도 종료됩니다. Google Meet의 최대 회의 시간은 1440분(하루)입니다.",
    },
    "meet.defaultAccess": {
      label: "회의 액세스",
      description: "새 회의에 바로 참여할 수 있는 로그인 사용자를 선택합니다. 기본값인 ‘신뢰’에서는 조직 구성원과 초대받은 사람은 바로 참여하고 나머지는 호스트의 허가를 받아야 합니다. 로그인하지 않은 게스트에게는 게스트 링크 규칙이 적용됩니다.",
      options: { "open": "공개", "restricted": "제한", "trusted": "신뢰" },
    },
    "meet.allowOpenGuestLinks": {
      label: "자유롭게 참여할 수 있는 게스트 링크 허용",
      description: "호스트가 자유 참여를 허용할 수 있습니다. 해당 링크가 있으면 누구나 비밀번호나 호스트 승인 없이 표시 이름만 입력해 참여할 수 있습니다. 기본적으로 꺼져 있습니다.",
    },
    "meet.guestPasscodes": {
      label: "게스트별 초대 이메일 보내기",
      description: "초대된 게스트마다 전용 링크와 암호를 이메일로 보냅니다. 게스트는 표시 이름과 암호를 입력하여 로그인 없이 참여합니다. 끄면 이미 발급된 암호도 무효가 됩니다.",
    },
    "meet.guests": {
      label: "회의 게스트",
      description: "계정이 없는 게스트도 참여할 수 있습니다. 호스트는 비밀번호로 보호된 링크를 공유하거나 대기실에서 개별적으로 승인할 수 있습니다. 끄면 모든 회의에서 게스트가 차단됩니다.",
    },
    "meet.mediaApiAccess": {
      label: "프로그램의 회의 미디어 액세스",
      description: "승인된 프로그램이 HTTP, MCP, CLI로 회의 미디어 메타데이터, 녹화, 스크립트를 읽을 수 있습니다. 항목별 권한은 그대로 적용되며 모든 읽기는 감사 로그에 기록됩니다.",
    },
    "meet.present.followerRights": {
      label: "발표를 따라보는 참여자 권한",
      description: "발표 파일을 따라보는 참여자에게 본인의 드라이브 권한을 적용하거나(기본값) 모든 발표에서 보기만 허용합니다.",
      options: { "own": "본인 권한", "view_only": "보기 전용" },
    },
    "meet.presentationThrottleMs": {
      label: "발표 화면 작업 전송 간격(ms)",
      description: "발표자가 따라보는 참여자에게 같은 유형의 화면 작업을 보내는 최소 간격입니다. 기본값은 Univer의 SAME_OPERATION_SHARE_INTERVAL과 같은 200ms입니다.",
    },
  },
  "fr-FR": {
    "meet.actionFollowUpDays": {
      label: "Suivi des actions après échéance (jours)",
      description: "Jours de suivi par l’agent après l’échéance d’une action, ou après la réunion en l’absence d’échéance, avant l’arrêt automatique. Par défaut 30 jours.",
    },
    "meet.actionReminderLeadHours": {
      label: "Rappel des actions avant échéance (heures)",
      description: "Nombre d’heures avant l’échéance d’une action suivie où l’agent envoie un rappel privé au responsable. Par défaut 24 heures.",
    },
    "meet.agendaClosingMinutes": {
      label: "Délai avant la fin pour entamer la conclusion (minutes)",
      description: "Nombre de minutes avant la fin prévue de la réunion où l’agent commence à conclure et à résumer. Par défaut 5 minutes.",
    },
    "meet.agendaOffTopicSeconds": {
      label: "Délai avant de proposer de reporter un sujet hors ordre du jour (s)",
      description: "Secondes de discussion hors sujet avant que l’agent qui anime la réunion propose de reprendre le sujet plus tard. Par défaut 120 secondes.",
    },
    "meet.agendaWarningPercent": {
      label: "Seuil d’alerte de durée par point de l’ordre du jour (%)",
      description: "Pourcentage du temps prévu pour un point à partir duquel l’agent qui anime la réunion donne une alerte. Par défaut 80 %.",
    },
    "meet.agentAttending": {
      label: "Participation des agents à la place des invités absents",
      description: "Les membres invités qui ne peuvent pas venir peuvent choisir « Envoyer mon agent ». Si l’option est désactivée, personne ne peut le faire, même avec l’accord de l’organisateur.",
    },
    "meet.agentHearing": {
      label: "Écoute des réunions par les agents",
      description: "L’organisateur peut autoriser l’agent désigné à écouter toute la salle. Si l’option est désactivée, aucun agent ne peut écouter l’appel.",
    },
    "meet.agentHearingWithGuests": {
      label: "Écoute des réunions avec invités par les agents",
      description: "Par défaut, l’agent désigné peut écouter en présence d’invités. Sinon, l’écoute est refusée en présence d’invités et s’arrête automatiquement dès qu’un invité rejoint l’appel.",
    },
    "meet.agentHosting": {
      label: "Réunions animées par des agents",
      description: "Permet à l’organisateur de confier la réunion à son agent de l’espace de travail. Sinon, personne ne peut désigner d’agent et l’option désactivée indique pourquoi.",
    },
    "meet.agentHostingMinutes": {
      label: "Durée maximale de la mission d’animation",
      description: "Nombre maximal de minutes pendant lesquelles l’agent anime un appel. Sa mission prend fin avec l’appel. Google Meet limite les réunions à 1440 minutes (un jour).",
    },
    "meet.defaultAccess": {
      label: "Accès à la réunion",
      description: "Choisissez qui peut entrer directement après connexion. En mode De confiance par défaut, les membres et les personnes invitées entrent, les autres demandent l’accès à l’organisateur. Sans connexion, les règles du lien invité s’appliquent.",
      options: { "open": "Ouvert", "restricted": "Restreint", "trusted": "De confiance" },
    },
    "meet.allowOpenGuestLinks": {
      label: "Autoriser les liens d’accès libre pour invités",
      description: "Les organisateurs peuvent proposer un accès libre. Toute personne disposant de ce lien peut entrer avec son seul nom à afficher, sans mot de passe ni accord de l’organisateur. Désactivé par défaut.",
    },
    "meet.guestPasscodes": {
      label: "Envoyer les invitations personnelles des visiteurs par e-mail",
      description: "Chaque invité reçoit un lien privé et un code par e-mail. Il saisit son nom à afficher et le code pour entrer sans se connecter. La désactivation invalide aussi les codes déjà envoyés.",
    },
    "meet.guests": {
      label: "Invités aux réunions",
      description: "Autorise les invités, même sans compte. Les organisateurs peuvent partager un lien protégé par mot de passe ou accepter les visiteurs dans la salle d’attente. Désactiver cette option bloque tous les invités.",
    },
    "meet.mediaApiAccess": {
      label: "Accès programmatique aux médias des réunions",
      description: "Permet aux programmes autorisés de lire les métadonnées des médias, enregistrements et transcriptions des réunions via HTTP, MCP et CLI. Les droits de chaque élément sont vérifiés et chaque lecture est auditée.",
    },
    "meet.present.followerRights": {
      label: "Droits des personnes suivant une présentation",
      description: "Les participants qui suivent un fichier présenté conservent leurs droits Drive (par défaut) ou sont limités à la lecture pour toutes les présentations.",
      options: { "own": "Droits personnels", "view_only": "Lecture seule" },
    },
    "meet.presentationThrottleMs": {
      label: "Intervalle entre actions d’affichage en présentation (ms)",
      description: "Intervalle minimal entre les actions d’affichage de même type transmises par le présentateur aux personnes qui le suivent. Par défaut 200 ms, comme SAME_OPERATION_SHARE_INTERVAL dans Univer.",
    },
  },
  "de-DE": {
    "meet.actionFollowUpDays": {
      label: "Nachverfolgung von Besprechungsaufgaben nach Fälligkeit (Tage)",
      description: "Tage, die der leitende Agent eine Aufgabe nach Fälligkeit oder ohne Frist nach Besprechungsende weiterverfolgt, bevor er automatisch aufhört. Standardmäßig 30 Tage.",
    },
    "meet.actionReminderLeadHours": {
      label: "Erinnerung an Besprechungsaufgaben vor Fälligkeit (Stunden)",
      description: "Stunden vor Fälligkeit einer verfolgten Aufgabe, zu denen der leitende Agent die zuständige Person privat erinnert. Standardmäßig 24 Stunden.",
    },
    "meet.agendaClosingMinutes": {
      label: "Minuten vor Ende für den Beginn der Abschlussrunde",
      description: "Wie viele Minuten vor dem geplanten Ende der leitende Agent mit Abschluss und Zusammenfassung beginnt. Standardmäßig 5 Minuten.",
    },
    "meet.agendaOffTopicSeconds": {
      label: "Zeit bis zum Vorschlag, ein Nebenthema zu vertagen (s)",
      description: "Sekunden, die das Gespräch vom aktuellen Tagesordnungspunkt abweichen darf, bevor der leitende Agent vorschlägt, das Thema zu vertagen. Standardmäßig 120 Sekunden.",
    },
    "meet.agendaWarningPercent": {
      label: "Zeitwarnung pro Tagesordnungspunkt (%)",
      description: "Anteil der vorgesehenen Zeit für einen Tagesordnungspunkt, bei dem der leitende Agent warnt. Standardmäßig 80 %.",
    },
    "meet.agentAttending": {
      label: "Agenten für verhinderte Eingeladene teilnehmen lassen",
      description: "Eingeladene Mitglieder der Organisation können bei Verhinderung „Meinen Agenten schicken“ wählen. Bei deaktivierter Option ist das auch mit Zustimmung des Gastgebers nicht möglich.",
    },
    "meet.agentHearing": {
      label: "Agenten das Mithören bei Besprechungen erlauben",
      description: "Gastgeber können dem beauftragten Agenten das Mithören im gesamten Raum erlauben. Bei deaktivierter Option kann kein Agent den Anruf hören.",
    },
    "meet.agentHearingWithGuests": {
      label: "Agenten bei Besprechungen mit Gästen mithören lassen",
      description: "Standardmäßig kann der beauftragte Agent auch bei anwesenden Gästen mithören. Andernfalls ist das bei Gästen gesperrt und das Mithören endet automatisch, sobald ein Gast beitritt.",
    },
    "meet.agentHosting": {
      label: "Besprechungen von Agenten leiten lassen",
      description: "Gastgeber können ihren eigenen Arbeitsbereichsagenten mit der Leitung beauftragen. Bei deaktivierter Einstellung ist das für niemanden möglich. Die gesperrte Option zeigt den Grund an.",
    },
    "meet.agentHostingMinutes": {
      label: "Maximale Dauer der Beauftragung als Gastgeber",
      description: "Maximale Minuten für die Leitung eines Anrufs durch einen Agenten. Der Auftrag endet mit dem Anruf. In Google Meet dauert eine Besprechung höchstens 1440 Minuten (ein Tag).",
    },
    "meet.defaultAccess": {
      label: "Besprechungszugang",
      description: "Legt fest, wer angemeldet direkt beitreten kann. Mit „Vertrauenswürdig“ (Standard) treten Organisationsmitglieder und Eingeladene direkt bei, andere fragen beim Gastgeber an. Ohne Anmeldung gelten die Regeln des Gastlinks.",
      options: { "open": "Offen", "restricted": "Eingeschränkt", "trusted": "Vertrauenswürdig" },
    },
    "meet.allowOpenGuestLinks": {
      label: "Offene Gastlinks zulassen",
      description: "Gastgeber können freien Eintritt erlauben. Mit diesem Link genügt der Anzeigename zum Beitritt, ohne Passwort oder Zustimmung des Gastgebers. Standardmäßig deaktiviert.",
    },
    "meet.guestPasscodes": {
      label: "Persönliche Gastzugänge per E-Mail senden",
      description: "Jeder eingeladene Gast erhält per E-Mail einen privaten Link und einen Zugangscode. Anzeigename und Code genügen für den Beitritt ohne Anmeldung. Beim Deaktivieren verfallen auch bereits versandte Codes.",
    },
    "meet.guests": {
      label: "Gäste in Besprechungen",
      description: "Erlaubt Gäste auch ohne Konto. Gastgeber können einen passwortgeschützten Link teilen oder Gäste im Warteraum einzeln zulassen. Bei deaktivierter Option sind Gäste in allen Besprechungen gesperrt.",
    },
    "meet.mediaApiAccess": {
      label: "Programmzugriff auf Besprechungsmedien",
      description: "Erlaubt autorisierten Programmen, Medienmetadaten, Aufzeichnungen und Transkripte von Besprechungen über HTTP, MCP und CLI zu lesen. Die Rechte werden pro Element geprüft und jeder Lesezugriff wird protokolliert.",
    },
    "meet.present.followerRights": {
      label: "Rechte beim Folgen einer Präsentation",
      description: "Wer einer präsentierten Datei folgt, nutzt die eigenen Drive-Rechte (Standard) oder darf in allen Präsentationen nur lesen.",
      options: { "own": "Eigene Rechte", "view_only": "Nur ansehen" },
    },
    "meet.presentationThrottleMs": {
      label: "Intervall für Präsentationsansichten (ms)",
      description: "Mindestabstand zwischen gleichartigen Ansichtsaktionen, die der Präsentierende an die Folgenden sendet. Standardmäßig 200 ms wie SAME_OPERATION_SHARE_INTERVAL in Univer.",
    },
  },
  "es-ES": {
    "meet.actionFollowUpDays": {
      label: "Seguimiento de tareas de reunión tras el vencimiento (días)",
      description: "Días que el agente sigue una tarea tras vencer el plazo o, si no lo tiene, tras la reunión, antes de detenerse automáticamente. Por defecto, 30 días.",
    },
    "meet.actionReminderLeadHours": {
      label: "Antelación del recordatorio de tareas de reunión (horas)",
      description: "Horas antes del vencimiento de una tarea en seguimiento en que el agente envía un recordatorio privado al responsable. Por defecto, 24 horas.",
    },
    "meet.agendaClosingMinutes": {
      label: "Minutos antes del final para iniciar el cierre",
      description: "Cuántos minutos antes del final previsto de la reunión empieza el agente a cerrar y resumir. Por defecto, 5 minutos.",
    },
    "meet.agendaOffTopicSeconds": {
      label: "Tiempo antes de proponer aplazar una desviación del tema (s)",
      description: "Segundos de debate fuera del punto actual antes de que el agente que dirige la reunión proponga dejar el tema para más tarde. Por defecto, 120 segundos.",
    },
    "meet.agendaWarningPercent": {
      label: "Umbral de aviso de tiempo por punto del orden del día (%)",
      description: "Porcentaje del tiempo asignado a un punto en el que el agente que dirige la reunión avisa del tiempo. Por defecto, 80 %.",
    },
    "meet.agentAttending": {
      label: "Asistencia de agentes en lugar de invitados ausentes",
      description: "Los miembros invitados que no puedan asistir pueden elegir «Enviar a mi agente». Si se desactiva, nadie puede hacerlo aunque el anfitrión lo permita.",
    },
    "meet.agentHearing": {
      label: "Permitir que los agentes escuchen las reuniones",
      description: "El anfitrión puede permitir al agente designado escuchar a toda la sala. Si se desactiva, ningún agente puede escuchar la llamada.",
    },
    "meet.agentHearingWithGuests": {
      label: "Permitir que los agentes escuchen reuniones con invitados",
      description: "Por defecto, el agente designado puede escuchar cuando hay invitados. Si se desactiva, no puede empezar a escuchar con invitados presentes y deja de hacerlo en cuanto entra uno.",
    },
    "meet.agentHosting": {
      label: "Reuniones dirigidas por agentes",
      description: "Permite al anfitrión encargar la reunión a su agente del espacio de trabajo. Si se desactiva, nadie puede designar un agente y la opción inhabilitada muestra el motivo.",
    },
    "meet.agentHostingMinutes": {
      label: "Duración máxima del encargo de dirigir la reunión",
      description: "Máximo de minutos que el agente puede dirigir una llamada. El encargo termina con la llamada. Google Meet limita las reuniones a 1440 minutos (un día).",
    },
    "meet.defaultAccess": {
      label: "Acceso a la reunión",
      description: "Elige quién puede entrar directamente tras iniciar sesión. Con «De confianza» (predeterminado), entran miembros de la organización e invitados. Los demás deben pedir permiso al anfitrión. Sin iniciar sesión se aplican las reglas del enlace de invitado.",
      options: { "open": "Abierto", "restricted": "Restringido", "trusted": "De confianza" },
    },
    "meet.allowOpenGuestLinks": {
      label: "Permitir enlaces de acceso libre para invitados",
      description: "Los anfitriones pueden permitir el acceso libre. Quien tenga ese enlace solo necesita indicar su nombre visible, sin contraseña ni aprobación del anfitrión. Desactivado por defecto.",
    },
    "meet.guestPasscodes": {
      label: "Enviar invitaciones personales por correo a los visitantes",
      description: "Cada visitante invitado recibe por correo un enlace privado y un código. Puede entrar sin iniciar sesión con su nombre visible y el código. Al desactivar la opción también se invalidan los códigos ya enviados.",
    },
    "meet.guests": {
      label: "Invitados en las reuniones",
      description: "Permite invitados incluso sin cuenta. Los anfitriones pueden compartir un enlace protegido por contraseña o admitir a los visitantes en la sala de espera. Desactivar la opción bloquea a todos los invitados.",
    },
    "meet.mediaApiAccess": {
      label: "Acceso programático al contenido multimedia de reuniones",
      description: "Permite a programas autorizados leer metadatos multimedia, grabaciones y transcripciones de reuniones por HTTP, MCP y CLI. Se respetan los permisos de cada elemento y se audita cada lectura.",
    },
    "meet.present.followerRights": {
      label: "Permisos de quienes siguen una presentación",
      description: "Quienes siguen un archivo presentado conservan sus permisos de Drive (predeterminado) o solo pueden ver el archivo en todas las presentaciones.",
      options: { "own": "Permisos propios", "view_only": "Solo lectura" },
    },
    "meet.presentationThrottleMs": {
      label: "Intervalo de acciones de vista de presentación (ms)",
      description: "Intervalo mínimo entre acciones de vista del mismo tipo enviadas por el presentador a quienes le siguen. Por defecto 200 ms, igual que SAME_OPERATION_SHARE_INTERVAL de Univer.",
    },
  },
  "ca-ES": {
    "meet.actionFollowUpDays": {
      label: "Seguiment de tasques de reunió després del venciment (dies)",
      description: "Dies que l’agent fa el seguiment d’una tasca un cop vençut el termini o, si no en té, després de la reunió, abans d’aturar-se automàticament. Per defecte, 30 dies.",
    },
    "meet.actionReminderLeadHours": {
      label: "Antelació del recordatori de tasques de reunió (hores)",
      description: "Hores abans del venciment d’una tasca en seguiment en què l’agent envia un recordatori privat al responsable. Per defecte, 24 hores.",
    },
    "meet.agendaClosingMinutes": {
      label: "Minuts abans del final per iniciar el tancament",
      description: "Quants minuts abans del final previst de la reunió comença l’agent a tancar i resumir. Per defecte, 5 minuts.",
    },
    "meet.agendaOffTopicSeconds": {
      label: "Temps abans de proposar ajornar un tema desviat (s)",
      description: "Segons de debat fora del punt actual abans que l’agent que dirigeix la reunió proposi deixar el tema per a més tard. Per defecte, 120 segons.",
    },
    "meet.agendaWarningPercent": {
      label: "Llindar d’avís de temps per punt de l’ordre del dia (%)",
      description: "Percentatge del temps assignat a un punt en què l’agent que dirigeix la reunió avisa del temps. Per defecte, 80 %.",
    },
    "meet.agentAttending": {
      label: "Assistència d’agents en lloc dels convidats absents",
      description: "Els membres convidats que no puguin assistir-hi poden triar «Envia el meu agent». Si es desactiva, ningú no ho pot fer encara que l’amfitrió ho permeti.",
    },
    "meet.agentHearing": {
      label: "Permet que els agents escoltin les reunions",
      description: "L’amfitrió pot permetre a l’agent designat escoltar tota la sala. Si es desactiva, cap agent no pot escoltar la trucada.",
    },
    "meet.agentHearingWithGuests": {
      label: "Permet que els agents escoltin reunions amb convidats",
      description: "Per defecte, l’agent designat pot escoltar quan hi ha convidats. Si es desactiva, no pot començar a escoltar si n’hi ha i deixa de fer-ho tan bon punt n’entra un.",
    },
    "meet.agentHosting": {
      label: "Reunions dirigides per agents",
      description: "Permet a l’amfitrió encarregar la reunió al seu agent de l’espai de treball. Si es desactiva, ningú no pot designar cap agent i l’opció inhabilitada mostra el motiu.",
    },
    "meet.agentHostingMinutes": {
      label: "Durada màxima de l’encàrrec de dirigir la reunió",
      description: "Màxim de minuts que l’agent pot dirigir una trucada. L’encàrrec acaba amb la trucada. Google Meet limita les reunions a 1440 minuts (un dia).",
    },
    "meet.defaultAccess": {
      label: "Accés a la reunió",
      description: "Tria qui pot entrar directament amb la sessió iniciada. Amb «De confiança» (per defecte), hi entren els membres de l’organització i els convidats. Els altres han de demanar permís a l’amfitrió. Sense iniciar sessió s’apliquen les regles de l’enllaç de convidat.",
      options: { "open": "Obert", "restricted": "Restringit", "trusted": "De confiança" },
    },
    "meet.allowOpenGuestLinks": {
      label: "Permet enllaços d’accés lliure per a convidats",
      description: "Els amfitrions poden permetre l’accés lliure. Qui tingui aquest enllaç només ha d’indicar el nom visible, sense contrasenya ni aprovació de l’amfitrió. Desactivat per defecte.",
    },
    "meet.guestPasscodes": {
      label: "Envia invitacions personals per correu als visitants",
      description: "Cada visitant convidat rep per correu un enllaç privat i un codi. Pot entrar sense iniciar sessió amb el nom visible i el codi. En desactivar l’opció també s’anul·len els codis ja enviats.",
    },
    "meet.guests": {
      label: "Convidats a les reunions",
      description: "Permet convidats fins i tot sense compte. Els amfitrions poden compartir un enllaç protegit amb contrasenya o admetre els visitants a la sala d’espera. Desactivar l’opció bloqueja tots els convidats.",
    },
    "meet.mediaApiAccess": {
      label: "Accés programàtic al contingut multimèdia de les reunions",
      description: "Permet als programes autoritzats llegir metadades multimèdia, gravacions i transcripcions de reunions per HTTP, MCP i CLI. Es respecten els permisos de cada element i s’audita cada lectura.",
    },
    "meet.present.followerRights": {
      label: "Permisos de qui segueix una presentació",
      description: "Qui segueix un fitxer presentat conserva els seus permisos de Drive (per defecte) o només pot veure’l a totes les presentacions.",
      options: { "own": "Permisos propis", "view_only": "Només lectura" },
    },
    "meet.presentationThrottleMs": {
      label: "Interval d’accions de visualització de la presentació (ms)",
      description: "Interval mínim entre accions de visualització del mateix tipus enviades pel presentador a qui el segueix. Per defecte 200 ms, com SAME_OPERATION_SHARE_INTERVAL d’Univer.",
    },
  },
  "it-IT": {
    "meet.actionFollowUpDays": {
      label: "Monitoraggio delle attività della riunione dopo la scadenza (giorni)",
      description: "Giorni per cui l’agente continua a seguire un’attività dopo la scadenza o, se manca, dopo la riunione, prima di fermarsi automaticamente. Valore predefinito 30 giorni.",
    },
    "meet.actionReminderLeadHours": {
      label: "Anticipo del promemoria per attività della riunione (ore)",
      description: "Ore prima della scadenza di un’attività monitorata in cui l’agente invia un promemoria privato al responsabile. Valore predefinito 24 ore.",
    },
    "meet.agendaClosingMinutes": {
      label: "Minuti prima della fine per avviare la conclusione",
      description: "Quanti minuti prima della fine prevista della riunione l’agente inizia la conclusione e il riepilogo. Valore predefinito 5 minuti.",
    },
    "meet.agendaOffTopicSeconds": {
      label: "Tempo prima di proporre il rinvio di un tema fuori programma (s)",
      description: "Secondi di discussione fuori dal punto corrente prima che l’agente che conduce la riunione proponga di rimandare l’argomento. Valore predefinito 120 secondi.",
    },
    "meet.agendaWarningPercent": {
      label: "Soglia di avviso per punto all’ordine del giorno (%)",
      description: "Percentuale del tempo assegnato a un punto al raggiungimento della quale l’agente che conduce la riunione invia un avviso. Valore predefinito 80%.",
    },
    "meet.agentAttending": {
      label: "Partecipazione degli agenti al posto degli invitati assenti",
      description: "I membri invitati che non possono partecipare possono scegliere «Invia il mio agente». Se l’opzione è disattivata, nessuno può farlo, neppure con il consenso dell’organizzatore.",
    },
    "meet.agentHearing": {
      label: "Consenti agli agenti di ascoltare le riunioni",
      description: "L’organizzatore può consentire all’agente designato di ascoltare tutta la sala. Se l’opzione è disattivata, nessun agente può ascoltare la chiamata.",
    },
    "meet.agentHearingWithGuests": {
      label: "Consenti agli agenti di ascoltare le riunioni con ospiti",
      description: "Per impostazione predefinita l’agente designato può ascoltare in presenza di ospiti. Se l’opzione è disattivata, l’ascolto è vietato in loro presenza e si interrompe appena entra un ospite.",
    },
    "meet.agentHosting": {
      label: "Riunioni gestite dagli agenti",
      description: "Consente all’organizzatore di affidare la riunione al proprio agente dell’area di lavoro. Se disattivata, nessuno può nominare un agente e l’opzione non disponibile ne indica il motivo.",
    },
    "meet.agentHostingMinutes": {
      label: "Durata massima dell’incarico di conduzione",
      description: "Minuti massimi per cui l’agente può gestire una chiamata. L’incarico termina con la chiamata. Google Meet limita le riunioni a 1440 minuti (un giorno).",
    },
    "meet.defaultAccess": {
      label: "Accesso alla riunione",
      description: "Scegli chi può entrare direttamente dopo l’accesso. Con l’opzione predefinita «Con accesso fidato» entrano membri dell’organizzazione e invitati. Gli altri chiedono il permesso all’organizzatore. Senza accesso valgono le regole del link per ospiti.",
      options: { "open": "Aperto", "restricted": "Limitato", "trusted": "Con accesso fidato" },
    },
    "meet.allowOpenGuestLinks": {
      label: "Consenti link ad accesso libero per gli ospiti",
      description: "Gli organizzatori possono consentire l’accesso libero. Chiunque abbia il link può entrare con il solo nome visualizzato, senza password né approvazione dell’organizzatore. Disattivato per impostazione predefinita.",
    },
    "meet.guestPasscodes": {
      label: "Invia inviti personali agli ospiti via email",
      description: "Ogni ospite invitato riceve via email un link privato e un codice. Può entrare senza autenticarsi usando il nome visualizzato e il codice. La disattivazione invalida anche i codici già inviati.",
    },
    "meet.guests": {
      label: "Ospiti nelle riunioni",
      description: "Ammette ospiti anche senza account. Gli organizzatori possono condividere un link protetto da password o ammettere i visitatori in sala d’attesa. Disattivando l’opzione si bloccano tutti gli ospiti.",
    },
    "meet.mediaApiAccess": {
      label: "Accesso programmatico ai contenuti multimediali delle riunioni",
      description: "Consente ai programmi autorizzati di leggere metadati multimediali, registrazioni e trascrizioni delle riunioni tramite HTTP, MCP e CLI. Vengono verificati i permessi di ogni elemento e registrate tutte le letture nel log di controllo.",
    },
    "meet.present.followerRights": {
      label: "Permessi di chi segue una presentazione",
      description: "Chi segue un file presentato mantiene i propri permessi di Drive (opzione predefinita) o ha accesso in sola visualizzazione in tutte le presentazioni.",
      options: { "own": "Permessi personali", "view_only": "Solo visualizzazione" },
    },
    "meet.presentationThrottleMs": {
      label: "Intervallo tra operazioni di visualizzazione della presentazione (ms)",
      description: "Intervallo minimo tra operazioni di visualizzazione dello stesso tipo inviate dal relatore a chi lo segue. Il valore predefinito è 200 ms, come SAME_OPERATION_SHARE_INTERVAL di Univer.",
    },
  },
  "pt-BR": {
    "meet.actionFollowUpDays": {
      label: "Acompanhamento das tarefas da reunião após o prazo (dias)",
      description: "Dias que o agente acompanha uma tarefa após o vencimento ou, se não houver prazo, após a reunião, antes de parar automaticamente. O padrão é 30 dias.",
    },
    "meet.actionReminderLeadHours": {
      label: "Antecedência do lembrete de tarefas da reunião (horas)",
      description: "Quantas horas antes do vencimento da tarefa acompanhada o agente envia um lembrete privado ao responsável. O padrão é 24 horas.",
    },
    "meet.agendaClosingMinutes": {
      label: "Minutos antes do fim para iniciar o encerramento",
      description: "Quantos minutos antes do fim previsto da reunião o agente começa o encerramento e o resumo. O padrão é 5 minutos.",
    },
    "meet.agendaOffTopicSeconds": {
      label: "Tempo até sugerir adiar um assunto fora da pauta (s)",
      description: "Segundos de discussão fora do item atual antes que o agente que conduz a reunião sugira deixar o assunto para depois. O padrão é 120 segundos.",
    },
    "meet.agendaWarningPercent": {
      label: "Limite de aviso de tempo por item da pauta (%)",
      description: "Percentual do tempo previsto para um item em que o agente que conduz a reunião emite um aviso. O padrão é 80%.",
    },
    "meet.agentAttending": {
      label: "Participação de agentes no lugar de convidados ausentes",
      description: "Membros convidados que não puderem comparecer podem escolher “Enviar meu agente”. Se desativada, ninguém pode fazer isso, mesmo com a permissão do organizador.",
    },
    "meet.agentHearing": {
      label: "Permitir que os agentes ouçam as reuniões",
      description: "O organizador pode permitir que o agente designado ouça toda a sala. Se a opção estiver desativada, nenhum agente poderá ouvir a chamada.",
    },
    "meet.agentHearingWithGuests": {
      label: "Permitir que os agentes ouçam reuniões com visitantes",
      description: "Por padrão, o agente designado pode ouvir na presença de visitantes. Se desativada, a escuta não pode começar com visitantes presentes e para automaticamente quando um entra.",
    },
    "meet.agentHosting": {
      label: "Reuniões conduzidas por agentes",
      description: "Permite ao organizador atribuir a condução da reunião ao próprio agente do espaço de trabalho. Se desativada, ninguém pode designar um agente e a opção indisponível mostra o motivo.",
    },
    "meet.agentHostingMinutes": {
      label: "Duração máxima da atribuição de organização",
      description: "Máximo de minutos em que o agente pode conduzir uma chamada. A atribuição termina com a chamada. O Google Meet limita as reuniões a 1440 minutos (um dia).",
    },
    "meet.defaultAccess": {
      label: "Acesso à reunião",
      description: "Escolha quem pode entrar diretamente após fazer login. Com a opção padrão “Confiável”, membros da organização e convidados entram, os demais pedem permissão ao organizador. Sem login, valem as regras do link de visitante.",
      options: { "open": "Aberto", "restricted": "Restrito", "trusted": "Confiável" },
    },
    "meet.allowOpenGuestLinks": {
      label: "Permitir links de livre acesso para visitantes",
      description: "Os organizadores podem permitir acesso livre. Quem tiver esse link pode entrar só com o nome de exibição, sem senha ou aprovação do organizador. Desativado por padrão.",
    },
    "meet.guestPasscodes": {
      label: "Enviar convites individuais por e-mail aos visitantes",
      description: "Cada visitante convidado recebe por e-mail um link privado e um código. Para entrar sem fazer login, informa o nome de exibição e o código. Desativar a opção invalida também os códigos já enviados.",
    },
    "meet.guests": {
      label: "Visitantes nas reuniões",
      description: "Permite visitantes mesmo sem conta. Os organizadores podem compartilhar um link protegido por senha ou admitir os visitantes na sala de espera. Desativar a opção bloqueia todos os visitantes.",
    },
    "meet.mediaApiAccess": {
      label: "Acesso programático à mídia das reuniões",
      description: "Permite que programas autorizados leiam metadados de mídia, gravações e transcrições das reuniões via HTTP, MCP e CLI. As permissões de cada item são respeitadas e cada leitura é auditada.",
    },
    "meet.present.followerRights": {
      label: "Permissões de quem acompanha uma apresentação",
      description: "Quem acompanha um arquivo apresentado usa as próprias permissões do Drive (padrão) ou só pode visualizar em todas as apresentações.",
      options: { "own": "Permissões próprias", "view_only": "Somente visualização" },
    },
    "meet.presentationThrottleMs": {
      label: "Intervalo de ações de visualização da apresentação (ms)",
      description: "Intervalo mínimo entre ações de visualização do mesmo tipo enviadas pelo apresentador a quem o acompanha. O padrão é 200 ms, como SAME_OPERATION_SHARE_INTERVAL do Univer.",
    },
  },
  "ru-RU": {
    "meet.actionFollowUpDays": {
      label: "Контроль задач встречи после срока (дни)",
      description: "Сколько дней ведущий агент следит за задачей после срока, а если его нет — после встречи, прежде чем автоматически прекратить контроль. По умолчанию 30 дней.",
    },
    "meet.actionReminderLeadHours": {
      label: "За сколько часов до срока напоминать о задачах встречи",
      description: "За сколько часов до срока отслеживаемой задачи ведущий агент отправляет ответственному личное напоминание. По умолчанию 24 часа.",
    },
    "meet.agendaClosingMinutes": {
      label: "За сколько минут до конца начать подведение итогов",
      description: "За сколько минут до запланированного окончания встречи ведущий агент начинает подводить итоги. По умолчанию 5 минут.",
    },
    "meet.agendaOffTopicSeconds": {
      label: "Время до предложения отложить постороннюю тему (с)",
      description: "Через сколько секунд после отклонения от текущего пункта ведущий агент предлагает отложить обсуждение темы. По умолчанию 120 секунд.",
    },
    "meet.agendaWarningPercent": {
      label: "Порог предупреждения о времени по пункту повестки (%)",
      description: "Доля выделенного на пункт времени, по достижении которой ведущий агент предупреждает о времени. По умолчанию 80 %.",
    },
    "meet.agentAttending": {
      label: "Участие агентов вместо отсутствующих приглашённых",
      description: "Приглашённые участники организации, которые не могут прийти, могут выбрать «Отправить моего агента». При отключении это невозможно даже с разрешения ведущего.",
    },
    "meet.agentHearing": {
      label: "Разрешить агентам слушать встречи",
      description: "Ведущий может разрешить назначенному агенту слышать всю комнату. Если отключить, ни один агент не сможет слушать звонок.",
    },
    "meet.agentHearingWithGuests": {
      label: "Разрешить агентам слушать встречи с гостями",
      description: "По умолчанию назначенный агент может слушать встречу при гостях. Если отключить, при гостях нельзя начать прослушивание, а при входе гостя оно автоматически прекращается.",
    },
    "meet.agentHosting": {
      label: "Проведение встреч агентами",
      description: "Ведущий может поручить проведение встречи своему агенту рабочего пространства. Если отключить, назначить агента не сможет никто, а рядом с недоступной опцией появится причина.",
    },
    "meet.agentHostingMinutes": {
      label: "Максимальный срок назначения ведущим",
      description: "Сколько минут агент может вести один звонок. Полномочия заканчиваются вместе со звонком. В Google Meet встреча длится не более 1440 минут (сутки).",
    },
    "meet.defaultAccess": {
      label: "Доступ к встрече",
      description: "Выберите, кто из вошедших в аккаунт может присоединиться сразу. В режиме «Доверенный» по умолчанию участники организации и приглашённые входят сразу, остальные просят разрешения у ведущего. Без входа действуют правила гостевой ссылки.",
      options: { "open": "Открытый", "restricted": "Ограниченный", "trusted": "Доверенный" },
    },
    "meet.allowOpenGuestLinks": {
      label: "Разрешить гостевые ссылки со свободным входом",
      description: "Ведущие могут разрешить свободный вход. Любой, у кого есть такая ссылка, может присоединиться, указав только отображаемое имя, без пароля и одобрения ведущего. По умолчанию отключено.",
    },
    "meet.guestPasscodes": {
      label: "Отправлять личные приглашения гостям по почте",
      description: "Каждый приглашённый гость получает на почту личную ссылку и код. Для участия без входа в аккаунт нужно ввести отображаемое имя и код. При отключении ранее отправленные коды тоже перестают действовать.",
    },
    "meet.guests": {
      label: "Гости на встречах",
      description: "Разрешает гостям участвовать даже без аккаунта. Ведущие могут поделиться ссылкой с паролем или одобрять гостей в комнате ожидания. Отключение запрещает гостям вход на все встречи.",
    },
    "meet.mediaApiAccess": {
      label: "Программный доступ к медиаматериалам встреч",
      description: "Разрешает авторизованным программам читать метаданные медиа, записи и расшифровки встреч через HTTP, MCP и CLI. Права проверяются для каждого материала, все чтения фиксируются в журнале аудита.",
    },
    "meet.present.followerRights": {
      label: "Права зрителей презентации",
      description: "Для зрителей действуют их права на файл на Диске (по умолчанию) либо во всех презентациях разрешён только просмотр.",
      options: { "own": "Свои права", "view_only": "Только просмотр" },
    },
    "meet.presentationThrottleMs": {
      label: "Интервал операций с видом презентации (мс)",
      description: "Минимальный интервал между однотипными действиями с видом, которые докладчик передаёт зрителям. По умолчанию 200 мс, как SAME_OPERATION_SHARE_INTERVAL в Univer.",
    },
  },
  "pl-PL": {
    "meet.actionFollowUpDays": {
      label: "Monitorowanie zadań ze spotkania po terminie (dni)",
      description: "Ile dni po terminie zadania lub po spotkaniu, gdy nie ma terminu, agent prowadzący kontynuuje monitorowanie przed automatycznym zakończeniem. Domyślnie 30 dni.",
    },
    "meet.actionReminderLeadHours": {
      label: "Wyprzedzenie przypomnienia o zadaniach ze spotkania (godziny)",
      description: "Ile godzin przed terminem monitorowanego zadania agent prowadzący wysyła prywatne przypomnienie osobie odpowiedzialnej. Domyślnie 24 godziny.",
    },
    "meet.agendaClosingMinutes": {
      label: "Liczba minut przed końcem na rozpoczęcie podsumowania",
      description: "Ile minut przed planowanym końcem spotkania agent prowadzący zaczyna podsumowanie i zakończenie. Domyślnie 5 minut.",
    },
    "meet.agendaOffTopicSeconds": {
      label: "Czas do propozycji odłożenia pobocznego tematu (s)",
      description: "Po ilu sekundach dyskusji poza bieżącym punktem agent prowadzący proponuje odłożenie tematu na później. Domyślnie 120 sekund.",
    },
    "meet.agendaWarningPercent": {
      label: "Próg ostrzeżenia o czasie punktu porządku obrad (%)",
      description: "Procent czasu przeznaczonego na punkt, po którym agent prowadzący spotkanie ostrzega o upływie czasu. Domyślnie 80%.",
    },
    "meet.agentAttending": {
      label: "Udział agentów zamiast nieobecnych zaproszonych osób",
      description: "Zaproszeni członkowie organizacji, którzy nie mogą przyjść, mogą wybrać „Wyślij mojego agenta”. Po wyłączeniu nikt nie może tego zrobić nawet za zgodą prowadzącego.",
    },
    "meet.agentHearing": {
      label: "Zezwalaj agentom na słuchanie spotkań",
      description: "Prowadzący może pozwolić wyznaczonemu agentowi słuchać całego pokoju. Po wyłączeniu żaden agent nie może słuchać rozmowy.",
    },
    "meet.agentHearingWithGuests": {
      label: "Zezwalaj agentom na słuchanie spotkań z gośćmi",
      description: "Domyślnie wyznaczony agent może słuchać w obecności gości. Po wyłączeniu nie może zacząć słuchania przy gościach, a dołączenie gościa automatycznie przerywa słuchanie.",
    },
    "meet.agentHosting": {
      label: "Prowadzenie spotkań przez agentów",
      description: "Prowadzący może powierzyć spotkanie własnemu agentowi obszaru roboczego. Po wyłączeniu nikt nie może wyznaczyć agenta, a niedostępna opcja wskazuje przyczynę.",
    },
    "meet.agentHostingMinutes": {
      label: "Maksymalny czas powierzenia prowadzenia",
      description: "Maksymalna liczba minut prowadzenia jednego połączenia przez agenta. Zadanie kończy się wraz z rozmową. W Google Meet spotkanie trwa najwyżej 1440 minut (dobę).",
    },
    "meet.defaultAccess": {
      label: "Dostęp do spotkania",
      description: "Wybierz, kto po zalogowaniu może dołączyć od razu. W domyślnym trybie Zaufany członkowie organizacji i zaproszone osoby wchodzą bez pytania, pozostali proszą prowadzącego o zgodę. Bez logowania obowiązują zasady linku dla gości.",
      options: { "open": "Otwarty", "restricted": "Ograniczony", "trusted": "Zaufany" },
    },
    "meet.allowOpenGuestLinks": {
      label: "Zezwalaj na linki swobodnego dostępu dla gości",
      description: "Prowadzący mogą zezwolić na swobodny dostęp. Każdy, kto ma taki link, może wejść po podaniu wyświetlanej nazwy, bez hasła i zgody prowadzącego. Domyślnie wyłączone.",
    },
    "meet.guestPasscodes": {
      label: "Wysyłaj gościom indywidualne zaproszenia e-mailem",
      description: "Każdy zaproszony gość otrzymuje e-mailem prywatny link i kod. Może wejść bez logowania po podaniu wyświetlanej nazwy i kodu. Wyłączenie unieważnia też wcześniej wysłane kody.",
    },
    "meet.guests": {
      label: "Goście na spotkaniach",
      description: "Pozwala dołączać gościom, także bez konta. Prowadzący mogą udostępnić link chroniony hasłem lub wpuszczać gości z poczekalni. Wyłączenie blokuje wszystkich gości.",
    },
    "meet.mediaApiAccess": {
      label: "Programowy dostęp do multimediów spotkania",
      description: "Pozwala upoważnionym programom odczytywać metadane multimediów, nagrania i transkrypcje spotkań przez HTTP, MCP i CLI. Uprawnienia są sprawdzane dla każdego elementu, a każdy odczyt trafia do dziennika audytu.",
    },
    "meet.present.followerRights": {
      label: "Uprawnienia osób śledzących prezentację",
      description: "Osoby śledzące prezentowany plik korzystają z własnych uprawnień na Dysku (domyślnie) albo mogą tylko wyświetlać pliki we wszystkich prezentacjach.",
      options: { "own": "Własne uprawnienia", "view_only": "Tylko wyświetlanie" },
    },
    "meet.presentationThrottleMs": {
      label: "Odstęp działań widoku prezentacji (ms)",
      description: "Minimalny odstęp między działaniami widoku tego samego typu wysyłanymi przez prezentera do osób śledzących. Domyślnie 200 ms, jak SAME_OPERATION_SHARE_INTERVAL w Univer.",
    },
  },
  "sk-SK": {
    "meet.actionFollowUpDays": {
      label: "Sledovanie úloh zo stretnutia po termíne (dni)",
      description: "Koľko dní po termíne úlohy alebo po skončení stretnutia, ak termín chýba, vedúci agent pokračuje v sledovaní úlohy, kým automaticky prestane. Predvolene 30 dní.",
    },
    "meet.actionReminderLeadHours": {
      label: "Predstih pripomenutia úloh zo stretnutia (hodiny)",
      description: "Koľko hodín pred termínom sledovanej úlohy vedúci agent pošle zodpovednej osobe súkromné pripomenutie. Predvolene 24 hodín.",
    },
    "meet.agendaClosingMinutes": {
      label: "Počet minút pred koncom na začatie záveru",
      description: "Koľko minút pred plánovaným koncom stretnutia začne vedúci agent so záverom a zhrnutím. Predvolene 5 minút.",
    },
    "meet.agendaOffTopicSeconds": {
      label: "Čas do návrhu odložiť odbočku od témy (s)",
      description: "Po koľkých sekundách diskusie mimo aktuálneho bodu vedúci agent navrhne odložiť tému na neskôr. Predvolene 120 sekúnd.",
    },
    "meet.agendaWarningPercent": {
      label: "Hranica upozornenia na čas bodu programu (%)",
      description: "Percento času vyhradeného na bod programu, pri ktorom vedúci agent upozorní na čas. Predvolene 80 %.",
    },
    "meet.agentAttending": {
      label: "Účasť agentov namiesto neprítomných pozvaných",
      description: "Pozvaní členovia organizácie, ktorí sa nemôžu zúčastniť, môžu vybrať „Poslať môjho agenta“. Po vypnutí to nikto nemôže urobiť ani so súhlasom hostiteľa.",
    },
    "meet.agentHearing": {
      label: "Povoliť agentom počúvať stretnutia",
      description: "Hostiteľ môže poverenému agentovi povoliť počúvanie celej miestnosti. Po vypnutí nemôže hovor počúvať žiadny agent.",
    },
    "meet.agentHearingWithGuests": {
      label: "Povoliť agentom počúvať stretnutia s hosťami",
      description: "Poverený agent môže predvolene počúvať aj za prítomnosti hostí. Po vypnutí sa počúvanie v ich prítomnosti nedá spustiť a pri príchode hosťa sa automaticky zastaví.",
    },
    "meet.agentHosting": {
      label: "Vedenie stretnutí agentmi",
      description: "Hostiteľ môže poveriť vedením stretnutia svojho agenta pracovného priestoru. Po vypnutí nikto nemôže poveriť agenta a neaktívna voľba zobrazí dôvod.",
    },
    "meet.agentHostingMinutes": {
      label: "Najdlhšie poverenie vedením stretnutia",
      description: "Najviac minút, počas ktorých môže agent viesť hovor. Poverenie sa končí spolu s hovorom. V Google Meet trvá stretnutie najviac 1440 minút (jeden deň).",
    },
    "meet.defaultAccess": {
      label: "Prístup k stretnutiu",
      description: "Vyberte, kto sa po prihlásení môže pripojiť priamo. V predvolenom režime Dôveryhodný vstupujú členovia organizácie a pozvaní priamo, ostatní žiadajú o povolenie hostiteľa. Bez prihlásenia platia pravidlá odkazu pre hostí.",
      options: { "open": "Otvorený", "restricted": "Obmedzený", "trusted": "Dôveryhodný" },
    },
    "meet.allowOpenGuestLinks": {
      label: "Povoliť odkazy pre hostí s voľným vstupom",
      description: "Hostitelia môžu povoliť voľný vstup. Každému s týmto odkazom stačí zadať zobrazované meno bez hesla či súhlasu hostiteľa. Predvolene vypnuté.",
    },
    "meet.guestPasscodes": {
      label: "Odosielať hosťom osobné pozvánky e-mailom",
      description: "Každý pozvaný hosť dostane e-mailom súkromný odkaz a kód. Po zadaní zobrazovaného mena a kódu vstúpi bez prihlásenia. Vypnutím stratia platnosť aj odoslané kódy.",
    },
    "meet.guests": {
      label: "Hostia na stretnutiach",
      description: "Povoľuje vstup hosťom aj bez účtu. Hostitelia môžu zdieľať odkaz chránený heslom alebo vpúšťať hostí z čakárne. Vypnutie zablokuje všetkých hostí.",
    },
    "meet.mediaApiAccess": {
      label: "Programový prístup k médiám stretnutia",
      description: "Oprávnené programy môžu čítať metadáta médií, nahrávky a prepisy stretnutí cez HTTP, MCP a CLI. Povolenia sa overujú pre každú položku a každé čítanie sa zapíše do denníka auditu.",
    },
    "meet.present.followerRights": {
      label: "Práva ľudí sledujúcich prezentáciu",
      description: "Účastníci sledujúci prezentovaný súbor používajú svoje práva na Disku (predvolené) alebo môžu súbor vo všetkých prezentáciách iba zobraziť.",
      options: { "own": "Vlastné práva", "view_only": "Iba zobrazenie" },
    },
    "meet.presentationThrottleMs": {
      label: "Interval operácií zobrazenia prezentácie (ms)",
      description: "Najkratší interval medzi operáciami zobrazenia rovnakého typu odoslanými prezentujúcim sledujúcim. Predvolene 200 ms ako SAME_OPERATION_SHARE_INTERVAL v Univer.",
    },
  },
  "id-ID": {
    "meet.actionFollowUpDays": {
      label: "Tindak lanjut tugas rapat setelah jatuh tempo (hari)",
      description: "Jumlah hari agen pemimpin menindaklanjuti tugas setelah jatuh tempo atau setelah rapat jika tidak ada tenggat, sebelum berhenti otomatis. Default 30 hari.",
    },
    "meet.actionReminderLeadHours": {
      label: "Pengingat tugas rapat sebelum tenggat (jam)",
      description: "Berapa jam sebelum tenggat tugas yang dipantau agen pemimpin mengirim pengingat pribadi kepada penanggung jawab. Default 24 jam.",
    },
    "meet.agendaClosingMinutes": {
      label: "Menit sebelum rapat berakhir untuk memulai penutupan",
      description: "Berapa menit sebelum jadwal berakhirnya rapat agen pemimpin mulai menutup dan merangkum. Default 5 menit.",
    },
    "meet.agendaOffTopicSeconds": {
      label: "Waktu sebelum menyarankan penundaan topik di luar agenda (dtk)",
      description: "Jumlah detik pembahasan menyimpang dari butir agenda saat ini sebelum agen pemimpin menyarankan untuk menundanya. Default 120 detik.",
    },
    "meet.agendaWarningPercent": {
      label: "Ambang peringatan waktu per butir agenda (%)",
      description: "Persentase waktu yang dialokasikan untuk satu butir agenda saat agen pemimpin rapat memberi peringatan waktu. Default 80%.",
    },
    "meet.agentAttending": {
      label: "Agen menghadiri rapat mewakili undangan yang berhalangan",
      description: "Anggota organisasi yang diundang dan berhalangan hadir dapat memilih “Kirim agen saya”. Jika dinonaktifkan, tidak seorang pun dapat melakukannya meski host mengizinkan.",
    },
    "meet.agentHearing": {
      label: "Izinkan agen mendengarkan rapat",
      description: "Host dapat mengizinkan agen yang ditunjuk mendengarkan seluruh ruang. Jika dinonaktifkan, tidak ada agen yang dapat mendengarkan panggilan.",
    },
    "meet.agentHearingWithGuests": {
      label: "Izinkan agen mendengarkan rapat dengan tamu",
      description: "Secara default, agen yang ditunjuk dapat mendengarkan saat ada tamu. Jika dinonaktifkan, agen tidak dapat mulai mendengarkan saat ada tamu dan otomatis berhenti saat tamu bergabung.",
    },
    "meet.agentHosting": {
      label: "Agen memimpin rapat",
      description: "Host dapat menugaskan agen ruang kerjanya sendiri untuk memimpin rapat. Jika dinonaktifkan, tidak seorang pun dapat menunjuk agen dan opsi yang tidak tersedia menampilkan alasannya.",
    },
    "meet.agentHostingMinutes": {
      label: "Durasi maksimum penugasan sebagai host",
      description: "Jumlah menit maksimum agen ditugaskan memimpin satu panggilan. Tugas berakhir bersama panggilan. Durasi rapat terlama di Google Meet adalah 1440 menit (satu hari).",
    },
    "meet.defaultAccess": {
      label: "Akses rapat",
      description: "Pilih pengguna yang bisa langsung bergabung setelah login. Dalam mode default Tepercaya, anggota organisasi dan undangan langsung masuk, lainnya meminta izin host. Tanpa login, berlaku aturan link tamu.",
      options: { "open": "Terbuka", "restricted": "Terbatas", "trusted": "Tepercaya" },
    },
    "meet.allowOpenGuestLinks": {
      label: "Izinkan link tamu terbuka",
      description: "Host dapat mengizinkan akses terbuka. Siapa saja yang memiliki link tersebut dapat bergabung cukup dengan nama tampilan, tanpa sandi atau persetujuan host. Nonaktif secara default.",
    },
    "meet.guestPasscodes": {
      label: "Kirim undangan pribadi tamu melalui email",
      description: "Setiap tamu undangan menerima link pribadi dan kode akses melalui email. Tamu memasukkan nama tampilan dan kode untuk bergabung tanpa login. Menonaktifkannya juga membatalkan kode lama.",
    },
    "meet.guests": {
      label: "Tamu dalam rapat",
      description: "Mengizinkan tamu bergabung meski tanpa akun. Host dapat membagikan link bersandi atau menerima tamu dari ruang tunggu. Menonaktifkannya akan memblokir semua tamu.",
    },
    "meet.mediaApiAccess": {
      label: "Akses terprogram ke media rapat",
      description: "Mengizinkan program berwenang membaca metadata media, rekaman, dan transkrip rapat melalui HTTP, MCP, dan CLI. Izin tiap item tetap diperiksa dan setiap pembacaan diaudit.",
    },
    "meet.present.followerRights": {
      label: "Hak pengikut presentasi",
      description: "Peserta yang mengikuti file presentasi menggunakan hak Drive sendiri (default) atau hanya dapat melihat dalam semua presentasi.",
      options: { "own": "Hak sendiri", "view_only": "Hanya lihat" },
    },
    "meet.presentationThrottleMs": {
      label: "Interval tindakan tampilan presentasi (ms)",
      description: "Interval minimum antara tindakan tampilan sejenis yang dikirim penyaji kepada pengikut. Default 200 ms, sama dengan SAME_OPERATION_SHARE_INTERVAL di Univer.",
    },
  },
  "vi-VN": {
    "meet.actionFollowUpDays": {
      label: "Theo dõi việc cần làm sau hạn chót của cuộc họp (ngày)",
      description: "Số ngày tác nhân chủ trì tiếp tục theo dõi việc cần làm sau hạn chót hoặc sau cuộc họp nếu không có hạn, rồi tự động dừng. Mặc định 30 ngày.",
    },
    "meet.actionReminderLeadHours": {
      label: "Nhắc việc cần làm của cuộc họp trước hạn (giờ)",
      description: "Số giờ trước hạn của việc đang theo dõi để tác nhân chủ trì gửi lời nhắc riêng cho người phụ trách. Mặc định 24 giờ.",
    },
    "meet.agendaClosingMinutes": {
      label: "Số phút bắt đầu tổng kết trước khi kết thúc",
      description: "Số phút trước giờ kết thúc dự kiến để tác nhân chủ trì bắt đầu tổng kết cuộc họp. Mặc định 5 phút.",
    },
    "meet.agendaOffTopicSeconds": {
      label: "Thời gian lạc đề trước khi đề xuất gác lại (giây)",
      description: "Số giây thảo luận lệch khỏi mục hiện tại trước khi tác nhân chủ trì đề xuất gác chủ đề đó lại. Mặc định 120 giây.",
    },
    "meet.agendaWarningPercent": {
      label: "Ngưỡng nhắc thời gian cho từng mục trong chương trình họp (%)",
      description: "Tỷ lệ thời gian đã dùng so với thời lượng dự kiến của một mục để tác nhân chủ trì nhắc giờ. Mặc định 80%.",
    },
    "meet.agentAttending": {
      label: "Tác nhân dự họp thay người được mời vắng mặt",
      description: "Thành viên tổ chức được mời nhưng không thể tham dự có thể chọn “Cử tác nhân của tôi tham dự”. Khi tắt, không ai có thể cử tác nhân dù người tổ chức cho phép.",
    },
    "meet.agentHearing": {
      label: "Cho phép tác nhân nghe cuộc họp",
      description: "Người tổ chức có thể cho tác nhân được chỉ định nghe toàn bộ phòng họp. Khi tắt, không tác nhân nào được nghe cuộc gọi.",
    },
    "meet.agentHearingWithGuests": {
      label: "Cho phép tác nhân nghe cuộc họp có khách",
      description: "Mặc định tác nhân được chỉ định có thể nghe khi có khách. Khi tắt, không thể bắt đầu nghe nếu có khách và hệ thống tự dừng nghe khi khách tham gia.",
    },
    "meet.agentHosting": {
      label: "Tác nhân chủ trì cuộc họp",
      description: "Cho phép người tổ chức chỉ định tác nhân không gian làm việc của mình chủ trì cuộc họp. Khi tắt, không ai có thể chỉ định tác nhân và tùy chọn bị vô hiệu hóa sẽ hiển thị lý do.",
    },
    "meet.agentHostingMinutes": {
      label: "Thời gian ủy nhiệm chủ trì tối đa",
      description: "Số phút tối đa có thể giao tác nhân chủ trì một cuộc gọi. Nhiệm vụ kết thúc cùng cuộc gọi. Thời lượng họp tối đa của Google Meet là 1440 phút (một ngày).",
    },
    "meet.defaultAccess": {
      label: "Quyền tham gia cuộc họp",
      description: "Chọn người dùng đã đăng nhập được vào thẳng cuộc họp mới. Với chế độ Tin cậy mặc định, thành viên tổ chức và người được mời vào ngay, người khác phải xin phép người tổ chức. Khách không đăng nhập tuân theo quy tắc của liên kết dành cho khách.",
      options: { "open": "Mở", "restricted": "Hạn chế", "trusted": "Tin cậy" },
    },
    "meet.allowOpenGuestLinks": {
      label: "Cho phép liên kết tự do tham gia cho khách",
      description: "Người tổ chức có thể cho phép tự do tham gia. Ai có liên kết đó chỉ cần nhập tên hiển thị, không cần mật khẩu hay người tổ chức phê duyệt. Mặc định tắt.",
    },
    "meet.guestPasscodes": {
      label: "Gửi lời mời riêng cho khách qua email",
      description: "Mỗi khách được mời nhận liên kết riêng và mã truy cập qua email. Họ nhập tên hiển thị và mã để tham gia mà không cần đăng nhập. Khi tắt, các mã đã gửi cũng mất hiệu lực.",
    },
    "meet.guests": {
      label: "Khách trong cuộc họp",
      description: "Cho phép khách tham gia kể cả khi không có tài khoản. Người tổ chức có thể chia sẻ liên kết có mật khẩu hoặc duyệt từng khách trong phòng chờ. Khi tắt, mọi cuộc họp đều chặn khách.",
    },
    "meet.mediaApiAccess": {
      label: "Quyền truy cập nội dung cuộc họp qua chương trình",
      description: "Cho phép chương trình được ủy quyền đọc siêu dữ liệu truyền thông, bản ghi và bản chép lời cuộc họp qua HTTP, MCP và CLI. Vẫn kiểm tra quyền từng mục và ghi nhật ký kiểm toán mỗi lần đọc.",
    },
    "meet.present.followerRights": {
      label: "Quyền của người theo dõi bản trình bày",
      description: "Người theo dõi tệp được trình bày dùng quyền Drive của mình (mặc định) hoặc chỉ được xem trong mọi lần trình bày.",
      options: { "own": "Quyền của bản thân", "view_only": "Chỉ xem" },
    },
    "meet.presentationThrottleMs": {
      label: "Khoảng cách giữa các thao tác hiển thị khi trình bày (ms)",
      description: "Khoảng cách tối thiểu giữa các thao tác hiển thị cùng loại mà người trình bày gửi cho người theo dõi. Mặc định 200 ms, bằng SAME_OPERATION_SHARE_INTERVAL của Univer.",
    },
  },
  "ar-SA": {
    "meet.actionFollowUpDays": {
      label: "متابعة مهام الاجتماع بعد الاستحقاق (بالأيام)",
      description: "عدد أيام متابعة الوكيل المضيف للمهمة بعد استحقاقها أو بعد انتهاء الاجتماع إن لم يكن لها موعد استحقاق، قبل التوقف تلقائيًا. المدة التلقائية 30 يومًا.",
    },
    "meet.actionReminderLeadHours": {
      label: "التذكير بمهام الاجتماع قبل الاستحقاق (بالساعات)",
      description: "عدد الساعات التي يسبق بها التذكير الخاص الذي يرسله الوكيل المضيف للمسؤول موعد استحقاق المهمة المتابَعة. المدة التلقائية 24 ساعة.",
    },
    "meet.agendaClosingMinutes": {
      label: "عدد الدقائق قبل النهاية لبدء الختام",
      description: "عدد الدقائق التي يبدأ فيها الوكيل المضيف الختام والتلخيص قبل موعد انتهاء الاجتماع. المدة التلقائية 5 دقائق.",
    },
    "meet.agendaOffTopicSeconds": {
      label: "مدة الخروج عن الموضوع قبل اقتراح التأجيل (ثوانٍ)",
      description: "عدد ثواني النقاش خارج البند الحالي قبل أن يقترح الوكيل المضيف تأجيل الموضوع. المدة التلقائية 120 ثانية.",
    },
    "meet.agendaWarningPercent": {
      label: "نسبة التنبيه بالوقت لكل بند في جدول الأعمال (%)",
      description: "النسبة التي عند بلوغها من الوقت المخصّص لبند يصدر الوكيل المضيف تنبيهًا بالوقت. القيمة التلقائية 80%.",
    },
    "meet.agentAttending": {
      label: "حضور الوكلاء نيابةً عن المدعوين الغائبين",
      description: "يمكن لأعضاء المؤسسة المدعوين الذين يتعذر حضورهم اختيار «إرسال وكيلي». عند الإيقاف لا يمكن لأحد إرسال وكيل حتى لو سمح المضيف بذلك.",
    },
    "meet.agentHearing": {
      label: "السماح للوكلاء بالاستماع إلى الاجتماعات",
      description: "يمكن للمضيف السماح للوكيل المعيّن بالاستماع إلى الغرفة بأكملها. عند الإيقاف لا يستطيع أي وكيل الاستماع إلى المكالمة.",
    },
    "meet.agentHearingWithGuests": {
      label: "السماح للوكلاء بالاستماع إلى الاجتماعات بحضور ضيوف",
      description: "يمكن للوكيل المعيّن الاستماع بحضور ضيوف تلقائيًا. عند الإيقاف لا يمكن بدء الاستماع بحضور ضيوف ويتوقف تلقائيًا عند انضمام ضيف.",
    },
    "meet.agentHosting": {
      label: "استضافة الوكلاء للاجتماعات",
      description: "يتيح للمضيف تكليف وكيله في مساحة العمل بإدارة الاجتماع. عند الإيقاف لا يمكن لأحد تعيين وكيل ويظهر الخيار معطّلًا مع السبب.",
    },
    "meet.agentHostingMinutes": {
      label: "أقصى مدة لتكليف الوكيل بالاستضافة",
      description: "أقصى عدد دقائق يمكن فيها تكليف الوكيل بإدارة مكالمة. ينتهي التكليف بانتهاء المكالمة. أقصى مدة لاجتماع في Google Meet هي 1440 دقيقة (يوم واحد).",
    },
    "meet.defaultAccess": {
      label: "الوصول إلى الاجتماع",
      description: "اختر من يمكنه الانضمام مباشرة بعد تسجيل الدخول. في وضع «موثوق» التلقائي يدخل أعضاء المؤسسة والمدعوون مباشرةً ويستأذن الآخرون المضيف. تسري قواعد رابط الضيوف على من يدخل دون تسجيل الدخول.",
      options: { "open": "مفتوح", "restricted": "مقيّد", "trusted": "موثوق" },
    },
    "meet.allowOpenGuestLinks": {
      label: "السماح بروابط الضيوف المفتوحة",
      description: "يمكن للمضيفين السماح بالدخول الحر. يكفي أن يكتب حامل الرابط اسم العرض للانضمام دون كلمة مرور أو موافقة المضيف. متوقف تلقائيًا.",
    },
    "meet.guestPasscodes": {
      label: "إرسال دعوات شخصية للضيوف بالبريد الإلكتروني",
      description: "يتلقّى كل ضيف مدعو رابطًا خاصًا ورمز دخول بالبريد الإلكتروني. يُدخل اسم العرض والرمز للانضمام دون تسجيل الدخول. يؤدي الإيقاف أيضًا إلى إبطال الرموز المرسلة سابقًا.",
    },
    "meet.guests": {
      label: "الضيوف في الاجتماعات",
      description: "يسمح بانضمام الضيوف حتى دون حساب. يمكن للمضيفين مشاركة رابط محمي بكلمة مرور أو قبول الضيوف من غرفة الانتظار. يؤدي الإيقاف إلى منع جميع الضيوف.",
    },
    "meet.mediaApiAccess": {
      label: "الوصول البرمجي إلى وسائط الاجتماع",
      description: "يتيح للبرامج المفوّضة قراءة البيانات الوصفية لوسائط الاجتماع والتسجيلات والنصوص المفرغة عبر HTTP وMCP وCLI. تُفحص أذونات كل عنصر وتُسجّل كل قراءة في سجل التدقيق.",
    },
    "meet.present.followerRights": {
      label: "أذونات متابعي العرض التقديمي",
      description: "يستخدم متابعو الملف المعروض أذوناتهم في Drive (تلقائيًا) أو تقتصر صلاحياتهم على المشاهدة في كل العروض.",
      options: { "own": "الأذونات الشخصية", "view_only": "المشاهدة فقط" },
    },
    "meet.presentationThrottleMs": {
      label: "الفاصل بين عمليات عرض التقديم (مللي ثانية)",
      description: "أقصر فاصل بين عمليات العرض من النوع نفسه التي يرسلها مقدّم العرض إلى المتابعين. القيمة التلقائية 200 مللي ثانية، مثل SAME_OPERATION_SHARE_INTERVAL في Univer.",
    },
  },
  "fa-IR": {
    "meet.actionFollowUpDays": {
      label: "پیگیری کارهای جلسه پس از سررسید (روز)",
      description: "تعداد روزهایی که عامل میزبان پس از سررسید کار یا در نبود سررسید پس از پایان جلسه، پیگیری را ادامه می‌دهد و سپس خودکار متوقف می‌کند. پیش‌فرض 30 روز است.",
    },
    "meet.actionReminderLeadHours": {
      label: "زمان یادآوری کارهای جلسه پیش از سررسید (ساعت)",
      description: "چند ساعت پیش از سررسید کار تحت پیگیری، عامل میزبان یادآوری خصوصی برای مسئول آن بفرستد. پیش‌فرض 24 ساعت است.",
    },
    "meet.agendaClosingMinutes": {
      label: "چند دقیقه پیش از پایان جمع‌بندی آغاز شود",
      description: "چند دقیقه پیش از پایان برنامه‌ریزی‌شدهٔ جلسه، عامل میزبان جمع‌بندی را آغاز کند. پیش‌فرض 5 دقیقه است.",
    },
    "meet.agendaOffTopicSeconds": {
      label: "مدت انحراف از موضوع پیش از پیشنهاد تعویق (ثانیه)",
      description: "چند ثانیه پس از منحرف شدن بحث از بند فعلی، عامل میزبان پیشنهاد کند موضوع برای بعد بماند. پیش‌فرض 120 ثانیه است.",
    },
    "meet.agendaWarningPercent": {
      label: "آستانهٔ هشدار زمان هر بند دستور جلسه (%)",
      description: "درصدی از زمان اختصاص‌یافته به هر بند که با رسیدن به آن عامل میزبان هشدار زمانی می‌دهد. پیش‌فرض 80% است.",
    },
    "meet.agentAttending": {
      label: "حضور عامل به‌جای دعوت‌شدگان غایب",
      description: "اعضای دعوت‌شدهٔ سازمان در صورت غیبت می‌توانند «فرستادن عامل من» را انتخاب کنند. با خاموش شدن این گزینه کسی حتی با اجازهٔ میزبان نمی‌تواند عامل بفرستد.",
    },
    "meet.agentHearing": {
      label: "اجازهٔ شنیدن جلسه به عامل‌ها",
      description: "میزبان می‌تواند به عامل تعیین‌شده اجازهٔ شنیدن صدای کل اتاق را بدهد. در صورت غیرفعال بودن هیچ عاملی صدای تماس را نمی‌شنود.",
    },
    "meet.agentHearingWithGuests": {
      label: "اجازهٔ شنیدن جلسه به عامل‌ها در حضور مهمان",
      description: "عامل تعیین‌شده به‌طور پیش‌فرض در حضور مهمان هم می‌تواند گوش دهد. با خاموش شدن این گزینه، شنیدن در حضور مهمان ممکن نیست و با پیوستن مهمان خودکار متوقف می‌شود.",
    },
    "meet.agentHosting": {
      label: "میزبانی جلسه توسط عامل",
      description: "میزبان می‌تواند میزبانی جلسه را به عامل فضای کاری خود بسپارد. با خاموش کردن این گزینه کسی نمی‌تواند عاملی تعیین کند و دلیل غیرفعال بودن گزینه نمایش داده می‌شود.",
    },
    "meet.agentHostingMinutes": {
      label: "حداکثر مدت واگذاری میزبانی",
      description: "حداکثر دقایق واگذاری میزبانی یک تماس به عامل. مأموریت با پایان تماس تمام می‌شود. حداکثر زمان جلسه در Google Meet برابر 1440 دقیقه (یک روز) است.",
    },
    "meet.defaultAccess": {
      label: "دسترسی به جلسه",
      description: "تعیین کنید چه کسانی پس از ورود به حساب مستقیماً به جلسه می‌پیوندند. در حالت پیش‌فرض «مورد اعتماد»، اعضای سازمان و دعوت‌شدگان مستقیم وارد می‌شوند و دیگران از میزبان اجازه می‌گیرند. بدون ورود به حساب، قواعد پیوند مهمان اعمال می‌شود.",
      options: { "open": "باز", "restricted": "محدود", "trusted": "مورد اعتماد" },
    },
    "meet.allowOpenGuestLinks": {
      label: "اجازهٔ پیوند مهمان با ورود آزاد",
      description: "میزبان می‌تواند ورود آزاد را انتخاب کند. هر کس این پیوند را داشته باشد تنها با وارد کردن نام نمایشی و بدون گذرواژه یا تأیید میزبان می‌پیوندد. به‌طور پیش‌فرض خاموش است.",
    },
    "meet.guestPasscodes": {
      label: "ارسال دعوت‌نامهٔ اختصاصی مهمان با ایمیل",
      description: "هر مهمان دعوت‌شده با ایمیل پیوند خصوصی و کد ورود دریافت می‌کند. با نام نمایشی و کد می‌تواند بدون ورود به حساب بپیوندد. با خاموش کردن این گزینه کدهای قبلی نیز بی‌اعتبار می‌شوند.",
    },
    "meet.guests": {
      label: "مهمانان جلسه",
      description: "مهمانان حتی بدون حساب می‌توانند بپیوندند. میزبانان می‌توانند پیوند دارای گذرواژه به اشتراک بگذارند یا مهمانان را از اتاق انتظار بپذیرند. خاموش کردن این گزینه همهٔ مهمانان را مسدود می‌کند.",
    },
    "meet.mediaApiAccess": {
      label: "دسترسی برنامه‌ها به رسانه‌های جلسه",
      description: "برنامه‌های مجاز می‌توانند فرادادهٔ رسانه‌ها، ضبط‌ها و رونوشت‌های جلسه را از طریق HTTP، MCP و CLI بخوانند. مجوز هر مورد بررسی و هر بار خواندن در گزارش حسابرسی ثبت می‌شود.",
    },
    "meet.present.followerRights": {
      label: "مجوزهای دنبال‌کنندگان ارائه",
      description: "دنبال‌کنندگان فایل ارائه‌شده از مجوزهای خود در درایو استفاده می‌کنند (پیش‌فرض) یا در همهٔ ارائه‌ها فقط امکان مشاهده دارند.",
      options: { "own": "مجوزهای خود فرد", "view_only": "فقط مشاهده" },
    },
    "meet.presentationThrottleMs": {
      label: "فاصلهٔ عملیات نمای ارائه (میلی‌ثانیه)",
      description: "کمترین فاصله بین عملیات نمایشی هم‌نوعی که ارائه‌دهنده برای دنبال‌کنندگان می‌فرستد. پیش‌فرض 200 میلی‌ثانیه است، مطابق با SAME_OPERATION_SHARE_INTERVAL در Univer.",
    },
  },
} satisfies Record<string, typeof zhCN>;
