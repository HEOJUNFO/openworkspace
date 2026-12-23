import { DepartmentSelect } from "@open-workspace/client-core/people/DepartmentPicker";
import { PeopleSelect } from "@open-workspace/client-core/people/PeoplePicker";
import { PersonChip } from "@open-workspace/client-core/people/PersonCard";
import { useEffect, useMemo, useState } from "react";
import type { AdminPageProps } from "@open-workspace/client-core/admin";
import { Avatar } from "@open-workspace/client-core/AccountMenu";
import { translateText, useT } from "@open-workspace/client-core/i18n";
import { provideAdminSurface } from "@open-workspace/client-core/surface";
import { LoadingBar } from "@open-workspace/client-core/ui/LoadingBar";
import { ChevronDown, ChevronRight, Lock, Pencil, Plus, Trash2 } from "@open-workspace/client-core/ui/icons";
import { Checkbox } from "@open-workspace/client-core/ui/Checkbox";
import { SelectControl } from "@open-workspace/client-core/ui/Select";
import { TextField } from "@open-workspace/client-core/ui/TextField";
import {
  adminPrivilegeIds,
  adminRoleCapabilities,
  type AdminPrivilegeDefinition,
  type AdminRole,
  type AdminRoleAssignment,
  type AdminRoleScopeKind,
} from "@open-workspace/core/admin-roles";
import {
  adminScopeCapabilities,
  DEFAULT_DEPARTMENT_ADMIN_ROLE,
  delegatableAdminPrivileges,
  isDescendantPath,
  departmentCapabilities,
  type AdminScope,
  type DelegatableAdminPrivilege,
  type Department,
} from "@open-workspace/core/departments";
import { workspaceRoles, type Group, type Member } from "@open-workspace/core/organization";
import { adminRoleText, capability, Failure, FormDialog, Heading, privilegeName, useAnswer, useReader, useRefusal, useRoleName } from "./shared";
import { MemberGrants, MemberSelector } from "./MemberGrants";

/**
 * Account › Admin roles:
 * 1. Core workspace roles (owner, admin, member, guest).
 * 2. Prebuilt & custom administrator roles with module-grouped privilege catalog (BP57 Step A; ROL-BP-001, ROL-BP-002).
 * 3. Scoped administrator role assignments (org-wide or department-scoped; ROL-BP-003, ROL-BP-004).
 * 4. Delegated department administrator scopes (`workspace_admin_scopes`; BP51 Step B, DEP-019, DEP-020).
 */
export default function Roles(props: AdminPageProps) {
  return <RoleDirectory key={props.route} {...props}/>;
}

