import type { DocLayout } from "./doc-layout.ts";
import type { DocTexts, SmartDocTexts } from "./doc-texts.ts";
import { annualreport } from "./doc-reports.ts";
import { teamroom } from "./doc-meetings.ts";
import { ceramics, campaign, consult } from "./doc-proposals.ts";
import { inside, casebook, progress, friday } from "./doc-updates.ts";
import { formal, decision, forest, yearbook } from "./doc-editions.ts";
import { encore, credits, neighbours, dispatch } from "./doc-features.ts";
import { operating, invitation, graduatecv, finance } from "./doc-profiles.ts";
import { clientroom, oneonone, bookshelf, weekplan } from "./doc-workspaces.ts";
import { handbook, teatime, studyroom, palette } from "./doc-indexes.ts";
import { storyboard, focusday, petcare, folioindex } from "./doc-stories.ts";
import { responsibility, validate, balance } from "./doc-plans.ts";
import { reflection, intentions, outline, timetable } from "./doc-journals.ts";

function starters<T extends object>(designs: {
  [K in keyof T]: (layout: DocLayout, text: T[K]) => Promise<void>;
}) {
  return async (layout: DocLayout, id: string, texts: T) => {
    if (!Object.hasOwn(designs, id)) throw new Error(`Unknown document starter: ${id}`);
    const key = id as keyof T;
    await designs[key](layout, texts[key]);
    layout.finish();
  };
}

export const startDocument = starters<DocTexts>({
  annualreport,
  ceramics, campaign, consult,
  inside, casebook, progress, friday,
  formal, decision, forest, yearbook,
  encore, credits, neighbours, dispatch,
  operating, invitation, graduatecv, finance,
});

export const startSmartDocument = starters<SmartDocTexts>({
  teamroom,
  clientroom, oneonone, bookshelf, weekplan,
  handbook, teatime, studyroom, palette,
  storyboard, focusday, petcare, folioindex,
  responsibility, validate, balance,
  reflection, intentions, outline, timetable,
});
