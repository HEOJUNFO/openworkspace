import { PersonChip } from "@open-workspace/client-core/people/PersonCard";
import { displayDate } from "@open-workspace/client-core/model";
import { useCallback, useEffect, useId, useRef, useState, type FormEvent, type ReactNode } from "react";
import { useSession } from "@open-workspace/client-core/account";
import { holdsPrivilege, isSuperAdministrator, useAdminGrants } from "@open-workspace/client-core/admin";
import { CapabilityRefusal, callCapability as capability } from "@open-workspace/client-core/capabilities";
import { translateText, useLocale, useT } from "@open-workspace/client-core/i18n";
import { Checkbox } from "@open-workspace/client-core/ui/Checkbox";
import { Button } from "@open-workspace/client-core/ui/Button";
import { errorText, Modal } from "@open-workspace/client-core/shell";
import { isPrebuiltAdminRoleId, type AdminPrivilegeDefinition } from "@open-workspace/core/admin-roles";
import type { AdminPrivilegeId } from "@open-workspace/core/admin-privileges";
import { administers, type Member, type WorkspaceRole } from "@open-workspace/core/organization";
import "./organization.css";

export { capability };

/** Only registry roles have translated labels. A custom role's name and description belong to its author. */
export function adminRoleText(id: string, text: string = id, part: "name" | "description" = "name") {
  if (!isPrebuiltAdminRoleId(id)) return text;
  return translateText(`organization.admin.role.${id.slice("prebuilt:".length)}.${part}`, text);
}

export function privilegeName(privilege: AdminPrivilegeDefinition) {
  return translateText(`organization.admin.privilege.${privilege.id}.name`, privilege.name ?? privilege.id);
}

export function HeadsDialog({ title, lead, headIds, members, onClose, save }: {
  title: string;
  lead: string;
  headIds: string[];
  members: readonly Member[];
  onClose: () => void;
  save: (selected: string[]) => Promise<void>;
}) {
  const t = useT();
  const eligible = members.filter((entry) => entry.state === "active" && entry.role !== "guest");
  const [selected, setSelected] = useState(headIds);
  const toggle = (userId: string) => {
    setSelected((current) => current.includes(userId) ? current.filter((id) => id !== userId) : [...current, userId]);
  };
  const changed = selected.length !== headIds.length || selected.some((id, index) => headIds[index] !== id);
  return <FormDialog title={title} action={t("organization.save")} disabled={!changed} onClose={onClose} onSubmit={() => save(selected)}>
    <p>{lead}</p>
    <MemberChecklist members={eligible} selected={selected} toggle={toggle} removeLabel="organization.account.removeHead"/>
  </FormDialog>;
}

export function MemberChecklist({ members, selected, toggle, removeLabel, disabled }: {
  members: readonly Member[];
  selected: string[];
  toggle: (userId: string) => void;
  removeLabel: string;
  disabled?: boolean;
}) {
  const t = useT();
  const [query, setQuery] = useState("");
  const [limit, setLimit] = useState(50);
  const filter = query.trim().toLowerCase();
  const visible = members.filter(entry => !filter || [entry.name, entry.email].some(value => value?.toLowerCase().includes(filter)));
  const byId = new Map(members.map(entry => [entry.userId, entry]));
  const field = useId();
  return <>
    <input type="search" className="ad-input og-heads-filter" disabled={disabled} value={query} onChange={event => { setQuery(event.target.value); setLimit(50); }}
      placeholder={t("organization.groups.searchMembers")} aria-label={t("organization.groups.searchMembers")}/>
    {selected.length > 0 && <div className="og-dept-heads">
      {selected.map(id => {
        const name = byId.get(id)?.name ?? id;
        return <button type="button" className="og-dept-head-chip" key={id} disabled={disabled} onClick={() => toggle(id)}
          aria-label={t(removeLabel, { name })}>
          <PersonChip id={id} name={name} picture={byId.get(id)?.picture} size={22} embedded defer/><span aria-hidden="true">×</span>
        </button>;
      })}
    </div>}
    <div className="og-dept-checklist og-heads-list" key={filter}>
      {!visible.length && <span role="status">{t("organization.groups.noMatchingMembers")}</span>}
      {visible.slice(0, limit).map(member => <div key={member.userId} className="og-check">
        <Checkbox disabled={disabled} id={field + member.userId} checked={selected.includes(member.userId)} onChange={() => toggle(member.userId)}/>
        <PersonChip id={member.userId} name={member.name} picture={member.picture} size={32} avatarOnly defer/>
        <label htmlFor={field + member.userId}><bdi>{member.name}</bdi>{member.email && <small>{member.email}</small>}</label>
      </div>)}
      {visible.length > limit && <button type="button" className="ad-text-button" onClick={() => setLimit(limit + 50)}>{t("workspace.people.more")}</button>}
    </div>
  </>;
}

