import { useEffect, useRef, useState, type KeyboardEvent } from "react";
import { publicNumber } from "@open-workspace/core/phone";
import { useT } from "@open-workspace/client-core/i18n";
import { callCapability } from "@open-workspace/client-core/capabilities";
import { Phone, X } from "@open-workspace/client-core/ui/icons";
import { SelectControl } from "@open-workspace/client-core/ui/Select";
import { Avatar } from "./common";
import { ActiveCall, duration, IncomingCall, type Member } from "./PhoneCall";
import { Backspace, Keypad } from "./PhoneKeypad";
import { connectPhone, previewPhone, usePhone, type PhoneRecord, type Preview } from "./call/phone";

export function usePhoneHistory() {
  const { enabled, updated } = usePhone();
  const [rows, setRows] = useState<PhoneRecord[]>([]);
  useEffect(() => {
    let active = true;
    if (enabled) void callCapability<{ entries: PhoneRecord[] }>("rtc.phone.history").then(r => { if (active) setRows(r.entries); }, () => undefined);
    return () => { active = false; };
  }, [enabled, updated]);
  return enabled ? rows : [];
}

export function PhoneHistory({ row, when, dial }: { row: PhoneRecord; when: string; dial(): void }) {
  const t = useT();
  const { extensions, lines, call } = usePhone();
  const changed = row.line ? !lines?.some(l => l.id === row.line) : !row.peer || !extensions?.some(e => !e.inactive && e.user === row.peer && e.number === row.number);
  return <li>
    <span className="mh-history-icon"><Phone size={18}/></span>
    <span><strong>{row.number || t("meet.phone.unknown")} · {row.lineName || t("meet.phone.internal")}</strong>
      <small>{when} · {t(row.incoming ? "meet.phone.incoming" : "meet.calls.outgoing")} · {t(`meet.phone.${row.result}`)}
        {row.diagnostic?.status && <bdi dir="ltr"> · SIP {row.diagnostic.status} {row.diagnostic.detail}</bdi>}
        {row.ended && row.answered ? ` · ${duration(row.ended - row.answered)}` : ""}</small></span>
    {!call && row.number && (changed ? <small>{t("meet.phone.changed")}</small> :
      <button className="mh-pill mh-pill-join" onClick={dial}>{t("meet.phone.review")}</button>)}
  </li>;
}

type Match = { name: string; number: string; member?: Member };
const clean = (value: string) => value.replace(/[() .-]/g, "");

function useContactMatches(query: string) {
  const [found, setFound] = useState<{ query: string; matches: Match[] }>();
  useEffect(() => {
    if (!query) return;
    type Contact = { name: { full: string }; phones: { value: string; e164?: string }[] };
    let active = true;
    const timer = setTimeout(() => {
      void callCapability<{ contacts: Contact[] }>("contacts.contact.list", { query, limit: 20 }).then(({ contacts }) => {
        if (!active) return;
        const matches: Match[] = [];
        for (const contact of contacts) {
          for (const phone of contact.phones) {
            const number = clean(phone.e164 || phone.value);
            if (/^\+?\d{3,15}$/.test(number) && number.includes(query)) matches.push({ name: contact.name.full, number });
          }
        }
        setFound({ query, matches });
      }, () => { if (active) setFound(undefined); });
    }, 200);
    return () => { active = false; clearTimeout(timer); };
  }, [query]);
  return found?.query === query ? found.matches : [];
}

function Suggestions({ matches, choose }: { matches: Match[]; choose(number: string): void }) {
  const t = useT();
  const [expanded, setExpanded] = useState(false);
  if (!matches.length) return null;
  const [first, ...more] = matches;
  function choice(match: Match) {
    return <button type="button" className="mp-match" key={match.number} onClick={() => choose(match.number)}>
      <Avatar name={match.name} picture={match.member?.picture} size={24}/>
      <b>{match.name}</b>
      <bdi dir="ltr">{match.number}</bdi>
    </button>;
  }
  return <div className="mp-matches" onBlur={e => { if (!e.currentTarget.contains(e.relatedTarget)) setExpanded(false); }}>
    {choice(first)}
    {!!more.length && <button type="button" className="mp-more" aria-expanded={expanded} onClick={() => setExpanded(!expanded)}>
      {expanded ? t("meet.phone.lessMatches") : t("meet.phone.moreMatches", { count: more.length })}
    </button>}
    {expanded && <div className="mp-options">{more.map(choice)}</div>}
  </div>;
}

