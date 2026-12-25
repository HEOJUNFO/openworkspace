# PDF, Smart Tables and Whiteboard menus

Google has no editor to compare these three with. On 2026-11-19 each entry was run in a headless Chrome against the development server and the result read back; entries marked ⚠ are not verified yet. The verdicts follow [the menu rule](../README.md#the-menu-rule). The File menu is the same as in [Sheets](sheets.md#file).

## PDF

The menu structure follows this application's Docs and Slides, plus the SDK's PDF tools. Defined in [pdf.ts](../../../modules/office/client/pdf.ts).

| Menu | Entry | Verdict | How, or why not | Verified |
| --- | --- | --- | --- | --- |
| File | Print | Available | `pdf.operation.print` | Opens a print iframe with rendered PDF page canvases |
| File | Import | Available (needs the workspace server) | Uploads the raw `.pdf` and converts on the server via `importBufferToSnapshot` into Drive file parts (`resourceBindings`) and a collaboration unit | Scanned-image PDFs and multi-page PDFs import and render cleanly |
| File | Download › PDF Document (.pdf) | Available (needs the workspace server) | Commits active canvas edits, flushes collaboration, and calls `exportPdfByUnitIdAsync` (or `exportPdfBySnapshotAsync` standalone) | The download starts with `%PDF-` |
| Edit | Undo, Redo | Available | Facade `undo`, `redo` | After undo the snapshot is back at the previous step's size |
| Edit | Cut, Copy, Paste | Available | `CutCommand`, `CopyCommand`, `PasteCommand` (handled by `PdfClipboardService`, allowing cross-page cut/paste) | Verified |
| Edit | Delete | Available (selection-gated) | `pdf.command.delete-selection` | Disabled when nothing is selected |
| Edit | Find | Available on the canvas | `pdf.operation.open-search` opens the same panel as Mod+F. | A query matched the text box once. |
| Edit | Find and replace | Disabled | No replacement command is registered. | |
| View | Organize pages | Available | The menu and toolbar call `pdf.command.set-page-view` to commit the active edit before opening the SDK page organizer. The same controls return to the canvas. | [Editor test](../../../tests/editors.spec.ts) |
| View | Annotations, Continuous scrolling | Available | `pdf.operation.toggle-view` (checked reflects live view state) | The command succeeds |
| View | Properties panel | Available | `pdf.operation.toggle-inspector` (checked reflects live panel state) | The panel shows the selected object's line width, position and layer |
| View | Zoom | Available | `pdf.operation.set-zoom-ratio` | The command succeeds |
| View | Comments | Disabled | The SDK has no comment interface for PDF | |
| Insert | Image › Upload from computer, Image from Drive | Available | `pdf.command.insert.image` and Drive image picker; inserts fitted onto the active page (SDK does not support cursor click-to-place or cross-page dragging for images) | Inserts onto the active page |
| Insert | Text box, Paragraph, Horizontal line | Available | `PdfInsert*Command` | The snapshot grows at every step |
| Insert | List › Bulleted list, Numbered list | Available | 3×2 visual preset grids for all 12 `PdfListPresetId` values via `PdfInsertListCommand` | Inserts list with chosen preset |
| Insert | Table | Available | Interactive `TableGridPicker` panel (`11×5` up to `20×20`) calling `PdfInsertTableCommand` | Inserts table with chosen dimensions |
| Insert | Page | Available | `PdfInsertPageCommand` | Pages 1 → 2 |
| Format | Text | Active inline text editor | Format preserves the text selection while the plugin handles text style, font, color and list commands. | Bold survives reopening. |
| Format | Align › Left, Center, Right, Justified | Available (selection-gated) | Aligns selected text boxes (`textAnchor` + paragraph `align`; Left/Center/Right) and story-backed paragraphs, lists, and table cells (`UPDATE_PARAGRAPH_STYLE`; all four) | Verified |
| Format | Table › Table theme, Vertical alignment and Cell background | Available | The SDK theme gallery acts on the selected table. Alignment and fill require a selected cell. | Header theme, bottom alignment and red fill persist |
| Format | Image › Replace image | Selected editable image | The SDK replaces the asset in the original object. | The image kept its position and dimensions. |
| Format | Image › Rotate clockwise 90°, Rotate counter-clockwise 90°, Flip horizontally, Flip vertically | Available (image selection-gated) | `pdf.command.rotate-image-selection`, `pdf.command.flip-selection`; disabled when no editable image is selected | Verified |
| Arrange | Order › Bring forward, Send backward | Available (overlay selection-gated) | `pdf.command.arrange-selection` | Disabled when no editable overlay object is selected |
| Arrange | Flip › Flip horizontally, Flip vertically | Available (selection-gated) | `pdf.command.flip-selection` | Disabled when no editable image or overlay object is selected |
| Tools | Select, Text mode, View mode, Highlight, Underline, Strikethrough, Draw | Available | `pdf.command.set-tool-mode` switches tools on the canvas. The tools are disabled while organizing pages. | |
| Tools | Ink color | Available on the canvas | The color picker sets the ink and activates Draw. | A new stroke retains the chosen color |
| Tools | Clear drawings on this page | Available | `pdf.command.clear-active-page-ink` | Verified |
| Tools | Notification settings | Available (needs the workspace server) | Shared `FileNotificationDialog` | |
| Tools | Accessibility | Disabled | Not in the SDK | |

Toolbar: undo, redo, print | zoom, organize pages | select, text mode, view mode, highlight, underline, strikethrough, draw | text box, image, page | align.

At 1440 × 900 in Chrome with Simplified Chinese labels, Organize pages measured 80 × 30 px. The organizer fills the editor below the toolbar. It keeps the SDK's thumbnail actions for copying, moving, rotating and deleting pages.

An existing PDF opens after the workspace server has converted it. Without the server only a new blank PDF can be edited.

## Smart Tables

The SDK's Base keeps its own docked layout: tables, views, fields, filter, group, sort, dashboards, undo/redo, search and version history are all in the SDK's interface. On desktop the application uses a compact single-row title bar (product home link, inline file name, star, move, save state, one-click Comments, linked Form action, Share, and a **More actions** menu button) with no menu bar and no duplicate header Version history button. Defined in [base.ts](../../../modules/office/client/base.ts).

| Section | Entry | Verdict | How, or why not | Verified |
| --- | --- | --- | --- | --- |
| More actions | New | Available | Scoped to three entries like Google Docs/Sheets/Slides: Smart table (blank), Help me create (focuses Copilot), and From a template (opens the Smart table template picker) | `tests/editors.spec.ts` |
| More actions | Import | Available (needs the workspace server) | `importBaseToSnapshotAsync`; takes xlsx, xls, csv, tsv | ⚠ Not verified on its own |
| More actions | Download › Microsoft Excel (.xlsx) | Available (needs the workspace server) | `exportBaseBySnapshotAsync` | The download is an `.xlsx` with a zip structure |
| More actions | Watermark | Available | Univer's watermark plugin with immediate Base scene repaint across canvas views (Grid, Gallery, Kanban, Calendar, Gantt); DOM-rendered Dashboard views do not paint the canvas overlay | `tests/editors.spec.ts` |
| More actions | Create form from table | Available | Creates a new linked Form for any table in the smart table (kept in More even after a first form switches the header button to **Open form**) | `tests/forms.spec.ts` |
| More actions | Notification settings | Available (needs the workspace server) | Opens per-file notification preferences (`FileNotificationDialog`) | |
| More actions | Full screen | Available | Toggles full screen on the editor shell | |
| More actions › Help | Univer documentation, Feature availability on phones | Available | Opens docs or phone limits dialog (omits the unsupported Keyboard shortcuts stub) | |
| Compact title bar & native toolbar | Rename, Star, Move, Comments, Open/Create form, Share, Version history | Available | Exposed one click away in the compact title bar or Univer's native `BaseToolbar`, and omitted from More actions to avoid duplication | `tests/editors.spec.ts`, `tests/collaboration.spec.ts`, `tests/office-comment-mentions.spec.ts` |

## Whiteboard

The SDK's Board keeps its full-bleed canvas layout: the left floating tool strip (shapes, text, stickies, mind maps, tables, charts, ink, resources, comments), the top-right floating bar (mode switch, find, layers, theme, comments, undo/redo, and the native Settings menu with version history, print, and PNG/JPEG export), and the bottom-right zoom and shortcut controls. The LaTeX formula plugin is registered and not verified yet ⚠.

On desktop the application draws no top header bar and no menu bar: a floating top-start capsule (`20px` inset, shifting right when Univer's docked 260px shape sidebar opens) holds the **Whiteboard menu** logo dropdown (with **Whiteboard home** / return link and Star at the top), inline file name editing, save status, collaborator avatars, and **Share** (plus side panels and account in packs where the editor frame owns workspace places). Defined in [board.ts](../../../modules/office/client/board.ts).

Both interface packs reserve 28px for save status. While saving or reconnecting, an 18px progress ring replaces the saved cloud in place. The ring stays still with reduced motion. Hover and screen readers give the full status. A failed save offers **Retry save** in the same space. The [editor test](../../../tests/editors.spec.ts) checks that the panel and **Share** stay in place through an edit and a dropped connection.

| Section | Entry | Verdict | How, or why not | Verified |
| --- | --- | --- | --- | --- |
| Whiteboard menu | Whiteboard home (or Return to …) | Available | Flushes pending changes and returns to the Whiteboard home page or caller route | `tests/board-starters.spec.ts`, `tests/editors.spec.ts` |
| Whiteboard menu | New | Available | Scoped to Whiteboard (blank), Help me create, and From a template | `tests/office-review.spec.ts` |
| Whiteboard menu | Download › Microsoft PowerPoint (.pptx) | Available (needs the workspace server) | The Server SDK's Exchange Service refuses boards, so the workspace server has its own `POST /workspace-api/export/board`, which converts with `exportToBuffer` of `exchange-node`. The current page becomes one slide | `tests/exchange.spec.ts` |
| Whiteboard menu | Download › Univer snapshot (.univer.json) | Available | Downloads the portable `.univer.json` snapshot | `tests/editors.spec.ts`, `tests/board-starters.spec.ts` |
| Whiteboard menu | Star, Move, Move to trash, Offline, Details, Settings, Agent changes, Protected parts, Notification settings, Language, Full screen | Available | Standard workspace file actions (inline Rename sits directly in the floating capsule) | `tests/editors.spec.ts`, `tests/protected-parts.spec.ts` |
| Native Settings menu | Print, Save as › PNG / JPEG, Version history | Available | Handled natively by Univer's `boards-print` and `boards-history-ui` plugins inside the top-right Settings menu | |
| Native top-right bar | Undo, Redo, Comments, Find, Layers, Theme | Available | Handled natively by Univer's Board toolbar and `boards-thread-comment-ui` | `tests/office-comment-navigation.spec.ts` |

An empty board has nothing to put out: the SDK then refuses the picture export, the PowerPoint export and printing, and the application says so.

The board's asset library plugin is connected to the workspace's curated shape packs ([board-resources.ts](../../../modules/office/client/board-resources.ts)).
