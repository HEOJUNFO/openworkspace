import type { ComponentType } from "react";
import type { MenuAction, MenuEntry } from "@open-workspace/client-core/ui/menu";
import { SmartArtDirectionEnum, SmartArtInsertPositionEnum } from "@univerjs-pro/engine-shape";
import {
  SmartArtColorGallery, SmartArtLayoutGallery, SmartArtQuickStyleGallery, type ISmartArtRibbonControlProps,
} from "@univerjs-pro/shape-editor-ui";
import { ISlideDrawingStateService } from "@univerjs-pro/slides-ui";
import { ComponentManager, connectInjector } from "@univerjs/ui";
import { PickerPanel } from "./NativeMenu";
import type { EditorContext } from "./session";
import type { SlideSession } from "./slide";

type Context = EditorContext<SlideSession>;
type SmartArtControl = ComponentType<{ ControlComponent: ComponentType<ISmartArtRibbonControlProps> }>;

/** The SDK tracks the focused node and supplies its commands. Render those as workspace menu items. */
export function smartArtDesignEntry(session: SlideSession): MenuAction<Context> {
  const control: SmartArtControl | undefined = session.injector.get(ComponentManager).get("slide.shape-format.smart-art-ribbon-control");
  const Design = control && connectInjector(control, session.injector);
  return {
    id: "format.smart-art", label: "SmartArt", reason: "plugin",
    blocked: ({ session }) => !session.hasSmartArt() && "selection",
    panel: Design
      ? (_, close, renderEntries) => <div className="office-smart-art-actions">
        <Design ControlComponent={props => renderEntries(designItems(props, session, close))}/>
      </div>
      : undefined,
  };
}

function designItems(props: ISmartArtRibbonControlProps, session: SlideSession, close: () => void): MenuEntry<Context>[] {
  const { data } = props;
  const drawings = session.injector.get(ISlideDrawingStateService);
  const { selectedIds, smartArtTextPaneDrawingId } = drawings.getSnapshot();
  const needs = (allowed?: boolean) => () => allowed === false && "selection" as const;
  return [
    {
      id: "format.smart-art.layout", label: "Layout",
      panel: () => <PickerPanel><SmartArtLayoutGallery selectedLayoutId={data.layout.id} selectedCategory={data.layout.category}
        onSelect={layout => { close(); props.onSelectLayout(layout); }}/></PickerPanel>,
    },
    {
      id: "format.smart-art.colors", label: "Change colors",
      panel: () => <PickerPanel><SmartArtColorGallery selectedColorStyleId={data.style.colorStyleId}
        onSelect={color => { close(); props.onSelectColor(color); }}/></PickerPanel>,
    },
    {
      id: "format.smart-art.styles", label: "SmartArt styles",
      panel: () => <PickerPanel><SmartArtQuickStyleGallery selectedStyleId={data.style.quickStyleId}
        onSelect={style => { close(); props.onSelectStyle(style); }}/></PickerPanel>,
    },
    "separator",
    { id: "format.smart-art.add", label: "Add shape", children: [
      { id: "format.smart-art.add.after", label: "Add shape after", blocked: needs(props.canAddAfter),
        run: () => props.onAddNode(SmartArtInsertPositionEnum.After) },
      { id: "format.smart-art.add.below", label: "Add shape below", blocked: needs(props.canAddBelow),
        run: () => props.onAddNode(SmartArtInsertPositionEnum.Below) },
      { id: "format.smart-art.add.assistant", label: "Add assistant", blocked: needs(props.canAddAssistant),
        run: () => props.onAddNode(SmartArtInsertPositionEnum.Assistant) },
    ] },
    { id: "format.smart-art.remove", label: "Delete item", blocked: needs(props.canDelete), run: props.onDeleteNode },
    { id: "format.smart-art.promote", label: "Promote", blocked: needs(props.canPromote), run: props.onPromoteNode },
    { id: "format.smart-art.demote", label: "Demote", blocked: needs(props.canDemote), run: props.onDemoteNode },
    { id: "format.smart-art.up", label: "Move up", blocked: needs(props.canMoveUp),
      run: () => props.onMoveNode(SmartArtInsertPositionEnum.Before) },
    { id: "format.smart-art.down", label: "Move down", blocked: needs(props.canMoveDown),
      run: () => props.onMoveNode(SmartArtInsertPositionEnum.After) },
    "separator",
    { id: "format.smart-art.direction", label: "Right to left",
      checked: () => data.direction === SmartArtDirectionEnum.RightToLeft, run: props.onToggleDirection },
    { id: "format.smart-art.text", label: "Text pane", checked: () => smartArtTextPaneDrawingId === selectedIds[0],
      run: () => drawings.toggleSmartArtTextPane(selectedIds[0]) },
    "separator",
    { id: "format.smart-art.reset", label: "Reset graphic", run: props.onReset },
    { id: "format.smart-art.convert", label: "Convert to shapes", run: props.onConvertToShapes },
  ];
}
