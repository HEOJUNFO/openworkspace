import { useEffect } from "react";
import { useT } from "@open-workspace/client-core/i18n";
import { ensurePanelOpen, useAssistantAvailable } from "@open-workspace/client-core/panels";
import { Conversation } from "./Conversation";
import { SetupModelConsent } from "./SetupModelConsent";
import { createConversationStore } from "./store";
import "./copilot.css";

/** The same administrator can leave the tab and return from Admin while their run continues. */
let current: { scope: string; store: ReturnType<typeof createConversationStore> } | undefined;
export function setupStoreFor(scope: string) {
  if (current?.scope !== scope) current = { scope, store: createConversationStore("setup") };
  return current.store;
}

/** Old Admin bookmarks open the guided view of the sidebar. First run has no sidebar. */
function SetupShortcut() {
  const t = useT();
  const available = useAssistantAvailable();
  useEffect(() => {
    if (available) ensurePanelOpen("copilot");
  }, [available]);
  return <div className="ad-actions">
    <a className="ad-button" href="#/admin/copilot">{t("copilot.adminAgents.rules")}</a>
    {available && <button className="ad-button primary" type="button" onClick={() => ensurePanelOpen("copilot")}>{t("copilot.setup.help.open")}</button>}
  </div>;
}

export default function SetupHelp() {
  const t = useT();
  return <section className="setup-step cp-setup-help">
    <h1>{t("copilot.admin.copilot.setup.name")}</h1>
    <SetupModelConsent>{scope => location.hash.startsWith("#/admin/") ? <SetupShortcut/> : <Conversation setupStore={setupStoreFor(scope)}/>}</SetupModelConsent>
  </section>;
}
