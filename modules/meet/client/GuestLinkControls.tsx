import { useEffect, useState } from "react";
import { callCapability } from "@open-workspace/client-core/capabilities";
import { useT } from "@open-workspace/client-core/i18n";
import { useFormatLocale } from "@open-workspace/client-core/localization";
import { displayDate } from "@open-workspace/client-core/model";
import { SelectControl } from "@open-workspace/client-core/ui/Select";
import { errorText } from "@open-workspace/client-core/shell";
import type { GuestLink, GuestLinkMode } from "@open-workspace/core/call-management";
import type { MeetingView } from "./common";

export function GuestLinkControls({ meeting }: { meeting: MeetingView }) {
  const t = useT(), locale = useFormatLocale();
  const policy = meeting.guestLink;
  const current = policy?.mode;
  const initial = current === "open" && !policy?.openAllowed ? "password" : current ?? "password";
  const [mode, setMode] = useState<GuestLinkMode>(initial);
  const [active, setActive] = useState(current);
  const [invitation, setInvitation] = useState<GuestLink>();
  const [busy, setBusy] = useState(false);
  const [confirming, setConfirming] = useState(false);
  const [problem, setProblem] = useState("");
  const [notice, setNotice] = useState("");
  useEffect(() => {
    setActive(current);
    setMode(initial);
    setInvitation(value => value?.mode === current ? value : undefined);
  }, [current, initial]);
  if (!policy || (!policy.available && !active)) return null;

  async function copy() {
    setProblem("");
    setNotice("");
    setBusy(true);
    try {
      const next = await callCapability<GuestLink>("meet.guestlink.create", { meeting: meeting.id, mode });
      setActive(next.mode);
      setInvitation(next);
      const content = next.password ? next.link + "\n" + t("meet.visitor.passcode", { password: next.password }) : next.link;
      try {
        await navigator.clipboard.writeText(content);
        setNotice(t("meet.visitor.copied"));
      } catch {
        setNotice(t("meet.visitor.manual"));
      }
    } catch (error) { setProblem(errorText(error)); }
    finally { setBusy(false); }
  }

  async function revoke() {
    setProblem("");
    setNotice("");
    setBusy(true);
    try {
      await callCapability("meet.guestlink.revoke", { meeting: meeting.id });
      setInvitation(undefined);
      setActive(undefined);
      setMode("password");
      setNotice(t("meet.visitor.revoked"));
    } catch (error) { setProblem(errorText(error)); }
    finally { setBusy(false); setConfirming(false); }
  }

  const replacing = active && active !== mode;
  return <section className="mv-link" aria-label={t("meet.visitor.title")}>
    {policy.available && <>
      <label>{t("meet.visitor.title")}
        <SelectControl value={mode} disabled={busy || confirming} onChange={event => {
          setMode(event.target.value as GuestLinkMode);
          setProblem("");
          setNotice("");
        }}>
          <option value="password">{t("meet.visitor.password")}</option>
          <option value="approval">{t("meet.visitor.approval")}</option>
          {policy.openAllowed && <option value="open">{t("meet.visitor.open")}</option>}
        </SelectControl>
      </label>
      <p>{t(mode === "password" ? "meet.visitor.passwordHint" : mode === "approval" ? "meet.visitor.approvalHint" : "meet.visitor.openHint")}</p>
      {replacing && !confirming && <p>{t("meet.visitor.replaceHint")}</p>}
      {invitation?.mode === mode && <div className="mv-invitation">
        <input aria-label={t("meet.visitor.url")} readOnly value={invitation.link} onFocus={event => event.target.select()}/>
        {invitation.password && <strong>{t("meet.visitor.passcode", { password: invitation.password })}</strong>}
        <small>{t("meet.visitor.expiry", { time: displayDate(invitation.expiresAt, locale, { dateStyle: "medium", timeStyle: "short" }) })}</small>
      </div>}
    </>}
    {confirming && <p>{t("meet.visitor.revokeHint")}</p>}
    <div className="mv-actions">
      {confirming ? <>
        <button type="button" disabled={busy} onClick={() => void revoke()}>{t("meet.visitor.confirm")}</button>
        <button type="button" disabled={busy} onClick={() => setConfirming(false)}>{t("meet.visitor.cancel")}</button>
      </> : <>
        {policy.available && <button type="button" disabled={busy} onClick={() => void copy()}>{t(replacing ? "meet.visitor.replace" : "meet.visitor.copy")}</button>}
        {active && <button type="button" disabled={busy} onClick={() => { setNotice(""); setProblem(""); setConfirming(true); }}>{t("meet.visitor.revoke")}</button>}
      </>}
    </div>
    {notice && <small role="status">{notice}</small>}
    {problem && <p role="alert">{problem}</p>}
  </section>;
}
