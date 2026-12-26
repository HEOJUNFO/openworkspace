import { BoardElementType, type BoardModel, getBoardsEmptySnapshot, IBoardElementService, UniverBoardsPlugin } from "@univerjs-pro/boards";
import { UniverBoardsChartPlugin } from "@univerjs-pro/boards-chart";
import { UniverBoardsChartUIPlugin } from "@univerjs-pro/boards-chart-ui";
import { UniverBoardsLatexUIPlugin } from "@univerjs-pro/boards-latex-ui";
import { UniverBoardsMindPlugin } from "@univerjs-pro/boards-mind";
import { UniverBoardsMindUIPlugin } from "@univerjs-pro/boards-mind-ui";
import { UniverBoardsResourcesPlugin } from "@univerjs-pro/boards-resources";
import { UniverBoardsResourcesUIPlugin } from "@univerjs-pro/boards-resources-ui";
import { UniverBoardsTablePlugin } from "@univerjs-pro/boards-table";
import { UniverBoardsPrintPlugin } from "@univerjs-pro/boards-print";
import { UniverBoardsTableUIPlugin } from "@univerjs-pro/boards-table-ui";
import { UniverBoardsThreadCommentUIPlugin } from "@univerjs-pro/boards-thread-comment-ui";
import { BoardInteractionMode, BoardTextEditingService, BoardViewportService, IBoardUIStateService, SetBoardInteractionModeOperation, UniverBoardsUIPlugin } from "@univerjs-pro/boards-ui";
import { UniverResourcesPlugin } from "@univerjs-pro/resources";
import { UniverResourcesUIPlugin } from "@univerjs-pro/resources-ui";
import { createInternalEditorID, IUniverInstanceService, ObjectPermissionService } from "@univerjs/core";
import { distinctUntilChanged, filter, map, take } from "rxjs";
import { UniverDocsLatexPlugin } from "@univerjs-pro/docs-latex";
import { UniverDocsLatexUIPlugin } from "@univerjs-pro/docs-latex-ui";
import { UniverInkPlugin } from "@univerjs-pro/ink";
import { UniverInkUIPlugin } from "@univerjs-pro/ink-ui";
import { UniverDocsPlugin } from "@univerjs/docs";
import { UniverDocsUIPlugin } from "@univerjs/docs-ui";
import { UniverUIPlugin } from "@univerjs/ui";
import "@univerjs/docs-ui/lib/index.css";
import "@univerjs/drawing-ui/lib/index.css";
import "@univerjs-pro/chart-ui/lib/index.css";
import "@univerjs-pro/shape-editor-ui/lib/index.css";
import "@univerjs-pro/ink-ui/lib/index.css";
import "@univerjs-pro/docs-latex-ui/lib/index.css";
import "@univerjs-pro/boards-ui/lib/index.css";
import "@univerjs-pro/boards-chart-ui/lib/index.css";
import "@univerjs-pro/boards-mind-ui/lib/index.css";
import "@univerjs-pro/resources-ui/lib/index.css";
import "@univerjs-pro/boards-resources-ui/lib/index.css";
import "@univerjs-pro/boards-table-ui/lib/index.css";
import "@univerjs/thread-comment-ui/lib/index.css";
import "@univerjs-pro/boards-thread-comment-ui/lib/index.css";
import "@univerjs-pro/boards-print/lib/index.css";
import "@univerjs-pro/boards/facade";
import "@univerjs-pro/boards-ui/facade";
import "@univerjs-pro/boards-chart/facade";
import "@univerjs-pro/boards-mind/facade";
import "@univerjs-pro/boards-table/facade";
import "@univerjs-pro/chart-ui/facade";
import "@univerjs-pro/docs-latex/facade";
import "@univerjs-pro/engine-chart/facade";
import { shapeTexts, type ShapeText } from "./mention-shapes";
import { commentSidebar, dressComments } from "./comment-look";
import { commandBridge, packLanguage } from "./commands";
import { watchPermissionAlerts } from "./permission-alerts";
import { createProUniver } from "./pro";
import { syncEditorTheme } from "./theme";
import type { EditorContext, EditorSession, MountEditor } from "./session";
import { exportEntry, fileMenu, fullScreen, helpMenu, notificationSettingsEntry } from "./shared";
import { translate } from "@open-workspace/client-core/i18n";
import { routes } from "@open-workspace/client-core/server";
import { capability, providerId } from "@open-workspace/client-core/surface";
import type { MenuGroup } from "@open-workspace/client-core/ui/menu";
import { phoneFor } from "./phone";
import { boardResourceRegistrations } from "./board-resources";
import { prepareStarter, starterLocale } from "./starter-locale";
import { loadBoardTexts } from "./board-texts";
import { templateById } from "./templates";
import { rebindSnapshotUnitId } from "./snapshot-unit";

// Boards uses the same internal document for shapes, standalone text and connector labels.
const BOARD_TEXT = createInternalEditorID("BOARD_SHAPE_TEXT");

