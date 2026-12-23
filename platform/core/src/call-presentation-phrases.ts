// The literal commands in Meet's voice hints. File names fill the one open slot and are never translated.
interface LecturePhrases {
  present: string;
  lecture: string;
  pauseLecture: string;
  resumeLecture: string;
  stopLecture: string;
}

export const lecturePhrases: Readonly<Record<string, LecturePhrases>> = {
  "en-US": {
    present: "present {file}", lecture: "start the lecture",
    pauseLecture: "pause lecture", resumeLecture: "resume lecture", stopLecture: "stop lecture",
  },
  "zh-CN": {
    present: "打开{file}并开始演讲", lecture: "开始演讲",
    pauseLecture: "暂停演讲", resumeLecture: "继续演讲", stopLecture: "停止演讲",
  },
  "zh-TW": {
    present: "開啟{file}並開始演講", lecture: "開始演講",
    pauseLecture: "暫停演講", resumeLecture: "繼續演講", stopLecture: "停止演講",
  },
  "zh-HK": {
    present: "開啟{file}並開始演講", lecture: "開始演講",
    pauseLecture: "暫停演講", resumeLecture: "繼續演講", stopLecture: "停止演講",
  },
  "ja-JP": {
    present: "ファイル{file}を発表して", lecture: "講義を始めて",
    pauseLecture: "講義を一時停止して", resumeLecture: "講義を再開して", stopLecture: "講義を終了して",
  },
  "ko-KR": {
    present: "파일 {file} 발표해 줘", lecture: "강의 시작해 줘",
    pauseLecture: "강의 일시 정지해 줘", resumeLecture: "강의 재개해 줘", stopLecture: "강의 종료해 줘",
  },
  "fr-FR": {
    present: "présente le fichier {file}", lecture: "commence l’exposé",
    pauseLecture: "mets l’exposé en pause", resumeLecture: "reprends l’exposé", stopLecture: "arrête l’exposé",
  },
  "de-DE": {
    present: "präsentiere die Datei {file}", lecture: "starte den Vortrag",
    pauseLecture: "pausiere den Vortrag", resumeLecture: "setze den Vortrag fort", stopLecture: "beende den Vortrag",
  },
  "es-ES": {
    present: "presenta el archivo {file}", lecture: "inicia la exposición",
    pauseLecture: "pausa la exposición", resumeLecture: "reanuda la exposición", stopLecture: "termina la exposición",
  },
  "ca-ES": {
    present: "presenta el fitxer {file}", lecture: "inicia l’exposició",
    pauseLecture: "pausa l’exposició", resumeLecture: "reprèn l’exposició", stopLecture: "acaba l’exposició",
  },
  "it-IT": {
    present: "presenta il file {file}", lecture: "inizia la lezione",
    pauseLecture: "metti in pausa la lezione", resumeLecture: "riprendi la lezione", stopLecture: "termina la lezione",
  },
  "pt-BR": {
    present: "apresente o arquivo {file}", lecture: "inicie a apresentação",
    pauseLecture: "pause a apresentação", resumeLecture: "retome a apresentação", stopLecture: "encerre a apresentação",
  },
  "ru-RU": {
    present: "покажи файл {file}", lecture: "начни лекцию",
    pauseLecture: "приостанови лекцию", resumeLecture: "продолжи лекцию", stopLecture: "заверши лекцию",
  },
  "pl-PL": {
    present: "zaprezentuj plik {file}", lecture: "rozpocznij wykład",
    pauseLecture: "wstrzymaj wykład", resumeLecture: "wznów wykład", stopLecture: "zakończ wykład",
  },
  "sk-SK": {
    present: "prezentuj súbor {file}", lecture: "začni prednášku",
    pauseLecture: "pozastav prednášku", resumeLecture: "pokračuj v prednáške", stopLecture: "ukonči prednášku",
  },
  "id-ID": {
    present: "presentasikan file {file}", lecture: "mulai pemaparan",
    pauseLecture: "jeda pemaparan", resumeLecture: "lanjutkan pemaparan", stopLecture: "akhiri pemaparan",
  },
  "vi-VN": {
    present: "trình bày tệp {file}", lecture: "bắt đầu bài giảng",
    pauseLecture: "tạm dừng bài giảng", resumeLecture: "tiếp tục bài giảng", stopLecture: "kết thúc bài giảng",
  },
  "ar-SA": {
    present: "اعرض الملف {file}", lecture: "ابدأ الشرح",
    pauseLecture: "أوقف الشرح مؤقتًا", resumeLecture: "استأنف الشرح", stopLecture: "أنهِ الشرح",
  },
  "fa-IR": {
    present: "فایل {file} را ارائه کن", lecture: "سخنرانی را شروع کن",
    pauseLecture: "سخنرانی را موقتاً متوقف کن", resumeLecture: "سخنرانی را ادامه بده", stopLecture: "سخنرانی را تمام کن",
  },
};
