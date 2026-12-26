import { UniverBasesExchangeClientPlugin } from "@univerjs-pro/bases-exchange-client";
import "@univerjs-pro/bases-exchange-client/facade";
import { ExchangeFormat } from "@univerjs-pro/exchange-client";
import { getBasesEmptySnapshot } from "@univerjs/core";
import { IBasePermissionService, UniverBasesPlugin } from "@univerjs-pro/bases";
import { UniverBaseDashboardPlugin } from "@univerjs-pro/bases-dashboard";
import { UniverBaseDashboardUIPlugin } from "@univerjs-pro/bases-dashboard-ui";
import { UniverBasesThreadCommentUIPlugin } from "@univerjs-pro/bases-thread-comment-ui";
import { UniverBasesUIPlugin } from "@univerjs-pro/bases-ui";
import { WORKER_INIT_LICENSE } from "@univerjs-pro/license";
import { IAttachmentIoService } from "@univerjs-pro/resources";
import { UniverProFormulaEnginePlugin } from "@univerjs-pro/engine-formula";
import { IRenderManagerService } from "@univerjs/engine-render";
import { UniverRPCMainThreadPlugin } from "@univerjs/rpc";
import { ThreadCommentPanelService } from "@univerjs/thread-comment-ui";
import { ISidebarService, UniverUIPlugin } from "@univerjs/ui";
import { UniverWatermarkPlugin, WatermarkService } from "@univerjs/watermark";
import "@univerjs/thread-comment-ui/lib/index.css";
import "@univerjs-pro/chart-ui/lib/index.css";
import "@univerjs-pro/shape-editor-ui/lib/index.css";
import "@univerjs-pro/bases-ui/lib/index.css";
import "@univerjs-pro/bases-thread-comment-ui/lib/index.css";
import "@univerjs/watermark/facade";
import "@univerjs-pro/bases/facade";
import "@univerjs-pro/bases-dashboard/facade";
import "@univerjs-pro/bases-ui/facade";
import "@univerjs-pro/chart-ui/facade";
import "@univerjs-pro/engine-chart/facade";
import baseWorkerUrl from "./base.worker.ts?worker&url";
import { commentSidebar, dressComments } from "./comment-look";
import { commandBridge, packLanguage, watermarkControl } from "./commands";
import { watchPermissionAlerts } from "./permission-alerts";
import { createProUniver } from "./pro";
import { syncEditorTheme } from "./theme";
import type { EditorContext, EditorSession, MountEditor } from "./session";
import { exportEntry, fileMenu, fullScreen, helpMenu, notificationSettingsEntry, watermarkMenu } from "./shared";
import { session as readAccountSession } from "@open-workspace/client-core/account";
import { appById } from "@open-workspace/client-core/apps";
import { callCapability } from "@open-workspace/client-core/capabilities";
import { translate } from "@open-workspace/client-core/i18n";
import { recentPeople, searchPeople } from "@open-workspace/client-core/people/directory";
import { capability, providerId } from "@open-workspace/client-core/surface";
import { ClipboardList } from "@open-workspace/client-core/ui/icons";
import type { MenuGroup } from "@open-workspace/client-core/ui/menu";
import type { ToolEntry } from "@open-workspace/client-core/ui/Toolbar";
import { basePeopleProvider } from "./base-people";
import { phoneFor } from "./phone";
import { prepareStarter, starterLocale } from "./starter-locale";
import { loadBaseTexts } from "./base-texts";
import { templateById } from "./templates";
import { rebindSnapshotUnitId } from "./snapshot-unit";

