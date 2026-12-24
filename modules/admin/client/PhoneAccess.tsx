import { useId, useState, type ReactNode } from "react";
import { useT } from "@open-workspace/client-core/i18n";
import { Dialog } from "@open-workspace/client-core/ui/Dialog";
import { LoadingBar } from "@open-workspace/client-core/ui/LoadingBar";
import { SelectControl } from "@open-workspace/client-core/ui/Select";
import { Check, ChevronRight, Phone, Plus, Users } from "@open-workspace/client-core/ui/icons";
import type { Member } from "@open-workspace/core/organization";
import type { Line } from "./BusinessPhone";

export const providers = ["twilio", "telnyx", "sip"] as const;
const guide = {
  twilio: "https://www.twilio.com/docs/sip-trunking",
  telnyx: "https://developers.telnyx.com/docs/voice/sip-trunking/get-started",
};

export function ProviderHint({ provider }: { provider: Line["provider"] }) {
  const t = useT();
  return <p className="ad-hint">{t(`admin.phone.${provider}Hint`)} {provider !== "sip" &&
    <a href={guide[provider]} target="_blank" rel="noreferrer">{t("admin.phone.guide")}</a>}</p>;
}

function Deployment() {
  const t = useT();
  const [provider, pick] = useState<Line["provider"]>("sip");
  return <>
    <label className="ad-field">{t("admin.phone.connect")}
      <SelectControl className="ad-input" value={provider} onChange={e => pick(e.target.value as Line["provider"])}>
        {providers.map(id => <option value={id} key={id}>{t(`admin.phone.${id}`)}</option>)}
      </SelectControl>
    </label>
    <ProviderHint provider={provider}/>
    <div className="bp-route">
      <strong>{t("admin.phone.server")}</strong>
      <p>{t("admin.phone.deploy")}</p>
      <code dir="ltr">WORKSPACE_PHONE_SIP_BIND<br/>WORKSPACE_PHONE_HOSTS<br/>WORKSPACE_PHONE_SOURCES<br/>WORKSPACE_PHONE_MEDIA</code>
    </div>
  </>;
}

export function memberLines(lines: Line[]) {
  const access = new Map<string, { incoming: Line[]; outgoing: Line[] }>();
  function entry(id: string) {
    if (!access.has(id)) access.set(id, { incoming: [], outgoing: [] });
    return access.get(id)!;
  }
  for (const line of lines) {
    if (line.recipient) entry(line.recipient).incoming.push(line);
    for (const user of line.group ?? []) entry(user).incoming.push(line);
    for (const user of line.callers) entry(user).outgoing.push(line);
  }
  return access;
}

export function MemberAccess({ member, incoming, outgoing, busy, open }: {
  member: Member; incoming: Line[]; outgoing: Line[]; busy: boolean; open(): void;
}) {
  const t = useT();
  const id = useId();
  const active = outgoing.some(line => !line.paused);
  return <button type="button" className="bp-member-access" disabled={busy} aria-haspopup="dialog"
    aria-label={t("admin.phone.accessFor", { name: member.name })} aria-describedby={`${id}-line ${id}-permission`} onClick={open}>
    <span id={`${id}-line`} className="bp-direct">
      <span className="bp-caption">{t("admin.phone.direct")}</span>
      {!incoming.length && <span><Plus size={16}/>{t("admin.phone.setupLine")}</span>}
      {incoming.map(line => <span key={line.id}>
        {line.group?.length ? <><Users size={16}/>{t("admin.phone.ringGroup")}</> : <Phone size={16}/>}
        <bdi dir="ltr">{line.number}</bdi>{line.paused && t("admin.phone.paused")}
      </span>)}
    </span>
    <span id={`${id}-permission`}>
      <span className="bp-caption">{t("admin.phone.permission")}</span>
      <span className="bp-permission" data-active={active}>
        {active && <Check size={16}/>}{t(active ? "admin.phone.on" : outgoing.length ? "admin.phone.paused" : "admin.phone.off")}
      </span>
    </span>
    <ChevronRight size={18}/>
  </button>;
}

