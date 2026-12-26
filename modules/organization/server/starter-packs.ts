import { randomUUID } from "node:crypto";
import { isDeepStrictEqual } from "node:util";
import { starterChain, starterInCurrency, starterSchema, starterSummary } from "@open-workspace/core/approval-starters";
import { approvalStarterTemplates, defaultSpecialCases } from "@open-workspace/core/approvals";
import { HEARTBEAT_MS, UNREACHABLE_MS } from "@open-workspace/core/cluster";
import type { ExecutionContext } from "@open-workspace/core/context";
import { departmentCapabilities } from "@open-workspace/core/departments";
import { isWorkspaceError, WorkspaceError } from "@open-workspace/core/errors";
import { defaultCurrencyOf } from "@open-workspace/core/localization";
import { orgRoleCapabilities } from "@open-workspace/core/org-roles";
import { administers, memberWelcomeSettings } from "@open-workspace/core/organization";
import { platformSteps, type SetupStepDeclaration } from "@open-workspace/core/setup";
import { skillCapabilities } from "@open-workspace/core/skills";
import {
  DEFAULT_STARTER_PACK_LOCALE,
  loadStarterPackLanguage,
  localizeStarterPackText,
  previewStarterPack,
  STARTER_PACKS,
  starterPackById,
  starterPackCapabilities,
  starterPackComponents,
  starterPackEvents,
  starterPackTag,
  type AppliedStarterPack,
  type DemoShareInput,
  type DemoShareStatus,
  type StarterPackAppliedResources,
  type StarterPackComponent,
  type StarterPackDefinition,
  type StarterPackId,
  type StarterPackLanguage,
  type StarterPackPreview,
} from "@open-workspace/core/starter-packs";
import { teamDriveGovernanceOperations, teamDriveOperations } from "@open-workspace/core/team-drives";
import { isTimeZone } from "@open-workspace/intl/context";
import { noteAudit } from "@open-workspace/server-core/audit";
import type { Capability, CapabilityRegistry } from "@open-workspace/server-core/capabilities";
import type { SharedLeases } from "@open-workspace/server-core/cluster/repository";
import type { ConfigurationService } from "@open-workspace/server-core/config/service";
import type { Events } from "@open-workspace/server-core/events";
import type { Setup } from "@open-workspace/server-core/setup";
import type { OrganizationSkillSnapshot, Skills } from "@open-workspace/server-core/skills";
import { activeStarterMembers, preserveSharing, shareStatus, type demoSharing } from "./demo-sharing.ts";
import type { starterTeams } from "./starter-team.ts";
import type { OrganizationRepository } from "./repository.ts";

/*
 * Enterprise Starter Packs (2026-12-08 Plan Part 0 / O5 / Z.10 / Z.16 Policies Drive / M.9 Simulated Company).
 *
 * Deterministic, model-free provisioning (BP70) of optional starter blueprints: departments and functional roles,
 * a governed Policies Organization Shared Drive (read-only for all active and future members with controlled
 * publishing), published organization skills, approval templates, and sample Drive files. Every created resource
 * id is recorded so one-click removal cleans only pack-owned items without touching real user data.
 */

export const starterPackStep: SetupStepDeclaration = {
  id: platformSteps.starterPack,
  order: 35,
  scope: "organization",
  title: "Workspace starter pack",
  description: "Optionally apply a removable starter pack with departments, a governed Policies Organization Shared Drive (read-only for all members with controlled publishing), skills, approvals, and sample files—or start from a clean slate.",
  capabilities: [
    starterPackCapabilities.list.id,
    starterPackCapabilities.preview.id,
    starterPackCapabilities.apply.id,
  ],
};

const SKIPPABLE_CODES = new Set(["not_found", "not_enabled", "not_configured", "unsupported"]);

function requireAdmin(context: ExecutionContext, action: string): void {
  if (!administers(context.role) && !context.scopes.includes("admin")) {
    throw new WorkspaceError("forbidden", `Only the organization's administrators can ${action}.`);
  }
}

// Archiving keeps a department code or template slug reserved. Stop at a live match so a
// second pack can share it without taking ownership or publishing an archived template.
function starterKey(base: string, archived: ReadonlySet<string>): string {
  let key = base;
  for (let version = 2; archived.has(key); version++) key = `${base}-${version}`;
  return key;
}

function emptyResources(): StarterPackAppliedResources {
  return {
    departmentIds: [],
    orgRoleIds: [],
    policyFileIds: [],
    skillIds: [],
    approvalTemplateIds: [],
    sampleFileIds: [],
  };
}

function cleanResources(resources: StarterPackAppliedResources): StarterPackAppliedResources {
  return {
    departmentIds: [...new Set(resources.departmentIds)],
    orgRoleIds: [...new Set(resources.orgRoleIds)],
    ...(resources.policiesDriveId ? { policiesDriveId: resources.policiesDriveId } : {}),
    policyFileIds: [...new Set(resources.policyFileIds)],
    skillIds: [...new Set(resources.skillIds)],
    approvalTemplateIds: [...new Set(resources.approvalTemplateIds)],
    sampleFileIds: [...new Set(resources.sampleFileIds)],
    ...(resources.team ? { team: structuredClone(resources.team) } : {}),
  };
}

