import type { Session } from "@open-workspace/core/api";
import { desktopRoutes, type DesktopCodeRequest, type DesktopRefusal } from "@open-workspace/core/desktop";

/*
 * The page's half of the desktop client's way in (DT1; apps/desktop/DESIGN.md): it asks for a one-time code for the
 * person who is signed in, and gets the address that hands it over. The server builds that address.
 */

const CONNECTED = "ow.desktop.connected";
/** Whether a desktop client was connected from this browser: only then is there one to open a place in. */
export function desktopConnected() {
  try { return localStorage.getItem(CONNECTED) === "yes"; } catch { return false; }
}
export function rememberDesktop() {
  try { localStorage.setItem(CONNECTED, "yes"); } catch { /* without storage the menu leaves the entry out */ }
}

const refusals: Record<DesktopRefusal, string> = {
  code: "workspace.desktop.tooMany", off: "workspace.desktop.off", encryption: "workspace.desktop.encryption",
  address: "workspace.desktop.failed", session: "workspace.desktop.changed",
};
/** Why the server handed out no code, as the message to show. */
export class DesktopRefused extends Error {
  readonly text: string;
  constructor(text: string) { super(text); this.text = text; }
}

export async function desktopAddress(who: Session, request: Pick<DesktopCodeRequest, "approve" | "desktop" | "open">): Promise<string> {
  const person = who.principal?.user.id, workspace = who.principal?.workspace?.id;
  if (!person || !workspace) throw new DesktopRefused("workspace.desktop.changed");
  const body: DesktopCodeRequest = { account: person, workspace, ...request };
  const response = await fetch(window.location.origin + desktopRoutes.code, {
    method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify(body),
  }).catch(() => undefined);
  const answer = await response?.json().catch(() => undefined) as { address?: string; reason?: DesktopRefusal } | undefined;
  if (!response?.ok || !answer?.address) throw new DesktopRefused(answer?.reason && refusals[answer.reason] || "workspace.desktop.failed");
  return answer.address;
}
