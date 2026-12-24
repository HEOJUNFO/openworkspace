import { useEffect, useRef, useState } from "react";
import { useSession } from "@open-workspace/client-core/account";
import { accountStep, AccountFailure } from "@open-workspace/client-core/own-account";
import { accountRoutes, type SampleAccess } from "@open-workspace/core/accounts";
import { adminPages } from "@open-workspace/client-core/admin";
import { Avatar } from "@open-workspace/client-core/AccountMenu";
import { callCapability } from "@open-workspace/client-core/capabilities";
import { useLocale, useT } from "@open-workspace/client-core/i18n";
import { displayDate } from "@open-workspace/client-core/model";
import { Button } from "@open-workspace/client-core/ui/Button";
import { Checkbox } from "@open-workspace/client-core/ui/Checkbox";
import { Dialog } from "@open-workspace/client-core/ui/Dialog";
import { IconButton } from "@open-workspace/client-core/ui/IconButton";
import { Block, Check, Copy, Share2 } from "@open-workspace/client-core/ui/icons";
import { LoadingBar } from "@open-workspace/client-core/ui/LoadingBar";
import { Tooltip } from "@open-workspace/client-core/ui/Tooltip";
import { TextField } from "@open-workspace/client-core/ui/TextField";
import {
  loadStarterPackLanguage, localizeStarterPackText, starterPackById, starterPackCapabilities, starterTeamScenario,
  type AppliedStarterPack, type DemoShareStatus, type StarterPackLanguage,
} from "@open-workspace/core/starter-packs";
import { localDemoHost } from "./demo-host";
import "./demo-sharing.css";

interface ShareProps { applied: AppliedStarterPack; sharing: DemoShareStatus; adminPage?: boolean; fromCalls?: string }

async function teamExtensions() {
  if (!adminPages().some(page => page.id === "rtc.settings")) return;
  // The administrator issuing logins need not have a personal extension.
  const settings = await callCapability<{ enabled: boolean; extensions: { user: string; number: string }[] }>("rtc.phone.settings");
  if (settings.enabled) return new Map(settings.extensions.map(entry => [entry.user, entry.number]));
}

