import { starterTexts } from "./starter-texts.ts";

export type BoardTexts = typeof import("./board-text/en-US.ts").default;
export const loadBoardTexts = starterTexts<BoardTexts>(locale => import(`./board-text/${locale}.ts`));
