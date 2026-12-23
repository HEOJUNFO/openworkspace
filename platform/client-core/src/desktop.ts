import type { Session } from "@open-workspace/core/api";
import { desktopManifest, desktopRoutes, type DesktopArch, type DesktopCodeRequest, type DesktopPackage, type DesktopRefusal, type DesktopRelease, type DesktopSystem } from "@open-workspace/core/desktop";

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

/** The packages of the client this workspace gives out, or none (DT9). */
export async function desktopPackages(): Promise<DesktopPackage[]> {
  const answer = await fetch(window.location.origin + desktopRoutes.release).catch(() => undefined);
  if (!answer?.ok) return [];
  const release = await answer.json().catch(() => undefined) as DesktopRelease | undefined;
  return release && desktopManifest(release.manifest)?.packages || [];
}

/** The computer the page is on. A browser that does not say which chip it has is left at the one new computers have. */
export async function thisComputer(): Promise<{ system?: DesktopSystem; arch: DesktopArch }> {
  const agent = navigator.userAgent;
  const system = /Android|iPhone|iPad/.test(agent) ? undefined : /Mac/.test(agent) ? "macos" : /Windows/.test(agent) ? "windows" : /Linux/.test(agent) ? "linux" : undefined;
  const data = (navigator as { userAgentData?: { getHighEntropyValues(hints: string[]): Promise<{ architecture?: string }> } }).userAgentData;
  const told = await data?.getHighEntropyValues(["architecture"]).then((values) => values.architecture, () => undefined);
  return { system, arch: told === "arm" ? "aarch64" : told === "x86" ? "x86_64" : system === "macos" ? "aarch64" : "x86_64" };
}