export default function DemoShare({ applied, sharing, adminPage, fromCalls }: ShareProps) {
  const t = useT();
  const locale = useLocale();
  const team = applied.resources.team!;
  const pack = starterPackById(applied.packId)!;
  const [language, setLanguage] = useState<StarterPackLanguage>();
  const story = starterTeamScenario(pack, language);
  const [eligible, setEligible] = useState<string[]>([]);
  const [extensions, setExtensions] = useState<Map<string, string>>();
  const accounts = team.memberIds.map((memberId, index) => ({ memberId, profile: story.people[index] }))
    .filter(account => account.profile && eligible.includes(account.memberId));
  const local = localDemoHost(location.hostname);
  const [query, setQuery] = useState("");
  const search = query.trim().toLowerCase();
  const matches = accounts.filter(({ memberId, profile }) =>
    [profile.name, profile.title, profile.department, extensions?.get(memberId)].some(value => value?.toLowerCase().includes(search)));
  const trigger = useRef<HTMLButtonElement>(null);
  const [open, setOpen] = useState(!!fromCalls || (!local && !adminPage && sharing.prompt === "first"));
  const [hide, setHide] = useState(false);
  const [hidden, setHidden] = useState(false);
  const [busy, setBusy] = useState(false);
  const [failure, setFailure] = useState("");
  const [access, setAccess] = useState<SampleAccess["active"]>([]);
  const [confirm, setConfirm] = useState<string>();
  const [notice, setNotice] = useState("");
  const [details, setDetails] = useState<{ id: string; text: string; manual: boolean }>();
  const [show, setShow] = useState(false);
  const generation = useRef(0);
  const workspace = useSession()?.principal?.workspace;
  const binding = { packId: applied.packId, spaceId: team.spaceId, workspace: workspace?.id };
  const revoking = accounts.find(person => person.memberId === confirm)?.profile;
  useEffect(() => {
    if (!open) return;
    const current = ++generation.current;
    setBusy(true);
    setExtensions(undefined);
    void Promise.all([
      accountStep<SampleAccess>(accountRoutes.sampleAccess, { ...binding, action: "list" }),
      loadStarterPackLanguage(team.locale),
      teamExtensions().catch(() => undefined),
    ]).then(([result, installed, numbers]) => {
      if (current === generation.current) {
        setLanguage(installed);
        if (fromCalls) setQuery(starterTeamScenario(pack, installed).people[team.memberIds.indexOf(fromCalls)]?.name ?? "");
        setExtensions(numbers);
        setEligible(result.memberIds);
        setAccess(result.active);
      }
    }).catch(() => {
      if (current === generation.current) setFailure(t("organization.share.failure"));
    }).finally(() => {
      if (current === generation.current) setBusy(false);
    });
    return () => { generation.current++; };
  }, [open, workspace?.id, applied.packId, team.spaceId, fromCalls]);
  useEffect(() => {
    if (!open || !access.length) return;
    const timer = window.setTimeout(() => {
      const active = access.filter(item => item.expiresAt > Date.now());
      setAccess(active);
      if (!active.some(item => item.memberId === details?.id)) {
        setDetails(undefined); setShow(false); setNotice("");
      }
    }, Math.max(0, Math.min(...access.map(item => item.expiresAt)) - Date.now()));
    return () => window.clearTimeout(timer);
  }, [access, details, open]);

  async function close() {
    generation.current++;
    setDetails(undefined); setShow(false); setAccess([]); setEligible([]);
    setQuery("");
    if (fromCalls) location.replace("#/admin/p/rtc.settings");
    else if (adminPage || local) setOpen(false);
    else {
      setOpen(false);
      setHidden(hide);
      if (!hide && !matchMedia("(prefers-reduced-motion: reduce)").matches) {
        const button = trigger.current;
        if (button) {
          const box = button.getBoundingClientRect();
          button.animate([
            { transform: `translate(${innerWidth / 2 - box.x - box.width / 2}px, ${innerHeight / 2 - box.y}px) scale(1.25)`, opacity: 0.25 },
            { transform: "none", opacity: 1 },
          ], { duration: 240, easing: "ease-out" });
        }
      }
      try { await callCapability(starterPackCapabilities.share.id, { packId: applied.packId, spaceId: team.spaceId, action: hide ? "hide" : "minimize" }); }
      catch { setHidden(false); setFailure(t("organization.share.failure")); setOpen(true); return; }
    }
  }

  async function changeAccess(action: "issue" | "revoke", id: string, name: string) {
    if (busy || !workspace) return;
    const current = ++generation.current;
    setBusy(true); setFailure(""); setNotice(""); setConfirm(undefined); setShow(false);
    try {
      let text = details?.id === id ? details.text : undefined;
      setDetails(undefined);
      if (action === "revoke" || !text) {
        const result = await accountStep<SampleAccess>(accountRoutes.sampleAccess, { ...binding, action, memberId: id });
        if (current !== generation.current) return;
        setEligible(result.memberIds);
        setAccess(result.active);
        if (action === "revoke") {
          setNotice(t("organization.share.revokedFor", { name }));
          return;
        }
        if (!result.issued) { setFailure(t("organization.share.failure")); return; }
        const { username, password, expiresAt } = result.issued;
        const link = new URL("/#/chat/c/" + encodeURIComponent(team.spaceId!) + "?sample=" + encodeURIComponent(username), location.origin).href;
        const date = displayDate(expiresAt, locale, { dateStyle: "medium", timeStyle: "short" });
        text = t("organization.share.details", { name, organization: workspace.name, link, username, password, date });
        const number = extensions?.get(id);
        if (number) text += "\n" + t("organization.share.calls", { number, link: new URL("/#/meet/calls", location.origin).href });
      }
      let manual = false;
      try { await navigator.clipboard.writeText(text); }
      catch { manual = true; }
      if (current !== generation.current) return;
      setDetails({ id, text, manual });
      setShow(manual);
      setNotice(t(manual ? "organization.share.manualFor" : "organization.share.copiedFor", { name }));
    } catch (error) {
      if (current !== generation.current) return;
      if (error instanceof AccountFailure && error.status === 409) setFailure(t("organization.share.conflict"));
      else if (error instanceof AccountFailure && error.status === 403) setFailure(t("organization.share.denied"));
      else setFailure(t("organization.share.failure"));
    } finally { if (current === generation.current) setBusy(false); }
  }

  if (hidden) return null;
  const label = t("organization.share.entry");
  return <>
    <Button ref={trigger} className={adminPage ? "" : "og-share-trigger"} variant={adminPage ? "outlined" : "tonal"}
      size="sm" icon={Share2} aria-label={label} title={label} onClick={() => {
        setConfirm(undefined); setNotice(""); setFailure(""); setOpen(true);
      }}><span>{label}</span></Button>
    <Dialog className="og-share" open={open} onOpenChange={value => { if (!value) void close(); }}
      title={t("organization.share.title")} closeLabel={t("organization.share.close")}>
      <div className="og-share-summary">
        <strong>{language && localizeStarterPackText(pack.name, language)}</strong>
        <small>{t("organization.share.people", { count: accounts.length })}</small>
      </div>
      <p>{t("organization.share.scope", { organization: workspace?.name ?? "" })}</p>
      <TextField type="search" aria-label={t("organization.share.search")}
        placeholder={t(extensions?.size ? "organization.share.searchExtension" : "organization.share.search")}
        value={query} onChange={event => setQuery(event.target.value)}/>
      <ul className="og-demo-accounts" aria-label={t("organization.share.title")}>
        {matches.map(({ memberId, profile }) => {
          const number = extensions?.get(memberId);
          const active = access.find(item => item.memberId === memberId);
          const copied = details?.id === memberId;
          const name = profile.name;
          return <li key={memberId}>
            <Avatar user={profile} size={36}/>
            <div className="og-demo-person">
              <strong>{name}</strong><small>{profile.title}{number && <> · <bdi dir="ltr">{number}</bdi></>}</small>
              {active && <small>{t("organization.share.expires", { date: displayDate(active.expiresAt, locale, { dateStyle: "short", timeStyle: "short" }) })}</small>}
            </div>
            {active && <IconButton size="sm" icon={Block} disabled={busy}
              label={t("organization.share.revokeFor", { name })} onClick={() => { setConfirm(memberId); setShow(false); }}/>}
            {(!active || copied) && <Tooltip content={t("organization.share.copyHint", { name })}>
              <Button size="sm" variant={copied ? "filled" : "tonal"} icon={copied && !details.manual ? Check : Copy} disabled={busy}
                aria-label={t("organization.share.copyAs", { name })} onClick={() => changeAccess("issue", memberId, name)}>
                {t(copied ? "organization.share.again" : "organization.share.copy")}
              </Button>
            </Tooltip>}
          </li>;
        })}
        {!busy && !matches.length && <li role="status">{t("organization.share.noMatch")}</li>}
      </ul>
      {busy && <LoadingBar/>}
      {failure && <p role="alert">{failure}</p>}
      {confirm && revoking ? <div className="og-share-active">
        <p>{t("organization.share.confirmMember", { name: revoking.name })}</p>
        <div className="og-share-actions">
          <Button size="sm" variant="danger" disabled={busy} onClick={() => changeAccess("revoke", confirm, revoking.name)}>
            {t("organization.share.revokeMember")}
          </Button>
          <Button size="sm" onClick={() => setConfirm(undefined)}>{t("organization.cancel")}</Button>
        </div>
      </div> : notice && <div className="og-share-result">
        <strong role="status">{notice}</strong>
        {details && <>
          <Button size="sm" onClick={() => setShow(!show)} aria-expanded={show}>
            {t(show ? "organization.share.hideDetails" : "organization.share.showDetails")}
          </Button>
          {show && <textarea readOnly aria-label={t("organization.share.showDetails")} value={details.text}
            rows={6} onFocus={event => event.currentTarget.select()}/>}
        </>}
      </div>}
      {access.length > 0 && !details && !confirm && <small>{t("organization.share.replace")}</small>}
      {local && <small>{t("organization.share.local")}</small>}
      {!adminPage && !local && <div className="og-share-choice">
        <label><Checkbox checked={hide} onChange={event => setHide(event.target.checked)}/>{t("organization.share.hide")}</label>
        <small>{t(hide ? "organization.share.recover" : "organization.share.minimize")}</small>
      </div>}
    </Dialog>
  </>;
}
