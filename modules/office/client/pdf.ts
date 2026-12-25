import { translate } from "@open-workspace/client-core/i18n";
import { templateById } from "./templates";
import { prepareStarter, starterLocale } from "./starter-locale";
import { loadPdfTexts } from "./pdf-texts";
import { createElement } from "react";
import { UniverPdfsExchangeClientPlugin } from "@univerjs-pro/pdfs-exchange-client";
import "@univerjs-pro/pdfs-exchange-client/facade";
import {
  AlignCenter, AlignJustify, AlignLeft, AlignRight, Eye, FilePlus2, Highlighter, ImagePlus, LayoutGrid, MousePointer2, Pencil, Printer,
  Strikethrough, TextCursorInput, Type, Underline,
} from "@open-workspace/client-core/ui/icons";
import {
  HorizontalAlign, ICommandService, ImageSourceType, IUndoRedoService, IUniverInstanceService, UniverInstanceType,
  type DocumentDataModel, type Injector,
} from "@univerjs/core";
import {
  ApplyPdfHistoryCommand, ApplyPdfMutationBatchMutation, composePdfEditorSessionState, emuToPt, getPdfsEmptySnapshot,
  isSemanticEditableObject, PdfEditorMutationReason, PdfEditorMutationSource, PdfEditorToolMode, pdfEditTextAction,
  PDF_EDITOR_DEFAULT_INK_COLOR, PdfListPresetId, PdfObjectType, PdfTableCellVerticalAlign, resolvePdfTableCellStyle,
  PdfTextAnchor, pdfUpdateParagraphStyleAction, pdfUpdateTextStyleAction, ptToEmu,
  UniverPdfsPlugin, type IPdfEditorMutationBatch, type IPdfEditorSession, type IPdfParagraph, type IPdfTableCellStyle, type IPdfTextObject,
  type PdfDocumentModel, type PdfEditorMutation,
} from "@univerjs-pro/pdfs";
import { UniverPdfEditorPlugin } from "@univerjs-pro/pdfs-editor";
import { UniverPdfsPrintPlugin } from "@univerjs-pro/pdfs-print";
import {
  createPdfCanvasViewport, fitPdfManagedImageIntoPage, getPdfPageVisibleModelBox, IPdfEditorRuntimeService, PdfInsertDividerCommand,
  PdfInsertListCommand, PdfInsertPageCommand, PdfInsertParagraphCommand, PdfInsertService, PdfInsertTableCommand,
  PdfInsertTextBoxCommand, UniverPdfsUIPlugin,
} from "@univerjs-pro/pdfs-ui";
import { DocSelectionManagerService, UniverDocsPlugin } from "@univerjs/docs";
import { AlignOperationCommand, UniverDocsUIPlugin } from "@univerjs/docs-ui";
import { ColorPicker } from "@univerjs/design";
import { connectInjector, CopyCommand, CutCommand, PasteCommand, UniverUIPlugin } from "@univerjs/ui";
import "@univerjs/docs-ui/lib/index.css";
import "@univerjs-pro/pdfs-ui/lib/index.css";
import "@univerjs-pro/pdfs-print/lib/index.css";
import "@univerjs-pro/pdfs/facade";
import type { MenuGroup } from "@open-workspace/client-core/ui/menu";
import type { ToolEntry } from "@open-workspace/client-core/ui/Toolbar";
import { can } from "@open-workspace/client-core/model";
import { createFile, deleteFile, filePartUrl, openForCollaboration, updateFile } from "@open-workspace/client-core/storage";
import { capability, providerId } from "@open-workspace/client-core/surface";
import { phoneFor } from "./phone";
import { commandBridge, packLanguage } from "./commands";
import { watchPermissionAlerts } from "./permission-alerts";
import { createProUniver } from "./pro";
import { rebindSnapshotUnitId } from "./snapshot-unit";
import { syncEditorTheme } from "./theme";
import { nativePanel } from "./NativeMenu";
import { selectionMenu, selectionTools, type SelectionTools } from "./SelectionMenu";
import { TableGridPicker } from "./TableGridPicker";
import type { EditorContext, EditorSession, MountEditor } from "./session";
import {
  accessibilityEntry, commandEntry, commandRun, driveImageEntry, exportEntry, fileMenu, fullScreen, helpMenu,
  historyTools, notificationSettingsEntry, unavailable, undoRedo, zoomMenu, zoomTool, type CommandRef,
} from "./shared";