function RoleDirectory({ route, delegatedScopes, roleAssignments }: AdminPageProps) {
  const t = useT();
  const reader = useReader();
  const refusal = useRefusal();
  const roleName = useRoleName();
  const members = useAnswer<Member[]>("organization.member.list");
  const groups = useAnswer<Group[]>("organization.group.list");
  const departments = useAnswer<{ departments: Department[] }>(departmentCapabilities.list.id, {});
  // Organization-wide delegation managers may have no department assignment of their own.
  const readsScopes = reader.holds(adminPrivilegeIds.adminScopesManage) || Boolean(delegatedScopes?.length);
  const scopes = useAnswer<{ scopes: AdminScope[] }>(readsScopes ? adminScopeCapabilities.list.id : undefined, {});
  // Department delegation alone does not grant read access to the organization's role catalog.
  const canManageAdminRoles = reader.whole || Boolean(roleAssignments?.some(entry =>
    entry.effectivePrivileges?.includes(adminPrivilegeIds.adminRolesManage)));
  const privilegesCatalog = useAnswer<{ privileges: AdminPrivilegeDefinition[] }>(canManageAdminRoles ? adminRoleCapabilities.privilegesList.id : undefined);
  const adminRoles = useAnswer<{ roles: AdminRole[] }>(canManageAdminRoles ? adminRoleCapabilities.list.id : undefined);
  const assignments = useAnswer<{ assignments: AdminRoleAssignment[] }>(canManageAdminRoles ? adminRoleCapabilities.assignmentList.id : undefined);
  const canChoosePrivileges = !canManageAdminRoles || Boolean(privilegesCatalog.answer);

  const [assigning, setAssigning] = useState(false);
  const [revoking, setRevoking] = useState<AdminScope>();
  const [creatingRole, setCreatingRole] = useState(false);
  const [editingRole, setEditingRole] = useState<AdminRole>();
  const [deletingRole, setDeletingRole] = useState<AdminRole>();
  const [assigningAdminRole, setAssigningAdminRole] = useState(false);
  const [revokingAssignment, setRevokingAssignment] = useState<AdminRoleAssignment>();
  const [actionError, setActionError] = useState("");
  const [revision, setRevision] = useState(0);
  const member = members.answer?.find(person => route === "person/" + encodeURIComponent(person.userId));

  useEffect(() => provideAdminSurface({
    app: "admin",
    page: "console.roles",
    ...(editingRole ? { selectedRoleId: editingRole.id } : deletingRole ? { selectedRoleId: deletingRole.id } : {}),
  }, "#/admin/p/console.roles", "editor"), [editingRole, deletingRole]);

  const effectivePrivileges = useMemo(
    () => new Set([
      ...(delegatedScopes ?? []).flatMap((scope) => scope.privileges),
      ...(roleAssignments ?? []).flatMap((entry) => entry.effectivePrivileges ?? []),
    ]),
    [delegatedScopes, roleAssignments],
  );
  const canManageScopes = reader.whole || effectivePrivileges.has(adminPrivilegeIds.adminScopesManage);

  const deptById = useMemo(
    () => new Map((departments.answer?.departments ?? []).map((dept) => [dept.id, dept])),
    [departments.answer],
  );
  const privileges = useMemo(() => (privilegesCatalog.answer?.privileges ?? []).map(privilege => ({
    ...privilege,
    name: privilegeName(privilege),
    description: translateText(`organization.admin.privilege.${privilege.id}.description`, privilege.description),
    registryText: [privilege.name, privilege.description].join(" "),
  })), [privilegesCatalog.answer, t]);
  const privilegeById = useMemo(() => new Map(privileges.map(privilege => [privilege.id, privilege])), [privileges]);
  const holders = (role: string) => (members.answer ?? []).filter((member) => member.role === role && member.state === "active");
  const activeMembers = useMemo(
    () => (members.answer ?? []).filter((member) => member.state === "active" && member.role !== "guest"),
    [members.answer],
  );
  // Nested groups and join policies are checked again on the server at assignment time.
  const manualGroups = useMemo(
    () => (groups.answer ?? []).filter(group => (group.kind ?? "standard") === "standard"),
    [groups.answer],
  );
  const activeDepartments = useMemo(
    () => (departments.answer?.departments ?? []).filter((dept) => dept.state === "active"),
    [departments.answer],
  );
  // Offer only the intersection for this target, including privileges received through groups.
  // The server rechecks the current assignments and target subtree on every write.
  function inScope(privilege: string, id: string, descendants: boolean) {
    if (reader.whole) return true;
    const unit = deptById.get(id);
    const covers = (target: { departmentId: string; includeDescendants: boolean }) => {
      if (target.departmentId === id) return !descendants || target.includeDescendants;
      const root = deptById.get(target.departmentId);
      return Boolean(target.includeDescendants && unit && root && isDescendantPath(unit.path, root.path));
    };
    return Boolean(roleAssignments?.some(entry => entry.effectivePrivileges?.includes(privilege)
      && (entry.scopeKind === "organization" || entry.scopes.some(covers))) ||
      delegatedScopes?.some(entry => entry.privileges.some(id => id === privilege) && entry.scopes.some(covers)));
  }
  const targets = activeDepartments.filter(unit => inScope(adminPrivilegeIds.adminScopesManage, unit.id, false));
  const requestedDepartment = targets.find(unit => route === "department/" + encodeURIComponent(unit.id));
  const assignHere = requestedDepartment && canManageScopes && readsScopes && canChoosePrivileges;
  // A department delegation also has a role assignment. Offer its department controls only once.
  const scopeIds = new Set(scopes.answer?.scopes.map(scope => scope.id));
  const roleGrants = readsScopes && !scopes.answer ? undefined
    : assignments.answer?.assignments.filter(assignment => !scopeIds.has(assignment.id));
  function coversOrganization(privilege: string) {
    return reader.whole || Boolean(roleAssignments?.some(entry =>
      entry.scopeKind === "organization" && entry.effectivePrivileges?.includes(privilege)));
  }
  function canAssignRole(role: AdminRole, departmentId?: string, descendants = false) {
    if (departmentId && !role.departmentScopable) return false;
    if (role.allPrivileges) return reader.whole;
    return [adminPrivilegeIds.adminRolesManage, ...role.privileges].every(privilege =>
      departmentId ? inScope(privilege, departmentId, descendants) : coversOrganization(privilege));
  }
  function canRevoke(grant: AdminScope | AdminRoleAssignment) {
    if (reader.whole) return true;
    // A visible assignment can include privileges the caller cannot delegate or withdraw.
    const scoped = "role" in grant;
    if (scoped && grant.principalKind === "user" &&
        members.answer?.some(person => person.userId === grant.principalId && (person.role === "admin" || person.role === "owner"))) return false;
    const needed = scoped ? grant.privileges : grant.effectivePrivileges;
    if (!needed?.length) return false;
    const required = [scoped ? adminPrivilegeIds.adminScopesManage : adminPrivilegeIds.adminRolesManage, ...needed];
    if (!scoped && grant.scopeKind === "organization") {
      return required.every(coversOrganization);
    }
    return grant.scopes.length > 0 && grant.scopes.every(target =>
      required.every(id => inScope(id, target.departmentId, target.includeDescendants)));
  }

  const reloadAll = () => {
    setRevision(value => value + 1);
    adminRoles.reload();
    assignments.reload();
    scopes.reload();
  };

  return <>
    <MemberSelector members={members.answer ?? []} selected={member}/>
    {route.startsWith("person/") ? <>
      <Failure text={members.failure || assignments.failure || scopes.failure || actionError}/>
      {member ? !assignments.failure && !scopes.failure && <MemberGrants member={member} members={members.answer ?? []}
        assignments={canManageAdminRoles ? roleGrants : []}
        scopes={readsScopes ? scopes.answer?.scopes : []} revision={revision}
        departments={deptById} catalog={privilegeById}
        assignRole={canManageAdminRoles && adminRoles.answer ? () => setAssigningAdminRole(true) : undefined}
        assignScope={canManageScopes && canChoosePrivileges && targets.length && (reader.whole || member.role === "member") ? () => setAssigning(true) : undefined}
        canRevoke={canRevoke} revoke={grant => "role" in grant ? setRevoking(grant) : setRevokingAssignment(grant)}/>
        : !members.failure && (members.answer ? <p role="status">{t("organization.grants.unavailable")}</p> : <LoadingBar label={t("organization.loading")}/>)}
    </> : <>
    <Heading title={t("organization.roles.title")} lead={t("organization.roles.lead")}/>
    <Failure text={members.failure}/>
    <div className="ad-scroll"><table className="ad-table ad-records og-table og-roles og-core-roles-table" aria-label={t("organization.roles.title")}>
      <thead><tr><th>{t("organization.role")}</th><th>{t("organization.roles.may")}</th><th>{t("organization.roles.held")}</th></tr></thead>
      <tbody>{workspaceRoles.map((role) => {
        const who = holders(role);
        return <tr key={role}>
          <td><strong>{roleName(role)}</strong></td>
          <td>{t(`organization.roles.${role}`)}</td>
          <td className="og-role-holders" data-label={t("organization.roles.held")}>{!members.answer ? "…" : role === "owner" || role === "admin"
            ? who.map((member) => member.name).join(", ") || "—"
            : t("organization.roles.count", { count: who.length })}</td>
        </tr>;
      })}</tbody>
    </table></div>

    {canManageAdminRoles && <>
    <Failure text={privilegesCatalog.failure}/>
    <section className="og-section" aria-label={t("organization.adminroles.title")}>
      <div className="og-dept-subhead">
        <div>
          <h2>{t("organization.adminroles.title")}</h2>
          <p className="ad-lead">{t("organization.adminroles.lead")}</p>
        </div>
        <button type="button" className="ad-button primary" onClick={() => { setActionError(""); setCreatingRole(true); }}>
          <Plus size={16}/>{t("organization.adminroles.create")}
        </button>
      </div>
      <Failure text={adminRoles.failure || actionError}/>
      {!adminRoles.answer && !adminRoles.failure && <LoadingBar label={t("organization.loading")}/>}
      {adminRoles.answer && <div className="ad-scroll"><table className="ad-table ad-records og-table og-roles og-roles-table" aria-label={t("organization.adminroles.title")}>
        <thead><tr>
          <th>{t("organization.name")}</th>
          <th>{t("organization.adminroles.scope")}</th>
          <th>{t("organization.adminscopes.privileges")}</th>
          <th><span className="og-hidden">{t("organization.actions")}</span></th>
        </tr></thead>
        <tbody>{adminRoles.answer.roles.map((role) => <tr key={role.id}>
          <td>
            <strong>{adminRoleText(role.id, role.name)}</strong>{" "}
            {role.prebuilt
              ? <span className="og-dept-badge"><Lock size={14}/> {t("organization.adminroles.prebuiltBadge")}</span>
              : <span className="og-dept-badge primary">{t("organization.adminroles.customBadge")}</span>}
            {role.description && <span className="og-reading">{adminRoleText(role.id, role.description, "description")}</span>}
          </td>
          <td data-label={t("organization.adminroles.scope")}>
            <span className="og-dept-badge">
              {role.departmentScopable ? t("organization.adminroles.scopeOrgOrDept") : t("organization.adminroles.scopeOrgOnly")}
            </span>
          </td>
          <td data-label={t("organization.adminscopes.privileges")}>
            {role.allPrivileges || role.privileges.includes("*")
              ? <span className="og-dept-badge primary">{t("organization.adminroles.allPrivileges")}</span>
              : <div className="og-chip-list">
                  {role.privileges.slice(0, 6).map((privId) => <span key={privId} className="og-dept-badge" title={privId}>
                    {privilegeById.get(privId)?.name ?? privId}
                  </span>)}
                  {role.privileges.length > 6 && <span className="og-dept-badge">
                    {t("organization.adminroles.morePrivileges", { count: role.privileges.length - 6 })}
                  </span>}
                </div>}
          </td>
          <td className="og-row-actions">
            {role.prebuilt
              ? <span className="og-reading">{t("organization.adminroles.readOnly")}</span>
              : <>
                  <button type="button" className="ad-button" onClick={() => { setActionError(""); setEditingRole(role); }}>
                    <Pencil size={16}/>{t("organization.adminroles.edit")}
                  </button>
                  <button type="button" className="ad-button" onClick={() => { setActionError(""); setDeletingRole(role); }}>
                    <Trash2 size={16}/>{t("organization.adminroles.delete")}
                  </button>
                </>}
          </td>
        </tr>)}</tbody>
      </table></div>}
    </section>

    {/* Scoped Administrator Role Assignments (BP57 Step A) */}
    <section className="og-section" aria-label={t("organization.adminroles.assignments.title")}>
      <div className="og-dept-subhead">
        <div>
          <h2>{t("organization.adminroles.assignments.title")}</h2>
          <p className="ad-lead">{t("organization.adminroles.assignments.lead")}</p>
        </div>
        <button type="button" className="ad-button primary" onClick={() => { setActionError(""); setAssigningAdminRole(true); }}>
          <Plus size={16}/>{t("organization.adminroles.assignments.assign")}
        </button>
      </div>
      <Failure text={assignments.failure}/>
      {!assignments.answer && !assignments.failure && <LoadingBar label={t("organization.loading")}/>}
      {roleGrants && (roleGrants.length === 0
        ? <p className="ad-message">{t("organization.adminroles.assignments.none")}</p>
        : <div className="ad-scroll"><table className="ad-table og-table" aria-label={t("organization.adminroles.assignments.title")}>
            <thead><tr>
              <th>{t("organization.adminscopes.principal")}</th>
              <th>{t("organization.role")}</th>
              <th>{t("organization.adminroles.scope")}</th>
              <th><span className="og-hidden">{t("organization.actions")}</span></th>
            </tr></thead>
            <tbody>{roleGrants.map((entry) => <tr key={entry.id}>
              <td>
                {entry.principalKind === "user" ? <PersonChip id={entry.principalId} name={entry.principalName}/> : <strong>{entry.principalName ?? entry.principalId}</strong>}
                {entry.principalEmail && <span className="og-reading">{entry.principalEmail}</span>}
                <span className="og-dept-badge">{t(`organization.groups.kind.${entry.principalKind}`)}</span>
              </td>
              <td>
                <strong>{adminRoleText(entry.roleId, entry.roleName)}</strong>
                {entry.rolePrebuilt
                  ? <span className="og-reading">{t("organization.adminroles.prebuiltBadge")}</span>
                  : <span className="og-reading">{t("organization.adminroles.customBadge")}</span>}
              </td>
              <td>
                {entry.scopeKind === "organization"
                  ? <span className="og-dept-badge primary">{t("organization.adminroles.entireOrg")}</span>
                  : <div className="og-chip-list">
                      {entry.scopes.map((target) => {
                        const dept = deptById.get(target.departmentId);
                        const label = dept?.displayPath ?? dept?.name ?? target.departmentId;
                        return <span key={target.departmentId} className="og-dept-badge primary">
                          {label} · {target.includeDescendants ? t("organization.adminscopes.andBelow") : t("organization.adminscopes.only")}
                        </span>;
                      })}
                    </div>}
              </td>
              <td className="og-row-actions">
                {canRevoke(entry) && <button type="button" className="ad-button" onClick={() => setRevokingAssignment(entry)}>
                  <Trash2 size={16}/>{t("organization.adminscopes.revoke")}
                </button>}
              </td>
            </tr>)}</tbody>
          </table></div>)}
    </section>

    </>}
    {/* Department delegations can narrow the privileges of the built-in role. */}
    {readsScopes && <section className="og-section" aria-label={t("organization.adminscopes.title")}>
      <div className="og-dept-subhead">
        <div>
          <h2>{t("organization.adminscopes.title")}</h2>
          <p className="ad-lead">{t("organization.adminscopes.lead")}</p>
        </div>
        {canManageScopes && <button type="button" className="ad-button primary" disabled={!targets.length || !canChoosePrivileges}
          onClick={() => { setActionError(""); setAssigning(true); }}>
          <Plus size={16}/>{t("organization.adminscopes.assign")}
        </button>}
      </div>
      <Failure text={scopes.failure || actionError}/>
      {!scopes.answer && !scopes.failure && <LoadingBar label={t("organization.loading")}/>}
      {scopes.answer && (scopes.answer.scopes.length === 0
        ? <p className="ad-message">{t("organization.adminscopes.none")}</p>
        : <div className="ad-scroll"><table className="ad-table og-table" aria-label={t("organization.adminscopes.title")}>
            <thead><tr>
              <th>{t("organization.adminscopes.principal")}</th>
              <th>{t("organization.role")}</th>
              <th>{t("organization.adminscopes.departments")}</th>
              <th>{t("organization.adminscopes.privileges")}</th>
              {canManageScopes && <th><span className="og-hidden">{t("organization.actions")}</span></th>}
            </tr></thead>
            <tbody>{scopes.answer.scopes.map((scope) => <tr key={scope.id}>
              <td>
                {scope.principalKind === "user" ? <PersonChip id={scope.principalId} name={scope.principalName}/> : <strong>{scope.principalName ?? scope.principalId}</strong>}
                {scope.principalEmail && <span className="og-reading">{scope.principalEmail}</span>}
                <span className="og-dept-badge">{t(`organization.groups.kind.${scope.principalKind}`)}</span>
              </td>
              <td>{scope.role === DEFAULT_DEPARTMENT_ADMIN_ROLE ? t("organization.grants.departmentAdmin") : scope.role}</td>
              <td>
                <div className="og-chip-list">
                  {scope.scopes.map((target) => {
                    const dept = deptById.get(target.departmentId);
                    const label = dept?.displayPath ?? dept?.name ?? target.departmentId;
                    return <span key={target.departmentId} className="og-dept-badge primary">
                      {label} · {target.includeDescendants ? t("organization.adminscopes.andBelow") : t("organization.adminscopes.only")}
                    </span>;
                  })}
                </div>
              </td>
              <td>
                <div className="og-chip-list">
                  {scope.privileges.map((priv) => <span key={priv} className="og-dept-badge">
                    {t(`organization.adminscopes.priv.${priv}`)}
                  </span>)}
                </div>
              </td>
              {canManageScopes && <td className="og-row-actions">
                {canRevoke(scope) && <button type="button" className="ad-button" onClick={() => setRevoking(scope)}>
                  <Trash2 size={16}/>{t("organization.adminscopes.revoke")}
                </button>}
              </td>}
            </tr>)}</tbody>
          </table></div>)}
    </section>}

    </>}

    {(creatingRole || editingRole) && <CustomRoleDialog
      role={editingRole}
      privileges={privileges}
      onClose={() => { setCreatingRole(false); setEditingRole(undefined); }}
      onSaved={() => { setCreatingRole(false); setEditingRole(undefined); reloadAll(); }}
    />}

    {deletingRole && <FormDialog
      title={t("organization.adminroles.deleteTitle", { name: deletingRole.name })}
      action={t("organization.adminroles.delete")}
      destructive
      onClose={() => setDeletingRole(undefined)}
      onSubmit={() => capability(adminRoleCapabilities.delete.id, { id: deletingRole.id }).then(() => {
        setDeletingRole(undefined);
        reloadAll();
      }, (error: unknown) => {
        setActionError(refusal(error));
        throw error;
      })}>
      <p>{t("organization.adminroles.deleteLead")}</p>
    </FormDialog>}

    {assigningAdminRole && <AssignAdminRoleDialog
      initialMember={member?.userId}
      canAssign={canAssignRole}
      roles={adminRoles.answer?.roles ?? []}
      members={activeMembers}
      groups={manualGroups}
      departments={activeDepartments}
      onClose={() => setAssigningAdminRole(false)}
      onSaved={() => { setAssigningAdminRole(false); reloadAll(); }}
    />}

    {revokingAssignment && <FormDialog
      title={t("organization.adminroles.assignments.revokeTitle", { name: revokingAssignment.principalName ?? revokingAssignment.principalId })}
      action={t("organization.adminscopes.revoke")}
      destructive
      onClose={() => setRevokingAssignment(undefined)}
      onSubmit={() => capability(adminRoleCapabilities.assignmentRevoke.id, { id: revokingAssignment.id }).then(() => {
        setRevokingAssignment(undefined);
        reloadAll();
      }, (error: unknown) => {
        setActionError(refusal(error));
        throw error;
      })}>
      <p>{t("organization.adminroles.assignments.revokeLead")}</p>
    </FormDialog>}

    {(assigning || assignHere) && <AssignScopeDialog
      initialDepartment={requestedDepartment?.id}
      initialMember={member?.userId}
      catalog={canManageAdminRoles ? privilegeById : undefined}
      inScope={inScope}
      members={reader.whole ? activeMembers : activeMembers.filter(person => person.role === "member")}
      groups={manualGroups}
      departments={targets}
      onClose={() => {
        if (requestedDepartment) location.hash = "#/admin/p/organization.units/" + encodeURIComponent(requestedDepartment.id);
        else setAssigning(false);
      }}
      onSaved={() => { if (!requestedDepartment) reloadAll(); }}
    />}

    {revoking && <FormDialog
      title={t("organization.adminscopes.revokeTitle", { name: revoking.principalName ?? revoking.principalId })}
      action={t("organization.adminscopes.revoke")}
      destructive
      onClose={() => setRevoking(undefined)}
      onSubmit={() => capability(adminScopeCapabilities.revoke.id, { id: revoking.id }).then(() => {
        setRevoking(undefined);
        reloadAll();
      }, (error: unknown) => {
        setActionError(refusal(error));
        throw error;
      })}>
      <p>{t("organization.adminscopes.revokeLead")}</p>
    </FormDialog>}
  </>;
}

