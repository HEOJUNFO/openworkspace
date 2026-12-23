import { cohortTerminal } from "./installer-cohort.ts";

type InstallerLanguage = keyof typeof cohortTerminal | "en-US" | "zh-CN";

/** The terminal has no browser localization context. Its first-run messages follow the operating system's message locale. */
export function installerLanguage(locale: string): InstallerLanguage {
  try {
    const requested = new Intl.Locale(locale.split(/[.@]/, 1)[0].replaceAll("_", "-"));
    const language = requested.maximize();
    if (language.language === "zh" && language.script === "Hans") return "zh-CN";
    for (const key of Object.keys(cohortTerminal) as (keyof typeof cohortTerminal)[]) {
      const supported = new Intl.Locale(key).maximize();
      if (requested.language === supported.language && language.script === supported.script &&
        (!requested.region || requested.region === supported.region)) return key;
    }
  } catch { /* POSIX C and unknown locale names use the English source. */ }
  return "en-US";
}

const recorderMessages = {
  "en-US": {
    details: [
      "Meeting recording runs on this Open Workspace server.",
      "Participants need no extra software.",
      "Recording stays off until a deployment administrator allows it.",
      "Hosts and co-hosts can then record unless their organization opts out.",
    ],
    download: "This server will download FFmpeg and ffprobe (LGPL) from GitHub and OpenH264 directly from Cisco.",
    later: retry => `Press Enter to skip. To install later, run ${retry}.`,
    ask: "Install meeting recording tools on this server?",
  },
  "zh-CN": {
    details: [
      "会议录制在这台 Open Workspace 服务器上运行。",
      "参会者无需安装其他软件。",
      "部署管理员允许后才能录制。",
      "届时，主持人和联席主持人可以录制，除非所在组织禁用此功能。",
    ],
    download: "这台服务器将从 GitHub 下载 FFmpeg 和 ffprobe（LGPL），并直接从 Cisco 下载 OpenH264。",
    later: retry => `按 Enter 跳过。如需稍后安装，请运行 ${retry}。`,
    ask: "要在这台服务器上安装会议录制工具吗？",
  },
  "zh-TW": {
    details: [
      "會議錄製會在這台 Open Workspace 伺服器上執行。",
      "與會者不需要安裝額外軟體。",
      "必須先由部署管理員允許，才能錄製。",
      "之後，主持人和共同主持人即可錄製，除非所屬機構停用這項功能。",
    ],
    download: "這台伺服器會從 GitHub 下載 FFmpeg 和 ffprobe（LGPL），並直接從 Cisco 下載 OpenH264。",
    later: retry => `按 Enter 略過。若要稍後安裝，請執行 ${retry}。`,
    ask: "要在這台伺服器上安裝會議錄製工具嗎？",
  },
  "zh-HK": {
    details: [
      "會議錄製會在這部 Open Workspace 伺服器上執行。",
      "與會者毋須安裝額外軟件。",
      "部署管理員允許後才可錄製。",
      "屆時主持人和共同主持人均可錄製，除非所屬機構停用這項功能。",
    ],
    download: "這部伺服器會從 GitHub 下載 FFmpeg 和 ffprobe（LGPL），並直接從 Cisco 下載 OpenH264。",
    later: retry => `按 Enter 跳過。如要稍後安裝，請執行 ${retry}。`,
    ask: "要在這部伺服器上安裝會議錄製工具嗎？",
  },
  "ja-JP": {
    details: [
      "会議の録画はこの Open Workspace サーバーで実行されます。",
      "参加者が追加のソフトウェアをインストールする必要はありません。",
      "デプロイ管理者が許可するまで録画は無効です。",
      "許可後は、組織が無効にしていない限り、主催者と共同主催者が録画できます。",
    ],
    download: "このサーバーは GitHub から FFmpeg と ffprobe（LGPL）を、Cisco から直接 OpenH264 をダウンロードします。",
    later: retry => `Enter キーでスキップします。後でインストールするには ${retry} を実行してください。`,
    ask: "このサーバーに会議の録画ツールをインストールしますか？",
  },
  "ko-KR": {
    details: [
      "회의 녹화는 이 Open Workspace 서버에서 실행됩니다.",
      "참여자는 추가 소프트웨어가 필요하지 않습니다.",
      "배포 관리자가 허용할 때까지 녹화는 꺼져 있습니다.",
      "허용되면 조직에서 사용을 중지하지 않는 한 호스트와 공동 호스트가 녹화할 수 있습니다.",
    ],
    download: "이 서버는 GitHub에서 FFmpeg와 ffprobe(LGPL)를 다운로드하고 Cisco에서 직접 OpenH264를 다운로드합니다.",
    later: retry => `건너뛰려면 Enter 키를 누르세요. 나중에 설치하려면 ${retry} 명령어를 실행하세요.`,
    ask: "이 서버에 회의 녹화 도구를 설치하시겠습니까?",
  },
  "fr-FR": {
    details: [
      "Les réunions sont enregistrées sur ce serveur Open Workspace.",
      "Les participants n’ont besoin d’aucun logiciel supplémentaire.",
      "L’enregistrement reste désactivé tant que l’administrateur du déploiement ne l’autorise pas.",
      "Les organisateurs et coorganisateurs peuvent alors enregistrer les réunions, sauf si leur organisation s’y oppose.",
    ],
    download: "Ce serveur téléchargera FFmpeg et ffprobe (LGPL) depuis GitHub et OpenH264 directement auprès de Cisco.",
    later: retry => `Appuyez sur Entrée pour ignorer cette étape. Pour installer les outils plus tard, exécutez ${retry}.`,
    ask: "Installer les outils d’enregistrement des réunions sur ce serveur ?",
  },
  "de-DE": {
    details: [
      "Besprechungen werden auf diesem Open Workspace-Server aufgezeichnet.",
      "Teilnehmende benötigen keine zusätzliche Software.",
      "Die Aufzeichnung bleibt deaktiviert, bis die Bereitstellungsverwaltung sie erlaubt.",
      "Danach können Gastgeber und Co-Gastgeber aufzeichnen, sofern ihre Organisation dies nicht untersagt.",
    ],
    download: "Dieser Server lädt FFmpeg und ffprobe (LGPL) von GitHub und OpenH264 direkt von Cisco herunter.",
    later: retry => `Drücken Sie zum Überspringen die Eingabetaste. Führen Sie zur späteren Installation ${retry} aus.`,
    ask: "Tools zur Aufzeichnung von Besprechungen auf diesem Server installieren?",
  },
  "es-ES": {
    details: [
      "Las reuniones se graban en este servidor de Open Workspace.",
      "Los participantes no necesitan software adicional.",
      "La grabación permanece desactivada hasta que la autorice un administrador del despliegue.",
      "Los anfitriones y coanfitriones podrán grabar salvo que su organización lo desactive.",
    ],
    download: "Este servidor descargará FFmpeg y ffprobe (LGPL) de GitHub y OpenH264 directamente de Cisco.",
    later: retry => `Pulsa Intro para omitir este paso. Para instalar las herramientas más tarde, ejecuta ${retry}.`,
    ask: "¿Instalar las herramientas de grabación de reuniones en este servidor?",
  },
  "ca-ES": {
    details: [
      "Les reunions es graven en aquest servidor d’Open Workspace.",
      "Els participants no necessiten programari addicional.",
      "La gravació està desactivada fins que l’autoritzi un administrador del desplegament.",
      "Aleshores, els amfitrions i coamfitrions podran gravar si la seva organització no ho desactiva.",
    ],
    download: "Aquest servidor baixarà FFmpeg i ffprobe (LGPL) de GitHub i OpenH264 directament de Cisco.",
    later: retry => `Prem Retorn per ometre aquest pas. Per instal·lar les eines més endavant, executa ${retry}.`,
    ask: "Vols instal·lar les eines de gravació de reunions en aquest servidor?",
  },
  "it-IT": {
    details: [
      "La registrazione delle riunioni avviene su questo server Open Workspace.",
      "I partecipanti non hanno bisogno di software aggiuntivo.",
      "La registrazione rimane disattivata finché un amministratore della distribuzione non la autorizza.",
      "Gli organizzatori e i coorganizzatori possono quindi registrare, salvo disattivazione da parte dell’organizzazione.",
    ],
    download: "Questo server scaricherà FFmpeg e ffprobe (LGPL) da GitHub e OpenH264 direttamente da Cisco.",
    later: retry => `Premi Invio per saltare. Per installare gli strumenti in seguito, esegui ${retry}.`,
    ask: "Installare gli strumenti di registrazione delle riunioni su questo server?",
  },
  "pt-BR": {
    details: [
      "A gravação de reuniões é feita neste servidor do Open Workspace.",
      "Os participantes não precisam de software adicional.",
      "A gravação fica desativada até que um administrador da implantação a autorize.",
      "Depois disso, anfitriões e coanfitriões podem gravar, a menos que a organização desative a opção.",
    ],
    download: "Este servidor baixará FFmpeg e ffprobe (LGPL) do GitHub e OpenH264 diretamente da Cisco.",
    later: retry => `Pressione Enter para pular. Para instalar as ferramentas mais tarde, execute ${retry}.`,
    ask: "Instalar as ferramentas de gravação de reuniões neste servidor?",
  },
  "ru-RU": {
    details: [
      "Встречи записываются на этом сервере Open Workspace.",
      "Участникам не нужны дополнительные программы.",
      "Запись отключена, пока её не разрешит администратор развёртывания.",
      "После этого организаторы и соорганизаторы смогут вести запись, если их организация не запретит её.",
    ],
    download: "Этот сервер скачает FFmpeg и ffprobe (LGPL) с GitHub и OpenH264 напрямую с сайта Cisco.",
    later: retry => `Нажмите Enter, чтобы пропустить. Чтобы установить инструменты позже, выполните ${retry}.`,
    ask: "Установить инструменты записи встреч на этом сервере?",
  },
  "pl-PL": {
    details: [
      "Spotkania są nagrywane na tym serwerze Open Workspace.",
      "Uczestnicy nie potrzebują dodatkowego oprogramowania.",
      "Nagrywanie jest wyłączone, dopóki administrator wdrożenia na nie nie zezwoli.",
      "Potem prowadzący i współprowadzący mogą nagrywać, o ile ich organizacja nie wyłączy tej funkcji.",
    ],
    download: "Serwer pobierze FFmpeg i ffprobe (LGPL) z GitHub oraz OpenH264 bezpośrednio od Cisco.",
    later: retry => `Naciśnij Enter, aby pominąć. Aby zainstalować narzędzia później, uruchom ${retry}.`,
    ask: "Zainstalować narzędzia do nagrywania spotkań na tym serwerze?",
  },
  "sk-SK": {
    details: [
      "Stretnutia sa nahrávajú na tomto serveri Open Workspace.",
      "Účastníci nepotrebujú ďalší softvér.",
      "Nahrávanie zostane vypnuté, kým ho nepovolí správca nasadenia.",
      "Potom môžu hostitelia a spoluhostitelia nahrávať, ak ich organizácia túto možnosť nezakáže.",
    ],
    download: "Tento server stiahne FFmpeg a ffprobe (LGPL) zo služby GitHub a OpenH264 priamo od spoločnosti Cisco.",
    later: retry => `Stlačením klávesu Enter krok preskočíte. Ak chcete nástroje nainštalovať neskôr, spustite ${retry}.`,
    ask: "Nainštalovať na tento server nástroje na nahrávanie stretnutí?",
  },
  "id-ID": {
    details: [
      "Perekaman rapat berjalan di server Open Workspace ini.",
      "Peserta tidak memerlukan perangkat lunak tambahan.",
      "Perekaman tetap nonaktif sampai diizinkan oleh administrator penerapan.",
      "Setelah itu, penyelenggara dan rekan penyelenggara dapat merekam kecuali organisasi mereka menonaktifkannya.",
    ],
    download: "Server ini akan mendownload FFmpeg dan ffprobe (LGPL) dari GitHub serta OpenH264 langsung dari Cisco.",
    later: retry => `Tekan Enter untuk melewati langkah ini. Untuk menginstal nanti, jalankan ${retry}.`,
    ask: "Instal alat perekaman rapat di server ini?",
  },
  "vi-VN": {
    details: [
      "Cuộc họp được ghi trên máy chủ Open Workspace này.",
      "Người tham gia không cần cài đặt phần mềm bổ sung.",
      "Chức năng ghi vẫn tắt cho đến khi quản trị viên triển khai cho phép.",
      "Sau đó, người chủ trì và đồng chủ trì có thể ghi cuộc họp trừ khi tổ chức của họ tắt tính năng này.",
    ],
    download: "Máy chủ sẽ tải FFmpeg và ffprobe (LGPL) từ GitHub và tải OpenH264 trực tiếp từ Cisco.",
    later: retry => `Nhấn Enter để bỏ qua. Để cài đặt sau, hãy chạy ${retry}.`,
    ask: "Cài đặt công cụ ghi cuộc họp trên máy chủ này?",
  },
  "ar-SA": {
    details: [
      "تُسجّل الاجتماعات على خادم Open Workspace هذا.",
      "لا يحتاج المشاركون إلى برامج إضافية.",
      "يبقى التسجيل معطّلًا حتى يسمح به مشرف النشر.",
      "يمكن بعدها للمضيفين والمضيفين المشاركين التسجيل ما لم تعطّل مؤسستهم هذه الميزة.",
    ],
    download: "سينزّل هذا الخادم FFmpeg وffprobe ‏(LGPL) من GitHub وOpenH264 مباشرةً من Cisco.",
    later: retry => `اضغط على Enter للتخطي. للتثبيت لاحقًا، شغّل \u2068${retry}\u2069.`,
    ask: "هل تريد تثبيت أدوات تسجيل الاجتماعات على هذا الخادم؟",
  },
  "fa-IR": {
    details: [
      "ضبط جلسه روی این سرور Open Workspace انجام می‌شود.",
      "شرکت‌کنندگان به نرم‌افزار دیگری نیاز ندارند.",
      "ضبط تا زمانی که مدیر استقرار اجازه ندهد خاموش می‌ماند.",
      "سپس میزبان‌ها و میزبان‌های مشترک می‌توانند جلسه را ضبط کنند، مگر اینکه سازمانشان این قابلیت را غیرفعال کند.",
    ],
    download: "این سرور FFmpeg و ffprobe ‏(LGPL) را از GitHub و OpenH264 را مستقیماً از Cisco بارگیری می‌کند.",
    later: retry => `برای رد شدن Enter را فشار دهید. برای نصب در آینده، \u2068${retry}\u2069 را اجرا کنید.`,
    ask: "ابزارهای ضبط جلسه روی این سرور نصب شوند؟",
  },
} satisfies Record<InstallerLanguage, { details: string[]; download: string; later(retry: string): string; ask: string }>;

