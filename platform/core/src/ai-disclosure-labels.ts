import { interfaceLanguageTag } from "./localization.ts";

// These labels also appear in synchronous file exports and connector requests, outside any page or server catalog.
interface DisclosureLabels {
  generated: string;
  contains: string;
  badge: string;
  secretary: string;
  assistant: string;
  named: string;
  anonymous: string;
}

const labels: Record<string, DisclosureLabels> = {
  "en-US": {
    generated: "AI-generated", contains: "Contains AI-generated content", badge: "AI", secretary: "AI", assistant: "AI Assistant",
    named: "Hello, I am {name}, an AI assistant in this meeting.",
    anonymous: "Hello, I am an AI assistant in this meeting.",
  },
  "zh-CN": {
    generated: "AI 生成", contains: "包含 AI 生成内容", badge: "AI 助手", secretary: "AI 秘书", assistant: "AI 秘书",
    named: "你好，我是本次会议的 AI 助手 {name}。",
    anonymous: "你好，我是本次会议的 AI 助手。",
  },
  "zh-TW": {
    generated: "AI 生成", contains: "含有 AI 生成的內容", badge: "AI 助理", secretary: "AI 秘書", assistant: "AI 秘書",
    named: "你好，我是這場會議的 AI 助理 {name}。",
    anonymous: "你好，我是這場會議的 AI 助理。",
  },
  "zh-HK": {
    generated: "AI 生成", contains: "包含 AI 生成的內容", badge: "AI 助理", secretary: "AI 秘書", assistant: "AI 秘書",
    named: "你好，我是這次會議的 AI 助理 {name}。",
    anonymous: "你好，我是這次會議的 AI 助理。",
  },
  "ja-JP": {
    generated: "AI 生成", contains: "AI 生成コンテンツを含みます", badge: "AI", secretary: "AI", assistant: "AI アシスタント",
    named: "こんにちは。この会議の AI アシスタントの {name} です。",
    anonymous: "こんにちは。この会議の AI アシスタントです。",
  },
  "ko-KR": {
    generated: "AI 생성", contains: "AI 생성 콘텐츠 포함", badge: "AI", secretary: "AI", assistant: "AI 어시스턴트",
    named: "안녕하세요. 이 회의의 AI 어시스턴트 {name}입니다.",
    anonymous: "안녕하세요. 이 회의의 AI 어시스턴트입니다.",
  },
  "fr-FR": {
    generated: "Généré par IA", contains: "Contient du contenu généré par IA", badge: "IA", secretary: "IA", assistant: "Assistant IA",
    named: "Bonjour, je suis {name}, l’assistant IA de cette réunion.",
    anonymous: "Bonjour, je suis l’assistant IA de cette réunion.",
  },
  "de-DE": {
    generated: "KI-generiert", contains: "Enthält KI-generierte Inhalte", badge: "KI", secretary: "KI", assistant: "KI-Assistenz",
    named: "Hallo, ich bin {name}, die KI-Assistenz in dieser Besprechung.",
    anonymous: "Hallo, ich bin die KI-Assistenz in dieser Besprechung.",
  },
  "es-ES": {
    generated: "Generado por IA", contains: "Incluye contenido generado por IA", badge: "IA", secretary: "IA", assistant: "Asistente de IA",
    named: "Hola, soy {name}, el asistente de IA de esta reunión.",
    anonymous: "Hola, soy el asistente de IA de esta reunión.",
  },
  "ca-ES": {
    generated: "Generat per IA", contains: "Conté contingut generat per IA", badge: "IA", secretary: "IA", assistant: "Assistent d’IA",
    named: "Hola, soc {name}, l’assistent d’IA d’aquesta reunió.",
    anonymous: "Hola, soc l’assistent d’IA d’aquesta reunió.",
  },
  "it-IT": {
    generated: "Generato dall’IA", contains: "Contiene contenuti generati dall’IA", badge: "IA", secretary: "IA", assistant: "Assistente IA",
    named: "Ciao, sono {name}, l’assistente IA di questa riunione.",
    anonymous: "Ciao, sono l’assistente IA di questa riunione.",
  },
  "pt-BR": {
    generated: "Gerado por IA", contains: "Contém conteúdo gerado por IA", badge: "IA", secretary: "IA", assistant: "Assistente de IA",
    named: "Olá, sou {name}, o assistente de IA desta reunião.",
    anonymous: "Olá, sou o assistente de IA desta reunião.",
  },
  "ru-RU": {
    generated: "Создано ИИ", contains: "Содержит материалы, созданные ИИ", badge: "ИИ", secretary: "ИИ", assistant: "ИИ-помощник",
    named: "Здравствуйте, я {name}, ИИ-помощник на этой встрече.",
    anonymous: "Здравствуйте, я ИИ-помощник на этой встрече.",
  },
  "pl-PL": {
    generated: "Wygenerowane przez AI", contains: "Zawiera treści wygenerowane przez AI", badge: "AI", secretary: "AI", assistant: "Asystent AI",
    named: "Dzień dobry, nazywam się {name} i jestem asystentem AI na tym spotkaniu.",
    anonymous: "Dzień dobry, jestem asystentem AI na tym spotkaniu.",
  },
  "sk-SK": {
    generated: "Vytvorené pomocou AI", contains: "Obsahuje obsah vytvorený pomocou AI", badge: "AI", secretary: "AI", assistant: "Asistent AI",
    named: "Dobrý deň, volám sa {name} a som asistent AI na tomto stretnutí.",
    anonymous: "Dobrý deň, som asistent AI na tomto stretnutí.",
  },
  "id-ID": {
    generated: "Dibuat oleh AI", contains: "Berisi konten buatan AI", badge: "AI", secretary: "AI", assistant: "Asisten AI",
    named: "Halo, saya {name}, asisten AI dalam rapat ini.",
    anonymous: "Halo, saya asisten AI dalam rapat ini.",
  },
  "vi-VN": {
    generated: "Do AI tạo", contains: "Có nội dung do AI tạo", badge: "AI", secretary: "AI", assistant: "Trợ lý AI",
    named: "Xin chào, tôi là {name}, trợ lý AI trong cuộc họp này.",
    anonymous: "Xin chào, tôi là trợ lý AI trong cuộc họp này.",
  },
  "ar-SA": {
    generated: "تم الإنشاء بالذكاء الاصطناعي", contains: "يتضمن محتوى أنشأه الذكاء الاصطناعي", badge: "ذكاء اصطناعي", secretary: "ذكاء اصطناعي", assistant: "مساعد ذكاء اصطناعي",
    named: "مرحبًا، أنا {name}، مساعد الذكاء الاصطناعي في هذا الاجتماع.",
    anonymous: "مرحبًا، أنا مساعد الذكاء الاصطناعي في هذا الاجتماع.",
  },
  "fa-IR": {
    generated: "تولیدشده با هوش مصنوعی", contains: "شامل محتوای تولیدشده با هوش مصنوعی", badge: "هوش مصنوعی", secretary: "هوش مصنوعی", assistant: "دستیار هوش مصنوعی",
    named: "سلام، من {name}، دستیار هوش مصنوعی این جلسه هستم.",
    anonymous: "سلام، من دستیار هوش مصنوعی این جلسه هستم.",
  },
};

export function disclosureLabels(locale?: string): DisclosureLabels {
  return labels[interfaceLanguageTag(locale)];
}

export const disclosureMarkers = new Set(Object.values(labels).flatMap(label => [label.generated, label.badge, label.secretary]));