function CustomRoleDialog({ role, privileges, onClose, onSaved }: {
  role?: AdminRole;
  privileges: (AdminPrivilegeDefinition & { registryText: string })[];
  onClose: () => void;
  onSaved: () => void;
}) {
  const t = useT();
  const [name, setName] = useState(role?.name ?? "");
  const [description, setDescription] = useState(role?.description ?? "");
  const [selected, setSelected] = useState<string[]>(role?.privileges ?? []);
  const [filter, setFilter] = useState("");
  const [expanded, setExpanded] = useState<string[]>([]);
  const [collapsedMatches, setCollapsedMatches] = useState<string[]>([]);
  const [reviewing, setReviewing] = useState(false);
  const searching = Boolean(filter.trim()) || reviewing;

  const grouped = useMemo(() => {
    const q = filter.trim().toLowerCase();
    const byModule = new Map<string, AdminPrivilegeDefinition[]>();
    for (const priv of privileges) {
      if (reviewing && !selected.includes(priv.id)) continue;
      const mod = priv.module ?? "workspace";
      const section = translateText(`organization.admin.privilegeModule.${mod}`, mod);
      if (q && ![priv.id, mod, section, priv.registryText, priv.name, priv.description].some(text => text?.toLowerCase().includes(q))) continue;
      const list = byModule.get(mod) ?? [];
      list.push(priv);
      byModule.set(mod, list);
    }
    return [...byModule.entries()].sort(([a], [b]) => a.localeCompare(b));
  }, [privileges, filter, reviewing, selected, t]);

  function select(ids: string[], checked: boolean) {
    const next = checked ? [...new Set([...selected, ...ids])] : selected.filter(id => !ids.includes(id));
    setSelected(next);
    if (!next.length) setReviewing(false);
  }

  return <FormDialog
    title={role ? t("organization.adminroles.editTitle", { name: role.name }) : t("organization.adminroles.create")}
    action={t("organization.save")}
    disabled={!name.trim() || selected.length === 0}
    onClose={onClose}
    onSubmit={() => role
      ? capability(adminRoleCapabilities.update.id, {
          id: role.id,
          name: name.trim(),
          description: description.trim(),
          privileges: selected,
          expectedVersion: role.version,
        }).then(onSaved)
      : capability(adminRoleCapabilities.create.id, {
          name: name.trim(),
          description: description.trim(),
          privileges: selected,
        }).then(onSaved)}>
    <div className="og-role-fields">
      <label className="og-field">
        {t("organization.name")}
        <TextField value={name} onChange={(e) => setName(e.target.value)} maxLength={80} required/>
      </label>
      <label className="og-field">
        {t("organization.description")}
        <TextField value={description} onChange={(e) => setDescription(e.target.value)} maxLength={400}/>
      </label>
    </div>
    <label className="og-field">
      {t("organization.adminroles.filterPrivileges")}
      <TextField type="search" value={filter} onChange={event => { setFilter(event.target.value); setReviewing(false); setCollapsedMatches([]); }} placeholder={t("organization.adminroles.filterPrivilegesPlaceholder")}/>
    </label>
    <fieldset className="og-dept-fieldset">
      <legend className="og-privilege-caption">
        <span aria-live="polite">{t("organization.adminroles.selectedPrivileges", { count: selected.length })}</span>
        <button type="button" className="ad-text-button" disabled={!selected.length} onClick={() => {
          setReviewing(!reviewing);
          setFilter("");
          setCollapsedMatches([]);
        }}>{t(reviewing ? "organization.adminroles.showAll" : "organization.adminroles.review")}</button>
      </legend>
      <div className="og-dept-checklist og-privileges">
        {!grouped.length && <span role="status">{t("organization.adminroles.noPrivileges")}</span>}
        {grouped.map(([mod, list]) => {
          const title = translateText(`organization.admin.privilegeModule.${mod}`, mod);
          const ids = list.map(priv => priv.id);
          const count = ids.filter(id => selected.includes(id)).length;
          const open = searching ? !collapsedMatches.includes(mod) : expanded.includes(mod);
          const toggle = () => {
            const update = searching ? setCollapsedMatches : setExpanded;
            update(current => current.includes(mod) ? current.filter(id => id !== mod) : [...current, mod]);
          };
          const Icon = open ? ChevronDown : ChevronRight;
          return <div key={mod} className="og-privilege-group" role="group" aria-label={title}>
            <div className="og-privilege-heading">
              <Checkbox aria-label={t(searching ? "organization.adminroles.selectMatches" : "organization.adminroles.selectAll", { name: title })}
                checked={count === ids.length} indeterminate={count > 0 && count < ids.length}
                onChange={event => select(ids, event.target.checked)}/>
              <button type="button" aria-expanded={open} onClick={toggle}>
                <Icon size={18}/>{title}
                <span>{t("organization.adminroles.selection", { count, total: ids.length })}</span>
              </button>
            </div>
            <div hidden={!open}>
              {list.map(priv => <label key={priv.id} className="og-check">
                <Checkbox checked={selected.includes(priv.id)} onChange={event => select([priv.id], event.target.checked)}/>
                <span>
                  <strong>{priv.name ?? priv.id}</strong>
                  {priv.departmentScopable && <span className="og-dept-badge">{t("organization.adminroles.deptScopable")}</span>}
                  <span className="og-reading">{priv.description}</span>
                  <code>{priv.id}</code>
                </span>
              </label>)}
            </div>
          </div>;
        })}
      </div>
    </fieldset>
  </FormDialog>;
}

