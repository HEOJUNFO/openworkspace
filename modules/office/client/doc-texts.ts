import { starterTexts } from "./starter-texts.ts";

export type DocTexts = typeof import("./doc-text/en-US.ts").default;
export type SmartDocTexts = typeof import("./doc-text-smart/en-US.ts").default;

export const loadDocTexts = starterTexts<DocTexts>(locale => import(`./doc-text/${locale}.ts`));
export const loadSmartDocTexts = starterTexts<SmartDocTexts>(locale => import(`./doc-text-smart/${locale}.ts`));