const localePacks = {
  "en-US": () => Promise.all([
    import("@univerjs/design/locale/en-US"), import("@univerjs/ui/locale/en-US"), import("@univerjs/engine-formula/locale/en-US"),
    import("@univerjs-pro/bases/locale/en-US"), import("@univerjs-pro/bases-ui/locale/en-US"),
    import("@univerjs-pro/bases-dashboard/locale/en-US"), import("@univerjs-pro/bases-dashboard-ui/locale/en-US"),
    import("@univerjs-pro/chart-ui/locale/en-US"), import("@univerjs-pro/engine-chart/locale/en-US"),
    import("@univerjs-pro/shape-editor-ui/locale/en-US"),
    import("@univerjs/thread-comment-ui/locale/en-US"), import("@univerjs-pro/bases-thread-comment-ui/locale/en-US"),
  ]),
  "zh-CN": () => Promise.all([
    import("@univerjs/design/locale/zh-CN"), import("@univerjs/ui/locale/zh-CN"), import("@univerjs/engine-formula/locale/zh-CN"),
    import("@univerjs-pro/bases/locale/zh-CN"), import("@univerjs-pro/bases-ui/locale/zh-CN"),
    import("@univerjs-pro/bases-dashboard/locale/zh-CN"), import("@univerjs-pro/bases-dashboard-ui/locale/zh-CN"),
    import("@univerjs-pro/chart-ui/locale/zh-CN"), import("@univerjs-pro/engine-chart/locale/zh-CN"),
    import("@univerjs-pro/shape-editor-ui/locale/zh-CN"),
    import("@univerjs/thread-comment-ui/locale/zh-CN"), import("@univerjs-pro/bases-thread-comment-ui/locale/zh-CN"),
  ]),
  "ja-JP": () => Promise.all([
    import("@univerjs/design/locale/ja-JP"), import("@univerjs/ui/locale/ja-JP"), import("@univerjs/engine-formula/locale/ja-JP"),
    import("@univerjs-pro/bases/locale/ja-JP"), import("@univerjs-pro/bases-ui/locale/ja-JP"),
    import("@univerjs-pro/bases-dashboard/locale/ja-JP"), import("@univerjs-pro/bases-dashboard-ui/locale/ja-JP"),
    import("@univerjs-pro/chart-ui/locale/ja-JP"), import("@univerjs-pro/engine-chart/locale/ja-JP"),
    import("@univerjs-pro/shape-editor-ui/locale/ja-JP"),
    import("@univerjs/thread-comment-ui/locale/ja-JP"), import("@univerjs-pro/bases-thread-comment-ui/locale/ja-JP"),
  ]),
  "zh-TW": () => Promise.all([
    import("@univerjs/design/locale/zh-TW"), import("@univerjs/ui/locale/zh-TW"), import("@univerjs/engine-formula/locale/zh-TW"),
    import("@univerjs-pro/bases/locale/zh-TW"), import("@univerjs-pro/bases-ui/locale/zh-TW"),
    import("@univerjs-pro/bases-dashboard/locale/zh-TW"), import("@univerjs-pro/bases-dashboard-ui/locale/zh-TW"),
    import("@univerjs-pro/chart-ui/locale/zh-TW"), import("@univerjs-pro/engine-chart/locale/zh-TW"),
    import("@univerjs-pro/shape-editor-ui/locale/zh-TW"),
    import("@univerjs/thread-comment-ui/locale/zh-TW"), import("@univerjs-pro/bases-thread-comment-ui/locale/zh-TW"),
  ]),
  "ko-KR": () => Promise.all([
    import("@univerjs/design/locale/ko-KR"), import("@univerjs/ui/locale/ko-KR"), import("@univerjs/engine-formula/locale/ko-KR"),
    import("@univerjs-pro/bases/locale/ko-KR"), import("@univerjs-pro/bases-ui/locale/ko-KR"),
    import("@univerjs-pro/bases-dashboard/locale/ko-KR"), import("@univerjs-pro/bases-dashboard-ui/locale/ko-KR"),
    import("@univerjs-pro/chart-ui/locale/ko-KR"), import("@univerjs-pro/engine-chart/locale/ko-KR"),
    import("@univerjs-pro/shape-editor-ui/locale/ko-KR"),
    import("@univerjs/thread-comment-ui/locale/ko-KR"), import("@univerjs-pro/bases-thread-comment-ui/locale/ko-KR"),
  ]),
  "fr-FR": () => Promise.all([
    import("@univerjs/design/locale/fr-FR"), import("@univerjs/ui/locale/fr-FR"), import("@univerjs/engine-formula/locale/fr-FR"),
    import("@univerjs-pro/bases/locale/fr-FR"), import("@univerjs-pro/bases-ui/locale/fr-FR"),
    import("@univerjs-pro/bases-dashboard/locale/fr-FR"), import("@univerjs-pro/bases-dashboard-ui/locale/fr-FR"),
    import("@univerjs-pro/chart-ui/locale/fr-FR"), import("@univerjs-pro/engine-chart/locale/fr-FR"),
    import("@univerjs-pro/shape-editor-ui/locale/fr-FR"),
    import("@univerjs/thread-comment-ui/locale/fr-FR"), import("@univerjs-pro/bases-thread-comment-ui/locale/fr-FR"),
  ]),
  "es-ES": () => Promise.all([
    import("@univerjs/design/locale/es-ES"), import("@univerjs/ui/locale/es-ES"), import("@univerjs/engine-formula/locale/es-ES"),
    import("@univerjs-pro/bases/locale/es-ES"), import("@univerjs-pro/bases-ui/locale/es-ES"),
    import("@univerjs-pro/bases-dashboard/locale/es-ES"), import("@univerjs-pro/bases-dashboard-ui/locale/es-ES"),
    import("@univerjs-pro/chart-ui/locale/es-ES"), import("@univerjs-pro/engine-chart/locale/es-ES"),
    import("@univerjs-pro/shape-editor-ui/locale/es-ES"),
    import("@univerjs/thread-comment-ui/locale/es-ES"), import("@univerjs-pro/bases-thread-comment-ui/locale/es-ES"),
  ]),
  "de-DE": () => Promise.all([
    import("@univerjs/design/locale/de-DE"), import("@univerjs/ui/locale/de-DE"), import("@univerjs/engine-formula/locale/de-DE"),
    import("@univerjs-pro/bases/locale/de-DE"), import("@univerjs-pro/bases-ui/locale/de-DE"),
    import("@univerjs-pro/bases-dashboard/locale/de-DE"), import("@univerjs-pro/bases-dashboard-ui/locale/de-DE"),
    import("@univerjs-pro/chart-ui/locale/de-DE"), import("@univerjs-pro/engine-chart/locale/de-DE"),
    import("@univerjs-pro/shape-editor-ui/locale/de-DE"),
    import("@univerjs/thread-comment-ui/locale/de-DE"), import("@univerjs-pro/bases-thread-comment-ui/locale/de-DE"),
  ]),
  "pt-BR": () => Promise.all([
    import("@univerjs/design/locale/pt-BR"), import("@univerjs/ui/locale/pt-BR"), import("@univerjs/engine-formula/locale/pt-BR"),
    import("@univerjs-pro/bases/locale/pt-BR"), import("@univerjs-pro/bases-ui/locale/pt-BR"),
    import("@univerjs-pro/bases-dashboard/locale/pt-BR"), import("@univerjs-pro/bases-dashboard-ui/locale/pt-BR"),
    import("@univerjs-pro/chart-ui/locale/pt-BR"), import("@univerjs-pro/engine-chart/locale/pt-BR"),
    import("@univerjs-pro/shape-editor-ui/locale/pt-BR"),
    import("@univerjs/thread-comment-ui/locale/pt-BR"), import("@univerjs-pro/bases-thread-comment-ui/locale/pt-BR"),
  ]),
  "ar-SA": () => Promise.all([
    import("@univerjs/design/locale/ar-SA"), import("@univerjs/ui/locale/ar-SA"), import("@univerjs/engine-formula/locale/ar-SA"),
    import("@univerjs-pro/bases/locale/ar-SA"), import("@univerjs-pro/bases-ui/locale/ar-SA"),
    import("@univerjs-pro/bases-dashboard/locale/ar-SA"), import("@univerjs-pro/bases-dashboard-ui/locale/ar-SA"),
    import("@univerjs-pro/chart-ui/locale/ar-SA"), import("@univerjs-pro/engine-chart/locale/ar-SA"),
    import("@univerjs-pro/shape-editor-ui/locale/ar-SA"),
    import("@univerjs/thread-comment-ui/locale/ar-SA"), import("@univerjs-pro/bases-thread-comment-ui/locale/ar-SA"),
  ]),
  "zh-HK": () => Promise.all([
    import("@univerjs/design/locale/zh-HK"), import("@univerjs/ui/locale/zh-HK"), import("@univerjs/engine-formula/locale/zh-HK"),
    import("@univerjs-pro/bases/locale/zh-HK"), import("@univerjs-pro/bases-ui/locale/zh-HK"),
    import("@univerjs-pro/bases-dashboard/locale/zh-HK"), import("@univerjs-pro/bases-dashboard-ui/locale/zh-HK"),
    import("@univerjs-pro/chart-ui/locale/zh-HK"), import("@univerjs-pro/engine-chart/locale/zh-HK"),
    import("@univerjs-pro/shape-editor-ui/locale/zh-HK"),
    import("@univerjs/thread-comment-ui/locale/zh-HK"), import("@univerjs-pro/bases-thread-comment-ui/locale/zh-HK"),
  ]),
  "ca-ES": () => Promise.all([
    import("@univerjs/design/locale/ca-ES"), import("@univerjs/ui/locale/ca-ES"), import("@univerjs/engine-formula/locale/ca-ES"),
    import("@univerjs-pro/bases/locale/ca-ES"), import("@univerjs-pro/bases-ui/locale/ca-ES"),
    import("@univerjs-pro/bases-dashboard/locale/ca-ES"), import("@univerjs-pro/bases-dashboard-ui/locale/ca-ES"),
    import("@univerjs-pro/chart-ui/locale/ca-ES"), import("@univerjs-pro/engine-chart/locale/ca-ES"),
    import("@univerjs-pro/shape-editor-ui/locale/ca-ES"),
    import("@univerjs/thread-comment-ui/locale/ca-ES"), import("@univerjs-pro/bases-thread-comment-ui/locale/ca-ES"),
  ]),
  "it-IT": () => Promise.all([
    import("@univerjs/design/locale/it-IT"), import("@univerjs/ui/locale/it-IT"), import("@univerjs/engine-formula/locale/it-IT"),
    import("@univerjs-pro/bases/locale/it-IT"), import("@univerjs-pro/bases-ui/locale/it-IT"),
    import("@univerjs-pro/bases-dashboard/locale/it-IT"), import("@univerjs-pro/bases-dashboard-ui/locale/it-IT"),
    import("@univerjs-pro/chart-ui/locale/it-IT"), import("@univerjs-pro/engine-chart/locale/it-IT"),
    import("@univerjs-pro/shape-editor-ui/locale/it-IT"),
    import("@univerjs/thread-comment-ui/locale/it-IT"), import("@univerjs-pro/bases-thread-comment-ui/locale/it-IT"),
  ]),
  "ru-RU": () => Promise.all([
    import("@univerjs/design/locale/ru-RU"), import("@univerjs/ui/locale/ru-RU"), import("@univerjs/engine-formula/locale/ru-RU"),
    import("@univerjs-pro/bases/locale/ru-RU"), import("@univerjs-pro/bases-ui/locale/ru-RU"),
    import("@univerjs-pro/bases-dashboard/locale/ru-RU"), import("@univerjs-pro/bases-dashboard-ui/locale/ru-RU"),
    import("@univerjs-pro/chart-ui/locale/ru-RU"), import("@univerjs-pro/engine-chart/locale/ru-RU"),
    import("@univerjs-pro/shape-editor-ui/locale/ru-RU"),
    import("@univerjs/thread-comment-ui/locale/ru-RU"), import("@univerjs-pro/bases-thread-comment-ui/locale/ru-RU"),
  ]),
  "pl-PL": () => Promise.all([
    import("@univerjs/design/locale/pl-PL"), import("@univerjs/ui/locale/pl-PL"), import("@univerjs/engine-formula/locale/pl-PL"),
    import("@univerjs-pro/bases/locale/pl-PL"), import("@univerjs-pro/bases-ui/locale/pl-PL"),
    import("@univerjs-pro/bases-dashboard/locale/pl-PL"), import("@univerjs-pro/bases-dashboard-ui/locale/pl-PL"),
    import("@univerjs-pro/chart-ui/locale/pl-PL"), import("@univerjs-pro/engine-chart/locale/pl-PL"),
    import("@univerjs-pro/shape-editor-ui/locale/pl-PL"),
    import("@univerjs/thread-comment-ui/locale/pl-PL"), import("@univerjs-pro/bases-thread-comment-ui/locale/pl-PL"),
  ]),
  "sk-SK": () => Promise.all([
    import("@univerjs/design/locale/sk-SK"), import("@univerjs/ui/locale/sk-SK"), import("@univerjs/engine-formula/locale/sk-SK"),
    import("@univerjs-pro/bases/locale/sk-SK"), import("@univerjs-pro/bases-ui/locale/sk-SK"),
    import("@univerjs-pro/bases-dashboard/locale/sk-SK"), import("@univerjs-pro/bases-dashboard-ui/locale/sk-SK"),
    import("@univerjs-pro/chart-ui/locale/sk-SK"), import("@univerjs-pro/engine-chart/locale/sk-SK"),
    import("@univerjs-pro/shape-editor-ui/locale/sk-SK"),
    import("@univerjs/thread-comment-ui/locale/sk-SK"), import("@univerjs-pro/bases-thread-comment-ui/locale/sk-SK"),
  ]),
  "id-ID": () => Promise.all([
    import("@univerjs/design/locale/id-ID"), import("@univerjs/ui/locale/id-ID"), import("@univerjs/engine-formula/locale/id-ID"),
    import("@univerjs-pro/bases/locale/id-ID"), import("@univerjs-pro/bases-ui/locale/id-ID"),
    import("@univerjs-pro/bases-dashboard/locale/id-ID"), import("@univerjs-pro/bases-dashboard-ui/locale/id-ID"),
    import("@univerjs-pro/chart-ui/locale/id-ID"), import("@univerjs-pro/engine-chart/locale/id-ID"),
    import("@univerjs-pro/shape-editor-ui/locale/id-ID"),
    import("@univerjs/thread-comment-ui/locale/id-ID"), import("@univerjs-pro/bases-thread-comment-ui/locale/id-ID"),
  ]),
  "vi-VN": () => Promise.all([
    import("@univerjs/design/locale/vi-VN"), import("@univerjs/ui/locale/vi-VN"), import("@univerjs/engine-formula/locale/vi-VN"),
    import("@univerjs-pro/bases/locale/vi-VN"), import("@univerjs-pro/bases-ui/locale/vi-VN"),
    import("@univerjs-pro/bases-dashboard/locale/vi-VN"), import("@univerjs-pro/bases-dashboard-ui/locale/vi-VN"),
    import("@univerjs-pro/chart-ui/locale/vi-VN"), import("@univerjs-pro/engine-chart/locale/vi-VN"),
    import("@univerjs-pro/shape-editor-ui/locale/vi-VN"),
    import("@univerjs/thread-comment-ui/locale/vi-VN"), import("@univerjs-pro/bases-thread-comment-ui/locale/vi-VN"),
  ]),
  "fa-IR": () => Promise.all([
    import("@univerjs/design/locale/fa-IR"), import("@univerjs/ui/locale/fa-IR"), import("@univerjs/engine-formula/locale/fa-IR"),
    import("@univerjs-pro/bases/locale/fa-IR"), import("@univerjs-pro/bases-ui/locale/fa-IR"),
    import("@univerjs-pro/bases-dashboard/locale/fa-IR"), import("@univerjs-pro/bases-dashboard-ui/locale/fa-IR"),
    import("@univerjs-pro/chart-ui/locale/fa-IR"), import("@univerjs-pro/engine-chart/locale/fa-IR"),
    import("@univerjs-pro/shape-editor-ui/locale/fa-IR"),
    import("@univerjs/thread-comment-ui/locale/fa-IR"), import("@univerjs-pro/bases-thread-comment-ui/locale/fa-IR"),
  ]),
};

