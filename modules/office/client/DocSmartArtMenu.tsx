import type { MenuAction } from "@open-workspace/client-core/ui/menu";
import { ConvertDocSmartArtToShapesCommand, DocsShapeService, UpdateDocShapeDataCommand, UpdateDocSmartArtCommand } from "@univerjs-pro/docs-shape";
import { applySmartArtOperation, isSmartArtShapeData, parseSmartArtCategory, SmartArtOperationTypeEnum, type SmartArtOperation } from "@univerjs-pro/engine-shape";
import { IPermissionService, IUniverInstanceService, type DocumentDataModel } from "@univerjs/core";
import { canEditDocumentTargets, getDocumentDrawingSegmentId, getDocumentEntityParentPermissionObjectIds, getDocumentEntityPermissionObjectId } from "@univerjs/docs";
import { IDrawingManagerService } from "@univerjs/drawing";
import { ComponentManager, RediProvider } from "@univerjs/ui";
import { PickerPanel } from "./NativeMenu";
import { designGalleries, diagramTools } from "./SmartArtGallery";
import type { DocSession } from "./doc";
import type { EditorContext } from "./session";

const nodeTools = {
  nodes: { id: "format.smart-art.nodes", label: "Add and edit shapes" },
};

function selectedDiagram({ injector }: DocSession) {
  if (!injector.has(IDrawingManagerService) || !injector.has(DocsShapeService)) return;
  const drawings = injector.get(IDrawingManagerService).getFocusDrawings();
  if (drawings.length !== 1) return;
  const { unitId, drawingId } = drawings[0];
  const shape = injector.get(DocsShapeService).getShapeDataById(unitId, drawingId);
  if (!shape || !isSmartArtShapeData(shape)) return;
  const document = injector.get(IUniverInstanceService).getUnit<DocumentDataModel>(unitId);
  if (!document || !canEditDocumentTargets(injector.get(IPermissionService), unitId, () => {
    const segment = getDocumentDrawingSegmentId(document, drawingId);
    return [
      ...getDocumentEntityParentPermissionObjectIds(document, segment, "drawing", drawingId),
      getDocumentEntityPermissionObjectId(segment, "drawing", drawingId),
    ];
  })) return;
  return { unitId, shapeId: drawingId, shape };
}

// The shape command deep-merges objects. Clear removed effect properties explicitly,
// since undefined does not survive collaboration transport. Arrays are atomic in Univer.
function designPatch(before: object, after: object) {
  const changes: Record<string, unknown> = {};
  for (const key of new Set([...Object.keys(before), ...Object.keys(after)])) {
    const previous = Reflect.get(before, key);
    const next = Reflect.get(after, key);
    if (previous === next) continue;
    if (previous && next && typeof previous === "object" && typeof next === "object"
      && !Array.isArray(previous) && !Array.isArray(next)) {
      const nested = designPatch(previous, next);
      if (Object.keys(nested).length) changes[key] = nested;
    } else {
      changes[key] = next ?? null;
    }
  }
  return changes;
}

// The SDK's SmartArt command replaces the whole drawing. For independent color and style edits,
// let the document shape command merge only the properties the engine changed.
function applyDesign(session: DocSession, target: { unitId: string; shapeId: string }, operation: SmartArtOperation) {
  const selected = selectedDiagram(session);
  if (!selected || selected.unitId !== target.unitId || selected.shapeId !== target.shapeId) return false;
  const replace = () => session.commands.execute(UpdateDocSmartArtCommand.id, { ...target, operation });
  if (operation.type !== SmartArtOperationTypeEnum.SetColorStyle && operation.type !== SmartArtOperationTypeEnum.SetQuickStyle) return replace();
  const before = selected.shape.smartArt;
  const next = applySmartArtOperation(before, operation);
  const presentationShapes: Record<string, unknown> = {};
  for (const [id, part] of Object.entries(next.presentationShapes)) {
    const previous = before.presentationShapes[id];
    if (!previous) return replace();
    if (part === previous) continue;
    const shapeData = designPatch(previous.shapeData, part.shapeData);
    if (Object.keys(shapeData).length) presentationShapes[id] = { shapeData };
  }
  const style = operation.type === SmartArtOperationTypeEnum.SetColorStyle
    ? { colorStyleId: next.style.colorStyleId } : { quickStyleId: next.style.quickStyleId };
  return session.commands.execute(UpdateDocShapeDataCommand.id, {
    ...target, shapeData: { smartArt: { style, presentationShapes } }, oldShapeJSON: { oldShapeData: selected.shape },
  });
}

export function docSmartArtEntry(session: DocSession): MenuAction<EditorContext<DocSession>> {
  // The document plugin owns node focus, including the selection in its text pane.
  const Nodes = session.injector.get(ComponentManager).get("docs-shape-ui.smart-art.create");
  return {
    id: "format.smart-art", label: "SmartArt", reason: "plugin",
    blocked: () => !selectedDiagram(session) && "selection",
    panelItems: () => [...Object.values(diagramTools), ...Object.values(nodeTools)],
    panel: Nodes ? (_, close, render) => {
      const diagram = selectedDiagram(session);
      if (!diagram) return null;
      const { shape, ...target } = diagram;
      const apply = (operation: SmartArtOperation) => applyDesign(session, target, operation);
      return <RediProvider value={{ injector: session.injector }}><div className="office-selection-actions">
        {render(designGalleries<DocSession>({
          data: shape.smartArt,
          onSelectLayout: layout => apply({ type: SmartArtOperationTypeEnum.SetLayout, layoutId: layout.id, category: parseSmartArtCategory(layout.category) }),
          onSelectColor: color => apply({ type: SmartArtOperationTypeEnum.SetColorStyle, colorStyleId: color.id }),
          onSelectStyle: style => apply({ type: SmartArtOperationTypeEnum.SetQuickStyle, quickStyleId: style.id }),
        }, close))}
        {render([
          "separator",
          { ...nodeTools.nodes,
            panel: () => <PickerPanel padded><div className="office-diagram-nodes"><Nodes/></div></PickerPanel> },
          { ...diagramTools.reset, run: () => apply({ type: SmartArtOperationTypeEnum.Reset }) },
          { ...diagramTools.convert, run: () => session.commands.execute(ConvertDocSmartArtToShapesCommand.id, target) },
        ])}
      </div></RediProvider>;
    } : undefined,
  };
}
