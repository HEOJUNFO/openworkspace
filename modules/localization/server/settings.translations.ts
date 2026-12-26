import zhCN from "./settings.zh-CN.ts";

export default {
  "zh-CN": zhCN,
  "zh-TW": {
    "localization.allowedUiLocales": {
      label: "可用的介面語言",
      description: "以語言標記清單指定使用者可選擇的語言。",
    },
    "localization.catalogMode": {
      label: "語言套件來源",
      description: "使用內建語言套件時，貴組織可以修改已通過審校的語言譯文。使用受管理的語言套件時，貴組織還可以為待審校的語言發布譯文。",
      options: { "bundled": "內建語言套件", "managed": "受管理的語言套件" },
    },
    "localization.fallbackUiLocale": {
      label: "備用語言",
      description: "要求的介面語言無法使用時，改用此語言。",
    },
    "localization.currencyDisplay": {
      label: "貨幣顯示方式",
      description: "設定金額原始幣別的顯示方式，不會換算金額。",
      options: { "symbol": "貨幣符號", "code": "貨幣代碼", "name": "貨幣名稱", "narrowSymbol": "簡短貨幣符號" },
    },
    "localization.defaultCurrency": {
      label: "預設幣別",
      description: "新申請、表單和簽核範本一開始使用的幣別。未選擇時，依格式地區決定。現有金額的幣別不變。",
    },
    "localization.followDevice": {
      label: "跟隨這部裝置的時區",
      description: "在組織允許時，以裝置的時區顯示個人內容。",
    },
    "localization.formatLocale": {
      label: "格式地區",
      description: "數字、日期和其他值的格式慣例。未選擇時，依每個人的介面語言。",
    },
    "localization.timeZone": {
      label: "時區",
      description: "用於顯示時間及做為新內容預設值的 IANA 時區。",
    },
    "localization.uiLocale": {
      label: "介面語言",
      description: "選單與訊息使用的語言。",
    },
  },
  "zh-HK": {
    "localization.allowedUiLocales": {
      label: "可用的介面語言",
      description: "以語言標籤清單指定用戶可選擇的語言。",
    },
    "localization.catalogMode": {
      label: "語言套件來源",
      description: "使用內置語言套件時，機構可修改已通過審校的語言譯文。使用受管理的語言套件時，機構亦可為待審校的語言發佈譯文。",
      options: { "bundled": "內置語言套件", "managed": "受管理的語言套件" },
    },
    "localization.fallbackUiLocale": {
      label: "後備語言",
      description: "所選介面語言無法使用時，改用此語言。",
    },
    "localization.currencyDisplay": {
      label: "貨幣顯示方式",
      description: "設定金額原有貨幣的顯示方式，不會換算金額。",
      options: { "symbol": "貨幣符號", "code": "貨幣代碼", "name": "貨幣名稱", "narrowSymbol": "簡短貨幣符號" },
    },
    "localization.defaultCurrency": {
      label: "預設貨幣",
      description: "新申請、表格和審批範本開始時使用的貨幣。未選擇時，按格式地區決定。現有金額的貨幣不變。",
    },
    "localization.followDevice": {
      label: "跟隨此裝置的時區",
      description: "如機構允許，以裝置的時區顯示個人內容。",
    },
    "localization.formatLocale": {
      label: "格式地區",
      description: "數字、日期和其他值的格式慣例。未選擇時，跟隨每個人的介面語言。",
    },
    "localization.timeZone": {
      label: "時區",
      description: "用於顯示時間及作為新內容預設值的 IANA 時區。",
    },
    "localization.uiLocale": {
      label: "介面語言",
      description: "選單及訊息使用的語言。",
    },
  },
  "ja-JP": {
    "localization.allowedUiLocales": {
      label: "利用可能な表示言語",
      description: "利用者が選べる言語を言語タグの一覧で指定します。",
    },
    "localization.catalogMode": {
      label: "言語パックの提供元",
      description: "同梱パックを使用する場合、組織は校閲済みの言語の訳文を編集できます。管理対象パックを使用する場合、組織は校閲待ちの言語の訳文も公開できます。",
      options: { "bundled": "同梱パック", "managed": "管理対象パック" },
    },
    "localization.fallbackUiLocale": {
      label: "代替言語",
      description: "指定した表示言語を利用できないときに使う言語です。",
    },
    "localization.currencyDisplay": {
      label: "通貨の表示",
      description: "元の通貨の表示方法です。金額の換算は行いません。",
      options: { "symbol": "通貨記号", "code": "通貨コード", "name": "通貨名", "narrowSymbol": "短い通貨記号" },
    },
    "localization.defaultCurrency": {
      label: "既定の通貨",
      description: "新しい申請、フォーム、承認テンプレートで最初に使う通貨です。選択するまでは書式の地域に従います。既存の金額の通貨は変わりません。",
    },
    "localization.followDevice": {
      label: "このデバイスのタイムゾーンに合わせる",
      description: "組織が許可している場合、自分の画面ではデバイスのタイムゾーンで時刻を表示します。",
    },
    "localization.formatLocale": {
      label: "書式の地域",
      description: "数値、日付などの表示規則。選択するまでは、各自の表示言語に合わせます。",
    },
    "localization.timeZone": {
      label: "タイムゾーン",
      description: "時刻の表示と新規作成時の既定値に使う IANA タイムゾーンです。",
    },
    "localization.uiLocale": {
      label: "表示言語",
      description: "メニューとメッセージの表示言語です。",
    },
  },
  "ko-KR": {
    "localization.allowedUiLocales": {
      label: "사용 가능한 인터페이스 언어",
      description: "사용자가 선택할 수 있는 언어를 언어 태그 목록으로 지정합니다.",
    },
    "localization.catalogMode": {
      label: "언어 팩 출처",
      description: "기본 제공 팩을 사용하면 조직에서 검토가 끝난 언어의 번역을 수정할 수 있습니다. 관리형 팩을 사용하면 조직에서 검토 대기 중인 언어의 번역도 게시할 수 있습니다.",
      options: { "bundled": "기본 제공 팩", "managed": "관리형 팩" },
    },
    "localization.fallbackUiLocale": {
      label: "대체 언어",
      description: "요청한 인터페이스 언어를 사용할 수 없을 때 대신 사용할 언어입니다.",
    },
    "localization.currencyDisplay": {
      label: "통화 표시",
      description: "원래 통화를 표시하는 방식입니다. 금액은 환산하지 않습니다.",
      options: { "symbol": "통화 기호", "code": "통화 코드", "name": "통화 이름", "narrowSymbol": "짧은 통화 기호" },
    },
    "localization.defaultCurrency": {
      label: "기본 통화",
      description: "새 요청, 양식, 승인 템플릿에서 처음 사용하는 통화입니다. 선택하기 전에는 지역 형식을 따릅니다. 기존 금액의 통화는 바뀌지 않습니다.",
    },
    "localization.followDevice": {
      label: "이 기기의 시간대 사용",
      description: "조직에서 허용하면 내 화면에 기기 시간대로 시간을 표시합니다.",
    },
    "localization.formatLocale": {
      label: "지역 형식",
      description: "숫자, 날짜 등 값의 표시 규칙입니다. 선택하기 전에는 각자의 인터페이스 언어를 따릅니다.",
    },
    "localization.timeZone": {
      label: "시간대",
      description: "시간 표시에 사용되며 새 작업의 기본값으로 지정되는 IANA 시간대입니다.",
    },
    "localization.uiLocale": {
      label: "인터페이스 언어",
      description: "메뉴와 메시지에 사용되는 언어입니다.",
    },
  },
  "fr-FR": {
    "localization.allowedUiLocales": {
      label: "Langues d’interface disponibles",
      description: "Liste des balises de langue que les utilisateurs peuvent choisir.",
    },
    "localization.catalogMode": {
      label: "Source des packs linguistiques",
      description: "Avec les packs inclus, votre organisation peut modifier les traductions des langues déjà révisées. Avec les packs gérés, votre organisation peut aussi publier des traductions pour les langues en attente de révision.",
      options: { "bundled": "Packs inclus", "managed": "Packs gérés" },
    },
    "localization.fallbackUiLocale": {
      label: "Langue de secours",
      description: "Langue utilisée lorsque la langue d’interface demandée n’est pas disponible.",
    },
    "localization.currencyDisplay": {
      label: "Affichage de la devise",
      description: "Mode d’affichage de la devise d’origine, sans conversion des montants.",
      options: { "symbol": "Symbole", "code": "Code de la devise", "name": "Nom de la devise", "narrowSymbol": "Symbole court" },
    },
    "localization.defaultCurrency": {
      label: "Devise par défaut",
      description: "Devise de départ des nouvelles demandes, des nouveaux formulaires et des nouveaux modèles d’approbation. Tant que vous n’en choisissez pas, elle suit la région des formats. Les montants existants gardent leur devise.",
    },
    "localization.followDevice": {
      label: "Suivre le fuseau horaire de cet appareil",
      description: "Utiliser le fuseau horaire de l’appareil pour votre affichage si votre organisation le permet.",
    },
    "localization.formatLocale": {
      label: "Région des formats",
      description: "Conventions pour les nombres, les dates et les autres valeurs mises en forme. Tant qu’aucune région n’est choisie, elles suivent la langue d’interface de chaque personne.",
    },
    "localization.timeZone": {
      label: "Fuseau horaire",
      description: "Fuseau horaire IANA utilisé pour afficher les heures et par défaut pour tout nouveau contenu.",
    },
    "localization.uiLocale": {
      label: "Langue de l’interface",
      description: "Langue des menus et des messages.",
    },
  },
  "de-DE": {
    "localization.allowedUiLocales": {
      label: "Verfügbare Oberflächensprachen",
      description: "Liste der Sprachkennungen für die Sprachen, die zur Auswahl stehen.",
    },
    "localization.catalogMode": {
      label: "Quelle der Sprachpakete",
      description: "Bei mitgelieferten Paketen kann Ihre Organisation die Übersetzungen bereits geprüfter Sprachen bearbeiten. Bei verwalteten Paketen kann Ihre Organisation auch Übersetzungen für Sprachen veröffentlichen, deren Prüfung noch aussteht.",
      options: { "bundled": "Mitgelieferte Pakete", "managed": "Verwaltete Pakete" },
    },
    "localization.fallbackUiLocale": {
      label: "Ersatzsprache",
      description: "Diese Sprache wird verwendet, wenn die gewünschte Oberflächensprache nicht verfügbar ist.",
    },
    "localization.currencyDisplay": {
      label: "Währungsanzeige",
      description: "Legt fest, wie die ursprüngliche Währung angezeigt wird. Beträge werden nicht umgerechnet.",
      options: { "symbol": "Währungssymbol", "code": "Währungscode", "name": "Währungsname", "narrowSymbol": "Kurzes Währungssymbol" },
    },
    "localization.defaultCurrency": {
      label: "Standardwährung",
      description: "Die Währung, mit der neue Anträge, Formulare und Genehmigungsvorlagen beginnen. Solange Sie keine auswählen, richtet sie sich nach der Region für Formate. Vorhandene Beträge behalten ihre Währung.",
    },
    "localization.followDevice": {
      label: "Zeitzone dieses Geräts übernehmen",
      description: "Wenn die Organisation es erlaubt, wird die Zeitzone des Geräts für die persönliche Anzeige verwendet.",
    },
    "localization.formatLocale": {
      label: "Region für Formate",
      description: "Konventionen für Zahlen, Datumsangaben und andere formatierte Werte. Solange nichts gewählt ist, richten sie sich nach der Oberflächensprache der jeweiligen Person.",
    },
    "localization.timeZone": {
      label: "Zeitzone",
      description: "IANA-Zeitzone für die Zeitanzeige und als Standard für neue Inhalte.",
    },
    "localization.uiLocale": {
      label: "Oberflächensprache",
      description: "Sprache für Menüs und Meldungen.",
    },
  },
  "es-ES": {
    "localization.allowedUiLocales": {
      label: "Idiomas disponibles para la interfaz",
      description: "Lista de etiquetas de los idiomas que los usuarios pueden elegir.",
    },
    "localization.catalogMode": {
      label: "Origen de los paquetes de idioma",
      description: "Con los paquetes incluidos, tu organización puede editar las traducciones de los idiomas revisados. Con los paquetes administrados, tu organización también puede publicar traducciones de los idiomas pendientes de revisión.",
      options: { "bundled": "Paquetes incluidos", "managed": "Paquetes administrados" },
    },
    "localization.fallbackUiLocale": {
      label: "Idioma alternativo",
      description: "Idioma que se usa cuando el solicitado para la interfaz no está disponible.",
    },
    "localization.currencyDisplay": {
      label: "Visualización de la moneda",
      description: "Cómo se muestra la moneda original de un importe. No se convierten los importes.",
      options: { "symbol": "Símbolo", "code": "Código de moneda", "name": "Nombre de la moneda", "narrowSymbol": "Símbolo corto" },
    },
    "localization.defaultCurrency": {
      label: "Moneda predeterminada",
      description: "La moneda inicial de las nuevas solicitudes, formularios y plantillas de aprobación. Mientras no elijas una, sigue la región de formato. Los importes existentes conservan su moneda.",
    },
    "localization.followDevice": {
      label: "Usar la zona horaria de este dispositivo",
      description: "Usa la zona horaria del dispositivo en tu vista personal si la organización lo permite.",
    },
    "localization.formatLocale": {
      label: "Región de formato",
      description: "Convenciones para números, fechas y otros valores con formato. Mientras no se elija ninguna, siguen el idioma de la interfaz de cada persona.",
    },
    "localization.timeZone": {
      label: "Zona horaria",
      description: "Zona horaria de IANA para mostrar las horas y usarla de forma predeterminada al crear contenido.",
    },
    "localization.uiLocale": {
      label: "Idioma de la interfaz",
      description: "Idioma de los menús y mensajes.",
    },
  },
  "ca-ES": {
    "localization.allowedUiLocales": {
      label: "Idiomes disponibles per a la interfície",
      description: "Llista d’etiquetes dels idiomes que poden triar els usuaris.",
    },
    "localization.catalogMode": {
      label: "Origen dels paquets d’idioma",
      description: "Amb els paquets inclosos, la vostra organització pot editar les traduccions dels idiomes revisats. Amb els paquets gestionats, la vostra organització també pot publicar traduccions dels idiomes pendents de revisió.",
      options: { "bundled": "Paquets inclosos", "managed": "Paquets gestionats" },
    },
    "localization.fallbackUiLocale": {
      label: "Idioma alternatiu",
      description: "Idioma que s’utilitza quan el demanat per a la interfície no està disponible.",
    },
    "localization.currencyDisplay": {
      label: "Visualització de la moneda",
      description: "Com es mostra la moneda original d’un import. No es converteixen els imports.",
      options: { "symbol": "Símbol", "code": "Codi de moneda", "name": "Nom de la moneda", "narrowSymbol": "Símbol curt" },
    },
    "localization.defaultCurrency": {
      label: "Moneda predeterminada",
      description: "La moneda inicial de les noves sol·licituds, formularis i plantilles d’aprovació. Mentre no en triïs cap, segueix la regió de format. Els imports existents conserven la seva moneda.",
    },
    "localization.followDevice": {
      label: "Segueix el fus horari d’aquest dispositiu",
      description: "Fes servir el fus horari del dispositiu a la vista personal quan l’organització ho permeti.",
    },
    "localization.formatLocale": {
      label: "Regió de format",
      description: "Convencions per a nombres, dates i altres valors amb format. Mentre no se’n triï cap, segueixen la llengua de la interfície de cada persona.",
    },
    "localization.timeZone": {
      label: "Fus horari",
      description: "Fus horari de la IANA per mostrar les hores i com a valor predeterminat per al contingut nou.",
    },
    "localization.uiLocale": {
      label: "Idioma de la interfície",
      description: "Idioma dels menús i els missatges.",
    },
  },
  "it-IT": {
    "localization.allowedUiLocales": {
      label: "Lingue dell’interfaccia disponibili",
      description: "Elenco dei tag delle lingue che gli utenti possono scegliere.",
    },
    "localization.catalogMode": {
      label: "Origine dei pacchetti di lingue",
      description: "Con i pacchetti inclusi, la tua organizzazione può modificare le traduzioni delle lingue già revisionate. Con i pacchetti gestiti, la tua organizzazione può anche pubblicare traduzioni per le lingue in attesa di revisione.",
      options: { "bundled": "Pacchetti inclusi", "managed": "Pacchetti gestiti" },
    },
    "localization.fallbackUiLocale": {
      label: "Lingua di riserva",
      description: "Lingua da usare quando la lingua richiesta per l’interfaccia non è disponibile.",
    },
    "localization.currencyDisplay": {
      label: "Visualizzazione della valuta",
      description: "Come mostrare la valuta originale di un importo. Gli importi non vengono convertiti.",
      options: { "symbol": "Simbolo", "code": "Codice valuta", "name": "Nome valuta", "narrowSymbol": "Simbolo breve" },
    },
    "localization.defaultCurrency": {
      label: "Valuta predefinita",
      description: "La valuta iniziale di nuove richieste, nuovi moduli e nuovi modelli di approvazione. Finché non ne scegli una, segue l’area geografica per i formati. Gli importi esistenti mantengono la propria valuta.",
    },
    "localization.followDevice": {
      label: "Usa il fuso orario del dispositivo",
      description: "Usa il fuso orario del dispositivo nella tua vista personale se l’organizzazione lo consente.",
    },
    "localization.formatLocale": {
      label: "Area geografica per i formati",
      description: "Convenzioni per numeri, date e altri valori formattati. Finché non se ne sceglie una, seguono la lingua dell’interfaccia di ogni persona.",
    },
    "localization.timeZone": {
      label: "Fuso orario",
      description: "Fuso orario IANA per la visualizzazione degli orari e come impostazione predefinita per i nuovi contenuti.",
    },
    "localization.uiLocale": {
      label: "Lingua dell’interfaccia",
      description: "Lingua dei menu e dei messaggi.",
    },
  },
  "pt-BR": {
    "localization.allowedUiLocales": {
      label: "Idiomas disponíveis para a interface",
      description: "Lista de tags dos idiomas que os usuários podem escolher.",
    },
    "localization.catalogMode": {
      label: "Origem dos pacotes de idiomas",
      description: "Com os pacotes incluídos, sua organização pode editar as traduções dos idiomas já revisados. Com os pacotes gerenciados, sua organização também pode publicar traduções dos idiomas que aguardam revisão.",
      options: { "bundled": "Pacotes incluídos", "managed": "Pacotes gerenciados" },
    },
    "localization.fallbackUiLocale": {
      label: "Idioma alternativo",
      description: "Idioma usado quando o idioma solicitado para a interface não está disponível.",
    },
    "localization.currencyDisplay": {
      label: "Exibição de moeda",
      description: "Como mostrar a moeda original de um valor. Os valores não são convertidos.",
      options: { "symbol": "Símbolo", "code": "Código da moeda", "name": "Nome da moeda", "narrowSymbol": "Símbolo curto" },
    },
    "localization.defaultCurrency": {
      label: "Moeda padrão",
      description: "A moeda inicial de novas solicitações, formulários e modelos de aprovação. Enquanto você não escolher uma, ela segue a região dos formatos. Os valores existentes mantêm a moeda deles.",
    },
    "localization.followDevice": {
      label: "Usar o fuso horário deste dispositivo",
      description: "Use o fuso horário do dispositivo na sua visualização quando a organização permitir.",
    },
    "localization.formatLocale": {
      label: "Região dos formatos",
      description: "Convenções para números, datas e outros valores formatados. Até que uma seja escolhida, elas seguem o idioma da interface de cada pessoa.",
    },
    "localization.timeZone": {
      label: "Fuso horário",
      description: "Fuso horário da IANA usado para exibir horas e como padrão para novos conteúdos.",
    },
    "localization.uiLocale": {
      label: "Idioma da interface",
      description: "Idioma dos menus e das mensagens.",
    },
  },
  "ru-RU": {
    "localization.allowedUiLocales": {
      label: "Доступные языки интерфейса",
      description: "Список языковых тегов для языков, доступных пользователям.",
    },
    "localization.catalogMode": {
      label: "Источник языковых пакетов",
      description: "При использовании встроенных пакетов организация может редактировать переводы для языков, прошедших проверку. При использовании управляемых пакетов организация также может публиковать переводы для языков, ожидающих проверки.",
      options: { "bundled": "Встроенные пакеты", "managed": "Управляемые пакеты" },
    },
    "localization.fallbackUiLocale": {
      label: "Запасной язык",
      description: "Язык, который используется, если запрошенный язык интерфейса недоступен.",
    },
    "localization.currencyDisplay": {
      label: "Отображение валюты",
      description: "Как показывать исходную валюту суммы. Суммы не пересчитываются.",
      options: { "symbol": "Символ валюты", "code": "Код валюты", "name": "Название валюты", "narrowSymbol": "Краткий символ валюты" },
    },
    "localization.defaultCurrency": {
      label: "Валюта по умолчанию",
      description: "Валюта, с которой начинаются новые заявки, формы и шаблоны согласования. Пока вы её не выбрали, она определяется регионом форматов. Валюта существующих сумм не меняется.",
    },
    "localization.followDevice": {
      label: "Использовать часовой пояс устройства",
      description: "Если организация разрешает, показывать время в вашем интерфейсе по часовому поясу устройства.",
    },
    "localization.formatLocale": {
      label: "Регион форматов",
      description: "Правила записи чисел, дат и других значений. Пока регион не выбран, они следуют языку интерфейса каждого человека.",
    },
    "localization.timeZone": {
      label: "Часовой пояс",
      description: "Часовой пояс IANA для отображения времени и по умолчанию для новых материалов.",
    },
    "localization.uiLocale": {
      label: "Язык интерфейса",
      description: "Язык меню и сообщений.",
    },
  },
  "pl-PL": {
    "localization.allowedUiLocales": {
      label: "Dostępne języki interfejsu",
      description: "Lista znaczników języków, które użytkownicy mogą wybrać.",
    },
    "localization.catalogMode": {
      label: "Źródło pakietów językowych",
      description: "W przypadku pakietów wbudowanych organizacja może edytować tłumaczenia w językach, które przeszły weryfikację. W przypadku pakietów zarządzanych organizacja może też publikować tłumaczenia w językach oczekujących na weryfikację.",
      options: { "bundled": "Pakiety wbudowane", "managed": "Pakiety zarządzane" },
    },
    "localization.fallbackUiLocale": {
      label: "Język zastępczy",
      description: "Język używany, gdy wybrany język interfejsu jest niedostępny.",
    },
    "localization.currencyDisplay": {
      label: "Wyświetlanie waluty",
      description: "Sposób wyświetlania pierwotnej waluty kwoty. Kwoty nie są przeliczane.",
      options: { "symbol": "Symbol waluty", "code": "Kod waluty", "name": "Nazwa waluty", "narrowSymbol": "Krótki symbol waluty" },
    },
    "localization.defaultCurrency": {
      label: "Waluta domyślna",
      description: "Waluta początkowa nowych wniosków, formularzy i szablonów zatwierdzania. Dopóki jej nie wybierzesz, wynika z regionu formatowania. Istniejące kwoty zachowują swoją walutę.",
    },
    "localization.followDevice": {
      label: "Używaj strefy czasowej tego urządzenia",
      description: "Jeśli organizacja na to pozwala, wyświetlaj czas w widoku osobistym według strefy czasowej urządzenia.",
    },
    "localization.formatLocale": {
      label: "Region formatowania",
      description: "Zasady zapisu liczb, dat i innych wartości. Dopóki nic nie wybrano, zależą od języka interfejsu danej osoby.",
    },
    "localization.timeZone": {
      label: "Strefa czasowa",
      description: "Strefa czasowa IANA używana do wyświetlania czasu i domyślnie przy tworzeniu nowych treści.",
    },
    "localization.uiLocale": {
      label: "Język interfejsu",
      description: "Język menu i komunikatów.",
    },
  },
  "sk-SK": {
    "localization.allowedUiLocales": {
      label: "Dostupné jazyky rozhrania",
      description: "Zoznam značiek jazykov, ktoré si používatelia môžu vybrať.",
    },
    "localization.catalogMode": {
      label: "Zdroj jazykových balíkov",
      description: "Pri vstavaných balíkoch môže vaša organizácia upravovať preklady pre už skontrolované jazyky. Pri spravovaných balíkoch môže vaša organizácia zverejňovať preklady aj pre jazyky čakajúce na kontrolu.",
      options: { "bundled": "Vstavané balíky", "managed": "Spravované balíky" },
    },
    "localization.fallbackUiLocale": {
      label: "Náhradný jazyk",
      description: "Jazyk, ktorý sa použije, keď požadovaný jazyk rozhrania nie je dostupný.",
    },
    "localization.currencyDisplay": {
      label: "Zobrazenie meny",
      description: "Spôsob zobrazenia pôvodnej meny sumy. Sumy sa neprepočítavajú.",
      options: { "symbol": "Symbol meny", "code": "Kód meny", "name": "Názov meny", "narrowSymbol": "Krátky symbol meny" },
    },
    "localization.defaultCurrency": {
      label: "Predvolená mena",
      description: "Mena, s ktorou začínajú nové žiadosti, formuláre a šablóny schvaľovania. Kým si nejakú nevyberiete, riadi sa oblasťou formátovania. Existujúce sumy si ponechajú svoju menu.",
    },
    "localization.followDevice": {
      label: "Použiť časové pásmo tohto zariadenia",
      description: "Ak to organizácia povoľuje, v osobnom zobrazení sa použije časové pásmo zariadenia.",
    },
    "localization.formatLocale": {
      label: "Oblasť formátovania",
      description: "Pravidlá zápisu čísel, dátumov a iných hodnôt. Kým sa nevyberú, riadia sa jazykom rozhrania každého človeka.",
    },
    "localization.timeZone": {
      label: "Časové pásmo",
      description: "Časové pásmo IANA na zobrazenie času a ako predvolené pre nový obsah.",
    },
    "localization.uiLocale": {
      label: "Jazyk rozhrania",
      description: "Jazyk ponúk a správ.",
    },
  },
  "id-ID": {
    "localization.allowedUiLocales": {
      label: "Bahasa antarmuka yang tersedia",
      description: "Daftar tag bahasa yang dapat dipilih pengguna.",
    },
    "localization.catalogMode": {
      label: "Sumber paket bahasa",
      description: "Dengan paket bawaan, organisasi Anda dapat mengedit terjemahan untuk bahasa yang sudah ditinjau. Dengan paket terkelola, organisasi Anda juga dapat menerbitkan terjemahan untuk bahasa yang menunggu peninjauan.",
      options: { "bundled": "Paket bawaan", "managed": "Paket terkelola" },
    },
    "localization.fallbackUiLocale": {
      label: "Bahasa pengganti",
      description: "Bahasa yang digunakan jika bahasa antarmuka yang diminta tidak tersedia.",
    },
    "localization.currencyDisplay": {
      label: "Tampilan mata uang",
      description: "Cara menampilkan mata uang asli suatu nilai. Nilai tidak dikonversi.",
      options: { "symbol": "Simbol", "code": "Kode mata uang", "name": "Nama mata uang", "narrowSymbol": "Simbol singkat" },
    },
    "localization.defaultCurrency": {
      label: "Mata uang default",
      description: "Mata uang awal untuk permintaan, formulir, dan templat persetujuan baru. Sebelum Anda memilihnya, mata uang mengikuti wilayah format. Nilai yang sudah ada tetap memakai mata uangnya.",
    },
    "localization.followDevice": {
      label: "Ikuti zona waktu perangkat ini",
      description: "Gunakan zona waktu perangkat untuk tampilan pribadi jika diizinkan organisasi.",
    },
    "localization.formatLocale": {
      label: "Wilayah format",
      description: "Aturan penulisan angka, tanggal, dan nilai lain. Sebelum dipilih, aturan ini mengikuti bahasa antarmuka setiap orang.",
    },
    "localization.timeZone": {
      label: "Zona waktu",
      description: "Zona waktu IANA untuk menampilkan waktu dan sebagai default untuk konten baru.",
    },
    "localization.uiLocale": {
      label: "Bahasa antarmuka",
      description: "Bahasa untuk menu dan pesan.",
    },
  },
  "vi-VN": {
    "localization.allowedUiLocales": {
      label: "Ngôn ngữ giao diện có sẵn",
      description: "Danh sách thẻ ngôn ngữ mà người dùng có thể chọn.",
    },
    "localization.catalogMode": {
      label: "Nguồn gói ngôn ngữ",
      description: "Khi dùng gói tích hợp, tổ chức của bạn có thể chỉnh sửa bản dịch cho các ngôn ngữ đã được duyệt. Khi dùng gói được quản lý, tổ chức của bạn cũng có thể xuất bản bản dịch cho các ngôn ngữ đang chờ duyệt.",
      options: { "bundled": "Gói tích hợp", "managed": "Gói được quản lý" },
    },
    "localization.fallbackUiLocale": {
      label: "Ngôn ngữ dự phòng",
      description: "Ngôn ngữ được dùng khi ngôn ngữ giao diện yêu cầu không có sẵn.",
    },
    "localization.currencyDisplay": {
      label: "Cách hiển thị tiền tệ",
      description: "Cách hiển thị đơn vị tiền tệ gốc của số tiền. Số tiền không được quy đổi.",
      options: { "symbol": "Ký hiệu", "code": "Mã tiền tệ", "name": "Tên đơn vị tiền tệ", "narrowSymbol": "Ký hiệu ngắn" },
    },
    "localization.defaultCurrency": {
      label: "Đơn vị tiền tệ mặc định",
      description: "Đơn vị tiền tệ ban đầu của yêu cầu, biểu mẫu và mẫu phê duyệt mới. Khi bạn chưa chọn, đơn vị này theo khu vực định dạng. Các số tiền hiện có giữ nguyên đơn vị tiền tệ.",
    },
    "localization.followDevice": {
      label: "Theo múi giờ của thiết bị này",
      description: "Dùng múi giờ của thiết bị cho chế độ xem cá nhân khi tổ chức cho phép.",
    },
    "localization.formatLocale": {
      label: "Khu vực định dạng",
      description: "Quy ước cho số, ngày tháng và các giá trị khác. Khi chưa chọn, quy ước theo ngôn ngữ giao diện của từng người.",
    },
    "localization.timeZone": {
      label: "Múi giờ",
      description: "Múi giờ IANA dùng để hiển thị giờ và làm mặc định cho nội dung mới.",
    },
    "localization.uiLocale": {
      label: "Ngôn ngữ giao diện",
      description: "Ngôn ngữ dùng cho trình đơn và thông báo.",
    },
  },
  "ar-SA": {
    "localization.allowedUiLocales": {
      label: "لغات الواجهة المتاحة",
      description: "قائمة وسوم اللغات التي يمكن للمستخدمين اختيارها.",
    },
    "localization.catalogMode": {
      label: "مصدر حزم اللغات",
      description: "تتيح الحزم المدمجة لمؤسستك تعديل ترجمات اللغات التي تمت مراجعتها. تتيح الحزم المُدارة لمؤسستك أيضًا نشر ترجمات للغات التي تنتظر المراجعة.",
      options: { "bundled": "حزم مدمجة", "managed": "حزم مُدارة" },
    },
    "localization.fallbackUiLocale": {
      label: "اللغة الاحتياطية",
      description: "اللغة المستخدمة عند تعذّر إتاحة لغة الواجهة المطلوبة.",
    },
    "localization.currencyDisplay": {
      label: "عرض العملة",
      description: "طريقة عرض العملة الأصلية للمبلغ دون تحويل قيمته.",
      options: { "symbol": "رمز العملة", "code": "كود العملة", "name": "اسم العملة", "narrowSymbol": "رمز العملة المختصر" },
    },
    "localization.defaultCurrency": {
      label: "العملة الافتراضية",
      description: "العملة التي تبدأ بها الطلبات والنماذج وقوالب الموافقة الجديدة. تتبع منطقة التنسيق إلى أن تختار عملة. تحتفظ المبالغ الحالية بعملتها.",
    },
    "localization.followDevice": {
      label: "اتباع المنطقة الزمنية لهذا الجهاز",
      description: "استخدم المنطقة الزمنية للجهاز في العرض الشخصي متى سمحت المؤسسة بذلك.",
    },
    "localization.formatLocale": {
      label: "منطقة التنسيق",
      description: "قواعد عرض الأرقام والتواريخ والقيم الأخرى. وإلى أن تُختار منطقة، تتبع لغة الواجهة لدى كل شخص.",
    },
    "localization.timeZone": {
      label: "المنطقة الزمنية",
      description: "المنطقة الزمنية وفق IANA لعرض الوقت وكإعداد تلقائي للمحتوى الجديد.",
    },
    "localization.uiLocale": {
      label: "لغة الواجهة",
      description: "لغة القوائم والرسائل.",
    },
  },
  "fa-IR": {
    "localization.allowedUiLocales": {
      label: "زبان‌های در دسترس رابط کاربری",
      description: "فهرست برچسب‌های زبان‌هایی که کاربران می‌توانند انتخاب کنند.",
    },
    "localization.catalogMode": {
      label: "منبع بسته‌های زبان",
      description: "با بسته‌های داخلی، سازمان شما می‌تواند ترجمه‌های زبان‌های بازبینی‌شده را ویرایش کند. با بسته‌های مدیریت‌شده، سازمان شما می‌تواند برای زبان‌هایی که در انتظار بازبینی هستند نیز ترجمه منتشر کند.",
      options: { "bundled": "بسته‌های داخلی", "managed": "بسته‌های مدیریت‌شده" },
    },
    "localization.fallbackUiLocale": {
      label: "زبان جایگزین",
      description: "زبانی که هنگام در دسترس نبودن زبان درخواستی رابط کاربری استفاده می‌شود.",
    },
    "localization.currencyDisplay": {
      label: "نمایش ارز",
      description: "شیوهٔ نمایش ارز اصلی مبلغ. مبلغ تبدیل نمی‌شود.",
      options: { "symbol": "نماد ارز", "code": "کد ارز", "name": "نام ارز", "narrowSymbol": "نماد کوتاه ارز" },
    },
    "localization.defaultCurrency": {
      label: "ارز پیش‌فرض",
      description: "ارزی که درخواست‌ها، فرم‌ها و الگوهای تأیید جدید با آن شروع می‌شوند. تا زمانی که ارزی انتخاب نکنید، از منطقهٔ قالب‌بندی پیروی می‌کند. ارز مبلغ‌های موجود تغییر نمی‌کند.",
    },
    "localization.followDevice": {
      label: "استفاده از منطقهٔ زمانی این دستگاه",
      description: "اگر سازمان اجازه می‌دهد، زمان را در نمای شخصی بر اساس منطقهٔ زمانی دستگاه نمایش دهید.",
    },
    "localization.formatLocale": {
      label: "منطقهٔ قالب‌بندی",
      description: "قواعد نمایش اعداد، تاریخ‌ها و مقدارهای دیگر. تا وقتی منطقه‌ای انتخاب نشده، از زبان رابط هر شخص پیروی می‌کند.",
    },
    "localization.timeZone": {
      label: "منطقهٔ زمانی",
      description: "منطقهٔ زمانی IANA برای نمایش زمان و پیش‌فرض محتوای جدید.",
    },
    "localization.uiLocale": {
      label: "زبان رابط کاربری",
      description: "زبان منوها و پیام‌ها.",
    },
  },
} satisfies Record<string, typeof zhCN>;
