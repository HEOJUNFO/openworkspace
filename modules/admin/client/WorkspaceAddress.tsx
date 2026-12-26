import { useEffect, useState, type FormEvent } from "react";
import type { WorkspaceAddressStatus as Address } from "@open-workspace/core/api";
import { callCapability } from "@open-workspace/client-core/capabilities";
import { useT } from "@open-workspace/client-core/i18n";
import { routes } from "@open-workspace/client-core/server";
import { errorText } from "@open-workspace/client-core/shell";
import { Button } from "@open-workspace/client-core/ui/Button";
import { Checkbox } from "@open-workspace/client-core/ui/Checkbox";
import { ChevronDown, ExternalLink, Globe } from "@open-workspace/client-core/ui/icons";
import { LoadingBar } from "@open-workspace/client-core/ui/LoadingBar";
import { SelectControl } from "@open-workspace/client-core/ui/Select";

const entries = (value: string) => value.split(/[,\n]/).map(item => item.trim()).filter(Boolean);

export function WorkspaceAddress() {
  const t = useT();
  const [state, setState] = useState<Address>();
  const [mode, setMode] = useState<Address["mode"]>("auto");
  const [address, setAddress] = useState("");
  const [aliases, setAliases] = useState("");
  const [proxies, setProxies] = useState("");
  const [busy, setBusy] = useState(false);
  const [problem, setProblem] = useState("");
  const [saved, setSaved] = useState(false);
  const [attempt, retry] = useState(0);
  const changed = state && (mode !== state.mode || address.trim() !== (state.origin ?? "") ||
    entries(aliases).join("\n") !== state.aliases.join("\n") || entries(proxies).join("\n") !== state.trustedProxies.join("\n"));
  function adopt(next: Address) {
    setState(next);
    setMode(next.mode);
    setAddress(next.origin ?? "");
    setAliases(next.aliases.join("\n"));
    setProxies(next.trustedProxies.join("\n"));
  }
  useEffect(() => {
    let active = true;
    void callCapability<Address>("workspace.address.get", {}).then(
      next => { if (active) adopt(next); },
      error => { if (active) setProblem(errorText(error)); });
    return () => { active = false; };
  }, [attempt]);
  async function save(event: FormEvent) {
    event.preventDefault();
    if (!state || busy || !changed) return;
    setBusy(true);
    setProblem("");
    setSaved(false);
    try {
      const next = await callCapability<Address>("workspace.address.configure", {
        version: state.version, mode, ...(address.trim() ? { origin: address.trim() } : {}),
        aliases: entries(aliases), trustedProxies: entries(proxies),
      });
      adopt(next);
      setSaved(true);
    } catch (error) { setProblem(errorText(error)); }
    finally { setBusy(false); }
  }
  return <section className="ad-address" aria-labelledby="address-title">
    <div className="ad-address-heading">
      <h2 id="address-title">{t("admin.address.title")}</h2>
      <p>{t("admin.address.hint")}</p>
    </div>
    {!state && !problem && <LoadingBar label={t("admin.loading")}/>}
    {!state && problem && <div><p className="ad-error" role="alert">{problem}</p>
      <Button onClick={() => { setProblem(""); retry(attempt + 1); }}>{t("admin.address.retry")}</Button></div>}
    {state && <>
      <div className="ad-address-active">
        <Globe size={24} aria-hidden/>
        <div>
          <span>{t("admin.address.current")} · {t(`admin.address.source.${state.source}`)}</span>
          <bdi dir="ltr">{state.active}</bdi>
        </div>
        <Button variant="outlined" icon={ExternalLink} href={state.active + routes.live} target="_blank" rel="noopener noreferrer"
          title={t("admin.address.checkHint")}>{t("admin.address.check")}</Button>
      </div>
      <form onSubmit={save} onChange={() => { setSaved(false); setProblem(""); }} aria-busy={busy}>
        <fieldset aria-label={t("admin.address.selection")} disabled={busy}>
          {state.locked ? <p className="ad-hint">{t("admin.address.locked")}</p> : <div className="ad-address-row">
            <label className="ad-field">{t("admin.address.mode")}
              <SelectControl className="ad-input" value={mode} onChange={e => {
                const manual = e.target.value === "manual";
                setMode(manual ? "manual" : "auto");
                setAddress(e.target.value === state.mode ? state.origin ?? "" : manual ? state.active : "");
              }}>
                <option value="auto">{t("admin.address.auto")}</option>
                <option value="manual">{t("admin.address.manual")}</option>
              </SelectControl>
            </label>
            {mode === "manual" ? <label className="ad-field">{t("admin.address.primary")}
              <input className="ad-input" type="url" dir="ltr" spellCheck={false} required value={address} onChange={e => setAddress(e.target.value)}/>
            </label> : <div className="ad-address-choice">
              <label><Checkbox checked={Boolean(address)} onChange={e => setAddress(e.target.checked ? location.origin : "")}/>
                <span>{t("admin.address.confirm", { address: address || location.origin })}</span></label>
              {address && address !== location.origin && <Button onClick={() => { setAddress(location.origin); setSaved(false); }}>
                {t("admin.address.useCurrent", { address: location.origin })}</Button>}
            </div>}
          </div>}
          <details className="ad-address-options">
            <summary>{t("admin.address.advanced")}<ChevronDown size={20} aria-hidden/></summary>
            <p className="ad-hint">{t("admin.address.advancedHint")}</p>
            <div className="ad-address-row">
              <label className="ad-field">{t("admin.address.aliases")}
                <textarea className="ad-input" rows={3} dir="ltr" spellCheck={false} value={aliases} disabled={state.aliasesManaged} onChange={e => setAliases(e.target.value)}/>
              </label>
              <label className="ad-field">{t("admin.address.proxies")}
                <textarea className="ad-input" rows={3} dir="ltr" spellCheck={false} value={proxies} disabled={state.proxiesManaged} onChange={e => setProxies(e.target.value)}/>
              </label>
            </div>
            <p className="ad-hint">{t("admin.address.checkHint")} <a href="#/admin/p/rtc.settings/network">{t("admin.https.mediaPorts")}</a></p>
          </details>
        </fieldset>
        <div className="ad-address-actions">
          {problem ? <p className="ad-error" role="alert">{problem}</p>
            : !changed && (state.restartNeeded || saved) && <p role="status">{t(state.restartNeeded ? "admin.address.restart" : "admin.address.saved")}</p>}
          {changed && <Button disabled={busy} onClick={() => { adopt(state); setProblem(""); }}>{t("admin.cancel")}</Button>}
          {!(state.locked && state.aliasesManaged && state.proxiesManaged) &&
            <Button variant="filled" type="submit" disabled={busy || !changed}>{t(busy ? "admin.address.saving" : "admin.address.save")}</Button>}
        </div>
      </form>
    </>}
  </section>;
}
