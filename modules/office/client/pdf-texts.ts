import { starterTexts } from "./starter-texts.ts";

export type PdfTexts = typeof import("./pdf-text/en-US.ts").default;
export const loadPdfTexts = starterTexts<PdfTexts>(locale => import(`./pdf-text/${locale}.ts`));
