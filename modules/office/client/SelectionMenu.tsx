import { useMemo, type ComponentType, type ReactNode } from "react";
import type { MenuAction, MenuEntry } from "@open-workspace/client-core/ui/menu";
import { can } from "@open-workspace/client-core/model";
import { SlidersHorizontal } from "@open-workspace/client-core/ui/icons";
import { LocaleService, type Injector } from "@univerjs/core";
import { ComponentManager, connectInjector, IconManager, IRibbonService, useObservable, useToolbarItemStatus, type IMenuItem, type IMenuSchema, type IValueOption } from "@univerjs/ui";
import { PickerPanel } from "./NativeMenu";
import type { EditorContext, EditorSession } from "./session";

export interface SelectionTools {
  selectionTab(key: string): IMenuSchema | undefined;
}

/** The ribbon stays hidden. Its service filters contextual tabs and groups as the selection changes. */
export function selectionTools(injector: Injector): SelectionTools & Required<Pick<EditorSession, "watchSelection">> {
  let tabs: IMenuSchema[] = [];
  return {
    selectionTab: key => tabs.find(tab => tab.key === key),
    watchSelection(listener) {
      if (!injector.has(IRibbonService)) return () => {};
      const subscription = injector.get(IRibbonService).ribbon$.subscribe(current => {
        tabs = current.filter(tab => tab.contextual);
        listener();
      });
      return () => subscription.unsubscribe();
    },
  };
}

type Session = EditorSession & SelectionTools & { injector: Injector };
type Render<S extends Session> = (entries: MenuEntry<EditorContext<S>>[]) => ReactNode;

export function selectionMenu<S extends Session>(id: string, label: string, tabKey: string, omit: string[] = []): MenuAction<EditorContext<S>> {
  return {
    id, label,
    blocked: ({ session, file }) => {
      if (file && !can(file, "canEdit")) return "access";
      if (id === "format.shape" && session.selectionTab("docs-shape-ui.ribbon.smart-art")) return "selection";
      return !session.selectionTab(tabKey) && "selection";
    },
    panel: ({ session }, close, render) => {
      const groups = session.selectionTab(tabKey)?.children ?? [];
      return <div className="office-selection-actions">
        {groups.map(group => <div key={group.key} className="office-selection-group">
          {group.children?.map(row => row.item && !omit.includes(row.item.id) &&
            <SelectionRow key={row.key} item={row.item} row={row} group={group} session={session} render={render} close={close}/>)}
        </div>)}
      </div>;
    },
  };
}

// Controls that only draw an icon or gallery in the ribbon need their SDK caption in a vertical menu.
const panelLabels: Record<string, string> = {
  "DocHeaderFooterRibbonControl.insertion": "docs-ui.mobile.insert",
  "DocHeaderFooterRibbonControl.navigation": "docs-ui.headerFooter.navigation",
  "DocHeaderFooterRibbonControl.options": "docs-ui.headerFooter.options",
  "DocHeaderFooterRibbonControl.position": "docs-ui.headerFooter.position",
  "docs-shape-ui.ribbon.shape-format.wrapping-style": "docs-drawing-ui.image-text-wrap.title",
  "docs-shape-ui.shape-format.style-ribbon-control": "shape-editor-ui.shapeStyle",
  "docs-shape-ui.shape-format.text-ribbon-control": "shape-editor-ui.toolbar.typography",
  "docs-shape-ui.shape-format.formula-ribbon-control": "shape-editor-ui.formulaBinding.panelTitle",
  "sheets-shape-ui.shape-format.style-ribbon-control": "shape-editor-ui.shapeStyle",
  "sheets-shape-ui.shape-format.text-ribbon-control": "shape-editor-ui.toolbar.typography",
  "sheets-shape-ui.shape-format.formula-ribbon-control": "shape-editor-ui.formulaBinding.panelTitle",
  "slide.shape-format.style-ribbon-control": "shape-editor-ui.shapeStyle",
  "slide.shape-format.effects-ribbon-control": "shape-editor-ui.effects.title",
  "slide.shape-format.text-ribbon-control": "shape-editor-ui.toolbar.typography",
  "slide.shape-format.text-effects-ribbon-control": "shape-editor-ui.effects.textTitle",
  "slide.shape-format.formula-ribbon-control": "shape-editor-ui.formulaBinding.panelTitle",
  "slides-ui.merge-shapes-label": "slides-ui.merge.title",
};