function GrantRecipient({ members, groups, fixed, kind, id, onKind, onId }: {
  members: Member[]; groups: Group[]; fixed?: string; kind: "user" | "group"; id: string;
  onKind: (kind: "user" | "group") => void; onId: (id: string) => void;
}) {
  const t = useT();
  const member = fixed ? members.find(person => person.userId === fixed) : undefined;
  if (member) return <div className="og-grant-recipient">
    <Avatar size={36} user={{ id: member.userId, name: member.name, picture: member.picture }}/>
    <div><strong>{member.name}</strong>{member.email && <small>{member.email}</small>}</div>
  </div>;
  return <>
    <label className="og-field">
      {t("organization.groups.kind")}
      <SelectControl value={kind} onChange={event => { onKind(event.target.value as "user" | "group"); onId(""); }}>
        <option value="user">{t("organization.groups.kind.user")}</option>
        <option value="group">{t("organization.groups.kind.group")}</option>
      </SelectControl>
    </label>
    <label className="og-field">
      {t("organization.adminscopes.principal")}
      <PeopleSelect key={kind} label={t("organization.adminscopes.principal")} value={id} required
        {...(kind === "user" ? { members } : { groups })} onChange={onId}
        empty={t(kind === "user" ? "organization.accessReview.choosePerson" : "organization.dynamic.chooseGroup")}/>
    </label>
    {kind === "group" && <p className="og-hint">{t("organization.adminscopes.eligibleGroups")}</p>}
  </>;
}