const localePacks = {
  "en-US": () => Promise.all([
    import("@univerjs/design/locale/en-US"), import("@univerjs/ui/locale/en-US"), import("@univerjs/docs-ui/locale/en-US"),
    import("@univerjs-pro/pdfs-ui/locale/en-US"), import("@univerjs-pro/pdfs-print/locale/en-US"),
  ]),
  "zh-CN": () => Promise.all([
    import("@univerjs/design/locale/zh-CN"), import("@univerjs/ui/locale/zh-CN"), import("@univerjs/docs-ui/locale/zh-CN"),
    import("@univerjs-pro/pdfs-ui/locale/zh-CN"), import("@univerjs-pro/pdfs-print/locale/zh-CN"),
  ]),
  "ja-JP": () => Promise.all([
    import("@univerjs/design/locale/ja-JP"), import("@univerjs/ui/locale/ja-JP"), import("@univerjs/docs-ui/locale/ja-JP"),
    import("@univerjs-pro/pdfs-ui/locale/ja-JP"), import("@univerjs-pro/pdfs-print/locale/ja-JP"),
  ]),
  "zh-TW": () => Promise.all([
    import("@univerjs/design/locale/zh-TW"), import("@univerjs/ui/locale/zh-TW"), import("@univerjs/docs-ui/locale/zh-TW"),
    import("@univerjs-pro/pdfs-ui/locale/zh-TW"), import("@univerjs-pro/pdfs-print/locale/zh-TW"),
  ]),
  "ko-KR": () => Promise.all([
    import("@univerjs/design/locale/ko-KR"), import("@univerjs/ui/locale/ko-KR"), import("@univerjs/docs-ui/locale/ko-KR"),
    import("@univerjs-pro/pdfs-ui/locale/ko-KR"), import("@univerjs-pro/pdfs-print/locale/ko-KR"),
  ]),
  "fr-FR": () => Promise.all([
    import("@univerjs/design/locale/fr-FR"), import("@univerjs/ui/locale/fr-FR"), import("@univerjs/docs-ui/locale/fr-FR"),
    import("@univerjs-pro/pdfs-ui/locale/fr-FR"), import("@univerjs-pro/pdfs-print/locale/fr-FR"),
  ]),
  "es-ES": () => Promise.all([
    import("@univerjs/design/locale/es-ES"), import("@univerjs/ui/locale/es-ES"), import("@univerjs/docs-ui/locale/es-ES"),
    import("@univerjs-pro/pdfs-ui/locale/es-ES"), import("@univerjs-pro/pdfs-print/locale/es-ES"),
  ]),
  "de-DE": () => Promise.all([
    import("@univerjs/design/locale/de-DE"), import("@univerjs/ui/locale/de-DE"), import("@univerjs/docs-ui/locale/de-DE"),
    import("@univerjs-pro/pdfs-ui/locale/de-DE"), import("@univerjs-pro/pdfs-print/locale/de-DE"),
  ]),
  "pt-BR": () => Promise.all([
    import("@univerjs/design/locale/pt-BR"), import("@univerjs/ui/locale/pt-BR"), import("@univerjs/docs-ui/locale/pt-BR"),
    import("@univerjs-pro/pdfs-ui/locale/pt-BR"), import("@univerjs-pro/pdfs-print/locale/pt-BR"),
  ]),
  "ar-SA": () => Promise.all([
    import("@univerjs/design/locale/ar-SA"), import("@univerjs/ui/locale/ar-SA"), import("@univerjs/docs-ui/locale/ar-SA"),
    import("@univerjs-pro/pdfs-ui/locale/ar-SA"), import("@univerjs-pro/pdfs-print/locale/ar-SA"),
  ]),
  "zh-HK": () => Promise.all([
    import("@univerjs/design/locale/zh-HK"), import("@univerjs/ui/locale/zh-HK"), import("@univerjs/docs-ui/locale/zh-HK"),
    import("@univerjs-pro/pdfs-ui/locale/zh-HK"), import("@univerjs-pro/pdfs-print/locale/zh-HK"),
  ]),
  "ca-ES": () => Promise.all([
    import("@univerjs/design/locale/ca-ES"), import("@univerjs/ui/locale/ca-ES"), import("@univerjs/docs-ui/locale/ca-ES"),
    import("@univerjs-pro/pdfs-ui/locale/ca-ES"), import("@univerjs-pro/pdfs-print/locale/ca-ES"),
  ]),
  "it-IT": () => Promise.all([
    import("@univerjs/design/locale/it-IT"), import("@univerjs/ui/locale/it-IT"), import("@univerjs/docs-ui/locale/it-IT"),
    import("@univerjs-pro/pdfs-ui/locale/it-IT"), import("@univerjs-pro/pdfs-print/locale/it-IT"),
  ]),
  "ru-RU": () => Promise.all([
    import("@univerjs/design/locale/ru-RU"), import("@univerjs/ui/locale/ru-RU"), import("@univerjs/docs-ui/locale/ru-RU"),
    import("@univerjs-pro/pdfs-ui/locale/ru-RU"), import("@univerjs-pro/pdfs-print/locale/ru-RU"),
  ]),
  "pl-PL": () => Promise.all([
    import("@univerjs/design/locale/pl-PL"), import("@univerjs/ui/locale/pl-PL"), import("@univerjs/docs-ui/locale/pl-PL"),
    import("@univerjs-pro/pdfs-ui/locale/pl-PL"), import("@univerjs-pro/pdfs-print/locale/pl-PL"),
  ]),
  "sk-SK": () => Promise.all([
    import("@univerjs/design/locale/sk-SK"), import("@univerjs/ui/locale/sk-SK"), import("@univerjs/docs-ui/locale/sk-SK"),
    import("@univerjs-pro/pdfs-ui/locale/sk-SK"), import("@univerjs-pro/pdfs-print/locale/sk-SK"),
  ]),
  "id-ID": () => Promise.all([
    import("@univerjs/design/locale/id-ID"), import("@univerjs/ui/locale/id-ID"), import("@univerjs/docs-ui/locale/id-ID"),
    import("@univerjs-pro/pdfs-ui/locale/id-ID"), import("@univerjs-pro/pdfs-print/locale/id-ID"),
  ]),
  "vi-VN": () => Promise.all([
    import("@univerjs/design/locale/vi-VN"), import("@univerjs/ui/locale/vi-VN"), import("@univerjs/docs-ui/locale/vi-VN"),
    import("@univerjs-pro/pdfs-ui/locale/vi-VN"), import("@univerjs-pro/pdfs-print/locale/vi-VN"),
  ]),
  "fa-IR": () => Promise.all([
    import("@univerjs/design/locale/fa-IR"), import("@univerjs/ui/locale/fa-IR"), import("@univerjs/docs-ui/locale/fa-IR"),
    import("@univerjs-pro/pdfs-ui/locale/fa-IR"), import("@univerjs-pro/pdfs-print/locale/fa-IR"),
  ]),
};

type PdfAlign = "left" | "center" | "right" | "justify";
type PdfAlignTarget =
  | { kind: "textbox"; pageId: string; objectId: string; align: Exclude<PdfAlign, "justify"> }
  | { kind: "story"; storyId: string; blockIds: string[]; align: PdfAlign };

type PdfViewFlag = "showOrganizer" | "showAnnotations" | "continuousScroll";

export interface PdfSession extends EditorSession, SelectionTools {
  /** Inserts an image from a URL, data URL, or Drive part into the currently active page. */
  addImage: (source: string, fromDrivePart?: boolean) => Promise<unknown>;
  /** Returns the currently selected text box, paragraph, list, or table cell target for horizontal alignment. */
  alignTarget: () => PdfAlignTarget | undefined;
  /** Aligns the currently selected text box, paragraph, list, or table cell. */
  alignText: (align: PdfAlign) => Promise<boolean>;
  /** Whether an editable image (overlay or native) is currently selected. */
  hasSelectedImage: () => boolean;
  /** Whether an editable overlay object is currently selected. */
  hasSelectedOverlay: () => boolean;
  /** Whether the current selection can be flipped (image or editable overlay object). */
  hasFlippableSelection: () => boolean;
  /** Whether anything is currently selected for deletion. */
  hasDeletableSelection: () => boolean;
  injector: Injector;
  inkColor: () => string;
  selectedTable: () => { cell?: IPdfTableCellStyle } | undefined;
  toolMode: () => PdfEditorToolMode;
  /** Current boolean state of one PDF view toggle. */
  viewFlag: (key: PdfViewFlag) => boolean;
}

export const phone = true;
export const prepareLocale = (locale: string) => localePacks[packLanguage(locale)]();

function anchorToAlign(anchor: PdfTextAnchor | undefined): Exclude<PdfAlign, "justify"> {
  if (anchor === PdfTextAnchor.MIDDLE) return "center";
  if (anchor === PdfTextAnchor.END) return "right";
  return "left";
}

function alignToAnchor(align: Exclude<PdfAlign, "justify">): PdfTextAnchor {
  if (align === "center") return PdfTextAnchor.MIDDLE;
  if (align === "right") return PdfTextAnchor.END;
  return PdfTextAnchor.START;
}

function toHorizontalAlign(align: PdfAlign): HorizontalAlign {
  if (align === "center") return HorizontalAlign.CENTER;
  if (align === "right") return HorizontalAlign.RIGHT;
  if (align === "justify") return HorizontalAlign.JUSTIFIED;
  return HorizontalAlign.LEFT;
}

function fromHorizontalAlign(align: HorizontalAlign | undefined): PdfAlign | undefined {
  if (align === HorizontalAlign.CENTER) return "center";
  if (align === HorizontalAlign.RIGHT) return "right";
  if (align === HorizontalAlign.JUSTIFIED || align === HorizontalAlign.BOTH || align === HorizontalAlign.DISTRIBUTED) return "justify";
  if (align === HorizontalAlign.LEFT) return "left";
  return undefined;
}