export interface BaseSession extends EditorSession {
  openForm?: () => void;
  createForm?: () => void;
  toggleComments: () => unknown;
}

/** On a phone the SDK's mobile interface draws the controls (phone.ts). */
export const phone = true;
export const prepareLocale = (locale: string) => localePacks[packLanguage(locale)]();
/** Smart Tables uses a compact single-row desktop header without a menu bar; workspace actions live under More. */
export const chrome = "compact" as const;
/** Univer's Base toolbar renders Version history natively; Comments stays one-click in the compact header. */
export const nativeReviewControls = { history: true } as const;

export const mount: MountEditor<BaseSession> = async (container, file, data, options) => {
  const { locale, formFactor } = options;
  // A document collaborated on through the workspace server (W8) is loaded from it instead of made here.
  const together = options.collaboration ? await import("./collaboration") : undefined;
  const joined = together && await together.collaborationPlugins("base", container, false, file.protected, file.id, options.view);
  const phone = await phoneFor(formFactor, () => import("./phone.base"));
  const linkedFormPromise = callCapability<{ forms: { id: string; baseFileId?: string; tableId?: string }[] }>("forms.form.list", {})
    .then((res) => res.forms.filter((f) => f.baseFileId === file.id))
    .catch(() => []);
  const { univer, license: editorLicense, newAPI } = await createProUniver(locale, prepareLocale(locale), phone, Boolean(together));
  let stopTheme: (() => void) | undefined;
  try {
    // The Base keeps its own layout: tables, views and field tools are the SDK's interface.
    univer.registerPlugin(UniverUIPlugin, { container, ribbonType: "grid", toolbar: false, footer: false, override: commentSidebar });
    univer.registerPlugin(UniverProFormulaEnginePlugin, { notExecuteFormula: true });
    const workerUrl = new URL(baseWorkerUrl, window.location.href);
    if (editorLicense) workerUrl.searchParams.set(WORKER_INIT_LICENSE, editorLicense);
    univer.registerPlugin(UniverRPCMainThreadPlugin, {
      workerURL: new Worker(workerUrl, { type: "module" }),
    });
    univer.registerPlugin(UniverBasesPlugin);
    // A collaborated Base has one save status, the shell's (collaboration.css), and keeps attachments on the server,
    // through the collaboration client.
    const account = together ? await readAccountSession().catch(() => undefined) : undefined;
    univer.registerPlugin(UniverBasesUIPlugin, {
      workbench: { footer: false, collaborationStatus: !together },
      ...(together ? {
        override: [[IAttachmentIoService, null]],
        peopleProvider: basePeopleProvider(searchPeople, recentPeople, translate("workspace.people.guest", locale),
          account ? account.defaultAvatarStyle : "initials"),
      } : {}),
    });
    univer.registerPlugin(UniverBaseDashboardPlugin);
    univer.registerPlugin(UniverBaseDashboardUIPlugin);
    univer.registerPlugin(UniverBasesThreadCommentUIPlugin);
    univer.registerPlugin(UniverWatermarkPlugin);
    univer.registerPlugin(UniverBasesExchangeClientPlugin);
    if (joined) together!.register(univer, joined.plugins);

    const api = newAPI();
    const injector = univer.__getInjector();
    stopTheme = syncEditorTheme(api);
    const isCommentEditor = dressComments(univer, api, container, locale);
    const dirtyBaseScene = () => {
      if (!injector.has(IRenderManagerService)) return;
      for (const unit of injector.get(IRenderManagerService).getRenderAll().values()) {
        unit.mainComponent?.makeDirty();
        unit.scene.makeDirty();
      }
    };
    // `WatermarkRenderController` only calls `mainComponent.makeDirty()`, which does not repaint Base's Scene
    // layers when watermarks load from storage, update, or clear. Repaint on a microtask after its layer updates.
    if (injector.has(WatermarkService)) {
      const watchWatermark = injector.get(WatermarkService).updateConfig$.subscribe(() => {
        queueMicrotask(dirtyBaseScene);
      });
      univer.onDispose(() => watchWatermark.unsubscribe());
    }
    const closeHistoryOverlay = () => {
      // `bases-history-ui` mounts its viewer in a z-index 49 overlay inside `container`; its header Back button
      // (first `button[data-u-comp="button"]`) is rendered immediately and calls `HistoryViewerController.close()`.
      for (const child of Array.from(container.children)) {
        if (!(child instanceof HTMLElement) || child.style.zIndex !== "49" || child.style.display === "none") continue;
        child.querySelector<HTMLButtonElement>('button[data-u-comp="button"], [data-u-comp="sidebar"] header button')?.click();
      }
    };
    const bridge = commandBridge(univer);
    type Snapshot = NonNullable<Parameters<typeof api.createBase>[0]>;
    watchPermissionAlerts(univer, file, options, joined?.worktree);
    if (together) await together.prepare(univer, api, "base", options, file, container);
    const loaded = together && await together.loadUnit(univer, "base", file.id, !options.view) ? api.getBase(file.id) : null;
    if (together && !loaded) throw new Error(translate("office.loadFailure.base", locale));
    const initial = data ? rebindSnapshotUnitId(data as Snapshot, file.id) : getBasesEmptySnapshot(file.id);
    const base = loaded || api.createBase({ ...initial, id: file.id, name: file.name });
    if (options.readOnly) {
      const permissions = injector.get(IBasePermissionService);
      permissions.setBasePermission(file.id, { edit: false, createTable: false });
      for (const table of base.getTables()) {
        permissions.setTablePermission(table.getId(), {
          edit: false, createField: false, createRecord: false, delete: false, manageView: false,
        });
      }
    }
    const template = !together && !data ? templateById(file.templateId) : undefined;
    if (template?.kind === "base") {
      await prepareStarter(locale, async () => {
        const { uiLocale } = await starterLocale(file.id, locale);
        const [starters, text] = await Promise.all([import("./base-starters"), loadBaseTexts(uiLocale)]);
        await starters.populateBase(base, template.id, text);
      });
    }
    const linkedForms = await linkedFormPromise;
    return {
      api,
      commands: bridge,
      toggleComments: () => {
        const sidebar = injector.has(ISidebarService) ? injector.get(ISidebarService) : undefined;
        const panel = injector.has(ThreadCommentPanelService) ? injector.get(ThreadCommentPanelService) : undefined;
        if (sidebar?.visible && panel?.panelVisible) {
          sidebar.close();
          return true;
        }
        closeHistoryOverlay();
        return bridge.execute("base.operation.open-comment-panel");
      },
      openForm: linkedForms.length ? () => {
        const active = api.getBaseUI().getActiveTableId();
        const form = linkedForms.find((entry) => entry.tableId === active) ?? linkedForms[0];
        window.location.hash = `#/forms/${encodeURIComponent(form.id)}`;
      } : undefined,
      createForm: !options.view && appById("forms") ? () => {
        const query = new URLSearchParams({ baseFileId: file.id });
        const active = api.getBaseUI().getActiveTableId();
        if (active) query.set("tableId", active);
        window.location.hash = `#/forms?${query}`;
      } : undefined,
      ...(together ? { collaboration: together.collaborationState(univer, api, file.id, joined!.openHistory) } : {}),
      // @ in a comment, on a smart table shared through the workspace server (MN3).
      ...(together && !options.view ? { mentionHost: { kind: "base" as const, isCommentEditor, injector: univer.__getInjector() } } : {}),
      async focusPassage({ anchor }) {
        if (anchor.kind !== "baseRecord" || !base.getTableById(anchor.tableId)?.getRecordById(anchor.recordId)) return false;
        const ui = api.getBaseUI();
        await ui.activateTable(anchor.tableId);
        ui.scrollToRecord(anchor.recordId);
        ui.openRecordDetail(anchor.recordId);
        return true;
      },
      surface: () => ({
        providerId: providerId("office", "base"),
        contentRefs: [capability("office.base.read", { id: file.id }, "The tables and records in the open smart table")],
      }),
      save: () => base.save(),
      exchange: {
        imports: ["xlsx", "xls", "csv", "tsv"],
        importFile: (source) => api.importBaseToSnapshotAsync(source),
        exports: { xlsx: () => api.exportBaseBySnapshotAsync(base.save(), ExchangeFormat.XLSX) },
      },
      dispose: () => {
        stopTheme?.();
        univer.dispose();
        // The Base interface records the open table and view in the query string; drop it when leaving.
        if (window.location.search) window.history.replaceState(null, "", window.location.pathname + window.location.hash);
      },
      preview: () => base.getTables().map((table) => table.getName()).join("\n").slice(0, 300),
      zoom: () => undefined,
      watermark: watermarkControl(api, univer),
    };
  } catch (error) {
    stopTheme?.();
    univer.dispose();
    throw error;
  }
};

