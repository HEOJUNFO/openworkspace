import { translate } from "@open-workspace/client-core/i18n";
import type { MenuAction } from "@open-workspace/client-core/ui/menu";
import type { Injector } from "@univerjs/core";
import { MessageType } from "@univerjs/design";
import { connectInjector, IMessageService } from "@univerjs/ui";
import { SmartArtLayoutGallery, type SMART_ART_LAYOUT_GALLERY_CATALOG } from "@univerjs-pro/shape-editor-ui";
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
