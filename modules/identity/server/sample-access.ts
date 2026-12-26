import { randomBytes } from "node:crypto";
import { sampleUserId, sampleUsername, type SampleAccess } from "@open-workspace/core/accounts";
import type { ExecutionContext } from "@open-workspace/core/context";
import { WorkspaceError } from "@open-workspace/core/errors";
import { administers, type WorkspaceSummary } from "@open-workspace/core/organization";
import { starterPackEvents, starterPackIds, type StarterPackId } from "@open-workspace/core/starter-packs";
import type { Memberships } from "@open-workspace/server-core/memberships";
import type { OwnAccountsOptions } from "./own-accounts.ts";
import { hashPassword } from "./password.ts";
import { passwordPolicies } from "./password-policy.ts";
import type { AccountsRepository } from "./repository.ts";
import { signInRequirements } from "./sign-in-requirements.ts";

const lifetime = 24 * 60 * 60 * 1000;

export function temporaryMember(user: { id: string; email?: string }) {
  return !user.email && sampleUserId(sampleUsername(user.id)) === user.id;
}

export async function sampleAccessTimes(repository: AccountsRepository, ids: string[], now: number) {
  if (!ids.length) return new Map<string, number>();
  return repository.temporaryPasswordTimes(ids, now - lifetime);
}

export interface SampleRequest {
  workspace: string;
  packId: StarterPackId;
  spaceId: string;
  memberId?: string;
  action: "list" | "issue" | "revoke";
}

// An alias can only identify an existing, unprivileged sample in one organization.
// It never becomes an email address, an account login for recovery or an SSO binding.
export async function sampleWorkspace(repository: AccountsRepository, memberships: Memberships, id: string, active?: WorkspaceSummary[]) {
  if (sampleUserId(sampleUsername(id)) !== id) return;
  const orgs = active ?? await memberships.of(id);
  if (orgs.length !== 1 || orgs[0].role !== "member") return;
  const workspace = orgs[0].id;
  const member = await memberships.membership?.(workspace, id);
  if (!member?.sample || member.state !== "active" || member.role !== "member") return;
  if (await repository.isAdministrator(id) || await repository.ownAccountOf(id)) return;
  return workspace;
}

type AccessOptions = Pick<OwnAccountsOptions, "repository" | "memberships" | "configuration" | "events" | "audit">;

export function sampleAccess({ repository, memberships, configuration, events, audit }: AccessOptions) {
  const policies = passwordPolicies(configuration, repository);
  const requirements = signInRequirements(configuration);
  const allowed = async (user: string, organization: string, now: number) =>
    !await requirements.owed({ method: "password" }, { organization, user }, now);

  async function manage(context: ExecutionContext, input: SampleRequest, now: number): Promise<SampleAccess> {
    const { workspace, actor } = context;
    if (!administers(context.role) || actor.kind !== "person" || actor.agent || context.delegation || input.workspace !== workspace) {
      throw new WorkspaceError("forbidden", "Only this organization's administrators can manage sample sign-in.");
    }
    const { packId, spaceId, action, memberId } = input;
    if (!starterPackIds.includes(packId) || typeof spaceId !== "string" || !spaceId) {
      throw new WorkspaceError("invalid_input", "Choose an installed sample team.");
    }
    const ids = await memberships.starterMemberIds?.(workspace, packId, spaceId);
    if (!ids) throw new WorkspaceError("not_found", "This sample team is unavailable.");
    const result: SampleAccess = { memberIds: ids, active: [] };
    if (action !== "list") {
      if ((action !== "issue" && action !== "revoke") || !memberId || !ids.includes(memberId)
          || await sampleWorkspace(repository, memberships, memberId) !== workspace) {
        throw new WorkspaceError("forbidden", "Choose an active member of this sample team.");
      }
      if (action === "issue") {
        if (!await allowed(memberId, workspace, now) || (await repository.identitiesOf(memberId)).length) {
          throw new WorkspaceError("forbidden", "Sign-in policy requires a stronger method.");
        }
        const policy = await policies.of(workspace);
        const length = Math.min(policy.maxLength, Math.max(policy.minLength, 24));
        if (length < 16) throw new WorkspaceError("forbidden", "The organization cannot accept a temporary password.");
        const username = sampleUsername(memberId);
        if (await repository.ownAccount(username)) throw new WorkspaceError("conflict", "Sign-in name already in use.");
        const password = randomBytes(length).toString("base64url").slice(0, length);
        if (await policies.problem(password, policy, { email: username })) {
          throw new WorkspaceError("forbidden", "Could not meet the organization's password policy.");
        }
        const hash = await hashPassword(password);
        await repository.atomically(async store => {
          const read = () => memberships.membership?.(workspace, memberId) ?? Promise.resolve(undefined);
          const currentMember = await (memberships.withTransactionReads?.(read) ?? read());
          if (!currentMember?.sample || currentMember.state !== "active" || currentMember.role !== "member" || await store.ownAccountOf(memberId)) {
            throw new WorkspaceError("forbidden", "Choose an active member of this sample team.");
          }
          const current = await store.password(memberId);
          if (current && current.changedAt + lifetime > now) {
            throw new WorkspaceError("conflict", "Revoke the current password before issuing another.");
          }
          await store.removeSessionsOf(memberId);
          await store.putPassword(memberId, hash, now, length);
        });
        result.issued = { username, password, expiresAt: now + lifetime };
      } else {
        await repository.atomically(async store => {
          // An activation may have replaced the password since this dialog was opened.
          if (await store.ownAccountOf(memberId)) throw new WorkspaceError("conflict", "This member already activated their account.");
          await store.removePassword(memberId, now);
          await store.removeSessionsOf(memberId);
          await store.signOut(workspace, memberId, now);
        });
      }
      await audit?.add({
        id: context.requestId, workspace, actor, at: now, channel: "page", requestId: context.requestId,
        capability: "identity.sample." + action, outcome: "done",
        operation: { service: "identity", resource: { workspace, type: "identity.account", id: memberId } },
      });
      await events?.publish(context, starterPackEvents.sharing.type, {
        packId, memberId, action: action === "issue" ? "create" : "revoke",
      }, { subject: workspace });
    }
    for (const [memberId, since] of await sampleAccessTimes(repository, ids, now)) {
      result.active.push({ memberId, expiresAt: since + lifetime });
    }
    return result;
  }

  async function signIn(id: string, hash: string, now: number) {
    const workspace = await sampleWorkspace(repository, memberships, id);
    if (!workspace || !await allowed(id, workspace, now) || (await repository.identitiesOf(id)).length) return;
    const stored = await repository.password(id);
    if (!stored || stored.hash !== hash || stored.changedAt + lifetime <= now) return;
    if (policies.owed(await policies.of(workspace), stored, now)) return;
    return { workspace, remaining: stored.changedAt + lifetime - now };
  }

  return { manage, signIn };
}
