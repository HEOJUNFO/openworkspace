import ReactDOM from "react-dom/client";
import "@open-workspace/client-core/base.css";
import { bootInterfacePack } from "@open-workspace/client-core/boot";
import { loadSkinPart } from "@open-workspace/client-core/interface";
import { publicPageFor } from "@open-workspace/client-core/apps";
import { loadLocale, registerSetupCatalogs } from "@open-workspace/client-core/i18n";
import { loadWorkspaceLocalization } from "@open-workspace/client-core/localization";
import { Workspace } from "@open-workspace/client-core/workspace";
// The apps install themselves before the first page asks which ones there are.
import "./apps";
import { installedInterfaces } from "./interfaces";

// O(1) lazy interface pack boot: only the active pack's frames, tokens, skins, and fonts download (U8, AC10).
const guestAddress = () => Boolean(publicPageFor(location.hash.slice(1)));
const publicOnEntry = guestAddress();
const setupAddress = () => /^#\/setup(?:[/?]|$)/.test(location.hash);
const setupOnEntry = setupAddress();
if (setupOnEntry) {
  const files = import.meta.glob<string>("./setup-*.json", { eager: true, query: "?url&no-inline", import: "default" });
  registerSetupCatalogs(tag => files[`./setup-${tag}.json`]);
}
void Promise.allSettled([
  bootInterfacePack(installedInterfaces).then(() => loadSkinPart("panels")),
  loadLocale(),
  ...(publicOnEntry ? [] : [loadWorkspaceLocalization()]),
]).then(() => {
  // Back or Forward may have crossed the workspace boundary while localization was in flight.
  if (guestAddress() !== publicOnEntry || setupAddress() !== setupOnEntry) { location.reload(); return; }
  ReactDOM.createRoot(document.getElementById("root")!).render(<Workspace/>);
});
