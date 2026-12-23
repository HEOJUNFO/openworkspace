import { useBrand } from "./brand";
import { useState } from "react";
import type { Session } from "@open-workspace/core/api";
import { signOut } from "./account";
import { Avatar } from "./AccountMenu";
import { desktopAddress, DesktopRefused, rememberDesktop } from "./desktop";
import { useT } from "./i18n";
import { WorkspaceMark } from "./shell";
import { UserText } from "./text";
import { CircleAlert, Monitor, ShieldCheck } from "./ui/icons";

/*
 * Where a person answers a computer that asks to be connected (DT1; apps/desktop/DESIGN.md, "Handing the session
 * over"), built as the consent page for apps is. The desktop client opens it in the browser with where it listens on
 * this computer, its state and the challenge of its secret. It says what connecting means, since the client is then
 * the person themselves, and names the account, the organization and the computer, whose name is only what the
 * address says. Connect sends the browser back to the client on this computer, which returns here with how it ended.
 */

const base64url = /^[A-Za-z0-9_-]+$/;
function asked(query: URLSearchParams) {
  const port = Number(query.get("port")), state = query.get("state") ?? "", challenge = query.get("challenge") ?? "";
  if (!Number.isInteger(port) || port < 1024 || port > 65535) return undefined;
  if (!base64url.test(state) || state.length < 16 || state.length > 128 || !base64url.test(challenge) || challenge.length !== 43) return undefined;
  return { port, state, challenge };
}

export default function ConnectDesktop({ route, who }: { route: string; who: Session }) {
  const t = useT();
  const product = useBrand()?.productName ?? t("workspace.brand.name");
  const query = new URLSearchParams(route.split("?")[1] ?? "");
  const desktop = asked(query);
  const ended = query.get("ended");
  const device = (query.get("device") ?? "").trim().slice(0, 64);
  const user = who.principal!.user;
  const organization = who.principal!.workspace;
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string>();

  async function answer(approve: boolean) {
    if (!desktop) return;
    setBusy(true);
    setError(undefined);
    try {
      const address = await desktopAddress(who, { approve, desktop });
      if (approve) rememberDesktop();
      window.location.assign(address);
    } catch (failure) {
      setError(failure instanceof DesktopRefused ? failure.text : "workspace.desktop.failed");
      setBusy(false);
    }
  }

  const heading = ended === "connected" ? "workspace.desktop.connected" : ended ? "workspace.desktop.notConnected" : "workspace.desktop.connectTitle";
  const problem = ended ? undefined : !desktop ? "workspace.desktop.incomplete" : !organization ? "workspace.desktop.noOrganization" : error;
  const account = user.email ?? user.name;
  return <main className="sign-in">
    <div className="sign-in-card consent">
      <div>
        <WorkspaceMark size={48}/>
        <h1>{t(heading)}</h1>
        <p>{t(ended ? "workspace.desktop.backToApp" : "workspace.desktop.connectLead", { product })}</p>
        <p className="sign-in-person" aria-label={t("workspace.consentAccount", { account })}><Avatar user={user} size={24}/>{account}</p>
        {!ended && <button type="button" className="consent-other" disabled={busy} onClick={() => void signOut()}>{t("workspace.consentUseAnotherAccount")}</button>}
      </div>
      {!ended && <div className="sign-in-ways">
        {problem && <p className="sign-in-error" role="alert"><CircleAlert size={16}/>{t(problem)}</p>}
        {desktop && organization && <>
          <div className="consent-organization">
            <label htmlFor="desktop-organization">{t("workspace.consentOrganization")}</label>
            <output id="desktop-organization"><UserText>{organization.name}</UserText></output>
          </div>
          {device && <div className="consent-organization">
            <label htmlFor="desktop-device">{t("workspace.desktop.computer")}</label>
            <output id="desktop-device"><UserText>{device}</UserText></output>
          </div>}
          <ul className="consent-scopes">
            <li><ShieldCheck size={20}/>{t("workspace.desktop.asYou")}</li>
            <li><Monitor size={20}/>{t("workspace.desktop.asLong")}</li>
          </ul>
          <p className="consent-note">{t("workspace.desktop.onlyYours")}</p>
          <div className="consent-actions">
            <button type="button" className="secondary" disabled={busy} onClick={() => void answer(false)}>{t("workspace.cancel")}</button>
            <button type="button" className="primary" disabled={busy} onClick={() => void answer(true)}>{t("workspace.desktop.connect")}</button>
          </div>
        </>}
      </div>}
    </div>
  </main>;
}