/** What a refusal says to the reader: the server's reason, or, for a refusal of who is asking, the page's own words. */
export function useRefusal() {
  const t = useT();
  return useCallback((error: unknown) => error instanceof CapabilityRefusal && (error.code === "forbidden" || error.code === "unauthenticated")
    ? (error.message && error.message !== "Forbidden" ? error.message : t("organization.notAllowed"))
    : errorText(error), [t]);
}

/** A capability's answer, read when the page opens and again on `reload`. Without an id nothing is asked. */
export function useAnswer<T>(id: string | undefined, input: object = {}, revision = 0) {
  const locale = useLocale();
  const refusal = useRefusal();
  const [answer, setAnswer] = useState<T>();
  const [failure, setFailure] = useState("");
  const key = JSON.stringify(input);
  const pass = useRef(0);
  const reload = useCallback(() => {
    const version = ++pass.current;
    if (!id) return;
    capability<T>(id, JSON.parse(key) as object)
      .then((value) => { if (pass.current === version) { setAnswer(value); setFailure(""); } })
      .catch((error: unknown) => { if (pass.current === version) setFailure(refusal(error)); });
  // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [id, key, locale]);
  useEffect(reload, [reload, revision]);
  return { answer, failure, reload };
}

/**
 * Who is reading: their id, their role in the organization, and whether they administer the deployment. `administers`
 * also holds for a member whose admin role gives one of `privileges` over the whole organization (BP57), which is what
 * the page's own capabilities ask for; `holds` asks about one more privilege, and `whole` says the reader has the whole
 * organization's administration, which changing its administrators takes. `administrator` is
 * the membership or the deployment alone: some capabilities ask for that and refuse every assigned role.
 */
export function useReader(...privileges: readonly AdminPrivilegeId[]) {
  const who = useSession();
  const grants = useAdminGrants();
  const principal = who?.principal;
  const role: WorkspaceRole | undefined = principal?.workspace?.role;
  const deployment = Boolean(principal?.scopes.includes("admin"));
  const administrator = deployment || administers(role);
  const whole = administrator || isSuperAdministrator(grants);
  const holds = (...asked: readonly AdminPrivilegeId[]) => whole || holdsPrivilege(grants, ...asked);
  return { id: principal?.user.id, role, deployment, administers: holds(...privileges), administrator, whole, holds, owner: deployment || role === "owner" };
}

export function useDate() {
  const locale = useLocale();
  return (time: number | undefined) => time ? displayDate(time, locale, { dateStyle: "medium" }) : "—";
}

/** The page's heading, its lead and the buttons that act on the whole page. */
export function Heading({ title, lead, children }: { title: string; lead?: string; children?: ReactNode }) {
  return <div className="og-heading">
    <div><h1>{title}</h1>{lead && <p className="ad-lead">{lead}</p>}</div>
    {children && <div className="og-heading-actions">{children}</div>}
  </div>;
}

/** A line saying what went wrong, beside the part it went wrong in. */
export function Failure({ text }: { text: string }) {
  return text ? <p className="ad-error" role="alert">{text}</p> : null;
}

/**
 * A dialog with a form, as Google's console asks for an address or a name: a title, the fields, and Cancel beside
 * the button that does it. It stays open with the reason when the server refuses.
 */
export function FormDialog({ title, action, onClose, onSubmit, onNext, onBack, disabled, destructive, children }: {
  onNext?: () => void; onBack?: () => void;
  title: string; action: string; onClose: () => void; onSubmit: () => Promise<unknown>; disabled?: boolean; destructive?: boolean; children?: ReactNode;
}) {
  const t = useT();
  const refusal = useRefusal();
  const [busy, setBusy] = useState(false);
  const [failure, setFailure] = useState("");
  const heading = useRef<HTMLHeadingElement>(null);
  function changeStep(go: () => void) {
    setFailure("");
    go();
    heading.current?.focus();
  }
  const submit = async (event: FormEvent) => {
    event.preventDefault();
    if (busy || disabled) return;
    if (onNext) return changeStep(onNext);
    setBusy(true);
    try { await onSubmit(); onClose(); } catch (error) { setFailure(refusal(error)); setBusy(false); }
  };
  return <Modal className="file-dialog og-dialog" labelledBy="og-dialog-title" onClose={() => { if (!busy) onClose(); }}>
    <form onSubmit={(event) => void submit(event)}>
      <h2 id="og-dialog-title" ref={heading} tabIndex={onNext || onBack ? -1 : undefined}>{title}</h2>
      {children}
      {failure && <p className="error" role="alert">{failure}</p>}
      <div className="dialog-actions">
        <Button type="button" variant="text" disabled={busy} onClick={onClose}>{t("organization.cancel")}</Button>
        {onBack && <Button type="button" variant="text" disabled={busy} onClick={() => changeStep(onBack)}>{t("organization.previousStep")}</Button>}
        <Button type="submit" variant={destructive ? "danger" : "filled"} disabled={busy || disabled}>{action}</Button>
      </div>
    </form>
  </Modal>;
}

/** A role's name in the reader's language. */
export function useRoleName() {
  const t = useT();
  return (role: WorkspaceRole) => t(`organization.role.${role}`);
}