/**
 * Re-aligns cached `text-frame` glyph coordinates per visual line within the text box's width so the PDF
 * canvas renderer draws aligned text immediately (and bypasses any stale `PDF_TEXT_DISPLAY` cache from an
 * earlier inline edit). Returns runs unchanged when `text-frame` glyph positions are not present.
 */
function realignTextFrameRuns(
  runs: IPdfTextObject["runs"],
  bbox: IPdfTextObject["bbox"],
  align: Exclude<PdfAlign, "justify">,
): IPdfTextObject["runs"] {
  if (!runs?.length) return runs;
  const hasTextFrame = runs.some((run) => run.glyphs?.positionSpace === "text-frame" && run.glyphs.positions?.length);
  if (!hasTextFrame) return runs;

  const boxWidthEmu = Math.max(0, bbox[2] - bbox[0]);
  const lineToleranceEmu = ptToEmu(1);
  interface GlyphEntry {
    runIndex: number;
    glyphIndex: number;
    x: number;
    y: number;
    advanceEmu: number;
  }
  const lines: { y: number; entries: GlyphEntry[] }[] = [];
  let currentLine: { y: number; entries: GlyphEntry[] } | undefined;

  runs.forEach((run, runIndex) => {
    const glyphs = run.glyphs;
    const positions = glyphs?.positionSpace === "text-frame" ? glyphs.positions : undefined;
    if (!positions?.length) return;
    const chars = Array.from(run.text);
    const advances = glyphs?.advances;
    const fallbackAdvanceEmu = ptToEmu((run.fontSize || 12) * 0.5);
    chars.forEach((ch, glyphIndex) => {
      const pos = positions[glyphIndex];
      if (!pos || ch === "\n" || ch === "\r") {
        if (ch === "\n" || ch === "\r") currentLine = undefined;
        return;
      }
      const [x, y] = pos;
      if (!Number.isFinite(x) || !Number.isFinite(y)) return;
      const advPt = advances?.[glyphIndex];
      const nextPos = positions[glyphIndex + 1];
      const advanceEmu = advPt !== undefined && Number.isFinite(advPt)
        ? ptToEmu(advPt)
        : nextPos && Math.abs(nextPos[1] - y) <= lineToleranceEmu && nextPos[0] > x
          ? nextPos[0] - x
          : fallbackAdvanceEmu;
      if (!currentLine || Math.abs(currentLine.y - y) > lineToleranceEmu) {
        currentLine = { y, entries: [] };
        lines.push(currentLine);
      }
      currentLine.entries.push({ runIndex, glyphIndex, x, y, advanceEmu });
    });
  });

  if (!lines.length) return runs;
  const nextPositionsByRun = runs.map((run) =>
    run.glyphs?.positionSpace === "text-frame" && run.glyphs.positions
      ? run.glyphs.positions.map(([x, y]): [number, number] => [x, y])
      : undefined,
  );
  for (const line of lines) {
    if (!line.entries.length) continue;
    let lineStart = Infinity;
    let lineEnd = -Infinity;
    for (const entry of line.entries) {
      if (entry.x < lineStart) lineStart = entry.x;
      if (entry.x + entry.advanceEmu > lineEnd) lineEnd = entry.x + entry.advanceEmu;
    }
    const lineWidth = Math.max(0, lineEnd - lineStart);
    const targetStart = align === "right"
      ? Math.max(0, boxWidthEmu - lineWidth)
      : align === "center"
        ? Math.max(0, (boxWidthEmu - lineWidth) / 2)
        : 0;
    const deltaX = targetStart - lineStart;
    for (const entry of line.entries) {
      const positions = nextPositionsByRun[entry.runIndex];
      if (positions?.[entry.glyphIndex]) {
        positions[entry.glyphIndex] = [Math.round(entry.x + deltaX), entry.y];
      }
    }
  }

  return runs.map((run, index) => {
    const positions = nextPositionsByRun[index];
    if (!positions || !run.glyphs) return run;
    return { ...run, glyphs: { ...run.glyphs, positions, positionSpace: "text-frame" as const } };
  });
}

function paragraphsWithAlign(textBox: IPdfTextObject, align: Exclude<PdfAlign, "justify">): IPdfParagraph[] {
  if (textBox.paragraphs?.length) return textBox.paragraphs.map((paragraph) => ({ ...paragraph, align }));
  const runs = textBox.runs ?? [];
  const paragraphs: IPdfParagraph[] = [];
  let current: number[] = [];
  runs.forEach((run, index) => {
    const parts = run.text.split("\n");
    parts.forEach((_part, partIndex) => {
      if (partIndex > 0) {
        paragraphs.push({ runIndexes: current.length ? current : [index], align });
        current = [];
      }
      if (!current.includes(index)) current.push(index);
    });
  });
  paragraphs.push({ runIndexes: current.length ? current : [0], align });
  return paragraphs;
}

function measureImageDimensions(src: string): Promise<{ width: number; height: number }> {
  return new Promise((resolve) => {
    const fallback = { width: 320, height: 200 };
    if (typeof Image === "undefined") return resolve(fallback);
    const img = new Image();
    img.onload = () => resolve({
      width: img.naturalWidth > 0 ? img.naturalWidth : fallback.width,
      height: img.naturalHeight > 0 ? img.naturalHeight : fallback.height,
    });
    img.onerror = () => resolve(fallback);
    img.src = src;
  });
}

function resolvePdfAlignTarget(state: IPdfEditorSession): PdfAlignTarget | undefined {
  const anchor = state.selection.anchors.find((item) => item.id === state.selection.primaryAnchorId) ?? state.selection.anchors[0];
  if (!anchor || !("objectId" in anchor) || !anchor.objectId) return undefined;
  const overlay = state.editState.overlayObjects[anchor.objectId];
  if (!overlay || overlay.object.locked || !isSemanticEditableObject(overlay.object)) return undefined;

  if (overlay.object.type === PdfObjectType.TABLE) {
    const cellId = "cellId" in anchor ? anchor.cellId : undefined;
    const cell = cellId ? overlay.object.cells.find((item) => item.id === cellId) : undefined;
    const story = cell?.contentStoryId ? state.editState.overlayTextStories[cell.contentStoryId] : undefined;
    if (!story?.blocks.length) return undefined;
    return {
      kind: "story",
      storyId: story.id,
      blockIds: story.blocks.map((block) => block.id),
      align: story.blocks[0]?.align ?? "left",
    };
  }

  if (overlay.object.type !== PdfObjectType.TEXT_BOX) return undefined;
  const textBox = overlay.object as IPdfTextObject;
  if (textBox.textStoryId) {
    const story = state.editState.overlayTextStories[textBox.textStoryId];
    if (!story?.blocks.length) return undefined;
    const targetBlockId = "blockId" in anchor && anchor.blockId && story.blocks.some((b) => b.id === anchor.blockId)
      ? anchor.blockId
      : undefined;
    const blocks = targetBlockId ? story.blocks.filter((b) => b.id === targetBlockId) : story.blocks;
    return {
      kind: "story",
      storyId: story.id,
      blockIds: blocks.map((block) => block.id),
      align: blocks[0]?.align ?? "left",
    };
  }

  const current = textBox.paragraphs?.[0]?.align;
  const align: Exclude<PdfAlign, "justify"> = current === "center" || current === "right" || current === "left"
    ? current
    : anchorToAlign(textBox.textAnchor);
  return { kind: "textbox", pageId: overlay.pageId, objectId: textBox.id, align };
}

