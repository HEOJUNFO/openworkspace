import { useId, useState } from "react";
import { Avatar } from "@open-workspace/client-core/AccountMenu";
import { useSession } from "@open-workspace/client-core/account";
import { adminPages } from "@open-workspace/client-core/admin";
import { useT } from "@open-workspace/client-core/i18n";
import { Check, Lock } from "@open-workspace/client-core/ui/icons";
import { OWN_ACCOUNTS } from "@open-workspace/core/accounts";
import { isStarterTeamMember, type Member } from "@open-workspace/core/organization";
import type { Line } from "./BusinessPhone";
import { MemberAccess, memberLines } from "./PhoneAccess";

export interface Assignment { user: string; number: string }
const reservedPrefix = /^(110|112|119|120|911|999)/;
const starterPacksRoute = "#/admin/p/organization.starterPacks";

export type SetupStep = 0 | 1 | 2 | 3;

export function extensionErrors(extensions: Assignment[]) {
  const used = new Set<string>();
  const errors = new Map<string, string>();
  for (const { number } of extensions) {
    if (!/^[1-9]\d{3,7}$/.test(number)) errors.set(number, "admin.phone.formatExtension");
    else if (reservedPrefix.test(number)) errors.set(number, "admin.phone.reserved");
    else if (used.has(number)) errors.set(number, "admin.phone.duplicate");
    used.add(number);
  }
  return errors;
}

export function SetupProgress({ step }: { step: SetupStep }) {
  const t = useT();
  const labels = [t("admin.phone.membersStep"), t("admin.phone.numbersStep"), t("admin.phone.try")];
  return <ol className="bp-steps">
    {labels.map((label, index) => <li key={index} aria-current={step === index + 1 ? "step" : undefined}>
      <b aria-hidden>{step > index + 1 ? <Check size={16}/> : index + 1}</b>{label}
    </li>)}
  </ol>;
}

function Identity({ member, status, signIn, checkbox }: { member: Member; status?: string; signIn: boolean; checkbox?: string }) {
  const t = useT();
  return <span className="bp-person">
    <Avatar user={{ id: member.userId, name: member.name, picture: member.picture }} size={32}/>
    <span>
      {checkbox ? <label htmlFor={checkbox}>{member.name}</label> : member.name}
      {signIn ? <a className="bp-login" href={starterPacksRoute + "?fromCalls=" + encodeURIComponent(member.userId)}>
        {t("admin.phone.setupLogin")}
      </a> : status && <small>{status}</small>}
    </span>
  </span>;
}