export const localePacks = {
  "en-US": () => Promise.all([
    import("@univerjs/design/locale/en-US"), import("@univerjs/ui/locale/en-US"), import("@univerjs/docs-ui/locale/en-US"),
    import("@univerjs/drawing-ui/locale/en-US"), import("@univerjs-pro/shape-editor-ui/locale/en-US"),
    import("@univerjs-pro/boards-ui/locale/en-US"), import("@univerjs-pro/boards-chart-ui/locale/en-US"),
    import("@univerjs-pro/boards-mind-ui/locale/en-US"), import("@univerjs-pro/boards-table-ui/locale/en-US"),
    import("@univerjs-pro/resources-ui/locale/en-US"), import("@univerjs-pro/boards-resources-ui/locale/en-US"),
    import("@univerjs-pro/chart-ui/locale/en-US"), import("@univerjs-pro/docs-latex-ui/locale/en-US"),
    import("@univerjs-pro/engine-chart/locale/en-US"), import("@univerjs-pro/ink-ui/locale/en-US"),
    import("@univerjs/thread-comment-ui/locale/en-US"), import("@univerjs-pro/boards-thread-comment-ui/locale/en-US"),
    import("@univerjs-pro/boards-print/locale/en-US"),
  ]),
  "zh-CN": () => Promise.all([
    import("@univerjs/design/locale/zh-CN"), import("@univerjs/ui/locale/zh-CN"), import("@univerjs/docs-ui/locale/zh-CN"),
    import("@univerjs/drawing-ui/locale/zh-CN"), import("@univerjs-pro/shape-editor-ui/locale/zh-CN"),
    import("@univerjs-pro/boards-ui/locale/zh-CN"), import("@univerjs-pro/boards-chart-ui/locale/zh-CN"),
    import("@univerjs-pro/boards-mind-ui/locale/zh-CN"), import("@univerjs-pro/boards-table-ui/locale/zh-CN"),
    import("@univerjs-pro/resources-ui/locale/zh-CN"), import("@univerjs-pro/boards-resources-ui/locale/zh-CN"),
    import("@univerjs-pro/chart-ui/locale/zh-CN"), import("@univerjs-pro/docs-latex-ui/locale/zh-CN"),
    import("@univerjs-pro/engine-chart/locale/zh-CN"), import("@univerjs-pro/ink-ui/locale/zh-CN"),
    import("@univerjs/thread-comment-ui/locale/zh-CN"), import("@univerjs-pro/boards-thread-comment-ui/locale/zh-CN"),
    import("@univerjs-pro/boards-print/locale/zh-CN"),
  ]),
  "ja-JP": () => Promise.all([
    import("@univerjs/design/locale/ja-JP"), import("@univerjs/ui/locale/ja-JP"), import("@univerjs/docs-ui/locale/ja-JP"),
    import("@univerjs/drawing-ui/locale/ja-JP"), import("@univerjs-pro/shape-editor-ui/locale/ja-JP"),
    import("@univerjs-pro/boards-ui/locale/ja-JP"), import("@univerjs-pro/boards-chart-ui/locale/ja-JP"),
    import("@univerjs-pro/boards-mind-ui/locale/ja-JP"), import("@univerjs-pro/boards-table-ui/locale/ja-JP"),
    import("@univerjs-pro/resources-ui/locale/ja-JP"), import("@univerjs-pro/boards-resources-ui/locale/ja-JP"),
    import("@univerjs-pro/chart-ui/locale/ja-JP"), import("@univerjs-pro/docs-latex-ui/locale/ja-JP"),
    import("@univerjs-pro/engine-chart/locale/ja-JP"), import("@univerjs-pro/ink-ui/locale/ja-JP"),
    import("@univerjs/thread-comment-ui/locale/ja-JP"), import("@univerjs-pro/boards-thread-comment-ui/locale/ja-JP"),
    import("@univerjs-pro/boards-print/locale/ja-JP"),
  ]),
  "zh-TW": () => Promise.all([
    import("@univerjs/design/locale/zh-TW"), import("@univerjs/ui/locale/zh-TW"), import("@univerjs/docs-ui/locale/zh-TW"),
    import("@univerjs/drawing-ui/locale/zh-TW"), import("@univerjs-pro/shape-editor-ui/locale/zh-TW"),
    import("@univerjs-pro/boards-ui/locale/zh-TW"), import("@univerjs-pro/boards-chart-ui/locale/zh-TW"),
    import("@univerjs-pro/boards-mind-ui/locale/zh-TW"), import("@univerjs-pro/boards-table-ui/locale/zh-TW"),
    import("@univerjs-pro/resources-ui/locale/zh-TW"), import("@univerjs-pro/boards-resources-ui/locale/zh-TW"),
    import("@univerjs-pro/chart-ui/locale/zh-TW"), import("@univerjs-pro/docs-latex-ui/locale/zh-TW"),
    import("@univerjs-pro/engine-chart/locale/zh-TW"), import("@univerjs-pro/ink-ui/locale/zh-TW"),
    import("@univerjs/thread-comment-ui/locale/zh-TW"), import("@univerjs-pro/boards-thread-comment-ui/locale/zh-TW"),
    import("@univerjs-pro/boards-print/locale/zh-TW"),
  ]),
  "ko-KR": () => Promise.all([
    import("@univerjs/design/locale/ko-KR"), import("@univerjs/ui/locale/ko-KR"), import("@univerjs/docs-ui/locale/ko-KR"),
    import("@univerjs/drawing-ui/locale/ko-KR"), import("@univerjs-pro/shape-editor-ui/locale/ko-KR"),
    import("@univerjs-pro/boards-ui/locale/ko-KR"), import("@univerjs-pro/boards-chart-ui/locale/ko-KR"),
    import("@univerjs-pro/boards-mind-ui/locale/ko-KR"), import("@univerjs-pro/boards-table-ui/locale/ko-KR"),
    import("@univerjs-pro/resources-ui/locale/ko-KR"), import("@univerjs-pro/boards-resources-ui/locale/ko-KR"),
    import("@univerjs-pro/chart-ui/locale/ko-KR"), import("@univerjs-pro/docs-latex-ui/locale/ko-KR"),
    import("@univerjs-pro/engine-chart/locale/ko-KR"), import("@univerjs-pro/ink-ui/locale/ko-KR"),
    import("@univerjs/thread-comment-ui/locale/ko-KR"), import("@univerjs-pro/boards-thread-comment-ui/locale/ko-KR"),
    import("@univerjs-pro/boards-print/locale/ko-KR"),
  ]),
  "fr-FR": () => Promise.all([
    import("@univerjs/design/locale/fr-FR"), import("@univerjs/ui/locale/fr-FR"), import("@univerjs/docs-ui/locale/fr-FR"),
    import("@univerjs/drawing-ui/locale/fr-FR"), import("@univerjs-pro/shape-editor-ui/locale/fr-FR"),
    import("@univerjs-pro/boards-ui/locale/fr-FR"), import("@univerjs-pro/boards-chart-ui/locale/fr-FR"),
    import("@univerjs-pro/boards-mind-ui/locale/fr-FR"), import("@univerjs-pro/boards-table-ui/locale/fr-FR"),
    import("@univerjs-pro/resources-ui/locale/fr-FR"), import("@univerjs-pro/boards-resources-ui/locale/fr-FR"),
    import("@univerjs-pro/chart-ui/locale/fr-FR"), import("@univerjs-pro/docs-latex-ui/locale/fr-FR"),
    import("@univerjs-pro/engine-chart/locale/fr-FR"), import("@univerjs-pro/ink-ui/locale/fr-FR"),
    import("@univerjs/thread-comment-ui/locale/fr-FR"), import("@univerjs-pro/boards-thread-comment-ui/locale/fr-FR"),
    import("@univerjs-pro/boards-print/locale/fr-FR"),
  ]),
  "es-ES": () => Promise.all([
    import("@univerjs/design/locale/es-ES"), import("@univerjs/ui/locale/es-ES"), import("@univerjs/docs-ui/locale/es-ES"),
    import("@univerjs/drawing-ui/locale/es-ES"), import("@univerjs-pro/shape-editor-ui/locale/es-ES"),
    import("@univerjs-pro/boards-ui/locale/es-ES"), import("@univerjs-pro/boards-chart-ui/locale/es-ES"),
    import("@univerjs-pro/boards-mind-ui/locale/es-ES"), import("@univerjs-pro/boards-table-ui/locale/es-ES"),
    import("@univerjs-pro/resources-ui/locale/es-ES"), import("@univerjs-pro/boards-resources-ui/locale/es-ES"),
    import("@univerjs-pro/chart-ui/locale/es-ES"), import("@univerjs-pro/docs-latex-ui/locale/es-ES"),
    import("@univerjs-pro/engine-chart/locale/es-ES"), import("@univerjs-pro/ink-ui/locale/es-ES"),
    import("@univerjs/thread-comment-ui/locale/es-ES"), import("@univerjs-pro/boards-thread-comment-ui/locale/es-ES"),
    import("@univerjs-pro/boards-print/locale/es-ES"),
  ]),
  "de-DE": () => Promise.all([
    import("@univerjs/design/locale/de-DE"), import("@univerjs/ui/locale/de-DE"), import("@univerjs/docs-ui/locale/de-DE"),
    import("@univerjs/drawing-ui/locale/de-DE"), import("@univerjs-pro/shape-editor-ui/locale/de-DE"),
    import("@univerjs-pro/boards-ui/locale/de-DE"), import("@univerjs-pro/boards-chart-ui/locale/de-DE"),
    import("@univerjs-pro/boards-mind-ui/locale/de-DE"), import("@univerjs-pro/boards-table-ui/locale/de-DE"),
    import("@univerjs-pro/resources-ui/locale/de-DE"), import("@univerjs-pro/boards-resources-ui/locale/de-DE"),
    import("@univerjs-pro/chart-ui/locale/de-DE"), import("@univerjs-pro/docs-latex-ui/locale/de-DE"),
    import("@univerjs-pro/engine-chart/locale/de-DE"), import("@univerjs-pro/ink-ui/locale/de-DE"),
    import("@univerjs/thread-comment-ui/locale/de-DE"), import("@univerjs-pro/boards-thread-comment-ui/locale/de-DE"),
    import("@univerjs-pro/boards-print/locale/de-DE"),
  ]),
  "pt-BR": () => Promise.all([
    import("@univerjs/design/locale/pt-BR"), import("@univerjs/ui/locale/pt-BR"), import("@univerjs/docs-ui/locale/pt-BR"),
    import("@univerjs/drawing-ui/locale/pt-BR"), import("@univerjs-pro/shape-editor-ui/locale/pt-BR"),
    import("@univerjs-pro/boards-ui/locale/pt-BR"), import("@univerjs-pro/boards-chart-ui/locale/pt-BR"),
    import("@univerjs-pro/boards-mind-ui/locale/pt-BR"), import("@univerjs-pro/boards-table-ui/locale/pt-BR"),
    import("@univerjs-pro/resources-ui/locale/pt-BR"), import("@univerjs-pro/boards-resources-ui/locale/pt-BR"),
    import("@univerjs-pro/chart-ui/locale/pt-BR"), import("@univerjs-pro/docs-latex-ui/locale/pt-BR"),
    import("@univerjs-pro/engine-chart/locale/pt-BR"), import("@univerjs-pro/ink-ui/locale/pt-BR"),
    import("@univerjs/thread-comment-ui/locale/pt-BR"), import("@univerjs-pro/boards-thread-comment-ui/locale/pt-BR"),
    import("@univerjs-pro/boards-print/locale/pt-BR"),
  ]),
  "ar-SA": () => Promise.all([
    import("@univerjs/design/locale/ar-SA"), import("@univerjs/ui/locale/ar-SA"), import("@univerjs/docs-ui/locale/ar-SA"),
    import("@univerjs/drawing-ui/locale/ar-SA"), import("@univerjs-pro/shape-editor-ui/locale/ar-SA"),
    import("@univerjs-pro/boards-ui/locale/ar-SA"), import("@univerjs-pro/boards-chart-ui/locale/ar-SA"),
    import("@univerjs-pro/boards-mind-ui/locale/ar-SA"), import("@univerjs-pro/boards-table-ui/locale/ar-SA"),
    import("@univerjs-pro/resources-ui/locale/ar-SA"), import("@univerjs-pro/boards-resources-ui/locale/ar-SA"),
    import("@univerjs-pro/chart-ui/locale/ar-SA"), import("@univerjs-pro/docs-latex-ui/locale/ar-SA"),
    import("@univerjs-pro/engine-chart/locale/ar-SA"), import("@univerjs-pro/ink-ui/locale/ar-SA"),
    import("@univerjs/thread-comment-ui/locale/ar-SA"), import("@univerjs-pro/boards-thread-comment-ui/locale/ar-SA"),
    import("@univerjs-pro/boards-print/locale/ar-SA"),
  ]),
  "zh-HK": () => Promise.all([
    import("@univerjs/design/locale/zh-HK"), import("@univerjs/ui/locale/zh-HK"), import("@univerjs/docs-ui/locale/zh-HK"),
    import("@univerjs/drawing-ui/locale/zh-HK"), import("@univerjs-pro/shape-editor-ui/locale/zh-HK"),
    import("@univerjs-pro/boards-ui/locale/zh-HK"), import("@univerjs-pro/boards-chart-ui/locale/zh-HK"),
    import("@univerjs-pro/boards-mind-ui/locale/zh-HK"), import("@univerjs-pro/boards-table-ui/locale/zh-HK"),
    import("@univerjs-pro/resources-ui/locale/zh-HK"), import("@univerjs-pro/boards-resources-ui/locale/zh-HK"),
    import("@univerjs-pro/chart-ui/locale/zh-HK"), import("@univerjs-pro/docs-latex-ui/locale/zh-HK"),
    import("@univerjs-pro/engine-chart/locale/zh-HK"), import("@univerjs-pro/ink-ui/locale/zh-HK"),
    import("@univerjs/thread-comment-ui/locale/zh-HK"), import("@univerjs-pro/boards-thread-comment-ui/locale/zh-HK"),
    import("@univerjs-pro/boards-print/locale/zh-HK"),
  ]),
  "ca-ES": () => Promise.all([
    import("@univerjs/design/locale/ca-ES"), import("@univerjs/ui/locale/ca-ES"), import("@univerjs/docs-ui/locale/ca-ES"),
    import("@univerjs/drawing-ui/locale/ca-ES"), import("@univerjs-pro/shape-editor-ui/locale/ca-ES"),
    import("@univerjs-pro/boards-ui/locale/ca-ES"), import("@univerjs-pro/boards-chart-ui/locale/ca-ES"),
    import("@univerjs-pro/boards-mind-ui/locale/ca-ES"), import("@univerjs-pro/boards-table-ui/locale/ca-ES"),
    import("@univerjs-pro/resources-ui/locale/ca-ES"), import("@univerjs-pro/boards-resources-ui/locale/ca-ES"),
    import("@univerjs-pro/chart-ui/locale/ca-ES"), import("@univerjs-pro/docs-latex-ui/locale/ca-ES"),
    import("@univerjs-pro/engine-chart/locale/ca-ES"), import("@univerjs-pro/ink-ui/locale/ca-ES"),
    import("@univerjs/thread-comment-ui/locale/ca-ES"), import("@univerjs-pro/boards-thread-comment-ui/locale/ca-ES"),
    import("@univerjs-pro/boards-print/locale/ca-ES"),
  ]),
  "it-IT": () => Promise.all([
    import("@univerjs/design/locale/it-IT"), import("@univerjs/ui/locale/it-IT"), import("@univerjs/docs-ui/locale/it-IT"),
    import("@univerjs/drawing-ui/locale/it-IT"), import("@univerjs-pro/shape-editor-ui/locale/it-IT"),
    import("@univerjs-pro/boards-ui/locale/it-IT"), import("@univerjs-pro/boards-chart-ui/locale/it-IT"),
    import("@univerjs-pro/boards-mind-ui/locale/it-IT"), import("@univerjs-pro/boards-table-ui/locale/it-IT"),
    import("@univerjs-pro/resources-ui/locale/it-IT"), import("@univerjs-pro/boards-resources-ui/locale/it-IT"),
    import("@univerjs-pro/chart-ui/locale/it-IT"), import("@univerjs-pro/docs-latex-ui/locale/it-IT"),
    import("@univerjs-pro/engine-chart/locale/it-IT"), import("@univerjs-pro/ink-ui/locale/it-IT"),
    import("@univerjs/thread-comment-ui/locale/it-IT"), import("@univerjs-pro/boards-thread-comment-ui/locale/it-IT"),
    import("@univerjs-pro/boards-print/locale/it-IT"),
  ]),
  "ru-RU": () => Promise.all([
    import("@univerjs/design/locale/ru-RU"), import("@univerjs/ui/locale/ru-RU"), import("@univerjs/docs-ui/locale/ru-RU"),
    import("@univerjs/drawing-ui/locale/ru-RU"), import("@univerjs-pro/shape-editor-ui/locale/ru-RU"),
    import("@univerjs-pro/boards-ui/locale/ru-RU"), import("@univerjs-pro/boards-chart-ui/locale/ru-RU"),
    import("@univerjs-pro/boards-mind-ui/locale/ru-RU"), import("@univerjs-pro/boards-table-ui/locale/ru-RU"),
    import("@univerjs-pro/resources-ui/locale/ru-RU"), import("@univerjs-pro/boards-resources-ui/locale/ru-RU"),
    import("@univerjs-pro/chart-ui/locale/ru-RU"), import("@univerjs-pro/docs-latex-ui/locale/ru-RU"),
    import("@univerjs-pro/engine-chart/locale/ru-RU"), import("@univerjs-pro/ink-ui/locale/ru-RU"),
    import("@univerjs/thread-comment-ui/locale/ru-RU"), import("@univerjs-pro/boards-thread-comment-ui/locale/ru-RU"),
    import("@univerjs-pro/boards-print/locale/ru-RU"),
  ]),
  "pl-PL": () => Promise.all([
    import("@univerjs/design/locale/pl-PL"), import("@univerjs/ui/locale/pl-PL"), import("@univerjs/docs-ui/locale/pl-PL"),
    import("@univerjs/drawing-ui/locale/pl-PL"), import("@univerjs-pro/shape-editor-ui/locale/pl-PL"),
    import("@univerjs-pro/boards-ui/locale/pl-PL"), import("@univerjs-pro/boards-chart-ui/locale/pl-PL"),
    import("@univerjs-pro/boards-mind-ui/locale/pl-PL"), import("@univerjs-pro/boards-table-ui/locale/pl-PL"),
    import("@univerjs-pro/resources-ui/locale/pl-PL"), import("@univerjs-pro/boards-resources-ui/locale/pl-PL"),
    import("@univerjs-pro/chart-ui/locale/pl-PL"), import("@univerjs-pro/docs-latex-ui/locale/pl-PL"),
    import("@univerjs-pro/engine-chart/locale/pl-PL"), import("@univerjs-pro/ink-ui/locale/pl-PL"),
    import("@univerjs/thread-comment-ui/locale/pl-PL"), import("@univerjs-pro/boards-thread-comment-ui/locale/pl-PL"),
    import("@univerjs-pro/boards-print/locale/pl-PL"),
  ]),
  "sk-SK": () => Promise.all([
    import("@univerjs/design/locale/sk-SK"), import("@univerjs/ui/locale/sk-SK"), import("@univerjs/docs-ui/locale/sk-SK"),
    import("@univerjs/drawing-ui/locale/sk-SK"), import("@univerjs-pro/shape-editor-ui/locale/sk-SK"),
    import("@univerjs-pro/boards-ui/locale/sk-SK"), import("@univerjs-pro/boards-chart-ui/locale/sk-SK"),
    import("@univerjs-pro/boards-mind-ui/locale/sk-SK"), import("@univerjs-pro/boards-table-ui/locale/sk-SK"),
    import("@univerjs-pro/resources-ui/locale/sk-SK"), import("@univerjs-pro/boards-resources-ui/locale/sk-SK"),
    import("@univerjs-pro/chart-ui/locale/sk-SK"), import("@univerjs-pro/docs-latex-ui/locale/sk-SK"),
    import("@univerjs-pro/engine-chart/locale/sk-SK"), import("@univerjs-pro/ink-ui/locale/sk-SK"),
    import("@univerjs/thread-comment-ui/locale/sk-SK"), import("@univerjs-pro/boards-thread-comment-ui/locale/sk-SK"),
    import("@univerjs-pro/boards-print/locale/sk-SK"),
  ]),
  "id-ID": () => Promise.all([
    import("@univerjs/design/locale/id-ID"), import("@univerjs/ui/locale/id-ID"), import("@univerjs/docs-ui/locale/id-ID"),
    import("@univerjs/drawing-ui/locale/id-ID"), import("@univerjs-pro/shape-editor-ui/locale/id-ID"),
    import("@univerjs-pro/boards-ui/locale/id-ID"), import("@univerjs-pro/boards-chart-ui/locale/id-ID"),
    import("@univerjs-pro/boards-mind-ui/locale/id-ID"), import("@univerjs-pro/boards-table-ui/locale/id-ID"),
    import("@univerjs-pro/resources-ui/locale/id-ID"), import("@univerjs-pro/boards-resources-ui/locale/id-ID"),
    import("@univerjs-pro/chart-ui/locale/id-ID"), import("@univerjs-pro/docs-latex-ui/locale/id-ID"),
    import("@univerjs-pro/engine-chart/locale/id-ID"), import("@univerjs-pro/ink-ui/locale/id-ID"),
    import("@univerjs/thread-comment-ui/locale/id-ID"), import("@univerjs-pro/boards-thread-comment-ui/locale/id-ID"),
    import("@univerjs-pro/boards-print/locale/id-ID"),
  ]),
  "vi-VN": () => Promise.all([
    import("@univerjs/design/locale/vi-VN"), import("@univerjs/ui/locale/vi-VN"), import("@univerjs/docs-ui/locale/vi-VN"),
    import("@univerjs/drawing-ui/locale/vi-VN"), import("@univerjs-pro/shape-editor-ui/locale/vi-VN"),
    import("@univerjs-pro/boards-ui/locale/vi-VN"), import("@univerjs-pro/boards-chart-ui/locale/vi-VN"),
    import("@univerjs-pro/boards-mind-ui/locale/vi-VN"), import("@univerjs-pro/boards-table-ui/locale/vi-VN"),
    import("@univerjs-pro/resources-ui/locale/vi-VN"), import("@univerjs-pro/boards-resources-ui/locale/vi-VN"),
    import("@univerjs-pro/chart-ui/locale/vi-VN"), import("@univerjs-pro/docs-latex-ui/locale/vi-VN"),
    import("@univerjs-pro/engine-chart/locale/vi-VN"), import("@univerjs-pro/ink-ui/locale/vi-VN"),
    import("@univerjs/thread-comment-ui/locale/vi-VN"), import("@univerjs-pro/boards-thread-comment-ui/locale/vi-VN"),
    import("@univerjs-pro/boards-print/locale/vi-VN"),
  ]),
  "fa-IR": () => Promise.all([
    import("@univerjs/design/locale/fa-IR"), import("@univerjs/ui/locale/fa-IR"), import("@univerjs/docs-ui/locale/fa-IR"),
    import("@univerjs/drawing-ui/locale/fa-IR"), import("@univerjs-pro/shape-editor-ui/locale/fa-IR"),
    import("@univerjs-pro/boards-ui/locale/fa-IR"), import("@univerjs-pro/boards-chart-ui/locale/fa-IR"),
    import("@univerjs-pro/boards-mind-ui/locale/fa-IR"), import("@univerjs-pro/boards-table-ui/locale/fa-IR"),
    import("@univerjs-pro/resources-ui/locale/fa-IR"), import("@univerjs-pro/boards-resources-ui/locale/fa-IR"),
    import("@univerjs-pro/chart-ui/locale/fa-IR"), import("@univerjs-pro/docs-latex-ui/locale/fa-IR"),
    import("@univerjs-pro/engine-chart/locale/fa-IR"), import("@univerjs-pro/ink-ui/locale/fa-IR"),
    import("@univerjs/thread-comment-ui/locale/fa-IR"), import("@univerjs-pro/boards-thread-comment-ui/locale/fa-IR"),
    import("@univerjs-pro/boards-print/locale/fa-IR"),
  ]),
};