function resolveSelectedOverlay(state: IPdfEditorSession) {
  const anchor = state.selection.anchors.find((item) => item.id === state.selection.primaryAnchorId) ?? state.selection.anchors[0];
  if (!anchor || !("objectId" in anchor) || !anchor.objectId) return undefined;
  const overlay = state.editState.overlayObjects[anchor.objectId];
  if (!overlay || overlay.object.locked || !isSemanticEditableObject(overlay.object)) return undefined;
  return overlay;
}

export const mount: MountEditor<PdfSession> = async (container, file, data, options) => {
  const { locale } = options;
  // A document collaborated on through the workspace server (W8) is loaded from it instead of made here.
  const together = options.collaboration ? await import("./collaboration") : undefined;
  const joined = together && await together.collaborationPlugins("pdf", container, false, file.protected, file.id, options.view, options.presentation, file.capabilities);
  const mobile = options.review ? undefined : await phoneFor(options.formFactor, () => import("./phone.pdf"));
  const { univer, newAPI } = await createProUniver(locale, prepareLocale(locale), mobile, Boolean(together), together ? file.id : undefined);
  let stopTheme: (() => void) | undefined;
  try {
    // Like Sheets, Docs and Slides, the PDF editor uses the application's menu bar and toolbar.
    univer.registerPlugin(UniverUIPlugin, mobile ? { container } : { container, ribbonType: "grid", header: false, toolbar: false, footer: false });
    univer.registerPlugin(UniverDocsPlugin);
    univer.registerPlugin(UniverDocsUIPlugin, { footer: false });
    univer.registerPlugin(UniverPdfsPlugin);
    univer.registerPlugin(UniverPdfEditorPlugin);
    univer.registerPlugin(UniverPdfsUIPlugin, { editor: { enabled: !options.readOnly && can(file, "canEdit") } });
    if (can(file, "canPrint")) univer.registerPlugin(UniverPdfsPrintPlugin);
    univer.registerPlugin(UniverPdfsExchangeClientPlugin);
    if (joined) together!.register(univer, joined.plugins);

    const api = newAPI();
    stopTheme = syncEditorTheme(api, { darkMode: options.presentation?.darkMode });
    type Data = NonNullable<Parameters<typeof api.createPdf>[0]>;
    watchPermissionAlerts(univer, file, options, joined?.worktree);
    if (together) await together.prepare(univer, api, "pdf", options, file, container);
    const loaded = together && await together.loadUnit(univer, "pdf", file.id, !options.view) ? api.getPdf(file.id) : null;
    if (together && !loaded) throw new Error(translate("office.loadFailure.pdf", locale));
    const initial = getPdfsEmptySnapshot(file.id, file.name);
    const template = !together && !data ? templateById(file.templateId) : undefined;
    if (template?.kind === "pdf") {
      await prepareStarter(locale, async () => {
        const { uiLocale } = await starterLocale(file.id, locale);
        const [starters, text] = await Promise.all([import("./pdf-starters"), loadPdfTexts(uiLocale)]);
        await starters.preparePdf(initial, template.id, text, uiLocale);
      });
    }
    const pdf = loaded || api.createPdf({ ...(data ? rebindSnapshotUnitId(data as Data, file.id) : initial), id: file.id, name: file.name });
    const injector = univer.__getInjector();
    // Read-only viewer mounts register `UniverPdfsUIPlugin` with `editor.enabled = false`, omitting editor DI services.
    const runtime = injector.has(IPdfEditorRuntimeService) ? injector.get(IPdfEditorRuntimeService) : undefined;
    const insertService = injector.has(PdfInsertService) ? injector.get(PdfInsertService) : undefined;
    const commandService = injector.get(ICommandService);
    const docSelectionService = injector.has(DocSelectionManagerService) ? injector.get(DocSelectionManagerService) : undefined;
    const undoRedoService = injector.get(IUndoRedoService);
    const instanceService = injector.get(IUniverInstanceService);
    const editable = !options.readOnly && can(file, "canEdit");
    const collaboration = together ? together.collaborationState(univer, api, file.id, undefined) : undefined;

    const getModel = () => instanceService.getUnit<PdfDocumentModel>(file.id, UniverInstanceType.UNIVER_PDF) ?? undefined;
    const getSessionState = () => {
      const parts = runtime?.getStateParts(file.id);
      return parts ? composePdfEditorSessionState(parts) : undefined;
    };
    const activePage = () => {
      const parts = runtime?.getStateParts(file.id);
      const activeId = parts?.ephemeral.viewport?.activePageId ?? parts?.local.selection.activePageId;
      if (activeId) {
        const matched = pdf.getPages().find((page) => page.getId() === activeId);
        if (matched) return matched;
      }
      return pdf.getPageByIndex(0);
    };

    /** Applies one or more durable PDF mutations atomically with undo/redo and live canvas invalidation. */
    async function commitMutations(reason: PdfEditorMutationReason, mutations: PdfEditorMutation[]): Promise<boolean> {
      const model = getModel();
      if (!model || !mutations.length) return false;
      const now = Date.now();
      const baseRevision = model.getEditState().revision;
      const batch: IPdfEditorMutationBatch = {
        id: `${file.id}:batch:${crypto.randomUUID().slice(0, 12)}`,
        documentId: file.id,
        reason,
        createdAt: now,
        baseRevision,
        atomic: true,
        mutations: mutations.map((mutation, index) => ({ ...mutation, sequence: baseRevision + index + 1 })),
      };
      const applied = await commandService.executeCommand(ApplyPdfMutationBatchMutation.id, { unitId: file.id, batch });
      if (!applied) return false;
      runtime?.recordMutationBatch(file.id, batch, true);
      const inverses = batch.mutations.map((mutation) => mutation.inverse).reverse();
      if (inverses.every((inverse): inverse is PdfEditorMutation => Boolean(inverse))) {
        if (!instanceService.getFocusedUnit()) instanceService.focusUnit(file.id);
        undoRedoService.pushUndoRedo({
          unitID: file.id,
          id: batch.id,
          undoMutations: [{ id: ApplyPdfHistoryCommand.id, params: { unitId: file.id, source: PdfEditorMutationSource.UNDO, mutations: inverses, atomic: true } }],
          redoMutations: [{ id: ApplyPdfHistoryCommand.id, params: { unitId: file.id, source: PdfEditorMutationSource.REDO, mutations: batch.mutations, atomic: true } }],
        });
      }
      return true;
    }

    const activeInlineDoc = (): DocumentDataModel | undefined => {
      if (!runtime) return undefined;
      const focused = instanceService.getFocusedUnit();
      if (focused?.type === UniverInstanceType.UNIVER_DOC && runtime.getTextEditorHostUnitId(focused.getUnitId()) === file.id) {
        return focused as DocumentDataModel;
      }
      return instanceService.getAllUnitsForType<DocumentDataModel>(UniverInstanceType.UNIVER_DOC)
        .find((doc) => runtime.getTextEditorHostUnitId(doc.getUnitId()) === file.id);
    };

    const alignTarget = (): PdfAlignTarget | undefined => {
      if (!editable) return undefined;
      const state = getSessionState();
      const base = state ? resolvePdfAlignTarget(state) : undefined;
      const inlineDoc = activeInlineDoc();
      if (!inlineDoc) return base;
      const liveAlign = fromHorizontalAlign(inlineDoc.getBody()?.paragraphs?.[0]?.paragraphStyle?.horizontalAlign);
      if (base?.kind === "textbox") {
        const safeAlign = liveAlign && liveAlign !== "justify" ? liveAlign : base.align;
        return { ...base, align: safeAlign };
      }
      if (base?.kind === "story") {
        return { ...base, align: liveAlign ?? base.align };
      }
      return { kind: "story", storyId: "", blockIds: [], align: liveAlign ?? "left" };
    };

    const hasSelectedImage = (): boolean => {
      if (!editable || !insertService) return false;
      const selected = insertService.getSelectedImage()?.object;
      return Boolean(selected && selected.type === PdfObjectType.IMAGE && !selected.locked && isSemanticEditableObject(selected));
    };

    const hasSelectedOverlay = (): boolean => {
      if (!editable) return false;
      const state = getSessionState();
      return Boolean(state && resolveSelectedOverlay(state));
    };

    const tools = selectionTools(injector);
    return {
      selectionTab: tools.selectionTab,
      api, injector, commands: commandBridge(univer),
      ...(collaboration ? { collaboration } : {}),
      prepareSave() { void runtime?.commitCanvasEdit(file.id); },
      selectionFormat() {
        const target = alignTarget();
        return target ? { align: target.align } : {};
      },
      watchSelection(acted) {
        if (!runtime) return () => {};
        const stopTools = tools.watchSelection(acted);
        const subscription = runtime.changed$.subscribe((event) => {
          if (event.unitId === file.id) acted();
        });
        return () => { stopTools(); subscription.unsubscribe(); };
      },
      focusPassage({ anchor }) {
        if (anchor.kind !== "page" || !runtime) return false;
        const page = pdf.getPageByIndex(anchor.page - 1);
        return !!page && !!runtime.navigateToPage(file.id, page.getId());
      },
      surface: () => ({
        providerId: providerId("office", "pdf"),
        contentRefs: [capability("drive.pdf.read", { id: file.id }, "The text of the open PDF")],
      }),
      save: () => pdf.save(), dispose: () => { stopTheme?.(); univer.dispose(); },
      exchange: {
        imports: ["pdf"],
        importFile: (source) => api.importPdfToSnapshotAsync(source),
        ...(together ? {
          // Upload raw PDF bytes and let the workspace server convert directly into Drive file parts and a unit,
          // avoiding a huge inline-base64 JSON round-trip through the browser and ensuring images/fonts render.
          importToFile: async (source: File, parentId: string | null) => {
            const created = await createFile("pdf", parentId, {
              name: source.name.replace(/\.[^.]+$/, ""),
              blob: source,
              importName: source.name,
            });
            try {
              await openForCollaboration(created.id);
              return created;
            } catch (error) {
              await updateFile(created.id, { trashedAt: Date.now() }).catch(() => undefined);
              await deleteFile(created.id).catch(() => undefined);
              throw error;
            }
          },
        } : {}),
        exports: {
          pdf: async () => {
            await runtime?.commitCanvasEdit(file.id);
            if (together) await collaboration?.flush();
            const result = together
              ? await api.exportPdfByUnitIdAsync(file.id)
              : await api.exportPdfBySnapshotAsync(pdf.save());
            // The print dialog uses the browser's fonts when Exchange cannot render the text.
            if (!result && can(file, "canPrint")) throw new Error(translate("office.pdf.exportFailedPrint", locale));
            return result;
          },
        },
      },
      preview: () => `${pdf.getPages().length}`,
      // Native automatic fit stops at 100%. Size the widest rotated page to the pane, including its two 12px gutters.
      fitPreview: options.review ? () => {
        const scroll = container.querySelector<HTMLElement>("[data-pdf-scroll-container]");
        if (!scroll?.clientWidth || !scroll.scrollHeight) return false;
        const pages = getModel()?.getDocument().pages ?? [];
        const width = pages.reduce((max, page) => Math.max(max, createPdfCanvasViewport(page, { zoom: 1 }).widthCssPx), 0);
        if (runtime && width > 0) {
          const zoom = Math.max(1, scroll.clientWidth - 24) / width;
          runtime.updateViewport(file.id, { zoom, zoomMode: "manual" });
        }
        return true;
      } : undefined,
      zoom: (ratio) => api.executeCommand("pdf.operation.set-zoom-ratio", { zoomRatio: ratio }),
      addImage: async (source, fromDrivePart = false) => {
        const page = activePage();
        if (!page) return false;
        const pageModel = getModel()?.getDocument().pages.find((item) => item.id === page.getId());
        const probeSrc = fromDrivePart ? filePartUrl(file.id, source) : source;
        const natural = await measureImageDimensions(probeSrc);
        if (pageModel) {
          const bbox = fitPdfManagedImageIntoPage(natural, getPdfPageVisibleModelBox(pageModel));
          return await page.insertImageAsync(source, {
            ...(fromDrivePart ? { imageSourceType: ImageSourceType.UUID } : {}),
            left: emuToPt(bbox[0]),
            top: emuToPt(bbox[1]),
            width: emuToPt(bbox[2] - bbox[0]),
            height: emuToPt(bbox[3] - bbox[1]),
          });
        }
        return await page.insertImageAsync(source, fromDrivePart ? { imageSourceType: ImageSourceType.UUID } : undefined);
      },
      alignTarget,
      alignText: async (align) => {
        if (!editable || !runtime) return false;
        const inlineDoc = activeInlineDoc();
        if (inlineDoc && docSelectionService) {
          const current = alignTarget();
          if (current?.kind === "textbox" && align === "justify") return false;
          const unitId = inlineDoc.getUnitId();
          instanceService.focusUnit(unitId);
          const search = { unitId, subUnitId: unitId };
          let ranges = docSelectionService.getDocRanges(search);
          if (!ranges.length) {
            const endOffset = Math.max(0, (inlineDoc.getBody()?.dataStream.length ?? 2) - 2);
            docSelectionService.replaceDocRanges([{ startOffset: 0, endOffset }], search);
            ranges = docSelectionService.getDocRanges(search);
          }
          const alignType = toHorizontalAlign(align);
          const paragraphs = inlineDoc.getBody()?.paragraphs ?? [];
          const selectedParagraphs = paragraphs.filter((paragraph) =>
            ranges.some((range) => range.startOffset <= paragraph.startIndex && range.endOffset >= paragraph.startIndex)
            || ranges.length === 0,
          );
          const targetParagraphs = selectedParagraphs.length ? selectedParagraphs : paragraphs;
          if (targetParagraphs.length && targetParagraphs.every((p) => p.paragraphStyle?.horizontalAlign === alignType)) {
            return true;
          }
          return Boolean(await commandService.executeCommand(AlignOperationCommand.id, { alignType }));
        }
        await runtime.commitCanvasEdit(file.id);
        const model = getModel();
        const state = getSessionState();
        if (!model || !state) return false;
        const target = resolvePdfAlignTarget(state);
        if (!target) return false;
        const now = Date.now();
        const createId = (prefix: string) => `${file.id}:${prefix}:${crypto.randomUUID().slice(0, 12)}`;
        const actionContext = {
          documentId: file.id,
          editState: model.getEditState(),
          selection: state.selection,
          baseRevision: model.getEditState().revision,
          now,
          createId,
        };

        if (target.kind === "story") {
          const story = model.getEditState().overlayTextStories[target.storyId];
          if (!story) return false;
          const mutations: PdfEditorMutation[] = [];
          for (const blockId of target.blockIds) {
            const currentBlock = story.blocks.find((block) => block.id === blockId);
            if (!currentBlock) continue;
            const res = pdfUpdateParagraphStyleAction.execute(actionContext, {
              storyId: target.storyId,
              blockId,
              patch: { align },
              currentBlock,
            });
            if (res.batch?.mutations.length) mutations.push(...res.batch.mutations);
          }
          return commitMutations(PdfEditorMutationReason.EDIT_STYLE, mutations);
        }

        // Plain TEXT_BOX supports left / center / right via `textAnchor` (and paragraph layout align if committed).
        if (align === "justify") return false;
        const overlay = model.getEditState().overlayObjects[target.objectId];
        if (!overlay || overlay.object.type !== PdfObjectType.TEXT_BOX) return false;
        const textBox = overlay.object as IPdfTextObject;
        const mutations: PdfEditorMutation[] = [];
        const styleResult = pdfUpdateTextStyleAction.execute(actionContext, {
          pageId: target.pageId,
          objectId: target.objectId,
          textAnchor: alignToAnchor(align),
        });
        if (styleResult.batch?.mutations.length) mutations.push(...styleResult.batch.mutations);
        const runs = realignTextFrameRuns(textBox.runs, textBox.bbox, align);
        const text = (runs ?? []).map((run) => run.text).join("");
        const textResult = pdfEditTextAction.execute(actionContext, {
          pageId: target.pageId,
          objectId: target.objectId,
          text,
          runs,
          paragraphs: paragraphsWithAlign(textBox, align),
        });
        if (textResult.batch?.mutations.length) mutations.push(...textResult.batch.mutations);
        return commitMutations(PdfEditorMutationReason.EDIT_STYLE, mutations);
      },
      hasSelectedImage,
      hasSelectedOverlay,
      hasFlippableSelection: () => hasSelectedImage() || hasSelectedOverlay(),
      hasDeletableSelection: () => {
        if (!editable) return false;
        const state = getSessionState();
        return Boolean(state && state.selection.anchors.length > 0);
      },
      inkColor: () => runtime?.getStateParts(file.id)?.local.inkColor ?? PDF_EDITOR_DEFAULT_INK_COLOR,
      selectedTable: () => {
        const state = getSessionState();
        if (!editable || !state) return;
        const table = resolveSelectedOverlay(state)?.object;
        if (table?.type !== PdfObjectType.TABLE) return;
        const anchor = state.selection.anchors.find(item => item.id === state.selection.primaryAnchorId) ?? state.selection.anchors[0];
        const cellId = anchor && "cellId" in anchor ? anchor.cellId : undefined;
        const cell = table.cells.find(item => item.id === cellId);
        return { cell: cell && resolvePdfTableCellStyle(table, cell) };
      },
      toolMode: () => runtime?.getStateParts(file.id)?.local.mode ?? PdfEditorToolMode.SELECT,
      viewFlag: (key) => Boolean(runtime?.getStateParts(file.id)?.ephemeral.view?.[key]),
    };
  } catch (error) {
    stopTheme?.();
    univer.dispose();
    throw error;
  }
};

