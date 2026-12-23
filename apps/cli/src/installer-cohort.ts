/** First-run terminal wording. Application language availability is managed by localization separately. */
interface TerminalWords {
  data(path: string): string;
  core(names: string[]): string;
  option(name: string, description: string): string;
  choose: string;
  invalid(value: string): string;
  unknown(ids: string[], available: string[]): string;
  planned(ids: string[]): string;
  installing(ids: string[], path: string): string;
}

const option = (name: string, description: string) => `${name}: ${description}`;
const wideOption = (name: string, description: string) => `${name}：${description}`;
const items = (ids: string[]) => ids.join(", ");
const wideItems = (ids: string[]) => ids.join("、");
// Paths and machine-readable IDs retain their own order inside Arabic and Persian terminal text.
const isolated = (value: string) => `\u2068${value}\u2069`;
const isolatedIds = (ids: string[]) => ids.map(isolated).join("، ");

export const cohortTerminal = {
  "zh-TW": {
    data: path => `工作區資料要存放在哪裡？[${path}] `,
    core: names => `請選擇要安裝的功能。下列核心功能一律會安裝：${wideItems(names)}。`,
    option: wideOption,
    choose: "輸入編號以勾選或取消勾選，多個編號請以空格分隔。按 Enter 安裝所選功能：",
    invalid: value => `清單中沒有編號 ${value}。`,
    unknown: (ids, available) => `找不到這些功能：${wideItems(ids)}。可用的功能有：${wideItems(available)}。`,
    planned: ids => `這些功能仍在規劃中，尚無法安裝：${wideItems(ids)}。`,
    installing: (ids, path) => `正在將 ${ids.length} 項功能安裝到 ${path}：${wideItems(ids)}。`,
  },
  "ja-JP": {
    data: path => `ワークスペースのデータをどこに保存しますか？ [${path}] `,
    core: names => `インストールする機能を選んでください。次の基本機能は必ずインストールされます：${wideItems(names)}。`,
    option: wideOption,
    choose: "選択を切り替える番号をスペースで区切って入力してください。Enter キーで選択中の機能をインストールします：",
    invalid: value => `${value} は一覧にある番号ではありません。`,
    unknown: (ids, available) => `該当する機能がありません：${wideItems(ids)}。利用可能な機能：${wideItems(available)}。`,
    planned: ids => `次の機能は計画段階のため、まだインストールできません：${wideItems(ids)}。`,
    installing: (ids, path) => `${ids.length} 件の機能を ${path} にインストールします：${wideItems(ids)}。`,
  },
  "ko-KR": {
    data: path => `워크스페이스 데이터를 어디에 저장할까요? [${path}] `,
    core: names => `설치할 기능을 선택하세요. 다음 기본 기능은 항상 설치됩니다: ${items(names)}.`,
    option,
    choose: "선택하거나 해제할 번호를 공백으로 구분하여 입력하세요. 선택한 기능을 설치하려면 Enter를 누르세요: ",
    invalid: value => `목록에 ${value}번이 없습니다.`,
    unknown: (ids, available) => `찾을 수 없는 기능: ${items(ids)}. 사용 가능한 기능: ${items(available)}.`,
    planned: ids => `다음 기능은 계획 단계이므로 아직 설치할 수 없습니다: ${items(ids)}.`,
    installing: (ids, path) => `${path}에 기능 ${ids.length}개를 설치합니다: ${items(ids)}.`,
  },
  "de-DE": {
    data: path => `Wo sollen die Daten des Arbeitsbereichs gespeichert werden? [${path}] `,
    core: names => `Wählen Sie die zu installierenden Funktionen. Diese Grundfunktionen werden immer installiert: ${items(names)}.`,
    option,
    choose: "Nummern zum An- oder Abwählen durch Leerzeichen trennen. Mit der Eingabetaste die Auswahl installieren: ",
    invalid: value => `Die Nummer ${value} steht nicht in der Liste.`,
    unknown: (ids, available) => `Unbekannte Funktionen: ${items(ids)}. Verfügbar sind: ${items(available)}.`,
    planned: ids => `Diese Funktionen sind geplant und noch nicht verfügbar: ${items(ids)}.`,
    installing: (ids, path) => `Installiere ${ids.length} Funktionen in ${path}: ${items(ids)}.`,
  },
  "fr-FR": {
    data: path => `Où souhaitez-vous conserver les données de l’espace de travail ? [${path}] `,
    core: names => `Choisissez les fonctionnalités à installer. Les fonctionnalités de base sont toujours installées : ${items(names)}.`,
    option: (name, description) => `${name} : ${description}`,
    choose: "Saisissez les numéros à cocher ou décocher, séparés par des espaces. Appuyez sur Entrée pour installer la sélection : ",
    invalid: value => `Le numéro ${value} ne figure pas dans la liste.`,
    unknown: (ids, available) => `Fonctionnalités inconnues : ${items(ids)}. Fonctionnalités disponibles : ${items(available)}.`,
    planned: ids => `Ces fonctionnalités sont prévues mais pas encore disponibles : ${items(ids)}.`,
    installing: (ids, path) => `Installation de ${ids.length} fonctionnalités dans ${path} : ${items(ids)}.`,
  },
  "es-ES": {
    data: path => `¿Dónde quieres guardar los datos del espacio de trabajo? [${path}] `,
    core: names => `Elige las funciones que quieres instalar. Estas funciones básicas se instalan siempre: ${items(names)}.`,
    option,
    choose: "Escribe los números que quieras marcar o desmarcar, separados por espacios. Pulsa Intro para instalar la selección: ",
    invalid: value => `El número ${value} no está en la lista.`,
    unknown: (ids, available) => `Funciones desconocidas: ${items(ids)}. Funciones disponibles: ${items(available)}.`,
    planned: ids => `Estas funciones están previstas pero aún no están disponibles: ${items(ids)}.`,
    installing: (ids, path) => `Instalando ${ids.length} funciones en ${path}: ${items(ids)}.`,
  },
  "pt-BR": {
    data: path => `Onde os dados do espaço de trabalho devem ser armazenados? [${path}] `,
    core: names => `Escolha os recursos que deseja instalar. Estes recursos básicos sempre são instalados: ${items(names)}.`,
    option,
    choose: "Digite os números para marcar ou desmarcar, separados por espaços. Pressione Enter para instalar a seleção: ",
    invalid: value => `O número ${value} não está na lista.`,
    unknown: (ids, available) => `Recursos desconhecidos: ${items(ids)}. Recursos disponíveis: ${items(available)}.`,
    planned: ids => `Estes recursos estão planejados, mas ainda não estão disponíveis: ${items(ids)}.`,
    installing: (ids, path) => `Instalando ${ids.length} recursos em ${path}: ${items(ids)}.`,
  },
  "ar-SA": {
    data: path => `أين تريد حفظ بيانات مساحة العمل؟ [${isolated(path)}] `,
    core: names => `اختر الميزات التي تريد تثبيتها. تُثبّت الميزات الأساسية التالية دائمًا: ${names.join("، ")}.`,
    option,
    choose: "أدخل أرقام الميزات التي تريد تحديدها أو إلغاء تحديدها وافصل بينها بمسافات. اضغط على Enter لتثبيت الميزات المحددة: ",
    invalid: value => `الرقم ${isolated(value)} غير موجود في القائمة.`,
    unknown: (ids, available) => `ميزات غير معروفة: ${isolatedIds(ids)}. الميزات المتاحة: ${isolatedIds(available)}.`,
    planned: ids => `هذه الميزات قيد التخطيط ولم تتوفر بعد: ${isolatedIds(ids)}.`,
    installing: (ids, path) => `جارٍ تثبيت الميزات في ${isolated(path)}. العدد: ${ids.length}، والميزات: ${isolatedIds(ids)}.`,
  },
  "zh-HK": {
    data: path => `工作區資料要儲存在哪裏？[${path}] `,
    core: names => `請選擇要安裝的功能。以下核心功能會自動安裝：${wideItems(names)}。`,
    option: wideOption,
    choose: "輸入編號以選取或取消選取，多個編號請以空格分隔。按 Enter 安裝已選功能：",
    invalid: value => `清單中沒有編號 ${value}。`,
    unknown: (ids, available) => `找不到以下功能：${wideItems(ids)}。可用功能：${wideItems(available)}。`,
    planned: ids => `以下功能仍在規劃中，暫時無法安裝：${wideItems(ids)}。`,
    installing: (ids, path) => `正在將 ${ids.length} 項功能安裝到 ${path}：${wideItems(ids)}。`,
  },
  "ca-ES": {
    data: path => `On vols desar les dades de l’espai de treball? [${path}] `,
    core: names => `Tria les funcions de l’espai de treball. Aquestes funcions bàsiques s’instal·len sempre: ${items(names)}.`,
    option,
    choose: "Escriu els números separats per espais per seleccionar o desmarcar funcions. Prem Retorn per instal·lar les funcions seleccionades: ",
    invalid: value => `El número ${value} no és a la llista.`,
    unknown: (ids, available) => `Funcions desconegudes: ${items(ids)}. Disponibles: ${items(available)}.`,
    planned: ids => `Aquestes funcions estan previstes però encara no estan disponibles: ${items(ids)}.`,
    installing: (ids, path) => `S’estan instal·lant ${ids.length} funcions a ${path}: ${items(ids)}.`,
  },
  "it-IT": {
    data: path => `Dove vuoi salvare i dati dell’area di lavoro? [${path}] `,
    core: names => `Scegli le funzionalità. Queste funzionalità di base vengono installate sempre: ${items(names)}.`,
    option,
    choose: "Inserisci i numeri separati da spazi per selezionare o deselezionare le funzionalità. Premi Invio per installare quelle selezionate: ",
    invalid: value => `Il numero ${value} non è nell’elenco.`,
    unknown: (ids, available) => `Funzionalità sconosciute: ${items(ids)}. Disponibili: ${items(available)}.`,
    planned: ids => `Queste funzionalità sono previste ma non ancora disponibili: ${items(ids)}.`,
    installing: (ids, path) => `Installazione di ${ids.length} funzionalità in ${path}: ${items(ids)}.`,
  },
  "ru-RU": {
    data: path => `Где хранить данные рабочей области? [${path}] `,
    core: names => `Выберите функции рабочей области. Базовые функции устанавливаются всегда: ${items(names)}.`,
    option,
    choose: "Введите номера через пробел, чтобы выбрать функции или снять выбор. Нажмите Enter, чтобы установить выбранные функции: ",
    invalid: value => `Номера ${value} нет в списке.`,
    unknown: (ids, available) => `Неизвестные функции: ${items(ids)}. Доступные функции: ${items(available)}.`,
    planned: ids => `Эти функции запланированы, но пока недоступны: ${items(ids)}.`,
    installing: (ids, path) => `Установка в ${path}. Количество функций: ${ids.length}. Список: ${items(ids)}.`,
  },
  "pl-PL": {
    data: path => `Gdzie zapisać dane obszaru roboczego? [${path}] `,
    core: names => `Wybierz funkcje obszaru roboczego. Te podstawowe funkcje są instalowane zawsze: ${items(names)}.`,
    option,
    choose: "Wpisz numery oddzielone spacjami, aby zaznaczyć lub odznaczyć funkcje. Naciśnij Enter, aby zainstalować wybrane funkcje: ",
    invalid: value => `Na liście nie ma numeru ${value}.`,
    unknown: (ids, available) => `Nieznane funkcje: ${items(ids)}. Dostępne funkcje: ${items(available)}.`,
    planned: ids => `Te funkcje są planowane, ale jeszcze niedostępne: ${items(ids)}.`,
    installing: (ids, path) => `Instalowanie w ${path}. Liczba funkcji: ${ids.length}. Lista: ${items(ids)}.`,
  },
  "sk-SK": {
    data: path => `Kam sa majú uložiť údaje pracovného priestoru? [${path}] `,
    core: names => `Vyberte funkcie pracovného priestoru. Tieto základné funkcie sa nainštalujú vždy: ${items(names)}.`,
    option,
    choose: "Zadaním čísel oddelených medzerami vyberte funkcie alebo zrušte ich výber. Stlačením klávesu Enter nainštalujete vybrané funkcie: ",
    invalid: value => `Číslo ${value} nie je v zozname.`,
    unknown: (ids, available) => `Neznáme funkcie: ${items(ids)}. Dostupné funkcie: ${items(available)}.`,
    planned: ids => `Tieto funkcie sú plánované, ale ešte nie sú dostupné: ${items(ids)}.`,
    installing: (ids, path) => `Inštalácia do ${path}. Počet funkcií: ${ids.length}. Zoznam: ${items(ids)}.`,
  },
  "id-ID": {
    data: path => `Di mana data ruang kerja akan disimpan? [${path}] `,
    core: names => `Pilih fitur ruang kerja ini. Fitur inti berikut selalu diinstal: ${items(names)}.`,
    option,
    choose: "Masukkan nomor yang dipisahkan spasi untuk memilih atau membatalkan pilihan. Tekan Enter untuk menginstal fitur yang dipilih: ",
    invalid: value => `Nomor ${value} tidak ada dalam daftar.`,
    unknown: (ids, available) => `Fitur tidak dikenal: ${items(ids)}. Fitur tersedia: ${items(available)}.`,
    planned: ids => `Fitur berikut masih direncanakan dan belum tersedia: ${items(ids)}.`,
    installing: (ids, path) => `Menginstal ${ids.length} fitur di ${path}: ${items(ids)}.`,
  },
  "vi-VN": {
    data: path => `Bạn muốn lưu dữ liệu của không gian làm việc ở đâu? [${path}] `,
    core: names => `Chọn tính năng cho không gian làm việc. Các tính năng cốt lõi sau luôn được cài đặt: ${items(names)}.`,
    option,
    choose: "Nhập các số cách nhau bằng dấu cách để chọn hoặc bỏ chọn. Nhấn Enter để cài đặt các tính năng đã chọn: ",
    invalid: value => `Số ${value} không có trong danh sách.`,
    unknown: (ids, available) => `Không tìm thấy tính năng: ${items(ids)}. Các tính năng có sẵn: ${items(available)}.`,
    planned: ids => `Các tính năng sau đang được lên kế hoạch và chưa thể cài đặt: ${items(ids)}.`,
    installing: (ids, path) => `Đang cài đặt ${ids.length} tính năng vào ${path}: ${items(ids)}.`,
  },
  "fa-IR": {
    data: path => `داده‌های فضای کاری کجا ذخیره شوند؟ [${isolated(path)}] `,
    core: names => `قابلیت‌های فضای کاری را انتخاب کنید. این قابلیت‌های اصلی همیشه نصب می‌شوند: ${names.join("، ")}.`,
    option,
    choose: "برای انتخاب یا لغو انتخاب، شماره‌ها را با فاصله وارد کنید. برای نصب موارد انتخابی Enter را بزنید: ",
    invalid: value => `شمارهٔ ${isolated(value)} در فهرست نیست.`,
    unknown: (ids, available) => `قابلیت‌های ناشناخته: ${isolatedIds(ids)}. قابلیت‌های موجود: ${isolatedIds(available)}.`,
    planned: ids => `این قابلیت‌ها برنامه‌ریزی شده‌اند اما هنوز قابل نصب نیستند: ${isolatedIds(ids)}.`,
    installing: (ids, path) => `در حال نصب ${ids.length} قابلیت در ${isolated(path)}: ${isolatedIds(ids)}.`,
  },
} satisfies Record<string, TerminalWords>;
