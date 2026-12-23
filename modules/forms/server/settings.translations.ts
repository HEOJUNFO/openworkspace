import zhCN from "./settings.zh-CN.ts";

export default {
  "zh-CN": zhCN,
  "zh-TW": {
    "forms.public.allowed": {
      label: "允許公開表單（知道連結的任何人）",
      description: "允許表單編輯者向未登入或沒有帳戶的訪客公開表單。預設關閉，僅限機構內獲授權的人員填答。若敏感度標籤禁止對外共用，一律無法公開表單。",
    },
    "forms.anonymous.allowed": {
      label: "允許機構內部使用匿名表單",
      description: "允許機構成員建立內部匿名表單。填答者須登入，系統會以 HMAC 確保每人只能提交一次。查看回覆的人無法得知填答者身分。",
    },
    "forms.externalUploads.allowed": {
      label: "允許外部訪客在表單中上傳檔案",
      description: "允許訪客帳戶在表單的檔案上傳題（file_upload）上傳檔案。未登入的訪客一律無法上傳。",
    },
    "forms.upload.maxBytes": {
      label: "表單單一上傳檔案的大小上限（位元組）",
      description: "填答者在檔案上傳題（file_upload）可上傳的單一檔案大小上限，預設為 10 MB（10485760 位元組）。",
    },
    "forms.retention.defaultDays": {
      label: "表單回覆預設保留天數",
      description: "套用保留政策前，表單回覆及隨附上傳檔案的保留天數。預設為 365 天。",
    },
    "forms.public.rateLimitPerIpPerMinute": {
      label: "公開表單每個 IP 每分鐘提交次數上限",
      description: "同一個用戶端 IP 位址每分鐘可在未登入的情況下向同一份公開表單提交回覆的次數上限。",
    },
    "forms.public.rateLimitPerFormPerMinute": {
      label: "每份公開表單每分鐘提交總次數上限",
      description: "單一公開表單每分鐘可接受的未登入提交總次數上限。",
    },
    "forms.public.challengeAfter": {
      label: "公開表單觸發本機驗證的提交次數",
      description: "同一個 IP 在一分鐘內向同一份公開表單提交達到此次數後，必須完成內建的算術驗證，無須外部 CAPTCHA 服務。",
    },
  },
  "zh-HK": {
    "forms.public.allowed": {
      label: "允許公開表單（知道連結的任何人）",
      description: "允許表單編輯者向未登入或沒有帳戶的訪客公開表單。預設關閉，僅限機構內獲授權的人士填寫。如敏感度標籤禁止對外共用，表單一律不得公開。",
    },
    "forms.anonymous.allowed": {
      label: "允許機構內部使用匿名表單",
      description: "允許機構成員建立內部匿名表單。填表人須登入，系統會以 HMAC 確保每人只可提交一次。查看回覆的人無法得知填表人身分。",
    },
    "forms.externalUploads.allowed": {
      label: "允許外部訪客在表單中上載檔案",
      description: "允許訪客帳戶在表單的檔案上載題（file_upload）上載檔案。未登入的訪客一律無法上載。",
    },
    "forms.upload.maxBytes": {
      label: "表單單一上載檔案的大小上限（位元組）",
      description: "填表人在檔案上載題（file_upload）可上載的單一檔案大小上限，預設為 10 MB（10485760 位元組）。",
    },
    "forms.retention.defaultDays": {
      label: "表單回覆預設保留日數",
      description: "套用保留政策前，表單回覆和相關上載檔案的保留日數。預設為 365 日。",
    },
    "forms.public.rateLimitPerIpPerMinute": {
      label: "公開表單每個 IP 每分鐘提交次數上限",
      description: "同一個用戶端 IP 地址每分鐘可在未登入的情況下向同一份公開表單提交回覆的次數上限。",
    },
    "forms.public.rateLimitPerFormPerMinute": {
      label: "每份公開表單每分鐘提交總次數上限",
      description: "單一公開表單每分鐘可接受的未登入提交總次數上限。",
    },
    "forms.public.challengeAfter": {
      label: "公開表單觸發本機驗證的提交次數",
      description: "同一個 IP 在一分鐘內向同一份公開表單提交達到此次數後，必須完成內置算術驗證，毋須外部 CAPTCHA 服務。",
    },
  },
  "ja-JP": {
    "forms.public.allowed": {
      label: "フォームの一般公開を許可（リンクを知っている全員）",
      description: "編集者が未ログインの訪問者やアカウントのない人にフォームを公開できます。既定はオフで、回答できるのは組織内の許可された人だけです。機密度ラベルが外部共有を禁じる場合は常に公開できません。",
    },
    "forms.anonymous.allowed": {
      label: "組織内の匿名フォームを許可",
      description: "組織のメンバーに内部向け匿名フォームの作成を許可します。回答者はログインし、HMAC で 1 人 1 回に制限します。回答の閲覧者には回答者の身元は表示されません。",
    },
    "forms.externalUploads.allowed": {
      label: "外部ゲストによるフォームへのファイルのアップロードを許可",
      description: "ゲストアカウントにフォームのファイルアップロード質問（file_upload）でのアップロードを許可します。未ログインの訪問者はアップロードできません。",
    },
    "forms.upload.maxBytes": {
      label: "フォームにアップロードするファイルのサイズ上限（バイト）",
      description: "ファイルアップロード質問（file_upload）で回答者がアップロードできるファイル 1 件の上限です。既定は 10 MB（10485760 バイト）です。",
    },
    "forms.retention.defaultDays": {
      label: "フォーム回答の既定の保持日数",
      description: "保持ポリシーが適用されるまでフォームの回答と添付ファイルを保持する日数です。既定は 365 日です。",
    },
    "forms.public.rateLimitPerIpPerMinute": {
      label: "公開フォームの IP ごとの 1 分あたりの送信上限",
      description: "同一クライアント IP アドレスから 1 つの公開フォームにログインせずに送信できる 1 分あたりの回数の上限です。",
    },
    "forms.public.rateLimitPerFormPerMinute": {
      label: "公開フォームごとの 1 分あたりの総送信上限",
      description: "1 つの公開フォームが 1 分間に受け付ける未ログインの送信総数の上限です。",
    },
    "forms.public.challengeAfter": {
      label: "公開フォームのローカル認証が必要になる送信回数",
      description: "同じ IP から同じ公開フォームへの送信が 1 分間にこの回数に達すると、内蔵の計算問題による確認が必要です。外部の CAPTCHA は不要です。",
    },
  },
  "ko-KR": {
    "forms.public.allowed": {
      label: "공개 양식 허용(링크가 있는 모든 사용자)",
      description: "편집자가 로그인하지 않았거나 계정이 없는 방문자에게 양식을 공개할 수 있습니다. 기본적으로 꺼져 있으며 조직 내 권한이 있는 사용자만 응답할 수 있습니다. 민감도 라벨이 외부 공유를 금지하면 공개할 수 없습니다.",
    },
    "forms.anonymous.allowed": {
      label: "조직 내부 익명 양식 허용",
      description: "조직 구성원이 내부 익명 양식을 만들도록 허용합니다. 응답자는 로그인해야 하며 HMAC으로 한 사람당 한 번만 응답하게 합니다. 응답을 보는 사람에게 응답자의 신원은 표시되지 않습니다.",
    },
    "forms.externalUploads.allowed": {
      label: "외부 게스트의 양식 파일 업로드 허용",
      description: "게스트 계정이 양식의 파일 업로드 질문(file_upload)에 파일을 업로드하도록 허용합니다. 로그인하지 않은 방문자는 업로드할 수 없습니다.",
    },
    "forms.upload.maxBytes": {
      label: "양식에 업로드할 파일당 최대 크기(바이트)",
      description: "응답자가 파일 업로드 질문(file_upload)에 올릴 수 있는 파일 하나의 최대 크기입니다. 기본값은 10 MB(10485760바이트)입니다.",
    },
    "forms.retention.defaultDays": {
      label: "양식 응답 기본 보관 일수",
      description: "보관 정책을 적용하기 전에 양식 응답과 함께 업로드한 파일을 보관하는 일수입니다. 기본값은 365일입니다.",
    },
    "forms.public.rateLimitPerIpPerMinute": {
      label: "공개 양식의 IP당 분당 최대 제출 수",
      description: "동일한 클라이언트 IP 주소에서 같은 공개 양식에 로그인 없이 분당 제출할 수 있는 최대 횟수입니다.",
    },
    "forms.public.rateLimitPerFormPerMinute": {
      label: "공개 양식당 분당 총 제출 한도",
      description: "공개 양식 하나가 1분 동안 받을 수 있는 비로그인 제출의 최대 총횟수입니다.",
    },
    "forms.public.challengeAfter": {
      label: "공개 양식의 로컬 인증 시작 제출 횟수",
      description: "같은 IP에서 동일한 공개 양식에 1분 동안 이 횟수만큼 제출하면 내장 산술 문제로 인증해야 합니다. 외부 CAPTCHA 서비스는 필요하지 않습니다.",
    },
  },
  "fr-FR": {
    "forms.public.allowed": {
      label: "Autoriser les formulaires publics (toute personne disposant du lien)",
      description: "Autorisez les éditeurs à publier des formulaires pour les visiteurs non connectés ou sans compte. Par défaut, seuls les membres autorisés de l’organisation peuvent répondre. Un libellé de confidentialité interdisant le partage externe empêche toujours la publication publique.",
    },
    "forms.anonymous.allowed": {
      label: "Autoriser les formulaires internes anonymes",
      description: "Autorisez les membres à créer des formulaires internes anonymes. La connexion et le contrôle HMAC limitent chaque personne à une réponse. L’identité des répondants reste invisible aux lecteurs.",
    },
    "forms.externalUploads.allowed": {
      label: "Autoriser les invités externes à importer des fichiers dans les formulaires",
      description: "Autorisez les comptes invités à importer des fichiers pour les questions de type file_upload. Les visiteurs non connectés ne peuvent jamais en importer.",
    },
    "forms.upload.maxBytes": {
      label: "Taille maximale d’un fichier importé dans un formulaire (octets)",
      description: "Taille maximale d’un fichier envoyé en réponse à une question file_upload. Par défaut, 10 MB (10485760 octets).",
    },
    "forms.retention.defaultDays": {
      label: "Durée de conservation par défaut des réponses (jours)",
      description: "Durée de conservation des réponses aux formulaires et des fichiers joints avant application des règles de conservation. Par défaut, 365 jours.",
    },
    "forms.public.rateLimitPerIpPerMinute": {
      label: "Envois par IP et par minute pour un formulaire public",
      description: "Nombre maximal d’envois sans connexion à un même formulaire public par adresse IP cliente et par période d’une minute.",
    },
    "forms.public.rateLimitPerFormPerMinute": {
      label: "Total des envois par formulaire public et par minute",
      description: "Nombre maximal total d’envois sans connexion acceptés par un formulaire public par période d’une minute.",
    },
    "forms.public.challengeAfter": {
      label: "Seuil de vérification locale des formulaires publics",
      description: "Après ce nombre d’envois en une minute depuis la même IP au même formulaire public, le calcul de vérification intégré devient obligatoire. Aucun CAPTCHA externe n’est requis.",
    },
  },
  "de-DE": {
    "forms.public.allowed": {
      label: "Öffentliche Formulare erlauben (alle mit dem Link)",
      description: "Bearbeitern erlauben, Formulare für Gäste ohne Anmeldung oder Konto zu veröffentlichen. Standardmäßig dürfen nur berechtigte Personen der Organisation antworten. Vertraulichkeitslabels, die externe Freigaben verbieten, sperren öffentliche Formulare immer.",
    },
    "forms.anonymous.allowed": {
      label: "Anonyme interne Formulare erlauben",
      description: "Mitgliedern anonyme interne Formulare erlauben. Anmeldung und HMAC-Abgleich stellen sicher, dass jede Person nur einmal antwortet. Wer Antworten liest, sieht nie die Identität der Befragten.",
    },
    "forms.externalUploads.allowed": {
      label: "Externen Gästen Datei-Uploads in Formularen erlauben",
      description: "Gastkonten das Hochladen von Dateien bei Formularfragen vom Typ file_upload erlauben. Ohne Anmeldung sind Uploads nie möglich.",
    },
    "forms.upload.maxBytes": {
      label: "Maximale Dateigröße für Formular-Uploads (Bytes)",
      description: "Maximale Größe einer Datei, die bei einer Frage vom Typ file_upload hochgeladen werden kann. Standardmäßig 10 MB (10485760 Bytes).",
    },
    "forms.retention.defaultDays": {
      label: "Standardaufbewahrung für Antworten (Tage)",
      description: "Aufbewahrungsdauer für Formularantworten und zugehörige Uploads, bevor Aufbewahrungsrichtlinien greifen. Standardmäßig 365 Tage.",
    },
    "forms.public.rateLimitPerIpPerMinute": {
      label: "Einsendungen je IP und Minute für öffentliche Formulare",
      description: "Höchstzahl der Einsendungen ohne Anmeldung von einer Client-IP-Adresse an dasselbe öffentliche Formular je Minutenintervall.",
    },
    "forms.public.rateLimitPerFormPerMinute": {
      label: "Gesamtzahl der Einsendungen je öffentlichem Formular und Minute",
      description: "Höchstzahl aller Einsendungen ohne Anmeldung, die ein öffentliches Formular je Minutenintervall annimmt.",
    },
    "forms.public.challengeAfter": {
      label: "Schwellenwert für die lokale Prüfung öffentlicher Formulare",
      description: "Nach so vielen Einsendungen in einer Minute von derselben IP an dasselbe öffentliche Formular ist die integrierte Rechenaufgabe erforderlich. Ein externer CAPTCHA-Dienst ist unnötig.",
    },
  },
  "es-ES": {
    "forms.public.allowed": {
      label: "Permitir formularios públicos (cualquier persona con el enlace)",
      description: "Permite a los editores publicar formularios para visitantes sin sesión iniciada o sin cuenta. Por defecto solo responden los miembros autorizados de la organización. Una etiqueta de confidencialidad que prohíba compartir fuera impide siempre hacer público el formulario.",
    },
    "forms.anonymous.allowed": {
      label: "Permitir formularios internos anónimos",
      description: "Permite a los miembros crear formularios internos anónimos. El inicio de sesión y HMAC limitan las respuestas a una por persona. Quienes leen las respuestas no ven la identidad de los encuestados.",
    },
    "forms.externalUploads.allowed": {
      label: "Permitir que los invitados externos suban archivos a formularios",
      description: "Permite a las cuentas de invitado subir archivos en preguntas de tipo file_upload. Sin iniciar sesión nunca se pueden subir archivos.",
    },
    "forms.upload.maxBytes": {
      label: "Tamaño máximo por archivo subido a un formulario (bytes)",
      description: "Tamaño máximo por archivo subido en una pregunta file_upload. Por defecto, 10 MB (10485760 bytes).",
    },
    "forms.retention.defaultDays": {
      label: "Conservación predeterminada de respuestas (días)",
      description: "Días que se conservan las respuestas y los archivos adjuntos antes de aplicar las políticas de conservación. Por defecto, 365 días.",
    },
    "forms.public.rateLimitPerIpPerMinute": {
      label: "Envíos de formulario público por IP y minuto",
      description: "Máximo de envíos sin iniciar sesión desde una misma IP de cliente a un mismo formulario público en cada intervalo de un minuto.",
    },
    "forms.public.rateLimitPerFormPerMinute": {
      label: "Envíos totales por formulario público y minuto",
      description: "Máximo total de envíos sin iniciar sesión que acepta un formulario público en cada intervalo de un minuto.",
    },
    "forms.public.challengeAfter": {
      label: "Umbral de verificación local de formularios públicos",
      description: "Tras este número de envíos en un minuto desde la misma IP al mismo formulario público, se exige resolver el cálculo de verificación integrado. No hace falta un CAPTCHA externo.",
    },
  },
  "ca-ES": {
    "forms.public.allowed": {
      label: "Permet formularis públics (qualsevol persona amb l’enllaç)",
      description: "Permet als editors publicar formularis per a visitants sense sessió iniciada o sense compte. Per defecte només hi responen els membres autoritzats de l’organització. Una etiqueta de confidencialitat que prohibeixi compartir externament sempre n’impedeix la publicació pública.",
    },
    "forms.anonymous.allowed": {
      label: "Permet formularis interns anònims",
      description: "Permet als membres crear formularis interns anònims. L’inici de sessió i HMAC limiten les respostes a una per persona. Qui llegeix les respostes no veu la identitat dels enquestats.",
    },
    "forms.externalUploads.allowed": {
      label: "Permet que els convidats externs pugin fitxers als formularis",
      description: "Permet als comptes de convidat pujar fitxers en preguntes de tipus file_upload. Sense iniciar sessió no es poden pujar fitxers en cap cas.",
    },
    "forms.upload.maxBytes": {
      label: "Mida màxima per fitxer pujat a un formulari (bytes)",
      description: "Mida màxima per fitxer pujat en una pregunta file_upload. Per defecte, 10 MB (10485760 bytes).",
    },
    "forms.retention.defaultDays": {
      label: "Conservació per defecte de les respostes (dies)",
      description: "Dies que es conserven les respostes i els fitxers adjunts abans d’aplicar les polítiques de conservació. Per defecte, 365 dies.",
    },
    "forms.public.rateLimitPerIpPerMinute": {
      label: "Enviaments de formulari públic per IP i minut",
      description: "Màxim d’enviaments sense iniciar sessió des d’una mateixa IP de client a un mateix formulari públic en cada interval d’un minut.",
    },
    "forms.public.rateLimitPerFormPerMinute": {
      label: "Enviaments totals per formulari públic i minut",
      description: "Màxim total d’enviaments sense iniciar sessió que accepta un formulari públic en cada interval d’un minut.",
    },
    "forms.public.challengeAfter": {
      label: "Llindar de verificació local de formularis públics",
      description: "Després d’aquest nombre d’enviaments en un minut des de la mateixa IP al mateix formulari públic, cal resoldre el càlcul de verificació integrat. No cal cap CAPTCHA extern.",
    },
  },
  "it-IT": {
    "forms.public.allowed": {
      label: "Consenti moduli pubblici (chiunque abbia il link)",
      description: "Consenti agli editor di pubblicare moduli per visitatori senza accesso o senza account. Per impostazione predefinita possono rispondere solo i membri autorizzati dell’organizzazione. Le etichette di riservatezza che vietano la condivisione esterna impediscono sempre di rendere pubblico il modulo.",
    },
    "forms.anonymous.allowed": {
      label: "Consenti moduli interni anonimi",
      description: "Consenti ai membri di creare moduli interni anonimi. L’accesso e il controllo HMAC limitano le risposte a una per persona. Chi legge le risposte non vede l’identità dei rispondenti.",
    },
    "forms.externalUploads.allowed": {
      label: "Consenti agli ospiti esterni di caricare file nei moduli",
      description: "Consenti agli account ospite di caricare file nelle domande di tipo file_upload. I visitatori che non hanno effettuato l’accesso non possono mai caricare file.",
    },
    "forms.upload.maxBytes": {
      label: "Dimensione massima di un file caricato nel modulo (byte)",
      description: "Dimensione massima di un file caricato in una domanda file_upload. Il valore predefinito è 10 MB (10485760 byte).",
    },
    "forms.retention.defaultDays": {
      label: "Conservazione predefinita delle risposte (giorni)",
      description: "Giorni di conservazione delle risposte e dei file caricati prima di applicare i criteri di conservazione. Il valore predefinito è 365 giorni.",
    },
    "forms.public.rateLimitPerIpPerMinute": {
      label: "Invii al modulo pubblico per IP al minuto",
      description: "Numero massimo di invii senza accesso dallo stesso indirizzo IP client allo stesso modulo pubblico in ogni intervallo di un minuto.",
    },
    "forms.public.rateLimitPerFormPerMinute": {
      label: "Invii totali al minuto per modulo pubblico",
      description: "Numero massimo totale di invii senza accesso accettati da un modulo pubblico in ogni intervallo di un minuto.",
    },
    "forms.public.challengeAfter": {
      label: "Soglia di verifica locale per i moduli pubblici",
      description: "Dopo questo numero di invii in un minuto dallo stesso IP allo stesso modulo pubblico, è richiesta la verifica aritmetica integrata. Non serve un CAPTCHA esterno.",
    },
  },
  "pt-BR": {
    "forms.public.allowed": {
      label: "Permitir formulários públicos (qualquer pessoa com o link)",
      description: "Permita que editores publiquem formulários para visitantes sem login ou sem conta. Por padrão, só membros autorizados da organização podem responder. Marcadores de confidencialidade que proíbem compartilhamento externo sempre impedem tornar o formulário público.",
    },
    "forms.anonymous.allowed": {
      label: "Permitir formulários internos anônimos",
      description: "Permita que os membros criem formulários internos anônimos. O login e a verificação HMAC limitam as respostas a uma por pessoa. Quem lê as respostas não vê a identidade dos participantes.",
    },
    "forms.externalUploads.allowed": {
      label: "Permitir que convidados externos enviem arquivos em formulários",
      description: "Permita que contas de convidados enviem arquivos em perguntas do tipo file_upload. Visitantes sem login nunca podem enviar arquivos.",
    },
    "forms.upload.maxBytes": {
      label: "Tamanho máximo por arquivo enviado no formulário (bytes)",
      description: "Tamanho máximo por arquivo enviado em uma pergunta file_upload. Por padrão, 10 MB (10485760 bytes).",
    },
    "forms.retention.defaultDays": {
      label: "Retenção padrão de respostas (dias)",
      description: "Dias de retenção das respostas e dos arquivos enviados antes de aplicar as políticas de retenção. Por padrão, 365 dias.",
    },
    "forms.public.rateLimitPerIpPerMinute": {
      label: "Envios de formulário público por IP por minuto",
      description: "Máximo de envios sem login do mesmo IP de cliente ao mesmo formulário público em cada intervalo de um minuto.",
    },
    "forms.public.rateLimitPerFormPerMinute": {
      label: "Total de envios por formulário público por minuto",
      description: "Total máximo de envios sem login aceitos por um formulário público em cada intervalo de um minuto.",
    },
    "forms.public.challengeAfter": {
      label: "Limite para verificação local em formulários públicos",
      description: "Após este número de envios em um minuto do mesmo IP ao mesmo formulário público, é necessário resolver a conta de verificação integrada. Não é preciso usar um CAPTCHA externo.",
    },
  },
  "ru-RU": {
    "forms.public.allowed": {
      label: "Разрешить общедоступные формы (для всех, у кого есть ссылка)",
      description: "Разрешить редакторам открывать формы для посетителей без входа или аккаунта. По умолчанию отвечать могут только уполномоченные участники организации. Метка конфиденциальности, запрещающая внешний доступ, всегда блокирует открытую публикацию.",
    },
    "forms.anonymous.allowed": {
      label: "Разрешить внутренние анонимные формы",
      description: "Разрешить участникам создавать анонимные внутренние формы. Вход и проверка HMAC ограничивают число ответов до одного на человека. Читатели не видят личность респондентов.",
    },
    "forms.externalUploads.allowed": {
      label: "Разрешить внешним гостям загружать файлы в формы",
      description: "Разрешить гостевым аккаунтам загружать файлы в вопросах типа file_upload. Без входа загрузка файлов всегда запрещена.",
    },
    "forms.upload.maxBytes": {
      label: "Максимальный размер файла в форме (байты)",
      description: "Максимальный размер файла, загружаемого в ответ на вопрос file_upload. По умолчанию 10 MB (10485760 байт).",
    },
    "forms.retention.defaultDays": {
      label: "Срок хранения ответов по умолчанию (дни)",
      description: "Сколько дней хранятся ответы на формы и загруженные файлы до применения политик хранения. По умолчанию 365 дней.",
    },
    "forms.public.rateLimitPerIpPerMinute": {
      label: "Отправки публичной формы с одного IP в минуту",
      description: "Максимальное число отправок одной публичной формы без входа с одного IP-адреса клиента за каждую минуту.",
    },
    "forms.public.rateLimitPerFormPerMinute": {
      label: "Всего отправок на публичную форму в минуту",
      description: "Максимальное общее число ответов без входа, принимаемых одной публичной формой за каждую минуту.",
    },
    "forms.public.challengeAfter": {
      label: "Порог локальной проверки публичных форм",
      description: "После такого числа отправок одной публичной формы с одного IP за минуту потребуется решить встроенный арифметический пример. Внешняя CAPTCHA не нужна.",
    },
  },
  "pl-PL": {
    "forms.public.allowed": {
      label: "Zezwalaj na publiczne formularze (każdy, kto ma link)",
      description: "Pozwól edytorom publikować formularze dla osób niezalogowanych lub bez konta. Domyślnie odpowiadają tylko uprawnieni członkowie organizacji. Etykiety poufności zabraniające udostępniania na zewnątrz zawsze blokują dostęp publiczny.",
    },
    "forms.anonymous.allowed": {
      label: "Zezwalaj na anonimowe formularze wewnętrzne",
      description: "Pozwól członkom tworzyć anonimowe formularze wewnętrzne. Logowanie i kontrola HMAC ograniczają liczbę odpowiedzi do jednej na osobę. Czytelnicy nie widzą tożsamości respondentów.",
    },
    "forms.externalUploads.allowed": {
      label: "Zezwalaj gościom z zewnątrz na przesyłanie plików w formularzach",
      description: "Pozwól kontom gości przesyłać pliki w pytaniach typu file_upload. Osoby niezalogowane nigdy nie mogą przesyłać plików.",
    },
    "forms.upload.maxBytes": {
      label: "Maksymalny rozmiar pliku przesyłanego w formularzu (bajty)",
      description: "Maksymalny rozmiar pojedynczego pliku przesyłanego w odpowiedzi na pytanie file_upload. Domyślnie 10 MB (10485760 bajtów).",
    },
    "forms.retention.defaultDays": {
      label: "Domyślny okres przechowywania odpowiedzi (dni)",
      description: "Liczba dni przechowywania odpowiedzi i przesłanych plików przed zastosowaniem zasad przechowywania. Domyślnie 365 dni.",
    },
    "forms.public.rateLimitPerIpPerMinute": {
      label: "Liczba zgłoszeń w publicznym formularzu na IP na minutę",
      description: "Maksymalna liczba zgłoszeń bez logowania z jednego adresu IP klienta w tym samym publicznym formularzu w każdym przedziale jednej minuty.",
    },
    "forms.public.rateLimitPerFormPerMinute": {
      label: "Łączna liczba zgłoszeń na publiczny formularz na minutę",
      description: "Maksymalna łączna liczba zgłoszeń bez logowania przyjmowanych przez jeden publiczny formularz w każdym przedziale jednej minuty.",
    },
    "forms.public.challengeAfter": {
      label: "Próg lokalnej weryfikacji w formularzu publicznym",
      description: "Po tylu zgłoszeniach z jednego IP do tego samego publicznego formularza w ciągu minuty trzeba rozwiązać wbudowane zadanie arytmetyczne. Zewnętrzna CAPTCHA nie jest potrzebna.",
    },
  },
  "sk-SK": {
    "forms.public.allowed": {
      label: "Povoliť verejné formuláre (ktokoľvek s odkazom)",
      description: "Povoľte editorom zverejňovať formuláre pre návštevníkov bez prihlásenia či účtu. Predvolene môžu odpovedať iba oprávnení členovia organizácie. Štítok citlivosti zakazujúci externé zdieľanie vždy blokuje verejný prístup.",
    },
    "forms.anonymous.allowed": {
      label: "Povoliť anonymné interné formuláre",
      description: "Povoľte členom vytvárať anonymné interné formuláre. Prihlásenie a kontrola HMAC obmedzia počet odpovedí na jednu na osobu. Čitatelia nevidia totožnosť respondentov.",
    },
    "forms.externalUploads.allowed": {
      label: "Povoliť externým hosťom nahrávať súbory vo formulároch",
      description: "Povoľte hosťovským účtom nahrávať súbory v otázkach typu file_upload. Neprihlásení návštevníci nikdy nemôžu nahrávať súbory.",
    },
    "forms.upload.maxBytes": {
      label: "Najväčšia veľkosť súboru nahratého vo formulári (bajty)",
      description: "Najväčšia veľkosť jedného súboru nahratého v otázke file_upload. Predvolene 10 MB (10485760 bajtov).",
    },
    "forms.retention.defaultDays": {
      label: "Predvolený čas uchovávania odpovedí (dni)",
      description: "Počet dní uchovávania odpovedí a nahratých súborov pred uplatnením pravidiel uchovávania. Predvolene 365 dní.",
    },
    "forms.public.rateLimitPerIpPerMinute": {
      label: "Počet odoslaní verejného formulára na IP za minútu",
      description: "Najvyšší počet odoslaní bez prihlásenia z jednej IP adresy klienta do rovnakého verejného formulára v každom minútovom intervale.",
    },
    "forms.public.rateLimitPerFormPerMinute": {
      label: "Celkový počet odoslaní na verejný formulár za minútu",
      description: "Najvyšší celkový počet odoslaní bez prihlásenia, ktoré verejný formulár prijme v každom minútovom intervale.",
    },
    "forms.public.challengeAfter": {
      label: "Prah miestneho overenia verejných formulárov",
      description: "Po tomto počte odoslaní z rovnakej IP do toho istého verejného formulára za minútu treba vyriešiť vstavanú počtovú úlohu. Externá služba CAPTCHA nie je potrebná.",
    },
  },
  "id-ID": {
    "forms.public.allowed": {
      label: "Izinkan formulir publik (siapa saja yang memiliki tautan)",
      description: "Izinkan editor memublikasikan formulir untuk pengunjung yang belum login atau tidak memiliki akun. Secara default, hanya anggota organisasi yang berwenang dapat menjawab. Label sensitivitas yang melarang berbagi eksternal selalu memblokir akses publik.",
    },
    "forms.anonymous.allowed": {
      label: "Izinkan formulir internal anonim",
      description: "Izinkan anggota membuat formulir internal anonim. Login dan pemeriksaan HMAC membatasi satu jawaban per orang. Pembaca tidak dapat melihat identitas responden.",
    },
    "forms.externalUploads.allowed": {
      label: "Izinkan tamu eksternal mengunggah file di formulir",
      description: "Izinkan akun tamu mengunggah file pada pertanyaan formulir jenis file_upload. Pengunjung yang belum login tidak pernah diizinkan mengunggah file.",
    },
    "forms.upload.maxBytes": {
      label: "Ukuran maksimum file yang diunggah di formulir (byte)",
      description: "Ukuran maksimum satu file yang diunggah untuk pertanyaan file_upload. Defaultnya 10 MB (10485760 byte).",
    },
    "forms.retention.defaultDays": {
      label: "Masa penyimpanan jawaban default (hari)",
      description: "Lama penyimpanan jawaban formulir dan file unggahan sebelum kebijakan retensi berlaku. Defaultnya 365 hari.",
    },
    "forms.public.rateLimitPerIpPerMinute": {
      label: "Pengiriman formulir publik per IP per menit",
      description: "Batas pengiriman tanpa login dari satu alamat IP klien ke formulir publik yang sama dalam setiap interval satu menit.",
    },
    "forms.public.rateLimitPerFormPerMinute": {
      label: "Total pengiriman per formulir publik per menit",
      description: "Batas total pengiriman tanpa login yang diterima satu formulir publik dalam setiap interval satu menit.",
    },
    "forms.public.challengeAfter": {
      label: "Ambang verifikasi lokal formulir publik",
      description: "Setelah jumlah pengiriman dari IP yang sama ke formulir publik yang sama dalam satu menit mencapai angka ini, pengguna harus menyelesaikan soal hitung bawaan. Tidak perlu CAPTCHA eksternal.",
    },
  },
  "vi-VN": {
    "forms.public.allowed": {
      label: "Cho phép biểu mẫu công khai (bất kỳ ai có liên kết)",
      description: "Cho phép người chỉnh sửa công khai biểu mẫu cho khách chưa đăng nhập hoặc không có tài khoản. Mặc định chỉ thành viên được cấp quyền trong tổ chức mới có thể trả lời. Nhãn nhạy cảm cấm chia sẻ ra ngoài luôn chặn việc công khai.",
    },
    "forms.anonymous.allowed": {
      label: "Cho phép biểu mẫu nội bộ ẩn danh",
      description: "Cho phép thành viên tạo biểu mẫu nội bộ ẩn danh. Người trả lời phải đăng nhập và HMAC giới hạn mỗi người một lần gửi. Người xem câu trả lời không thấy danh tính người gửi.",
    },
    "forms.externalUploads.allowed": {
      label: "Cho phép khách bên ngoài tải tệp lên biểu mẫu",
      description: "Cho phép tài khoản khách tải tệp lên trong câu hỏi loại file_upload. Khách chưa đăng nhập luôn bị chặn tải tệp lên.",
    },
    "forms.upload.maxBytes": {
      label: "Kích thước tối đa mỗi tệp tải lên biểu mẫu (byte)",
      description: "Kích thước tối đa mỗi tệp tải lên để trả lời câu hỏi file_upload. Mặc định là 10 MB (10485760 byte).",
    },
    "forms.retention.defaultDays": {
      label: "Thời gian lưu câu trả lời mặc định (ngày)",
      description: "Số ngày lưu câu trả lời biểu mẫu và tệp tải lên kèm theo trước khi áp dụng chính sách lưu giữ. Mặc định 365 ngày.",
    },
    "forms.public.rateLimitPerIpPerMinute": {
      label: "Lượt gửi biểu mẫu công khai trên mỗi IP mỗi phút",
      description: "Số lượt gửi không đăng nhập tối đa từ cùng một địa chỉ IP máy khách đến cùng một biểu mẫu công khai trong mỗi khoảng một phút.",
    },
    "forms.public.rateLimitPerFormPerMinute": {
      label: "Tổng lượt gửi trên mỗi biểu mẫu công khai mỗi phút",
      description: "Tổng số lượt gửi không đăng nhập tối đa mà một biểu mẫu công khai chấp nhận trong mỗi khoảng một phút.",
    },
    "forms.public.challengeAfter": {
      label: "Ngưỡng xác minh cục bộ cho biểu mẫu công khai",
      description: "Sau số lượt gửi này từ cùng một IP tới cùng biểu mẫu công khai trong một phút, người gửi phải giải phép tính xác minh tích hợp. Không cần dịch vụ CAPTCHA bên ngoài.",
    },
  },
  "ar-SA": {
    "forms.public.allowed": {
      label: "السماح بالنماذج العامة (أي شخص لديه الرابط)",
      description: "اسمح للمحرّرين بنشر النماذج للزوار دون تسجيل الدخول أو امتلاك حساب. افتراضيًا لا يجيب إلا الأعضاء المخوّلون داخل المؤسسة. تمنع تصنيفات الحساسية التي تحظر المشاركة الخارجية النشر العام دائمًا.",
    },
    "forms.anonymous.allowed": {
      label: "السماح بنماذج داخلية مجهولة الهوية",
      description: "اسمح للأعضاء بإنشاء نماذج داخلية مجهولة الهوية. يضمن تسجيل الدخول والتحقق باستخدام HMAC ردًا واحدًا لكل شخص. لا يرى قارئو الردود هوية المجيبين.",
    },
    "forms.externalUploads.allowed": {
      label: "السماح للضيوف الخارجيين برفع الملفات في النماذج",
      description: "اسمح لحسابات الضيوف برفع الملفات في أسئلة النماذج من النوع file_upload. لا يمكن للزوار رفع ملفات دون تسجيل الدخول بأي حال.",
    },
    "forms.upload.maxBytes": {
      label: "أقصى حجم للملف المرفوع في النموذج (بايت)",
      description: "أقصى حجم لملف واحد يرفعه المجيب في سؤال file_upload. القيمة الافتراضية 10 MB (10485760 بايت).",
    },
    "forms.retention.defaultDays": {
      label: "مدة الاحتفاظ الافتراضية بالردود (أيام)",
      description: "عدد أيام الاحتفاظ بردود النماذج والملفات المرفوعة معها قبل تطبيق سياسات الاحتفاظ. المدة الافتراضية 365 يومًا.",
    },
    "forms.public.rateLimitPerIpPerMinute": {
      label: "إرسالات النموذج العام لكل عنوان IP في الدقيقة",
      description: "أقصى عدد للردود المُرسلة دون تسجيل الدخول من عنوان IP واحد للعميل إلى النموذج العام نفسه خلال كل فترة من دقيقة واحدة.",
    },
    "forms.public.rateLimitPerFormPerMinute": {
      label: "إجمالي الإرسالات لكل نموذج عام في الدقيقة",
      description: "الحد الأقصى لإجمالي الردود التي يقبلها نموذج عام واحد دون تسجيل الدخول خلال كل فترة من دقيقة واحدة.",
    },
    "forms.public.challengeAfter": {
      label: "حد تفعيل التحقق المحلي في النموذج العام",
      description: "عند بلوغ هذا العدد من الإرسالات خلال دقيقة من عنوان IP نفسه إلى النموذج العام نفسه، يلزم حل المسألة الحسابية المدمجة للتحقق. لا حاجة إلى خدمة CAPTCHA خارجية.",
    },
  },
  "fa-IR": {
    "forms.public.allowed": {
      label: "اجازه انتشار فرم عمومی (هر کسی که پیوند را دارد)",
      description: "به ویرایشگران اجازه دهید فرم‌ها را برای بازدیدکنندگان واردنشده یا بدون حساب عمومی کنند. به‌طور پیش‌فرض فقط اعضای مجاز سازمان می‌توانند پاسخ دهند. برچسب حساسیت منع‌کننده هم‌رسانی بیرونی همیشه دسترسی عمومی را مسدود می‌کند.",
    },
    "forms.anonymous.allowed": {
      label: "اجازه ایجاد فرم‌های داخلی ناشناس",
      description: "به اعضا اجازه ایجاد فرم داخلی ناشناس بدهید. ورود و بررسی HMAC پاسخ‌ها را به یک پاسخ برای هر نفر محدود می‌کند. خوانندگان پاسخ‌ها هویت پاسخ‌دهندگان را نمی‌بینند.",
    },
    "forms.externalUploads.allowed": {
      label: "اجازه بارگذاری فایل در فرم‌ها به مهمانان بیرونی",
      description: "به حساب‌های مهمان اجازه دهید در پرسش‌های نوع file_upload فایل بارگذاری کنند. بازدیدکنندگان بدون ورود هرگز نمی‌توانند فایل بارگذاری کنند.",
    },
    "forms.upload.maxBytes": {
      label: "حداکثر اندازه فایل بارگذاری‌شده در فرم (بایت)",
      description: "حداکثر اندازه هر فایل بارگذاری‌شده در پاسخ به پرسش file_upload. پیش‌فرض 10 MB (10485760 بایت) است.",
    },
    "forms.retention.defaultDays": {
      label: "مدت پیش‌فرض نگهداری پاسخ‌ها (روز)",
      description: "تعداد روزهای نگهداری پاسخ‌های فرم و فایل‌های بارگذاری‌شده همراه آن‌ها پیش از اعمال سیاست‌های نگهداری. پیش‌فرض 365 روز است.",
    },
    "forms.public.rateLimitPerIpPerMinute": {
      label: "ارسال فرم عمومی به‌ازای هر IP در دقیقه",
      description: "حداکثر تعداد ارسال‌های بدون ورود از یک نشانی IP کارخواه به یک فرم عمومی در هر بازه یک‌دقیقه‌ای.",
    },
    "forms.public.rateLimitPerFormPerMinute": {
      label: "مجموع ارسال‌ها برای هر فرم عمومی در دقیقه",
      description: "حداکثر مجموع ارسال‌های بدون ورود که یک فرم عمومی در هر بازه یک‌دقیقه‌ای می‌پذیرد.",
    },
    "forms.public.challengeAfter": {
      label: "آستانه تأیید محلی فرم عمومی",
      description: "پس از این تعداد ارسال از یک IP به یک فرم عمومی در یک دقیقه، حل مسئله حسابی داخلی برای تأیید الزامی است. به سرویس خارجی CAPTCHA نیازی نیست.",
    },
  },
} satisfies Record<string, typeof zhCN>;