type Context = EditorContext<PdfSession>;

// Commands of the PDF plugins, by ID.
const commands = {
  print: "pdf.operation.print",
  toolMode: "pdf.command.set-tool-mode",
  pageView: "pdf.command.set-page-view",
  toggleView: "pdf.operation.toggle-view",
  inspector: "pdf.operation.toggle-inspector",
  insertImage: "pdf.command.insert.image",
  deleteSelection: "pdf.command.delete-selection",
  arrange: "pdf.command.arrange-selection",
  flip: "pdf.command.flip-selection",
  rotate: "pdf.command.rotate-image-selection",
  clearInk: "pdf.command.clear-active-page-ink",
  inkColor: "pdf.command.set-ink-color",
  cellStyle: "pdf.command.set-table-cell-style",
  cellFill: "pdf.command.set-table-cell-fill",
} as const;

// The SDK's editing modes that work on existing content, in the order of Adobe Acrobat's comment tools.
const modes = [
  { mode: PdfEditorToolMode.SELECT, label: "Select", icon: MousePointer2 },
  { mode: PdfEditorToolMode.TEXT, label: "Text mode", icon: TextCursorInput },
  { mode: PdfEditorToolMode.VIEW, label: "View mode", icon: Eye },
  { mode: PdfEditorToolMode.HIGHLIGHT, label: "Highlight", icon: Highlighter },
  { mode: PdfEditorToolMode.UNDERLINE, label: "Underline", icon: Underline },
  { mode: PdfEditorToolMode.STRIKEOUT, label: "Strikethrough", icon: Strikethrough },
  { mode: PdfEditorToolMode.INK, label: "Draw", icon: Pencil },
];

