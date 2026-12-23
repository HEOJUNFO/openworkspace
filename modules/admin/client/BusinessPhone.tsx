import { useEffect, useState } from "react";
import { callCapability } from "@open-workspace/client-core/capabilities";
import { useFormatLocale } from "@open-workspace/client-core/localization";
import { displayDateFormatter } from "@open-workspace/client-core/model";
import { useT } from "@open-workspace/client-core/i18n";
import { phoneCodecs, publicNumber } from "@open-workspace/core/phone";
import { ArrowOutward, Check, Lock, Phone, Plus, Users, X } from "@open-workspace/client-core/ui/icons";
import { SelectControl } from "@open-workspace/client-core/ui/Select";
import { errorText } from "@open-workspace/client-core/shell";
import "./business-phone.css";

interface Member { userId: string; name: string; state: string; role: string }
interface Assignment { user: string; number: string }
type Provider = "twilio" | "telnyx" | "sip";
interface Result { at: number; mediaError?: boolean; status?: number; detail?: string }
interface Line {
  connection?: string; codec?: string; group?: string[]; secure?: boolean; region?: string;
  health?: { probe?: Result; registration?: Result; failure?: Result };
  id: string; name: string; provider: Provider; number: string; server: string; auth: string;
  transport: string; username: string; hasPassword?: boolean; password?: string; registered?: boolean;
  callers: string[]; prefixes: string[]; peers: string[]; recipient: string; maxMinutes: number;
  concurrency: number; paused: boolean; pcma: boolean; office: boolean;
}
interface Profile {
  usage: { line: string; revision: number; incoming: boolean; calls: number; seconds: number; latest?: number }[];
  enabled: boolean; revision: number; extensions: Assignment[]; lines: Line[]; retention: number;
  self: string; tlsBind: string; installed: boolean; ready: boolean; sip: boolean; sources: string[]; address: string; bind: string;
}
const providers = ["twilio", "telnyx", "sip"] as const;
const guide = {
  twilio: "https://www.twilio.com/docs/sip-trunking",
  telnyx: "https://developers.telnyx.com/docs/voice/sip-trunking/get-started",
};
const emptyLine = (provider: Provider, name: string): Line => ({
  provider, codec: "auto", id: "", name, number: "", server: provider === "telnyx" ? "sip.telnyx.com" : "",
  auth: provider === "twilio" ? "digest" : "register", transport: "udp", username: "",
  callers: [], prefixes: [], peers: [], recipient: "", maxMinutes: 30, concurrency: 1, paused: false, pcma: false, office: false,
});

function guidance({ status, detail, mediaError }: Result) {
  if (mediaError) return "incompatible";
  if (detail === "D60") return "verification";
  if (detail === "D13") return "country";
  if (detail === "D38") return "outboundProfile";
  if (detail === "D35" || detail === "D51") return "identity";
  if (detail === "D24" || detail === "D7" || status === 402) return "budget";
  if (detail && ["D1", "D2", "D3", "D22"].includes(detail)) return "limit";
  if (status === 401 || status === 407) return "credentials";
  if (status === 403) return "rejected";
  if (status === 404 || status === 484) return "destination";
  if (status === 488 || status === 415) return "incompatible";
  if (status === 486 || status === 600) return "busy";
  return "unreachable";
}

