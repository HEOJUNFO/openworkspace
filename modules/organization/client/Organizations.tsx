import { useState } from "react";
import { useAdminList } from "@open-workspace/client-core/admin";
import { refreshSession, switchWorkspace, useSession } from "@open-workspace/client-core/account";
import { useT } from "@open-workspace/client-core/i18n";
import { LoadingBar } from "@open-workspace/client-core/ui/LoadingBar";
import { Building } from "@open-workspace/client-core/ui/icons";
import type { Organization } from "@open-workspace/core/organization";
import { capability, Failure, FormDialog, Heading, useAnswer, useDate, useReader } from "./shared";

type Listed = Organization & { members?: number; role?: string };

/**
 * Account › Organizations, for the deployment's administrators: every organization the deployment holds, and a new
 * one. Whoever makes an organization is its first owner and can hand it to someone by inviting them as an owner.
 */
export default function Organizations() {
  const t = useT();
  const date = useDate();
  const reader = useReader();
  const session = useSession();
  const [switching, setSwitching] = useState(false);
  const organizations = useAnswer<Listed[]>(reader.deployment ? "organization.organization.list" : undefined);
  const [query, setQuery] = useState("");
  const term = query.trim().toLocaleLowerCase();
  const page = useAdminList(organizations.answer?.filter(org => org.name.toLocaleLowerCase().includes(term)), term);
  const [creating, setCreating] = useState(false);
  const [failure, setFailure] = useState("");
  async function change(id: string) {
    setFailure("");
    setSwitching(true);
    try {
      await switchWorkspace(id, "#/admin");
    } catch {
      setFailure(t("organization.organizations.failed"));
      setSwitching(false);
    }
  }
  if (!reader.deployment) return <><Heading title={t("organization.organizations.title")}/><p className="ad-message">{t("organization.organizations.deploymentOnly")}</p></>;
  return <>
    <Heading title={t("organization.organizations.title")} lead={t("organization.organizations.lead")}>
      <button type="button" className="ad-button primary" onClick={() => setCreating(true)}><Building size={16}/>{t("organization.organizations.create")}</button>
    </Heading>
    <Failure text={organizations.failure || failure}/>
    {!organizations.answer && !organizations.failure && <LoadingBar/>}
    {organizations.answer && (organizations.answer.length > 20 || query) && <div className="ad-filters">
      <input type="search" className="ad-input" value={query} onChange={event => setQuery(event.target.value)}
        aria-label={t("organization.organizations.search")} placeholder={t("organization.organizations.search")}/>
      {page.controls}
    </div>}
    {organizations.answer && !page.rows.length && term && <p className="ad-message" role="status">{t("workspace.admin.noMatches")}</p>}
    {organizations.answer && page.rows.length > 0 && <div className="og-table-wrap"><table className="ad-table ad-records og-table" aria-label={t("organization.organizations.title")}>
      <thead><tr><th>{t("organization.name")}</th><th>{t("organization.organizations.members")}</th><th>{t("organization.account.joining")}</th>
        <th>{t("organization.organizations.created")}</th><th><span className="og-hidden">{t("organization.actions")}</span></th></tr></thead>
      <tbody>{page.rows.map((organization) => <tr key={organization.id}>
        <td className="ad-record-title">{organization.name}</td>
        <td data-label={t("organization.organizations.members")}>{organization.members ?? "—"}</td>
        <td data-label={t("organization.account.joining")}>{t(`organization.join.${organization.joinPolicy}`)}</td>
        <td data-label={t("organization.organizations.created")}>{date(organization.createdAt)}</td>
        <td className="og-row-actions">{organization.id === session?.principal?.workspace?.id
          ? t("organization.organizations.current")
          : session?.workspaces?.some(org => org.id === organization.id)
            ? <button type="button" className="ad-button" disabled={switching}
                onClick={() => void change(organization.id)}>{t("organization.organizations.open")}</button>
            : t("organization.organizations.noMembership")}</td>
      </tr>)}</tbody>
    </table></div>}
    {creating && <CreateOrganization onClose={() => setCreating(false)} onDone={organization => {
      if ((organizations.answer?.length ?? 0) >= 20 || query) setQuery(organization.name);
      organizations.reload();
      void refreshSession();
    }}/>}
  </>;
}

export function CreateOrganization({ onClose, onDone, openAfterCreate = false }: {
  onClose: () => void; onDone: (organization: Organization) => void | Promise<void>; openAfterCreate?: boolean;
}) {
  const t = useT();
  const [name, setName] = useState("");
  const [owner, setOwner] = useState("");
  return <FormDialog title={t("organization.organizations.create")} action={t(openAfterCreate ? "organization.starterPack.createAndOpen" : "organization.create")} disabled={!name.trim()} onClose={onClose}
    onSubmit={() => capability<Organization>("organization.organization.create", { name: name.trim(), ...(owner.trim() ? { owner: owner.trim() } : {}) }).then(onDone)}>
    <p>{t(openAfterCreate ? "organization.starterPack.newLead" : "organization.organizations.createLead")}</p>
    <label className="og-field">{t("organization.name")}<input value={name} onChange={(event) => setName(event.target.value)} required/></label>
    {!openAfterCreate && <label className="og-field">{t("organization.organizations.owner")}<input type="email" value={owner} onChange={(event) => setOwner(event.target.value)}/></label>}
  </FormDialog>;
}
