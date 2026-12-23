import simple from "./template-words.ts";
import starter from "./starter-words.ts";
import showcase from "./showcase-words.ts";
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

const english = { simple, starter, showcase };
export type SiteWords = typeof english;
const catalogs = new Map<string, SiteWords>([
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

export const starterWords = (locale?: string) => catalogs.get(locale ?? "") ?? english;
