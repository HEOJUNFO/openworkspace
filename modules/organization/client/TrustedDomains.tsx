import { focusAdminReview } from "@open-workspace/client-core/surface";
import { useCallback, useEffect, useId, useRef, useState } from "react";
import { useSession } from "@open-workspace/client-core/account";
import { useT } from "@open-workspace/client-core/i18n";
import { LoadingBar } from "@open-workspace/client-core/ui/LoadingBar";
import { CapabilityRefusal } from "@open-workspace/client-core/capabilities";
import { adminPrivilegeIds } from "@open-workspace/core/admin-privileges";
import { normalizeTrustedDomain, trustedDomainCapabilities, trustedDomainSettingKeys, type TrustedDomain, type TrustedDomainsView } from "@open-workspace/core/trusted-domains";
import { capability, Failure, FormDialog, Heading, useDate, useReader, useRefusal } from "./shared";

/*
 * Security › Trusted domains (BP18; ADP-040): manages the organization's allowlist of external partner domains and the
 * policy switch limiting external file sharing, guest invitations and outside messaging to that list and the
 * organization's own verified domains.
 */

interface Setting { key: string; effective: { value?: unknown; locked?: { by: string; reason: string } }; own?: { version: number } }

export default function TrustedDomains() {
  const t = useT();
  const id = useId();
  const date = useDate();
  const reader = useReader(adminPrivilegeIds.organizationTrustedDomainsManage);
  const refusal = useRefusal();
  const [setting, setSetting] = useState<Setting>();
  const [view, setView] = useState<TrustedDomainsView>();
  const workspace = useSession()?.principal?.workspace;
  const policySwitch = useRef<HTMLInputElement>(null);
  const submitting = useRef(false);
  const [checking, setChecking] = useState(false);
  const [sample, setSample] = useState("");
  const [trial, setTrial] = useState<TrustedDomainsView["trial"]>();
  const [busy, setBusy] = useState(false);
  const [adding, setAdding] = useState(false);
  const [removing, setRemoving] = useState<TrustedDomain>();
  const [failure, setFailure] = useState("");
  const [saved, setSaved] = useState("");

  const load = useCallback(async () => {
    if (!reader.administers) return;
    const [listed, domains] = await Promise.all([
      // A role may reach this page and no settings: what the list says of the policy is shown then.
      capability<Setting[]>("admin.setting.list", { scope: "organization" }).catch((error: unknown) => {
        if (error instanceof CapabilityRefusal && error.code === "forbidden") return [];
        throw error;
      }),
      capability<TrustedDomainsView>(trustedDomainCapabilities.list.id, {}),
    ]);
    const policy = listed.find((entry) => entry.key === trustedDomainSettingKeys.only);
    setSetting(policy);
    setView(domains);
    return { policy, domains };
  }, [reader.administers]);

  const refresh = useCallback(async () => {
    setFailure("");
    try {
      return await load();
    } catch (error) {
      setView(undefined);
      setSetting(undefined);
      setFailure(refusal(error));
    }
  }, [load, refusal]);

  useEffect(() => { void refresh(); }, [refresh]);

  const domain = normalizeTrustedDomain(sample);
  useEffect(() => {
    if (!domain || !checking || !view) return;
    let current = true;
    const timer = window.setTimeout(async () => {
      try {
        const read = await capability<TrustedDomainsView>(trustedDomainCapabilities.list.id, { trialDomain: domain });
        if (!current) return;
        if (read.trial?.domain !== domain || read.revision !== view.revision || read.only !== view.only) {
          setFailure(t("admin.conflict"));
          return;
        }
        setTrial(read.trial);
      } catch (error) {
        if (current) setFailure(refusal(error));
      }
    }, 250);
    return () => { current = false; window.clearTimeout(timer); };
  }, [sample, domain, checking, view, refusal, t]);

  function endTrial() {
    setTrial(undefined);
    setSample("");
    setChecking(false);
    requestAnimationFrame(() => policySwitch.current?.focus());
  }

  async function toggleOnly(only: boolean) {
    setFailure("");
    setSaved("");
    if (submitting.current || !view?.revision || !setting || !trial || trial.domain !== domain) return;
    submitting.current = true;
    setBusy(true);
    try {
      await capability("admin.setting.change", {
        key: trustedDomainSettingKeys.only,
        value: only, expectedWorkspace: workspace?.id, expectedDomains: view.revision,
        expectedVersion: setting?.own?.version ?? 0,
      });
      const current = await refresh();
      if (!current) return;
      if (current.domains.revision !== view.revision || current.domains.only !== only || current.policy?.effective.value !== only) {
        setFailure(t("admin.conflict"));
        return;
      }
      setSaved(t("organization.trustedDomains.saved"));
    } catch (error) {
      if (await refresh()) setFailure(refusal(error));
    } finally {
      // A failed submission may have changed the list or even the direction of the switch.
      endTrial();
      setBusy(false);
      submitting.current = false;
    }
  }

  if (!reader.administers) return <><Heading title={t("organization.trustedDomains.title")}/><p className="ad-message">{t("organization.notAllowed")}</p></>;

  const lock = setting?.effective.locked;
  const lockedAbove = lock && lock.by !== "organization" ? lock : undefined;
  const source = trial?.source;
  const result = (restricted: boolean) => t(`organization.trial.${restricted ? source : "open"}`);
  const only = setting ? setting.effective.value === true : view?.only === true;

  return <>
    <Heading title={t("organization.trustedDomains.title")} lead={t("organization.trustedDomains.lead")}>
      <button type="button" className="ad-button primary" disabled={checking || busy || !view} onClick={() => setAdding(true)}>{t("organization.trustedDomains.add")}</button>
    </Heading>
    <Failure text={failure}/>
    {failure && !view && <button type="button" className="ad-button" onClick={() => void refresh()}>{t("admin.review.reload")}</button>}
    {!view && !failure && <LoadingBar/>}
    {saved && !failure && <p className="ad-message" role="status">{saved}</p>}
    <section className="ad-section" aria-labelledby={`${id}-policy`}>
      <h2 ref={focusAdminReview} tabIndex={-1} id={`${id}-policy`}>{t("organization.trustedDomains.policy")}</h2>
      <div className="ad-card">
        <p className="ad-lead">{t("organization.trustedDomains.policyLead")}</p>
        <label className="og-check">
          <input ref={policySwitch} type="checkbox" role="switch" disabled={checking || busy || !view?.revision || !setting || Boolean(lockedAbove)} checked={only}
            onChange={() => { setChecking(true); setSaved(""); setFailure(""); }}/>
          <span>{t("organization.trustedDomains.only")}</span>
        </label>
        <p className="ad-hint og-trusted-hint">{t("organization.trustedDomains.onlyNote")}</p>
        {checking && view && <div className="og-domain-trial">
          <strong>{workspace?.name} · {t("organization.trial.summary", { count: view.domains.length, own: view.verified?.length ?? 0 })}</strong>
          <p>{t("organization.trial.hint")}</p>
          <label className="og-field">{t("organization.trial.domain")}
            <input type="text" autoFocus value={sample} disabled={busy} onChange={event => { setSample(event.target.value); setTrial(undefined); setFailure(""); }} placeholder={t("organization.trustedDomains.placeholder")}/>
          </label>
          {sample && !domain && <p role="alert">{t("organization.trial.invalid")}</p>}
          {domain && !trial && !failure && <LoadingBar/>}
          {domain && trial && <table className="ad-table" aria-live="polite">
            <thead><tr><th>{domain}</th><th>{t("organization.trial.before")}</th><th>{t("organization.trial.after")}</th></tr></thead>
            <tbody>{["share", "invite", "message"].map(action => <tr key={action}>
              <th>{t(`organization.trial.${action}`)}</th><td>{result(only)}</td><td>{result(!only)}</td>
            </tr>)}</tbody>
          </table>}
          <div className="ad-actions">
            <button className="ad-button" type="button" disabled={busy} onClick={endTrial}>{t("admin.cancel")}</button>
            <button className="ad-button primary" type="button" disabled={!trial || trial.domain !== domain || busy} onClick={() => void toggleOnly(!only)}>{t(only ? "organization.trial.disable" : "organization.trial.enable")}</button>
          </div>
        </div>}
        {lock && <p className="ad-hint og-trusted-hint">{t("admin.lockedBy", { layer: t(`admin.layer.${lock.by}`), reason: lock.reason })}</p>}
      </div>
    </section>
    <section className="ad-section" aria-labelledby={`${id}-list`}>
      <h2 id={`${id}-list`}>{t("organization.trustedDomains.list")}</h2>
      {view && (view.domains.length === 0 ? <div className="ad-card"><p className="ad-message">{t("organization.trustedDomains.none")}</p></div>
        : <div className="og-table-wrap"><table className="ad-table og-table" aria-label={t("organization.trustedDomains.list")}>
          <thead><tr>
            <th>{t("organization.trustedDomains.domain")}</th>
            <th>{t("organization.trustedDomains.note")}</th>
            <th>{t("organization.trustedDomains.added")}</th>
            <th><span className="og-hidden">{t("organization.actions")}</span></th>
          </tr></thead>
          <tbody>{view.domains.map((entry) => <tr key={entry.domain}>
            <td>{entry.domain}</td>
            <td>{entry.note ?? "—"}</td>
            <td>{date(entry.addedAt)}</td>
            <td className="og-row-actions">
              <button type="button" className="ad-button" disabled={checking || busy} onClick={() => setRemoving(entry)}>{t("organization.trustedDomains.remove")}</button>
            </td>
          </tr>)}</tbody>
        </table></div>)}
    </section>
    {adding && <AddTrustedDomain onClose={() => setAdding(false)} onDone={() => { setSaved(""); void refresh(); }}/>}
    {removing && <FormDialog title={t("organization.trustedDomains.removeTitle", { domain: removing.domain })} action={t("organization.trustedDomains.remove")} destructive
      onClose={() => setRemoving(undefined)} onSubmit={() => capability(trustedDomainCapabilities.remove.id, { domain: removing.domain }).then(() => { setSaved(""); return refresh(); })}>
      <p>{t("organization.trustedDomains.removeLead")}</p>
    </FormDialog>}
  </>;
}

function AddTrustedDomain({ onClose, onDone }: { onClose: () => void; onDone: () => void }) {
  const t = useT();
  const [domain, setDomain] = useState("");
  const [note, setNote] = useState("");
  return <FormDialog title={t("organization.trustedDomains.add")} action={t("organization.trustedDomains.add")} disabled={!domain.trim()} onClose={onClose}
    onSubmit={() => capability(trustedDomainCapabilities.add.id, { domain: domain.trim(), ...(note.trim() ? { note: note.trim() } : {}) }).then(onDone)}>
    <p>{t("organization.trustedDomains.addLead")}</p>
    <label className="og-field">{t("organization.trustedDomains.domain")}<input value={domain} onChange={(event) => setDomain(event.target.value)} placeholder={t("organization.trustedDomains.placeholder")} required/></label>
    <label className="og-field">{t("organization.trustedDomains.note")}<input value={note} onChange={(event) => setNote(event.target.value)} maxLength={200}/></label>
  </FormDialog>;
}
