import { starterTexts } from "./starter-texts.ts";

export type SheetTexts = typeof import("./sheet-text/en-US.ts").default;
export const loadSheetTexts = starterTexts<SheetTexts>(locale => import(`./sheet-text/${locale}.ts`));
