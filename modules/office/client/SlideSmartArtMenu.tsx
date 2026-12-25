import { createContext, useContext, useMemo, type ComponentType, type ReactNode } from "react";
import type { MenuAction, MenuEntry } from "@open-workspace/client-core/ui/menu";
import { applySmartArtOperation, isSmartArtShapeData, SmartArtDirectionEnum, SmartArtInsertPositionEnum, SmartArtOperationTypeEnum, type SmartArtOperation } from "@univerjs-pro/engine-shape";
import type { ISmartArtRibbonControlProps } from "@univerjs-pro/shape-editor-ui";
import { canEditSlideTargets, getSlideElementEditPermissionObjectIds, ISlideDrawingService, PageElementTypeEnum, PageTypeEnum, UpdateSlideDrawingCommand } from "@univerjs-pro/slides";
import { IPermissionService } from "@univerjs/core";
import { ISlideDrawingStateService } from "@univerjs-pro/slides-ui";
import { ComponentManager, connectInjector } from "@univerjs/ui";
import { designGalleries, diagramTools } from "./SmartArtGallery";
import type { EditorContext } from "./session";
import type { SlideSession } from "./slide";

const nodeTools = {
  add: { id: "format.smart-art.add", label: "Add shape" },
  remove: { id: "format.smart-art.remove", label: "Delete item" },
  promote: { id: "format.smart-art.promote", label: "Promote" },
  demote: { id: "format.smart-art.demote", label: "Demote" },
  up: { id: "format.smart-art.up", label: "Move up" },
  down: { id: "format.smart-art.down", label: "Move down" },
  direction: { id: "format.smart-art.direction", label: "Right to left" },
  text: { id: "format.smart-art.text", label: "Text pane" },
};

type Context = EditorContext<SlideSession>;
type SmartArtControl = ComponentType<{ ControlComponent: ComponentType<ISmartArtRibbonControlProps> }>;
type RenderDesign = (props: ISmartArtRibbonControlProps) => ReactNode;
const DesignContext = createContext<RenderDesign>(() => null);

// The SDK mounts ControlComponent as a React component. Its identity must survive a toolbar
// rerender when focus moves from the search field into the gallery.
function DesignItems(props: ISmartArtRibbonControlProps) {
  const render = useContext(DesignContext);
  return render(props);
}

function DesignPanel({ control, session, render }: { control: SmartArtControl; session: SlideSession; render: RenderDesign }) {
  const Design = useMemo(() => connectInjector(control, session.injector), [control, session.injector]);
  return <DesignContext.Provider value={render}>
    <div className="office-smart-art-actions"><Design ControlComponent={DesignItems}/></div>
  </DesignContext.Provider>;
}

function selectedDiagram({ injector }: SlideSession) {
  const { context, selectedIds } = injector.get(ISlideDrawingStateService).getSnapshot();
  if (!context || selectedIds.length !== 1) return;
  const target = { unitId: context.unitId, subUnitId: context.subUnitId, drawingId: selectedIds[0] };
  const drawing = injector.get(ISlideDrawingService).getDrawingByParam(target);
  if (!drawing || drawing.sourcePageType !== PageTypeEnum.Slide || drawing.element.type !== PageElementTypeEnum.Shape) return;
  const ids = getSlideElementEditPermissionObjectIds(drawing.sourcePageType, target.subUnitId, target.drawingId);
  if (!canEditSlideTargets(injector.get(IPermissionService), target.unitId, ids)) return;
  const { element } = drawing;
  if (isSmartArtShapeData(element.shapeData)) return { target, element, shape: element.shapeData };
}

// UpdateSlideDrawingCommand computes reversible drawing operations per property for collaboration.
function applyDesign(session: SlideSession, drawingId: string, operation: SmartArtOperation) {
  const selected = selectedDiagram(session);
  if (!selected || selected.target.drawingId !== drawingId) return false;
  const { target, element, shape } = selected;
  const smartArt = applySmartArtOperation(shape.smartArt, operation);
  return session.commands.execute(UpdateSlideDrawingCommand.id, {
    patches: [{ ...target, element: { ...element, shapeData: { ...shape, smartArt } } }],
  });
}

/** The SDK tracks the focused node and supplies its commands. Render those as workspace menu items. */
export function smartArtDesignEntry(session: SlideSession): MenuAction<Context> {
  const control: SmartArtControl | undefined = session.injector.get(ComponentManager).get("slide.shape-format.smart-art-ribbon-control");
  return {
    id: "format.smart-art", label: "SmartArt", reason: "plugin",
    blocked: ({ session }) => !selectedDiagram(session) && "selection",
    panelItems: () => [...Object.values(diagramTools), ...Object.values(nodeTools)],
    panel: control
      ? (_, close, renderEntries) => <DesignPanel control={control} session={session}
        render={props => renderEntries(designItems(props, session, close))}/>
      : undefined,
  };
}

function designItems(props: ISmartArtRibbonControlProps, session: SlideSession, close: () => void): MenuEntry<Context>[] {
  const { data } = props;
  const drawings = session.injector.get(ISlideDrawingStateService);
  const { selectedIds, smartArtTextPaneDrawingId } = drawings.getSnapshot();
  const needs = (allowed?: boolean) => () => allowed === false && "selection" as const;
  return [
    ...designGalleries<SlideSession>({
      ...props,
      onSelectColor: color => applyDesign(session, selectedIds[0], { type: SmartArtOperationTypeEnum.SetColorStyle, colorStyleId: color.id }),
      onSelectStyle: style => applyDesign(session, selectedIds[0], { type: SmartArtOperationTypeEnum.SetQuickStyle, quickStyleId: style.id }),
    }, close),
    "separator",
    { ...nodeTools.add, children: [
      { id: "format.smart-art.add.after", label: "Add shape after", blocked: needs(props.canAddAfter),
        run: () => props.onAddNode(SmartArtInsertPositionEnum.After) },
      { id: "format.smart-art.add.below", label: "Add shape below", blocked: needs(props.canAddBelow),
        run: () => props.onAddNode(SmartArtInsertPositionEnum.Below) },
      { id: "format.smart-art.add.assistant", label: "Add assistant", blocked: needs(props.canAddAssistant),
        run: () => props.onAddNode(SmartArtInsertPositionEnum.Assistant) },
    ] },
    { ...nodeTools.remove, blocked: needs(props.canDelete), run: props.onDeleteNode },
    { ...nodeTools.promote, blocked: needs(props.canPromote), run: props.onPromoteNode },
    { ...nodeTools.demote, blocked: needs(props.canDemote), run: props.onDemoteNode },
    { ...nodeTools.up, blocked: needs(props.canMoveUp),
      run: () => props.onMoveNode(SmartArtInsertPositionEnum.Before) },
    { ...nodeTools.down, blocked: needs(props.canMoveDown),
      run: () => props.onMoveNode(SmartArtInsertPositionEnum.After) },
    "separator",
    { ...nodeTools.direction,
      checked: () => data.direction === SmartArtDirectionEnum.RightToLeft, run: props.onToggleDirection },
    { ...nodeTools.text, checked: () => smartArtTextPaneDrawingId === selectedIds[0],
      run: () => drawings.toggleSmartArtTextPane(selectedIds[0]) },
    "separator",
    { ...diagramTools.reset, run: props.onReset },
    { ...diagramTools.convert, run: props.onConvertToShapes },
  ];
}
