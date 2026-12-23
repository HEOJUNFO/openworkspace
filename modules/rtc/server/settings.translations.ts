import zhCN from "./settings.zh-CN.ts";

export default {
  "zh-CN": zhCN,
  "zh-TW": {
    "rtc.callVoiceAddresses": {
      label: "通話語音服務位址清單",
      description: "媒體服務可將通話麥克風音訊傳送給語音服務的 IP 位址和 IPv4 網段。語音服務要求的其他位址會遭拒，系統不會傳送任何內容至這些位址。",
    },
    "rtc.callVoiceSecret": {
      label: "通話語音服務密鑰",
      description: "工作區與通話語音服務間驗證要求和串流所用的共用密鑰，至少 32 位元組。",
    },
    "rtc.callVoiceUrl": {
      label: "通話語音服務位址",
      description: "選用通話語音服務的私人位址。字幕功能和受指派的代理程式透過此服務接收通話語音。由於串流包含發言內容，請使用 HTTPS，僅限回送位址可用 HTTP。",
    },
    "rtc.grantKey": {
      label: "加入通話的簽署金鑰",
      description: "核發或驗證通話加入憑證的工作區執行個體共用此金鑰。",
    },
    "rtc.joinGrantSeconds": {
      label: "通話加入憑證有效期限",
      description: "通話加入憑證自核發起保持有效的秒數。",
    },
    "rtc.mediaLeaseSeconds": {
      label: "媒體授權租期",
      description: "工作區未續期時，媒體服務允許裝置繼續傳輸音訊和視訊的秒數。工作區無法連線至媒體服務時，這也是移除成員後停止其媒體傳輸的最長時間。",
    },
    "rtc.mediaRegion": {
      label: "媒體服務所在區域",
      description: "媒體服務執行所在的區域，請使用「管理控制台 › 帳戶 › 資料區域」中的名稱。若留空，限制資料處理地點的機構將無法在通話中使用音訊和視訊。",
    },
    "rtc.mediaSecret": {
      label: "媒體服務密鑰",
      description: "工作區與媒體服務間驗證要求所用的共用密鑰。",
    },
    "rtc.mediaTimeoutSeconds": {
      label: "媒體服務等待時限",
      description: "工作區等待媒體服務回應的秒數。逾時後會查詢該要求的實際結果。",
    },
    "rtc.mediaCluster": {
      label: "使用叢集媒體節點",
      description: "在叢集可用的媒體節點上建立新房間。切換叢集模式和單一媒體服務位址前，請等待所有通話結束。",
    },
    "rtc.mediaUrl": {
      label: "媒體服務位址",
      description: "工作區選用媒體服務的私人 HTTP 或 HTTPS 位址。",
    },
    "rtc.provider": {
      label: "媒體服務提供者",
      description: "負責傳輸通話媒體的已註冊實作。工作區透過自己的媒體通訊協定，在媒體服務位址存取該實作。",
      options: { "mediasoup": "媒體服務（mediasoup）" },
    },
    "rtc.reconnectGraceSeconds": {
      label: "重新連線寬限期",
      description: "裝置斷線後在通話中保留位置的秒數，逾時即視為已離開。",
    },
    "rtc.screenSharing": {
      label: "新通話中的螢幕共用",
      description: "新通話開始時，允許所有人（Google Meet 預設設定）或僅限主辦人共用螢幕。主辦人可為自己的通話變更設定。",
      options: { "everyone": "所有人", "hosts": "僅限主辦人" },
    },
    "rtc.maxCallDurationMinutes": {
      label: "會議時長上限（分鐘）",
      description: "單場會議通話的時間上限預設為 1440 分鐘（24 小時），最高為 1800 分鐘（30 小時）。通話達到上限時會自動結束。",
    },
    "rtc.signalingBurst": {
      label: "可連續傳送的信令要求數",
      description: "通話中每部裝置一次可連續傳送的信令要求數。加入 16 人通話約需 60 個。",
    },
    "rtc.signalingPerSecond": {
      label: "每秒信令要求數",
      description: "通話中每部裝置用完一次可連續傳送的額度後，每秒仍可傳送的信令要求數。",
    },
    "rtc.turnCredentialSeconds": {
      label: "TURN 憑證有效期限",
      description: "裝置加入或重新啟動連線時取得的 TURN 憑證有效秒數。TURN 伺服器的 REST API 建議設為一天。",
    },
    "rtc.turnSecret": {
      label: "TURN 密鑰",
      description: "用於核發短期 TURN 憑證的共用密鑰。",
    },
    "rtc.turnUrls": {
      label: "STUN 和 TURN 伺服器",
      description: "建立媒體連線所用的位址，例如 stun:stun.example.com:3478 或 turns:turn.example.com:443?transport=tcp。",
    },
    "rtc.voiceLeaseSeconds": {
      label: "代理程式工作階段租期",
      description: "背景工作程序不續約時可保留通話中代理程式的秒數。每個租期續約 3 次。到期後由另一個程序接管，最久需一個租期加一次續約間隔。上限設為 7 秒可確保接管時間短於使用者等待的 10 秒。",
    },
    "rtc.meetingParticipants": {
      label: "每場會議人數上限",
      description: "同一人使用多部裝置參會只占一個名額。請依媒體服務容量設定上限。",
    },
  },
  "zh-HK": {
    "rtc.callVoiceAddresses": {
      label: "通話語音服務地址列表",
      description: "媒體服務可將通話咪高峰音訊傳送給語音服務的 IP 地址和 IPv4 網段。語音服務請求的其他地址會被拒絕，系統不會傳送任何內容至這些地址。",
    },
    "rtc.callVoiceSecret": {
      label: "通話語音服務密鑰",
      description: "工作區與通話語音服務之間驗證請求和串流所用的共享密鑰，至少 32 位元組。",
    },
    "rtc.callVoiceUrl": {
      label: "通話語音服務地址",
      description: "選用通話語音服務的私人地址。字幕功能和獲指派的代理程式透過此服務接收通話語音。由於串流包含發言內容，請使用 HTTPS，僅限回環地址可用 HTTP。",
    },
    "rtc.grantKey": {
      label: "加入通話的簽署密鑰",
      description: "簽發或驗證通話加入憑證的工作區實例共用此密鑰。",
    },
    "rtc.joinGrantSeconds": {
      label: "通話加入憑證有效期",
      description: "通話加入憑證自簽發起保持有效的秒數。",
    },
    "rtc.mediaLeaseSeconds": {
      label: "媒體授權租期",
      description: "工作區未續期時，媒體服務允許裝置繼續傳輸音訊和視像的秒數。工作區無法連接媒體服務時，這亦是移除成員後停止其媒體傳輸的最長時間。",
    },
    "rtc.mediaRegion": {
      label: "媒體服務所在區域",
      description: "媒體服務運行所在的區域，請使用「管理控制台 › 帳戶 › 資料區域」中的名稱。若留空，限制數據處理地點的機構將無法在通話中使用音訊和視像。",
    },
    "rtc.mediaSecret": {
      label: "媒體服務密鑰",
      description: "工作區與媒體服務之間驗證請求所用的共享密鑰。",
    },
    "rtc.mediaTimeoutSeconds": {
      label: "媒體服務等待時限",
      description: "工作區等待媒體服務回應的秒數。逾時後會查詢該請求的實際結果。",
    },
    "rtc.mediaCluster": {
      label: "使用叢集媒體節點",
      description: "在叢集可用的媒體節點上建立新房間。切換叢集模式和單一媒體服務地址前，請等待所有通話結束。",
    },
    "rtc.mediaUrl": {
      label: "媒體服務地址",
      description: "工作區選用媒體服務的私人 HTTP 或 HTTPS 地址。",
    },
    "rtc.provider": {
      label: "媒體服務供應商",
      description: "負責傳輸通話媒體的已註冊實作。工作區透過自己的媒體通訊協定，在媒體服務地址存取該實作。",
      options: { "mediasoup": "媒體服務（mediasoup）" },
    },
    "rtc.reconnectGraceSeconds": {
      label: "重新連接寬限期",
      description: "裝置斷線後在通話中保留位置的秒數，逾時即視為已離開。",
    },
    "rtc.screenSharing": {
      label: "新通話中的螢幕分享",
      description: "新通話開始時，允許所有人（Google Meet 預設設定）或僅限主持人分享螢幕。主持人可為自己的通話更改設定。",
      options: { "everyone": "所有人", "hosts": "僅限主持人" },
    },
    "rtc.maxCallDurationMinutes": {
      label: "會議時長上限（分鐘）",
      description: "單場會議通話的時間上限預設為 1440 分鐘（24 小時），最高為 1800 分鐘（30 小時）。通話達到上限時會自動結束。",
    },
    "rtc.signalingBurst": {
      label: "可連續發送的信令請求數",
      description: "通話中每部裝置一次可連續發送的信令請求數。加入 16 人通話約需 60 個。",
    },
    "rtc.signalingPerSecond": {
      label: "每秒信令請求數",
      description: "通話中每部裝置用完一次可連續發送的額度後，每秒仍可發送的信令請求數。",
    },
    "rtc.turnCredentialSeconds": {
      label: "TURN 憑證有效期",
      description: "裝置加入或重新啟動連接時取得的 TURN 憑證有效秒數。TURN 伺服器的 REST API 建議設為一天。",
    },
    "rtc.turnSecret": {
      label: "TURN 密鑰",
      description: "用於簽發短期 TURN 憑證的共享密鑰。",
    },
    "rtc.turnUrls": {
      label: "STUN 和 TURN 伺服器",
      description: "建立媒體連接所用的地址，例如 stun:stun.example.com:3478 或 turns:turn.example.com:443?transport=tcp。",
    },
    "rtc.voiceLeaseSeconds": {
      label: "代理程式工作階段租期",
      description: "背景工作程序不續約時可保留通話中代理程式的秒數。每個租期續約 3 次。到期後由另一個程序接管，最長需一個租期加一次續約間隔。上限設為 7 秒可確保接管時間短於用戶等待的 10 秒。",
    },
    "rtc.meetingParticipants": {
      label: "每場會議人數上限",
      description: "同一人使用多部裝置參會只佔一個名額。請按媒體服務容量設定上限。",
    },
  },
  "ja-JP": {
    "rtc.callVoiceAddresses": {
      label: "通話音声サービスのアドレス一覧",
      description: "メディア サービスが通話のマイク音声を音声サービスに送信できる IP アドレスと IPv4 ネットワークです。音声サービスが指定した他のアドレスは拒否され、何も送信されません。",
    },
    "rtc.callVoiceSecret": {
      label: "通話音声サービスのシークレット",
      description: "ワークスペースと通話音声サービスの間でリクエストとストリームを認証する 32 バイト以上の共有シークレットです。",
    },
    "rtc.callVoiceUrl": {
      label: "通話音声サービスのアドレス",
      description: "字幕と指名されたエージェントが通話音声を受け取るオプションの音声サービスのプライベート アドレスです。発言を配信するため HTTPS を使います。HTTP はループバック アドレスでのみ使用できます。",
    },
    "rtc.grantKey": {
      label: "通話参加許可の署名鍵",
      description: "通話への参加許可を発行または検証するワークスペース インスタンスが共有する署名鍵です。",
    },
    "rtc.joinGrantSeconds": {
      label: "通話参加許可の有効期間",
      description: "通話参加許可が発行後に有効な秒数です。",
    },
    "rtc.mediaLeaseSeconds": {
      label: "メディア認可のリース期間",
      description: "ワークスペースが更新しなくてもメディア サービスがデバイスの音声と映像の継続を許可する秒数です。サービスに接続できないとき、メンバーを削除してから配信が止まるまでの最長時間でもあります。",
    },
    "rtc.mediaRegion": {
      label: "メディア サービスのリージョン",
      description: "メディア サービスを実行するリージョンを「管理コンソール › アカウント › データ リージョン」の名前で指定します。空欄の場合、データの処理場所を制限する組織では通話の音声と映像を利用できません。",
    },
    "rtc.mediaSecret": {
      label: "メディア サービスのシークレット",
      description: "ワークスペースとメディア サービス間のリクエスト認証に使う共有シークレットです。",
    },
    "rtc.mediaTimeoutSeconds": {
      label: "メディア サービスの応答待ち時間",
      description: "ワークスペースがメディア サービスの応答を待つ秒数です。経過後はリクエストの処理結果を問い合わせます。",
    },
    "rtc.mediaCluster": {
      label: "クラスタのメディアノードを使用",
      description: "クラスタ内の稼働中のメディアノードに新しいルームを作成します。クラスタと単一のサービスアドレスを切り替える前に、すべての通話が終了するのを待ってください。",
    },
    "rtc.mediaUrl": {
      label: "メディア サービスのアドレス",
      description: "ワークスペースのオプションのメディア サービス用プライベート HTTP または HTTPS アドレスです。",
    },
    "rtc.provider": {
      label: "メディア プロバイダ",
      description: "通話のメディアを伝送する登録済みの実装です。ワークスペース独自のメディア プロトコルでメディア サービスのアドレスに接続します。",
      options: { "mediasoup": "メディア サービス（mediasoup）" },
    },
    "rtc.reconnectGraceSeconds": {
      label: "再接続の猶予期間",
      description: "切断されたデバイスの通話枠を確保する秒数です。経過後は退出したとみなします。",
    },
    "rtc.screenSharing": {
      label: "新しい通話での画面共有",
      description: "通話開始時に画面を共有できるのは、全員（Google Meet の既定）または主催者のみです。主催者は自分の通話ごとに変更できます。",
      options: { "everyone": "全員", "hosts": "主催者のみ" },
    },
    "rtc.maxCallDurationMinutes": {
      label: "会議の最長時間（分）",
      description: "会議 1 回の通話時間の上限は既定で 1440 分（24 時間）、最大 1800 分（30 時間）です。上限に達した通話は自動で終了します。",
    },
    "rtc.signalingBurst": {
      label: "一度に送信できるシグナリング要求数",
      description: "通話中の 1 台のデバイスが一度に送信できるシグナリング要求数です。16 人の通話に参加するには約 60 件必要です。",
    },
    "rtc.signalingPerSecond": {
      label: "毎秒のシグナリング要求数",
      description: "通話中のデバイスが一度に送信できる上限に達した後、毎秒送信できるシグナリング要求数です。",
    },
    "rtc.turnCredentialSeconds": {
      label: "TURN 認証情報の有効期間",
      description: "デバイスの参加時または接続の再開時に取得する TURN 認証情報の有効期間（秒）です。TURN サーバーの REST API の推奨値は 1 日です。",
    },
    "rtc.turnSecret": {
      label: "TURN シークレット",
      description: "短期の TURN 認証情報の発行に使う共有シークレットです。",
    },
    "rtc.turnUrls": {
      label: "STUN サーバーと TURN サーバー",
      description: "メディア接続用のアドレスです。例は stun:stun.example.com:3478 や turns:turn.example.com:443?transport=tcp です。",
    },
    "rtc.voiceLeaseSeconds": {
      label: "エージェント セッションのリース期間",
      description: "ワーカーが更新なしで通話中のエージェントを保持する秒数です。リース期間ごとに 3 回更新します。期限切れ時に別のワーカーが引き継ぐまでの最長時間は、リース期間と更新間隔の合計です。上限を 7 秒にするとユーザーが待つ 10 秒以内に引き継げます。",
    },
    "rtc.meetingParticipants": {
      label: "会議ごとの参加人数の上限",
      description: "同じ人が複数のデバイスで参加しても 1 人と数えます。メディア サービスの処理能力に合わせて上限を設定してください。",
    },
  },
  "ko-KR": {
    "rtc.callVoiceAddresses": {
      label: "통화 음성 서비스 주소 목록",
      description: "미디어 서비스가 통화 마이크 오디오를 음성 서비스로 보낼 수 있는 IP 주소와 IPv4 네트워크입니다. 음성 서비스가 요청한 다른 주소는 거부되며 아무것도 전송되지 않습니다.",
    },
    "rtc.callVoiceSecret": {
      label: "통화 음성 서비스 보안 비밀",
      description: "워크스페이스와 통화 음성 서비스 간 요청과 스트림을 인증하는 32바이트 이상의 공유 보안 비밀입니다.",
    },
    "rtc.callVoiceUrl": {
      label: "통화 음성 서비스 주소",
      description: "자막과 지정된 에이전트가 통화 음성을 받는 선택적 음성 서비스의 비공개 주소입니다. 발언 내용이 전송되므로 HTTPS를 사용하세요. HTTP는 루프백 주소에서만 허용됩니다.",
    },
    "rtc.grantKey": {
      label: "통화 참여 승인 서명 키",
      description: "통화 참여 승인을 발급하거나 확인하는 워크스페이스 인스턴스가 공유하는 서명 키입니다.",
    },
    "rtc.joinGrantSeconds": {
      label: "통화 참여 승인 유효 기간",
      description: "통화 참여 승인이 발급 후 유효한 시간(초)입니다.",
    },
    "rtc.mediaLeaseSeconds": {
      label: "미디어 승인 임대 기간",
      description: "워크스페이스가 갱신하지 않아도 기기의 오디오와 비디오 전송을 허용하는 시간(초)입니다. 미디어 서비스에 연결할 수 없을 때 구성원을 내보낸 후 전송이 중지될 때까지 걸리는 최대 시간이기도 합니다.",
    },
    "rtc.mediaRegion": {
      label: "미디어 서비스 리전",
      description: "관리 콘솔 › 계정 › 데이터 리전에 표시된 이름으로 미디어 서비스 실행 리전을 지정합니다. 비워 두면 데이터 처리 위치를 제한하는 조직에서는 통화 중 오디오와 비디오를 사용할 수 없습니다.",
    },
    "rtc.mediaSecret": {
      label: "미디어 서비스 보안 비밀",
      description: "워크스페이스와 미디어 서비스 간 요청을 인증하는 공유 보안 비밀입니다.",
    },
    "rtc.mediaTimeoutSeconds": {
      label: "미디어 서비스 응답 대기 시간",
      description: "워크스페이스가 미디어 서비스 응답을 기다리는 시간(초)입니다. 시간이 지나면 요청의 실제 처리 결과를 조회합니다.",
    },
    "rtc.mediaCluster": {
      label: "클러스터 미디어 노드 사용",
      description: "클러스터의 활성 미디어 노드에 새 방을 만듭니다. 클러스터와 단일 서비스 주소 간에 전환하기 전에 모든 통화가 끝날 때까지 기다리세요.",
    },
    "rtc.mediaUrl": {
      label: "미디어 서비스 주소",
      description: "워크스페이스의 선택적 미디어 서비스용 비공개 HTTP 또는 HTTPS 주소입니다.",
    },
    "rtc.provider": {
      label: "미디어 제공업체",
      description: "통화 미디어를 전송하는 등록된 구현입니다. 워크스페이스의 미디어 프로토콜로 미디어 서비스 주소에 연결합니다.",
      options: { "mediasoup": "미디어 서비스(mediasoup)" },
    },
    "rtc.reconnectGraceSeconds": {
      label: "재연결 유예 시간",
      description: "연결이 끊긴 기기의 통화 자리를 유지하는 시간(초)입니다. 이후에는 나간 것으로 간주합니다.",
    },
    "rtc.screenSharing": {
      label: "새 통화에서 화면 공유",
      description: "새 통화에서 모든 참여자(Google Meet 기본값) 또는 호스트만 화면을 공유할 수 있습니다. 호스트는 자신의 통화에서 설정을 바꿀 수 있습니다.",
      options: { "everyone": "모든 참여자", "hosts": "호스트만" },
    },
    "rtc.maxCallDurationMinutes": {
      label: "최대 회의 시간(분)",
      description: "회의 한 건의 최대 통화 시간은 기본 1440분(24시간)이며 최대 1800분(30시간)까지 설정할 수 있습니다. 한도에 도달하면 통화가 자동으로 종료됩니다.",
    },
    "rtc.signalingBurst": {
      label: "한 번에 보낼 수 있는 시그널링 요청 수",
      description: "통화 중 기기 한 대가 한 번에 보낼 수 있는 시그널링 요청 수입니다. 16명 통화에 참여하려면 약 60개가 필요합니다.",
    },
    "rtc.signalingPerSecond": {
      label: "초당 시그널링 요청 수",
      description: "통화 중 기기 한 대가 일괄 전송 한도에 도달한 뒤 초당 계속 보낼 수 있는 시그널링 요청 수입니다.",
    },
    "rtc.turnCredentialSeconds": {
      label: "TURN 사용자 인증 정보 유효 기간",
      description: "기기가 참여하거나 연결을 다시 시작할 때 받는 TURN 사용자 인증 정보의 유효 시간(초)입니다. TURN 서버의 REST API는 하루를 권장합니다.",
    },
    "rtc.turnSecret": {
      label: "TURN 보안 비밀",
      description: "단기 TURN 사용자 인증 정보를 발급하기 위한 공유 보안 비밀입니다.",
    },
    "rtc.turnUrls": {
      label: "STUN 및 TURN 서버",
      description: "미디어 연결에 사용할 주소입니다. 예를 들어 stun:stun.example.com:3478 또는 turns:turn.example.com:443?transport=tcp 형식입니다.",
    },
    "rtc.voiceLeaseSeconds": {
      label: "에이전트 세션 임대 기간",
      description: "작업 프로세스가 갱신 없이 통화 중인 에이전트를 유지하는 시간(초)입니다. 임대 기간마다 3번 갱신합니다. 만료 후 다른 프로세스가 인계하기까지 최대 임대 기간과 갱신 간격의 합만큼 걸립니다. 상한을 7초로 설정하면 사용자의 대기 시간인 10초 안에 인계됩니다.",
    },
    "rtc.meetingParticipants": {
      label: "회의당 최대 참여 인원",
      description: "한 사람이 여러 기기에서 참여해도 한 명으로 계산합니다. 미디어 서비스 용량에 맞게 한도를 설정하세요.",
    },
  },
  "fr-FR": {
    "rtc.callVoiceAddresses": {
      label: "Adresses du service vocal des appels",
      description: "Adresses IP et réseaux IPv4 auxquels le service multimédia peut transmettre le son des micros au service vocal. Toute autre adresse demandée par le service vocal est refusée et ne reçoit rien.",
    },
    "rtc.callVoiceSecret": {
      label: "Secret du service vocal des appels",
      description: "Secret partagé d’au moins 32 octets pour authentifier les requêtes et les flux entre l’espace de travail et le service vocal des appels.",
    },
    "rtc.callVoiceUrl": {
      label: "Adresse du service vocal des appels",
      description: "Adresse privée du service vocal facultatif qui transmet la parole aux sous-titres et à l’agent désigné. Le flux contient les propos tenus, utilisez donc HTTPS. HTTP est réservé aux adresses de bouclage.",
    },
    "rtc.grantKey": {
      label: "Clé de signature des autorisations de participation",
      description: "Clé de signature partagée par les instances de l’espace de travail qui délivrent ou vérifient les autorisations de participation aux appels.",
    },
    "rtc.joinGrantSeconds": {
      label: "Validité de l’autorisation de participation",
      description: "Durée de validité en secondes de l’autorisation de participation à un appel après délivrance.",
    },
    "rtc.mediaLeaseSeconds": {
      label: "Durée du bail d’autorisation multimédia",
      description: "Secondes pendant lesquelles le service maintient l’audio et la vidéo d’un appareil sans renouvellement par l’espace de travail. C’est le délai maximal d’arrêt des flux après exclusion d’un membre si le service est injoignable.",
    },
    "rtc.mediaRegion": {
      label: "Région du service multimédia",
      description: "Région du service multimédia indiquée sous Console d’administration › Compte › Régions de données. Si ce champ est vide, les organisations limitant les lieux de traitement des données n’ont ni son ni vidéo pendant les appels.",
    },
    "rtc.mediaSecret": {
      label: "Secret du service multimédia",
      description: "Secret partagé pour authentifier les requêtes entre l’espace de travail et le service multimédia.",
    },
    "rtc.mediaTimeoutSeconds": {
      label: "Délai de réponse du service multimédia",
      description: "Secondes d’attente d’une réponse du service multimédia avant que l’espace de travail ne vérifie le résultat de la requête.",
    },
    "rtc.mediaCluster": {
      label: "Utiliser les nœuds multimédias du cluster",
      description: "Crée les salles sur les nœuds multimédias actifs du cluster. Attendez la fin des appels avant de passer du cluster à une adresse de service unique ou inversement.",
    },
    "rtc.mediaUrl": {
      label: "Adresse du service multimédia",
      description: "Adresse HTTP ou HTTPS privée du service multimédia facultatif de l’espace de travail.",
    },
    "rtc.provider": {
      label: "Fournisseur de médias",
      description: "Implémentation enregistrée qui transporte les flux des appels, accessible à l’adresse du service multimédia via le protocole multimédia de l’espace de travail.",
      options: { "mediasoup": "Service multimédia (mediasoup)" },
    },
    "rtc.reconnectGraceSeconds": {
      label: "Délai de grâce de reconnexion",
      description: "Secondes de réservation de la place d’un appareil déconnecté avant de le considérer comme ayant quitté l’appel.",
    },
    "rtc.screenSharing": {
      label: "Partage d’écran dans les nouveaux appels",
      description: "Au début de l’appel, tout le monde (réglage par défaut de Google Meet) ou seuls les organisateurs peuvent partager leur écran. Les organisateurs peuvent modifier ce réglage pour leur appel.",
      options: { "everyone": "Tout le monde", "hosts": "Organisateurs uniquement" },
    },
    "rtc.maxCallDurationMinutes": {
      label: "Durée maximale des réunions (minutes)",
      description: "Durée limite par appel de réunion. Par défaut 1440 minutes (24 heures), au maximum 1800 (30 heures). Les appels s’arrêtent automatiquement à la limite.",
    },
    "rtc.signalingBurst": {
      label: "Requêtes de signalisation par rafale",
      description: "Nombre de requêtes de signalisation qu’un appareil en appel peut envoyer d’un coup. Il en faut environ 60 pour rejoindre un appel à 16.",
    },
    "rtc.signalingPerSecond": {
      label: "Requêtes de signalisation par seconde",
      description: "Requêtes de signalisation qu’un appareil en appel peut encore envoyer par seconde après épuisement du quota par rafale.",
    },
    "rtc.turnCredentialSeconds": {
      label: "Durée de validité des identifiants TURN",
      description: "Durée en secondes des identifiants TURN fournis à un appareil à la connexion ou à la reconnexion. L’API REST des serveurs TURN recommande un jour.",
    },
    "rtc.turnSecret": {
      label: "Secret TURN",
      description: "Secret partagé pour émettre des identifiants TURN de courte durée.",
    },
    "rtc.turnUrls": {
      label: "Serveurs STUN et TURN",
      description: "Adresses de connexion multimédia, par exemple stun:stun.example.com:3478 ou turns:turn.example.com:443?transport=tcp.",
    },
    "rtc.voiceLeaseSeconds": {
      label: "Durée du bail de session de l’agent",
      description: "Durée en secondes pendant laquelle un processus conserve l’agent en appel sans renouvellement. Il renouvelle le bail 3 fois par période. À expiration, un autre processus prend le relais dans un délai maximal d’un bail plus un intervalle de renouvellement. Un plafond de 7 secondes garantit une reprise avant les 10 secondes d’attente.",
    },
    "rtc.meetingParticipants": {
      label: "Nombre maximal de participants par réunion",
      description: "Une personne sur plusieurs appareils ne compte qu’une fois. Adaptez la limite à la capacité du service multimédia.",
    },
  },
  "de-DE": {
    "rtc.callVoiceAddresses": {
      label: "Adressen des Sprachdienstes für Anrufe",
      description: "IP-Adressen und IPv4-Netze, an die der Mediendienst den Mikrofonton eines Anrufs für den Sprachdienst senden darf. Andere vom Sprachdienst angeforderte Adressen werden abgelehnt und erhalten keine Daten.",
    },
    "rtc.callVoiceSecret": {
      label: "Geheimer Schlüssel des Sprachdienstes für Anrufe",
      description: "Gemeinsamer geheimer Schlüssel mit mindestens 32 Byte zum Prüfen von Anfragen und Streams zwischen Arbeitsbereich und Sprachdienst für Anrufe.",
    },
    "rtc.callVoiceUrl": {
      label: "Adresse des Sprachdienstes für Anrufe",
      description: "Private Adresse des optionalen Sprachdienstes, über den die Untertitelfunktion und der beauftragte Agent den Gesprächston empfangen. Da der Stream Gesprächsinhalte überträgt, ist HTTPS erforderlich. HTTP ist nur für Loopback-Adressen erlaubt.",
    },
    "rtc.grantKey": {
      label: "Signaturschlüssel für Beitrittsberechtigungen",
      description: "Gemeinsamer Signaturschlüssel der Arbeitsbereichsinstanzen, die Berechtigungen zum Anrufbeitritt ausstellen oder prüfen.",
    },
    "rtc.joinGrantSeconds": {
      label: "Gültigkeitsdauer der Beitrittsberechtigung",
      description: "Sekunden, die eine Berechtigung zum Anrufbeitritt nach der Ausstellung gültig bleibt.",
    },
    "rtc.mediaLeaseSeconds": {
      label: "Gültigkeit der Medienfreigabe",
      description: "Sekunden, die der Mediendienst Ton und Video eines Geräts ohne Verlängerung durch den Arbeitsbereich zulässt. Ist der Dienst unerreichbar, stoppen die Medien spätestens nach dieser Zeit nach dem Entfernen eines Mitglieds.",
    },
    "rtc.mediaRegion": {
      label: "Region des Mediendienstes",
      description: "Region des Mediendienstes gemäß Admin-Konsole › Konto › Datenregionen. Bei leerem Feld sind Anrufe in Organisationen mit Vorgaben zum Ort der Datenverarbeitung ohne Ton und Video.",
    },
    "rtc.mediaSecret": {
      label: "Geheimer Schlüssel des Mediendienstes",
      description: "Gemeinsamer geheimer Schlüssel zum Prüfen von Anfragen zwischen Arbeitsbereich und Mediendienst.",
    },
    "rtc.mediaTimeoutSeconds": {
      label: "Wartezeit auf den Mediendienst",
      description: "Sekunden, die der Arbeitsbereich auf die Antwort des Mediendienstes wartet, bevor er das Ergebnis der Anfrage abfragt.",
    },
    "rtc.mediaCluster": {
      label: "Medienknoten des Clusters verwenden",
      description: "Erstellt neue Räume auf aktiven Medienknoten des Clusters. Vor dem Wechsel zwischen Cluster und einzelner Dienstadresse das Ende aller Anrufe abwarten.",
    },
    "rtc.mediaUrl": {
      label: "Adresse des Mediendienstes",
      description: "Private HTTP- oder HTTPS-Adresse des optionalen Mediendienstes des Arbeitsbereichs.",
    },
    "rtc.provider": {
      label: "Medienanbieter",
      description: "Registrierte Implementierung für die Medienübertragung bei Anrufen, erreichbar unter der Adresse des Mediendienstes über das Medienprotokoll des Arbeitsbereichs.",
      options: { "mediasoup": "Mediendienst (mediasoup)" },
    },
    "rtc.reconnectGraceSeconds": {
      label: "Frist für die Wiederverbindung",
      description: "Sekunden, die ein getrenntes Gerät seinen Platz im Anruf behält, bevor es als ausgeschieden gilt.",
    },
    "rtc.screenSharing": {
      label: "Bildschirmfreigabe in neuen Anrufen",
      description: "Beim Anrufstart dürfen alle (Standard in Google Meet) oder nur Gastgeber ihren Bildschirm teilen. Gastgeber können die Einstellung für ihren Anruf ändern.",
      options: { "everyone": "Alle", "hosts": "Nur Gastgeber" },
    },
    "rtc.maxCallDurationMinutes": {
      label: "Maximale Besprechungsdauer (Minuten)",
      description: "Zeitlimit je Besprechung. Standardmäßig 1440 Minuten (24 Stunden), höchstens 1800 (30 Stunden). Anrufe enden beim Erreichen der Grenze automatisch.",
    },
    "rtc.signalingBurst": {
      label: "Signalisierungsanfragen auf einmal",
      description: "Anzahl der Signalisierungsanfragen, die ein Gerät im Anruf auf einmal senden darf. Zum Beitritt bei 16 Personen sind etwa 60 nötig.",
    },
    "rtc.signalingPerSecond": {
      label: "Signalisierungsanfragen pro Sekunde",
      description: "Signalisierungsanfragen pro Sekunde, die ein Gerät im Anruf nach Ausschöpfen des Kontingents für eine Serie noch senden darf.",
    },
    "rtc.turnCredentialSeconds": {
      label: "Gültigkeitsdauer der TURN-Zugangsdaten",
      description: "Gültigkeit der TURN-Zugangsdaten in Sekunden, die ein Gerät beim Beitritt oder Verbindungsneustart erhält. Die REST API für TURN-Server empfiehlt einen Tag.",
    },
    "rtc.turnSecret": {
      label: "Geheimer TURN-Schlüssel",
      description: "Gemeinsamer geheimer Schlüssel zum Ausstellen kurzlebiger TURN-Zugangsdaten.",
    },
    "rtc.turnUrls": {
      label: "STUN- und TURN-Server",
      description: "Adressen für Medienverbindungen wie stun:stun.example.com:3478 oder turns:turn.example.com:443?transport=tcp.",
    },
    "rtc.voiceLeaseSeconds": {
      label: "Lease-Dauer der Agentensitzung",
      description: "Sekunden, die ein Worker den Agenten im Anruf ohne Verlängerung behält. Pro Laufzeit erfolgen 3 Verlängerungen. Bei Ablauf übernimmt ein anderer Worker spätestens nach einer Laufzeit plus einem Verlängerungsintervall. Höchstens 7 Sekunden halten die Übernahme unter der Wartezeit von 10 Sekunden.",
    },
    "rtc.meetingParticipants": {
      label: "Maximale Teilnehmerzahl pro Besprechung",
      description: "Eine Person zählt auch mit mehreren Geräten nur einmal. Die Grenze sollte zur Kapazität des Mediendienstes passen.",
    },
  },
  "es-ES": {
    "rtc.callVoiceAddresses": {
      label: "Direcciones del servicio de voz de las llamadas",
      description: "Direcciones IP y redes IPv4 a las que el servicio multimedia puede enviar el audio de los micrófonos al servicio de voz. Se rechaza cualquier otra dirección solicitada por el servicio de voz y no se le envía nada.",
    },
    "rtc.callVoiceSecret": {
      label: "Secreto del servicio de voz de las llamadas",
      description: "Secreto compartido de al menos 32 bytes para autenticar solicitudes y flujos entre el espacio de trabajo y el servicio de voz de las llamadas.",
    },
    "rtc.callVoiceUrl": {
      label: "Dirección del servicio de voz de las llamadas",
      description: "Dirección privada del servicio de voz opcional que envía el audio de la llamada a los subtítulos y al agente designado. Usa HTTPS porque el flujo contiene lo que se dice. HTTP solo se admite en direcciones de bucle local.",
    },
    "rtc.grantKey": {
      label: "Clave de firma de permisos de acceso a llamadas",
      description: "Clave de firma compartida por las instancias del espacio de trabajo que emiten o verifican permisos de acceso a llamadas.",
    },
    "rtc.joinGrantSeconds": {
      label: "Vigencia del permiso de acceso a llamadas",
      description: "Segundos de validez del permiso de acceso a la llamada desde su emisión.",
    },
    "rtc.mediaLeaseSeconds": {
      label: "Vigencia de la autorización multimedia",
      description: "Segundos que el servicio permite mantener el audio y el vídeo de un dispositivo sin renovación del espacio de trabajo. Es el plazo máximo para detenerlos al expulsar a un miembro si no se puede contactar con el servicio.",
    },
    "rtc.mediaRegion": {
      label: "Región del servicio multimedia",
      description: "Región del servicio multimedia según Consola de administración › Cuenta › Regiones de datos. Si se deja en blanco, las organizaciones que limitan dónde se procesan los datos no tendrán audio ni vídeo en las llamadas.",
    },
    "rtc.mediaSecret": {
      label: "Secreto del servicio multimedia",
      description: "Secreto compartido para autenticar solicitudes entre el espacio de trabajo y el servicio multimedia.",
    },
    "rtc.mediaTimeoutSeconds": {
      label: "Tiempo de espera del servicio multimedia",
      description: "Segundos que el espacio de trabajo espera la respuesta del servicio multimedia antes de consultar el resultado de la solicitud.",
    },
    "rtc.mediaCluster": {
      label: "Usar nodos multimedia del clúster",
      description: "Crea salas en los nodos multimedia activos del clúster. Espera a que terminen las llamadas antes de cambiar entre el clúster y una sola dirección de servicio.",
    },
    "rtc.mediaUrl": {
      label: "Dirección del servicio multimedia",
      description: "Dirección HTTP o HTTPS privada del servicio multimedia opcional del espacio de trabajo.",
    },
    "rtc.provider": {
      label: "Proveedor multimedia",
      description: "Implementación registrada que transmite el contenido multimedia de las llamadas. Se accede a ella en la dirección del servicio mediante el protocolo multimedia del espacio de trabajo.",
      options: { "mediasoup": "Servicio multimedia (mediasoup)" },
    },
    "rtc.reconnectGraceSeconds": {
      label: "Margen para volver a conectarse",
      description: "Segundos que un dispositivo desconectado conserva su plaza antes de que se considere que ha salido de la llamada.",
    },
    "rtc.screenSharing": {
      label: "Uso compartido de pantalla en llamadas nuevas",
      description: "Al iniciar una llamada, todos (opción predeterminada de Google Meet) o solo los anfitriones pueden compartir pantalla. Los anfitriones pueden cambiarlo en su llamada.",
      options: { "everyone": "Todos", "hosts": "Solo anfitriones" },
    },
    "rtc.maxCallDurationMinutes": {
      label: "Duración máxima de reuniones (minutos)",
      description: "Límite por llamada de reunión. De forma predeterminada, 1440 minutos (24 horas), con un máximo de 1800 (30 horas). Al alcanzar el límite, la llamada termina automáticamente.",
    },
    "rtc.signalingBurst": {
      label: "Solicitudes de señalización por ráfaga",
      description: "Solicitudes de señalización que un dispositivo puede enviar de golpe en una llamada. Unirse a una llamada de 16 personas requiere unas 60.",
    },
    "rtc.signalingPerSecond": {
      label: "Solicitudes de señalización por segundo",
      description: "Solicitudes de señalización por segundo que puede seguir enviando cada dispositivo en una llamada tras agotar el cupo por ráfaga.",
    },
    "rtc.turnCredentialSeconds": {
      label: "Vigencia de las credenciales TURN",
      description: "Vigencia en segundos de las credenciales TURN que recibe un dispositivo al unirse o reiniciar la conexión. La API REST de los servidores TURN recomienda un día.",
    },
    "rtc.turnSecret": {
      label: "Secreto de TURN",
      description: "Secreto compartido para emitir credenciales TURN de corta duración.",
    },
    "rtc.turnUrls": {
      label: "Servidores STUN y TURN",
      description: "Direcciones de conexión multimedia, como stun:stun.example.com:3478 o turns:turn.example.com:443?transport=tcp.",
    },
    "rtc.voiceLeaseSeconds": {
      label: "Duración de la asignación de sesión del agente",
      description: "Segundos que un proceso conserva al agente en la llamada sin renovar la asignación. La renueva 3 veces por periodo. Al caducar, otro proceso toma el relevo en un plazo máximo de un periodo más un intervalo de renovación. Un máximo de 7 segundos permite el relevo antes de los 10 segundos de espera.",
    },
    "rtc.meetingParticipants": {
      label: "Máximo de participantes por reunión",
      description: "Cada persona cuenta una sola vez aunque use varios dispositivos. Ajusta el límite a la capacidad del servicio multimedia.",
    },
  },
  "ca-ES": {
    "rtc.callVoiceAddresses": {
      label: "Adreces del servei de veu de les trucades",
      description: "Adreces IP i xarxes IPv4 a les quals el servei multimèdia pot enviar l’àudio dels micròfons al servei de veu. Es rebutja qualsevol altra adreça sol·licitada pel servei de veu i no s’hi envia res.",
    },
    "rtc.callVoiceSecret": {
      label: "Secret del servei de veu de les trucades",
      description: "Secret compartit d’almenys 32 bytes per autenticar sol·licituds i fluxos entre l’espai de treball i el servei de veu de les trucades.",
    },
    "rtc.callVoiceUrl": {
      label: "Adreça del servei de veu de les trucades",
      description: "Adreça privada del servei de veu opcional que envia l’àudio de la trucada als subtítols i a l’agent designat. Fes servir HTTPS perquè el flux conté el que es diu. HTTP només s’admet en adreces de bucle local.",
    },
    "rtc.grantKey": {
      label: "Clau de signatura dels permisos d’accés a trucades",
      description: "Clau de signatura compartida per les instàncies de l’espai de treball que emeten o verifiquen permisos d’accés a trucades.",
    },
    "rtc.joinGrantSeconds": {
      label: "Vigència del permís d’accés a trucades",
      description: "Segons de validesa del permís d’accés a la trucada des de l’emissió.",
    },
    "rtc.mediaLeaseSeconds": {
      label: "Vigència de l’autorització multimèdia",
      description: "Segons que el servei permet mantenir l’àudio i el vídeo d’un dispositiu sense renovació de l’espai de treball. És el termini màxim per aturar-los en expulsar un membre si no es pot contactar amb el servei.",
    },
    "rtc.mediaRegion": {
      label: "Regió del servei multimèdia",
      description: "Regió del servei multimèdia segons Consola d’administració › Compte › Regions de dades. Si es deixa en blanc, les organitzacions que limiten on es processen les dades no tindran àudio ni vídeo a les trucades.",
    },
    "rtc.mediaSecret": {
      label: "Secret del servei multimèdia",
      description: "Secret compartit per autenticar sol·licituds entre l’espai de treball i el servei multimèdia.",
    },
    "rtc.mediaTimeoutSeconds": {
      label: "Temps d’espera del servei multimèdia",
      description: "Segons que l’espai de treball espera la resposta del servei multimèdia abans de consultar el resultat de la sol·licitud.",
    },
    "rtc.mediaCluster": {
      label: "Utilitza nodes multimèdia del clúster",
      description: "Crea sales als nodes multimèdia actius del clúster. Espera que acabin les trucades abans de canviar entre el clúster i una sola adreça de servei.",
    },
    "rtc.mediaUrl": {
      label: "Adreça del servei multimèdia",
      description: "Adreça HTTP o HTTPS privada del servei multimèdia opcional de l’espai de treball.",
    },
    "rtc.provider": {
      label: "Proveïdor multimèdia",
      description: "Implementació registrada que transmet el contingut multimèdia de les trucades. S’hi accedeix a l’adreça del servei mitjançant el protocol multimèdia de l’espai de treball.",
      options: { "mediasoup": "Servei multimèdia (mediasoup)" },
    },
    "rtc.reconnectGraceSeconds": {
      label: "Marge per tornar a connectar-se",
      description: "Segons que un dispositiu desconnectat conserva la plaça abans que es consideri que ha sortit de la trucada.",
    },
    "rtc.screenSharing": {
      label: "Compartició de pantalla en trucades noves",
      description: "En iniciar una trucada, tothom (opció predeterminada de Google Meet) o només els amfitrions poden compartir la pantalla. Els amfitrions ho poden canviar a la seva trucada.",
      options: { "everyone": "Tothom", "hosts": "Només amfitrions" },
    },
    "rtc.maxCallDurationMinutes": {
      label: "Durada màxima de les reunions (minuts)",
      description: "Límit per trucada de reunió. Per defecte, 1440 minuts (24 hores), amb un màxim de 1800 (30 hores). En arribar al límit, la trucada acaba automàticament.",
    },
    "rtc.signalingBurst": {
      label: "Sol·licituds de senyalització per ràfega",
      description: "Sol·licituds de senyalització que un dispositiu pot enviar de cop en una trucada. Unir-se a una trucada de 16 persones en requereix unes 60.",
    },
    "rtc.signalingPerSecond": {
      label: "Sol·licituds de senyalització per segon",
      description: "Sol·licituds de senyalització per segon que cada dispositiu pot continuar enviant en una trucada un cop esgotada la quota per ràfega.",
    },
    "rtc.turnCredentialSeconds": {
      label: "Vigència de les credencials TURN",
      description: "Vigència en segons de les credencials TURN que rep un dispositiu en unir-se o reiniciar la connexió. L’API REST dels servidors TURN recomana un dia.",
    },
    "rtc.turnSecret": {
      label: "Secret de TURN",
      description: "Secret compartit per emetre credencials TURN de curta durada.",
    },
    "rtc.turnUrls": {
      label: "Servidors STUN i TURN",
      description: "Adreces de connexió multimèdia, com ara stun:stun.example.com:3478 o turns:turn.example.com:443?transport=tcp.",
    },
    "rtc.voiceLeaseSeconds": {
      label: "Durada de l’assignació de sessió de l’agent",
      description: "Segons que un procés manté l’agent a la trucada sense renovar l’assignació. La renova 3 vegades per període. Quan caduca, un altre procés pren el relleu en un màxim d’un període més un interval de renovació. Un màxim de 7 segons garanteix el relleu abans dels 10 segons d’espera.",
    },
    "rtc.meetingParticipants": {
      label: "Màxim de participants per reunió",
      description: "Cada persona compta una sola vegada encara que faci servir diversos dispositius. Ajusta el límit a la capacitat del servei multimèdia.",
    },
  },
  "it-IT": {
    "rtc.callVoiceAddresses": {
      label: "Indirizzi del servizio vocale per le chiamate",
      description: "Indirizzi IP e reti IPv4 a cui il servizio multimediale può inviare l’audio dei microfoni per il servizio vocale. Ogni altro indirizzo richiesto dal servizio vocale viene rifiutato e non riceve nulla.",
    },
    "rtc.callVoiceSecret": {
      label: "Segreto del servizio vocale per le chiamate",
      description: "Segreto condiviso di almeno 32 byte per autenticare richieste e flussi tra l’area di lavoro e il servizio vocale per le chiamate.",
    },
    "rtc.callVoiceUrl": {
      label: "Indirizzo del servizio vocale per le chiamate",
      description: "Indirizzo privato del servizio vocale facoltativo che fornisce l’audio della chiamata ai sottotitoli e all’agente designato. Usa HTTPS perché il flusso contiene le parole dei partecipanti. HTTP è ammesso solo su indirizzi di loopback.",
    },
    "rtc.grantKey": {
      label: "Chiave di firma delle autorizzazioni di accesso alle chiamate",
      description: "Chiave di firma condivisa dalle istanze dell’area di lavoro che emettono o verificano le autorizzazioni di accesso alle chiamate.",
    },
    "rtc.joinGrantSeconds": {
      label: "Validità dell’autorizzazione di accesso alla chiamata",
      description: "Secondi di validità dell’autorizzazione di accesso alla chiamata dal rilascio.",
    },
    "rtc.mediaLeaseSeconds": {
      label: "Durata dell’autorizzazione multimediale",
      description: "Secondi per cui il servizio mantiene audio e video di un dispositivo senza rinnovo da parte dell’area di lavoro. È il tempo massimo per arrestarli dopo la rimozione di un membro se il servizio è irraggiungibile.",
    },
    "rtc.mediaRegion": {
      label: "Regione del servizio multimediale",
      description: "Regione del servizio multimediale indicata in Console di amministrazione › Account › Regioni dei dati. Se il campo è vuoto, le organizzazioni che limitano i luoghi di trattamento dei dati non avranno audio né video nelle chiamate.",
    },
    "rtc.mediaSecret": {
      label: "Segreto del servizio multimediale",
      description: "Segreto condiviso per autenticare le richieste tra l’area di lavoro e il servizio multimediale.",
    },
    "rtc.mediaTimeoutSeconds": {
      label: "Tempo di attesa del servizio multimediale",
      description: "Secondi di attesa della risposta del servizio multimediale prima che l’area di lavoro verifichi l’esito della richiesta.",
    },
    "rtc.mediaCluster": {
      label: "Usa i nodi multimediali del cluster",
      description: "Crea stanze sui nodi multimediali attivi del cluster. Attendi la fine delle chiamate prima di passare dal cluster a un singolo indirizzo di servizio o viceversa.",
    },
    "rtc.mediaUrl": {
      label: "Indirizzo del servizio multimediale",
      description: "Indirizzo HTTP o HTTPS privato del servizio multimediale facoltativo dell’area di lavoro.",
    },
    "rtc.provider": {
      label: "Fornitore multimediale",
      description: "Implementazione registrata che trasporta i flussi delle chiamate, raggiungibile all’indirizzo del servizio multimediale tramite il protocollo multimediale dell’area di lavoro.",
      options: { "mediasoup": "Servizio multimediale (mediasoup)" },
    },
    "rtc.reconnectGraceSeconds": {
      label: "Tempo di tolleranza per la riconnessione",
      description: "Secondi per cui un dispositivo disconnesso mantiene il posto prima di essere considerato uscito dalla chiamata.",
    },
    "rtc.screenSharing": {
      label: "Condivisione dello schermo nelle nuove chiamate",
      description: "All’inizio della chiamata possono condividere lo schermo tutti (impostazione predefinita di Google Meet) o solo gli organizzatori. Gli organizzatori possono cambiare l’opzione per la propria chiamata.",
      options: { "everyone": "Tutti", "hosts": "Solo organizzatori" },
    },
    "rtc.maxCallDurationMinutes": {
      label: "Durata massima della riunione (minuti)",
      description: "Limite per singola chiamata di riunione. Il valore predefinito è 1440 minuti (24 ore), il massimo 1800 (30 ore). Al raggiungimento del limite la chiamata termina automaticamente.",
    },
    "rtc.signalingBurst": {
      label: "Richieste di segnalazione per raffica",
      description: "Richieste di segnalazione che un dispositivo può inviare in una volta durante la chiamata. Ne servono circa 60 per entrare in una chiamata con 16 persone.",
    },
    "rtc.signalingPerSecond": {
      label: "Richieste di segnalazione al secondo",
      description: "Richieste di segnalazione al secondo che un dispositivo in chiamata può ancora inviare dopo aver esaurito la quota per raffica.",
    },
    "rtc.turnCredentialSeconds": {
      label: "Validità delle credenziali TURN",
      description: "Validità in secondi delle credenziali TURN ricevute dal dispositivo all’ingresso o al riavvio della connessione. L’API REST dei server TURN consiglia un giorno.",
    },
    "rtc.turnSecret": {
      label: "Segreto TURN",
      description: "Segreto condiviso per emettere credenziali TURN di breve durata.",
    },
    "rtc.turnUrls": {
      label: "Server STUN e TURN",
      description: "Indirizzi per le connessioni multimediali, ad esempio stun:stun.example.com:3478 o turns:turn.example.com:443?transport=tcp.",
    },
    "rtc.voiceLeaseSeconds": {
      label: "Durata dell’assegnazione della sessione dell’agente",
      description: "Secondi per cui un processo mantiene l’agente in chiamata senza rinnovo. Rinnova l’assegnazione 3 volte per periodo. Alla scadenza subentra un altro processo entro un periodo più un intervallo di rinnovo. Un massimo di 7 secondi garantisce il subentro prima dei 10 secondi di attesa.",
    },
    "rtc.meetingParticipants": {
      label: "Numero massimo di partecipanti per riunione",
      description: "Ogni persona conta una volta sola anche con più dispositivi. Imposta il limite in base alla capacità del servizio multimediale.",
    },
  },
  "pt-BR": {
    "rtc.callVoiceAddresses": {
      label: "Endereços do serviço de voz das chamadas",
      description: "Endereços IP e redes IPv4 para os quais o serviço de mídia pode enviar o áudio dos microfones ao serviço de voz. Outros endereços solicitados pelo serviço de voz são recusados e não recebem nada.",
    },
    "rtc.callVoiceSecret": {
      label: "Segredo do serviço de voz das chamadas",
      description: "Segredo compartilhado de pelo menos 32 bytes para autenticar solicitações e fluxos entre o espaço de trabalho e o serviço de voz das chamadas.",
    },
    "rtc.callVoiceUrl": {
      label: "Endereço do serviço de voz das chamadas",
      description: "Endereço privado do serviço de voz opcional que fornece o áudio da chamada às legendas e ao agente designado. Use HTTPS porque o fluxo contém as falas. HTTP só é permitido em endereços de loopback.",
    },
    "rtc.grantKey": {
      label: "Chave de assinatura das autorizações de entrada em chamadas",
      description: "Chave de assinatura compartilhada pelas instâncias do espaço de trabalho que emitem ou verificam autorizações de entrada em chamadas.",
    },
    "rtc.joinGrantSeconds": {
      label: "Validade da autorização de entrada na chamada",
      description: "Segundos de validade da autorização de entrada na chamada após a emissão.",
    },
    "rtc.mediaLeaseSeconds": {
      label: "Vigência da autorização de mídia",
      description: "Segundos que o serviço mantém o áudio e o vídeo de um dispositivo sem renovação pelo espaço de trabalho. É o prazo máximo para interrompê-los após a remoção de um membro se o serviço estiver inacessível.",
    },
    "rtc.mediaRegion": {
      label: "Região do serviço de mídia",
      description: "Região do serviço de mídia conforme Console do administrador › Conta › Regiões de dados. Se ficar em branco, as organizações que restringem o local de processamento dos dados ficarão sem áudio e vídeo nas chamadas.",
    },
    "rtc.mediaSecret": {
      label: "Segredo do serviço de mídia",
      description: "Segredo compartilhado para autenticar solicitações entre o espaço de trabalho e o serviço de mídia.",
    },
    "rtc.mediaTimeoutSeconds": {
      label: "Tempo de espera do serviço de mídia",
      description: "Segundos que o espaço de trabalho aguarda a resposta do serviço de mídia antes de consultar o resultado da solicitação.",
    },
    "rtc.mediaCluster": {
      label: "Usar nós de mídia do cluster",
      description: "Cria salas nos nós de mídia ativos do cluster. Aguarde o fim das chamadas antes de alternar entre o cluster e um endereço de serviço único.",
    },
    "rtc.mediaUrl": {
      label: "Endereço do serviço de mídia",
      description: "Endereço HTTP ou HTTPS privado do serviço de mídia opcional do espaço de trabalho.",
    },
    "rtc.provider": {
      label: "Provedor de mídia",
      description: "Implementação registrada que transporta a mídia das chamadas, acessível no endereço do serviço de mídia pelo protocolo de mídia do espaço de trabalho.",
      options: { "mediasoup": "Serviço de mídia (mediasoup)" },
    },
    "rtc.reconnectGraceSeconds": {
      label: "Prazo de tolerância para reconexão",
      description: "Segundos que um dispositivo desconectado mantém a vaga antes de ser considerado fora da chamada.",
    },
    "rtc.screenSharing": {
      label: "Compartilhamento de tela em novas chamadas",
      description: "No início da chamada, todos (padrão do Google Meet) ou só os organizadores podem compartilhar a tela. Os organizadores podem mudar a opção na própria chamada.",
      options: { "everyone": "Todos", "hosts": "Somente organizadores" },
    },
    "rtc.maxCallDurationMinutes": {
      label: "Duração máxima da reunião (minutos)",
      description: "Limite por chamada de reunião. O padrão é 1440 minutos (24 horas), com máximo de 1800 (30 horas). A chamada termina automaticamente ao atingir o limite.",
    },
    "rtc.signalingBurst": {
      label: "Solicitações de sinalização por rajada",
      description: "Solicitações de sinalização que um dispositivo pode enviar de uma vez na chamada. Entrar em uma chamada com 16 pessoas exige cerca de 60.",
    },
    "rtc.signalingPerSecond": {
      label: "Solicitações de sinalização por segundo",
      description: "Solicitações de sinalização por segundo que cada dispositivo em chamada pode continuar enviando após esgotar a cota por rajada.",
    },
    "rtc.turnCredentialSeconds": {
      label: "Validade das credenciais TURN",
      description: "Validade em segundos das credenciais TURN recebidas pelo dispositivo ao entrar ou reiniciar a conexão. A API REST dos servidores TURN recomenda um dia.",
    },
    "rtc.turnSecret": {
      label: "Segredo TURN",
      description: "Segredo compartilhado para emitir credenciais TURN de curta duração.",
    },
    "rtc.turnUrls": {
      label: "Servidores STUN e TURN",
      description: "Endereços para conexões de mídia, como stun:stun.example.com:3478 ou turns:turn.example.com:443?transport=tcp.",
    },
    "rtc.voiceLeaseSeconds": {
      label: "Prazo de concessão da sessão do agente",
      description: "Segundos que um processo mantém o agente na chamada sem renovar a concessão. A renovação ocorre 3 vezes por período. Ao expirar, outro processo assume em até um período mais um intervalo de renovação. O máximo de 7 segundos garante a troca antes dos 10 segundos de espera.",
    },
    "rtc.meetingParticipants": {
      label: "Máximo de participantes por reunião",
      description: "Cada pessoa conta uma única vez, mesmo em vários dispositivos. Ajuste o limite à capacidade do serviço de mídia.",
    },
  },
  "ru-RU": {
    "rtc.callVoiceAddresses": {
      label: "Адреса голосового сервиса звонков",
      description: "IP-адреса и сети IPv4, куда медиасервис может передавать звук микрофонов для голосового сервиса. Другие запрошенные голосовым сервисом адреса отклоняются, и на них ничего не отправляется.",
    },
    "rtc.callVoiceSecret": {
      label: "Секретный ключ голосового сервиса звонков",
      description: "Общий секретный ключ длиной не менее 32 байт для проверки запросов и потоков между рабочим пространством и голосовым сервисом звонков.",
    },
    "rtc.callVoiceUrl": {
      label: "Адрес голосового сервиса звонков",
      description: "Частный адрес дополнительного голосового сервиса, через который звук звонка получают служба субтитров и назначенный агент. Поток содержит речь участников, поэтому используйте HTTPS. HTTP допустим только для адреса обратной петли.",
    },
    "rtc.grantKey": {
      label: "Ключ подписи разрешений на подключение к звонку",
      description: "Общий ключ подписи для экземпляров рабочего пространства, выдающих или проверяющих разрешения на подключение к звонку.",
    },
    "rtc.joinGrantSeconds": {
      label: "Срок действия разрешения на подключение к звонку",
      description: "Сколько секунд после выдачи действует разрешение на подключение к звонку.",
    },
    "rtc.mediaLeaseSeconds": {
      label: "Срок действия разрешения на передачу медиа",
      description: "Сколько секунд медиасервис разрешает устройству передавать звук и видео без продления со стороны рабочего пространства. Если сервис недоступен, это максимальная задержка остановки потоков после удаления участника.",
    },
    "rtc.mediaRegion": {
      label: "Регион медиасервиса",
      description: "Регион медиасервиса из раздела «Консоль администратора › Аккаунт › Регионы хранения данных». Если поле пустое, в организациях с ограничениями на место обработки данных звонки проходят без звука и видео.",
    },
    "rtc.mediaSecret": {
      label: "Секретный ключ медиасервиса",
      description: "Общий секретный ключ для проверки запросов между рабочим пространством и медиасервисом.",
    },
    "rtc.mediaTimeoutSeconds": {
      label: "Время ожидания медиасервиса",
      description: "Сколько секунд рабочее пространство ждёт ответа медиасервиса, прежде чем уточнить результат запроса.",
    },
    "rtc.mediaCluster": {
      label: "Использовать медиаузлы кластера",
      description: "Создаёт комнаты на активных медиаузлах кластера. Перед переключением между кластером и единым адресом сервиса дождитесь завершения всех звонков.",
    },
    "rtc.mediaUrl": {
      label: "Адрес медиасервиса",
      description: "Частный адрес HTTP или HTTPS дополнительного медиасервиса рабочего пространства.",
    },
    "rtc.provider": {
      label: "Поставщик медиасервиса",
      description: "Зарегистрированная реализация для передачи медиапотоков звонков. Рабочее пространство обращается к ней по адресу медиасервиса через собственный медиапротокол.",
      options: { "mediasoup": "Медиасервис (mediasoup)" },
    },
    "rtc.reconnectGraceSeconds": {
      label: "Время на повторное подключение",
      description: "Сколько секунд сохраняется место устройства после обрыва связи, прежде чем оно считается вышедшим из звонка.",
    },
    "rtc.screenSharing": {
      label: "Демонстрация экрана в новых звонках",
      description: "В начале звонка показывать экран могут все (как по умолчанию в Google Meet) или только ведущие. Ведущие могут изменить настройку для своего звонка.",
      options: { "everyone": "Все", "hosts": "Только ведущие" },
    },
    "rtc.maxCallDurationMinutes": {
      label: "Максимальная длительность встречи (минуты)",
      description: "Лимит одного звонка встречи. По умолчанию 1440 минут (24 часа), максимум 1800 (30 часов). По достижении лимита звонок автоматически завершается.",
    },
    "rtc.signalingBurst": {
      label: "Число сигнальных запросов за раз",
      description: "Сколько сигнальных запросов устройство может отправить за раз во время звонка. Для подключения к звонку на 16 человек нужно около 60.",
    },
    "rtc.signalingPerSecond": {
      label: "Сигнальных запросов в секунду",
      description: "Сколько сигнальных запросов в секунду может отправлять устройство во время звонка после исчерпания разового лимита.",
    },
    "rtc.turnCredentialSeconds": {
      label: "Срок действия учётных данных TURN",
      description: "Срок действия в секундах учётных данных TURN, выдаваемых устройству при подключении или перезапуске соединения. REST API серверов TURN рекомендует одни сутки.",
    },
    "rtc.turnSecret": {
      label: "Секретный ключ TURN",
      description: "Общий секретный ключ для выдачи краткосрочных учётных данных TURN.",
    },
    "rtc.turnUrls": {
      label: "Серверы STUN и TURN",
      description: "Адреса для подключения медиапотоков, например stun:stun.example.com:3478 или turns:turn.example.com:443?transport=tcp.",
    },
    "rtc.voiceLeaseSeconds": {
      label: "Срок аренды сеанса агента",
      description: "Сколько секунд рабочий процесс удерживает агента в звонке без продления аренды. За срок аренды он продлевает её 3 раза. При истечении аренды другой процесс принимает агента не позднее чем через срок аренды плюс интервал продления. Лимит в 7 секунд позволяет уложиться в отведённые на ожидание 10 секунд.",
    },
    "rtc.meetingParticipants": {
      label: "Лимит участников встречи",
      description: "Участник с несколькими устройствами занимает одно место. Установите лимит с учётом мощности медиасервиса.",
    },
  },
  "pl-PL": {
    "rtc.callVoiceAddresses": {
      label: "Adresy usługi głosowej połączeń",
      description: "Adresy IP i sieci IPv4, do których usługa multimedialna może wysyłać dźwięk mikrofonów dla usługi głosowej. Inne adresy wskazane przez usługę głosową są odrzucane i nie otrzymują żadnych danych.",
    },
    "rtc.callVoiceSecret": {
      label: "Tajny klucz usługi głosowej połączeń",
      description: "Wspólny tajny klucz o długości co najmniej 32 bajtów do uwierzytelniania żądań i strumieni między obszarem roboczym a usługą głosową połączeń.",
    },
    "rtc.callVoiceUrl": {
      label: "Adres usługi głosowej połączeń",
      description: "Prywatny adres opcjonalnej usługi głosowej przekazującej dźwięk do napisów i wyznaczonego agenta. Strumień zawiera wypowiedzi, więc użyj HTTPS. HTTP jest dozwolony tylko dla adresu pętli zwrotnej.",
    },
    "rtc.grantKey": {
      label: "Klucz podpisu zezwoleń na dołączenie do rozmowy",
      description: "Wspólny klucz podpisu instancji obszaru roboczego wystawiających lub sprawdzających zezwolenia na dołączenie do rozmowy.",
    },
    "rtc.joinGrantSeconds": {
      label: "Ważność zezwolenia na dołączenie do rozmowy",
      description: "Ile sekund od wystawienia jest ważne zezwolenie na dołączenie do rozmowy.",
    },
    "rtc.mediaLeaseSeconds": {
      label: "Okres ważności autoryzacji multimediów",
      description: "Ile sekund usługa pozwala na przesyłanie dźwięku i obrazu z urządzenia bez odnowienia przez obszar roboczy. Gdy usługa jest nieosiągalna, jest to maksymalny czas do zatrzymania transmisji po usunięciu członka.",
    },
    "rtc.mediaRegion": {
      label: "Region usługi multimedialnej",
      description: "Region działania usługi według nazwy w sekcji Konsola administracyjna › Konto › Regiony danych. Puste pole oznacza brak dźwięku i obrazu w połączeniach organizacji ograniczających miejsce przetwarzania danych.",
    },
    "rtc.mediaSecret": {
      label: "Tajny klucz usługi multimedialnej",
      description: "Wspólny tajny klucz do uwierzytelniania żądań między obszarem roboczym a usługą multimedialną.",
    },
    "rtc.mediaTimeoutSeconds": {
      label: "Czas oczekiwania na usługę multimedialną",
      description: "Ile sekund obszar roboczy czeka na odpowiedź usługi multimedialnej, zanim sprawdzi wynik żądania.",
    },
    "rtc.mediaCluster": {
      label: "Używaj węzłów multimedialnych klastra",
      description: "Tworzy pokoje w aktywnych węzłach multimedialnych klastra. Przed przełączeniem między klastrem a pojedynczym adresem usługi zaczekaj na zakończenie połączeń.",
    },
    "rtc.mediaUrl": {
      label: "Adres usługi multimedialnej",
      description: "Prywatny adres HTTP lub HTTPS opcjonalnej usługi multimedialnej obszaru roboczego.",
    },
    "rtc.provider": {
      label: "Dostawca multimediów",
      description: "Zarejestrowana implementacja przesyłająca multimedia połączeń, dostępna pod adresem usługi multimedialnej przez protokół multimedialny obszaru roboczego.",
      options: { "mediasoup": "Usługa multimedialna (mediasoup)" },
    },
    "rtc.reconnectGraceSeconds": {
      label: "Czas na ponowne połączenie",
      description: "Ile sekund urządzenie po utracie połączenia zachowuje miejsce, zanim zostanie uznane za nieobecne w rozmowie.",
    },
    "rtc.screenSharing": {
      label: "Udostępnianie ekranu w nowych rozmowach",
      description: "Na początku rozmowy ekran mogą udostępniać wszyscy (domyślnie w Google Meet) lub tylko prowadzący. Prowadzący mogą zmienić to ustawienie dla swojej rozmowy.",
      options: { "everyone": "Wszyscy", "hosts": "Tylko prowadzący" },
    },
    "rtc.maxCallDurationMinutes": {
      label: "Maksymalny czas spotkania (minuty)",
      description: "Limit czasu jednego połączenia podczas spotkania. Domyślnie 1440 minut (24 godziny), maksymalnie 1800 (30 godzin). Po osiągnięciu limitu połączenie kończy się automatycznie.",
    },
    "rtc.signalingBurst": {
      label: "Liczba żądań sygnalizacyjnych w serii",
      description: "Ile żądań sygnalizacyjnych urządzenie może wysłać naraz w trakcie połączenia. Dołączenie do rozmowy 16 osób wymaga około 60 żądań.",
    },
    "rtc.signalingPerSecond": {
      label: "Żądania sygnalizacyjne na sekundę",
      description: "Ile żądań sygnalizacyjnych na sekundę może nadal wysyłać urządzenie podczas połączenia po wyczerpaniu limitu serii.",
    },
    "rtc.turnCredentialSeconds": {
      label: "Okres ważności poświadczeń TURN",
      description: "Ważność w sekundach poświadczeń TURN otrzymanych przez urządzenie przy dołączaniu lub wznowieniu połączenia. Interfejs REST API serwerów TURN zaleca jeden dzień.",
    },
    "rtc.turnSecret": {
      label: "Tajny klucz TURN",
      description: "Wspólny tajny klucz do wystawiania krótkotrwałych poświadczeń TURN.",
    },
    "rtc.turnUrls": {
      label: "Serwery STUN i TURN",
      description: "Adresy do połączeń multimedialnych, np. stun:stun.example.com:3478 lub turns:turn.example.com:443?transport=tcp.",
    },
    "rtc.voiceLeaseSeconds": {
      label: "Dzierżawa sesji agenta",
      description: "Ile sekund proces roboczy utrzymuje agenta w rozmowie bez odnowienia dzierżawy. Odnawia ją 3 razy na okres. Po wygaśnięciu inny proces przejmuje agenta w czasie nie dłuższym niż okres dzierżawy i jeden odstęp między odnowieniami. Limit 7 sekund zapewnia przejęcie przed upływem 10 sekund oczekiwania.",
    },
    "rtc.meetingParticipants": {
      label: "Limit uczestników spotkania",
      description: "Jedna osoba na kilku urządzeniach zajmuje jedno miejsce. Dostosuj limit do wydajności usługi multimedialnej.",
    },
  },
  "sk-SK": {
    "rtc.callVoiceAddresses": {
      label: "Adresy hlasovej služby hovorov",
      description: "Adresy IP a siete IPv4, kam môže mediálna služba posielať zvuk mikrofónov pre hlasovú službu. Iné adresy požadované hlasovou službou sa zamietnu a nič sa na ne neodošle.",
    },
    "rtc.callVoiceSecret": {
      label: "Tajný kľúč hlasovej služby hovorov",
      description: "Zdieľaný tajný kľúč s aspoň 32 bajtmi na overenie požiadaviek a prúdov medzi pracovným priestorom a hlasovou službou hovorov.",
    },
    "rtc.callVoiceUrl": {
      label: "Adresa hlasovej služby hovorov",
      description: "Súkromná adresa voliteľnej hlasovej služby, cez ktorú titulky a poverený agent prijímajú zvuk hovoru. Prenáša sa reč účastníkov, preto použite HTTPS. HTTP je povolené len pre adresu spätnej slučky.",
    },
    "rtc.grantKey": {
      label: "Podpisový kľúč povolení na pripojenie k hovoru",
      description: "Spoločný podpisový kľúč inštancií pracovného priestoru, ktoré vydávajú alebo overujú povolenia na pripojenie k hovoru.",
    },
    "rtc.joinGrantSeconds": {
      label: "Platnosť povolenia na pripojenie k hovoru",
      description: "Počet sekúnd od vydania, počas ktorých platí povolenie na pripojenie k hovoru.",
    },
    "rtc.mediaLeaseSeconds": {
      label: "Platnosť oprávnenia na prenos médií",
      description: "Koľko sekúnd služba povolí prenos zvuku a videa zariadenia bez obnovenia pracovným priestorom. Pri nedostupnosti služby je to najdlhší čas do zastavenia prenosu po odstránení člena.",
    },
    "rtc.mediaRegion": {
      label: "Oblasť mediálnej služby",
      description: "Oblasť mediálnej služby podľa názvu v časti Správcovská konzola › Účet › Oblasti údajov. Ak je pole prázdne, organizácie obmedzujúce miesto spracovania údajov budú mať hovory bez zvuku a videa.",
    },
    "rtc.mediaSecret": {
      label: "Tajný kľúč mediálnej služby",
      description: "Zdieľaný tajný kľúč na overenie požiadaviek medzi pracovným priestorom a mediálnou službou.",
    },
    "rtc.mediaTimeoutSeconds": {
      label: "Čas čakania na mediálnu službu",
      description: "Počet sekúnd, počas ktorých pracovný priestor čaká na odpoveď mediálnej služby, než overí výsledok požiadavky.",
    },
    "rtc.mediaCluster": {
      label: "Použiť mediálne uzly klastra",
      description: "Vytvára miestnosti na aktívnych mediálnych uzloch klastra. Pred prepnutím medzi klastrom a jednou adresou služby počkajte na skončenie hovorov.",
    },
    "rtc.mediaUrl": {
      label: "Adresa mediálnej služby",
      description: "Súkromná adresa HTTP alebo HTTPS voliteľnej mediálnej služby pracovného priestoru.",
    },
    "rtc.provider": {
      label: "Poskytovateľ médií",
      description: "Registrovaná implementácia prenášajúca médiá hovorov, dostupná na adrese mediálnej služby cez mediálny protokol pracovného priestoru.",
      options: { "mediasoup": "Mediálna služba (mediasoup)" },
    },
    "rtc.reconnectGraceSeconds": {
      label: "Lehota na opätovné pripojenie",
      description: "Počet sekúnd, počas ktorých si odpojené zariadenie zachová miesto v hovore, kým sa jeho účasť považuje za ukončenú.",
    },
    "rtc.screenSharing": {
      label: "Zdieľanie obrazovky v nových hovoroch",
      description: "Na začiatku hovoru môžu obrazovku zdieľať všetci (predvolené v Google Meet) alebo len hostitelia. Hostitelia to môžu pre svoj hovor zmeniť.",
      options: { "everyone": "Všetci", "hosts": "Iba hostitelia" },
    },
    "rtc.maxCallDurationMinutes": {
      label: "Maximálne trvanie stretnutia (minúty)",
      description: "Časový limit jedného hovoru stretnutia. Predvolene 1440 minút (24 hodín), najviac 1800 (30 hodín). Po dosiahnutí limitu sa hovor automaticky ukončí.",
    },
    "rtc.signalingBurst": {
      label: "Počet signalizačných požiadaviek naraz",
      description: "Koľko signalizačných požiadaviek môže zariadenie naraz odoslať počas hovoru. Pripojenie k hovoru so 16 ľuďmi vyžaduje približne 60.",
    },
    "rtc.signalingPerSecond": {
      label: "Signalizačné požiadavky za sekundu",
      description: "Koľko signalizačných požiadaviek za sekundu môže zariadenie počas hovoru odosielať po vyčerpaní jednorazového limitu.",
    },
    "rtc.turnCredentialSeconds": {
      label: "Platnosť poverení TURN",
      description: "Platnosť poverení TURN v sekundách, ktoré zariadenie dostane pri pripojení alebo reštarte spojenia. Rozhranie REST API serverov TURN odporúča jeden deň.",
    },
    "rtc.turnSecret": {
      label: "Tajný kľúč TURN",
      description: "Zdieľaný tajný kľúč na vydávanie krátkodobých poverení TURN.",
    },
    "rtc.turnUrls": {
      label: "Servery STUN a TURN",
      description: "Adresy mediálnych pripojení, napríklad stun:stun.example.com:3478 alebo turns:turn.example.com:443?transport=tcp.",
    },
    "rtc.voiceLeaseSeconds": {
      label: "Prenájom relácie agenta",
      description: "Počet sekúnd, počas ktorých pracovný proces drží agenta v hovore bez obnovenia prenájmu. Obnovuje ho 3 razy za obdobie. Po uplynutí prenájmu iný proces prevezme agenta najneskôr za čas prenájmu plus jeden interval obnovy. Horná hranica 7 sekúnd zabezpečí prevzatie pred uplynutím 10 sekúnd čakania.",
    },
    "rtc.meetingParticipants": {
      label: "Limit účastníkov stretnutia",
      description: "Osoba na viacerých zariadeniach zaberie jedno miesto. Limit prispôsobte kapacite mediálnej služby.",
    },
  },
  "id-ID": {
    "rtc.callVoiceAddresses": {
      label: "Daftar alamat layanan suara panggilan",
      description: "Alamat IP dan jaringan IPv4 tujuan pengiriman audio mikrofon panggilan dari layanan media ke layanan suara. Alamat lain yang diminta layanan suara ditolak dan tidak dikirimi apa pun.",
    },
    "rtc.callVoiceSecret": {
      label: "Kunci rahasia layanan suara panggilan",
      description: "Kunci rahasia bersama minimal 32 byte untuk mengautentikasi permintaan dan aliran antara ruang kerja dan layanan suara panggilan.",
    },
    "rtc.callVoiceUrl": {
      label: "Alamat layanan suara panggilan",
      description: "Alamat privat layanan suara opsional yang menyalurkan audio panggilan ke fitur teks layar dan agen yang ditunjuk. Gunakan HTTPS karena aliran membawa ucapan peserta. HTTP hanya untuk alamat loopback.",
    },
    "rtc.grantKey": {
      label: "Kunci penandatanganan izin bergabung ke panggilan",
      description: "Kunci penandatanganan bersama untuk instance ruang kerja yang menerbitkan atau memverifikasi izin bergabung ke panggilan.",
    },
    "rtc.joinGrantSeconds": {
      label: "Masa berlaku izin bergabung ke panggilan",
      description: "Jumlah detik izin bergabung ke panggilan tetap berlaku sejak diterbitkan.",
    },
    "rtc.mediaLeaseSeconds": {
      label: "Masa izin media",
      description: "Jumlah detik layanan media mengizinkan audio dan video perangkat berlanjut tanpa perpanjangan dari ruang kerja. Jika layanan tidak terjangkau, ini batas waktu penghentian media setelah anggota dikeluarkan.",
    },
    "rtc.mediaRegion": {
      label: "Wilayah layanan media",
      description: "Wilayah operasi layanan media sesuai nama di Konsol admin › Akun › Wilayah data. Jika kosong, organisasi yang membatasi lokasi pemrosesan data tidak memiliki audio atau video saat panggilan.",
    },
    "rtc.mediaSecret": {
      label: "Kunci rahasia layanan media",
      description: "Kunci rahasia bersama untuk mengautentikasi permintaan antara ruang kerja dan layanan media.",
    },
    "rtc.mediaTimeoutSeconds": {
      label: "Batas waktu tunggu layanan media",
      description: "Jumlah detik ruang kerja menunggu respons layanan media sebelum memeriksa hasil permintaan.",
    },
    "rtc.mediaCluster": {
      label: "Gunakan node media klaster",
      description: "Membuat ruang di node media aktif dalam klaster. Tunggu hingga panggilan berakhir sebelum beralih antara klaster dan alamat layanan tunggal.",
    },
    "rtc.mediaUrl": {
      label: "Alamat layanan media",
      description: "Alamat HTTP atau HTTPS privat layanan media opsional ruang kerja.",
    },
    "rtc.provider": {
      label: "Penyedia media",
      description: "Implementasi terdaftar yang membawa media panggilan, diakses di alamat layanan media melalui protokol media ruang kerja.",
      options: { "mediasoup": "Layanan media (mediasoup)" },
    },
    "rtc.reconnectGraceSeconds": {
      label: "Masa tenggang koneksi ulang",
      description: "Jumlah detik tempat perangkat yang terputus tetap dicadangkan sebelum dianggap keluar dari panggilan.",
    },
    "rtc.screenSharing": {
      label: "Berbagi layar dalam panggilan baru",
      description: "Saat panggilan dimulai, semua orang (default Google Meet) atau hanya host yang dapat berbagi layar. Host dapat mengubahnya untuk panggilan mereka.",
      options: { "everyone": "Semua orang", "hosts": "Hanya host" },
    },
    "rtc.maxCallDurationMinutes": {
      label: "Durasi maksimum rapat (menit)",
      description: "Batas durasi tiap panggilan rapat. Default 1440 menit (24 jam), maksimum 1800 menit (30 jam). Panggilan otomatis berakhir saat mencapai batas.",
    },
    "rtc.signalingBurst": {
      label: "Jumlah permintaan pensinyalan sekaligus",
      description: "Jumlah permintaan pensinyalan yang dapat dikirim sekaligus oleh satu perangkat dalam panggilan. Bergabung ke panggilan 16 orang memerlukan sekitar 60 permintaan.",
    },
    "rtc.signalingPerSecond": {
      label: "Permintaan pensinyalan per detik",
      description: "Jumlah permintaan pensinyalan per detik yang masih boleh dikirim perangkat dalam panggilan setelah kuota sekali kirim habis.",
    },
    "rtc.turnCredentialSeconds": {
      label: "Masa berlaku kredensial TURN",
      description: "Masa berlaku dalam detik untuk kredensial TURN yang diterima perangkat saat bergabung atau memulai ulang koneksi. REST API server TURN menyarankan satu hari.",
    },
    "rtc.turnSecret": {
      label: "Kunci rahasia TURN",
      description: "Kunci rahasia bersama untuk menerbitkan kredensial TURN jangka pendek.",
    },
    "rtc.turnUrls": {
      label: "Server STUN dan TURN",
      description: "Alamat untuk koneksi media, seperti stun:stun.example.com:3478 atau turns:turn.example.com:443?transport=tcp.",
    },
    "rtc.voiceLeaseSeconds": {
      label: "Masa sewa sesi agen",
      description: "Jumlah detik proses pekerja mempertahankan agen dalam panggilan tanpa memperpanjang sewa. Sewa diperpanjang 3 kali per periode. Saat habis, proses lain mengambil alih paling lambat dalam satu masa sewa ditambah satu interval perpanjangan. Batas 7 detik memastikan pengambilalihan sebelum waktu tunggu 10 detik habis.",
    },
    "rtc.meetingParticipants": {
      label: "Batas peserta per rapat",
      description: "Setiap orang dihitung sekali meski memakai beberapa perangkat. Sesuaikan batas dengan kapasitas layanan media.",
    },
  },
  "vi-VN": {
    "rtc.callVoiceAddresses": {
      label: "Danh sách địa chỉ dịch vụ thoại cuộc gọi",
      description: "Địa chỉ IP và mạng IPv4 mà dịch vụ truyền thông được phép gửi âm thanh micrô cuộc gọi đến cho dịch vụ thoại. Mọi địa chỉ khác do dịch vụ thoại yêu cầu đều bị từ chối và không nhận dữ liệu.",
    },
    "rtc.callVoiceSecret": {
      label: "Khóa bí mật của dịch vụ thoại cuộc gọi",
      description: "Khóa bí mật dùng chung có ít nhất 32 byte để xác thực yêu cầu và luồng giữa không gian làm việc và dịch vụ thoại cuộc gọi.",
    },
    "rtc.callVoiceUrl": {
      label: "Địa chỉ dịch vụ thoại cuộc gọi",
      description: "Địa chỉ riêng của dịch vụ thoại tùy chọn truyền âm thanh cuộc gọi cho tính năng phụ đề và tác nhân được chỉ định. Dùng HTTPS vì luồng chứa lời nói của người tham gia. Chỉ dùng HTTP với địa chỉ vòng lặp.",
    },
    "rtc.grantKey": {
      label: "Khóa ký giấy phép tham gia cuộc gọi",
      description: "Khóa ký dùng chung cho các phiên bản không gian làm việc cấp hoặc xác minh giấy phép tham gia cuộc gọi.",
    },
    "rtc.joinGrantSeconds": {
      label: "Thời hạn giấy phép tham gia cuộc gọi",
      description: "Số giây giấy phép tham gia cuộc gọi có hiệu lực kể từ lúc cấp.",
    },
    "rtc.mediaLeaseSeconds": {
      label: "Thời hạn cấp quyền truyền thông",
      description: "Số giây dịch vụ cho phép thiết bị tiếp tục truyền âm thanh và hình ảnh khi không gian làm việc không gia hạn. Đây cũng là thời gian tối đa để dừng truyền sau khi loại thành viên nếu không thể kết nối dịch vụ.",
    },
    "rtc.mediaRegion": {
      label: "Khu vực của dịch vụ truyền thông",
      description: "Khu vực chạy dịch vụ truyền thông theo tên trong Bảng điều khiển quản trị › Tài khoản › Khu vực dữ liệu. Nếu để trống, cuộc gọi của tổ chức giới hạn nơi xử lý dữ liệu sẽ không có âm thanh và hình ảnh.",
    },
    "rtc.mediaSecret": {
      label: "Khóa bí mật của dịch vụ truyền thông",
      description: "Khóa bí mật dùng chung để xác thực yêu cầu giữa không gian làm việc và dịch vụ truyền thông.",
    },
    "rtc.mediaTimeoutSeconds": {
      label: "Thời gian chờ dịch vụ truyền thông",
      description: "Số giây không gian làm việc chờ dịch vụ truyền thông phản hồi trước khi truy vấn kết quả yêu cầu.",
    },
    "rtc.mediaCluster": {
      label: "Dùng nút truyền thông trong cụm",
      description: "Tạo phòng trên các nút truyền thông đang hoạt động trong cụm. Chờ kết thúc các cuộc gọi trước khi chuyển giữa cụm và một địa chỉ dịch vụ duy nhất.",
    },
    "rtc.mediaUrl": {
      label: "Địa chỉ dịch vụ truyền thông",
      description: "Địa chỉ HTTP hoặc HTTPS riêng của dịch vụ truyền thông tùy chọn của không gian làm việc.",
    },
    "rtc.provider": {
      label: "Nhà cung cấp dịch vụ truyền thông",
      description: "Thành phần đã đăng ký để truyền âm thanh và hình ảnh cuộc gọi, được truy cập tại địa chỉ dịch vụ qua giao thức truyền thông của không gian làm việc.",
      options: { "mediasoup": "Dịch vụ truyền thông (mediasoup)" },
    },
    "rtc.reconnectGraceSeconds": {
      label: "Thời gian chờ kết nối lại",
      description: "Số giây thiết bị mất kết nối được giữ chỗ trước khi được coi là đã rời cuộc gọi.",
    },
    "rtc.screenSharing": {
      label: "Chia sẻ màn hình trong cuộc gọi mới",
      description: "Khi cuộc gọi bắt đầu, mọi người (mặc định của Google Meet) hoặc chỉ người tổ chức được chia sẻ màn hình. Người tổ chức có thể đổi cài đặt cho cuộc gọi của mình.",
      options: { "everyone": "Mọi người", "hosts": "Chỉ người tổ chức" },
    },
    "rtc.maxCallDurationMinutes": {
      label: "Thời lượng cuộc họp tối đa (phút)",
      description: "Thời lượng tối đa mỗi cuộc gọi trong cuộc họp. Mặc định 1440 phút (24 giờ), tối đa 1800 phút (30 giờ). Cuộc gọi tự động kết thúc khi đạt giới hạn.",
    },
    "rtc.signalingBurst": {
      label: "Số yêu cầu báo hiệu trong một đợt",
      description: "Số yêu cầu báo hiệu một thiết bị trong cuộc gọi được gửi cùng lúc. Cần khoảng 60 yêu cầu để tham gia cuộc gọi có 16 người.",
    },
    "rtc.signalingPerSecond": {
      label: "Số yêu cầu báo hiệu mỗi giây",
      description: "Số yêu cầu báo hiệu mỗi giây thiết bị trong cuộc gọi được tiếp tục gửi sau khi dùng hết hạn mức một đợt.",
    },
    "rtc.turnCredentialSeconds": {
      label: "Thời hạn hiệu lực thông tin xác thực TURN",
      description: "Số giây hiệu lực của thông tin xác thực TURN mà thiết bị nhận khi tham gia hoặc khởi động lại kết nối. REST API của máy chủ TURN đề xuất một ngày.",
    },
    "rtc.turnSecret": {
      label: "Khóa bí mật TURN",
      description: "Khóa bí mật dùng chung để cấp thông tin xác thực TURN ngắn hạn.",
    },
    "rtc.turnUrls": {
      label: "Máy chủ STUN và TURN",
      description: "Địa chỉ dùng để kết nối truyền thông, chẳng hạn như stun:stun.example.com:3478 hoặc turns:turn.example.com:443?transport=tcp.",
    },
    "rtc.voiceLeaseSeconds": {
      label: "Thời hạn thuê phiên tác nhân",
      description: "Số giây tiến trình giữ tác nhân trong cuộc gọi nếu không gia hạn. Tiến trình gia hạn 3 lần mỗi kỳ thuê. Khi hết hạn, tiến trình khác tiếp quản trong tối đa một kỳ thuê cộng một khoảng gia hạn. Giới hạn 7 giây bảo đảm tiếp quản trước khi hết 10 giây chờ.",
    },
    "rtc.meetingParticipants": {
      label: "Số người tối đa mỗi cuộc họp",
      description: "Mỗi người chỉ chiếm một chỗ dù dùng nhiều thiết bị. Đặt giới hạn theo khả năng của dịch vụ truyền thông.",
    },
  },
  "ar-SA": {
    "rtc.callVoiceAddresses": {
      label: "عناوين الخدمة الصوتية للمكالمات",
      description: "عناوين IP وشبكات IPv4 التي يمكن لخدمة الوسائط إرسال صوت ميكروفونات المكالمة إليها لصالح الخدمة الصوتية. تُرفض أي عناوين أخرى تطلبها الخدمة الصوتية ولا يُرسل إليها شيء.",
    },
    "rtc.callVoiceSecret": {
      label: "المفتاح السري للخدمة الصوتية للمكالمات",
      description: "مفتاح سري مشترك لا يقل عن 32 بايت للتحقق من الطلبات والتدفقات بين مساحة العمل والخدمة الصوتية للمكالمات.",
    },
    "rtc.callVoiceUrl": {
      label: "عنوان الخدمة الصوتية للمكالمات",
      description: "العنوان الخاص لخدمة الصوت الاختيارية التي تنقل صوت المكالمة إلى ميزة الشرح النصي والوكيل المعيّن. استخدم HTTPS لأن البث يحمل كلام المشاركين. يُسمح باستخدام HTTP لعناوين الاسترجاع المحلي فقط.",
    },
    "rtc.grantKey": {
      label: "مفتاح توقيع أذونات الانضمام إلى المكالمات",
      description: "مفتاح توقيع مشترك بين مثيلات مساحة العمل التي تُصدر أذونات الانضمام للمكالمات أو تتحقق منها.",
    },
    "rtc.joinGrantSeconds": {
      label: "مدة صلاحية إذن الانضمام إلى المكالمة",
      description: "عدد ثواني صلاحية إذن الانضمام إلى المكالمة منذ إصداره.",
    },
    "rtc.mediaLeaseSeconds": {
      label: "مدة تفويض الوسائط",
      description: "عدد الثواني التي تسمح فيها الخدمة باستمرار صوت الجهاز وفيديوه دون تجديد من مساحة العمل. وهي أقصى مهلة لإيقافهما بعد إزالة عضو عند تعذّر الاتصال بالخدمة.",
    },
    "rtc.mediaRegion": {
      label: "منطقة خدمة الوسائط",
      description: "منطقة تشغيل خدمة الوسائط باسمها في «وحدة تحكم المشرف › الحساب › مناطق البيانات». إذا تُرك الحقل فارغًا، فلن يتوفّر صوت أو فيديو في مكالمات المؤسسات التي تقيّد موقع معالجة البيانات.",
    },
    "rtc.mediaSecret": {
      label: "المفتاح السري لخدمة الوسائط",
      description: "مفتاح سري مشترك للتحقق من الطلبات بين مساحة العمل وخدمة الوسائط.",
    },
    "rtc.mediaTimeoutSeconds": {
      label: "مهلة انتظار خدمة الوسائط",
      description: "عدد الثواني التي تنتظر فيها مساحة العمل ردّ خدمة الوسائط قبل الاستعلام عن نتيجة الطلب.",
    },
    "rtc.mediaCluster": {
      label: "استخدام عُقد الوسائط في المجموعة",
      description: "ينشئ غرفًا على عُقد الوسائط النشطة في المجموعة. انتظر انتهاء المكالمات قبل التبديل بين المجموعة وعنوان خدمة واحد.",
    },
    "rtc.mediaUrl": {
      label: "عنوان خدمة الوسائط",
      description: "عنوان HTTP أو HTTPS الخاص بخدمة الوسائط الاختيارية لمساحة العمل.",
    },
    "rtc.provider": {
      label: "موفّر الوسائط",
      description: "التنفيذ المسجّل لنقل وسائط المكالمات، ويمكن الوصول إليه على عنوان خدمة الوسائط عبر بروتوكول الوسائط الخاص بمساحة العمل.",
      options: { "mediasoup": "خدمة الوسائط (mediasoup)" },
    },
    "rtc.reconnectGraceSeconds": {
      label: "مهلة إعادة الاتصال",
      description: "عدد الثواني التي يُحفظ فيها مكان الجهاز بعد انقطاع اتصاله قبل اعتباره مغادرًا للمكالمة.",
    },
    "rtc.screenSharing": {
      label: "مشاركة الشاشة في المكالمات الجديدة",
      description: "عند بدء المكالمة يستطيع الجميع (الإعداد التلقائي في Google Meet) أو المضيفون فقط مشاركة الشاشة. يمكن للمضيفين تغيير الإعداد لمكالمتهم.",
      options: { "everyone": "الجميع", "hosts": "المضيفون فقط" },
    },
    "rtc.maxCallDurationMinutes": {
      label: "الحد الأقصى لمدة الاجتماع (بالدقائق)",
      description: "الحد الزمني لمكالمة اجتماع واحدة. القيمة التلقائية 1440 دقيقة (24 ساعة) والحد الأقصى 1800 دقيقة (30 ساعة). تنتهي المكالمة تلقائيًا عند بلوغ الحد.",
    },
    "rtc.signalingBurst": {
      label: "عدد طلبات الإشارة دفعة واحدة",
      description: "عدد طلبات الإشارة التي يمكن لجهاز واحد إرسالها دفعة واحدة أثناء المكالمة. يلزم نحو 60 طلبًا للانضمام إلى مكالمة تضم 16 شخصًا.",
    },
    "rtc.signalingPerSecond": {
      label: "طلبات الإشارة في الثانية",
      description: "عدد طلبات الإشارة في الثانية التي يستطيع الجهاز مواصلة إرسالها أثناء المكالمة بعد استنفاد حصة الدفعة الواحدة.",
    },
    "rtc.turnCredentialSeconds": {
      label: "مدة صلاحية بيانات اعتماد TURN",
      description: "مدة صلاحية بيانات اعتماد TURN بالثواني عند انضمام الجهاز أو إعادة تشغيل اتصاله. توصي واجهة REST API لخوادم TURN بيوم واحد.",
    },
    "rtc.turnSecret": {
      label: "المفتاح السري لخدمة TURN",
      description: "مفتاح سري مشترك لإصدار بيانات اعتماد TURN قصيرة الأجل.",
    },
    "rtc.turnUrls": {
      label: "خوادم STUN وTURN",
      description: "عناوين اتصال الوسائط، مثل stun:stun.example.com:3478 أو turns:turn.example.com:443?transport=tcp.",
    },
    "rtc.voiceLeaseSeconds": {
      label: "مدة حجز جلسة الوكيل",
      description: "عدد الثواني التي تحتفظ فيها عملية التنفيذ بالوكيل في المكالمة دون تجديد. تجدّد الحجز 3 مرات في كل فترة. عند انتهائه تتولى عملية أخرى المهمة خلال فترة حجز وفاصل تجديد على الأكثر. يضمن حد 7 ثوانٍ إتمام الانتقال قبل انقضاء مهلة الانتظار البالغة 10 ثوانٍ.",
    },
    "rtc.meetingParticipants": {
      label: "الحد الأقصى للمشاركين في كل اجتماع",
      description: "يُحسب الشخص مرة واحدة ولو استخدم عدة أجهزة. اضبط الحد وفق سعة خدمة الوسائط.",
    },
  },
  "fa-IR": {
    "rtc.callVoiceAddresses": {
      label: "فهرست نشانی‌های سرویس صوتی تماس",
      description: "نشانی‌های IP و شبکه‌های IPv4 که سرویس رسانه می‌تواند صدای میکروفون‌های تماس را برای سرویس صوتی به آن‌ها بفرستد. هر نشانی دیگری که سرویس صوتی درخواست کند رد می‌شود و چیزی به آن فرستاده نمی‌شود.",
    },
    "rtc.callVoiceSecret": {
      label: "کلید محرمانهٔ سرویس صوتی تماس",
      description: "کلید محرمانهٔ مشترک با حداقل 32 بایت برای اعتبارسنجی درخواست‌ها و جریان‌های بین فضای کاری و سرویس صوتی تماس.",
    },
    "rtc.callVoiceUrl": {
      label: "نشانی سرویس صوتی تماس",
      description: "نشانی خصوصی سرویس صوتی اختیاری که صدای تماس را به زیرنویس و عامل تعیین‌شده می‌رساند. چون جریان حاوی گفتار افراد است از HTTPS استفاده کنید. HTTP فقط برای نشانی حلقهٔ بازگشت مجاز است.",
    },
    "rtc.grantKey": {
      label: "کلید امضای مجوز پیوستن به تماس",
      description: "کلید امضای مشترک میان نمونه‌های فضای کاری که مجوز پیوستن به تماس را صادر یا اعتبارسنجی می‌کنند.",
    },
    "rtc.joinGrantSeconds": {
      label: "مدت اعتبار مجوز پیوستن به تماس",
      description: "مدت اعتبار مجوز پیوستن به تماس از زمان صدور به ثانیه.",
    },
    "rtc.mediaLeaseSeconds": {
      label: "مدت اعتبار مجوز رسانه",
      description: "تعداد ثانیه‌هایی که سرویس بدون تمدید از سوی فضای کاری، ادامهٔ صدا و تصویر دستگاه را مجاز می‌داند. اگر سرویس در دسترس نباشد، این بیشترین زمان لازم برای قطع رسانه پس از حذف عضو است.",
    },
    "rtc.mediaRegion": {
      label: "منطقهٔ سرویس رسانه",
      description: "منطقهٔ اجرای سرویس رسانه با نام درج‌شده در «کنسول مدیریت › حساب › مناطق داده». اگر خالی بماند، سازمان‌هایی که محل پردازش داده را محدود می‌کنند در تماس‌ها صدا و تصویر نخواهند داشت.",
    },
    "rtc.mediaSecret": {
      label: "کلید محرمانهٔ سرویس رسانه",
      description: "کلید محرمانهٔ مشترک برای اعتبارسنجی درخواست‌های بین فضای کاری و سرویس رسانه.",
    },
    "rtc.mediaTimeoutSeconds": {
      label: "مهلت انتظار برای سرویس رسانه",
      description: "مدت انتظار فضای کاری برای پاسخ سرویس رسانه به ثانیه، پیش از استعلام نتیجهٔ درخواست.",
    },
    "rtc.mediaCluster": {
      label: "استفاده از گره‌های رسانهٔ خوشه",
      description: "اتاق‌ها را روی گره‌های فعال رسانهٔ خوشه ایجاد می‌کند. پیش از جابه‌جایی بین خوشه و نشانی واحد سرویس، منتظر پایان تماس‌ها بمانید.",
    },
    "rtc.mediaUrl": {
      label: "نشانی سرویس رسانه",
      description: "نشانی خصوصی HTTP یا HTTPS سرویس اختیاری رسانهٔ فضای کاری.",
    },
    "rtc.provider": {
      label: "ارائه‌دهندهٔ رسانه",
      description: "پیاده‌سازی ثبت‌شده برای انتقال رسانهٔ تماس‌ها که از طریق پروتکل رسانهٔ فضای کاری در نشانی سرویس رسانه در دسترس است.",
      options: { "mediasoup": "سرویس رسانه (mediasoup)" },
    },
    "rtc.reconnectGraceSeconds": {
      label: "مهلت اتصال دوباره",
      description: "تعداد ثانیه‌هایی که جای دستگاه پس از قطع اتصال در تماس حفظ می‌شود تا زمانی که خارج‌شده در نظر گرفته شود.",
    },
    "rtc.screenSharing": {
      label: "اشتراک‌گذاری صفحه در تماس‌های جدید",
      description: "در آغاز تماس، همه (پیش‌فرض Google Meet) یا فقط میزبانان می‌توانند صفحه را به اشتراک بگذارند. میزبانان می‌توانند این تنظیم را برای تماس خود تغییر دهند.",
      options: { "everyone": "همه", "hosts": "فقط میزبانان" },
    },
    "rtc.maxCallDurationMinutes": {
      label: "حداکثر مدت جلسه (دقیقه)",
      description: "سقف مدت هر تماس جلسه به‌طور پیش‌فرض 1440 دقیقه (24 ساعت) و حداکثر 1800 دقیقه (30 ساعت) است. با رسیدن به سقف، تماس خودکار پایان می‌یابد.",
    },
    "rtc.signalingBurst": {
      label: "تعداد درخواست‌های سیگنال‌دهی در هر نوبت",
      description: "تعداد درخواست‌های سیگنال‌دهی که هر دستگاه در تماس می‌تواند یک‌جا بفرستد. پیوستن به تماس 16 نفره حدود 60 درخواست نیاز دارد.",
    },
    "rtc.signalingPerSecond": {
      label: "درخواست‌های سیگنال‌دهی در ثانیه",
      description: "تعداد درخواست‌های سیگنال‌دهی در ثانیه که دستگاه در تماس پس از مصرف سهمیهٔ یک نوبت همچنان می‌تواند بفرستد.",
    },
    "rtc.turnCredentialSeconds": {
      label: "مدت اعتبار اطلاعات احراز هویت TURN",
      description: "مدت اعتبار اطلاعات احراز هویت TURN به ثانیه که دستگاه هنگام پیوستن یا راه‌اندازی مجدد اتصال می‌گیرد. REST API سرورهای TURN یک روز را توصیه می‌کند.",
    },
    "rtc.turnSecret": {
      label: "کلید محرمانهٔ TURN",
      description: "کلید محرمانهٔ مشترک برای صدور اطلاعات احراز هویت کوتاه‌مدت TURN.",
    },
    "rtc.turnUrls": {
      label: "سرورهای STUN و TURN",
      description: "نشانی‌های اتصال رسانه، مانند stun:stun.example.com:3478 یا turns:turn.example.com:443?transport=tcp.",
    },
    "rtc.voiceLeaseSeconds": {
      label: "مدت اجارهٔ نشست عامل",
      description: "تعداد ثانیه‌هایی که فرایند اجرایی بدون تمدید، عامل را در تماس نگه می‌دارد. در هر دوره 3 بار تمدید می‌کند. با پایان اجاره، فرایندی دیگر حداکثر در مدت یک دوره به‌علاوهٔ یک فاصلهٔ تمدید کار را به عهده می‌گیرد. سقف 7 ثانیه انتقال را پیش از پایان انتظار 10 ثانیه‌ای ممکن می‌کند.",
    },
    "rtc.meetingParticipants": {
      label: "حداکثر تعداد شرکت‌کنندگان در هر جلسه",
      description: "هر فرد حتی با چند دستگاه یک جایگاه می‌گیرد. سقف را با توجه به ظرفیت سرویس رسانه تعیین کنید.",
    },
  },
} satisfies Record<string, typeof zhCN>;
