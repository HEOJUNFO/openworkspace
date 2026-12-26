import type { ComponentType } from "react";
import { BorderStyleManagerService, SetBorderBasicCommand, type IBorderInfo } from "@univerjs/sheets";
import { ComponentManager, connectInjector, type ICustomComponentProps } from "@univerjs/ui";
import type { SheetSession } from "./sheet";
import { PickerPanel } from "./NativeMenu";

export function sheetBorders(session: SheetSession) {
  const { injector, commands } = session;
  const component: ComponentType<ICustomComponentProps<IBorderInfo>> | undefined =
    injector.get(ComponentManager).get("UI_PLUGIN_SHEETS_BORDER_PANEL_COMPONENT");
  if (!component || !commands.has(SetBorderBasicCommand.id) || !injector.has(BorderStyleManagerService)) return;
  const Panel = connectInjector(component, injector);
  return (close: () => void) => <PickerPanel padded>
    <Panel value={injector.get(BorderStyleManagerService).getBorderInfo()} onChange={value => {
      close();
      void commands.execute(SetBorderBasicCommand.id, { value });
    }}/>
  </PickerPanel>;
}