// Both installation commands keep the supplied attribution and the terminal's explicit yes/no keys intact.
export function recorderPrompt(locale: string, retry: string, codecNotice: string) {
  const words = recorderMessages[installerLanguage(locale)];
  return [...words.details, "", words.download, codecNotice, "", words.later(retry), words.ask + " [y/N] "].join("\n");
}

export const installerMessages = {
  ...cohortTerminal,
  "en-US": {
    data: (path: string) => `Where should the workspace keep its data? [${path}] `,
    core: (names: string[]) => "Choose the features of this workspace. The core is always installed: " + names.join(", ") + ".",
    option: (name: string, description: string) => `${name}: ${description}`,
    choose: "Type the numbers to tick or untick, separated by spaces, or press Enter to install these: ",
    invalid: (value: string) => `${value} is not one of the numbers.`,
    unknown: (ids: string[], available: string[]) => `${ids.join(", ")} ${ids.length === 1 ? "is" : "are"} no feature. There are ${available.join(", ")}.`,
    planned: (ids: string[]) => `${ids.join(", ")} ${ids.length === 1 ? "is" : "are"} planned and not built yet.`,
    installing: (ids: string[], path: string) => `Installing ${ids.length} features in ${path}: ${ids.join(", ")}.`,
  },
  "zh-CN": {
    data: (path: string) => `工作区数据保存在哪里？[${path}] `,
    core: (names: string[]) => `请选择要安装的功能。以下核心功能会自动安装：${names.join("、")}。`,
    option: (name: string, description: string) => `${name}：${description}`,
    choose: "输入编号以选中或取消选中，可用空格分隔多个编号。按 Enter 安装已选功能：",
    invalid: (value: string) => `列表中没有编号 ${value}，请输入列表中的编号。`,
    unknown: (ids: string[], available: string[]) => `没有这些功能：${ids.join("、")}。可用的功能有：${available.join("、")}。`,
    planned: (ids: string[]) => `以下功能尚在规划中，暂时无法安装：${ids.join("、")}。`,
    installing: (ids: string[], path: string) => `正在将 ${ids.length} 项功能安装到 ${path}：${ids.join("、")}。`,
  },
};