// The SDK's 12 PDF list presets (`PdfListPresetId`), matching its exact level 0/1/2 markers in a 3x2 visual grid.
const pdfBullets: readonly { value: PdfListPresetId; label: string; preview: readonly [string, string, string] }[] = [
  { value: PdfListPresetId.UNORDERED_DISC, label: "Filled circles", preview: ["•", "◦", "▪"] },
  { value: PdfListPresetId.UNORDERED_CIRCLE, label: "Hollow circles", preview: ["◦", "•", "▪"] },
  { value: PdfListPresetId.UNORDERED_SQUARE, label: "Squares", preview: ["▪", "•", "◦"] },
  { value: PdfListPresetId.UNORDERED_DIAMOND, label: "Diamonds", preview: ["◆", "◇", "▪"] },
  { value: PdfListPresetId.UNORDERED_CHECK, label: "Check marks", preview: ["✓", "•", "◦"] },
  { value: PdfListPresetId.UNORDERED_ARROW, label: "Arrows", preview: ["➜", "▸", "•"] },
];
const pdfNumberings: readonly { value: PdfListPresetId; label: string; preview: readonly [string, string, string] }[] = [
  { value: PdfListPresetId.ORDERED_DECIMAL_DOT, label: "1., 2., 3.", preview: ["1.", "2.", "3."] },
  { value: PdfListPresetId.ORDERED_DECIMAL_PAREN, label: "1), 2), 3)", preview: ["1)", "2)", "3)"] },
  { value: PdfListPresetId.ORDERED_MULTILEVEL, label: "1., 1.1., 1.1.1.", preview: ["1.", "1.1.", "1.1.1."] },
  { value: PdfListPresetId.ORDERED_ALPHA, label: "A., a., A.", preview: ["A.", "a.", "A."] },
  { value: PdfListPresetId.ORDERED_NUMBER_ALPHA, label: "1., a., 1.", preview: ["1.", "a.", "1."] },
  { value: PdfListPresetId.ORDERED_DECIMAL_ZERO, label: "01., 02., 03.", preview: ["01.", "02.", "03."] },
];