interface PanelProps {
  failure?: PhoneRecord;
  query: string;
  setQuery(value: string): void;
  members: Member[];
  selected: boolean;
  pad: boolean;
  closePad(): void;
  line: string;
  setLine(value: string): void;
}

export function PhonePanel(props: PanelProps) {
  const t = useT();
  const { call, problem } = usePhone();
  if (call?.other) return <p className="mp-help">{t("meet.phone.occupied")}</p>;
  if (!call) return <Dialer {...props}/>;
  const member = !call.line ? props.members.find(m => m.userId === call.peer) : undefined;
  return <>
    {call.incoming && call.state === "ringing" ? <IncomingCall call={call} member={member}/> : <ActiveCall key={call.id} call={call} member={member} members={props.members}/>}
    {problem && <p role="alert" className="mh-problem">{t(`meet.phone.${problem}`)}</p>}
  </>;
}

function Dialer({ failure, query, setQuery, members, selected, pad, closePad, line, setLine }: PanelProps) {
  const t = useT();
  const { call, extensions, number, lines, ready, busy, problem, revision, updated } = usePhone();
  const input = useRef<HTMLInputElement>(null);
  const [preview, setPreview] = useState<Preview>();
  const [refused, setRefused] = useState(false);
  const digits = clean(query.trim());
  const local = extensions?.find(x => x.number === digits);
  const numeric = /^\+?\d+$/.test(digits);
  const matching = lines?.filter(l => {
    const candidate = l.office ? digits : publicNumber(digits, l.region);
    return (l.office ? candidate.length <= 8 : candidate.startsWith("+")) && l.prefixes.some(p => candidate.startsWith(p));
  }) ?? [];
  const outgoing = local ? "" : line || matching[0]?.id || "";
  const contacts = useContactMatches(pad && numeric && !local ? digits : "");
  const member = members.find(m => m.userId === local?.user);
  const personal = contacts.find(c => c.number === digits);
  const matches: Match[] = [];
  if (pad && numeric && !local) {
    for (const entry of extensions ?? []) {
      if (!entry.number.startsWith(digits)) continue;
      const person = members.find(m => m.userId === entry.user);
      if (person) matches.push({ name: person.name, number: entry.number, member: person });
    }
    for (const contact of contacts) {
      if (contact.number !== digits && !matches.some(m => m.number === contact.number)) matches.push(contact);
    }
  }
  useEffect(() => {
    let active = true;
    setPreview(undefined);
    setRefused(false);
    if (!numeric || local?.inactive || selected || !ready || call || digits.length < (digits.startsWith("+") ? 8 : 3)) return;
    const request = () => {
      void previewPhone(digits, outgoing || undefined).then(v => {
        if (active) { setPreview(v); setRefused(false); }
      }, () => {
        if (active) { setPreview(undefined); setRefused(true); }
      });
    };
    const wait = setTimeout(request, 240);
    const renewal = setInterval(request, 50000);
    return () => { active = false; clearTimeout(wait); clearInterval(renewal); };
  }, [digits, outgoing, numeric, local?.inactive, local?.user, selected, ready, call, revision, updated]);
  useEffect(() => { if (pad) input.current?.focus({ preventScroll: true }); }, [pad]);

  const chosenLine = lines?.find(l => l.id === outgoing);
  const target = !local?.inactive && preview?.recipient === local?.user && preview?.number === (chosenLine && !chosenLine.office ? publicNumber(digits, chosenLine.region) : digits) && (preview?.line ?? "") === outgoing ? preview : undefined;
  const chosen = lines?.find(l => l.id === target?.line);
  const me = <span className="mp-self"><Phone size={16}/>{t("meet.phone.me", { number: number ?? "" })}</span>;
  const emergency = t("meet.phone.emergency");
  const label = target ? t("meet.phone.dial", { number: target.number }) : t("meet.calls.call");
  const dial = <button type="button" className="mp-call" disabled={!target || busy || !ready || !!call} aria-label={label} title={label}
    onClick={() => { if (target) void connectPhone(target); }}><Phone size={pad ? 32 : 24} filled/></button>;

  function change(value: string) {
    const next = clean(value);
    if (!/^\+?[0-9*#]{0,20}$/.test(next)) return;
    setQuery(next);
    if (!next || (line && !lines?.some(l => l.id === line && (!l.office || !next.startsWith("+"))))) setLine("");
  }
  function press(key: string) { change(digits + key); }
  function erase() {
    change(digits.slice(0, -1));
    if (digits.length === 1) input.current?.focus();
  }
  function onKey(event: KeyboardEvent<HTMLElement>) {
    if (event.key === "Escape") { event.preventDefault(); closePad(); return; }
    if (event.target === input.current || event.target instanceof HTMLSelectElement || event.ctrlKey || event.metaKey || event.altKey) return;
    if (event.key === "Backspace") erase();
    else if (/^[0-9+*#]$/.test(event.key)) press(event.key);
    else return;
    event.preventDefault();
  }

  const route = <div className="mp-route" aria-live="polite">
    {!ready ? t("meet.phone.down") : busy ? t("meet.phone.calling") : local?.inactive ? t("meet.phone.inactiveReason") : target && local ? <>
      {member && <Avatar id={member.userId} name={member.name} picture={member.picture} size={32}/>}
      <b>{member?.name ?? t("meet.phone.internal")}</b>
      <span>{t("meet.phone.extension", { number: digits })}</span>
    </> : target && chosen ? <>
      {personal && <b>{personal.name}</b>}
      {digits !== target.number && <bdi dir="ltr">{target.number}</bdi>}
      <span>{t("meet.phone.company", { name: chosen.name, number: target.from })}</span>
      <small>{t("meet.phone.charges")}</small>
    </> : personal && refused ? <>
      <b>{personal.name}</b>
      <small>{t("meet.phone.denied")}</small>
    </> : matches.length ? <Suggestions key={digits} matches={matches} choose={change}/> :
      (refused || digits.includes("*") || digits.includes("#")) ? t("meet.phone.denied") : !pad && t("meet.phone.hint")}
  </div>;
  const picker = numeric && !local && !!lines && lines.length > 1 && <SelectControl aria-label={t("meet.phone.from")} value={outgoing} onChange={e => setLine(e.target.value)}>
    <option value="">{t("meet.phone.from")}</option>
    {lines.map(l => <option value={l.id} key={l.id}>{l.name} · {l.number}</option>)}
  </SelectControl>;
  const failed = target && failure && failure.number === target.number && failure.line === target.line ? failure.diagnostic : undefined;
  const error = problem ? <p role="alert" className="mh-problem">{t(`meet.phone.${problem}`)}</p> :
    failed && <p role="alert" className="mh-problem mp-failure">
      {failed.status && <bdi dir="ltr">SIP {failed.status} {failed.detail}</bdi>}
      {t(failed.mediaError || failed.status === 488 ? "meet.phone.codec" : failed.status === 486 ? "meet.phone.busy" : "meet.phone.refused")}
    </p>;
  if (!pad) return <>
    {selected
      ? numeric && <p className="mp-help">{t("meet.phone.selected")}</p>
      : <div className="mp-info">{me}<span>{t(ready ? "meet.phone.emergency" : "meet.phone.down")}</span></div>}
    {numeric && !selected && <div className="mp-preview">{route}{picker}{dial}</div>}
    {error}
  </>;
  return <div className="mp-dial" onKeyDown={onKey} onPaste={e => {
    if (e.target === input.current || e.target instanceof HTMLSelectElement) return;
    e.preventDefault();
    change(e.clipboardData.getData("text").trim());
  }}>
    <div className="mp-top">
      {picker || me}
      <button type="button" className="mp-phone-icon" aria-label={t("meet.phone.closeKeypad")} title={t("meet.phone.closeKeypad")} onClick={closePad}><X size={24}/></button>
    </div>
    <div className="mp-readout">
      <input ref={input} className={digits.length > 14 ? "long" : digits.length > 9 ? "medium" : ""} type="tel" inputMode="none" autoComplete="off"
        dir="ltr" aria-label={t("meet.phone.number")} placeholder={t("meet.phone.empty")} value={digits} onChange={e => change(e.target.value)}/>
      {route}
    </div>
    <Keypad press={press} plus={() => change("+" + digits)}/>
    <div className="mp-call-actions">
      {dial}
      {digits && <Backspace erase={erase} clear={() => { change(""); input.current?.focus(); }}/>}
    </div>
    {error || <p className="mp-disclaimer">{emergency}</p>}
  </div>;
}
