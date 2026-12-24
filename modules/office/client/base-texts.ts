import { starterTexts } from "./starter-texts.ts";

export type BaseTexts = typeof import("./base-text/en-US.ts").default;
export const loadBaseTexts = starterTexts<BaseTexts>(locale => import(`./base-text/${locale}.ts`));
