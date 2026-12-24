import { starterTexts } from "./starter-texts.ts";

export type SlideTexts = typeof import("./slide-text/en-US.ts").default;
export const loadSlideTexts = starterTexts<SlideTexts>(locale => import(`./slide-text/${locale}.ts`));
