import { useEffect, useState } from "react";
import { accountRoutes, type PasskeyCreation } from "@open-workspace/core/accounts";
import { setupCapabilities, setupRoutes } from "@open-workspace/core/setup";
import { LoadingBar } from "../ui/LoadingBar";
import { callCapability, CapabilityRefusal } from "../capabilities";
import { useT } from "../i18n";
import { useLanguageChange } from "../language-change";
import { AccountFailure, accountStep, createPasskey, failureText, passkeysHere } from "../own-account";
import { SignInField } from "../SignInCard";
import { saveSetupLanguage, SetupLanguage, stageSetupLanguage } from "./SetupLanguage";

/*
 * The account step (SET-010) consumes the setup link only on submission. The account and organization are
 * created through identity.setup.administrator. The administrator then adds a passkey or password and can
 * save their own language. Leaving the organization defaults unset keeps deployment policy in effect.
 */

export function Administrator({ token, begun, showLanguage, known, done, onLinkSettled }: {
  token?: string;
  begun: boolean;
  showLanguage: boolean;
  known?: { name?: string; organization?: string };
  done(workspace: string): Promise<void>;
  onLinkSettled(result: "opened" | "rejected"): void;
}) {
  const t = useT();
  const [name, setName] = useState("");
  const [email, setEmail] = useState("");
  const [organization, setOrganization] = useState("");
  const [password, setPassword] = useState("");
  const [confirm, setConfirm] = useState("");
  const [withPassword, setWithPassword] = useState(!passkeysHere());
  const [error, setError] = useState("");
  const [busy, setBusy] = useState(false);
  const change = useLanguageChange();
  const switching = change && change.state !== "failed";
  // Opened once, and only once the person goes on: a second opening is refused.
  const [opened, setOpened] = useState(begun);
  // After a reload the account's ways in say whether it was made: the page fills it in and goes on to its way in (SET-053).
  const [made, setMade] = useState(false);
  const [checked, setChecked] = useState(!begun);
  useEffect(() => {
    if (!begun) return;
    void callCapability<{ email: string; password: unknown; passkeys: unknown[] }>("identity.account.get")
      .then((ways) => {
        // The account made earlier, filled in again; while it cannot sign in its address may still be changed.
        setMade(true);
        setEmail(ways.email);
        if (known?.name) setName(known.name);
        if (known?.organization) setOrganization(known.organization);
      }, () => undefined)
      .finally(() => setChecked(true));
  }, [begun]);
  const [pendingWorkspace, setPendingWorkspace] = useState<string>();

  async function finish(workspace: string) {
    setBusy(true);
    setError("");
    try {
      await saveSetupLanguage(workspace);
      await done(workspace);
    } catch {
      // Access is already set up. Retry only the personal save, never the credentials.
      setError("workspace.setup.personal.saveFailed");
    } finally {
      setBusy(false);
    }
  }

  async function submit() {
    if (busy || switching) return;
    setError("");
    if (!name.trim()) return setError("workspace.account.enterName");
    if (!/^[^\s@]+@[^\s@]+\.[^\s@]+$/.test(email.trim())) return setError("workspace.setup.administrator.enterEmail");
    if (!organization.trim()) return setError("workspace.setup.administrator.enterOrganization");
    if (withPassword && password !== confirm) return setError("workspace.account.passwordsDiffer");
    setBusy(true);
    try {
      if (!opened) {
        if (!token) return setError("workspace.setup.resumeLead");
        try {
          await accountStep(setupRoutes.begin, { token });
        } catch (beginError) {
          // Keep the link for a retry after a network failure or rate limit.
          if (beginError instanceof AccountFailure && beginError.reason === "used") return onLinkSettled("rejected");
          throw beginError;
        }
        onLinkSettled("opened");
        setOpened(true);
      }
      // Done again while the account has no way in: the same address, or another one given here.
      const created = await callCapability<{ organization: { id: string } }>(setupCapabilities.administrator.id, {
        name: name.trim(), email: email.trim(), organization: organization.trim(),
      });
      setMade(true);
      // The way in is added as a signed-in person adds one: no secret is a capability's input.
      if (withPassword) await accountStep(accountRoutes.setPassword, { password }, "PUT");
      else {
        const options = await accountStep<PasskeyCreation>(accountRoutes.passkeyCreation, {});
        await accountStep(accountRoutes.passkeys, { name: t("workspace.account.firstPasskey"), credential: await createPasskey(options) });
      }
      setPassword("");
      setConfirm("");
      setPendingWorkspace(created.organization.id);
      await finish(created.organization.id);
    } catch (failure) {
      setError(failure instanceof CapabilityRefusal ? failure.message : failureText(failure));
      // A passkey the browser did not make leaves the account without a way in: a password is the other way.
      if (!withPassword && failure instanceof DOMException) setWithPassword(true);
    } finally {
      setBusy(false);
    }
  }

  if (!checked) return <LoadingBar label={t("workspace.setup.opening")}/>;
  if (pendingWorkspace) return <section className="setup-step">
    {busy ? <LoadingBar label={t("workspace.setup.opening")}/> : <>
      <p className="setup-error" role="alert">{t(error)}</p>
      <div className="setup-actions">
        <button type="button" onClick={() => { stageSetupLanguage(); void done(pendingWorkspace); }}>{t("workspace.setup.later")}</button>
        <button type="button" className="primary" onClick={() => void finish(pendingWorkspace)}>{t("workspace.retrySave")}</button>
      </div>
    </>}
  </section>;
  return <form className="setup-step" noValidate onSubmit={(event) => { event.preventDefault(); void submit(); }}>
    {showLanguage && <SetupLanguage disabled={busy}/>}
    <h1>{t("workspace.setup.administrator.title")}</h1>
    <p className="setup-lead">{made ? t("workspace.setup.administrator.wayIn", { email }) : t("workspace.setup.administrator.lead")}</p>
    {error && <p className="setup-error" role="alert">{t(error)}</p>}
    <SignInField label={t("workspace.account.yourName")} autoComplete="name" autoFocus value={name} onChange={setName}/>
    <SignInField label={t("workspace.setup.administrator.email")} type="email" inputMode="email" autoComplete="email" value={email} onChange={setEmail}/>
    {withPassword ? <>
      <SignInField label={t("workspace.account.createPassword")} type="password" autoComplete="new-password" value={password} onChange={setPassword}
        hint={t("workspace.account.passwordHint")} passwordToggle={{ show: t("workspace.account.showPassword"), hide: t("workspace.account.hidePassword") }}/>
      <SignInField label={t("workspace.account.confirmPassword")} type="password" autoComplete="new-password" value={confirm} onChange={setConfirm}
        passwordToggle={{ show: t("workspace.account.showConfirmation"), hide: t("workspace.account.hideConfirmation") }}/>
    </> : <p>{t("workspace.account.passkeyLead")}</p>}
    {passkeysHere() && <button type="button" className="setup-text" onClick={() => { setError(""); setWithPassword(!withPassword); }}>
      {withPassword ? t("workspace.account.usePasskeyInstead") : t("workspace.account.usePasswordInstead")}
    </button>}
    <SignInField label={t("workspace.setup.administrator.organization")} autoComplete="organization" value={organization} onChange={setOrganization}/>
    <div className="setup-actions">
      <button type="submit" className="primary" disabled={busy || switching}>{withPassword ? t("workspace.account.createAccount") : t("workspace.account.createPasskey")}</button>
    </div>
  </form>;
}