export function PhoneExtensions({ step, members, pending, extensions, busy, dirty, errors, lines, onAccess, onChange }: {
  step: SetupStep; members: Member[]; pending: string[]; extensions: Assignment[]; busy: boolean;
  dirty: boolean;
  lines: Line[]; onAccess(member: Member): void;
  errors: Map<string, string>; onChange(next: Assignment[]): void;
}) {
  const t = useT();
  const id = useId();
  const accounts = useSession()?.methods.some(method => method.id === OWN_ACCOUNTS);
  const canShare = !!accounts && !busy && !dirty && (step === 0 || step === 3)
    && adminPages().some(page => `#/admin/p/${page.id}` === starterPacksRoute);
  const [filter, setFilter] = useState("");
  const [editing, setEditing] = useState<string>();
  const query = filter.trim().toLowerCase();
  const assigned = new Map(extensions.map(entry => [entry.user, entry]));
  const current = new Set(members.map(m => m.userId));
  const access = memberLines(lines);
  const choosing = step === 0 || step === 1;
  const visible = members.filter(m => choosing
    ? !query || m.userId === editing || m.name.toLowerCase().includes(query) || assigned.get(m.userId)?.number.includes(query)
    : assigned.has(m.userId));
  const missing = visible.filter(m => !assigned.has(m.userId));
  function assign(people: Member[]) {
    const used = new Set(extensions.map(entry => entry.number));
    const prefixes = lines.filter(line => line.office).flatMap(line => line.prefixes).filter(prefix => /^[1-9]\d{1,7}$/.test(prefix));
    let next = 1001;
    const additions = people.map(({ userId }) => {
      while (next <= 9999 && (used.has(String(next)) || reservedPrefix.test(String(next)) ||
        prefixes.some(prefix => String(next).startsWith(prefix)))) next++;
      if (next > 9999) return { user: userId, number: "" };
      return { user: userId, number: String(next++) };
    });
    onChange([...extensions, ...additions]);
  }
  function remove(user: string) {
    onChange(extensions.filter(entry => entry.user !== user));
  }

  return <>
    {!step && <p className="bp-copy">{t("admin.phone.memberHint")}</p>}
    {choosing && members.length > 1 && <div className="bp-row bp-filter">
      <input type="search" className="ad-input" value={filter} aria-label={t("admin.phone.findMember")}
        placeholder={t("admin.phone.findMember")} onChange={e => setFilter(e.target.value)}/>
      {!!missing.length && <button type="button" className="ad-text-button" disabled={busy || missing.length + assigned.size > 1000}
        onClick={() => assign(missing)}>{t("admin.phone.assignAll", { count: missing.length })}</button>}
    </div>}
    <div className={step ? "bp-list" : "bp-list bp-roster"}>
      {!step && !!visible.length && <div className="bp-columns" aria-hidden>
        <span>{t("admin.phone.memberColumn")}</span><span>{t("admin.phone.extension")}</span>
        <span>{t("admin.phone.direct")}</span><span>{t("admin.phone.permission")}</span>
      </div>}
      {!visible.length && <p className="bp-copy bp-row">{t("admin.phone.noMembers")}</p>}
      {visible.map(m => {
        const entry = assigned.get(m.userId);
        const temporary = isStarterTeamMember(m);
        const inactive = pending.includes(m.userId);
        const status = temporary ? t(inactive ? "admin.phone.inactive" : "admin.phone.activeLogin") : undefined;
        const checkbox = choosing ? id + "-" + m.userId : undefined;
        const routes = access.get(m.userId);
        const error = entry && errors.get(entry.number);
        return <div key={m.userId} className="bp-row bp-member" data-chosen={step === 1 && !!entry}>
          <span className="bp-employee">
            {choosing && <input id={checkbox} type="checkbox" aria-label={m.name} disabled={busy || !!routes || !entry && assigned.size >= 1000}
              title={routes ? t("admin.phone.unlink") : undefined} checked={!!entry} onChange={e => e.target.checked ? assign([m]) : remove(m.userId)}/>}
            <Identity member={m} checkbox={checkbox} status={status} signIn={canShare && temporary && inactive && !!entry}/>
          </span>
          {entry && (step === 1 || step === 3
            ? <bdi dir="ltr">{entry.number}</bdi>
            : <label className="bp-number"><span>{t("admin.phone.extension")}</span><input className="ad-input" inputMode="numeric" dir="ltr" maxLength={8}
              value={entry.number} disabled={busy} aria-invalid={!!error} aria-label={t("admin.phone.for", { name: m.name })}
              onFocus={() => setEditing(m.userId)} onBlur={() => setEditing(undefined)}
              onChange={e => onChange(extensions.map(x => x === entry ? { ...x, number: e.target.value } : x))}/></label>)}
          {!step && entry && temporary && <div className="bp-internal">
            <span aria-hidden>—</span>
            <span><span className="bp-permission"><Lock size={16}/>{t("admin.phone.internalOnly")}</span></span>
          </div>}
          {!step && entry && !temporary && <MemberAccess member={m} incoming={routes?.incoming ?? []} outgoing={routes?.outgoing ?? []}
            busy={busy} open={() => onAccess(m)}/>}
          {error && step !== 1 && <p className="ad-error" role="alert">{t(error)}</p>}
        </div>;
      })}
      {extensions.filter(x => !current.has(x.user)).map(x => <div key={x.user} className="bp-row">
        {t("admin.phone.former")} · {x.number}
        {choosing && <button className="ad-button" disabled={busy} onClick={() => remove(x.user)}>{t("admin.phone.remove")}</button>}
      </div>)}
    </div>
  </>;
}
