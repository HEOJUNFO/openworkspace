import { interfaceLanguageTag } from "@open-workspace/core/localization";
import { englishMeetingWords } from "./meeting-words.ts";
import { englishStarterWords } from "./starter-words.ts";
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
import zhCN from "./starter-locales/zh-CN.ts";
import zhHK from "./starter-locales/zh-HK.ts";
import zhTW from "./starter-locales/zh-TW.ts";

export type StarterCatalog = typeof zhCN;
const translations = new Map<string, StarterCatalog>([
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
  ["zh-CN", zhCN],
  ["zh-HK", zhHK],
  ["zh-TW", zhTW],
]);

const english = { starter: englishStarterWords, meeting: englishMeetingWords, labels: undefined };
export const starterWords = (locale?: string) => translations.get(interfaceLanguageTag(locale)) ?? english;
export const meetingCatalogs = [englishMeetingWords, ...Array.from(translations.values(), copy => copy.meeting)];
