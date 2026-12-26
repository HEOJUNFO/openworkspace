import type { AppManifest } from "@open-workspace/client-core/apps";
import { lazy } from "react";
import { currentSession, sessionScope, subscribeSession } from "@open-workspace/client-core/account";
import { registerMessages } from "@open-workspace/client-core/i18n";
import { ChartColumn, LayoutTemplate } from "@open-workspace/client-core/ui/icons";

registerMessages("workbench", { "en-US": () => import("./messages"), "zh-CN": () => import("./messages.zh-CN") },
  locale => import(`./locales/${locale}.ts`));

/** The picture under a person's desk is kept on the device for them alone: it goes when they sign out, or someone else or another organization is here. */
function dropPictureOfOthers() {
  const session = currentSession();
  if (!session) return;
  let kept: string | null = null;
  try { kept = localStorage.getItem("open-workspace.workbench.picture"); } catch { /* Storage is off. */ }
  if (kept !== null && kept !== sessionScope(session)) void import("./desk/own-store").then(({ dropPicture }) => dropPicture()).catch(() => {});
}
subscribeSession(dropPictureOfOthers);
dropPictureOfOthers();

/**
 * Workbench: See your tasks, approvals, upcoming events and recent work across the workspace.
 */
export const workbench: AppManifest = {
  id: "workbench",
  name: "Workbench",
  color: "#1a73e8",
  icon: LayoutTemplate,
  launcherGroup: "footer",
  startPage: true,
  Page: lazy(() => import("./Workbench")),
  widgets: {
    "workbench.rhythm": { View: lazy(() => import("./desk/RhythmWidget")), icon: ChartColumn },
  },
};