function Diagnostics({ line, canDial, busy, probe, when }: {
  line: Line; canDial: boolean; busy: boolean; probe(): void; when(at: number): string;
}) {
  const t = useT();
  const [number, setNumber] = useState("");
  const destination = line.office ? number.trim() : publicNumber(number, line.region ?? "");
  const valid = line.office ? /^\d{3,8}$/.test(destination) : /^\+[1-9]\d{6,14}$/.test(destination);
  const { probe: checked, failure, registration } = line.health ?? {};
  const code = (r: Result) => [r.status && "SIP " + r.status, r.detail, when(r.at)].filter(Boolean).join(" · ");
  return <details className="bp-diagnostics">
    <summary>{t("admin.phone.diagnostics")}{failure && <span> · {code(failure)}</span>}</summary>
    <div className="bp-diagnostic-body">
      <div className="bp-row">
        <div>
          <strong>{t("admin.phone.probe")}{checked && <> · {checked.status ? code(checked) : t("admin.phone.noResponse", { time: when(checked.at) })}</>}</strong>
          <p className="ad-hint">{t("admin.phone.noDial")}</p>
          {line.recipient && registration && <p className="ad-hint">{t("admin.phone.register")} · {code(registration)}</p>}
        </div>
        <button className="ad-button" disabled={busy} onClick={probe}>{t("admin.phone.checkSip")}</button>
      </div>
      {failure && <p role="status" className="bp-failure">{t(`admin.phone.${guidance(failure)}`)}</p>}
      {!failure && <p className="ad-hint">{t(`admin.phone.${line.provider}Steps`)}</p>}
      {line.recipient && <p className="ad-hint">{t("admin.phone.receiveTest", { number: line.number })}</p>}
      {canDial && <div className="bp-row bp-test">
        <label className="ad-field">{t("admin.phone.testNumber")}
          <input type="tel" dir="ltr" className="ad-input" placeholder={t(line.office ? "admin.phone.extension" : "admin.phone.format")} value={number} maxLength={48} onChange={e => setNumber(e.target.value)}/>
        </label>
        <button type="button" className="ad-button" disabled={busy || !valid}
          onClick={() => window.dispatchEvent(new CustomEvent("ows-phone-preview", { detail: { number: destination, line: line.id } }))}>
          {t("admin.phone.preview")}<ArrowOutward size={16}/>
        </button>
        <p className="ad-hint" role="status">{number && !valid ? t("admin.phone.destination") : <>
          {valid && number.trim() !== destination && <bdi dir="ltr">{destination} · </bdi>}{t("admin.phone.charge")}
        </>}</p>
      </div>}
    </div>
  </details>;
}

function allocate(extensions: Assignment[], user: string) {
  const used = new Set(extensions.map(e => e.number));
  let n = 1001;
  while (used.has(String(n)) || /^(110|112|119|120|911|999)/.test(String(n))) n++;
  return { user, number: String(n) };
}