function AssignAdminRoleDialog({ initialMember, roles, members, groups, departments, canAssign, onClose, onSaved }: {
  canAssign: (role: AdminRole, departmentId?: string, descendants?: boolean) => boolean;
  initialMember?: string;
  roles: AdminRole[];
  members: Member[];
  groups: Group[];
  departments: Department[];
  onClose: () => void;
  onSaved: () => void;
}) {
  const t = useT();
  const [roleId, setRoleId] = useState("");
  const [principalKind, setPrincipalKind] = useState<"user" | "group">("user");
  const [principalId, setPrincipalId] = useState(initialMember ?? "");
  const [scopeKind, setScopeKind] = useState<AdminRoleScopeKind>("organization");
  const [departmentId, setDepartmentId] = useState("");
  const [includeDescendants, setIncludeDescendants] = useState(false);

  const available = roles.filter(role => canAssign(role) || departments.some(dept => canAssign(role, dept.id)));
  const chosenRole = available.find(role => role.id === roleId);
  const organization = chosenRole && canAssign(chosenRole);
  const targets = chosenRole ? departments.filter(dept => canAssign(chosenRole, dept.id)) : [];
  const effectiveScopeKind = organization && (scopeKind === "organization" || !targets.length) ? "organization" : "department";
  const selected = targets.find(dept => dept.id === departmentId) ?? (targets.length === 1 ? targets[0] : undefined);
  const subtree = Boolean(chosenRole && selected && canAssign(chosenRole, selected.id, true));

  return <FormDialog
    title={t("organization.adminroles.assignments.assign")}
    action={t("organization.save")}
    disabled={!chosenRole || !principalId || (effectiveScopeKind === "department" && !selected)}
    onClose={onClose}
    onSubmit={() => capability(adminRoleCapabilities.assignmentAssign.id, {
      roleId,
      principalKind,
      principalId,
      scopeKind: effectiveScopeKind,
      ...(effectiveScopeKind === "department" ? { scopes: [{ departmentId: selected?.id, includeDescendants: subtree && includeDescendants }] } : {}),
    }).then(onSaved)}>
    <label className="og-field">
      {t("organization.role")}
      <SelectControl value={roleId} onChange={(e) => {
        setRoleId(e.target.value);
        setDepartmentId("");
        setIncludeDescendants(false);
        setScopeKind("organization");
      }} required>
        <option value="" disabled>{t("organization.grants.chooseRole")}</option>
        {available.map((r) => <option key={r.id} value={r.id}>{adminRoleText(r.id, r.name)}</option>)}
      </SelectControl>
    </label>
    <GrantRecipient members={members} groups={groups} fixed={initialMember} kind={principalKind} id={principalId}
      onKind={setPrincipalKind} onId={setPrincipalId}/>
    {(chosenRole?.allPrivileges || chosenRole?.privileges.some(id => id === adminPrivilegeIds.adminRolesManage || id === adminPrivilegeIds.adminScopesManage)) &&
      <p className="og-hint og-grant-notice">{t("organization.grants.includesDelegation")}</p>}
    {!available.length && <p role="status" className="og-hint">{t("organization.grants.noRole")}</p>}
    {chosenRole && <label className="og-field">
      {t("organization.adminroles.scope")}
      <SelectControl value={effectiveScopeKind} disabled={!organization || !targets.length} onChange={(e) => setScopeKind(e.target.value as AdminRoleScopeKind)}>
        {organization && <option value="organization">{t("organization.adminroles.entireOrg")}</option>}
        {targets.length > 0 && <option value="department">{t("organization.adminroles.specificDepartment")}</option>}
      </SelectControl>
    </label>}
    {chosenRole && !chosenRole.departmentScopable && <p className="og-hint">{t("organization.adminroles.orgOnlyHint")}</p>}
    {chosenRole && effectiveScopeKind === "department" && <>
      <label className="og-field">
        {t("organization.adminscopes.department")}
        <DepartmentSelect label={t("organization.adminscopes.department")} value={selected?.id ?? ""} required
          items={targets} empty={t("organization.adminscopes.chooseDepartment")}
          onChange={next => { setDepartmentId(next); setIncludeDescendants(false); }}/>
      </label>
      <label className="og-check">
        <Checkbox disabled={!subtree} checked={subtree && includeDescendants} onChange={(e) => setIncludeDescendants(e.target.checked)}/>
        <span>{t("organization.departments.includeDescendants")}</span>
      </label>
    </>}
  </FormDialog>;
}

