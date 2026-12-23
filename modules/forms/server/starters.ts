import { defaultPostSubmit } from "@open-workspace/forms-contracts";
import { chineseDefaults } from "./starters.zh-CN.ts";
import arSA from "./starter-locales/ar-SA.ts";
import caES from "./starter-locales/ca-ES.ts";
import deDE from "./starter-locales/de-DE.ts";
import esES from "./starter-locales/es-ES.ts";
import faIR from "./starter-locales/fa-IR.ts";
import frFR from "./starter-locales/fr-FR.ts";
import idID from "./starter-locales/id-ID.ts";
import itIT from "./starter-locales/it-IT.ts";
import jaJP from "./starter-locales/ja-JP.ts";
import koKR from "./starter-locales/ko-KR.ts";
import plPL from "./starter-locales/pl-PL.ts";
import ptBR from "./starter-locales/pt-BR.ts";
import ruRU from "./starter-locales/ru-RU.ts";
import skSK from "./starter-locales/sk-SK.ts";
import viVN from "./starter-locales/vi-VN.ts";
import zhHK from "./starter-locales/zh-HK.ts";
import zhTW from "./starter-locales/zh-TW.ts";

const englishDefaults = {
  title: "Untitled form",
  section: "Section 1",
  question: "Untitled question",
  numberedQuestion: (number: number) => `Question ${number}`,
  name: "Name",
  options: ["Option 1", "Option 2"],
  confirmation: defaultPostSubmit().confirmationMessage,
  responses: (title: string) => `${title} (Responses)`,
  noQuestions: "The model returned no usable new questions. Try a more specific prompt.",
  choiceRequired: "Choose an existing multiple-choice, checkbox or dropdown question.",
  modelUnavailable: "No AI models service is available in this workspace.",
  writtenResponseRequired: "A summary needs at least one written response.",
  missingSummary: "The model did not return a response summary. Try again.",
  invalidImage: "Invalid form image.",
  invalidFormat: "Invalid form text formatting or link.",
  invalidFiles: "Expected Drive file IDs and names.",
  invalidStyle: "Invalid form text style.",
  titleRequired: "A form title is required.",
  fieldAccess: "Choose a smart table you can edit.",
  fieldChanged: "A linked field has changed. The form editor needs to select it again.",
  invalidBinding: "Choose each field once from the same table. Check the field types and choices.",
};

const defaults = new Map<string, typeof englishDefaults>([
  ["zh-CN", chineseDefaults],
  ["ar-SA", arSA],
  ["ca-ES", caES],
  ["de-DE", deDE],
  ["es-ES", esES],
  ["fa-IR", faIR],
  ["fr-FR", frFR],
  ["id-ID", idID],
  ["it-IT", itIT],
  ["ja-JP", jaJP],
  ["ko-KR", koKR],
  ["pl-PL", plPL],
  ["pt-BR", ptBR],
  ["ru-RU", ruRU],
  ["sk-SK", skSK],
  ["vi-VN", viVN],
  ["zh-HK", zhHK],
  ["zh-TW", zhTW],
]);

export const starterDefaults = (locale?: string) => defaults.get(locale ?? "") ?? englishDefaults;