export interface BoardSession extends EditorSession {}

/** On a phone the SDK's mobile interface draws the controls (phone.ts). */
export const phone = true;
export const prepareLocale = (locale: string) => localePacks[packLanguage(locale)]();
/** Whiteboard renders full-bleed with a floating top-start workspace capsule; Univer owns its canvas chrome. */
export const chrome = "floating" as const;
/** Univer's top-right toolbar and settings menu already provide Comments and Version history. */
export const nativeReviewControls = { history: true, comments: true } as const;

export function registerBoardCanvas(univer: import("@univerjs/core").Univer, container: HTMLElement, locale: string, review = false) {
  // The Board keeps its own layout: the canvas tool strip and settings menu are the SDK's interface.
  univer.registerPlugin(UniverUIPlugin, { container, ribbonType: "grid", header: false, toolbar: false, footer: false, override: commentSidebar });
  univer.registerPlugin(UniverDocsPlugin);
  univer.registerPlugin(UniverDocsUIPlugin);
  univer.registerPlugin(UniverBoardsPlugin);
  univer.registerPlugin(UniverBoardsUIPlugin, review ? {
    interactionMode: BoardInteractionMode.Viewing,
    workbench: { header: false, toolbar: false, footer: false },
    viewportBar: { enabled: false },
  } : {});
  univer.registerPlugin(UniverDocsLatexPlugin);
  univer.registerPlugin(UniverDocsLatexUIPlugin);
  univer.registerPlugin(UniverBoardsLatexUIPlugin);
  univer.registerPlugin(UniverInkPlugin);
  univer.registerPlugin(UniverInkUIPlugin);
  univer.registerPlugin(UniverBoardsChartPlugin);
  univer.registerPlugin(UniverBoardsChartUIPlugin);
  univer.registerPlugin(UniverBoardsMindPlugin);
  univer.registerPlugin(UniverBoardsMindUIPlugin);
  univer.registerPlugin(UniverBoardsTablePlugin);
  univer.registerPlugin(UniverBoardsTableUIPlugin);
  univer.registerPlugin(UniverResourcesPlugin, { registrations: boardResourceRegistrations(locale) });
  univer.registerPlugin(UniverBoardsResourcesPlugin);
  univer.registerPlugin(UniverResourcesUIPlugin);
  univer.registerPlugin(UniverBoardsResourcesUIPlugin);
}

