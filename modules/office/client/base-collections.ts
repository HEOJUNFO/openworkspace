import { catalogs } from "./base-catalogs.ts";
import { schedules } from "./base-schedules.ts";
import { reports } from "./base-reports.ts";
import type { Report } from "./base-report.ts";
import type { BaseTexts } from "./base-texts.ts";

type Cell = number | string | null;
type Column = [key: string, name: string, type: "text" | "email" | "date" | "number" | "currency" | "rating" | "progress" | "photo" | Record<string, string>, width?: number];
export interface Collection {
  name: string;
  primary: string;
  columns: Column[];
  rows: Cell[][];
  focus: [name: string, field: string, value: string];
  view: "gallery" | "kanban" | "calendar" | "gantt" | "grid";
  group: string;
  by?: string;
  dates?: [start: string, end?: string];
  report?: Report;
}

const collections = { ...catalogs, ...schedules, ...reports };

export function baseCollection(id: string, text: BaseTexts) {
  return Object.hasOwn(collections, id) ? collections[id](text) : undefined;
}
