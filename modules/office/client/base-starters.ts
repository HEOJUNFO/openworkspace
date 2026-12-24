import type { FBase } from "@univerjs-pro/bases/facade";
import {
  BaseFieldType, BaseFilterConjunction, BaseFilterOperator, BaseViewType, ImageSourceType,
  type BaseCellValue, type IGalleryViewConfig, type IKanbanViewConfig,
} from "@univerjs/core";
import { printedPhoto, type Photograph } from "./starter-photos";
import { baseCollection } from "./base-collections.ts";
import { addReport } from "./base-report";
import type { BaseTexts } from "./base-texts.ts";

const colors = ["#ffe2c0", "#dce9ff", "#ebddff", "#cef2e0", "#ffd9df", "#d3eef2", "#f2f0b6"];

async function picture(key: Photograph) {
  const source = await printedPhoto(key, 480, 270);
  const size = atob(source.split(",")[1]).length;
  return [{ id: crypto.randomUUID(), name: key + ".jpg", source, sourceType: ImageSourceType.BASE64, mimeType: "image/jpeg", size }];
}

/** Create through the same facade as a manual edit so record identities and attachment indexes are allocated per copy. */
export async function populateBase(base: FBase, id: string, text: BaseTexts) {
  const collection = baseCollection(id, text);
  if (!collection) return;
  const { name, primary, columns, rows, view, group, focus, report } = collection;
  const table = base.getTables()[0];
  table.setName(name);
  table.getPrimaryField().setName(primary);
  const titleFieldId = table.getPrimaryFieldId();
  const grid = table.getViews()[0];
  grid.setName(text.views.all);
  grid.setFieldWidth(titleFieldId, 224);
  const ids: Record<string, string> = {};
  const fields = columns.map(([key, label, type, width]) => {
    const options = typeof type === "object" ? Object.entries(type).map(([id, name], i) => ({ id, name, color: colors[i % colors.length] })) : [];
    const add = () => {
      switch (type) {
        case "photo": return table.addField(label, BaseFieldType.Attachment);
        case "text": return table.addField(label, BaseFieldType.Text);
        case "date": return table.addField(label, BaseFieldType.Date, { field: { config: { pattern: "yyyy-mm-dd" } } });
        case "email": return table.addField(label, BaseFieldType.Email);
        case "rating": return table.addField(label, BaseFieldType.Rating, { field: { config: { max: 5 } } });
        case "currency": return table.addField(label, BaseFieldType.Currency, { field: { config: { currencySymbol: "$", useThousands: true } } });
        case "number": return table.addField(label, BaseFieldType.Number);
        case "progress": return table.addField(label, BaseFieldType.Progress, { field: { config: { color: "#12a781", format: "percent" } } });
        default: return table.addField(label, BaseFieldType.SingleSelect, { field: { config: { options } } });
      }
    };
    const fieldId = add().getId();
    ids[key] = fieldId;
    grid.setFieldWidth(fieldId, width ?? 146);
    return { fieldId, type };
  });
  const now = new Date();
  // A day in the current month becomes an absolute serial on creation and stays put on subsequent opens.
  const month = (Date.UTC(now.getFullYear(), now.getMonth(), 0) - Date.UTC(1899, 11, 30)) / 86_400_000;
  table.addRecords(await Promise.all(rows.map(async ([title, ...cells]) => {
    const values: Record<string, BaseCellValue> = { [titleFieldId]: title };
    for (const [i, { fieldId, type }] of fields.entries()) {
      const value = cells[i];
      if (value == null) continue;
      if (type === "photo") values[fieldId] = await picture(value as Photograph);
      else if (type === "date") values[fieldId] = month + Number(value);
      else values[fieldId] = value;
    }
    return { values };
  })));

  const groupFieldId = ids[group];
  const coverFieldId = fields.find(f => f.type === "photo")?.fieldId;
  const fieldIds = fields.map(f => f.fieldId).filter(key => key !== coverFieldId && key !== groupFieldId);
  if (view === "gallery") {
    const config: IGalleryViewConfig = {
      card: { titleFieldId, fieldIds: [groupFieldId, ...fieldIds], coverFieldId },
      coverFieldId, cardSize: "medium", showFieldNames: true,
    };
    table.createView(text.views.collection, BaseViewType.Gallery, { index: 0, view: { config } });
  }
  if (collection.by) {
    const config: IKanbanViewConfig = {
      groupFieldId, coverFieldId, card: { titleFieldId, fieldIds, coverFieldId }, showFieldNames: true,
    };
    table.createView(collection.by, BaseViewType.Kanban, { index: view === "kanban" ? 0 : 1, view: { config } });
  }
  if (collection.dates) {
    const [start, end] = collection.dates;
    const dateFields = {
      titleFieldId, startDateFieldId: ids[start], endDateFieldId: end && ids[end],
      displayColor: { type: "selectField" as const, fieldId: groupFieldId },
    };
    if (view === "gantt") {
      table.createView(text.views.roadmap, BaseViewType.Gantt, { index: 0, view: { config: {
        ...dateFields, scale: "quarter", leftPaneWidth: 350, showTodayLine: true, progressFieldId: fields.find(f => f.type === "progress")?.fieldId,
      } } });
    }
    table.createView(text.views.schedule, BaseViewType.Calendar, { index: view === "calendar" ? 0 : 1, view: { config: {
      ...dateFields, mode: "month", colorFieldId: groupFieldId,
    } } });
  }
  const [label, column, operand] = focus;
  const fieldId = ids[column];
  const filtered = table.createView(label, BaseViewType.Grid, { view: { fieldSettings: grid.getView().fieldSettings } });
  filtered.setFilter({ conjunction: BaseFilterConjunction.AND, conditions: [{ fieldId, operator: BaseFilterOperator.IS, operand }] });
  if (report) addReport(base, table, ids, report);
}