const alignIcons = {
  left: AlignLeft,
  center: AlignCenter,
  right: AlignRight,
  justify: AlignJustify,
} as const;

const execute = (command: { id: string }, params?: object) => ({ session }: Context) => session.commands.execute(command.id, params);

// The organizer still accepts page changes, but there is no active canvas to edit.
const organizing = ({ session }: Context) => session.viewFlag("showOrganizer");
const needsCanvas = (context: Context) => organizing(context) && "selection" as const;

const needsEdit = ({ session, file }: Context) => !can(file, "canEdit") ? "access" as const
  : session.toolMode() === PdfEditorToolMode.VIEW && "selection" as const;
const needsEditableCanvas = (context: Context) => needsCanvas(context) || needsEdit(context);
const needsCell = (context: Context) => needsEditableCanvas(context) || (!context.session.selectedTable()?.cell && "selection" as const);

const needsAlign = (context: Context) => needsEditableCanvas(context) || (!context.session.alignTarget() && "selection" as const);
const needsJustify = (context: Context) => {
  const target = context.session.alignTarget();
  if (needsEditableCanvas(context) || !target) return "selection" as const;
  return target.kind === "textbox" ? ("unsupported" as const) : false;
};

function colorPanel(session: PdfSession, command: string, value: (session: PdfSession) => string | undefined) {
  if (!session.commands.has(command)) return;
  const Picker = connectInjector(ColorPicker, session.injector);
  return ({ session: current }: Context, close: () => void) => createElement(Picker, {
    value: value(current),
    onChange: (value: string) => {
      close();
      void current.commands.execute(command, { value });
    },
  });
}

// Google has no PDF editor, so the menus keep the arrangement of Docs and Slides and add the SDK's PDF tools.
export function menus(session: PdfSession): MenuGroup<Context>[] {
  const command = (id: string, label: string, target: CommandRef, extra?: Parameters<typeof commandEntry<PdfSession>>[4]) =>
    commandEntry(session, id, label, target, extra);
  const needsImage = (context: Context) => needsEditableCanvas(context) || (!context.session.hasSelectedImage() && "selection" as const);
  const needsOverlay = (context: Context) => needsEditableCanvas(context) || (!context.session.hasSelectedOverlay() && "selection" as const);
  const needsFlippable = (context: Context) => needsEditableCanvas(context) || (!context.session.hasFlippableSelection() && "selection" as const);

  return [
    fileMenu<PdfSession>({
      kind: "pdf",
      downloads: [exportEntry("PDF Document (.pdf)", "pdf")],
      print: commandRun(session, commands.print),
    }),
    { id: "edit", label: "Edit", entries: [
      ...undoRedo<PdfSession>().map(entry => entry === "separator" ? entry : { ...entry, blocked: needsEdit }),
      "separator",
      command("edit.cut", "Cut", CutCommand, { shortcut: "Mod+X", blocked: needsEdit }),
      command("edit.copy", "Copy", CopyCommand, { shortcut: "Mod+C" }),
      command("edit.paste", "Paste", PasteCommand, { shortcut: "Mod+V", blocked: needsEdit }),
      "separator",
      command("edit.delete", "Delete", commands.deleteSelection, {
        blocked: context => needsEdit(context) || (!context.session.hasDeletableSelection() && "selection"),
      }),
      "separator",
      command("edit.search", "Find", "pdf.operation.open-search", { shortcut: "Mod+F", blocked: needsCanvas }),
      unavailable("edit.find", "Find and replace", "unsupported", "Mod+Shift+H"),
    ] },
    { id: "view", label: "View", entries: [
      command("view.organizer", "Organize pages", commands.pageView, { checked: organizing }),
      command("view.annotations", "Annotations", commands.toggleView, { params: { key: "showAnnotations" }, blocked: needsCanvas, checked: ({ session: current }) => current.viewFlag("showAnnotations") }),
      command("view.continuous", "Continuous scrolling", commands.toggleView, { params: { key: "continuousScroll" }, blocked: needsCanvas, checked: ({ session: current }) => current.viewFlag("continuousScroll") }),
      command("view.inspector", "Properties panel", commands.inspector),
      unavailable("view.comments", "Comments", "unsupported"),
      "separator",
      zoomMenu<PdfSession>(),
      fullScreen<PdfSession>(),
    ] },
    { id: "insert", label: "Insert", entries: [
      { id: "insert.image", label: "Image", blocked: needsEditableCanvas, children: [
        command("insert.image.upload", "Upload from computer", commands.insertImage),
        driveImageEntry<PdfSession>((current, part) => current.addImage(part, true)),
      ] },
      command("insert.text", "Text box", PdfInsertTextBoxCommand, { blocked: needsEditableCanvas }),
      command("insert.paragraph", "Paragraph", PdfInsertParagraphCommand, { blocked: needsEditableCanvas }),
      { id: "insert.list", label: "List", blocked: needsEditableCanvas, children: [
        {
          id: "insert.list.bullet", label: "Bulleted list", layout: "grid",
          run: session.commands.has(PdfInsertListCommand.id) ? execute(PdfInsertListCommand, { value: PdfListPresetId.UNORDERED_DISC }) : undefined,
          children: pdfBullets.map(({ value, label, preview }) => ({
            ...command(`insert.list.bullet.${value}`, label, PdfInsertListCommand, { params: { value } }),
            preview,
          })),
        },
        {
          id: "insert.list.ordered", label: "Numbered list", layout: "grid",
          run: session.commands.has(PdfInsertListCommand.id) ? execute(PdfInsertListCommand, { value: PdfListPresetId.ORDERED_DECIMAL_DOT }) : undefined,
          children: pdfNumberings.map(({ value, label, preview }) => ({
            ...command(`insert.list.ordered.${value}`, label, PdfInsertListCommand, { params: { value } }),
            literal: true,
            preview,
          })),
        },
      ] },
      {
        id: "insert.table", label: "Table", reason: "plugin", blocked: needsEditableCanvas,
        panel: session.commands.has(PdfInsertTableCommand.id)
          ? ({ session: current }, close) => createElement(TableGridPicker, {
            onClose: close,
            onSelect: (rows, columns) => void current.commands.execute(PdfInsertTableCommand.id, { rows, columns }),
          })
          : undefined,
      },
      command("insert.divider", "Horizontal line", PdfInsertDividerCommand, { blocked: needsEditableCanvas }),
      "separator",
      command("insert.page", "Page", PdfInsertPageCommand, { blocked: needsEdit }),
    ] },
    // The inline PDF editor follows aria-controls back to this trigger before deciding whether to commit on blur.
    { id: "format", label: "Format", triggerData: { "data-u-comp": "ribbon-header-menu" }, entries: [
      selectionMenu("format.text", "Text", "pdf.ribbon.text", ["doc.command.align-action", "pdf.operation.toggle-inspector"]),
      { id: "format.alignment", label: "Align", blocked: needsAlign, children: [
        { id: "format.align.left", label: "Left", blocked: needsAlign, checked: ({ format }) => format.align === "left", run: ({ session: current }) => current.alignText("left") },
        { id: "format.align.center", label: "Center", blocked: needsAlign, checked: ({ format }) => format.align === "center", run: ({ session: current }) => current.alignText("center") },
        { id: "format.align.right", label: "Right", blocked: needsAlign, checked: ({ format }) => format.align === "right", run: ({ session: current }) => current.alignText("right") },
        { id: "format.align.justify", label: "Justified", blocked: needsJustify, checked: ({ format }) => format.align === "justify", run: ({ session: current }) => current.alignText("justify") },
      ] },
      "separator",
      { id: "format.table", label: "Table",
        blocked: context => needsEditableCanvas(context) || (!context.session.selectedTable() && "selection"),
        children: [
          { id: "format.table.theme", label: "Table theme", reason: "plugin", panel: nativePanel(session, "pdf.table.theme-gallery") },
          { id: "format.table.vertical", label: "Vertical alignment", blocked: needsCell, children: [
            { value: PdfTableCellVerticalAlign.TOP, label: "Top" },
            { value: PdfTableCellVerticalAlign.MIDDLE, label: "Middle" },
            { value: PdfTableCellVerticalAlign.BOTTOM, label: "Bottom" },
          ].map(({ value, label }) => command(`format.table.vertical.${value}`, label, commands.cellStyle, {
            params: { verticalAlign: value }, blocked: needsCell,
            checked: ({ session }) => session.selectedTable()?.cell?.verticalAlign === value,
          })) },
          {
            id: "format.table.fill", label: "Cell background", reason: "plugin", blocked: needsCell,
            panel: colorPanel(session, commands.cellFill, current => {
              const color = current.selectedTable()?.cell?.fill?.color;
              return typeof color === "string" ? color : undefined;
            }),
          },
        ],
      },
      { id: "format.image", label: "Image", blocked: needsImage, children: [
        command("format.image.replace", "Replace image", "pdf.command.replace-image-selection", { blocked: needsImage }),
        command("format.image.rotate-clockwise", "Rotate clockwise 90°", commands.rotate, { params: { direction: "right" }, blocked: needsImage }),
        command("format.image.rotate-counter", "Rotate counter-clockwise 90°", commands.rotate, { params: { direction: "left" }, blocked: needsImage }),
        "separator",
        command("format.image.flip-horizontal", "Flip horizontally", commands.flip, { params: { axis: "horizontal" }, blocked: needsImage }),
        command("format.image.flip-vertical", "Flip vertically", commands.flip, { params: { axis: "vertical" }, blocked: needsImage }),
      ] },
    ] },
    { id: "arrange", label: "Arrange", entries: [
      { id: "arrange.order", label: "Order", blocked: needsOverlay, children: [
        command("arrange.order.forward", "Bring forward", commands.arrange, { params: { delta: 1 }, blocked: needsOverlay }),
        command("arrange.order.backward", "Send backward", commands.arrange, { params: { delta: -1 }, blocked: needsOverlay }),
      ] },
      { id: "arrange.flip", label: "Flip", blocked: needsFlippable, children: [
        command("arrange.rotate.horizontal", "Flip horizontally", commands.flip, { params: { axis: "horizontal" }, blocked: needsFlippable }),
        command("arrange.rotate.vertical", "Flip vertically", commands.flip, { params: { axis: "vertical" }, blocked: needsFlippable }),
      ] },
    ] },
    { id: "tools", label: "Tools", entries: [
      ...modes.map(({ mode, label }) => command(`tools.mode.${mode}`, label, commands.toolMode, {
        params: { mode }, blocked: needsCanvas,
        checked: (context) => !organizing(context) && context.session.toolMode() === mode,
      })),
      {
        id: "tools.ink-color", label: "Ink color", reason: "plugin", blocked: needsCanvas,
        panel: colorPanel(session, commands.inkColor, current => current.inkColor()),
      },
      command("tools.clear-ink", "Clear drawings on this page", commands.clearInk, { blocked: needsEditableCanvas }),
      "separator",
      notificationSettingsEntry<PdfSession>(),
      accessibilityEntry<PdfSession>(),
    ] },
    helpMenu(session, false),
  ];
}

