import { focusAdminReview } from "@open-workspace/client-core/surface";
import { hasWorkspaceAccounts, useSession } from "@open-workspace/client-core/account";
import { displayDate } from "@open-workspace/client-core/model";
import { useCallback, useEffect, useId, useRef, useState } from "react";
import { callCapability, CapabilityRefusal } from "@open-workspace/client-core/capabilities";
import { useLocale, useT } from "@open-workspace/client-core/i18n";
import { LoadingBar } from "@open-workspace/client-core/ui/LoadingBar";
import { errorText } from "@open-workspace/client-core/shell";
import { transportCapabilities, transportSettingKeys, type TransportPosture } from "@open-workspace/core/transport";
import "./apps.css";

/*
 * Security › Encrypted connections (BP18; ADP-030): lets an organization's administrators require TLS on every sign-in
 * and API call, and shows the current request's transport status alongside the deployment's trusted reverse proxy
 * addresses (WORKSPACE_TRUSTED_PROXIES).
 */

interface Setting { key: string; effective: { value?: unknown; locked?: { by: string; reason: string } }; own?: { version: number } }

export default function EncryptedConnections() {
  const t = useT();
  const locale = useLocale();
  const id = useId();
  const who = useSession();
  const accounts = hasWorkspaceAccounts(who);
  const workspace = who?.principal?.workspace;
  const [checkedAt, setCheckedAt] = useState<number>();
  const generation = useRef(0);
  const [checking, setChecking] = useState(false);
  const [saving, setSaving] = useState(false);
  const busy = checking || saving;
  const [confirm, setConfirm] = useState(false);
  const [snapshot, setSnapshot] = useState<{ setting?: Setting; posture: TransportPosture }>();
  const setting = snapshot?.setting;
  const posture = snapshot?.posture;
  const [failure, setFailure] = useState("");
  const [saved, setSaved] = useState("");

  const load = useCallback(async () => {
    const [listed, current] = await Promise.all([
      // A role may reach this page and no settings: what the posture says of the policy is shown then.
      callCapability<Setting[]>("admin.setting.list", { scope: "organization" }).catch((error: unknown) => {
        if (error instanceof CapabilityRefusal && error.code === "forbidden") return [];
        throw error;
      }),
      callCapability<TransportPosture>(transportCapabilities.get.id, {}),
    ]);
    const policy = listed.find((entry) => entry.key === transportSettingKeys.requireEncrypted);
    // The diagnostic and the policy are separate reads. Never approve an inconsistent pair.
    if (policy && policy.effective.value !== current.required) throw new Error("identity.transport.recheck");
    return { setting: policy, posture: current };
  }, []);
  const verify = useCallback(async () => {
    const request = ++generation.current;
    setSaved("");
    setCheckedAt(undefined);
    setConfirm(false);
    setChecking(true);
    setFailure("");
    try {
      const next = await load();
      if (request !== generation.current) return;
      setSnapshot(next);
      setCheckedAt(Date.now());
    } catch (error) {
      if (request !== generation.current) return;
      setSnapshot(undefined);
      setFailure(errorText(error));
    } finally {
      if (request === generation.current) setChecking(false);
    }
  }, [load]);
  useEffect(() => {
    if (!accounts) return;
    void verify();
    let stale = false;
    const invalidate = () => {
      stale = true;
      generation.current++;
      setConfirm(false);
      setCheckedAt(undefined);
      setChecking(false);
    };
    const recheck = () => {
      if (!stale) return;
      stale = false;
      void verify();
    };
    window.addEventListener("blur", invalidate);
    window.addEventListener("focus", recheck);
    return () => {
      generation.current++;
      window.removeEventListener("blur", invalidate);
      window.removeEventListener("focus", recheck);
    };
  }, [verify, accounts]);

  async function toggle(required: boolean) {
    setFailure("");
    setSaved("");
    if (busy || !checkedAt || !setting) return;
    setCheckedAt(undefined);
    setSaving(true);
    setConfirm(false);
    try {
      await callCapability("admin.setting.change", {
        key: transportSettingKeys.requireEncrypted,
        value: required, expectedWorkspace: workspace?.id,
        expectedVersion: setting?.own?.version ?? 0,
      });
      setSnapshot(undefined);
      const request = ++generation.current;
      const read = await load();
      if (request !== generation.current) return;
      setSnapshot(read);
      if (read.posture.required === required && read.setting?.effective.value === required) {
        setSaved(t("identity.transport.saved"));
      } else {
        setFailure(t("identity.transport.recheck"));
      }
    } catch (error) {
      setFailure(error instanceof CapabilityRefusal ? errorText(error) : t("identity.transport.recheck"));
    } finally { setSaving(false); }
  }

  if (!accounts) return <><h1>{t("identity.transport.title")}</h1><p className="ad-lead">{t("identity.transport.solo")}</p></>;
  const browserSecure = location.protocol === "https:";
  const verified = browserSecure && posture?.currentRequest.encrypted;
  const lock = setting?.effective.locked;
  const lockedAbove = lock && lock.by !== "organization" ? lock : undefined;
  const required = setting ? setting.effective.value === true : posture?.required === true;

  return <>
    <h1>{t("identity.transport.title")}</h1>
    <p className="ad-lead">{workspace?.name} · {t("identity.transport.browser", { protocol: location.protocol.slice(0, -1).toUpperCase() })}</p>
    <button type="button" className="ad-button" disabled={busy} onClick={() => void verify()}>{t("identity.transport.verify")}</button>
    {checkedAt && <p className="ad-hint">{displayDate(checkedAt, locale, { dateStyle: "medium", timeStyle: "long" })} · {t(verified ? "identity.transport.verified" : "identity.transport.blocked")}</p>}
    {!posture && busy && <LoadingBar/>}
    {failure && <p className="ad-error" role="alert">{t(failure)}</p>}
    {saved && !failure && <p className="ad-message" role="status">{saved}</p>}
    <section className="ad-section" aria-labelledby={`${id}-policy`}>
      <h2 ref={focusAdminReview} tabIndex={-1} id={`${id}-policy`}>{t("identity.transport.policy")}</h2>
      <p className="ad-lead">{t("identity.transport.policyLead")}</p>
      <div className="id-form">
        {posture && <label className="id-check">
          <input type="checkbox" role="switch" disabled={busy || !checkedAt || !setting || Boolean(lockedAbove) || (!required && !verified)} checked={required}
            onChange={() => setConfirm(true)}/>
          <span>{t("identity.transport.require")}<small>{t("identity.transport.requireNote")}</small></span>
        </label>}
        {lock && <p className="id-note">{t("admin.lockedBy", { layer: t(`admin.layer.${lock.by}`), reason: lock.reason })}</p>}
        {(failure || (posture && !verified)) && <p className="id-note" role="note">{t("identity.transport.reconnect")}
          {who?.principal?.scopes.includes("admin") && <a className="ad-button" href="#/admin/p/console.https">{t("identity.transport.certificates")}</a>}
        </p>}
        {confirm && <div className="ad-actions">
          <button type="button" className="ad-button" onClick={() => setConfirm(false)}>{t("admin.cancel")}</button>
          <button type="button" className="ad-button primary" onClick={() => void toggle(!required)}>{t(required ? "identity.transport.disable" : "identity.transport.enable")}</button>
        </div>}
      </div>
    </section>
    <section className="ad-section" aria-labelledby={`${id}-posture`}>
      <h2 id={`${id}-posture`}>{t("identity.transport.posture")}</h2>
      <p className="ad-lead">{t("identity.transport.postureLead")}</p>
      {posture && <table className="ad-table" aria-label={t("identity.transport.posture")}>
        <tbody>
          <tr>
            <th>{t("identity.transport.current")}</th>
            <td>{t(`identity.transport.via.${posture.currentRequest.via}`)}</td>
          </tr>
          <tr>
            <th>{t("identity.transport.proxies")}</th>
            <td>{posture.trustedProxies.length ? <code>{posture.trustedProxies.join(", ")}</code> : t("identity.transport.noProxies")}</td>
          </tr>
        </tbody>
      </table>}
    </section>
  </>;
}