export default function BusinessPhone() {
  const t = useT();
  const locale = useFormatLocale();
  const when = displayDateFormatter(locale, { month: "short", day: "numeric", hour: "numeric", minute: "2-digit" });
  const [stopping, setStopping] = useState(false);
  const [profile, setProfile] = useState<Profile>();
  const [members, setMembers] = useState<Member[]>([]);
  const [draft, setDraft] = useState<Line>();
  const [stage, setStage] = useState(0);
  const [direction, setDirection] = useState({ incoming: true, outgoing: false });
  const [dirty, setDirty] = useState(false);
  const [feedback, setFeedback] = useState("");
  const [failure, setFailure] = useState("");
  const [busy, setBusy] = useState(false);
  const [show, setShow] = useState(true);

  useEffect(() => {
    let mounted = true;
    void callCapability<Profile>("rtc.phone.settings").then(async value => {
      if (!mounted) return;
      setProfile(value);
      if (value.lines.length) setShow(false);
      if (!value.installed) return;
      const people = await callCapability<Member[]>("organization.member.list");
      if (mounted) setMembers(people.filter(m => m.state === "active" && m.role !== "guest"));
    }).catch(() => undefined);
    return () => { mounted = false; };
  }, []);

  if (!profile) return null;
  if (!profile.installed) return <section className="ad-section bp-phone"><h2><Phone size={20}/>{t("admin.phone.title")}</h2><p className="ad-hint">{t("admin.phone.install")}</p></section>;
  const { enabled, extensions, lines, ready, sources } = profile;
  const connections = [...new Set(lines.map(line => line.connection || line.id))];
  const outgoing = lines.filter(l => !l.paused && l.callers.length);
  function change(part: Partial<Profile>) {
    setProfile(prev => prev && { ...prev, ...part });
    setDirty(true);
    setFailure("");
    setFeedback("");
  }
  function patch(values: Partial<Line>) {
    const connection = values.username !== undefined || values.server !== undefined || values.transport !== undefined;
    setDraft(old => old && { ...old, ...values, ...(connection && { hasPassword: false }) });
    setFailure("");
    setFeedback("");
  }
  function edit(line: Line) {
    setDirection({ incoming: !!line.recipient, outgoing: line.callers.length > 0 });
    setStage(1);
    setDraft({ ...line, peers: line.peers.length ? line.peers : sources.length === 1 ? sources : [] });
    setFeedback("");
    setFailure("");
  }
  function add(provider: Provider) {
    const line = emptyLine(provider, t(`admin.phone.${provider}`));
    if (extensions.length === 1) line.recipient = extensions[0].user;
    if (sources.length === 1) line.peers = sources;
    edit(line);
    setDirection({ incoming: true, outgoing: false });
  }
  function addNumber(line: Line) {
    edit({ ...line, id: "", name: "", number: "", recipient: "", group: [], paused: false, callers: [], prefixes: [], health: undefined });
    setDirection({ incoming: true, outgoing: false });
  }
  const person = (user: string) => members.find(m => m.userId === user)?.name ?? t("admin.phone.former");
  const values = (next: Profile) => ({ enabled: next.enabled, extensions: next.extensions, revision: next.revision, retention: next.retention,
    lines: next.lines.map(({ registered: _registered, health: _health, ...rest }) => rest) });
  async function save(next: Profile, check = false, terminate = false, probe?: string) {
    setBusy(true);
    setFailure("");
    setFeedback("");
    try {
      const answer = await callCapability<Profile>("rtc.phone.configure", { ...values(next), check, terminate, probe });
      if (probe) { setProfile(answer); return; }
      if (check) {
        setStage(3);
        return;
      }
      setStopping(false);
      setProfile(answer);
      if (draft) setShow(false);
      setDirty(false);
      setStage(0);
      setDraft(undefined);
      setFeedback(t("admin.phone.saved"));
      window.dispatchEvent(new Event("ows-phone-change"));
    } catch (e) { setFailure(errorText(e)); }
    finally { setBusy(false); }
  }
  async function refresh() {
    setBusy(true);
    try { setProfile(await callCapability<Profile>("rtc.phone.settings")); }
    catch (error) { setFailure(errorText(error)); }
    finally { setBusy(false); }
  }
  function health(line: Line, incoming: boolean) {
    const last = profile?.usage.find(x => x.line === line.id && x.incoming === incoming && x.revision === profile.revision)?.latest;
    return last ? t("admin.phone.connected", { time: when(last) }) : t("admin.phone.unverified");
  }
  function usage(line: Line) {
    const rows = profile?.usage.filter(row => row.line === line.id) ?? [];
    if (!rows.length) return null;
    const seconds = rows.reduce((n, row) => n + row.seconds, 0);
    const count = rows.reduce((n, row) => n + row.calls, 0);
    return <p className="ad-hint">{t("admin.phone.usage", { days: Math.min(profile?.retention ?? 30, 30), count, minutes: (seconds / 60).toLocaleString(locale, { maximumFractionDigits: 1 }) })}</p>;
  }
  function assign(member: Member, on: boolean) {
    const user = member.userId;
    const next = on ? [...extensions, allocate(extensions, user)] : extensions.filter(x => x.user !== user);
    change({ extensions: next });
  }
  const shared = draft?.connection ? lines.filter(l => l.connection === draft.connection && l.id !== draft.id) : [];
  const adding = draft?.connection && !draft.id;
  const region = draft?.region ?? (draft?.number.startsWith("+1") ? "US" : draft?.number.startsWith("+86") ? "CN" : "");
  const submitted = draft && { ...draft, region, number: draft.office ? draft.number : publicNumber(draft.number, region),
    callers: direction.outgoing ? draft.callers : [], prefixes: direction.outgoing ? draft.prefixes : [],
    recipient: direction.incoming ? draft.recipient : "", group: direction.incoming ? draft.group : [] };
  const updated = lines.map(line => {
    if (!submitted) return line;
    if (line.id === submitted.id) return submitted;
    if (!shared.includes(line)) return line;
    const { server, auth, username, transport, codec, pcma, office, peers, secure } = submitted;
    return { ...line, server, auth, username, transport, codec, pcma, office, peers, secure };
  });
  const next = { ...profile, lines: submitted && !submitted.id ? [...updated, submitted] : updated };
  const complete = draft && (direction.incoming || direction.outgoing) && (!direction.incoming || draft.recipient && draft.peers.length)
    && (!direction.outgoing || draft.callers.length && draft.prefixes.length);

  return <section className="ad-section bp-phone" aria-labelledby="bp-title">
    <div className="bp-row">
      <h2 id="bp-title"><Phone size={20}/>{t("admin.phone.title")}</h2>
      <label className="bp-toggle"><input type="checkbox" role="switch" disabled={busy || !!draft}
        checked={enabled} onChange={e => change({ enabled: e.target.checked })}/>{t(enabled ? "admin.phone.on" : "admin.phone.off")}</label>
    </div>
    <p className="ad-hint">{t(ready ? "admin.phone.intro" : "admin.phone.offline")}</p>
    {enabled && !draft && <>
      <div className="bp-row">
        <h3><Users size={18}/>{t("admin.phone.extensions")} <span className="ad-status rg-checking">{extensions.length}</span></h3>
        <button className="ad-button" onClick={() => setShow(!show)}>{t(show ? "admin.phone.collapse" : "admin.phone.manage")}</button>
      </div>
      {show && <div className="bp-list">
        {members.map(m => {
          const entry = extensions.find(x => x.user === m.userId);
          return <div key={m.userId} className="bp-row">
            <label><input type="checkbox" checked={!!entry} onChange={e => assign(m, e.target.checked)}/>{m.name}</label>
            {entry && <label>{t("admin.phone.extension")}<input className="ad-input" inputMode="numeric" maxLength={8} value={entry.number}
              aria-label={t("admin.phone.for", { name: m.name })} onChange={e => change({ extensions: extensions.map(x => x === entry ? { ...x, number: e.target.value } : x) })}/></label>}
          </div>;
        })}
        {extensions.filter(x => !members.some(m => m.userId === x.user)).map(x => <div key={x.user} className="bp-row">
          {t("admin.phone.former")} · {x.number}<button className="ad-button" onClick={() => change({ extensions: extensions.filter(e => e !== x) })}>{t("admin.phone.remove")}</button>
        </div>)}
      </div>}
      <div className="bp-row"><h3>{t("admin.phone.lines")}</h3>
        {!!lines.length && <button className="ad-button" disabled={busy || dirty} onClick={() => void refresh()}>{t("admin.phone.refresh")}</button>}
      </div>
      {connections.map(id => {
        const numbers = lines.filter(line => (line.connection || line.id) === id);
        const first = numbers[0];
        const registering = first.auth === "register" && numbers.some(line => !line.paused && line.recipient);
        const registration = first.registered === undefined ? "pending" : first.registered ? "registered" : "failedRegistration";
        return <section className="bp-connection" key={id}>
          <div className="bp-row bp-head">
            <div className="bp-identity">
              <span>{first.secure ? <Lock size={20}/> : <Phone size={20}/>}</span>
              <div><strong>{t(`admin.phone.${first.provider}`)}</strong>
                {registering && <span className="bp-registration" data-state={registration}>{t(`admin.phone.${registration}`)}</span>}
                <p className="ad-hint">{first.server} · {first.transport.toUpperCase()}{first.secure && " + SRTP"}</p></div>
            </div>
            <button className="ad-button" disabled={dirty || busy || !ready} onClick={() => addNumber(first)}><Plus size={16}/>{t("admin.phone.addNumber")}</button>
          </div>
          {numbers.map(line => <div className="bp-line" key={line.id}>
            <div className="bp-row">
              <div className="bp-overview">
                <div><strong>{line.name}</strong> · <bdi dir="ltr">{line.number}</bdi></div>
                {line.paused ? <p className="ad-hint">{t("admin.phone.paused")}</p> : <>
                  {line.recipient && <p className="ad-hint">
                    {t("admin.phone.incoming")} → {[line.recipient, ...line.group ?? []].map(person).join(", ")} · {health(line, true)}
                  </p>}
                  {line.callers.length > 0 && <p className="ad-hint">
                    {t("admin.phone.authorized", { count: line.callers.length })} · {health(line, false)}
                  </p>}
                </>}
                {usage(line)}
              </div>
              <div className="bp-actions">
                {outgoing.length > 1 && outgoing.includes(line) && (outgoing[0] === line ? <span className="ad-hint">{t("admin.phone.primary")}</span> :
                  <button className="ad-button" disabled={busy || dirty} onClick={() => change({ lines: [line, ...lines.filter(l => l !== line)] })}>{t("admin.phone.makePrimary")}</button>)}
                <button className="ad-button" disabled={busy || dirty} title={t("admin.phone.drain")}
                  onClick={() => void save({ ...profile, lines: lines.map(l => l === line ? { ...line, paused: !line.paused } : l) })}>{t(line.paused ? "admin.phone.resume" : "admin.phone.suspend")}</button>
                <button className="ad-button" disabled={busy || dirty} onClick={() => edit(line)}>{t("admin.phone.manage")}</button>
              </div>
            </div>
            {!line.paused && <Diagnostics line={line} when={when} canDial={line.callers.includes(profile.self)}
              busy={busy || dirty || !ready} probe={() => void save(profile, true, false, line.id)}/>}
          </div>)}
        </section>;
      })}
      <p className="ad-hint">{t(profile.sip ? "admin.phone.lineHint" : "admin.phone.noSip")}</p>
      {profile.sip && <div className="bp-providers">
        {providers.map(provider => <button key={provider} type="button" className="ad-button" disabled={!ready || !extensions.length || dirty || busy} onClick={() => add(provider)}>
          <Plus size={16}/>{t(`admin.phone.${provider}`)}
        </button>)}
      </div>}
      <details><summary>{t("admin.phone.advanced")}</summary>
        <label className="ad-field">{t("admin.phone.retention")}<input type="number" className="ad-input" min={1} max={3650} value={profile.retention}
          onChange={e => change({ retention: Number(e.target.value) })}/></label>
        {stopping ? <>
          <p role="alert">{t("admin.phone.disconnect")}</p>
          <div className="bp-actions">
            <button className="ad-button" onClick={() => setStopping(false)}>{t("admin.phone.cancel")}</button>
            <button className="ad-button" disabled={busy} onClick={() => void save({ ...profile, enabled: false }, false, true)}>{t("admin.phone.confirmStop")}</button>
          </div>
        </> : <button className="ad-button" disabled={busy || dirty} onClick={() => setStopping(true)}>{t("admin.phone.stop")}</button>}
      </details>
    </>}
    {draft && <div className="bp-wizard">
      <div className="bp-row"><h3>{t(`admin.phone.${draft.provider}`)}</h3>
        <button className="ad-button" disabled={busy} onClick={() => { setDraft(undefined); setFailure(""); }}><X size={16}/>{t("admin.phone.cancel")}</button>
      </div>
      <ol className="bp-steps">{["connect", "assign", "review"].map((step, i) =>
        <li key={step} aria-current={stage === i + 1 ? "step" : undefined}><b>{i + 1}</b>{t(`admin.phone.${step}`)}</li>)}</ol>
      {stage === 1 && <>
        <p className="ad-hint">{t(`admin.phone.${draft.provider}Hint`)} {draft.provider !== "sip" && <a href={guide[draft.provider]} target="_blank" rel="noreferrer">{t("admin.phone.guide")}</a>}</p>
        {!!shared.length && <div className="bp-shared"><Lock size={18}/><div><strong>{draft.server}</strong>
          <p>{t(adding ? "admin.phone.reuse" : "admin.phone.affects", { count: shared.length })}</p></div></div>}
        <div className="bp-grid">
          <label className="ad-field">{t("admin.phone.name")}<input className="ad-input" value={draft.name} onChange={e => patch({ name: e.target.value })}/></label>
          <label className="ad-field">{t("admin.phone.number")}<input className="ad-input" type="tel" placeholder={t(draft.office ? "admin.phone.extension" : "admin.phone.format")} value={draft.number} onChange={e => patch({ number: e.target.value.replace(/[() .-]/g, "") })}/></label>
          {!adding && <><label className="ad-field">{t(draft.provider === "twilio" ? "admin.phone.termination" : "admin.phone.server")}<input className="ad-input"
            value={draft.server} placeholder={draft.provider === "twilio" ? t("admin.phone.twilioAddress") : undefined} onChange={e => patch({ server: e.target.value.trim() })}/></label>
          <label className="ad-field">{t("admin.phone.auth")}<SelectControl className="ad-input" value={draft.auth} onChange={e => patch({ auth: e.target.value })}>
            {["register", "digest", "ip", "both"].filter(key => draft.provider === "telnyx" ? ["register", "ip"].includes(key) :
              draft.provider === "twilio" ? key !== "register" : key !== "both").map(key => <option value={key} key={key}>{t(`admin.phone.${key}`)}</option>)}
          </SelectControl></label>
          {draft.auth !== "ip" && <>
            <label className="ad-field">{t("admin.phone.username")}<input className="ad-input" autoComplete="off" value={draft.username} onChange={e => patch({ username: e.target.value })}/></label>
            <label className="ad-field">{t("admin.phone.password")}<input className="ad-input" type="password" autoComplete="new-password"
              placeholder={draft.hasPassword ? t("admin.phone.keep") : undefined} value={draft.password ?? ""} onChange={e => patch({ password: e.target.value })}/></label>
          </>}</>}
        </div>
        <details><summary>{t("admin.phone.advanced")}</summary>
          <div className="bp-grid">
            {!adding && <><label className="ad-field">{t("admin.phone.transport")}<SelectControl className="ad-input" value={draft.transport} onChange={e => patch({ transport: e.target.value, secure: e.target.value === "tls" })}>
              {["udp", "tcp", "tls"].map(mode => <option value={mode} key={mode}>{mode.toUpperCase()}</option>)}
            </SelectControl></label>
            <label className="ad-field">{t("admin.phone.codec")}<SelectControl className="ad-input" value={draft.codec} onChange={e => patch({ codec: e.target.value, pcma: e.target.value === "pcma" })}>
              {phoneCodecs.map(codec => <option value={codec} key={codec}>{codec === "auto" ? t("admin.phone.auto") : codec.toUpperCase()}</option>)}
            </SelectControl></label>
            {draft.transport === "tls" && <label><input type="checkbox" checked={!!draft.secure} onChange={e => patch({ secure: e.target.checked })}/>{t("admin.phone.srtp")}</label>}
            {draft.provider === "sip" && <label><input type="checkbox" checked={draft.office} onChange={e => patch({ office: e.target.checked })}/>{t("admin.phone.office")}</label>}</>}
            {!draft.office && <label className="ad-field">{t("admin.phone.region")}<SelectControl className="ad-input" value={region} onChange={e => patch({ region: e.target.value })}>
              <option value="">{t("admin.phone.global")}</option><option value="US">{t("admin.phone.us")}</option><option value="CN">{t("admin.phone.cn")}</option>
            </SelectControl></label>}
          </div>
        </details>
      </>}
      {stage === 2 && <div className="bp-directions">
        <div className="bp-direction">
          <label className="bp-direction-head"><input type="checkbox" checked={direction.incoming} onChange={e => setDirection({ ...direction, incoming: e.target.checked })}/>{t("admin.phone.incoming")}</label>
          <p className="ad-hint">{t("admin.phone.routeHint")}</p>
          {direction.incoming && <>
            <label className="ad-field">{t("admin.phone.recipient")}<SelectControl className="ad-input" value={draft.recipient} onChange={e => patch({ recipient: e.target.value, group: draft.group?.filter(u => u !== e.target.value) })}>
              <option value="">{t("admin.phone.choose")}</option>
              {extensions.map(x => <option value={x.user} key={x.user}>{person(x.user)} · {x.number}</option>)}
            </SelectControl></label>
            {extensions.length > 1 && draft.recipient && <details className="bp-group">
              <summary>{t("admin.phone.ringGroup")} · {1 + (draft.group?.length ?? 0)}</summary>
              <p className="ad-hint">{t("admin.phone.firstAnswer")}</p>
              <div className="bp-choices">{extensions.filter(x => x.user !== draft.recipient).map(x => {
                const group = draft.group ?? [];
                return <label key={x.user}><input type="checkbox" checked={group.includes(x.user)}
                  disabled={group.length >= 31 && !group.includes(x.user)}
                  onChange={e => patch({ group: e.target.checked ? [...group, x.user] : group.filter(u => u !== x.user) })}/>
                  {person(x.user)} · {x.number}</label>;
              })}</div>
            </details>}
            {draft.transport === "tls" && !profile.tlsBind && <p role="alert" className="ad-error">{t("admin.phone.needTls")}</p>}
            {sources.length > 1 && <fieldset><legend>{t("admin.phone.sources")}</legend>{sources.map(s => <label key={s}><input type="checkbox" disabled={!!adding && shared.some(l => !!l.recipient)} checked={draft.peers.includes(s)}
              onChange={e => patch({ peers: e.target.checked ? [...draft.peers, s] : draft.peers.filter(p => p !== s) })}/>{s}</label>)}</fieldset>}
            {draft.auth !== "register" && <p className="ad-hint">{t("admin.phone.target")} <code>{`sip:${draft.number}@${profile.address || profile.bind.split(":")[0]}:${(draft.transport === "tls" ? profile.tlsBind : profile.bind).split(":").at(-1)}`}{draft.transport === "tls" && ";transport=tls"}</code></p>}
          </>}
        </div>
        <div className="bp-direction">
          <label className="bp-direction-head"><input type="checkbox" checked={direction.outgoing} onChange={e => setDirection({ ...direction, outgoing: e.target.checked })}/>{t("admin.phone.outgoing")}</label>
          <p className="ad-hint">{t("admin.phone.callerHint")}</p>
          {direction.outgoing && <>
            <fieldset><legend>{t("admin.phone.callers")}</legend>{extensions.map(x => <label key={x.user}><input type="checkbox" checked={draft.callers.includes(x.user)}
              onChange={e => patch({ callers: e.target.checked ? [...draft.callers, x.user] : draft.callers.filter(id => id !== x.user) })}/>{person(x.user)}</label>)}</fieldset>
            <label className="ad-field">{t("admin.phone.prefixes")}<input className="ad-input" value={draft.prefixes.join(",")} onChange={e => patch({ prefixes: e.target.value.split(",").map(v => v.trim()) })}/></label>
            <div className="bp-grid">
              <label className="ad-field">{t("admin.phone.duration")}<input className="ad-input" type="number" min={1} max={1440} value={draft.maxMinutes} onChange={e => patch({ maxMinutes: Number(e.target.value) })}/></label>
              <label className="ad-field">{t("admin.phone.concurrent")}<input className="ad-input" type="number" min={1} max={256} value={draft.concurrency} onChange={e => patch({ concurrency: Number(e.target.value) })}/></label>
            </div>
          </>}
        </div>
      </div>}
      {stage === 3 && <>
        <p className="bp-ok"><Check size={18}/>{t("admin.phone.checked")}</p>
        <div className="bp-shared">{draft.secure ? <Lock size={18}/> : <Phone size={18}/>}<div><strong>{draft.name} · {submitted?.number}</strong>
          <p>{draft.server} · {draft.transport.toUpperCase()} · {draft.secure ? "SRTP" : t("admin.phone.plain")} · {draft.codec === "auto" ? t("admin.phone.auto") : draft.codec?.toUpperCase()}</p>
        </div></div>
        <p className="ad-hint">{t(`admin.phone.${draft.provider}Steps`)}</p>
        {direction.incoming && <p>{t("admin.phone.incoming")} → {[draft.recipient, ...draft.group ?? []].map(person).join(", ")}</p>}
        {direction.outgoing && <p>{t("admin.phone.outgoing")} · {draft.callers.map(person).join(", ")} → {draft.prefixes.join(", ")}</p>}
        <p className="ad-hint">{t("admin.phone.caution")}</p>
        {draft.auth === "register" && direction.incoming && <p className="ad-hint">{t("admin.phone.cutover")}</p>}
        <label><input type="checkbox" checked={draft.paused} onChange={e => patch({ paused: e.target.checked })}/>{t("admin.phone.pause")}</label>
      </>}
      <div className="bp-actions">
        {stage === 1 && draft.id && <button className="ad-button" disabled={busy} onClick={() => { change({ lines: lines.filter(l => l.id !== draft.id) }); setDraft(undefined); }}>{t("admin.phone.remove")}</button>}
        {stage > 1 && <button className="ad-button" disabled={busy} onClick={() => setStage(stage - 1)}>{t("admin.phone.back")}</button>}
        <button className="ad-button primary" disabled={busy || (stage === 1 ? !draft.server || !draft.number || !draft.name || draft.auth !== "ip" && (!draft.username || !draft.password && !draft.hasPassword) : !complete || direction.incoming && draft.transport === "tls" && !profile.tlsBind)}
          onClick={() => stage === 1 ? setStage(2) : void save(next, stage === 2)}>{t(stage === 1 ? "admin.phone.next" : stage === 2 ? "admin.phone.check" : "admin.phone.publish")}</button>
      </div>
    </div>}
    {!enabled && dirty && <p role="alert">{t("admin.phone.disconnect")}</p>}
    {!draft && dirty && <div className="bp-actions">
      <button className="ad-button primary" disabled={busy || !ready} onClick={() => void save(profile)}>{t("admin.phone.save")}</button>
    </div>}
    {feedback && <p className="bp-ok" role="status"><Check size={16}/>{feedback}</p>}
    {failure && <p className="ad-error" role="alert">{failure}</p>}
  </section>;
}
