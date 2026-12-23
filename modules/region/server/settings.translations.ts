import zhCN from "./settings.zh-CN.ts";

export default {
  "zh-CN": zhCN,
  "zh-TW": {
    "region.id": {
      label: "此部署的區域",
      description: "營運方登記的部署執行區域 ID。單機部署使用 local-primary。",
    },
    "region.oldCopiesDays": {
      label: "遷移後舊副本保留天數",
      description: "組織遷出原區域後，留在當地的副本要保留多久才刪除。",
    },
    "region.processRegions": {
      label: "可處理資料的區域",
      description: "除組織所在區域外，允許處理資料的區域，包含模型運算、語音處理、錄製和匯出。未設定時不限制。",
    },
    "region.sendDestinations": {
      label: "可傳送資料的目的地",
      description: "組織資料可傳送到的外部目的地。請填入區域 ID 或主機名稱，例如 api.example.com 或 *.example.com。未設定時不限制。",
    },
    "region.storeRegions": {
      label: "可儲存資料的區域",
      description: "除組織所在區域外，允許儲存資料的區域，包含備份、索引、記錄與副本。未設定時不限制。 若只允許組織所在區域，請填入該區域。",
    },
  },
  "zh-HK": {
    "region.id": {
      label: "此部署的區域",
      description: "營運方登記的部署運行區域 ID。單機部署使用 local-primary。",
    },
    "region.oldCopiesDays": {
      label: "遷移後舊副本保留天數",
      description: "機構遷出原區域後，留在當地的副本要保留多久才刪除。",
    },
    "region.processRegions": {
      label: "可處理資料的區域",
      description: "除機構所在區域外，允許處理資料的區域，包括模型運算、語音處理、錄製和匯出。未設定時不限制。",
    },
    "region.sendDestinations": {
      label: "可傳送資料的目的地",
      description: "機構資料可傳送到的外部目的地。請填寫區域 ID 或主機名稱，例如 api.example.com 或 *.example.com。未設定時不限制。",
    },
    "region.storeRegions": {
      label: "可儲存資料的區域",
      description: "除機構所在區域外，允許儲存資料的區域，包括備份、索引、記錄和副本。未設定時不限制。 如只允許機構所在區域，請填寫該區域。",
    },
  },
  "ja-JP": {
    "region.id": {
      label: "この環境のリージョン",
      description: "この環境が稼働するリージョンの登録 ID です。単一マシンで稼働する場合は local-primary です。",
    },
    "region.oldCopiesDays": {
      label: "移行後の旧コピーの保持日数",
      description: "組織の移行元リージョンに残ったコピーを削除するまでの期間です。",
    },
    "region.processRegions": {
      label: "データを処理できるリージョン",
      description: "組織のリージョン以外でデータを処理できるリージョンです。モデル、音声処理、録画、エクスポートも含みます。未設定の場合は制限されません。",
    },
    "region.sendDestinations": {
      label: "データの送信先",
      description: "組織のデータを送信できる外部の宛先です。リージョン ID や api.example.com、*.example.com などのホストを指定します。未設定の場合は制限されません。",
    },
    "region.storeRegions": {
      label: "データを保存できるリージョン",
      description: "組織のリージョン以外でデータを保存できるリージョンです。バックアップ、インデックス、ログ、コピーも含みます。未設定の場合は制限されません。 組織のリージョンのみに限定するには、そのリージョンを指定します。",
    },
  },
  "ko-KR": {
    "region.id": {
      label: "이 배포의 리전",
      description: "운영자가 등록한 이 배포의 실행 리전 ID입니다. 단일 머신 배포는 local-primary입니다.",
    },
    "region.oldCopiesDays": {
      label: "이전 후 기존 사본 보관 일수",
      description: "조직이 이전한 뒤 기존 리전에 남은 사본을 삭제하기 전까지 보관하는 기간입니다.",
    },
    "region.processRegions": {
      label: "데이터 처리 허용 리전",
      description: "조직 리전 외에 모델 연산, 음성 처리, 녹화, 내보내기 등 데이터 처리를 허용하는 리전입니다. 설정하지 않으면 제한이 없습니다.",
    },
    "region.sendDestinations": {
      label: "데이터 전송 허용 대상",
      description: "조직 데이터를 보낼 수 있는 외부 대상입니다. 리전 ID 또는 api.example.com, *.example.com 같은 호스트를 입력하세요. 설정하지 않으면 제한이 없습니다.",
    },
    "region.storeRegions": {
      label: "데이터 저장 허용 리전",
      description: "조직 리전 외에 백업, 색인, 로그, 사본을 포함한 데이터를 저장할 수 있는 리전입니다. 설정하지 않으면 제한이 없습니다. 조직 리전만 허용하려면 해당 리전을 입력하세요.",
    },
  },
  "fr-FR": {
    "region.id": {
      label: "Région de ce déploiement",
      description: "Identifiant de la région d’exécution enregistré par l’opérateur. Sur une seule machine, utilisez local-primary.",
    },
    "region.oldCopiesDays": {
      label: "Conservation des anciennes copies après migration (jours)",
      description: "Durée de conservation des copies dans l’ancienne région de l’organisation avant leur suppression.",
    },
    "region.processRegions": {
      label: "Régions de traitement autorisées",
      description: "Régions hors de celle de l’organisation où traiter les données, y compris les modèles, la voix, l’enregistrement et l’export. Sans valeur, aucune restriction.",
    },
    "region.sendDestinations": {
      label: "Destinations autorisées pour les données",
      description: "Destinations externes autorisées pour les données de l’organisation. Indiquez des identifiants de région ou des hôtes comme api.example.com ou *.example.com. Sans valeur, aucune restriction.",
    },
    "region.storeRegions": {
      label: "Régions de stockage autorisées",
      description: "Régions hors de celle de l’organisation où conserver les données, sauvegardes, index, journaux et copies compris. Sans valeur, aucune restriction. Pour n’autoriser que celle de l’organisation, indiquez-la.",
    },
  },
  "de-DE": {
    "region.id": {
      label: "Region dieser Bereitstellung",
      description: "Vom Betreiber registrierte ID der Region, in der diese Installation läuft. Auf einem einzelnen Rechner gilt local-primary.",
    },
    "region.oldCopiesDays": {
      label: "Aufbewahrungsdauer alter Kopien nach Umzug in Tagen",
      description: "Wie lange Kopien in der bisherigen Region der Organisation bis zur Löschung verbleiben.",
    },
    "region.processRegions": {
      label: "Zulässige Verarbeitungsregionen",
      description: "Weitere Regionen neben der eigenen für die Datenverarbeitung einschließlich Modellen, Sprache, Aufzeichnung und Export. Ohne Angabe gilt keine Einschränkung.",
    },
    "region.sendDestinations": {
      label: "Zulässige Ziele für Datenübertragungen",
      description: "Externe Ziele für Daten der Organisation. Geben Sie Regions-IDs oder Hosts wie api.example.com oder *.example.com an. Ohne Angabe gilt keine Einschränkung.",
    },
    "region.storeRegions": {
      label: "Zulässige Speicherregionen",
      description: "Weitere Regionen neben der eigenen für Daten einschließlich Sicherungen, Indizes, Protokolle und Kopien. Ohne Angabe gilt keine Einschränkung. Um nur die eigene Region zuzulassen, tragen Sie sie ein.",
    },
  },
  "es-ES": {
    "region.id": {
      label: "Región de este despliegue",
      description: "ID de la región donde se ejecuta el despliegue, registrado por el operador. En un solo equipo es local-primary.",
    },
    "region.oldCopiesDays": {
      label: "Días de conservación de copias tras la migración",
      description: "Cuánto tiempo se guardan las copias en la región anterior de la organización antes de borrarlas.",
    },
    "region.processRegions": {
      label: "Regiones donde se pueden procesar datos",
      description: "Otras regiones donde se pueden procesar los datos de la organización, incluidos modelos, voz, grabación y exportación. Si no se indica, no hay restricciones.",
    },
    "region.sendDestinations": {
      label: "Destinos permitidos para los datos",
      description: "Destinos externos para los datos de la organización. Indica regiones por ID o servidores como api.example.com o *.example.com. Si no se indica, no hay restricciones.",
    },
    "region.storeRegions": {
      label: "Regiones donde se pueden almacenar datos",
      description: "Regiones adicionales a la de la organización para guardar datos, incluidas copias de seguridad, índices, registros y réplicas. Si no se indica, no hay restricciones. Para permitir solo la región propia, indícala.",
    },
  },
  "ca-ES": {
    "region.id": {
      label: "Regió d’aquest desplegament",
      description: "ID de la regió d’execució registrat per l’operador. En un sol equip és local-primary.",
    },
    "region.oldCopiesDays": {
      label: "Dies de conservació de còpies després de la migració",
      description: "Quant de temps es conserven les còpies a la regió anterior de l’organització abans de suprimir-les.",
    },
    "region.processRegions": {
      label: "Regions on es poden processar dades",
      description: "Altres regions on es poden processar les dades de l’organització, inclosos models, veu, enregistrament i exportació. Si no s’indica, no hi ha restriccions.",
    },
    "region.sendDestinations": {
      label: "Destinacions permeses per a les dades",
      description: "Destinacions externes per a les dades de l’organització. Indica regions per ID o servidors com api.example.com o *.example.com. Si no s’indica, no hi ha restriccions.",
    },
    "region.storeRegions": {
      label: "Regions on es poden desar dades",
      description: "Regions a més de la de l’organització per desar dades, incloses còpies de seguretat, índexs, registres i rèpliques. Si no s’indica, no hi ha restriccions. Per permetre només la regió pròpia, indica-la.",
    },
  },
  "it-IT": {
    "region.id": {
      label: "Regione di questa installazione",
      description: "ID della regione in cui è attiva l’installazione, registrato dal gestore. Su una sola macchina è local-primary.",
    },
    "region.oldCopiesDays": {
      label: "Giorni di conservazione delle vecchie copie dopo la migrazione",
      description: "Per quanto tempo conservare le copie nella regione precedente dell’organizzazione prima di eliminarle.",
    },
    "region.processRegions": {
      label: "Regioni consentite per l’elaborazione",
      description: "Regioni oltre a quella dell’organizzazione dove elaborare i dati, inclusi modelli, voce, registrazione ed esportazione. Nessun limite se non impostato.",
    },
    "region.sendDestinations": {
      label: "Destinazioni consentite per i dati",
      description: "Destinazioni esterne per i dati dell’organizzazione. Indica ID di regioni o host come api.example.com o *.example.com. Nessun limite se non impostato.",
    },
    "region.storeRegions": {
      label: "Regioni consentite per l’archiviazione",
      description: "Regioni oltre a quella dell’organizzazione in cui conservare dati, compresi backup, indici, log e copie. Nessun limite se non impostato. Per consentire solo la propria regione, indicarla.",
    },
  },
  "pt-BR": {
    "region.id": {
      label: "Região desta implantação",
      description: "ID da região de execução registrada pelo operador. Em uma só máquina, o valor é local-primary.",
    },
    "region.oldCopiesDays": {
      label: "Dias de retenção de cópias antigas após a migração",
      description: "Por quanto tempo manter as cópias na região anterior da organização antes de excluí-las.",
    },
    "region.processRegions": {
      label: "Regiões permitidas para processamento",
      description: "Regiões além da região da organização onde processar dados, incluindo modelos, voz, gravação e exportação. Sem restrição se não definido.",
    },
    "region.sendDestinations": {
      label: "Destinos permitidos para os dados",
      description: "Destinos externos permitidos para os dados da organização. Informe IDs de regiões ou hosts como api.example.com ou *.example.com. Sem restrição se não definido.",
    },
    "region.storeRegions": {
      label: "Regiões permitidas para armazenamento",
      description: "Regiões além da própria organização onde os dados podem ser armazenados, incluindo backups, índices, registros e cópias. Sem restrição se não definido. Para permitir apenas a região da organização, indique-a.",
    },
  },
  "ru-RU": {
    "region.id": {
      label: "Регион развёртывания",
      description: "Зарегистрированный оператором ID региона работы системы. Для установки на одном компьютере — local-primary.",
    },
    "region.oldCopiesDays": {
      label: "Срок хранения старых копий после переноса в днях",
      description: "Как долго хранить копии в прежнем регионе организации перед удалением.",
    },
    "region.processRegions": {
      label: "Допустимые регионы обработки данных",
      description: "Дополнительные регионы обработки данных организации, включая модели, речь, запись и экспорт. Без настройки ограничений нет.",
    },
    "region.sendDestinations": {
      label: "Куда можно отправлять данные",
      description: "Внешние адресаты данных организации. Укажите ID регионов или узлы, например api.example.com или *.example.com. Без настройки ограничений нет.",
    },
    "region.storeRegions": {
      label: "Допустимые регионы хранения данных",
      description: "Дополнительные регионы хранения данных организации, включая резервные копии, индексы, журналы и реплики. Без настройки ограничений нет. Чтобы разрешить только свой регион, укажите его.",
    },
  },
  "pl-PL": {
    "region.id": {
      label: "Region tego wdrożenia",
      description: "Identyfikator regionu działania zarejestrowany przez operatora. Na jednym komputerze jest to local-primary.",
    },
    "region.oldCopiesDays": {
      label: "Dni przechowywania starych kopii po migracji",
      description: "Jak długo przechowywać kopie w poprzednim regionie organizacji przed usunięciem.",
    },
    "region.processRegions": {
      label: "Dozwolone regiony przetwarzania danych",
      description: "Regiony poza własnym, w których wolno przetwarzać dane organizacji, w tym do obsługi modeli, mowy, nagrywania i eksportu. Brak wartości oznacza brak ograniczeń.",
    },
    "region.sendDestinations": {
      label: "Dokąd można wysyłać dane",
      description: "Zewnętrzne miejsca docelowe danych organizacji. Podaj identyfikatory regionów lub hosty, np. api.example.com lub *.example.com. Brak wartości oznacza brak ograniczeń.",
    },
    "region.storeRegions": {
      label: "Dozwolone regiony przechowywania danych",
      description: "Regiony poza własnym, w których wolno przechowywać dane organizacji, w tym kopie zapasowe, indeksy, dzienniki i repliki. Brak wartości oznacza brak ograniczeń. Aby zezwolić tylko na własny region, podaj go.",
    },
  },
  "sk-SK": {
    "region.id": {
      label: "Región tohto nasadenia",
      description: "ID regiónu prevádzky zaregistrované prevádzkovateľom. Pri nasadení na jednom počítači je to local-primary.",
    },
    "region.oldCopiesDays": {
      label: "Dni uchovávania starých kópií po presune",
      description: "Ako dlho uchovať kópie v pôvodnom regióne organizácie pred odstránením.",
    },
    "region.processRegions": {
      label: "Povolené regióny spracovania údajov",
      description: "Ďalšie regióny okrem vlastného na spracovanie údajov organizácie vrátane modelov, reči, nahrávania a exportu. Ak sa nenastaví, neplatia obmedzenia.",
    },
    "region.sendDestinations": {
      label: "Kam možno odosielať údaje",
      description: "Povolené externé ciele pre údaje organizácie. Zadajte ID regiónov alebo hostiteľov ako api.example.com či *.example.com. Ak sa nenastaví, neplatia obmedzenia.",
    },
    "region.storeRegions": {
      label: "Povolené regióny ukladania údajov",
      description: "Ďalšie regióny okrem vlastného na uloženie údajov organizácie vrátane záloh, indexov, denníkov a kópií. Ak sa nenastaví, neplatia obmedzenia. Ak chcete povoliť len vlastný región, zadajte ho.",
    },
  },
  "id-ID": {
    "region.id": {
      label: "Wilayah penerapan ini",
      description: "ID wilayah tempat penerapan berjalan, sesuai pendaftaran operator. Pada satu mesin, nilainya local-primary.",
    },
    "region.oldCopiesDays": {
      label: "Hari penyimpanan salinan lama setelah migrasi",
      description: "Berapa lama salinan di wilayah asal organisasi disimpan sebelum dihapus.",
    },
    "region.processRegions": {
      label: "Wilayah pemrosesan data yang diizinkan",
      description: "Wilayah selain wilayah organisasi yang boleh memproses data, termasuk model, suara, perekaman, dan ekspor. Jika tidak diatur, tidak ada batasan.",
    },
    "region.sendDestinations": {
      label: "Tujuan pengiriman data yang diizinkan",
      description: "Tujuan eksternal untuk data organisasi. Masukkan ID wilayah atau host seperti api.example.com atau *.example.com. Jika tidak diatur, tidak ada batasan.",
    },
    "region.storeRegions": {
      label: "Wilayah penyimpanan data yang diizinkan",
      description: "Wilayah selain wilayah organisasi untuk menyimpan data, termasuk cadangan, indeks, log, dan salinan. Jika tidak diatur, tidak ada batasan. Untuk hanya mengizinkan wilayah organisasi, masukkan wilayah tersebut.",
    },
  },
  "vi-VN": {
    "region.id": {
      label: "Khu vực của bản triển khai này",
      description: "ID khu vực chạy bản triển khai do đơn vị vận hành đăng ký. Nếu triển khai trên một máy, giá trị là local-primary.",
    },
    "region.oldCopiesDays": {
      label: "Số ngày giữ bản sao cũ sau khi di chuyển",
      description: "Thời gian giữ bản sao tại khu vực cũ của tổ chức trước khi xóa.",
    },
    "region.processRegions": {
      label: "Khu vực được phép xử lý dữ liệu",
      description: "Các khu vực ngoài khu vực của tổ chức được phép xử lý dữ liệu, gồm mô hình, giọng nói, ghi hình và xuất dữ liệu. Nếu không đặt thì không giới hạn.",
    },
    "region.sendDestinations": {
      label: "Đích được phép gửi dữ liệu",
      description: "Đích bên ngoài được phép nhận dữ liệu của tổ chức. Nhập ID khu vực hoặc tên máy chủ như api.example.com hoặc *.example.com. Nếu không đặt thì không giới hạn.",
    },
    "region.storeRegions": {
      label: "Khu vực được phép lưu dữ liệu",
      description: "Các khu vực ngoài khu vực của tổ chức được phép lưu dữ liệu, gồm bản sao lưu, chỉ mục, nhật ký và bản sao. Nếu không đặt thì không giới hạn. Để chỉ cho phép khu vực của tổ chức, hãy nhập khu vực đó.",
    },
  },
  "ar-SA": {
    "region.id": {
      label: "منطقة هذا النشر",
      description: "معرّف المنطقة التي يعمل فيها هذا النشر كما سجّله المشغّل. عند التشغيل على جهاز واحد يكون المعرّف local-primary.",
    },
    "region.oldCopiesDays": {
      label: "أيام الاحتفاظ بالنسخ القديمة بعد النقل",
      description: "مدة الاحتفاظ بالنسخ في منطقة المؤسسة السابقة قبل حذفها.",
    },
    "region.processRegions": {
      label: "مناطق معالجة البيانات المسموح بها",
      description: "مناطق إضافية خارج منطقة المؤسسة لمعالجة البيانات، بما يشمل النماذج والكلام والتسجيل والتصدير. لا قيود إذا لم يُضبط هذا الإعداد.",
    },
    "region.sendDestinations": {
      label: "الوجهات المسموح بإرسال البيانات إليها",
      description: "الوجهات الخارجية المسموح بإرسال بيانات المؤسسة إليها. أدخل معرّفات المناطق أو أسماء المضيفين مثل ‎api.example.com‎ أو ‎*.example.com‎. لا قيود إذا لم يُضبط هذا الإعداد.",
    },
    "region.storeRegions": {
      label: "مناطق تخزين البيانات المسموح بها",
      description: "المناطق الإضافية خارج منطقة المؤسسة التي يمكن حفظ البيانات فيها، بما فيها النسخ الاحتياطية والفهارس والسجلات والنسخ الأخرى. لا قيود إذا لم يُضبط هذا الإعداد. للسماح بمنطقة المؤسسة وحدها، أدخلها هنا.",
    },
  },
  "fa-IR": {
    "region.id": {
      label: "منطقهٔ این استقرار",
      description: "شناسهٔ منطقهٔ اجرای این استقرار که گرداننده ثبت کرده است. روی یک دستگاه، مقدار آن local-primary است.",
    },
    "region.oldCopiesDays": {
      label: "روزهای نگهداری نسخه‌های قدیمی پس از انتقال",
      description: "مدت نگهداری نسخه‌ها در منطقهٔ قبلی سازمان پیش از حذف.",
    },
    "region.processRegions": {
      label: "مناطق مجاز پردازش داده",
      description: "مناطق مجاز افزون بر منطقهٔ سازمان برای پردازش داده‌ها، از جمله مدل‌ها، گفتار، ضبط و خروجی گرفتن. اگر تنظیم نشود، محدودیتی نیست.",
    },
    "region.sendDestinations": {
      label: "مقصدهای مجاز ارسال داده",
      description: "مقصدهای بیرونی مجاز برای ارسال داده‌های سازمان. شناسهٔ منطقه یا میزبانی مانند ‎api.example.com‎ یا ‎*.example.com‎ را وارد کنید. اگر تنظیم نشود، محدودیتی نیست.",
    },
    "region.storeRegions": {
      label: "مناطق مجاز ذخیرهٔ داده",
      description: "مناطق مجاز افزون بر منطقهٔ سازمان برای نگهداری داده‌ها، از جمله پشتیبان‌ها، نمایه‌ها، گزارش‌ها و رونوشت‌ها. اگر تنظیم نشود، محدودیتی نیست. برای مجاز کردن فقط منطقهٔ سازمان، همان را وارد کنید.",
    },
  },
} satisfies Record<string, typeof zhCN>;