export function toolbar(session: PdfSession): ToolEntry<Context>[] {
  const run = (target: CommandRef, params?: object) => commandRun(session, target, params);
  return [
    ...historyTools<PdfSession>().map(entry => entry === "separator" ? entry : { ...entry, blocked: needsEdit }),
    { type: "button", id: "tool.print", label: "Print", icon: Printer, run: run(commands.print) },
    "separator",
    zoomTool<PdfSession>(),
    {
      type: "button", id: "tool.organizer", label: "Organize pages", icon: LayoutGrid, showLabel: true,
      active: organizing, run: run(commands.pageView), reason: "plugin",
    },
    "separator",
    ...modes.map(({ mode, label, icon }): ToolEntry<Context> => ({
      type: "button", id: `tool.mode.${mode}`, label, icon,
      active: (context) => !organizing(context) && context.session.toolMode() === mode, blocked: needsCanvas,
      run: run(commands.toolMode, { mode }),
    })),
    "separator",
    { type: "button", id: "tool.text", label: "Text box", icon: Type, showLabel: true, run: execute(PdfInsertTextBoxCommand), blocked: needsEditableCanvas },
    { type: "button", id: "tool.image", label: "Image", icon: ImagePlus, showLabel: true, run: run(commands.insertImage), blocked: needsEditableCanvas },
    { type: "button", id: "tool.page", label: "Page", icon: FilePlus2, showLabel: true, run: execute(PdfInsertPageCommand), blocked: needsEdit },
    "separator",
    {
      type: "menu", id: "tool.align", label: "Align", icon: AlignLeft,
      iconFor: ({ format }) => alignIcons[format.align ?? "left"],
      arrow: true, layout: "row", blocked: needsAlign,
      entries: [
        { id: "tool.align.left", label: "Left", icon: AlignLeft, checked: ({ format }) => format.align === "left", run: ({ session: current }) => current.alignText("left") },
        { id: "tool.align.center", label: "Center", icon: AlignCenter, checked: ({ format }) => format.align === "center", run: ({ session: current }) => current.alignText("center") },
        { id: "tool.align.right", label: "Right", icon: AlignRight, checked: ({ format }) => format.align === "right", run: ({ session: current }) => current.alignText("right") },
        { id: "tool.align.justify", label: "Justified", icon: AlignJustify, blocked: needsJustify, checked: ({ format }) => format.align === "justify", run: ({ session: current }) => current.alignText("justify") },
      ],
    },
  ];
}
