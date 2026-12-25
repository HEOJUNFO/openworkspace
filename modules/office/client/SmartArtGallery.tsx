import { translate } from "@open-workspace/client-core/i18n";
import type { MenuAction } from "@open-workspace/client-core/ui/menu";
import type { Injector } from "@univerjs/core";
import { MessageType } from "@univerjs/design";
import { connectInjector, IMessageService } from "@univerjs/ui";
import { SmartArtColorGallery, SmartArtLayoutGallery, SmartArtQuickStyleGallery, type ISmartArtRibbonControlProps, type SMART_ART_LAYOUT_GALLERY_CATALOG } from "@univerjs-pro/shape-editor-ui";
import { PickerPanel } from "./NativeMenu";
import type { EditorContext, EditorSession } from "./session";

type Layout = (typeof SMART_ART_LAYOUT_GALLERY_CATALOG)[number];

/** A layout can appear in several categories. Keep the gallery's choice when creating the editable shape. */
export function smartArtEntry<S extends EditorSession & { injector: Injector }>(
  session: S, command: string, parameters: (layout: Layout, current: S) => object | undefined,
): MenuAction<EditorContext<S>> {
  const Gallery = connectInjector(SmartArtLayoutGallery, session.injector);
  return {
    id: "insert.diagram", label: "SmartArt", reason: "plugin",
    panel: session.commands.has(command)
      ? ({ session: current, locale }, close) => <PickerPanel><Gallery onSelect={async (layout) => {
        close();
        current.prepareSave?.();
        const params = parameters(layout, current);
        if (!params || !await current.commands.execute(command, params)) {
          current.injector.get(IMessageService).show({
            type: MessageType.Warning, content: translate("workspace.thisActionIsUnavailableForThe", locale),
          });
        }
      }}/></PickerPanel>
      : undefined,
  };
}

export const diagramTools = {
  layout: { id: "format.smart-art.layout", label: "Layout" },
  colors: { id: "format.smart-art.colors", label: "Change colors" },
  styles: { id: "format.smart-art.styles", label: "SmartArt styles" },
  reset: { id: "format.smart-art.reset", label: "Reset graphic" },
  convert: { id: "format.smart-art.convert", label: "Convert to shapes" },
};

type Design = Pick<ISmartArtRibbonControlProps, "data" | "onSelectLayout" | "onSelectColor" | "onSelectStyle">;

export function designGalleries<S extends EditorSession>(props: Design, close: () => void): MenuAction<EditorContext<S>>[] {
  const { data } = props;
  return [
    {
      ...diagramTools.layout,
      panel: () => <PickerPanel><SmartArtLayoutGallery selectedLayoutId={data.layout.id} selectedCategory={data.layout.category}
        onSelect={layout => { close(); props.onSelectLayout(layout); }}/></PickerPanel>,
    },
    {
      ...diagramTools.colors,
      panel: () => <PickerPanel><SmartArtColorGallery selectedColorStyleId={data.style.colorStyleId}
        onSelect={color => { close(); props.onSelectColor(color); }}/></PickerPanel>,
    },
    {
      ...diagramTools.styles,
      panel: () => <PickerPanel><SmartArtQuickStyleGallery selectedStyleId={data.style.quickStyleId}
        onSelect={style => { close(); props.onSelectStyle(style); }}/></PickerPanel>,
    },
  ];
}
