import type { MenuAction } from "@open-workspace/client-core/ui/menu";
import { ConvertDocSmartArtToShapesCommand, DocsShapeService, UpdateDocSmartArtCommand } from "@univerjs-pro/docs-shape";
import { isSmartArtShapeData, parseSmartArtCategory, SmartArtOperationTypeEnum, type SmartArtOperation } from "@univerjs-pro/engine-shape";
import { IDrawingManagerService } from "@univerjs/drawing";
import { ComponentManager, connectInjector } from "@univerjs/ui";
import { PanelHost, PickerPanel } from "./NativeMenu";
import { designGalleries } from "./SmartArtGallery";
import type { DocSession } from "./doc";
import type { EditorContext } from "./session";

function selectedDiagram({ injector }: DocSession) {
  if (!injector.has(IDrawingManagerService) || !injector.has(DocsShapeService)) return;
  const drawings = injector.get(IDrawingManagerService).getFocusDrawings();
  if (drawings.length !== 1) return;
  const { unitId, drawingId } = drawings[0];
  const shape = injector.get(DocsShapeService).getShapeDataById(unitId, drawingId);
  if (shape && isSmartArtShapeData(shape)) return { unitId, shapeId: drawingId, data: shape.smartArt };
}

export function docSmartArtEntry(session: DocSession): MenuAction<EditorContext<DocSession>> {
  // The document plugin owns node focus, including the selection in its text pane.
  const Nodes = session.injector.get(ComponentManager).get("docs-shape-ui.smart-art.create");
  const Host = connectInjector(PanelHost, session.injector);
  return {
    id: "format.smart-art", label: "SmartArt", reason: "plugin",
    blocked: () => !selectedDiagram(session) && "selection",
    panel: Nodes ? (_, close, render) => {
      const diagram = selectedDiagram(session);
      if (!diagram) return null;
      const { data, ...target } = diagram;
      const apply = (operation: SmartArtOperation) => session.commands.execute(UpdateDocSmartArtCommand.id, { ...target, operation });
      return <Host><div className="office-selection-actions">
        {render(designGalleries<DocSession>({
          data,
          onSelectLayout: layout => apply({ type: SmartArtOperationTypeEnum.SetLayout, layoutId: layout.id, category: parseSmartArtCategory(layout.category) }),
          onSelectColor: color => apply({ type: SmartArtOperationTypeEnum.SetColorStyle, colorStyleId: color.id }),
          onSelectStyle: style => apply({ type: SmartArtOperationTypeEnum.SetQuickStyle, quickStyleId: style.id }),
        }, close))}
        {render([
          "separator",
          { id: "format.smart-art.nodes", label: "Add and edit shapes",
            panel: () => <PickerPanel padded><div className="office-diagram-nodes"><Nodes/></div></PickerPanel> },
          { id: "format.smart-art.reset", label: "Reset graphic", run: () => apply({ type: SmartArtOperationTypeEnum.Reset }) },
          { id: "format.smart-art.convert", label: "Convert to shapes", run: () => session.commands.execute(ConvertDocSmartArtToShapesCommand.id, target) },
        ])}
      </div></Host>;
    } : undefined,
  };
}
