import zhCN from "./settings.zh-CN.ts";

export default {
  "zh-CN": zhCN,
  "zh-TW": {
    "knowledge.expertise": {
      label: "依貢獻尋找同事",
      description: "只引用提問者能讀取的來源來推薦同事。員工可隱藏或恢復自己的貢獻。",
    },
    "knowledge.extractChatTopics": {
      label: "從共用 Chat 聊天室擷取主題",
      description: "在管理員已啟用擷取功能的內部聊天室中，為訊息提及的專案、客戶和主題建立索引，並附原文引用。",
    },
    "knowledge.extractMeetings": {
      label: "從會議記錄擷取決策和待辦事項",
      description: "使用設定的知識擷取模型，為會議記錄中附原文引述的資訊建立索引。關閉後會移除已擷取的資訊。",
    },
    "knowledge.ocrCredential": {
      label: "OCR 訂閱金鑰",
      description: "加密儲存的服務來源憑證。變更端點前請先清除。",
    },
    "knowledge.ocrEnabled": {
      label: "使用 OCR 為掃描頁面和圖片建立索引",
      description: "舊版遠端 OCR 開關。僅在首次選擇 OCR 模式前有效。",
    },
    "knowledge.ocrMode": {
      label: "OCR 模式",
      description: "辨識圖片和掃描頁面的文字。遠端模式會將符合條件的檔案傳送至設定的 Read API。本機模式只用這台電腦。關閉後仍可搜尋 PDF 中可選取的文字。",
      options: { "off": "關閉", "remote": "遠端", "local": "本機" },
    },
    "knowledge.ocrLocalTier": {
      label: "本機 OCR 模型",
      description: "PP-OCRv6 需要與所選模型相符的本機服務。服務無法使用時，檔案仍保留在本機。",
      options: { "tiny": "Tiny（輕量）", "small": "Small（均衡）", "medium": "Medium（高精確度）" },
    },
    "knowledge.ocrRegion": {
      label: "OCR 處理區域",
      description: "用於檢查資料落地規則的服務供應商區域。",
    },
    "knowledge.ocrUrl": {
      label: "Document Intelligence 端點",
      description: "部署管理員核准的 prebuilt-read 模型 HTTPS 來源網址。",
    },
    "knowledge.openSearchCredential": {
      label: "OpenSearch 憑證",
      description: "部署管理員可為此叢集設定密鑰。變更網址前請先清除。",
    },
    "knowledge.openSearchEnabled": {
      label: "使用 OpenSearch 搜尋關鍵字",
      description: "同步後使用部署管理員核准的叢集。叢集離線或尚未同步完成時，改由工作區資料庫處理搜尋。",
    },
    "knowledge.openSearchRegion": {
      label: "OpenSearch 處理區域",
      description: "部署管理員指定叢集區域，以檢查資料落地規則。",
    },
    "knowledge.openSearchUrl": {
      label: "OpenSearch 叢集網址",
      description: "部署管理員設定叢集來源網址。工作區會為每個組織建立獨立的索引。",
    },
    "knowledge.openSearchUser": {
      label: "OpenSearch 使用者名稱",
      description: "HTTP Basic 驗證的選填使用者名稱。留空則使用 Bearer 憑證或連線的網路身分。",
    },
    "knowledge.privateEmbeddings": {
      label: "知識嵌入僅使用私人連線",
      description: "僅將索引文字與語意搜尋查詢傳送至標示為私人的連線。",
    },
    "knowledge.privateExtraction": {
      label: "知識擷取僅使用私人連線",
      description: "僅將用於擷取知識的段落傳送至標示為私人的連線。",
    },
    "knowledge.suggestOntologyTypes": {
      label: "建議將重複出現的主題設為類型",
      description: "若審查管理員可讀取的至少三則不同共用訊息提到同一主題，就提供可編輯的本體類型草稿。",
    },
    "knowledge.uploadTextMaxMiB": {
      label: "上傳檔案文字擷取上限（MiB）",
      description: "Office 轉換、PDF 文字擷取或 OCR 可處理的上傳檔案大小上限。較大的檔案仍可按名稱搜尋。",
    },
  },
  "zh-HK": {
    "knowledge.expertise": {
      label: "按貢獻尋找同事",
      description: "只引用提問者可讀取的來源以推薦同事。員工可隱藏或還原自己的貢獻。",
    },
    "knowledge.extractChatTopics": {
      label: "從共用 Chat 聊天室擷取主題",
      description: "在管理員已啟用擷取功能的內部聊天室中，為訊息提及的項目、客戶和主題建立索引，並附原文引用。",
    },
    "knowledge.extractMeetings": {
      label: "從會議紀錄擷取決定和跟進事項",
      description: "使用已設定的知識擷取模型，為會議紀錄中附原文引用的資料建立索引。停用後會移除已擷取的資料。",
    },
    "knowledge.ocrCredential": {
      label: "OCR 訂閱密鑰",
      description: "加密儲存的服務來源憑證。變更端點前請先清除。",
    },
    "knowledge.ocrEnabled": {
      label: "使用 OCR 為掃描頁面和圖片建立索引",
      description: "舊版遠端 OCR 開關。僅在首次選擇 OCR 模式前有效。",
    },
    "knowledge.ocrMode": {
      label: "OCR 模式",
      description: "辨識圖片和掃描頁面中的文字。遠端模式會將符合條件的檔案傳送至已設定的 Read API。本機模式只用這部電腦。停用後仍可搜尋 PDF 中可選取的文字。",
      options: { "off": "停用", "remote": "遠端", "local": "本機" },
    },
    "knowledge.ocrLocalTier": {
      label: "本機 OCR 模型",
      description: "PP-OCRv6 需要與所選模型相符的本機服務。服務無法使用時，檔案仍保留在本機。",
      options: { "tiny": "Tiny（輕量）", "small": "Small（均衡）", "medium": "Medium（高精度）" },
    },
    "knowledge.ocrRegion": {
      label: "OCR 處理區域",
      description: "用於檢查資料駐留規則的服務供應商區域。",
    },
    "knowledge.ocrUrl": {
      label: "Document Intelligence 端點",
      description: "部署管理員核准的 prebuilt-read 模型 HTTPS 來源網址。",
    },
    "knowledge.openSearchCredential": {
      label: "OpenSearch 憑證",
      description: "部署管理員可為此叢集設定密鑰。變更網址前請先清除。",
    },
    "knowledge.openSearchEnabled": {
      label: "使用 OpenSearch 搜尋關鍵字",
      description: "同步後使用部署管理員核准的叢集。叢集離線或尚未完成同步時，由工作區資料庫處理搜尋。",
    },
    "knowledge.openSearchRegion": {
      label: "OpenSearch 處理區域",
      description: "部署管理員指定叢集區域，以檢查資料駐留規則。",
    },
    "knowledge.openSearchUrl": {
      label: "OpenSearch 叢集網址",
      description: "部署管理員設定叢集來源網址。工作區會為各機構建立獨立索引。",
    },
    "knowledge.openSearchUser": {
      label: "OpenSearch 用戶名稱",
      description: "HTTP Basic 驗證的選填用戶名稱。留空則使用 Bearer 憑證或連線的網絡身分。",
    },
    "knowledge.privateEmbeddings": {
      label: "知識嵌入只使用私人連線",
      description: "只將索引文字和語義搜尋查詢傳送至標示為私人的連線。",
    },
    "knowledge.privateExtraction": {
      label: "知識擷取只使用私人連線",
      description: "只將用於擷取知識的段落傳送至標示為私人的連線。",
    },
    "knowledge.suggestOntologyTypes": {
      label: "建議將重複出現的主題設為類型",
      description: "如負責審核的管理員可讀取的至少三則不同共用訊息提及同一主題，就提供可編輯的本體類型草稿。",
    },
    "knowledge.uploadTextMaxMiB": {
      label: "上載檔案文字擷取上限（MiB）",
      description: "Office 轉換、PDF 文字擷取或 OCR 可處理的上載檔案大小上限。較大的檔案仍可按名稱搜尋。",
    },
  },
  "ja-JP": {
    "knowledge.expertise": {
      label: "貢献内容から同僚を探す",
      description: "質問者が閲覧できる情報源を引用して同僚を提案します。従業員は自分の貢献内容を非表示にしたり再表示したりできます。",
    },
    "knowledge.extractChatTopics": {
      label: "Chat の共有スペースからトピックを抽出",
      description: "管理者が抽出を有効にした組織内スペースのメッセージから、プロジェクト、顧客、トピックを引用付きで索引化します。",
    },
    "knowledge.extractMeetings": {
      label: "議事録から決定事項と対応事項を抽出",
      description: "指定した知識抽出モデルで、議事録の引用を伴う情報を索引に登録します。オフにすると抽出済みの情報を削除します。",
    },
    "knowledge.ocrCredential": {
      label: "OCR サブスクリプションキー",
      description: "この接続先の認証情報は暗号化して保存します。エンドポイントを変える前に削除してください。",
    },
    "knowledge.ocrEnabled": {
      label: "スキャンしたページと画像を OCR で索引化",
      description: "旧式のリモート OCR 設定です。初めて OCR モードを選ぶまで有効です。",
    },
    "knowledge.ocrMode": {
      label: "OCR モード",
      description: "画像やスキャンしたページの文字を認識します。リモートでは対象ファイルを設定済みの Read API に送信し、ローカルではこのマシンだけを使います。オフでも PDF の選択可能な文字は検索できます。",
      options: { "off": "オフ", "remote": "リモート", "local": "ローカル" },
    },
    "knowledge.ocrLocalTier": {
      label: "ローカル OCR モデル",
      description: "PP-OCRv6 には選択したモデル用のローカルサービスが必要です。利用できない場合もファイルはこのマシンに残ります。",
      options: { "tiny": "Tiny（軽量）", "small": "Small（バランス重視）", "medium": "Medium（高精度）" },
    },
    "knowledge.ocrRegion": {
      label: "OCR 処理リージョン",
      description: "データ所在地の要件を確認するためのプロバイダのリージョンです。",
    },
    "knowledge.ocrUrl": {
      label: "Document Intelligence エンドポイント",
      description: "この環境で承認された prebuilt-read モデルの HTTPS オリジンです。",
    },
    "knowledge.openSearchCredential": {
      label: "OpenSearch 認証情報",
      description: "環境管理者が任意で設定するクラスターのシークレットです。URL 変更前に削除してください。",
    },
    "knowledge.openSearchEnabled": {
      label: "キーワード検索に OpenSearch を使用",
      description: "同期後はこの環境で承認されたクラスターを使います。オフライン時や同期が追いつくまではワークスペースのデータベースを検索します。",
    },
    "knowledge.openSearchRegion": {
      label: "OpenSearch 処理リージョン",
      description: "データ所在地の要件を確認するため、環境管理者がクラスターのリージョンを指定します。",
    },
    "knowledge.openSearchUrl": {
      label: "OpenSearch クラスター URL",
      description: "環境管理者がクラスターのオリジンを設定します。ワークスペースは組織別にインデックスを作成します。",
    },
    "knowledge.openSearchUser": {
      label: "OpenSearch ユーザー名",
      description: "HTTP Basic 認証用の任意のユーザー名です。空欄の場合は Bearer 認証情報か接続元のネットワーク ID を使います。",
    },
    "knowledge.privateEmbeddings": {
      label: "知識の埋め込みを非公開に限定",
      description: "索引のテキストとセマンティック検索のクエリは、非公開に指定された接続にのみ送信します。",
    },
    "knowledge.privateExtraction": {
      label: "知識の抽出を非公開に限定",
      description: "知識を抽出する原文は、非公開に指定された接続にのみ送信します。",
    },
    "knowledge.suggestOntologyTypes": {
      label: "頻出するトピックを型として提案",
      description: "確認する管理者が読める 3 件以上の異なる共有メッセージに登場するトピックに対して、編集可能なオントロジーの型の下書きを提案します。",
    },
    "knowledge.uploadTextMaxMiB": {
      label: "アップロード時のテキスト抽出上限（MiB）",
      description: "Office 変換、PDF 抽出、OCR で処理できるアップロードの最大サイズです。大きいファイルも名前で検索できます。",
    },
  },
  "ko-KR": {
    "knowledge.expertise": {
      label: "기여 내용으로 동료 찾기",
      description: "질문자가 읽을 수 있는 출처를 인용해 동료를 추천합니다. 직원은 자신의 기여 내용을 숨기거나 복원할 수 있습니다.",
    },
    "knowledge.extractChatTopics": {
      label: "공유 Chat 스페이스에서 주제 추출",
      description: "관리자가 추출을 켠 내부 스페이스의 메시지에서 프로젝트, 고객, 주제를 인용과 함께 색인화합니다.",
    },
    "knowledge.extractMeetings": {
      label: "회의록에서 결정 및 실행 항목 추출",
      description: "설정한 지식 추출 모델을 사용해 회의록에서 인용한 내용을 색인화합니다. 끄면 추출한 내용이 삭제됩니다.",
    },
    "knowledge.ocrCredential": {
      label: "OCR 구독 키",
      description: "서비스 주소의 암호화된 인증 정보입니다. 엔드포인트를 변경하기 전에 삭제하세요.",
    },
    "knowledge.ocrEnabled": {
      label: "OCR로 스캔 페이지 및 이미지 색인 생성",
      description: "기존 원격 OCR 설정입니다. 처음 OCR 모드를 선택할 때까지만 적용됩니다.",
    },
    "knowledge.ocrMode": {
      label: "OCR 모드",
      description: "이미지와 스캔 페이지의 텍스트를 인식합니다. 원격은 대상 파일을 설정된 Read API로 보내고 로컬은 이 기기만 사용합니다. 꺼도 PDF에서 선택 가능한 텍스트는 검색됩니다.",
      options: { "off": "사용 안 함", "remote": "원격", "local": "로컬" },
    },
    "knowledge.ocrLocalTier": {
      label: "로컬 OCR 모델",
      description: "PP-OCRv6에는 선택한 모델의 로컬 서비스가 필요합니다. 서비스를 사용할 수 없어도 파일은 이 기기에 남습니다.",
      options: { "tiny": "Tiny(경량)", "small": "Small(균형)", "medium": "Medium(고정밀)" },
    },
    "knowledge.ocrRegion": {
      label: "OCR 처리 리전",
      description: "데이터 상주 정책을 확인하는 데 사용하는 공급업체 리전입니다.",
    },
    "knowledge.ocrUrl": {
      label: "Document Intelligence 엔드포인트",
      description: "배포에서 승인된 prebuilt-read 모델의 HTTPS 원본 주소입니다.",
    },
    "knowledge.openSearchCredential": {
      label: "OpenSearch 인증 정보",
      description: "배포 관리자가 선택적으로 설정하는 클러스터 보안 비밀입니다. URL을 변경하기 전에 삭제하세요.",
    },
    "knowledge.openSearchEnabled": {
      label: "키워드 검색에 OpenSearch 사용",
      description: "동기화 후 배포에서 승인한 클러스터를 사용합니다. 오프라인이거나 동기화 중이면 워크스페이스 데이터베이스에서 검색합니다.",
    },
    "knowledge.openSearchRegion": {
      label: "OpenSearch 처리 리전",
      description: "배포 관리자가 데이터 상주 요건을 확인하기 위해 클러스터 리전을 지정합니다.",
    },
    "knowledge.openSearchUrl": {
      label: "OpenSearch 클러스터 URL",
      description: "배포 관리자가 클러스터 원본 주소를 설정합니다. 워크스페이스는 조직별로 별도 색인을 만듭니다.",
    },
    "knowledge.openSearchUser": {
      label: "OpenSearch 사용자 이름",
      description: "HTTP Basic 인증용 사용자 이름입니다(선택사항). 비워 두면 Bearer 인증 정보 또는 연결의 네트워크 ID를 사용합니다.",
    },
    "knowledge.privateEmbeddings": {
      label: "지식 임베딩에 비공개 연결만 사용",
      description: "색인 텍스트와 의미 검색 쿼리를 비공개로 표시된 연결에만 보냅니다.",
    },
    "knowledge.privateExtraction": {
      label: "지식 추출에 비공개 연결만 사용",
      description: "지식 추출용 문단을 비공개로 표시된 연결에만 보냅니다.",
    },
    "knowledge.suggestOntologyTypes": {
      label: "반복되는 주제를 유형으로 제안",
      description: "검토 관리자가 읽을 수 있는 서로 다른 공유 메시지 3개 이상에 나온 주제를 편집 가능한 온톨로지 유형 초안으로 제안합니다.",
    },
    "knowledge.uploadTextMaxMiB": {
      label: "업로드 텍스트 추출 한도(MiB)",
      description: "Office 변환, PDF 추출, OCR로 처리할 최대 업로드 크기입니다. 더 큰 파일도 이름으로 검색할 수 있습니다.",
    },
  },
  "fr-FR": {
    "knowledge.expertise": {
      label: "Trouver des collègues par leurs contributions",
      description: "Suggérer des collègues en citant des sources accessibles à la personne qui pose la question. Chacun peut masquer ou rétablir ses contributions.",
    },
    "knowledge.extractChatTopics": {
      label: "Extraire les sujets des espaces Chat partagés",
      description: "Indexer les projets, clients et sujets avec citations des messages des espaces internes où le gestionnaire autorise l’extraction.",
    },
    "knowledge.extractMeetings": {
      label: "Extraire décisions et actions des comptes rendus",
      description: "Indexer les éléments tirés des comptes rendus avec leurs citations via le modèle d’extraction choisi. La désactivation supprime ces éléments.",
    },
    "knowledge.ocrCredential": {
      label: "Clé d’abonnement OCR",
      description: "Identifiant chiffré associé à cette origine. Effacez-le avant de changer de point de terminaison.",
    },
    "knowledge.ocrEnabled": {
      label: "Indexer les pages numérisées et images par OCR",
      description: "Ancien réglage OCR à distance. Valable jusqu’au premier choix du mode OCR.",
    },
    "knowledge.ocrMode": {
      label: "Mode OCR",
      description: "Reconnaître le texte des images et pages numérisées. À distance, les fichiers admissibles sont envoyés à la Read API configurée. En local, seule cette machine est utilisée. Même désactivé, le texte sélectionnable des PDF reste consultable.",
      options: { "off": "Désactivé", "remote": "À distance", "local": "Local" },
    },
    "knowledge.ocrLocalTier": {
      label: "Modèle OCR local",
      description: "PP-OCRv6 exige un service local pour le modèle choisi. S’il est indisponible, les fichiers restent sur cette machine.",
      options: { "tiny": "Tiny (léger)", "small": "Small (équilibré)", "medium": "Medium (haute précision)" },
    },
    "knowledge.ocrRegion": {
      label: "Région de traitement OCR",
      description: "Région du fournisseur servant à contrôler la résidence des données.",
    },
    "knowledge.ocrUrl": {
      label: "Point de terminaison Document Intelligence",
      description: "Origine HTTPS du modèle prebuilt-read approuvée pour ce déploiement.",
    },
    "knowledge.openSearchCredential": {
      label: "Identifiant OpenSearch",
      description: "Secret facultatif du cluster défini par l’administrateur. Effacez-le avant de changer l’URL.",
    },
    "knowledge.openSearchEnabled": {
      label: "Utiliser OpenSearch pour la recherche par mot-clé",
      description: "Après synchronisation, utiliser le cluster approuvé pour ce déploiement. Hors connexion ou en cours de synchronisation, la base de l’espace de travail assure les recherches.",
    },
    "knowledge.openSearchRegion": {
      label: "Région de traitement OpenSearch",
      description: "L’administrateur déclare la région du cluster pour contrôler la résidence des données.",
    },
    "knowledge.openSearchUrl": {
      label: "URL du cluster OpenSearch",
      description: "L’administrateur du déploiement fixe l’origine du cluster. L’espace de travail crée un index par organisation.",
    },
    "knowledge.openSearchUser": {
      label: "Nom d’utilisateur OpenSearch",
      description: "Utilisateur facultatif pour HTTP Basic. Laissez vide pour utiliser un jeton Bearer ou l’identité réseau de la connexion.",
    },
    "knowledge.privateEmbeddings": {
      label: "Connexions privées pour les plongements de connaissances",
      description: "Envoyer le texte à indexer et les requêtes de recherche sémantique uniquement aux connexions marquées privées.",
    },
    "knowledge.privateExtraction": {
      label: "Connexions privées pour l’extraction de connaissances",
      description: "Envoyer les passages à analyser uniquement aux connexions marquées privées.",
    },
    "knowledge.suggestOntologyTypes": {
      label: "Proposer les sujets récurrents comme types",
      description: "Proposer une ébauche de type modifiable pour les sujets présents dans au moins trois messages partagés distincts accessibles à l’administrateur chargé de la révision.",
    },
    "knowledge.uploadTextMaxMiB": {
      label: "Limite d’extraction de texte par fichier importé (MiB)",
      description: "Taille maximale pour la conversion Office, l’extraction PDF ou l’OCR. Les fichiers plus volumineux restent recherchables par nom.",
    },
  },
  "de-DE": {
    "knowledge.expertise": {
      label: "Kollegen anhand ihrer Beiträge finden",
      description: "Personen anhand zitierter Quellen vorschlagen, die der Fragende lesen darf. Beschäftigte können eigene Beiträge ausblenden oder wieder einblenden.",
    },
    "knowledge.extractChatTopics": {
      label: "Themen aus gemeinsamen Chat-Bereichen extrahieren",
      description: "Projekte, Kunden und Themen mit Belegstellen aus Nachrichten interner Bereiche indexieren, deren Leitung die Extraktion aktiviert hat.",
    },
    "knowledge.extractMeetings": {
      label: "Entscheidungen und Maßnahmen aus Protokollen extrahieren",
      description: "Das gewählte Extraktionsmodell indexiert Erkenntnisse mit Belegstellen aus Protokollen. Deaktivieren entfernt diese Ergebnisse.",
    },
    "knowledge.ocrCredential": {
      label: "OCR-Abonnementschlüssel",
      description: "Verschlüsselte Zugangsdaten für diesen Dienst. Vor einem Wechsel des Endpunkts löschen.",
    },
    "knowledge.ocrEnabled": {
      label: "Scans und Bilder mit OCR indexieren",
      description: "Bisherige Remote-OCR-Option. Gilt nur bis zur ersten Auswahl eines OCR-Modus.",
    },
    "knowledge.ocrMode": {
      label: "OCR-Modus",
      description: "Text in Bildern und Scans erkennen. Remote sendet geeignete Dateien an die konfigurierte Read API, lokal wird nur dieser Rechner verwendet. Auch ohne OCR bleibt markierbarer PDF-Text durchsuchbar.",
      options: { "off": "Aus", "remote": "Remote", "local": "Lokal" },
    },
    "knowledge.ocrLocalTier": {
      label: "Lokales OCR-Modell",
      description: "PP-OCRv6 benötigt einen lokalen Dienst für das gewählte Modell. Ist er nicht verfügbar, bleiben Dateien auf diesem Rechner.",
      options: { "tiny": "Tiny (ressourcensparend)", "small": "Small (ausgewogen)", "medium": "Medium (hohe Genauigkeit)" },
    },
    "knowledge.ocrRegion": {
      label: "Region für die OCR-Verarbeitung",
      description: "Anbieterregion zur Prüfung der Vorgaben zum Datenstandort.",
    },
    "knowledge.ocrUrl": {
      label: "Document Intelligence-Endpunkt",
      description: "Für diese Installation genehmigter HTTPS-Ursprung des Modells prebuilt-read.",
    },
    "knowledge.openSearchCredential": {
      label: "OpenSearch-Zugangsdaten",
      description: "Optionales Geheimnis der Installationsverwaltung für den Cluster. Vor Änderung der URL löschen.",
    },
    "knowledge.openSearchEnabled": {
      label: "OpenSearch für die Stichwortsuche verwenden",
      description: "Nach der Synchronisierung den genehmigten Cluster nutzen. Ist er offline oder noch nicht aktuell, übernimmt die Datenbank des Arbeitsbereichs die Suche.",
    },
    "knowledge.openSearchRegion": {
      label: "OpenSearch-Verarbeitungsregion",
      description: "Die Installationsverwaltung gibt die Clusterregion zur Prüfung des Datenstandorts an.",
    },
    "knowledge.openSearchUrl": {
      label: "URL des OpenSearch-Clusters",
      description: "Die Installationsverwaltung legt den Cluster-Ursprung fest. Der Arbeitsbereich erstellt je Organisation einen eigenen Index.",
    },
    "knowledge.openSearchUser": {
      label: "OpenSearch-Benutzername",
      description: "Optionaler Benutzer für HTTP Basic. Leer lassen für Bearer-Anmeldedaten oder die Netzwerkidentität der Verbindung.",
    },
    "knowledge.privateEmbeddings": {
      label: "Nur private Verbindungen für Wissenseinbettungen",
      description: "Indextext und semantische Suchanfragen nur an als privat markierte Verbindungen senden.",
    },
    "knowledge.privateExtraction": {
      label: "Nur private Verbindungen zur Wissensextraktion",
      description: "Textpassagen zur Wissensextraktion nur an als privat markierte Verbindungen senden.",
    },
    "knowledge.suggestOntologyTypes": {
      label: "Wiederkehrende Themen als Typen vorschlagen",
      description: "Bearbeitbare Ontologie-Entwürfe für Themen vorschlagen, die in mindestens drei verschiedenen geteilten Nachrichten stehen, die der prüfende Administrator lesen darf.",
    },
    "knowledge.uploadTextMaxMiB": {
      label: "Größenlimit für Textextraktion beim Hochladen (MiB)",
      description: "Maximale Uploadgröße für Office-Konvertierung, PDF-Extraktion oder OCR. Größere Dateien bleiben nach Namen auffindbar.",
    },
  },
  "es-ES": {
    "knowledge.expertise": {
      label: "Buscar colegas por sus contribuciones",
      description: "Sugerir colegas citando fuentes que pueda leer quien pregunta. Cada empleado puede ocultar o restaurar sus contribuciones.",
    },
    "knowledge.extractChatTopics": {
      label: "Extraer temas de espacios compartidos de Chat",
      description: "Indexar proyectos, clientes y temas con citas de mensajes de espacios internos cuyo responsable active la extracción.",
    },
    "knowledge.extractMeetings": {
      label: "Extraer decisiones y acciones de las actas",
      description: "Usar el modelo de extracción configurado para indexar observaciones con citas del acta. Al desactivarlo, se eliminan esas observaciones.",
    },
    "knowledge.ocrCredential": {
      label: "Clave de suscripción de OCR",
      description: "Credencial cifrada para este origen. Bórrala antes de cambiar el punto de conexión.",
    },
    "knowledge.ocrEnabled": {
      label: "Indexar páginas escaneadas e imágenes con OCR",
      description: "Ajuste anterior de OCR remoto. Solo se aplica hasta elegir un modo de OCR por primera vez.",
    },
    "knowledge.ocrMode": {
      label: "Modo de OCR",
      description: "Reconoce texto en imágenes y páginas escaneadas. El modo remoto envía archivos aptos a la Read API configurada. El local usa solo este equipo. Al desactivar OCR se conserva el texto seleccionable del PDF.",
      options: { "off": "Desactivado", "remote": "Remoto", "local": "Local" },
    },
    "knowledge.ocrLocalTier": {
      label: "Modelo de OCR local",
      description: "PP-OCRv6 requiere un servicio local para el modelo elegido. Si no está disponible, los archivos permanecen en este equipo.",
      options: { "tiny": "Tiny (ligero)", "small": "Small (equilibrado)", "medium": "Medium (alta precisión)" },
    },
    "knowledge.ocrRegion": {
      label: "Región de procesamiento de OCR",
      description: "Región del proveedor usada para verificar la residencia de los datos.",
    },
    "knowledge.ocrUrl": {
      label: "Punto de conexión de Document Intelligence",
      description: "Origen HTTPS del modelo prebuilt-read aprobado para este despliegue.",
    },
    "knowledge.openSearchCredential": {
      label: "Credencial de OpenSearch",
      description: "Secreto opcional del clúster que define el administrador. Bórralo antes de cambiar la URL.",
    },
    "knowledge.openSearchEnabled": {
      label: "Usar OpenSearch para buscar por palabras clave",
      description: "Usar el clúster aprobado tras la sincronización. Si está sin conexión o aún se sincroniza, se busca en la base de datos del espacio de trabajo.",
    },
    "knowledge.openSearchRegion": {
      label: "Región de procesamiento de OpenSearch",
      description: "El administrador declara la región del clúster para comprobar la residencia de datos.",
    },
    "knowledge.openSearchUrl": {
      label: "URL del clúster de OpenSearch",
      description: "El administrador del despliegue define el origen del clúster. El espacio de trabajo crea un índice por organización.",
    },
    "knowledge.openSearchUser": {
      label: "Nombre de usuario de OpenSearch",
      description: "Usuario opcional para HTTP Basic. Deja en blanco para usar una credencial Bearer o la identidad de red de la conexión.",
    },
    "knowledge.privateEmbeddings": {
      label: "Conexiones privadas para vectores de conocimiento",
      description: "Enviar el texto del índice y las consultas de búsqueda semántica solo a conexiones marcadas como privadas.",
    },
    "knowledge.privateExtraction": {
      label: "Conexiones privadas para extraer conocimiento",
      description: "Enviar los fragmentos para extraer conocimiento solo a conexiones marcadas como privadas.",
    },
    "knowledge.suggestOntologyTypes": {
      label: "Sugerir temas recurrentes como tipos",
      description: "Proponer borradores editables de la ontología para temas de al menos tres mensajes compartidos distintos que pueda leer el administrador que revisa.",
    },
    "knowledge.uploadTextMaxMiB": {
      label: "Límite de extracción de texto al subir archivos (MiB)",
      description: "Tamaño máximo para conversión de Office, extracción de PDF u OCR. Los archivos mayores se pueden buscar por nombre.",
    },
  },
  "ca-ES": {
    "knowledge.expertise": {
      label: "Cerca companys per les seves aportacions",
      description: "Suggereix companys citant fonts que pugui llegir qui pregunta. Cadascú pot amagar o restaurar les seves aportacions.",
    },
    "knowledge.extractChatTopics": {
      label: "Extreu temes d’espais compartits de Chat",
      description: "Indexa projectes, clients i temes amb cites de missatges d’espais interns on el responsable activi l’extracció.",
    },
    "knowledge.extractMeetings": {
      label: "Extreu decisions i accions de les actes",
      description: "Utilitza el model d’extracció configurat per indexar observacions amb cites de l’acta. En desactivar-ho se suprimeixen les observacions.",
    },
    "knowledge.ocrCredential": {
      label: "Clau de subscripció d’OCR",
      description: "Credencial xifrada per a aquest origen. Esborra-la abans de canviar el punt de connexió.",
    },
    "knowledge.ocrEnabled": {
      label: "Indexa pàgines escanejades i imatges amb OCR",
      description: "Opció antiga d’OCR remot. Només s’aplica fins a triar un mode d’OCR per primer cop.",
    },
    "knowledge.ocrMode": {
      label: "Mode d’OCR",
      description: "Reconeix text en imatges i pàgines escanejades. El mode remot envia els fitxers aptes a la Read API configurada. El local només utilitza aquest equip. En desactivar l’OCR es conserva el text seleccionable del PDF.",
      options: { "off": "Desactivat", "remote": "Remot", "local": "Local" },
    },
    "knowledge.ocrLocalTier": {
      label: "Model d’OCR local",
      description: "PP-OCRv6 requereix un servei local per al model triat. Si no està disponible, els fitxers es queden en aquest equip.",
      options: { "tiny": "Tiny (lleuger)", "small": "Small (equilibrat)", "medium": "Medium (alta precisió)" },
    },
    "knowledge.ocrRegion": {
      label: "Regió de processament d’OCR",
      description: "Regió del proveïdor emprada per comprovar la residència de les dades.",
    },
    "knowledge.ocrUrl": {
      label: "Punt de connexió de Document Intelligence",
      description: "Origen HTTPS del model prebuilt-read aprovat per a aquest desplegament.",
    },
    "knowledge.openSearchCredential": {
      label: "Credencial d’OpenSearch",
      description: "Secret opcional del clúster definit per l’administrador. Esborra’l abans de canviar l’URL.",
    },
    "knowledge.openSearchEnabled": {
      label: "Utilitza OpenSearch per cercar per paraula clau",
      description: "Utilitza el clúster aprovat un cop sincronitzat. Si està fora de línia o encara se sincronitza, se cerca a la base de dades de l’espai de treball.",
    },
    "knowledge.openSearchRegion": {
      label: "Regió de processament d’OpenSearch",
      description: "L’administrador declara la regió del clúster per comprovar la residència de les dades.",
    },
    "knowledge.openSearchUrl": {
      label: "URL del clúster d’OpenSearch",
      description: "L’administrador del desplegament fixa l’origen del clúster. L’espai de treball crea un índex per organització.",
    },
    "knowledge.openSearchUser": {
      label: "Nom d’usuari d’OpenSearch",
      description: "Usuari opcional per a HTTP Basic. Deixa’l en blanc per usar una credencial Bearer o la identitat de xarxa de la connexió.",
    },
    "knowledge.privateEmbeddings": {
      label: "Connexions privades per als vectors de coneixement",
      description: "Envia el text de l’índex i les consultes de cerca semàntica només a connexions marcades com a privades.",
    },
    "knowledge.privateExtraction": {
      label: "Connexions privades per extreure coneixement",
      description: "Envia els fragments per extreure coneixement només a connexions marcades com a privades.",
    },
    "knowledge.suggestOntologyTypes": {
      label: "Suggereix temes recurrents com a tipus",
      description: "Proposa esborranys editables de l’ontologia per a temes d’almenys tres missatges compartits diferents que l’administrador revisor pugui llegir.",
    },
    "knowledge.uploadTextMaxMiB": {
      label: "Límit d’extracció de text en pujar fitxers (MiB)",
      description: "Mida màxima per a la conversió d’Office, l’extracció de PDF o l’OCR. Els fitxers més grans es poden cercar pel nom.",
    },
  },
  "it-IT": {
    "knowledge.expertise": {
      label: "Trova colleghi in base ai contributi",
      description: "Suggerisci colleghi citando fonti accessibili a chi chiede. Ogni dipendente può nascondere o ripristinare i propri contributi.",
    },
    "knowledge.extractChatTopics": {
      label: "Estrai temi dagli spazi Chat condivisi",
      description: "Indicizza progetti, clienti e temi con citazioni dei messaggi degli spazi interni in cui il gestore abilita l’estrazione.",
    },
    "knowledge.extractMeetings": {
      label: "Estrai decisioni e azioni dai verbali",
      description: "Usa il modello di estrazione configurato per indicizzare osservazioni con citazioni dai verbali. Disattivando l’opzione si eliminano le osservazioni.",
    },
    "knowledge.ocrCredential": {
      label: "Chiave di sottoscrizione OCR",
      description: "Credenziale cifrata per questa origine. Rimuovila prima di cambiare endpoint.",
    },
    "knowledge.ocrEnabled": {
      label: "Indicizza scansioni e immagini con OCR",
      description: "Vecchia opzione OCR remota. Vale solo fino alla prima scelta della modalità OCR.",
    },
    "knowledge.ocrMode": {
      label: "Modalità OCR",
      description: "Riconosci testo nelle immagini e nelle scansioni. La modalità remota invia i file idonei alla Read API configurata. Quella locale usa solo questa macchina. Anche senza OCR resta il testo selezionabile dei PDF.",
      options: { "off": "Disattivata", "remote": "Remota", "local": "Locale" },
    },
    "knowledge.ocrLocalTier": {
      label: "Modello OCR locale",
      description: "PP-OCRv6 richiede un servizio locale per il modello scelto. Se non è disponibile, i file restano su questa macchina.",
      options: { "tiny": "Tiny (leggero)", "small": "Small (bilanciato)", "medium": "Medium (alta precisione)" },
    },
    "knowledge.ocrRegion": {
      label: "Regione di elaborazione OCR",
      description: "Regione del fornitore per i controlli sulla residenza dei dati.",
    },
    "knowledge.ocrUrl": {
      label: "Endpoint di Document Intelligence",
      description: "Origine HTTPS del modello prebuilt-read approvata per questa installazione.",
    },
    "knowledge.openSearchCredential": {
      label: "Credenziale OpenSearch",
      description: "Segreto facoltativo del cluster impostato dall’amministratore. Rimuovilo prima di cambiare URL.",
    },
    "knowledge.openSearchEnabled": {
      label: "Usa OpenSearch per le ricerche per parola chiave",
      description: "Usa il cluster approvato dopo la sincronizzazione. Se è offline o in aggiornamento, le ricerche usano il database dello spazio di lavoro.",
    },
    "knowledge.openSearchRegion": {
      label: "Regione di elaborazione OpenSearch",
      description: "L’amministratore indica la regione del cluster per i controlli sulla residenza dei dati.",
    },
    "knowledge.openSearchUrl": {
      label: "URL del cluster OpenSearch",
      description: "L’amministratore dell’installazione imposta l’origine del cluster. Lo spazio di lavoro crea un indice per organizzazione.",
    },
    "knowledge.openSearchUser": {
      label: "Nome utente OpenSearch",
      description: "Utente facoltativo per HTTP Basic. Lascia vuoto per usare una credenziale Bearer o l’identità di rete della connessione.",
    },
    "knowledge.privateEmbeddings": {
      label: "Connessioni private per gli embedding di conoscenza",
      description: "Invia il testo dell’indice e le ricerche semantiche solo a connessioni contrassegnate come private.",
    },
    "knowledge.privateExtraction": {
      label: "Connessioni private per l’estrazione di conoscenze",
      description: "Invia i brani per l’estrazione solo a connessioni contrassegnate come private.",
    },
    "knowledge.suggestOntologyTypes": {
      label: "Suggerisci temi ricorrenti come tipi",
      description: "Proponi bozze modificabili dell’ontologia per temi presenti in almeno tre messaggi condivisi distinti leggibili dall’amministratore che li esamina.",
    },
    "knowledge.uploadTextMaxMiB": {
      label: "Limite di estrazione testo al caricamento (MiB)",
      description: "Dimensione massima per conversione Office, estrazione PDF o OCR. I file più grandi restano ricercabili per nome.",
    },
  },
  "pt-BR": {
    "knowledge.expertise": {
      label: "Encontrar colegas pelas contribuições",
      description: "Sugerir colegas citando fontes acessíveis a quem pergunta. Cada funcionário pode ocultar ou restaurar suas contribuições.",
    },
    "knowledge.extractChatTopics": {
      label: "Extrair temas de espaços compartilhados do Chat",
      description: "Indexar projetos, clientes e temas com citações de mensagens em espaços internos onde o responsável ativou a extração.",
    },
    "knowledge.extractMeetings": {
      label: "Extrair decisões e ações das atas",
      description: "Usar o modelo de extração configurado para indexar observações com citações das atas. Desativar remove essas observações.",
    },
    "knowledge.ocrCredential": {
      label: "Chave de assinatura de OCR",
      description: "Credencial criptografada para esta origem. Remova-a antes de alterar o endpoint.",
    },
    "knowledge.ocrEnabled": {
      label: "Indexar páginas digitalizadas e imagens com OCR",
      description: "Opção antiga de OCR remoto. Vale só até a primeira escolha do modo de OCR.",
    },
    "knowledge.ocrMode": {
      label: "Modo de OCR",
      description: "Reconhece texto em imagens e páginas digitalizadas. O modo remoto envia arquivos aptos à Read API configurada. O local usa só esta máquina. Com OCR desativado, o texto selecionável do PDF é preservado.",
      options: { "off": "Desativado", "remote": "Remoto", "local": "Local" },
    },
    "knowledge.ocrLocalTier": {
      label: "Modelo de OCR local",
      description: "O PP-OCRv6 exige um serviço local para o modelo escolhido. Se estiver indisponível, os arquivos ficam nesta máquina.",
      options: { "tiny": "Tiny (leve)", "small": "Small (equilibrado)", "medium": "Medium (alta precisão)" },
    },
    "knowledge.ocrRegion": {
      label: "Região de processamento de OCR",
      description: "Região do provedor para verificar a residência dos dados.",
    },
    "knowledge.ocrUrl": {
      label: "Endpoint do Document Intelligence",
      description: "Origem HTTPS do modelo prebuilt-read aprovada para esta implantação.",
    },
    "knowledge.openSearchCredential": {
      label: "Credencial do OpenSearch",
      description: "Segredo opcional do cluster definido pelo administrador. Remova-o antes de alterar a URL.",
    },
    "knowledge.openSearchEnabled": {
      label: "Usar OpenSearch para pesquisar por palavra-chave",
      description: "Usar o cluster aprovado após a sincronização. Se estiver off-line ou sincronizando, o banco de dados do espaço de trabalho atende às pesquisas.",
    },
    "knowledge.openSearchRegion": {
      label: "Região de processamento do OpenSearch",
      description: "O administrador informa a região do cluster para verificar a residência dos dados.",
    },
    "knowledge.openSearchUrl": {
      label: "URL do cluster OpenSearch",
      description: "O administrador da implantação define a origem do cluster. O espaço de trabalho cria um índice por organização.",
    },
    "knowledge.openSearchUser": {
      label: "Nome de usuário do OpenSearch",
      description: "Usuário opcional para HTTP Basic. Deixe em branco para usar uma credencial Bearer ou a identidade de rede da conexão.",
    },
    "knowledge.privateEmbeddings": {
      label: "Conexões privadas para vetores de conhecimento",
      description: "Enviar o texto do índice e as consultas de pesquisa semântica apenas a conexões marcadas como privadas.",
    },
    "knowledge.privateExtraction": {
      label: "Conexões privadas para extração de conhecimento",
      description: "Enviar trechos para extração de conhecimento apenas a conexões marcadas como privadas.",
    },
    "knowledge.suggestOntologyTypes": {
      label: "Sugerir temas recorrentes como tipos",
      description: "Propor rascunhos editáveis da ontologia para temas de pelo menos três mensagens compartilhadas distintas que o administrador revisor possa ler.",
    },
    "knowledge.uploadTextMaxMiB": {
      label: "Limite de extração de texto no envio (MiB)",
      description: "Tamanho máximo para conversão do Office, extração de PDF ou OCR. Arquivos maiores continuam pesquisáveis pelo nome.",
    },
  },
  "ru-RU": {
    "knowledge.expertise": {
      label: "Искать коллег по их вкладу",
      description: "Предлагать коллег со ссылками на источники, доступные автору вопроса. Сотрудники могут скрывать и возвращать свои материалы.",
    },
    "knowledge.extractChatTopics": {
      label: "Извлекать темы общих пространств Chat",
      description: "Индексировать проекты, клиентов и темы с цитатами из сообщений внутренних пространств, где руководитель включил извлечение.",
    },
    "knowledge.extractMeetings": {
      label: "Извлекать решения и задачи из протоколов встреч",
      description: "Выбранная модель индексирует сведения с цитатами из протоколов встреч. При отключении извлечённые сведения удаляются.",
    },
    "knowledge.ocrCredential": {
      label: "Ключ подписки OCR",
      description: "Зашифрованные данные доступа к этому адресу. Удалите их перед сменой конечной точки.",
    },
    "knowledge.ocrEnabled": {
      label: "Индексировать сканы и изображения с помощью OCR",
      description: "Прежний переключатель удалённого OCR. Действует до первого выбора режима OCR.",
    },
    "knowledge.ocrMode": {
      label: "Режим OCR",
      description: "Распознаёт текст на изображениях и сканах. Удалённый режим отправляет подходящие файлы в настроенный Read API, локальный использует только этот компьютер. При отключении доступен выделяемый текст PDF.",
      options: { "off": "Отключено", "remote": "Удалённый", "local": "Локальный" },
    },
    "knowledge.ocrLocalTier": {
      label: "Локальная модель OCR",
      description: "Для PP-OCRv6 нужна локальная служба выбранной модели. Если она недоступна, файлы остаются на этом компьютере.",
      options: { "tiny": "Tiny (лёгкая)", "small": "Small (сбалансированная)", "medium": "Medium (точная)" },
    },
    "knowledge.ocrRegion": {
      label: "Регион обработки OCR",
      description: "Регион провайдера для проверки правил размещения данных.",
    },
    "knowledge.ocrUrl": {
      label: "Конечная точка Document Intelligence",
      description: "Разрешённый для этой установки источник HTTPS модели prebuilt-read.",
    },
    "knowledge.openSearchCredential": {
      label: "Данные доступа OpenSearch",
      description: "Необязательный секрет кластера, заданный администратором. Удалите его перед сменой URL.",
    },
    "knowledge.openSearchEnabled": {
      label: "Искать по ключевым словам через OpenSearch",
      description: "После синхронизации используется одобренный кластер. Пока он отключён или обновляется, поиск выполняет база рабочего пространства.",
    },
    "knowledge.openSearchRegion": {
      label: "Регион обработки OpenSearch",
      description: "Администратор указывает регион кластера для проверки правил размещения данных.",
    },
    "knowledge.openSearchUrl": {
      label: "URL кластера OpenSearch",
      description: "Администратор установки указывает базовый адрес кластера. Для каждой организации создаётся отдельный индекс.",
    },
    "knowledge.openSearchUser": {
      label: "Имя пользователя OpenSearch",
      description: "Необязательное имя для HTTP Basic. Оставьте пустым для токена Bearer или сетевой идентификации подключения.",
    },
    "knowledge.privateEmbeddings": {
      label: "Только частные подключения для векторов знаний",
      description: "Отправлять текст индекса и запросы семантического поиска только через подключения с пометкой «Частное».",
    },
    "knowledge.privateExtraction": {
      label: "Только частные подключения для извлечения знаний",
      description: "Отправлять отрывки для извлечения знаний только через подключения с пометкой «Частное».",
    },
    "knowledge.suggestOntologyTypes": {
      label: "Предлагать частые темы как типы",
      description: "Предлагать редактируемый черновик типа для тем как минимум из трёх разных общих сообщений, доступных проверяющему администратору.",
    },
    "knowledge.uploadTextMaxMiB": {
      label: "Лимит извлечения текста при загрузке (MiB)",
      description: "Размер загружаемого файла для преобразования Office, извлечения из PDF или OCR. Более крупные файлы можно найти по имени.",
    },
  },
  "pl-PL": {
    "knowledge.expertise": {
      label: "Znajdź współpracowników na podstawie ich wkładu",
      description: "Proponuj osoby na podstawie cytowanych źródeł dostępnych dla pytającego. Pracownicy mogą ukrywać i przywracać swój wkład.",
    },
    "knowledge.extractChatTopics": {
      label: "Wyodrębniaj tematy z udostępnionych przestrzeni Chat",
      description: "Indeksuj projekty, klientów i tematy z cytatami z wiadomości w przestrzeniach wewnętrznych, w których zarządzający włączył ekstrakcję.",
    },
    "knowledge.extractMeetings": {
      label: "Wyodrębniaj decyzje i działania z protokołów spotkań",
      description: "Indeksuj ustalenia z cytatami z protokołów przy użyciu wybranego modelu ekstrakcji. Wyłączenie usuwa te ustalenia.",
    },
    "knowledge.ocrCredential": {
      label: "Klucz subskrypcji OCR",
      description: "Zaszyfrowane dane dostępu dla tego źródła. Usuń je przed zmianą punktu końcowego.",
    },
    "knowledge.ocrEnabled": {
      label: "Indeksuj skany i obrazy za pomocą OCR",
      description: "Dawny przełącznik zdalnego OCR. Działa do pierwszego wyboru trybu OCR.",
    },
    "knowledge.ocrMode": {
      label: "Tryb OCR",
      description: "Rozpoznaje tekst na obrazach i skanach. Tryb zdalny wysyła odpowiednie pliki do skonfigurowanego Read API, lokalny korzysta tylko z tego komputera. Po wyłączeniu pozostaje zaznaczalny tekst PDF.",
      options: { "off": "Wyłączony", "remote": "Zdalny", "local": "Lokalny" },
    },
    "knowledge.ocrLocalTier": {
      label: "Lokalny model OCR",
      description: "PP-OCRv6 wymaga lokalnej usługi dla wybranego modelu. Jeśli jest niedostępna, pliki zostają na tym komputerze.",
      options: { "tiny": "Tiny (lekki)", "small": "Small (zrównoważony)", "medium": "Medium (wysoka dokładność)" },
    },
    "knowledge.ocrRegion": {
      label: "Region przetwarzania OCR",
      description: "Region dostawcy do weryfikacji miejsca przechowywania danych.",
    },
    "knowledge.ocrUrl": {
      label: "Punkt końcowy Document Intelligence",
      description: "Zatwierdzony dla tego wdrożenia adres źródłowy HTTPS modelu prebuilt-read.",
    },
    "knowledge.openSearchCredential": {
      label: "Dane dostępowe OpenSearch",
      description: "Opcjonalny sekret klastra ustawiany przez administratora. Usuń go przed zmianą adresu URL.",
    },
    "knowledge.openSearchEnabled": {
      label: "Szukaj słów kluczowych przez OpenSearch",
      description: "Po synchronizacji użyj zatwierdzonego klastra. Gdy jest niedostępny lub nadrabia zmiany, wyszukiwanie obsługuje baza obszaru roboczego.",
    },
    "knowledge.openSearchRegion": {
      label: "Region przetwarzania OpenSearch",
      description: "Administrator wdrożenia podaje region klastra do weryfikacji lokalizacji danych.",
    },
    "knowledge.openSearchUrl": {
      label: "URL klastra OpenSearch",
      description: "Administrator wdrożenia ustawia adres źródłowy klastra. Obszar roboczy tworzy osobny indeks dla każdej organizacji.",
    },
    "knowledge.openSearchUser": {
      label: "Nazwa użytkownika OpenSearch",
      description: "Opcjonalny użytkownik HTTP Basic. Pozostaw puste, aby użyć tokenu Bearer lub tożsamości sieciowej połączenia.",
    },
    "knowledge.privateEmbeddings": {
      label: "Prywatne połączenia dla osadzeń wiedzy",
      description: "Wysyłaj tekst indeksu i zapytania semantyczne tylko do połączeń oznaczonych jako prywatne.",
    },
    "knowledge.privateExtraction": {
      label: "Prywatne połączenia do wydobywania wiedzy",
      description: "Wysyłaj fragmenty do wydobywania wiedzy tylko do połączeń oznaczonych jako prywatne.",
    },
    "knowledge.suggestOntologyTypes": {
      label: "Proponuj powtarzające się tematy jako typy",
      description: "Proponuj edytowalne szkice typów dla tematów z co najmniej trzech różnych udostępnionych wiadomości dostępnych administratorowi prowadzącemu przegląd.",
    },
    "knowledge.uploadTextMaxMiB": {
      label: "Limit wyodrębniania tekstu przy przesyłaniu (MiB)",
      description: "Maksymalny rozmiar pliku do konwersji Office, ekstrakcji z PDF lub OCR. Większe pliki można znaleźć po nazwie.",
    },
  },
  "sk-SK": {
    "knowledge.expertise": {
      label: "Hľadať kolegov podľa ich príspevkov",
      description: "Navrhovať kolegov podľa citovaných zdrojov dostupných osobe, ktorá sa pýta. Zamestnanci môžu svoje príspevky skryť aj obnoviť.",
    },
    "knowledge.extractChatTopics": {
      label: "Získať témy zo zdieľaných priestorov Chat",
      description: "Indexovať projekty, zákazníkov a témy s citáciami zo správ v interných priestoroch, kde správca povolil extrakciu.",
    },
    "knowledge.extractMeetings": {
      label: "Získať rozhodnutia a úlohy zo zápisníc",
      description: "Zvolený model extrakcie indexuje zistenia s citáciami zo zápisníc. Vypnutím sa tieto zistenia odstránia.",
    },
    "knowledge.ocrCredential": {
      label: "Kľúč predplatného OCR",
      description: "Šifrované poverenie pre tento zdroj služby. Pred zmenou koncového bodu ho odstráňte.",
    },
    "knowledge.ocrEnabled": {
      label: "Indexovať skeny a obrázky pomocou OCR",
      description: "Pôvodný prepínač vzdialeného OCR. Platí len do prvého výberu režimu OCR.",
    },
    "knowledge.ocrMode": {
      label: "Režim OCR",
      description: "Rozpoznať text v obrázkoch a skenoch. Vzdialený režim odošle vhodné súbory do nastavenej služby Read API. Lokálny použije len tento počítač. Po vypnutí zostane vyberateľný text PDF.",
      options: { "off": "Vypnuté", "remote": "Vzdialený", "local": "Lokálny" },
    },
    "knowledge.ocrLocalTier": {
      label: "Lokálny model OCR",
      description: "PP-OCRv6 vyžaduje lokálnu službu zvoleného modelu. Ak nie je dostupná, súbory zostanú v tomto počítači.",
      options: { "tiny": "Tiny (nenáročný)", "small": "Small (vyvážený)", "medium": "Medium (vysoká presnosť)" },
    },
    "knowledge.ocrRegion": {
      label: "Región spracovania OCR",
      description: "Región poskytovateľa na kontrolu umiestnenia údajov.",
    },
    "knowledge.ocrUrl": {
      label: "Koncový bod Document Intelligence",
      description: "Zdroj HTTPS modelu prebuilt-read schválený pre toto nasadenie.",
    },
    "knowledge.openSearchCredential": {
      label: "Poverenie OpenSearch",
      description: "Voliteľný tajný údaj klastra nastavený správcom. Pred zmenou URL ho odstráňte.",
    },
    "knowledge.openSearchEnabled": {
      label: "Hľadať podľa kľúčových slov cez OpenSearch",
      description: "Po synchronizácii použiť schválený klaster. Ak je offline alebo sa ešte synchronizuje, hľadá sa v databáze pracovného priestoru.",
    },
    "knowledge.openSearchRegion": {
      label: "Región spracovania OpenSearch",
      description: "Správca nasadenia určí región klastra na kontrolu umiestnenia údajov.",
    },
    "knowledge.openSearchUrl": {
      label: "URL klastra OpenSearch",
      description: "Správca nasadenia nastaví zdrojovú adresu klastra. Pracovný priestor vytvorí samostatný index pre každú organizáciu.",
    },
    "knowledge.openSearchUser": {
      label: "Používateľské meno OpenSearch",
      description: "Voliteľný používateľ pre HTTP Basic. Prázdne pole použije token Bearer alebo sieťovú identitu pripojenia.",
    },
    "knowledge.privateEmbeddings": {
      label: "Súkromné pripojenia pre vektory znalostí",
      description: "Text indexu a sémantické dopyty odosielať len cez pripojenia označené ako súkromné.",
    },
    "knowledge.privateExtraction": {
      label: "Súkromné pripojenia na extrakciu znalostí",
      description: "Úryvky na extrakciu znalostí odosielať len cez pripojenia označené ako súkromné.",
    },
    "knowledge.suggestOntologyTypes": {
      label: "Navrhovať časté témy ako typy",
      description: "Ponúknuť upraviteľný návrh typu pre témy aspoň z troch rôznych zdieľaných správ, ktoré môže posudzujúci správca čítať.",
    },
    "knowledge.uploadTextMaxMiB": {
      label: "Limit extrakcie textu pri nahrávaní (MiB)",
      description: "Maximálna veľkosť súboru na konverziu Office, extrakciu PDF alebo OCR. Väčšie súbory možno nájsť podľa názvu.",
    },
  },
  "id-ID": {
    "knowledge.expertise": {
      label: "Cari rekan berdasarkan kontribusi",
      description: "Sarankan rekan dengan mengutip sumber yang boleh dibaca penanya. Karyawan dapat menyembunyikan atau memulihkan kontribusinya.",
    },
    "knowledge.extractChatTopics": {
      label: "Ekstrak topik dari ruang Chat bersama",
      description: "Indeks proyek, pelanggan, dan topik beserta kutipan pesan di ruang internal yang pengelolanya mengaktifkan ekstraksi.",
    },
    "knowledge.extractMeetings": {
      label: "Ekstrak keputusan dan tindakan dari notulen",
      description: "Gunakan model ekstraksi yang diatur untuk mengindeks temuan beserta kutipan dari notulen. Menonaktifkan akan menghapus temuan itu.",
    },
    "knowledge.ocrCredential": {
      label: "Kunci langganan OCR",
      description: "Kredensial terenkripsi untuk asal layanan ini. Hapus sebelum mengganti endpoint.",
    },
    "knowledge.ocrEnabled": {
      label: "Indeks halaman pindaian dan gambar dengan OCR",
      description: "Setelan lama OCR jarak jauh. Berlaku sampai mode OCR dipilih pertama kali.",
    },
    "knowledge.ocrMode": {
      label: "Mode OCR",
      description: "Kenali teks pada gambar dan halaman pindaian. Mode jarak jauh mengirim file yang memenuhi syarat ke Read API yang diatur. Mode lokal hanya memakai mesin ini. Saat nonaktif, teks PDF yang dapat dipilih tetap tersedia.",
      options: { "off": "Nonaktif", "remote": "Jarak jauh", "local": "Lokal" },
    },
    "knowledge.ocrLocalTier": {
      label: "Model OCR lokal",
      description: "PP-OCRv6 memerlukan layanan lokal untuk model terpilih. Jika tidak tersedia, file tetap di mesin ini.",
      options: { "tiny": "Tiny (ringan)", "small": "Small (seimbang)", "medium": "Medium (akurasi tinggi)" },
    },
    "knowledge.ocrRegion": {
      label: "Wilayah pemrosesan OCR",
      description: "Wilayah penyedia untuk memeriksa residensi data.",
    },
    "knowledge.ocrUrl": {
      label: "Endpoint Document Intelligence",
      description: "Origin HTTPS model prebuilt-read yang disetujui untuk penerapan ini.",
    },
    "knowledge.openSearchCredential": {
      label: "Kredensial OpenSearch",
      description: "Rahasia klaster opsional yang diatur admin penerapan. Hapus sebelum mengubah URL.",
    },
    "knowledge.openSearchEnabled": {
      label: "Gunakan OpenSearch untuk pencarian kata kunci",
      description: "Gunakan klaster yang disetujui setelah sinkronisasi. Jika offline atau masih disinkronkan, pencarian memakai basis data ruang kerja.",
    },
    "knowledge.openSearchRegion": {
      label: "Wilayah pemrosesan OpenSearch",
      description: "Admin penerapan menentukan wilayah klaster untuk pemeriksaan residensi data.",
    },
    "knowledge.openSearchUrl": {
      label: "URL klaster OpenSearch",
      description: "Admin penerapan mengatur asal klaster. Ruang kerja membuat indeks tersendiri untuk tiap organisasi.",
    },
    "knowledge.openSearchUser": {
      label: "Nama pengguna OpenSearch",
      description: "Pengguna opsional untuk HTTP Basic. Kosongkan untuk memakai kredensial Bearer atau identitas jaringan koneksi.",
    },
    "knowledge.privateEmbeddings": {
      label: "Koneksi privat untuk penyematan pengetahuan",
      description: "Kirim teks indeks dan kueri penelusuran semantik hanya ke koneksi bertanda privat.",
    },
    "knowledge.privateExtraction": {
      label: "Koneksi privat untuk ekstraksi pengetahuan",
      description: "Kirim kutipan untuk ekstraksi pengetahuan hanya ke koneksi bertanda privat.",
    },
    "knowledge.suggestOntologyTypes": {
      label: "Sarankan topik berulang sebagai jenis",
      description: "Tawarkan draf ontologi yang bisa diedit untuk topik di setidaknya tiga pesan bersama berbeda yang dapat dibaca admin peninjau.",
    },
    "knowledge.uploadTextMaxMiB": {
      label: "Batas ekstraksi teks unggahan (MiB)",
      description: "Ukuran maksimum unggahan untuk konversi Office, ekstraksi PDF, atau OCR. File lebih besar tetap bisa dicari berdasarkan nama.",
    },
  },
  "vi-VN": {
    "knowledge.expertise": {
      label: "Tìm đồng nghiệp theo đóng góp",
      description: "Gợi ý đồng nghiệp bằng cách trích dẫn nguồn người hỏi được đọc. Nhân viên có thể ẩn hoặc khôi phục đóng góp của mình.",
    },
    "knowledge.extractChatTopics": {
      label: "Trích xuất chủ đề từ không gian Chat dùng chung",
      description: "Lập chỉ mục dự án, khách hàng và chủ đề kèm trích dẫn tin nhắn trong không gian nội bộ có người quản lý bật trích xuất.",
    },
    "knowledge.extractMeetings": {
      label: "Trích xuất quyết định và hành động từ biên bản họp",
      description: "Dùng mô hình trích xuất đã đặt để lập chỉ mục các ghi nhận kèm trích dẫn từ biên bản họp. Tắt sẽ xóa các ghi nhận này.",
    },
    "knowledge.ocrCredential": {
      label: "Khóa đăng ký OCR",
      description: "Thông tin xác thực được mã hóa cho địa chỉ gốc này. Xóa trước khi đổi điểm cuối.",
    },
    "knowledge.ocrEnabled": {
      label: "Lập chỉ mục trang quét và ảnh bằng OCR",
      description: "Công tắc OCR từ xa cũ. Chỉ áp dụng trước lần đầu chọn chế độ OCR.",
    },
    "knowledge.ocrMode": {
      label: "Chế độ OCR",
      description: "Nhận dạng chữ trong ảnh và trang quét. Chế độ từ xa gửi tệp đủ điều kiện tới Read API đã đặt. Chế độ cục bộ chỉ dùng máy này. Khi tắt vẫn giữ phần chữ có thể chọn trong PDF.",
      options: { "off": "Tắt", "remote": "Từ xa", "local": "Cục bộ" },
    },
    "knowledge.ocrLocalTier": {
      label: "Mô hình OCR cục bộ",
      description: "PP-OCRv6 cần dịch vụ cục bộ cho mô hình đã chọn. Nếu không có dịch vụ, tệp vẫn ở máy này.",
      options: { "tiny": "Tiny (nhẹ)", "small": "Small (cân bằng)", "medium": "Medium (độ chính xác cao)" },
    },
    "knowledge.ocrRegion": {
      label: "Khu vực xử lý OCR",
      description: "Khu vực của nhà cung cấp để kiểm tra quy định lưu trú dữ liệu.",
    },
    "knowledge.ocrUrl": {
      label: "Điểm cuối Document Intelligence",
      description: "Địa chỉ gốc HTTPS của mô hình prebuilt-read được duyệt cho bản triển khai.",
    },
    "knowledge.openSearchCredential": {
      label: "Thông tin xác thực OpenSearch",
      description: "Thông tin bí mật tùy chọn của cụm do quản trị viên đặt. Xóa trước khi đổi URL.",
    },
    "knowledge.openSearchEnabled": {
      label: "Dùng OpenSearch để tìm theo từ khóa",
      description: "Dùng cụm đã duyệt sau khi đồng bộ. Khi cụm ngoại tuyến hoặc đang cập nhật, cơ sở dữ liệu không gian làm việc xử lý tìm kiếm.",
    },
    "knowledge.openSearchRegion": {
      label: "Khu vực xử lý OpenSearch",
      description: "Quản trị viên khai báo khu vực cụm để kiểm tra quy định lưu trú dữ liệu.",
    },
    "knowledge.openSearchUrl": {
      label: "URL cụm OpenSearch",
      description: "Quản trị viên triển khai đặt địa chỉ gốc của cụm. Không gian làm việc tạo chỉ mục riêng cho từng tổ chức.",
    },
    "knowledge.openSearchUser": {
      label: "Tên người dùng OpenSearch",
      description: "Người dùng tùy chọn cho HTTP Basic. Để trống để dùng thông tin xác thực Bearer hoặc danh tính mạng của kết nối.",
    },
    "knowledge.privateEmbeddings": {
      label: "Chỉ dùng kết nối riêng cho vectơ nhúng tri thức",
      description: "Chỉ gửi văn bản chỉ mục và truy vấn tìm kiếm ngữ nghĩa đến các kết nối được đánh dấu riêng tư.",
    },
    "knowledge.privateExtraction": {
      label: "Chỉ dùng kết nối riêng để trích xuất tri thức",
      description: "Chỉ gửi đoạn văn để trích xuất tri thức đến kết nối được đánh dấu riêng tư.",
    },
    "knowledge.suggestOntologyTypes": {
      label: "Đề xuất chủ đề lặp lại làm loại",
      description: "Đề xuất bản nháp loại có thể sửa cho chủ đề trong ít nhất ba tin nhắn chung khác nhau mà quản trị viên xét duyệt đọc được.",
    },
    "knowledge.uploadTextMaxMiB": {
      label: "Giới hạn trích xuất văn bản tải lên (MiB)",
      description: "Dung lượng tối đa cho chuyển đổi Office, trích xuất PDF hoặc OCR. Vẫn tìm được tệp lớn hơn theo tên.",
    },
  },
  "ar-SA": {
    "knowledge.expertise": {
      label: "العثور على الزملاء حسب مساهماتهم",
      description: "اقتراح زملاء بالاستشهاد بمصادر يمكن للسائل قراءتها. يمكن للموظفين إخفاء مساهماتهم أو استعادتها.",
    },
    "knowledge.extractChatTopics": {
      label: "استخراج الموضوعات من مساحات Chat المشتركة",
      description: "فهرسة المشاريع والعملاء والموضوعات مع اقتباسات من رسائل المساحات الداخلية التي فعّل مديرها الاستخراج.",
    },
    "knowledge.extractMeetings": {
      label: "استخراج القرارات والإجراءات من محاضر الاجتماعات",
      description: "استخدام نموذج الاستخراج المحدّد لفهرسة الملاحظات مع اقتباسات من المحاضر. يؤدّي إيقاف الخيار إلى إزالة تلك الملاحظات.",
    },
    "knowledge.ocrCredential": {
      label: "مفتاح اشتراك OCR",
      description: "بيانات اعتماد مشفّرة لأصل الخدمة هذا. امسحها قبل تغيير نقطة النهاية.",
    },
    "knowledge.ocrEnabled": {
      label: "فهرسة الصفحات الممسوحة والصور باستخدام OCR",
      description: "إعداد OCR البعيد القديم. يسري حتى اختيار وضع OCR لأول مرة.",
    },
    "knowledge.ocrMode": {
      label: "وضع OCR",
      description: "التعرّف على النص في الصور والصفحات الممسوحة. يرسل الوضع البعيد الملفات المؤهلة إلى Read API المحدّدة. يستخدم الوضع المحلي هذا الجهاز فقط. يبقى نص PDF القابل للتحديد عند الإيقاف.",
      options: { "off": "متوقف", "remote": "بعيد", "local": "محلي" },
    },
    "knowledge.ocrLocalTier": {
      label: "نموذج OCR المحلي",
      description: "يتطلب PP-OCRv6 خدمة محلية للنموذج المختار. إذا تعذّرت الخدمة تبقى الملفات على هذا الجهاز.",
      options: { "tiny": "Tiny (خفيف)", "small": "Small (متوازن)", "medium": "Medium (دقة عالية)" },
    },
    "knowledge.ocrRegion": {
      label: "منطقة معالجة OCR",
      description: "منطقة مقدّم الخدمة المستخدمة للتحقّق من متطلبات إقامة البيانات.",
    },
    "knowledge.ocrUrl": {
      label: "نقطة نهاية Document Intelligence",
      description: "عنوان أصل HTTPS لنموذج prebuilt-read المعتمد لهذا النشر.",
    },
    "knowledge.openSearchCredential": {
      label: "بيانات اعتماد OpenSearch",
      description: "سر اختياري للمجموعة يضبطه مشرف النشر. امسحه قبل تغيير عنوان URL.",
    },
    "knowledge.openSearchEnabled": {
      label: "استخدام OpenSearch للبحث بالكلمات الرئيسية",
      description: "استخدام المجموعة المعتمدة بعد المزامنة. عند انقطاع اتصالها أو استمرار المزامنة، تتولّى قاعدة بيانات مساحة العمل البحث.",
    },
    "knowledge.openSearchRegion": {
      label: "منطقة معالجة OpenSearch",
      description: "يعلن مشرف النشر منطقة المجموعة للتحقّق من إقامة البيانات.",
    },
    "knowledge.openSearchUrl": {
      label: "عنوان URL لمجموعة OpenSearch",
      description: "يحدّد مشرف النشر عنوان أصل المجموعة. تنشئ مساحة العمل فهرسًا خاصًا بكل مؤسسة.",
    },
    "knowledge.openSearchUser": {
      label: "اسم مستخدم OpenSearch",
      description: "مستخدم اختياري لمصادقة HTTP Basic. اتركه فارغًا لاستخدام رمز Bearer أو هوية شبكة الاتصال.",
    },
    "knowledge.privateEmbeddings": {
      label: "اتصالات خاصة لتضمينات المعرفة",
      description: "إرسال نص الفهرس واستعلامات البحث الدلالي إلى الاتصالات المصنّفة خاصة فقط.",
    },
    "knowledge.privateExtraction": {
      label: "اتصالات خاصة لاستخراج المعرفة",
      description: "إرسال المقاطع لاستخراج المعرفة إلى الاتصالات المصنّفة خاصة فقط.",
    },
    "knowledge.suggestOntologyTypes": {
      label: "اقتراح الموضوعات المتكررة كأنواع",
      description: "اقتراح مسوّدات أنواع قابلة للتعديل لموضوعات وردت في ثلاث رسائل مشتركة مختلفة على الأقل يمكن للمشرف المراجع قراءتها.",
    },
    "knowledge.uploadTextMaxMiB": {
      label: "حد استخراج النص من الملفات المرفوعة (MiB)",
      description: "الحد الأقصى لحجم الملف لتحويل Office أو الاستخراج من PDF أو OCR. يمكن البحث عن الملفات الأكبر بالاسم.",
    },
  },
  "fa-IR": {
    "knowledge.expertise": {
      label: "یافتن همکاران بر اساس مشارکت‌ها",
      description: "همکاران را با استناد به منابعی که پرسشگر اجازهٔ خواندنشان را دارد پیشنهاد کنید. کارکنان می‌توانند مشارکت‌های خود را پنهان یا بازیابی کنند.",
    },
    "knowledge.extractChatTopics": {
      label: "استخراج موضوعات از فضاهای مشترک Chat",
      description: "پروژه‌ها، مشتریان و موضوعات را با نقل‌قول از پیام‌های فضاهای داخلی که مدیرشان استخراج را فعال کرده است نمایه کنید.",
    },
    "knowledge.extractMeetings": {
      label: "استخراج تصمیم‌ها و اقدام‌ها از صورت‌جلسه‌ها",
      description: "با مدل استخراج تعیین‌شده، یافته‌ها را همراه با نقل‌قول از صورت‌جلسه‌ها نمایه کنید. خاموش کردن، این یافته‌ها را حذف می‌کند.",
    },
    "knowledge.ocrCredential": {
      label: "کلید اشتراک OCR",
      description: "اطلاعات ورود رمزگذاری‌شده برای این مبدأ سرویس. پیش از تغییر نقطهٔ پایانی آن را پاک کنید.",
    },
    "knowledge.ocrEnabled": {
      label: "نمایه‌سازی صفحات اسکن‌شده و تصاویر با OCR",
      description: "کلید قدیمی OCR راه دور. فقط تا نخستین انتخاب حالت OCR اعمال می‌شود.",
    },
    "knowledge.ocrMode": {
      label: "حالت OCR",
      description: "تشخیص متن تصاویر و صفحات اسکن‌شده. حالت راه دور فایل‌های واجد شرایط را به Read API تنظیم‌شده می‌فرستد. حالت محلی فقط از این دستگاه استفاده می‌کند. پس از خاموش کردن، متن قابل انتخاب PDF باقی می‌ماند.",
      options: { "off": "خاموش", "remote": "راه دور", "local": "محلی" },
    },
    "knowledge.ocrLocalTier": {
      label: "مدل محلی OCR",
      description: "برای PP-OCRv6 باید سرویس محلی مدل انتخابی در دسترس باشد. در غیر این صورت فایل‌ها روی همین دستگاه می‌مانند.",
      options: { "tiny": "Tiny (سبک)", "small": "Small (متوازن)", "medium": "Medium (دقت بالا)" },
    },
    "knowledge.ocrRegion": {
      label: "منطقهٔ پردازش OCR",
      description: "منطقهٔ ارائه‌دهنده برای بررسی الزامات محل نگهداری داده‌ها.",
    },
    "knowledge.ocrUrl": {
      label: "نقطهٔ پایانی Document Intelligence",
      description: "مبدأ HTTPS مدل prebuilt-read که برای این استقرار تأیید شده است.",
    },
    "knowledge.openSearchCredential": {
      label: "اطلاعات ورود OpenSearch",
      description: "رمز اختیاری خوشه که مدیر استقرار تعیین می‌کند. پیش از تغییر نشانی آن را پاک کنید.",
    },
    "knowledge.openSearchEnabled": {
      label: "استفاده از OpenSearch برای جست‌وجوی کلیدواژه",
      description: "پس از همگام‌سازی از خوشهٔ تأییدشده استفاده کنید. هنگام قطع اتصال یا به‌روزرسانی خوشه، جست‌وجو با پایگاه دادهٔ فضای کار انجام می‌شود.",
    },
    "knowledge.openSearchRegion": {
      label: "منطقهٔ پردازش OpenSearch",
      description: "مدیر استقرار منطقهٔ خوشه را برای بررسی محل نگهداری داده‌ها مشخص می‌کند.",
    },
    "knowledge.openSearchUrl": {
      label: "نشانی خوشهٔ OpenSearch",
      description: "مدیر استقرار مبدأ خوشه را تعیین می‌کند. فضای کار برای هر سازمان نمایه‌ای جداگانه می‌سازد.",
    },
    "knowledge.openSearchUser": {
      label: "نام کاربری OpenSearch",
      description: "نام کاربری اختیاری برای HTTP Basic. برای استفاده از توکن Bearer یا هویت شبکهٔ اتصال، خالی بگذارید.",
    },
    "knowledge.privateEmbeddings": {
      label: "اتصال خصوصی برای بردارهای دانش",
      description: "متن نمایه و پرس‌وجوهای جست‌وجوی معنایی فقط به اتصال‌های دارای برچسب خصوصی ارسال شوند.",
    },
    "knowledge.privateExtraction": {
      label: "اتصال خصوصی برای استخراج دانش",
      description: "بخش‌های متن برای استخراج دانش فقط به اتصال‌های دارای برچسب خصوصی ارسال شوند.",
    },
    "knowledge.suggestOntologyTypes": {
      label: "پیشنهاد موضوعات تکراری به‌عنوان نوع",
      description: "برای موضوعاتی در دست‌کم سه پیام مشترک جداگانه که مدیر بازبین می‌تواند بخواند، پیش‌نویس نوع قابل ویرایش پیشنهاد دهید.",
    },
    "knowledge.uploadTextMaxMiB": {
      label: "سقف استخراج متن هنگام بارگذاری (MiB)",
      description: "حداکثر حجم فایل برای تبدیل Office، استخراج PDF یا OCR. فایل‌های بزرگ‌تر همچنان با نام جست‌وجو می‌شوند.",
    },
  },
} satisfies Record<string, typeof zhCN>;