function cleanApplied(entry: AppliedStarterPack): AppliedStarterPack {
  return {
    workspace: entry.workspace,
    packId: entry.packId,
    status: entry.status,
    components: starterPackComponents.filter((component) => entry.components.includes(component)),
    resources: cleanResources(entry.resources),
    appliedBy: entry.appliedBy,
    appliedAt: entry.appliedAt,
    ...(entry.removedAt !== undefined ? { removedAt: entry.removedAt } : {}),
  };
}

/** Parses RFC 4180 CSV text into cell rows for `office.document.create` spreadsheets, preserving header casing. */
export function parseStarterSheetRows(csv: string): (string | number)[][] {
  const rows: string[][] = [];
  let row: string[] = [];
  let cell = "";
  let inQuotes = false;
  for (let i = 0; i < csv.length; i++) {
    const ch = csv[i];
    if (inQuotes) {
      if (ch === "\"") {
        if (csv[i + 1] === "\"") {
          cell += "\"";
          i++;
        } else {
          inQuotes = false;
        }
      } else {
        cell += ch;
      }
      continue;
    }
    if (ch === "\"") {
      inQuotes = true;
    } else if (ch === ",") {
      row.push(cell);
      cell = "";
    } else if (ch === "\r" || ch === "\n") {
      if (ch === "\r" && csv[i + 1] === "\n") i++;
      row.push(cell);
      cell = "";
      if (row.some((entry) => entry.trim().length > 0)) rows.push(row);
      row = [];
    } else {
      cell += ch;
    }
  }
  row.push(cell);
  if (row.some((entry) => entry.trim().length > 0)) rows.push(row);

  return rows.map((cells, rowIndex) =>
    cells.map((raw) => {
      const text = raw.trim();
      if (rowIndex > 0 && /^-?\d+(?:\.\d+)?$/.test(text)) {
        const numeric = Number(text);
        if (Number.isFinite(numeric)) return numeric;
      }
      return text;
    }),
  );
}

export interface StarterPackSummary {
  id: StarterPackId;
  name: StarterPackDefinition["name"];
  tagline: StarterPackDefinition["tagline"];
  description: StarterPackDefinition["description"];
  audience: StarterPackDefinition["audience"];
  defaultComponents: StarterPackComponent[];
  simulatedCompanyId?: string;
  counts: StarterPackPreview["counts"];
  applied?: AppliedStarterPack;
  sharing?: DemoShareStatus;
}