type PanelProps = { value?: unknown; onChange?: (value: unknown) => void; ariaLabel: string };
type RowProps<S extends Session> = {
  session: S; item: IMenuItem; row: IMenuSchema; group: IMenuSchema; render: Render<S>; close: () => void;
};

/** Use the SDK's own visibility, current value, labels, palettes and selection-dependent command parameters. */
function SelectionRow<S extends Session>({ session, item, row, group, render, close }: RowProps<S>) {
  const status = useToolbarItemStatus(item);
  const { injector, commands } = session;
  const locale = injector.get(LocaleService);
  const command = item.commandId ?? item.id;
  const selectionCommand = ("selectionsCommandId" in item && item.selectionsCommandId) || command;
  const choices = "selections" in item ? item.selections : undefined;
  const liveChoices = useObservable(Array.isArray(choices) ? null : choices);
  const options: IValueOption[] = Array.isArray(choices) ? choices : liveChoices ?? [];
  const option = options.length === 1 ? options[0] : undefined;
  const components = injector.get(ComponentManager);
  const embedded = typeof option?.label === "object" && !option.id ? option.label : undefined;
  const control = embedded ?? (typeof item.label === "object" ? item.label : undefined);
  const Panel = useMemo(() => {
    const component: ComponentType<PanelProps> | undefined = control && components.get(control.name);
    return component && connectInjector(component, injector);
  }, [components, control?.name]);
  if (status.hidden) return null;

  const caption = item.title ?? item.tooltip ?? panelLabels[item.id] ?? (control && panelLabels[control.name]);
  const label = locale.t(caption ?? group.title ?? group.key);
  const icons = injector.get(IconManager);
  const Icon = typeof item.icon === "string" && icons.has(item.icon) ? icons.get(item.icon) : undefined;
  const entry: MenuAction<EditorContext<S>> = {
    id: item.id, label, literal: true, icon: Icon ? ({ size }: { size?: number }) => <Icon style={{ width: size, height: size }}/> : SlidersHorizontal,
    blocked: () => status.disabled && "selection",
  };
  const nested = () => row.children?.map(child => child.item &&
    <SelectionRow key={child.key} session={session} item={child.item} row={child} group={group} render={render} close={close}/>);
  if (row.children?.length && !embedded) {
    entry.panel = () => <div className="office-selection-actions">{nested()}</div>;
  } else if (options.length && !embedded) {
    entry.children = options.flatMap((choice, index) => {
      const target = choice.commandId ?? choice.id ?? selectionCommand;
      const text = typeof choice.label === "string" ? choice.label : choice.value?.toString();
      if (!text || !commands.has(target)) return [];
      return [{
        id: item.id + "." + index, label: locale.t(text), literal: true,
        checked: () => choice.value === status.value,
        blocked: () => choice.disabled && "selection" as const,
        run: () => {
          const params = typeof choice.params === "function" ? choice.params(choice.value) : choice.params;
          return commands.execute(target, params ?? { value: choice.value });
        },
      }];
    });
  } else if (Panel) {
    entry.panel = () => <PickerPanel padded><Panel {...control?.props} value={status.value} ariaLabel={label}
      onChange={embedded && commands.has(selectionCommand) ? value => {
        close();
        const params = typeof option?.params === "function" ? option.params(value as string | number) : option?.params;
        return commands.execute(selectionCommand, params ?? { value });
      } : undefined}/>{nested()}</PickerPanel>;
  } else if (commands.has(command)) {
    if (item.activated$) entry.checked = () => status.activated;
    entry.run = () => {
      const params = typeof item.params === "function" ? item.params() : item.params;
      return commands.execute(command, params);
    };
  } else return null;
  return render([entry]);
}