type Context = EditorContext<BaseSession>;

// Univer's Base toolbar already owns table/view/field controls, Undo/Redo, Version history and Search;
// the compact header exposes inline rename, Star, Move, one-click Comments, Form action and Share.
// The More button keeps only workspace-level actions not already one click away.
export function menus(session: BaseSession): MenuGroup<Context>[] {
  return [
    fileMenu<BaseSession>({
      kind: "base",
      email: false,
      share: false,
      rename: false,
      move: false,
      history: false,
      print: false,
      downloads: [exportEntry("Microsoft Excel (.xlsx)", "xlsx")],
    }),
    { id: "view", label: "View", entries: [
      {
        // Exposed directly as the one-click Comments header button (and phone review bar); omit duplicate in More.
        id: "view.comments", label: "Comments", reason: "plugin", inMenu: false,
        run: session.commands.has("base.operation.open-comment-panel") ? ({ session: current }) => current.toggleComments() : undefined,
      },
      watermarkMenu(session),
      "separator",
      // Kept in More even when a linked form already exists (the header button switches to "Open form"), so users can create another form for another table.
      ...(session.createForm ? [{
        id: "tools.form.create", label: "Create form from table", phone: true,
        run: session.createForm,
      }] : []),
      notificationSettingsEntry<BaseSession>(),
      fullScreen<BaseSession>(),
    ] },
    helpMenu(session, true, false),
  ];
}

export function actions(session: BaseSession): ToolEntry<Context>[] {
  if (session.openForm) {
    return [{ type: "button", id: "action.form.open", label: "Open form", icon: ClipboardList, run: session.openForm }];
  }
  if (session.createForm) {
    return [{ type: "button", id: "action.form.create", label: "Create form", icon: ClipboardList, run: session.createForm }];
  }
  return [];
}

export const toolbar = () => [];