function RouteChoice({ line, user, person, assign }: {
  line: Line; user: string; person(id: string): string; assign(line: Line): void;
}) {
  const t = useT();
  // A change to outbound access must never replace another recipient or a ring group.
  const exclusive = !line.recipient || line.recipient === user && !line.group?.length;
  const [direct, setDirect] = useState(line.recipient === user);
  const [allowed, setAllowed] = useState(line.callers.includes(user));
  const recipient = exclusive ? (direct ? user : "") : line.recipient;
  let callers = line.callers;
  if (allowed && !callers.includes(user)) callers = [...callers, user];
  if (!allowed) callers = callers.filter(id => id !== user);
  const empty = !recipient && !callers.length;
  return <>
    <div className="bp-route">
      <strong>{line.name} · <bdi dir="ltr">{line.number}</bdi>{line.paused && <> · {t("admin.phone.paused")}</>}</strong>
      {exclusive ? <label><input type="checkbox" checked={direct} onChange={e => setDirect(e.target.checked)}/>
        {t("admin.phone.direct")} · {t("admin.phone.incoming")}</label> :
        <p>{t(line.group?.length ? "admin.phone.ringGroup" : "admin.phone.incoming")} → {[line.recipient, ...line.group ?? []].map(person).join(", ")}</p>}
      <label><input type="checkbox" checked={allowed} onChange={e => setAllowed(e.target.checked)}/>
        {t("admin.phone.outgoing")}</label>
      {allowed && (line.prefixes.length ? <p className="bp-copy">{t("admin.phone.allowedPrefixes")} · <bdi dir="ltr">{line.prefixes.join(", ")}</bdi></p>
        : <p className="bp-copy">{t("admin.phone.callerHint")}</p>)}
      {empty && <p className="bp-copy" role="status">{t("admin.phone.keepRoute")}</p>}
    </div>
    <div className="bp-actions">
      <button className="ad-button primary" onClick={() => assign({ ...line, recipient, callers })}>
        {t(empty ? "admin.phone.manage" : "admin.phone.next")}<ChevronRight size={16}/>
      </button>
    </div>
  </>;
}

export function PhoneAccess({ member, lines, sip, busy, dirty, failure, person, assign, options, refresh, close }: {
  member?: Member; lines: Line[]; sip: boolean; busy: boolean; dirty: boolean; failure: string;
  person(id: string): string; assign(line: Line): void; options: ReactNode; refresh(): void; close(): void;
}) {
  const t = useT();
  const [selected, select] = useState("");
  const line = lines.find(l => l.id === selected) ?? lines.find(l => member && (l.recipient === member.userId
    || l.group?.includes(member.userId) || l.callers.includes(member.userId))) ?? lines[0];
  const title = member ? t("admin.phone.accessFor", { name: member.name }) : t("admin.phone.setupLine");
  return <Dialog open className="bp-access-dialog" title={title} closeLabel={t("admin.phone.cancel")}
    onOpenChange={open => { if (!open) close(); }}>
    {dirty && <p role="status" className="bp-note">{t("admin.phone.saveFirst")}</p>}
    {!sip ? <>
      <p className="bp-copy">{t("admin.phone.noSip")}</p>
      <Deployment/>
      {busy && <LoadingBar label={t("admin.loading")}/>}
      <div className="bp-actions"><button className="ad-button" disabled={busy || dirty} onClick={refresh}>{t("admin.phone.refresh")}</button></div>
      {failure && <p role="alert" className="ad-error">{failure}</p>}
    </> : member && line && !dirty ? <>
      {lines.length > 1 && <label className="ad-field">{t("admin.phone.number")}
        <SelectControl className="ad-input" value={line.id} onChange={e => select(e.target.value)}>
          {lines.map(l => <option key={l.id} value={l.id}>{l.name} · {l.number}</option>)}
        </SelectControl>
      </label>}
      <RouteChoice key={line.id} line={line} user={member.userId} person={person} assign={assign}/>
    </> : !dirty && <>
      <p className="bp-copy">{t("admin.phone.lineHint")}</p>
      {options}
    </>}
  </Dialog>;
}