export const mount: MountEditor<BoardSession> = async (container, file, data, options) => {
  const { locale, formFactor } = options;
  // A document collaborated on through the workspace server (W8) is loaded from it instead of made here.
  const together = options.collaboration ? await import("./collaboration") : undefined;
  const joined = together && await together.collaborationPlugins("board", container, false, file.protected, file.id, options.view);
  const phone = options.review ? undefined : await phoneFor(formFactor, () => import("./phone.board"));
  const { univer, newAPI } = await createProUniver(locale, prepareLocale(locale), phone, Boolean(together));
  let stopTheme: (() => void) | undefined;
  try {
    registerBoardCanvas(univer, container, locale, options.review);
    univer.registerPlugin(UniverBoardsThreadCommentUIPlugin);
    univer.registerPlugin(UniverBoardsPrintPlugin);
    if (joined) together!.register(univer, joined.plugins);

    const api = newAPI();
    const injector = univer.__getInjector();
    stopTheme = syncEditorTheme(api);
    const isCommentEditor = dressComments(univer, api, container, locale);
    type Data = NonNullable<Parameters<typeof api.createBoard>[0]>;
    watchPermissionAlerts(univer, file, options, joined?.worktree);
    if (together) {
      await together.prepare(univer, api, "board", options, file, container);
      if (!options.readOnly && !options.view && !options.presentation) {
        // The board starts in Viewing while its permissions load. The SDK checks edit permission again when entering Editing.
        const permissions = injector.get(ObjectPermissionService);
        const initial = permissions.unitChanges$.pipe(filter((unitId) => unitId === file.id), take(1)).subscribe(() => {
          void api.executeCommand(SetBoardInteractionModeOperation.id, { unitId: file.id, mode: BoardInteractionMode.Editing });
        });
        univer.onDispose(() => initial.unsubscribe());
      }
    }
    const loaded = together && await together.loadUnit(univer, "board", file.id, !options.view) ? api.getBoard(file.id) : null;
    if (together && !loaded) throw new Error(translate("office.loadFailure.board", locale));
    const initial = getBoardsEmptySnapshot(file.id, file.name);
    const template = !together && !data ? templateById(file.templateId) : undefined;
    if (template?.kind === "board") {
      await prepareStarter(locale, async () => {
        const { uiLocale } = await starterLocale(file.id, locale);
        const [starters, { surface }, text] = await Promise.all([
          import("./board-starters"), import("./board-layout"), loadBoardTexts(uiLocale),
        ]);
        await starters.populateBoard(template.id, text, (name, color) => surface(initial, name, color, uiLocale));
      });
    }
    const board = loaded || api.createBoard({ ...(data ? rebindSnapshotUnitId(data as Data, file.id) : initial), id: file.id, name: file.name });
    return {
      api, commands: commandBridge(univer),
      ...(together ? { collaboration: together.collaborationState(univer, api, file.id, joined!.openHistory) } : {}),
      ...(together && !options.view && !options.presentation ? { mentionHost: {
        kind: "board" as const, isCommentEditor, injector,
        isShapeEditor(editorId: string) {
          if (editorId !== BOARD_TEXT) return false;
          const editing = injector.get(BoardTextEditingService).getEditing();
          if (!editing?.visible || editing.unitId !== file.id) return false;
          const type = injector.get(IBoardElementService).getElementById(file.id, editing.subUnitId, editing.shapeId)?.element.type;
          return type === BoardElementType.Shape || type === BoardElementType.Text;
        },
        shapes(): ShapeText[] {
          // Standalone text has its own rich-text Facade, separate from the common Shape handles.
          const texts = shapeTexts(api, board.getShapes());
          for (const element of Object.values(board.getElements())) {
            if (element.type !== BoardElementType.Text) continue;
            texts.push({
              data: () => board.getTextContent(element.id)?.getData(),
              write: (data) => { board.setTextContent(element.id, api.newRichTextFromDocumentData(data)); },
            });
          }
          return texts;
        },
      } } : {}),
      focusPassage({ anchor }) {
        if (anchor.kind !== "boardElement") return false;
        const data = board.getData(), pageId = data.activePageId ?? data.pageOrder[0];
        if ((anchor.pageId && anchor.pageId !== pageId) || !board.getElement(anchor.elementId)) return false;
        return board.focusElement(anchor.elementId, { x: container.clientWidth / 2, y: container.clientHeight / 2 });
      },
      surface: () => ({
        providerId: providerId("office", "board"),
        contentRefs: [capability("office.board.read", { id: file.id }, "The items on the open whiteboard")],
      }),
      save: () => board.save(), dispose: () => { stopTheme?.(); univer.dispose(); },
      // The Server SDK's Exchange Service rejects boards, so the workspace server converts this one with exchange-node.
      exchange: { imports: [], exports: { pptx: async () => {
        const response = await fetch(window.location.origin + routes.boardExport, {
          method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify(board.save()),
        });
        if (!response.ok) {
          const message: string = (await response.json().catch(() => undefined))?.message ?? `HTTP ${response.status}`;
          throw new Error(/no exportable elements/.test(message) ? translate("office.theWhiteboardHasNothingToExport", locale) : message);
        }
        return response.blob();
      } } },
      preview: () => `${Object.keys(board.getElements()).length}`,
      fitPreview: options.review ? () => {
        const canvas = container.querySelector("canvas");
        if (!canvas?.clientWidth || !canvas.clientHeight) return false;
        const model = injector.get(IUniverInstanceService).getUnit<BoardModel>(file.id);
        if (!model) return false;
        injector.get(BoardViewportService).fitContent(model, {
          viewportSize: { width: container.clientWidth, height: container.clientHeight }, padding: 24,
        });
        return true;
      } : undefined,
      zoom: () => undefined,
      // Shift the floating top-start capsule clear of Univer's 260 px docked shape sidebar when it opens.
      floatingInsetStart(listener) {
        if (!injector.has(IBoardUIStateService)) return () => {};
        const subscription = injector.get(IBoardUIStateService).state$.pipe(
          map((state) => state.shapeSidebarOpen ? 260 : 0),
          distinctUntilChanged(),
        ).subscribe(listener);
        return () => subscription.unsubscribe();
      },
    };
  } catch (error) {
    stopTheme?.();
    univer.dispose();
    throw error;
  }
};

type Context = EditorContext<BoardSession>;

// Univer's native Board workbench already owns editing tools, Undo/Redo, Comments, Version history, Print and PNG/JPEG
// export in its floating canvas toolbars and top-right settings menu. The floating logo menu exposes workspace-level
// actions only.
export function menus(session: BoardSession): MenuGroup<Context>[] {
  return [
    fileMenu<BoardSession>({
      kind: "board",
      import: false,
      share: false,
      email: false,
      rename: false,
      history: false,
      print: false,
      downloads: [
        exportEntry("Microsoft PowerPoint (.pptx)", "pptx"),
      ],
    }),
    { id: "tools", label: "Tools", entries: [
      notificationSettingsEntry<BoardSession>(),
      fullScreen<BoardSession>(),
    ] },
    helpMenu(session, true, false),
  ];
}

export const toolbar = () => [];