function AssignScopeDialog({ initialDepartment, initialMember, catalog, members, groups, departments, inScope, onClose, onSaved }: {
  inScope: (privilege: string, id: string, descendants: boolean) => boolean;
  initialDepartment?: string;
  initialMember?: string;
  catalog?: ReadonlyMap<string, AdminPrivilegeDefinition>;
  members: Member[];
  groups: Group[];
  departments: Department[];
  onClose: () => void;
  onSaved: () => void;
}) {
  const t = useT();
  const [principalKind, setPrincipalKind] = useState<"user" | "group">("user");
  const [principalId, setPrincipalId] = useState(initialMember ?? "");
  const [role, setRole] = useState("");
  const [departmentId, setDepartmentId] = useState(initialDepartment ?? (departments.length === 1 ? departments[0].id : ""));
  const [includeDescendants, setIncludeDescendants] = useState(false);
  const [privileges, setPrivileges] = useState<DelegatableAdminPrivilege[]>([]);
  const [choosingPrivileges, setChoosingPrivileges] = useState(false);
  const department = departments.find(item => item.id === departmentId);
  const recipient = principalKind === "user" ? members.find(item => item.userId === principalId) : groups.find(item => item.id === principalId);
  const delegate = adminPrivilegeIds.adminScopesManage;
  const offered = delegatableAdminPrivileges.filter(id =>
    (!catalog || catalog.get(id)?.departmentScopable) && inScope(id, departmentId, includeDescendants));
  const selected = privileges.filter(id => offered.includes(id));
  const canContinue = Boolean(recipient && department && offered.includes(delegate));
  const scopeName = department?.displayPath ?? department?.name;
  function choosePrincipal(id: string) {
    setPrincipalId(id);
    setPrivileges([]);
  }

  const togglePrivilege = (priv: DelegatableAdminPrivilege) => {
    setPrivileges((current) => current.includes(priv) ? current.filter((p) => p !== priv) : [...current, priv]);
  };

  return <FormDialog
    title={t("organization.adminscopes.assign")}
    action={t(choosingPrivileges ? "organization.save" : "organization.adminscopes.next")}
    disabled={!canContinue || (choosingPrivileges && !selected.length)}
    onNext={choosingPrivileges ? undefined : () => setChoosingPrivileges(true)}
    onBack={choosingPrivileges ? () => setChoosingPrivileges(false) : undefined}
    onClose={onClose}
    onSubmit={() => capability(adminScopeCapabilities.assign.id, {
      principalKind,
      principalId,
      role: role.trim() || DEFAULT_DEPARTMENT_ADMIN_ROLE,
      scopes: [{ departmentId, includeDescendants }],
      privileges: selected,
    }).then(onSaved)}>
    <ol className="og-grant-steps" aria-live="polite">
      <li aria-current={!choosingPrivileges ? "step" : undefined}><span>1</span>{t("organization.adminscopes.target")}</li>
      <li aria-current={choosingPrivileges ? "step" : undefined}><span>2</span>{t("organization.adminscopes.permissions")}</li>
    </ol>
    {!choosingPrivileges ? <>
      <GrantRecipient members={members} groups={groups} fixed={initialMember} kind={principalKind} id={principalId}
        onKind={setPrincipalKind} onId={choosePrincipal}/>
      <label className="og-field">
        {t("organization.adminscopes.department")}
        <DepartmentSelect label={t("organization.adminscopes.department")} value={departmentId} required
          items={departments} empty={t("organization.adminscopes.chooseDepartment")}
          onChange={next => {
            setDepartmentId(next);
            setIncludeDescendants(false);
            setPrivileges([]);
          }}/>
      </label>
      <label className="og-check">
        <Checkbox checked={includeDescendants} disabled={!departmentId || !inScope(delegate, departmentId, true)}
          onChange={event => {
            const next = event.target.checked;
            setIncludeDescendants(next);
            setPrivileges(current => current.filter(id => inScope(id, departmentId, next)));
          }}/>
        <span>{t("organization.departments.includeDescendants")}</span>
      </label>
      <p className="og-hint">{t(principalKind === "group" ? "organization.adminscopes.groupHelp" : "organization.adminscopes.scopeHelp")}</p>
    </> : <>
      <div className="og-grant-summary">
        <strong>{principalKind === "group" ? t("organization.adminscopes.groupRecipient", { name: recipient?.name ?? "" }) : recipient?.name}</strong>
        {recipient?.email && <span>{recipient.email}</span>}
        <span>{scopeName} · {t(includeDescendants ? "organization.adminscopes.subtree" : "organization.adminscopes.single")}</span>
      </div>
      <fieldset className="og-dept-fieldset og-grant-privileges">
        <legend>{t("organization.adminscopes.selected", { count: selected.filter(id => id !== delegate).length })}</legend>
        <div className="og-dept-checklist">
          {offered.filter(priv => priv !== delegate).map((priv) => <label key={priv} className="og-check">
            <Checkbox checked={privileges.includes(priv)} onChange={() => togglePrivilege(priv)}/>
            <span>{t(`organization.adminscopes.priv.${priv}`)}</span>
          </label>)}
        </div>
      </fieldset>
      {offered.includes(delegate) && <label className="og-check og-delegation">
        <Checkbox checked={selected.includes(delegate)} onChange={() => togglePrivilege(delegate)}/>
        <span>{t("organization.grants.allow")}</span>
      </label>}
      {selected.includes(delegate) && <p className="og-hint">{t("organization.grants.delegateHint")}</p>}
      <details className="og-grant-label">
        <summary>{t("organization.grants.label")}</summary>
        <label className="og-field">
          <TextField aria-label={t("organization.grants.label")} value={role} placeholder={t("organization.grants.departmentAdmin")}
            onChange={event => setRole(event.target.value)} maxLength={80}/>
        </label>
      </details>
    </>}
  </FormDialog>;
}