export function createStarterPacks(options: {
  repository: OrganizationRepository;
  leases?: SharedLeases;
  organizationLanguage?: (workspace: string) => Promise<string>;
  teams?: ReturnType<typeof starterTeams>;
  demos?: ReturnType<typeof demoSharing>;
  registry?: () => CapabilityRegistry | undefined;
  configuration?: ConfigurationService;
  events?: Events;
  setup?: () => Setup | undefined;
  skills?: () => Skills | undefined;
  now?: () => number;
  log?: (error: unknown) => void;
}): { capabilities: Capability[] } {
  const { repository, configuration, events, setup, skills, log } = options;
  const clock = options.now ?? Date.now;
  const getRegistry = () => options.registry?.();

  // Do not hold an organization transaction open while calling other modules.
  // Replicas use the cluster's clock and heartbeat to guard the same cleanup record.
  async function withLease(workspace: string, run: (check: () => Promise<void>) => Promise<AppliedStarterPack>) {
    const { leases } = options;
    if (!leases) return run(async () => {});
    const name = "organization.starterpack:" + workspace;
    const holder = randomUUID();
    const conflict = () => new WorkspaceError("conflict", "Another starter pack operation is in progress. Try again.");
    const take = async () => {
      const now = await leases.now();
      const lease = await leases.takeLease(name, holder, now, now + UNREACHABLE_MS);
      if (lease.holder !== holder) throw conflict();
    };
    const check = async () => {
      const lease = await leases.lease(name);
      if (lease?.holder !== holder || lease.expiresAt <= await leases.now()) throw conflict();
    };
    await take();
    let renewal: Promise<void> | undefined;
    const timer = setInterval(() => {
      if (!renewal) renewal = check().then(take).catch(error => { log?.(error); }).finally(() => { renewal = undefined; });
    }, HEARTBEAT_MS);
    try {
      return await run(check);
    } finally {
      clearInterval(timer);
      await renewal;
      await leases.releaseLease(name, holder);
    }
  }

  // A process can stall even after checking its lease. Compare against the last
  // saved snapshot under the organization write lock, including membership saves.
  function recordChanges(previous: AppliedStarterPack | undefined) {
    let expected = previous;
    return async (entry: AppliedStarterPack, transaction?: OrganizationRepository) => {
      const write = async (store: OrganizationRepository) => {
        const current = await store.starterPack(entry.workspace, entry.packId);
        // A prompt dismissal between cleanup steps must neither block removal nor be overwritten by an additive install.
        if (!isDeepStrictEqual(current && cleanApplied(current), expected && cleanApplied(expected))) {
          throw new WorkspaceError("conflict", "This starter pack changed during setup. Reload its current status.");
        }
        await store.putStarterPack(preserveSharing(entry, current));
      };
      if (transaction) await write(transaction);
      else await repository.atomically(write);
      expected = structuredClone(entry);
    };
  }

  // An application owns a single cleanup record. A second tab must see the first
  // request's saved resources before it decides whether to install or remove them.
  const mutations = new Map<string, Promise<void>>();
  function serialized(run: (input: unknown, context: ExecutionContext, check: () => Promise<void>) => Promise<AppliedStarterPack>) {
    return async (input: unknown, context: ExecutionContext) => {
      const { workspace } = context;
      const previous = mutations.get(workspace) ?? Promise.resolve();
      const work = previous.then(() => withLease(workspace, check => run(input, context, check)));
      const tail = work.then(() => undefined, () => undefined);
      mutations.set(workspace, tail);
      try {
        return await work;
      } finally {
        if (mutations.get(workspace) === tail) mutations.delete(workspace);
      }
    };
  }

  // Shared sample content must be the same for administrators with different personal languages.
  async function defaultLocale(workspace: string) {
    return starterPackTag(await options.organizationLanguage?.(workspace));
  }

  function hasCapability(id: string): boolean {
    const reg = getRegistry();
    return Boolean(reg?.definitions().some((def) => def.id === id));
  }

  async function tryExecute<T>(id: string, input: unknown, context: ExecutionContext): Promise<T | undefined> {
    const reg = getRegistry();
    if (!reg || !hasCapability(id)) return undefined;
    try {
      return (await reg.execute(id, input, context)) as T;
    } catch (error) {
      if (isWorkspaceError(error) && SKIPPABLE_CODES.has(error.code)) return undefined;
      throw error;
    }
  }

  async function safeBestEffort(work: () => Promise<unknown>): Promise<void> {
    try {
      await work();
    } catch (error) {
      if (!isWorkspaceError(error) || !SKIPPABLE_CODES.has(error.code)) {
        log?.(error);
      }
    }
  }

  async function addWelcomeSkills(context: ExecutionContext, skillIds: readonly string[]): Promise<void> {
    if (!configuration || !skillIds.length) return;
    try {
      const place = { organization: context.workspace };
      const stored = await configuration.stored(memberWelcomeSettings.skills, "organization", place);
      const current = Array.isArray(stored.value)
        ? stored.value.filter((entry): entry is string => typeof entry === "string" && entry.trim().length > 0)
        : [];
      const merged = [...new Set([...current, ...skillIds])];
      if (merged.length === current.length && merged.every((id, index) => id === current[index])) return;
      await configuration.change(
        memberWelcomeSettings.skills,
        "organization",
        place,
        { value: merged, expectedVersion: stored.version, actor: context.actor.id },
        context,
      );
    } catch (error) {
      log?.(error);
    }
  }

  async function removeWelcomeSkills(context: ExecutionContext, skillIds: readonly string[]): Promise<void> {
    if (!configuration || !skillIds.length) return;
    try {
      const place = { organization: context.workspace };
      const stored = await configuration.stored(memberWelcomeSettings.skills, "organization", place);
      const current = Array.isArray(stored.value)
        ? stored.value.filter((entry): entry is string => typeof entry === "string")
        : [];
      const drop = new Set(skillIds);
      const remaining = current.filter((id) => !drop.has(id));
      if (remaining.length === current.length) return;
      await configuration.change(
        memberWelcomeSettings.skills,
        "organization",
        place,
        { value: remaining, expectedVersion: stored.version, actor: context.actor.id },
        context,
      );
    } catch (error) {
      log?.(error);
    }
  }

  async function applyDepartments(
    pack: StarterPackDefinition,
    locale: StarterPackLanguage,
    context: ExecutionContext,
    resources: StarterPackAppliedResources,
  ): Promise<void> {
    if (pack.departments.length > 0 && hasCapability(departmentCapabilities.create.id)) {
      const existing = await repository.departments(context.workspace, { includeArchived: true });
      const archivedCodes = new Set(existing.flatMap(dept => dept.state === "archived" && dept.code ? [dept.code.toUpperCase()] : []));
      const keyToId = new Map<string, string>();
      const remaining = [...pack.departments];
      let progress = true;
      while (remaining.length > 0 && progress) {
        progress = false;
        for (let i = 0; i < remaining.length; ) {
          const item = remaining[i];
          if (item.parentKey && !keyToId.has(item.parentKey)) {
            i++;
            continue;
          }
          remaining.splice(i, 1);
          progress = true;
          const parentId = item.parentKey ? (keyToId.get(item.parentKey) ?? null) : null;
          const name = localizeStarterPackText(item.name, locale);
          const code = starterKey(item.code.toUpperCase(), archivedCodes);
          const match = existing.find((dept) =>
            dept.state === "active"
            && ((dept.parentId === parentId && dept.name.toLowerCase() === name.toLowerCase())
              || (code && dept.code?.toUpperCase() === code)),
          );
          if (match) {
            keyToId.set(item.key, match.id);
            continue;
          }
          try {
            const created = await tryExecute<{ id: string }>(
              departmentCapabilities.create.id,
              { name, parentId, code },
              context,
            );
            if (created?.id) {
              keyToId.set(item.key, created.id);
              resources.departmentIds.push(created.id);
            }
          } catch (error) {
            if (isWorkspaceError(error) && error.code === "conflict") {
              const refreshed = await repository.departments(context.workspace, { includeArchived: false });
              const found = refreshed.find((dept) =>
                dept.state === "active"
                && ((dept.parentId === parentId && dept.name.toLowerCase() === name.toLowerCase())
                  || (code && dept.code?.toUpperCase() === code)),
              );
              if (found) keyToId.set(item.key, found.id);
            } else {
              log?.(error);
            }
          }
        }
      }
    }

    if (pack.orgRoles.length > 0 && hasCapability(orgRoleCapabilities.create.id)) {
      const existingRoles = await repository.orgRoles(context.workspace);
      const existingNames = new Set(existingRoles.map((role) => role.name.toLowerCase()));
      for (const role of pack.orgRoles) {
        const name = localizeStarterPackText(role.name, locale);
        if (existingNames.has(name.toLowerCase())) continue;
        const description = localizeStarterPackText(role.description, locale);
        try {
          const created = await tryExecute<{ id: string }>(
            orgRoleCapabilities.create.id,
            {
              name,
              description,
              // In the currency the pack's approvals start in: a limit in another one could not be compared with a request.
              ...(role.approvalLimit ? { approvalLimit: { ...role.approvalLimit, currency: defaultCurrencyOf(context.localization) } } : {}),
            },
            context,
          );
          if (created?.id) {
            resources.orgRoleIds.push(created.id);
            existingNames.add(name.toLowerCase());
          }
        } catch (error) {
          if (!isWorkspaceError(error) || error.code !== "conflict") {
            log?.(error);
          }
        }
      }
    }
  }

  async function applyPoliciesDrive(
    pack: StarterPackDefinition,
    locale: StarterPackLanguage,
    context: ExecutionContext,
    resources: StarterPackAppliedResources,
  ): Promise<void> {
    if (!pack.policiesDrive) return;
    const driveName = localizeStarterPackText(pack.policiesDrive.driveName, locale);
    const knownNames = new Set([
      driveName.toLowerCase(),
      pack.policiesDrive.driveName.en.toLowerCase(),
      pack.policiesDrive.driveName["zh-CN"].toLowerCase(),
      "policies",
      "公司制度",
      "制度与规范",
      "organization library",
      "组织共享盘",
    ]);

    let targetDriveId = resources.policiesDriveId;
    if (!targetDriveId) {
      const listCap = hasCapability("drive.admin.drive.list")
        ? "drive.admin.drive.list"
        : teamDriveOperations.list.id;
      const existingDrives = (await tryExecute<Array<{ id: string; name: string; trashedAt?: number }>>(listCap, {}, context)) ?? [];
      const existingPolicies = existingDrives.find((drive) =>
        drive.trashedAt === undefined && knownNames.has(drive.name.trim().toLowerCase()),
      );
      if (existingPolicies) {
        // Reuse existing Policies / Organization Library drive without claiming pack ownership so removal never deletes it.
        targetDriveId = existingPolicies.id;
      } else if (hasCapability(teamDriveOperations.create.id)) {
        const createdDrive = await tryExecute<{ id: string; settingsVersion?: number }>(
          teamDriveOperations.create.id,
          { name: driveName },
          context,
        );
        if (createdDrive?.id) {
          targetDriveId = createdDrive.id;
          resources.policiesDriveId = createdDrive.id;
          if (hasCapability(teamDriveGovernanceOperations.update.id)) {
            // Configure governed Organization Shared Drive: all active & future org members automatically get
            // read-only viewer access, and publishing requires drive manager approval with lock-on-publish.
            await safeBestEffort(() => tryExecute(
              teamDriveGovernanceOperations.update.id,
              {
                id: createdDrive.id,
                expectedVersion: createdDrive.settingsVersion ?? 0,
                governance: {
                  defaultAudience: "members",
                  defaultAudienceRole: pack.policiesDrive!.memberRole,
                  defaultDepartmentIds: [],
                  accessApproval: {
                    approverSource: "drive_managers",
                    requiredApprovals: 1,
                    approverUserIds: [],
                    allowCrossDepartmentRequests: true,
                    allowCrossOrganizationRequests: false,
                  },
                  publishApproval: {
                    enabled: true,
                    approverSource: "drive_managers",
                    requiredApprovals: 1,
                    approverUserIds: [],
                    lockOnPublish: true,
                  },
                },
              },
              context,
            ));
          } else if (hasCapability(teamDriveOperations.addMember.id)) {
            // Fallback when Drive governance is not registered: add active non-guest members individually (Z.16).
            const members = await repository.members(context.workspace);
            const activeOthers = members.filter((m) =>
              m.state === "active" && m.role !== "guest" && m.userId !== context.actor.id,
            ).slice(0, 200);
            for (const member of activeOthers) {
              await safeBestEffort(() => tryExecute(
                teamDriveOperations.addMember.id,
                {
                  id: createdDrive.id,
                  userId: member.userId,
                  role: administers(member.role) ? "manager" : pack.policiesDrive!.memberRole,
                },
                context,
              ));
            }
          }
        }
      }
    }

    if (!targetDriveId || !hasCapability("office.document.create")) return;

    const existingFiles = (await tryExecute<Array<{ id: string; name: string }>>(
      "drive.file.list",
      { folder: targetDriveId },
      context,
    )) ?? [];
    const existingFileNames = new Set(existingFiles.map((file) => file.name.trim().toLowerCase()));

    for (const doc of pack.policiesDrive.documents) {
      const title = localizeStarterPackText(doc.title, locale);
      if (existingFileNames.has(title.toLowerCase())) continue;
      const body = localizeStarterPackText(doc.body, locale);
      const created = await tryExecute<{ id: string }>(
        "office.document.create",
        { kind: "doc", name: title, folder: targetDriveId, text: body },
        context,
      );
      if (created?.id) {
        resources.policyFileIds.push(created.id);
        existingFileNames.add(title.toLowerCase());
        // Grant all active organization members viewer access on each policy doc so future joiners can read them too.
        await safeBestEffort(() => tryExecute(
          "drive.access.grant",
          { id: created.id, subject: { kind: "members" }, role: pack.policiesDrive!.memberRole },
          context,
        ));
      }
    }
  }

  async function applySkills(
    pack: StarterPackDefinition,
    locale: StarterPackLanguage,
    context: ExecutionContext,
    resources: StarterPackAppliedResources,
  ): Promise<void> {
    if (!pack.skills.length) return;
    const publishedIds: string[] = [];
    const existingOrgNames = new Set<string>();

    const skillsPort = skills?.();
    if (skillsPort?.listOrganizationSkills) {
      const existingOrg = await skillsPort.listOrganizationSkills(context.workspace).catch(() => []);
      for (const entry of existingOrg) existingOrgNames.add(entry.name.trim().toLowerCase());
    } else if (hasCapability(skillCapabilities.list)) {
      const existingListed = await tryExecute<Array<{ scope: string; name: string }>>(skillCapabilities.list, {}, context) ?? [];
      for (const entry of existingListed) {
        if (entry.scope === "organization") existingOrgNames.add(entry.name.trim().toLowerCase());
      }
    }

    let capabilityUnavailableForModel = false;
    const fallbackPending: Array<{ name: string; description: string; instructions: string }> = [];

    for (const skill of pack.skills) {
      const name = localizeStarterPackText(skill.name, locale);
      if (existingOrgNames.has(name.toLowerCase())) continue;
      const description = localizeStarterPackText(skill.description, locale);
      const instructions = localizeStarterPackText(skill.instructions, locale);

      if (!capabilityUnavailableForModel && hasCapability(skillCapabilities.create) && hasCapability(skillCapabilities.publish)) {
        try {
          const draft = await getRegistry()!.execute(
            skillCapabilities.create,
            { name, description, instructions },
            context,
          ) as { id?: string } | undefined;
          if (draft?.id) {
            const published = await getRegistry()!.execute(
              skillCapabilities.publish,
              { id: draft.id },
              context,
            ) as { id?: string } | undefined;
            if (published?.id) {
              publishedIds.push(published.id);
              resources.skillIds.push(published.id);
              existingOrgNames.add(name.toLowerCase());
            }
            // Trash the temporary personal draft file so My Drive stays clean.
            await safeBestEffort(() => tryExecute("drive.file.trash", { id: draft.id }, context));
          }
          continue;
        } catch (error) {
          if (isWorkspaceError(error) && SKIPPABLE_CODES.has(error.code)) {
            capabilityUnavailableForModel = true;
            fallbackPending.push({ name, description, instructions });
            continue;
          }
          log?.(error);
          continue;
        }
      }
      fallbackPending.push({ name, description, instructions });
    }

    // Model-free fallback (BP70): seed organization skills through the SKILLS port when Copilot capabilities wait on a model.
    if (fallbackPending.length > 0 && skillsPort?.listOrganizationSkills && skillsPort?.restoreOrganizationSkills) {
      try {
        const current = await skillsPort.listOrganizationSkills(context.workspace);
        const now = clock();
        const additions: OrganizationSkillSnapshot[] = [];
        for (const item of fallbackPending) {
          if (current.some((entry) => entry.name.trim().toLowerCase() === item.name.toLowerCase())) continue;
          const id = randomUUID();
          additions.push({
            id,
            name: item.name,
            description: item.description,
            instructions: item.instructions,
            updatedAt: now,
          });
        }
        if (additions.length > 0) {
          await skillsPort.restoreOrganizationSkills(context.workspace, [...current, ...additions], context.actor.id);
          for (const added of additions) {
            publishedIds.push(added.id);
            resources.skillIds.push(added.id);
          }
        }
      } catch (error) {
        log?.(error);
      }
    }

    if (publishedIds.length > 0) {
      await addWelcomeSkills(context, publishedIds);
    }
  }

  async function applyApprovals(
    pack: StarterPackDefinition,
    locale: StarterPackLanguage,
    context: ExecutionContext,
    resources: StarterPackAppliedResources,
  ): Promise<void> {
    const customApprovals = pack.customApprovals ?? [];
    if ((!pack.approvals.length && !customApprovals.length) || !hasCapability("approvals.template.create")) return;

    const starterResult = await tryExecute<{ starters?: typeof approvalStarterTemplates }>(
      "approvals.template.starters",
      {},
      context,
    );
    const catalog = starterResult?.starters?.length ? starterResult.starters : approvalStarterTemplates;
    const bySlug = new Map(catalog.map((starter) => [starter.slug, starter]));

    const existingList = await tryExecute<{ templates?: Array<{ id: string; slug?: string; status?: string }> }>(
      "approvals.template.list",
      { includeAll: true },
      context,
    );
    const archivedSlugs = new Set((existingList?.templates ?? []).flatMap(template =>
      template.status === "archived" && template.slug ? [template.slug] : [],
    ));
    const existingSlugs = new Set(
      (existingList?.templates ?? [])
        .filter((tmpl) => tmpl.status !== "archived" && tmpl.slug)
        .map((tmpl) => tmpl.slug!),
    );

    for (const base of pack.approvals) {
      const slug = starterKey(base, archivedSlugs);
      if (existingSlugs.has(slug)) continue;
      const starter = bySlug.get(base);
      if (!starter) continue;
      try {
        const created = await tryExecute<{ id?: string; status?: string }>(
          "approvals.template.create",
          {
            slug,
            ...starterSummary(starter, locale.tag),
            category: starter.category,
            formSchema: starterSchema(starter.slug, starter.formSchema, locale.tag),
            chainSpec: starterChain(starter.slug, starter.chainSpec, locale.tag),
            specialCases: starter.specialCases,
            publish: true,
          },
          context,
        );
        if (created?.id) {
          if (created.status !== "published" && hasCapability("approvals.template.publish")) {
            await safeBestEffort(() => tryExecute("approvals.template.publish", { id: created.id }, context));
          }
          resources.approvalTemplateIds.push(created.id);
          existingSlugs.add(slug);
        }
      } catch (error) {
        if (!isWorkspaceError(error) || error.code !== "conflict") {
          log?.(error);
        }
      }
    }

    for (const custom of customApprovals) {
      const slug = starterKey(custom.slug, archivedSlugs);
      if (existingSlugs.has(slug)) continue;
      try {
        const created = await tryExecute<{ id?: string; status?: string }>(
          "approvals.template.create",
          {
            slug,
            name: localizeStarterPackText(custom.name, locale),
            description: localizeStarterPackText(custom.description, locale),
            category: custom.category,
            formSchema: starterSchema(custom.slug, starterInCurrency(custom.formSchema, defaultCurrencyOf(context.localization)), locale.tag),
            chainSpec: starterChain(custom.slug, custom.chainSpec, locale.tag),
            specialCases: custom.specialCases ?? defaultSpecialCases(),
            publish: true,
          },
          context,
        );
        if (created?.id) {
          if (created.status !== "published" && hasCapability("approvals.template.publish")) {
            await safeBestEffort(() => tryExecute("approvals.template.publish", { id: created.id }, context));
          }
          resources.approvalTemplateIds.push(created.id);
          existingSlugs.add(slug);
        }
      } catch (error) {
        if (!isWorkspaceError(error) || error.code !== "conflict") {
          log?.(error);
        }
      }
    }
  }

  async function applySamples(
    pack: StarterPackDefinition,
    locale: StarterPackLanguage,
    context: ExecutionContext,
    resources: StarterPackAppliedResources,
  ): Promise<void> {
    if (!pack.samples.length || !hasCapability("office.document.create")) return;
    const existingFiles = (await tryExecute<Array<{ id: string; name: string; kind: string; parentId: string | null }>>(
      "drive.file.list",
      {},
      context,
    )) ?? [];
    const existingTopLevel = new Set(
      existingFiles
        .filter((file) => file.parentId === null)
        .map((file) => `${file.kind}:${file.name.trim().toLowerCase()}`),
    );

    for (const sample of pack.samples) {
      const title = localizeStarterPackText(sample.title, locale);
      const dedupeKey = `${sample.kind}:${title.toLowerCase()}`;
      if (existingTopLevel.has(dedupeKey)) continue;
      const body = localizeStarterPackText(sample.body, locale);
      const payload = { kind: sample.kind, name: title, brief: true };
      const content = sample.kind === "sheet"
        ? { rows: parseStarterSheetRows(body), decimalPlaces: 0 }
        : sample.kind === "slide"
          ? {
            slides: [
              { title, body, notes: localizeStarterPackText(sample.summary, locale) },
              ...(sample.additionalSlides ?? []).map((slide) => ({
                title: localizeStarterPackText(slide.title, locale),
                body: localizeStarterPackText(slide.body, locale),
                notes: localizeStarterPackText(slide.notes, locale),
              })),
            ],
          }
          : { text: body };
      const created = await tryExecute<{ id: string }>("office.document.create", { ...payload, ...content }, context);
      if (created?.id) {
        resources.sampleFileIds.push(created.id);
        existingTopLevel.add(dedupeKey);
      }
    }
  }

  const capabilities: Capability[] = [
    {
      definition: starterPackCapabilities.list,
      run: async (rawInput, context) => {
        requireAdmin(context, "list workspace starter packs");
        const input = (rawInput ?? {}) as { locale?: string };
        const organizationLocale = await defaultLocale(context.workspace);
        const locale = await loadStarterPackLanguage(input.locale ?? organizationLocale);
        // Keep the bilingual wire format for older clients and include the requested language.
        const summary = (field: StarterPackDefinition["name"]) =>
          locale.tag === DEFAULT_STARTER_PACK_LOCALE || locale.tag === "zh-CN"
            ? field
            : { ...field, [locale.tag]: locale.text(field) };
        const stored = await repository.starterPacks(context.workspace);
        const eligible = options.demos ? await activeStarterMembers(repository, context.workspace, stored) : [];
        const shareable = new Set(eligible.map(m => m.userId));
        const byPackId = new Map(stored.map((entry) => [entry.packId, entry]));
        const packs: StarterPackSummary[] = STARTER_PACKS.map((pack) => {
          const preview = previewStarterPack(pack, pack.defaultComponents, locale);
          const record = byPackId.get(pack.id);
          const applied = record && cleanApplied(record);
          const sharing = record?.resources.team?.memberIds.some(id => shareable.has(id)) ? shareStatus(record, context.actor.id) : undefined;
          return {
            id: pack.id,
            name: summary(pack.name),
            tagline: summary(pack.tagline),
            description: summary(pack.description),
            audience: summary(pack.audience),
            defaultComponents: [...pack.defaultComponents],
            ...(pack.simulatedCompanyId ? { simulatedCompanyId: pack.simulatedCompanyId } : {}),
            counts: preview.counts,
            ...(applied ? { applied } : {}),
            ...(sharing ? { sharing } : {}),
          };
        });
        return { packs, defaultLocale: organizationLocale, canStartTeam: hasCapability("office.document.create") && Boolean(await options.teams?.available(context)) };
      },
    },
    {
      definition: starterPackCapabilities.share,
      run: async (rawInput, context) => {
        requireAdmin(context, "share a demo");
        if (!options.demos) throw new WorkspaceError("not_enabled", "Demo sharing is unavailable.");
        const { packId, spaceId, action } = rawInput as DemoShareInput;
        const result = await options.demos.manage(context.workspace, context.actor.id, packId, spaceId, action);
        noteAudit(context, {
          service: "organization",
          resource: { workspace: context.workspace, type: "organization.organization", id: context.workspace },
        });
        await events?.publish(context, starterPackEvents.sharing.type, { packId, action }, { subject: context.workspace });
        return result;
      },
    },
    {
      definition: starterPackCapabilities.preview,
      run: async (rawInput, context): Promise<StarterPackPreview> => {
        requireAdmin(context, "preview workspace starter packs");
        const input = rawInput as { packId: StarterPackId; components?: StarterPackComponent[]; locale?: string };
        const pack = starterPackById(input.packId);
        if (!pack) throw new WorkspaceError("not_found", `Unknown starter pack "${String(input.packId)}".`);
        const locale = await loadStarterPackLanguage(input.locale ?? await defaultLocale(context.workspace));
        return previewStarterPack(pack, input.components ?? pack.defaultComponents, locale);
      },
    },
    {
      definition: starterPackCapabilities.apply,
      run: serialized(async (rawInput, context, check): Promise<AppliedStarterPack> => {
        requireAdmin(context, "apply workspace starter packs");
        const input = rawInput as { packId: StarterPackId; components?: StarterPackComponent[]; locale?: string; withTeam?: boolean; timeZone?: string };
        const pack = starterPackById(input.packId);
        if (!pack) throw new WorkspaceError("not_found", `Unknown starter pack "${String(input.packId)}".`);
        if (input.timeZone && !isTimeZone(input.timeZone)) throw new WorkspaceError("invalid_input", `"${input.timeZone}" is not a time zone this server knows.`);
        const locale = await loadStarterPackLanguage(input.locale ?? await defaultLocale(context.workspace));
        const requested = pack.id === "blank"
          ? []
          : starterPackComponents.filter((component) => (input.components ?? pack.defaultComponents).includes(component));

        const existing = await repository.starterPack(context.workspace, pack.id);
        await check();
        const alreadyApplied = existing?.status === "applied";
        const resources: StarterPackAppliedResources = alreadyApplied
          ? cleanResources(structuredClone(existing.resources))
          : emptyResources();
        if (input.withTeam && !resources.team && (
          !requested.includes("samples") || alreadyApplied || !hasCapability("office.document.create")
          || !await options.teams?.available(context)
        )) {
          throw new WorkspaceError("forbidden", "Start the sample team in a private organization with sample files and built-in Chat.");
        }
        // Reject an explicit cap before writing any files or marking the template installed.
        if (input.withTeam && !resources.team) await options.teams?.checkCapacity(context.workspace, pack, locale);
        const appliedComponents = new Set<StarterPackComponent>(alreadyApplied ? existing.components : []);
        const missingComponents = requested.filter((component) => !appliedComponents.has(component));

        if (pack.id !== "blank") {
          for (const component of missingComponents) {
            if (component === "departments") {
              await applyDepartments(pack, locale, context, resources);
            } else if (component === "policiesDrive") {
              await applyPoliciesDrive(pack, locale, context, resources);
            } else if (component === "skills") {
              await applySkills(pack, locale, context, resources);
            } else if (component === "approvals") {
              await applyApprovals(pack, locale, context, resources);
            } else if (component === "samples") {
              await applySamples(pack, locale, context, resources);
            }
            appliedComponents.add(component);
          }
        }

        const entry = cleanApplied({
          workspace: context.workspace,
          packId: pack.id,
          status: "applied",
          components: [...appliedComponents],
          resources,
          appliedBy: alreadyApplied ? existing.appliedBy : context.actor.id,
          appliedAt: alreadyApplied ? existing.appliedAt : clock(),
        });

        await check();
        const save = recordChanges(existing);
        await save(entry);
        if (input.withTeam && !entry.resources.team && options.teams) {
          await options.teams.start(context, pack, locale, entry.resources, clock(), async store => {
            if (!store) await check();
            await save(entry, store);
          }, check, input.timeZone);
        }
        await safeBestEffort(async () => {
          await setup?.()?.done(context, platformSteps.starterPack);
        });
        noteAudit(context, {
          service: "organization",
          resource: { workspace: context.workspace, type: "organization.organization", id: context.workspace },
        });
        if (!alreadyApplied || missingComponents.length > 0) {
          await events?.publish(
            context,
            starterPackEvents.applied.type,
            { packId: entry.packId, components: entry.components },
            { subject: context.workspace },
          );
        }
        return entry;
      }),
    },
    {
      definition: starterPackCapabilities.remove,
      run: serialized(async (rawInput, context, check): Promise<AppliedStarterPack> => {
        requireAdmin(context, "remove workspace starter packs");
        const input = rawInput as { packId: StarterPackId };
        const pack = starterPackById(input.packId);
        if (!pack) throw new WorkspaceError("not_found", `Unknown starter pack "${String(input.packId)}".`);
        const existing = await repository.starterPack(context.workspace, pack.id);
        if (!existing) {
          throw new WorkspaceError("not_found", "That starter pack has not been applied to this organization.");
        }
        if (existing.status === "removed") return cleanApplied(existing);

        const { resources } = existing;

        if (resources.team) {
          if (context.actor.id !== existing.appliedBy || !options.teams) {
            throw new WorkspaceError("forbidden", "Only the person who created the sample team can remove their private materials.");
          }
          await options.teams.remove(context, resources.team, existing.appliedAt, resources.sampleFileIds);
        }

        // 1. Trash tracked sample files only.
        for (const fileId of resources.sampleFileIds) {
          await safeBestEffort(() => tryExecute("drive.file.trash", { id: fileId }, context));
        }

        // 2. Trash tracked starter policy files only.
        for (const fileId of resources.policyFileIds) {
          await safeBestEffort(() => tryExecute("drive.file.trash", { id: fileId }, context));
        }

        // 3. Trash Policies Team Drive ONLY if created by this pack AND no user-created files remain inside it.
        if (resources.policiesDriveId) {
          const driveId = resources.policiesDriveId;
          const listed = await tryExecute<Array<{ id: string }>>("drive.file.list", { folder: driveId }, context);
          if (listed?.length === 0) {
            await safeBestEffort(() => tryExecute(teamDriveOperations.delete.id, { id: driveId }, context));
          }
        }

        // 4. Unpublish tracked organization skills and clean them from welcomeSkills.
        if (resources.skillIds.length > 0) {
          const failedFallbackIds: string[] = [];
          for (const skillId of resources.skillIds) {
            if (hasCapability(skillCapabilities.unpublish)) {
              try {
                await getRegistry()!.execute(skillCapabilities.unpublish, { id: skillId }, context);
                continue;
              } catch (error) {
                if (isWorkspaceError(error) && SKIPPABLE_CODES.has(error.code)) {
                  failedFallbackIds.push(skillId);
                  continue;
                }
                log?.(error);
                continue;
              }
            }
            failedFallbackIds.push(skillId);
          }
          const skillsPort = skills?.();
          if (failedFallbackIds.length > 0 && skillsPort?.listOrganizationSkills && skillsPort?.restoreOrganizationSkills) {
            await safeBestEffort(async () => {
              const drop = new Set(failedFallbackIds);
              const current = await skillsPort.listOrganizationSkills!(context.workspace);
              const kept = current.filter((entry) => !drop.has(entry.id));
              if (kept.length !== current.length) {
                await skillsPort.restoreOrganizationSkills!(context.workspace, kept, context.actor.id);
              }
            });
          }
          await removeWelcomeSkills(context, resources.skillIds);
        }

        // 5. Archive tracked approval templates.
        for (const templateId of resources.approvalTemplateIds) {
          await safeBestEffort(() => tryExecute("approvals.template.archive", { id: templateId }, context));
        }

        // 6. Delete tracked functional org roles ONLY when no real member holds them.
        for (const roleId of resources.orgRoleIds) {
          await safeBestEffort(async () => {
            const holders = await repository.orgRoleHolders(context.workspace, { roleId });
            if (holders.length === 0) {
              await tryExecute(orgRoleCapabilities.delete.id, { id: roleId }, context);
            }
          });
        }

        // 7. Archive tracked departments in reverse order (leaves first); archive refuses non-empty departments safely.
        for (const deptId of [...resources.departmentIds].reverse()) {
          await safeBestEffort(async () => {
            try {
              await tryExecute(departmentCapabilities.archive.id, { id: deptId }, context);
            } catch (error) {
              if (!isWorkspaceError(error) || error.code !== "conflict") throw error;
            }
          });
        }

        const updated = cleanApplied({
          ...existing,
          status: "removed",
          removedAt: clock(),
        });
        await check();
        const save = recordChanges(existing);
        await save(updated);
        noteAudit(context, {
          service: "organization",
          resource: { workspace: context.workspace, type: "organization.organization", id: context.workspace },
        });
        await events?.publish(
          context,
          starterPackEvents.removed.type,
          { packId: updated.packId },
          { subject: context.workspace },
        );
        return updated;
      }),
    },
  ];

  return { capabilities };
}
