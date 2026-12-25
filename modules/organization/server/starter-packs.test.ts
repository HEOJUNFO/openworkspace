import assert from "node:assert/strict";
import { test } from "node:test";
import type { ApprovalChainSpec, ApprovalFormSchema } from "@open-workspace/core/approvals";
import { UNREACHABLE_MS } from "@open-workspace/core/cluster";
import type { ExecutionContext } from "@open-workspace/core/context";
import { WorkspaceError } from "@open-workspace/core/errors";
import { interfaceLanguages } from "@open-workspace/core/localization";
import { memberWelcomeSettings, type WorkspaceRole } from "@open-workspace/core/organization";
import { scimSettingKeys } from "@open-workspace/core/scim";
import { platformSteps } from "@open-workspace/core/setup";
import { skillCapabilities, skillWelcomeDepartmentSetting } from "@open-workspace/core/skills";
import {
  loadStarterPackLanguage,
  STARTER_PACKS,
  starterPackCapabilities,
  starterPackEvents,
  type AppliedStarterPack,
  type StarterPackPreview,
} from "@open-workspace/core/starter-packs";
import {
  teamDriveGovernanceOperations,
  teamDriveOperations,
  type TeamDriveGovernancePatch,
} from "@open-workspace/core/team-drives";
import { createRegistry, type Capability } from "@open-workspace/server-core/capabilities";
import { memoryCluster, sharedLeases, type SharedLeases } from "@open-workspace/server-core/cluster/repository";
import { memoryConfig } from "@open-workspace/server-core/config/memory";
import { createConfiguration } from "@open-workspace/server-core/config/service";
import type { Events } from "@open-workspace/server-core/events";
import type { Setup } from "@open-workspace/server-core/setup";
import type { OrganizationSkillSnapshot, Skills } from "@open-workspace/server-core/skills";
import { createDepartments, departmentSettings } from "./departments.ts";
import { memoryOrganization } from "./memory.ts";
import { createOrganizationRoles } from "./org-roles.ts";
import { createStarterPacks, parseStarterSheetRows, starterPackStep, type StarterPackSummary } from "./starter-packs.ts";
import { memberIntroduction, welcomeSettings } from "./welcome.ts";

const PEOPLE = [
  { id: "u-owner", name: "Ada Owner", email: "ada@example.com" },
  { id: "u-admin", name: "Grace Admin", email: "grace@example.com" },
  { id: "u-member", name: "Bob Member", email: "bob@example.com" },
  { id: "u-eng", name: "Eve Engineer", email: "eve@example.com" },
];

function ctx(userId: string, role: WorkspaceRole, locale?: string): ExecutionContext {
  return {
    workspace: "default",
    role,
    actor: { id: userId, name: PEOPLE.find((p) => p.id === userId)?.name ?? userId, kind: "person" },
    scopes: ["read", "write"],
    channel: "page",
    requestId: "req-test",
    ...(locale ? {
      localization: {
        schemaVersion: 1 as const,
        uiLocale: locale,
        formatLocale: locale,
        timeZone: "UTC",
        calendar: "gregory",
        numberingSystem: "latn",
        hourCycle: "h23" as const,
        firstDayOfWeek: 1 as const,
        minimalDaysInFirstWeek: 4,
        direction: "ltr" as const,
        configRevision: "0",
        catalogRevision: "0",
      },
    } : {}),
  };
}

interface HarnessOptions {
  repository?: ReturnType<typeof memoryOrganization>;
  leases?: SharedLeases;
  beforeLanguage?: () => Promise<void>;
  organizationLanguage?: string;
  noModel?: boolean;
  existingPoliciesDrive?: { id: string; name: string };
  withDriveGovernance?: boolean;
}

async function createHarness(options: HarnessOptions = {}) {
  const repository = options.repository ?? memoryOrganization(PEOPLE, 100);
  await repository.putMember("default", "u-owner", "owner", "active", "first", 100);
  await repository.putMember("default", "u-admin", "admin", "active", "invitation", 101);
  await repository.putMember("default", "u-member", "member", "active", "invitation", 102);
  await repository.putMember("default", "u-eng", "member", "active", "invitation", 103);

  const configuration = createConfiguration({
    definitions: [
      ...welcomeSettings,
      ...departmentSettings,
      {
        key: scimSettingKeys.ownsDepartmentTree,
        version: 1,
        type: "boolean",
        default: false,
        scopes: ["organization"],
        effect: "live",
        label: "SCIM owns department tree",
        description: "Test definition for SCIM department ownership.",
      },
    ],
    deployment: { values: new Map(), unknown: [] },
    repository: memoryConfig(),
    secrets: {
      write: async () => "secret:00000000-0000-0000-0000-000000000000",
      read: async () => undefined,
    },
  });

  const publishedEvents: Array<{ type: string; data: unknown }> = [];
  const events = {
    publish: async (_context: ExecutionContext, type: string, data: unknown) => {
      publishedEvents.push({ type, data });
    },
    listen: () => () => undefined,
  } as unknown as Events;

  const setupDoneSteps: string[] = [];
  const setup: Setup = {
    done: async (_context, step) => {
      setupDoneSteps.push(step);
    },
    view: async () => ({ steps: [], left: 0 }),
    checklist: async () => ({ steps: [], left: 0 }),
  };

  // Simulated Drive / Office / Approvals / Copilot capability state
  let seq = 0;
  const nextId = (prefix: string) => `${prefix}-${++seq}`;
  const drives = new Map<string, {
    id: string;
    name: string;
    settingsVersion: number;
    trashedAt?: number;
    members: Array<{ userId: string; role: string }>;
    governance?: TeamDriveGovernancePatch;
  }>();
  const governanceUpdates: Array<{ id: string; expectedVersion: number; governance: TeamDriveGovernancePatch }> = [];
  if (options.existingPoliciesDrive) {
    drives.set(options.existingPoliciesDrive.id, {
      id: options.existingPoliciesDrive.id,
      name: options.existingPoliciesDrive.name,
      settingsVersion: 0,
      members: [{ userId: "u-owner", role: "manager" }],
    });
  }
  const files = new Map<string, { id: string; kind: string; name: string; parentId: string | null; text?: string; rows?: unknown[][]; slides?: { title: string; body: string; notes: string }[]; trashedAt?: number }>();
  const grants: Array<{ id: string; subject: { kind: string; id?: string }; role: string }> = [];
  const approvalTemplates = new Map<string, {
    id: string; slug: string; name: string; status: string; formSchema: ApprovalFormSchema; chainSpec: ApprovalChainSpec;
  }>();
  const orgSkills = new Map<string, OrganizationSkillSnapshot>();
  const draftSkills = new Map<string, { id: string; name: string; description: string; instructions: string }>();

  const skillsPort: Skills = {
    applicable: async (_context, ids) => ({
      applied: ids
        .map((id) => orgSkills.get(id))
        .filter((entry): entry is OrganizationSkillSnapshot => Boolean(entry))
        .map((entry) => ({
          id: entry.id,
          scope: "organization" as const,
          name: entry.name,
          description: entry.description,
          instructions: entry.instructions,
        })),
      refused: [],
    }),
    listOrganizationSkills: async () => [...orgSkills.values()],
    restoreOrganizationSkills: async (_workspace, nextList) => {
      orgSkills.clear();
      for (const entry of nextList) orgSkills.set(entry.id, { ...entry });
    },
  };

  const registry = createRegistry({ checkOutputs: true });
  const departments = createDepartments({ repository, configuration, events });
  const orgRoles = createOrganizationRoles({ repository, events });

  const anyObj = { type: "object", additionalProperties: true, properties: {} } as const;
  const stub = (
    id: string,
    module: string,
    kind: "query" | "command",
    effect: "none" | "write" | "destructive",
    act: string,
    resource: string,
    run: (input: Record<string, unknown>, context: ExecutionContext) => unknown,
  ): Capability => ({
    definition: {
      id,
      version: 1,
      module,
      kind,
      effect,
      idempotent: kind === "query",
      openWorld: false,
      execution: "inline",
      channels: ["http", "mcp", "cli", "automation"],
      requires: { scopes: [kind === "query" ? "read" : "write"] },
      acts: [{ act, resource }],
      description: `Test stub for ${id} used by organization starter packs unit verification suite.`,
      input: anyObj,
      output: { anyOf: [anyObj, { type: "array", items: anyObj }] },
    },
    run: run as Capability["run"],
  });

  const externalStubs: Capability[] = [
    stub(teamDriveOperations.list.id, "drive", "query", "none", "reach", "drive.drive", () =>
      [...drives.values()].filter((d) => d.trashedAt === undefined),
    ),
    stub(teamDriveOperations.create.id, "drive", "command", "write", "create", "drive.drive", (input, context) => {
      const id = nextId("drive");
      const entry = {
        id,
        name: String(input.name),
        settingsVersion: 0,
        members: [{ userId: context.actor.id, role: "manager" }],
      };
      drives.set(id, entry);
      return entry;
    }),
    ...(options.withDriveGovernance !== false ? [
      stub(teamDriveGovernanceOperations.update.id, "drive", "command", "write", "manage_access", "drive.drive", (input) => {
        const id = String(input.id);
        const expectedVersion = Number(input.expectedVersion);
        const governance = input.governance as TeamDriveGovernancePatch;
        governanceUpdates.push({ id, expectedVersion, governance });
        const drive = drives.get(id);
        if (drive) {
          drive.governance = governance;
          drive.settingsVersion = expectedVersion + 1;
        }
        return drive ?? { id, settingsVersion: expectedVersion + 1, governance };
      }),
    ] : []),
    stub(teamDriveOperations.delete.id, "drive", "command", "destructive", "trash", "drive.drive", (input) => {
      const drive = drives.get(String(input.id));
      if (drive) drive.trashedAt = Date.now();
      return { id: String(input.id) };
    }),
    stub(teamDriveOperations.addMember.id, "drive", "command", "write", "add_member", "drive.drive", (input) => {
      const drive = drives.get(String(input.id));
      if (drive) drive.members.push({ userId: String(input.userId), role: String(input.role) });
      return drive ?? { id: String(input.id) };
    }),
    stub("drive.file.list", "drive", "query", "none", "reach", "drive.file", (input) =>
      [...files.values()].filter((file) =>
        file.trashedAt === undefined && (!input.folder || file.parentId === String(input.folder)),
      ),
    ),
    stub("drive.file.trash", "drive", "command", "write", "trash", "drive.file", (input) => {
      const file = files.get(String(input.id));
      if (file) file.trashedAt = Date.now();
      return file ?? { id: String(input.id) };
    }),
    stub("drive.access.grant", "drive", "command", "write", "share", "drive.file", (input) => {
      grants.push({
        id: String(input.id),
        subject: input.subject as { kind: string; id?: string },
        role: String(input.role),
      });
      return { ok: true };
    }),
    stub("office.document.create", "office", "command", "write", "create", "drive.file", (input) => {
      const id = nextId("file");
      const entry = {
        id,
        kind: String(input.kind),
        name: String(input.name),
        parentId: input.folder ? String(input.folder) : null,
        ...(typeof input.text === "string" ? { text: input.text } : {}),
        ...(Array.isArray(input.slides) ? { slides: input.slides } : {}),
        ...(Array.isArray(input.rows) ? { rows: input.rows as unknown[][] } : {}),
      };
      files.set(id, entry);
      return entry;
    }),
    stub(skillCapabilities.list, "copilot", "query", "none", "read", "copilot.skill", () => {
      if (options.noModel) throw new WorkspaceError("not_configured", "No AI model configured.");
      return [...orgSkills.values()].map((entry) => ({ ...entry, scope: "organization" }));
    }),
    stub(skillCapabilities.get, "copilot", "query", "none", "read", "copilot.skill", (input) => {
      const found = orgSkills.get(String(input.id));
      if (!found) throw new WorkspaceError("not_found", "No such skill.");
      return { ...found, scope: "organization" };
    }),
    stub(skillCapabilities.create, "copilot", "command", "write", "create", "copilot.skill", (input) => {
      if (options.noModel) throw new WorkspaceError("not_configured", "No AI model configured.");
      const id = nextId("draft-skill");
      draftSkills.set(id, {
        id,
        name: String(input.name),
        description: String(input.description),
        instructions: String(input.instructions),
      });
      files.set(id, { id, kind: "skill", name: String(input.name), parentId: null });
      return { id, scope: "personal", name: String(input.name) };
    }),
    stub(skillCapabilities.publish, "copilot", "command", "write", "publish", "copilot.skill", (input) => {
      if (options.noModel) throw new WorkspaceError("not_configured", "No AI model configured.");
      const draft = draftSkills.get(String(input.id));
      if (!draft) throw new WorkspaceError("not_found", "No such draft skill.");
      const id = nextId("org-skill");
      orgSkills.set(id, {
        id,
        name: draft.name,
        description: draft.description,
        instructions: draft.instructions,
        publishedFrom: draft.id,
        updatedAt: Date.now(),
      });
      return { id, scope: "organization", name: draft.name };
    }),
    stub(skillCapabilities.unpublish, "copilot", "command", "destructive", "unpublish", "copilot.skill", (input) => {
      if (options.noModel) throw new WorkspaceError("not_configured", "No AI model configured.");
      orgSkills.delete(String(input.id));
      return { unpublished: String(input.id) };
    }),
    stub("approvals.template.list", "approvals", "query", "none", "read", "approvals.template", () => ({
      templates: [...approvalTemplates.values()],
    })),
    stub("approvals.template.create", "approvals", "command", "write", "create", "approvals.template", (input) => {
      assert.ok(![...approvalTemplates.values()].some(template => template.slug === input.slug), "Archived slugs are reserved");
      const id = nextId("tmpl");
      const record = {
        id,
        slug: String(input.slug ?? id),
        formSchema: input.formSchema as ApprovalFormSchema,
        chainSpec: input.chainSpec as ApprovalChainSpec,
        name: String(input.name),
        status: input.publish ? "published" : "draft",
      };
      approvalTemplates.set(id, record);
      return record;
    }),
    stub("approvals.template.archive", "approvals", "command", "write", "delete", "approvals.template", (input) => {
      const existing = approvalTemplates.get(String(input.id));
      if (existing) existing.status = "archived";
      return existing ?? { id: String(input.id), status: "archived" };
    }),
  ];

  let clockTime = 1_700_000_000_000;
  const starterPacks = createStarterPacks({
    repository,
    leases: options.leases,
    organizationLanguage: async workspace => {
      await options.beforeLanguage?.();
      assert.equal(workspace, "default");
      return options.organizationLanguage ?? "en-US";
    },
    registry: () => registry,
    configuration,
    events,
    setup: () => setup,
    skills: () => skillsPort,
    now: () => ++clockTime,
  });

  registry.register([
    ...departments.capabilities,
    ...orgRoles.capabilities,
    ...starterPacks.capabilities,
    ...externalStubs,
  ]);

  return {
    repository,
    configuration,
    registry,
    publishedEvents,
    setupDoneSteps,
    drives,
    governanceUpdates,
    files,
    grants,
    approvalTemplates,
    orgSkills,
    skillsPort,
  };
}

test("starterPackStep registers organization.starterPack with order 35 and organization scope", () => {
  assert.equal(starterPackStep.id, platformSteps.starterPack);
  assert.equal(starterPackStep.order, 35);
  assert.equal(starterPackStep.scope, "organization");
  assert.deepEqual(starterPackStep.capabilities, [
    starterPackCapabilities.list.id,
    starterPackCapabilities.preview.id,
    starterPackCapabilities.apply.id,
  ]);
});

test("list returns all 16 starter packs and refuses non-administrator callers", async () => {
  const { registry } = await createHarness();
  const listed = await registry.execute(starterPackCapabilities.list.id, {}, ctx("u-owner", "owner")) as { packs: StarterPackSummary[] };
  assert.equal(listed.packs.length, STARTER_PACKS.length);
  assert.equal(listed.packs.length, 16);
  assert.equal(listed.packs[0].id, "blank");
  assert.equal(listed.packs[0].applied, undefined);
  const ids = new Set(listed.packs.map((pack) => pack.id));
  for (const expectedId of [
    "consulting-agency",
    "marketing-brand",
    "logistics-supply",
    "construction-engineering",
    "healthcare-clinic",
    "education-training",
    "simulated-company",
  ] as const) {
    assert.ok(ids.has(expectedId), `missing starter pack ${expectedId}`);
  }

  await assert.rejects(
    () => registry.execute(starterPackCapabilities.list.id, {}, ctx("u-member", "member")),
    (error: unknown) => error instanceof WorkspaceError && error.code === "forbidden",
  );
  await assert.rejects(
    () => registry.execute(starterPackCapabilities.share.id, { packId: "small-team", spaceId: "sample", action: "hide" }, ctx("u-member", "member")),
    (error: unknown) => error instanceof WorkspaceError && error.code === "forbidden",
  );
  await assert.rejects(
    () => registry.execute(starterPackCapabilities.apply.id, { packId: "blank" }, ctx("u-member", "member")),
    (error: unknown) => error instanceof WorkspaceError && error.code === "forbidden",
  );
});

test("preview returns deterministic localized dry-run items without mutating workspace state", async () => {
  const { registry, repository, drives, files } = await createHarness();
  const preview = await registry.execute(
    starterPackCapabilities.preview.id,
    { packId: "finance", components: ["departments", "policiesDrive"], locale: "zh-CN" },
    ctx("u-owner", "owner", "zh-CN"),
  ) as StarterPackPreview;

  assert.equal(preview.packId, "finance");
  assert.deepEqual(preview.components, ["departments", "policiesDrive"]);
  assert.equal(preview.counts.departments, 5);
  assert.equal(preview.counts.orgRoles, 3);
  assert.equal(preview.counts.policiesDrive, 1);
  assert.equal(preview.counts.policyDocs, 3);
  assert.equal(preview.counts.skills, 0);
  assert.equal(preview.counts.approvals, 0);
  assert.equal(preview.counts.samples, 0);
  assert.equal(preview.items.policiesDriveName, "制度与规范");
  assert.ok(preview.items.departments.includes("财务中心"));

  // Preview must not persist anything.
  assert.equal((await repository.departments("default")).length, 0);
  assert.equal(drives.size, 0);
  assert.equal(files.size, 0);
});

test("starter packs use the organization language independently of the caller and honor an explicit choice", async () => {
  const { registry, files } = await createHarness({ organizationLanguage: "zh-CN" });
  const caller = ctx("u-owner", "owner", "en-US");
  const list = await registry.execute(starterPackCapabilities.list.id, {}, caller) as { defaultLocale: string };
  assert.equal(list.defaultLocale, "zh-CN");
  const input = { packId: "finance", components: ["samples"] };
  const preview = await registry.execute(starterPackCapabilities.preview.id, input, caller) as StarterPackPreview;
  const english = await registry.execute(starterPackCapabilities.preview.id, { ...input, locale: "en-US" }, caller) as StarterPackPreview;
  const pack = STARTER_PACKS.find(item => item.id === "finance")!;
  assert.deepEqual(preview.items.samples, pack.samples.map(sample => sample.title["zh-CN"]));
  assert.deepEqual(english.items.samples, pack.samples.map(sample => sample.title.en));
  const applied = await registry.execute(starterPackCapabilities.apply.id, input, caller) as AppliedStarterPack;
  assert.deepEqual(applied.resources.sampleFileIds.map(id => files.get(id)?.name), preview.items.samples);
});

test("an industry's approvals and role limits start in the organization's currency (GLB-039)", async () => {
  const pack = STARTER_PACKS.find(item => item.customApprovals?.some(({ formSchema }) => formSchema.currencyFieldId))!;
  const { registry, approvalTemplates, repository } = await createHarness();
  const caller = ctx("u-owner", "owner", "en-US");
  caller.localization!.defaultCurrency = "SEK";
  const applied = await registry.execute(starterPackCapabilities.apply.id, { packId: pack.id }, caller) as AppliedStarterPack;
  const industry = new Set(pack.customApprovals!.filter(({ formSchema }) => formSchema.currencyFieldId).map(({ slug }) => slug));
  for (const id of applied.resources.approvalTemplateIds) {
    const { slug, formSchema } = approvalTemplates.get(id)!;
    if (!industry.delete(slug)) continue;
    assert.equal(formSchema.defaultCurrency, "SEK", slug);
    assert.equal(formSchema.fields.find(field => field.id === formSchema.currencyFieldId)!.options![0], "SEK", slug);
  }
  assert.equal(industry.size, 0);
  const limits = (await repository.orgRoles("default")).flatMap(({ approvalLimit }) => approvalLimit ?? []);
  assert.ok(limits.length);
  assert.deepEqual([...new Set(limits.map(({ currency }) => currency))], ["SEK"], "A limit in another currency would block the requests it is for.");
});

test("applying blank marks setup step done cleanly without creating extra sample entities", async () => {
  const { registry, repository, setupDoneSteps, publishedEvents, drives, files } = await createHarness();
  const applied = await registry.execute(
    starterPackCapabilities.apply.id,
    { packId: "blank" },
    ctx("u-owner", "owner"),
  ) as AppliedStarterPack;

  assert.equal(applied.packId, "blank");
  assert.equal(applied.status, "applied");
  assert.deepEqual(applied.components, []);
  assert.equal(applied.resources.departmentIds.length, 0);
  assert.equal(applied.resources.policiesDriveId, undefined);
  assert.equal((await repository.departments("default")).length, 0);
  assert.equal(drives.size, 0);
  assert.equal(files.size, 0);
  assert.deepEqual(setupDoneSteps, [platformSteps.starterPack]);
  assert.ok(publishedEvents.some((e) => e.type === starterPackEvents.applied.type));
});

test("API replicas share the starter pack lease and release it for cleanup", async () => {
  const cluster = memoryCluster();
  const owner = ctx("u-owner", "owner");
  const input = { packId: "small-team", components: ["samples"] };
  const second = await createHarness({ leases: sharedLeases(cluster) });
  const first = await createHarness({
    leases: sharedLeases(cluster), repository: second.repository,
    beforeLanguage: async () => {
      await assert.rejects(second.registry.execute(starterPackCapabilities.apply.id, input, owner), { code: "conflict" });
      await assert.rejects(second.registry.execute(starterPackCapabilities.remove.id, { packId: input.packId }, owner), { code: "conflict" });
      assert.equal(second.files.size, 0);
    },
  });
  const applied = await first.registry.execute(starterPackCapabilities.apply.id, input, owner) as AppliedStarterPack;
  const again = await second.registry.execute(starterPackCapabilities.apply.id, input, owner) as AppliedStarterPack;
  assert.equal(applied.resources.sampleFileIds.length, 3);
  assert.deepEqual(again.resources, applied.resources);
  await first.registry.execute(starterPackCapabilities.remove.id, { packId: input.packId }, owner);
  for (const file of first.files.values()) assert.ok(file.trashedAt);
});

test("a stalled API cannot overwrite the cleanup record after losing its lease", async () => {
  let now = 0;
  const cluster = memoryCluster(() => now);
  const owner = ctx("u-owner", "owner");
  const input = { packId: "small-team", components: ["samples"] };
  const active = await createHarness({ leases: sharedLeases(cluster) });
  const stalled = await createHarness({
    leases: sharedLeases(cluster), repository: active.repository,
    beforeLanguage: async () => {
      now += UNREACHABLE_MS + 1;
      await active.registry.execute(starterPackCapabilities.apply.id, input, owner);
    },
  });
  await assert.rejects(stalled.registry.execute(starterPackCapabilities.apply.id, input, owner), { code: "conflict" });
  const applied = await active.repository.starterPack("default", "small-team");
  assert.equal(applied?.resources.sampleFileIds.length, 3);
  assert.equal(stalled.files.size, 0);
  await active.registry.execute(starterPackCapabilities.remove.id, { packId: input.packId }, owner);
  for (const file of active.files.values()) assert.ok(file.trashedAt);
});

test("a lease expiring at the write boundary cannot replace a newer install", async () => {
  let now = 0;
  const cluster = memoryCluster(() => now);
  const owner = ctx("u-owner", "owner");
  const input = { packId: "small-team", components: ["samples"] };
  const active = await createHarness({ leases: sharedLeases(cluster) });
  const stalled = await createHarness({
    leases: sharedLeases(cluster),
    repository: {
      ...active.repository,
      async atomically(change) {
        now += UNREACHABLE_MS + 1;
        await active.registry.execute(starterPackCapabilities.apply.id, { packId: input.packId, components: ["departments"] }, owner);
        return active.repository.atomically(change);
      },
    },
  });
  await assert.rejects(stalled.registry.execute(starterPackCapabilities.apply.id, input, owner), { code: "conflict" });
  const saved = await active.repository.starterPack("default", "small-team");
  assert.ok(saved);
  assert.deepEqual(saved.components, ["departments"]);
  assert.ok(saved.resources.departmentIds.length > 0);
  await active.registry.execute(starterPackCapabilities.remove.id, { packId: input.packId }, owner);
});

test("two tabs installing the same examples share one set of removable files", async () => {
  const { registry, files } = await createHarness({ noModel: true });
  const owner = ctx("u-owner", "owner");
  const input = { packId: "small-team", components: ["samples"] };
  const apply = () => registry.execute(starterPackCapabilities.apply.id, input, owner) as Promise<AppliedStarterPack>;
  const [first, second] = await Promise.all([apply(), apply()]);
  assert.deepEqual(second.resources.sampleFileIds, first.resources.sampleFileIds);
  assert.equal(first.resources.sampleFileIds.length, 3);
  assert.equal(files.size, 3);
  await registry.execute(starterPackCapabilities.remove.id, { packId: input.packId }, owner);
  for (const file of files.values()) assert.ok(file.trashedAt);
});

test("applying finance creates departments, roles, Policies Drive (Z.16), skills, approvals, and samples idempotently", async () => {
  const h = await createHarness();
  const owner = ctx("u-owner", "owner", "en-US");

  const applied = await h.registry.execute(
    starterPackCapabilities.apply.id,
    { packId: "finance", locale: "en-US" },
    owner,
  ) as AppliedStarterPack;

  assert.equal(applied.status, "applied");
  assert.equal(applied.resources.departmentIds.length, 5);
  assert.equal(applied.resources.orgRoleIds.length, 3);
  assert.ok(applied.resources.policiesDriveId, "should create Policies Team Drive");
  assert.equal(applied.resources.policyFileIds.length, 3);
  assert.equal(applied.resources.skillIds.length, 3);
  assert.equal(applied.resources.approvalTemplateIds.length, 3);
  assert.equal(applied.resources.sampleFileIds.length, 3);

  // Verify nested parent-child department hierarchy.
  const depts = await h.repository.departments("default");
  const rootFin = depts.find((d) => d.code === "FIN");
  const fpa = depts.find((d) => d.code === "FPA");
  assert.ok(rootFin && fpa);
  assert.equal(fpa.parentId, rootFin.id);

  // Verify Policies Organization Shared Drive governance (defaultAudience: "members", controlled publishing) & doc viewer grants.
  const policiesDrive = h.drives.get(applied.resources.policiesDriveId!);
  assert.equal(policiesDrive?.name, "Policies");
  assert.equal(h.governanceUpdates.length, 1);
  assert.deepEqual(h.governanceUpdates[0], {
    id: applied.resources.policiesDriveId!,
    expectedVersion: 0,
    governance: {
      defaultAudience: "members",
      defaultAudienceRole: "viewer",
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
  });
  // When Drive governance is registered, per-member drive.drive.member.add fan-out is skipped (creator stays manager).
  assert.deepEqual(policiesDrive?.members, [{ userId: "u-owner", role: "manager" }]);
  for (const policyFileId of applied.resources.policyFileIds) {
    assert.ok(
      h.grants.some((g) => g.id === policyFileId && g.subject.kind === "members" && g.role === "viewer"),
      "each starter policy doc should be readable by all members",
    );
  }

  // Verify published organization skills were added to organization.welcomeSkills.
  const welcomeSkills = await h.configuration.value<string[]>(memberWelcomeSettings.skills, { organization: "default" });
  assert.deepEqual(welcomeSkills, applied.resources.skillIds);

  // Verify sample spreadsheet parsed rows cleanly.
  const sampleSheet = h.files.get(applied.resources.sampleFileIds[0]);
  assert.equal(sampleSheet?.kind, "sheet");
  assert.ok(Array.isArray(sampleSheet?.rows) && sampleSheet.rows.length > 1);

  // Re-applying is strictly idempotent.
  const second = await h.registry.execute(
    starterPackCapabilities.apply.id,
    { packId: "finance", locale: "en-US" },
    owner,
  ) as AppliedStarterPack;
  assert.deepEqual(second.resources, applied.resources);
  assert.equal((await h.repository.departments("default")).length, 5);
  assert.equal(h.drives.size, 1);
});

test("component subsetting creates only chosen components and reuses pre-existing Policies Drive without claiming it", async () => {
  const h = await createHarness({
    existingPoliciesDrive: { id: "existing-policies", name: "Policies" },
  });
  const owner = ctx("u-owner", "owner", "en-US");

  const applied = await h.registry.execute(
    starterPackCapabilities.apply.id,
    { packId: "small-team", components: ["departments", "policiesDrive"], locale: "en-US" },
    owner,
  ) as AppliedStarterPack;

  assert.deepEqual(applied.components, ["departments", "policiesDrive"]);
  assert.equal(applied.resources.departmentIds.length, 4);
  assert.equal(applied.resources.orgRoleIds.length, 2);
  assert.equal(applied.resources.policiesDriveId, undefined, "pre-existing Policies drive must not be claimed by the pack");
  assert.equal(applied.resources.policyFileIds.length, 3);
  assert.equal(applied.resources.skillIds.length, 0);
  assert.equal(applied.resources.approvalTemplateIds.length, 0);
  assert.equal(applied.resources.sampleFileIds.length, 0);
  assert.equal(h.drives.size, 1);

  // Removing trashes starter policy docs but leaves pre-existing Policies drive untouched!
  const removed = await h.registry.execute(
    starterPackCapabilities.remove.id,
    { packId: "small-team" },
    owner,
  ) as AppliedStarterPack;
  assert.equal(removed.status, "removed");
  assert.equal(h.drives.get("existing-policies")?.trashedAt, undefined);
  for (const policyId of applied.resources.policyFileIds) {
    assert.ok(h.files.get(policyId)?.trashedAt !== undefined);
  }
});

test("apply falls back to per-member drive.drive.member.add when drive.drive.governance.update is not registered", async () => {
  const h = await createHarness({ withDriveGovernance: false });
  const owner = ctx("u-owner", "owner", "en-US");

  const applied = await h.registry.execute(
    starterPackCapabilities.apply.id,
    { packId: "small-team", components: ["policiesDrive"], locale: "en-US" },
    owner,
  ) as AppliedStarterPack;

  assert.ok(applied.resources.policiesDriveId);
  assert.equal(h.governanceUpdates.length, 0);
  const policiesDrive = h.drives.get(applied.resources.policiesDriveId!);
  assert.ok(policiesDrive?.members.some((m) => m.userId === "u-admin" && m.role === "manager"));
  assert.ok(policiesDrive?.members.some((m) => m.userId === "u-member" && m.role === "viewer"));
  assert.ok(policiesDrive?.members.some((m) => m.userId === "u-eng" && m.role === "viewer"));
});

test("apply reuses existing Organization Library, 公司制度, and 组织共享盘 drives without duplicating or claiming ownership", async () => {
  for (const existingName of ["公司制度", "Organization Library", "组织共享盘"]) {
    const h = await createHarness({
      existingPoliciesDrive: { id: "existing-org-drive", name: existingName },
    });
    const owner = ctx("u-owner", "owner", "en-US");

    const applied = await h.registry.execute(
      starterPackCapabilities.apply.id,
      { packId: "small-team", components: ["policiesDrive"], locale: "en-US" },
      owner,
    ) as AppliedStarterPack;

    assert.equal(applied.resources.policiesDriveId, undefined, `${existingName} should be reused without claiming ownership`);
    assert.equal(h.drives.size, 1, `${existingName} should not cause a duplicate drive`);
    assert.equal(h.governanceUpdates.length, 0, `${existingName} governance should not be overwritten on reuse`);
    assert.equal(applied.resources.policyFileIds.length, 3);
  }
});

test("simulated-company (M.9) applies and removes 100% deterministically with NO AI model configured (BP70)", async () => {
  const h = await createHarness({ noModel: true });
  const owner = ctx("u-owner", "owner", "zh-CN");

  const applied = await h.registry.execute(
    starterPackCapabilities.apply.id,
    { packId: "simulated-company", locale: "zh-CN" },
    owner,
  ) as AppliedStarterPack;

  assert.equal(applied.packId, "simulated-company");
  assert.equal(applied.status, "applied");
  assert.equal(applied.resources.departmentIds.length, 4);
  assert.equal(applied.resources.orgRoleIds.length, 4);
  assert.ok(applied.resources.policiesDriveId);
  assert.equal(h.drives.get(applied.resources.policiesDriveId!)?.name, "制度与规范");
  assert.equal(applied.resources.policyFileIds.length, 3);
  assert.equal(applied.resources.skillIds.length, 3, "SKILLS port fallback seeds org skills even with no model");
  assert.equal(applied.resources.approvalTemplateIds.length, 2);
  assert.equal(applied.resources.sampleFileIds.length, 3);

  const [memo, forecast, review] = applied.resources.sampleFileIds.map(id => h.files.get(id)!);
  assert.match(memo.text!, /13,750 美元/);
  assert.equal(forecast.rows![2][7], "=F3-G3");
  assert.equal(forecast.rows![10][7], "=SUM(H3:H10)");
  assert.equal(review.slides?.length, 6);
  assert.ok(review.slides?.every(slide => /[一-龥]/.test(slide.notes)));
  assert.match(review.slides![4].body, /16,500 美元/);

  // Skills were seeded in zh-CN and added to welcomeSkills.
  assert.equal(h.orgSkills.size, 3);
  const welcomeSkills = await h.configuration.value<string[]>(memberWelcomeSettings.skills, { organization: "default" });
  assert.equal(welcomeSkills?.length, 3);

  // Removal works cleanly with no AI model too.
  const removed = await h.registry.execute(
    starterPackCapabilities.remove.id,
    { packId: "simulated-company" },
    owner,
  ) as AppliedStarterPack;
  assert.equal(removed.status, "removed");
  assert.equal(h.orgSkills.size, 0);
  const remainingWelcome = await h.configuration.value<string[]>(memberWelcomeSettings.skills, { organization: "default" });
  assert.deepEqual(remainingWelcome, []);
});

test("industry sheets, memos and presentations use one language and a shared decision model", async () => {
  for (const { tag: locale } of interfaceLanguages) {
    const language = await loadStarterPackLanguage(locale);
    const h = await createHarness({ noModel: true });
    const owner = ctx("u-owner", "owner", locale);
    for (const pack of STARTER_PACKS) {
      if (!pack.review) continue;
      const { resources } = await h.registry.execute(
        starterPackCapabilities.apply.id, { packId: pack.id, components: ["samples"], locale }, owner,
      ) as AppliedStarterPack;
      assert.equal(resources.sampleFileIds.length, 3, pack.id);
      const [sheet, memo, deck] = resources.sampleFileIds.map(id => h.files.get(id)!);
      const rows = sheet.rows!;
      assert.equal(rows[2].length, 8, pack.id);
      assert.equal(rows[7][4], "=SUM(E3:E7)");
      assert.equal(rows[7][6], "=SUM(G3:G7)");
      assert.notEqual(rows[2][2], rows[2][5]);
      assert.ok(memo.text?.includes(language.text(pack.review.decision)));
      assert.equal(deck.slides?.length, 6);
      assert.equal(deck.slides![0].body, language.text(pack.review.question));
      assert.ok(deck.slides![2].body.includes(language.number(pack.review.after)));
      assert.equal(deck.slides![5].body, language.text(pack.review.check));
    }
  }
});

test("localized pack previews match created resources and reopening in another language preserves them", async () => {
  const pack = STARTER_PACKS.find(item => item.id === "healthcare-clinic")!;
  const owner = ctx("u-owner", "owner", "en-US");
  for (const { tag } of interfaceLanguages) {
    if (tag === "en-US" || tag === "zh-CN") continue;
    const h = await createHarness({ organizationLanguage: tag, noModel: true });
    const { text } = await loadStarterPackLanguage(tag);
    const list = await h.registry.execute(starterPackCapabilities.list.id, {}, owner) as {
      defaultLocale: string; packs: { id: string; name: Record<string, string> }[];
    };
    assert.equal(list.defaultLocale, tag);
    const name = list.packs.find(item => item.id === pack.id)!.name;
    assert.equal(name[tag], text(pack.name));
    assert.equal(name.en, pack.name.en);
    assert.equal(name["zh-CN"], pack.name["zh-CN"]);
    const input = { packId: pack.id };
    const preview = await h.registry.execute(starterPackCapabilities.preview.id, input, owner) as StarterPackPreview;
    const { resources } = await h.registry.execute(starterPackCapabilities.apply.id, input, owner) as AppliedStarterPack;
    assert.deepEqual(resources.policyFileIds.map(id => h.files.get(id)?.name), preview.items.policyDocs);
    assert.deepEqual(resources.policyFileIds.map(id => h.files.get(id)?.text), pack.policiesDrive!.documents.map(doc => text(doc.body)));
    assert.deepEqual(resources.skillIds.map(id => h.orgSkills.get(id)?.name), preview.items.skills);
    assert.deepEqual(resources.approvalTemplateIds.map(id => h.approvalTemplates.get(id)?.name), preview.items.approvals);
    assert.deepEqual(resources.sampleFileIds.map(id => h.files.get(id)?.name), preview.items.samples);
    const supplied = [...h.approvalTemplates.values()].find(item => item.slug === "medical-supply-requisition")!;
    const urgency = supplied.formSchema.fields.find(field => field.id === "urgency")!;
    assert.ok(urgency.options?.includes("Emergency"));
    assert.notEqual(urgency.label, "Urgency");
    const saved = structuredClone([h.files, h.orgSkills, h.approvalTemplates]);
    const reopened = await h.registry.execute(starterPackCapabilities.apply.id, { ...input, locale: "en-US" }, owner) as AppliedStarterPack;
    assert.deepEqual(reopened.resources, resources);
    assert.deepEqual([h.files, h.orgSkills, h.approvalTemplates], saved);
  }
});

test("an existing same-name sample stays outside the pack and survives removal", async () => {
  const h = await createHarness({ noModel: true });
  const owner = ctx("u-owner", "owner", "en-US");
  const pack = STARTER_PACKS.find(item => item.id === "finance")!;
  const sample = pack.samples.find(item => item.kind === "sheet")!;
  h.files.set("own", { id: "own", kind: "sheet", name: sample.title.en, parentId: null });
  const { resources } = await h.registry.execute(
    starterPackCapabilities.apply.id, { packId: pack.id, components: ["samples"] }, owner,
  ) as AppliedStarterPack;
  assert.equal(resources.sampleFileIds.length, 2);
  assert.ok(!resources.sampleFileIds.includes("own"));
  await h.registry.execute(starterPackCapabilities.remove.id, { packId: pack.id }, owner);
  assert.equal(h.files.get("own")!.trashedAt, undefined);
});

test("restarting a pack creates new departments and approvals without changing the archive", async () => {
  const h = await createHarness({ noModel: true });
  const owner = ctx("u-owner", "owner");
  const packId = "simulated-company";
  const apply = (locale: string) => h.registry.execute(starterPackCapabilities.apply.id, { packId, locale }, owner) as Promise<AppliedStarterPack>;
  const first = await apply("en-US");
  for (const locale of ["zh-CN", "en-US"]) {
    await h.registry.execute(starterPackCapabilities.remove.id, { packId }, owner);
    const { resources } = await apply(locale);
    assert.equal(resources.departmentIds.length, 4);
    assert.equal(resources.approvalTemplateIds.length, 2);
    assert.equal(resources.sampleFileIds.length, 3);
    assert.deepEqual((await apply(locale)).resources, resources);
    const all = await h.repository.departments(owner.workspace, { includeArchived: true });
    assert.equal(all.filter(dept => dept.state === "active").length, 4);
    for (const id of first.resources.departmentIds) assert.equal(all.find(dept => dept.id === id)?.state, "archived");
    for (const id of first.resources.approvalTemplateIds) assert.equal(h.approvalTemplates.get(id)?.status, "archived");
    for (const id of resources.approvalTemplateIds) assert.equal(h.approvalTemplates.get(id)?.status, "published");
  }
});

test("remove cleans tracked pack resources while preserving user-created files, non-empty departments, and held roles", async () => {
  const h = await createHarness();
  const owner = ctx("u-owner", "owner", "en-US");

  const applied = await h.registry.execute(
    starterPackCapabilities.apply.id,
    { packId: "finance", locale: "en-US" },
    owner,
  ) as AppliedStarterPack;

  // Add a real user-created file inside the pack's Policies Drive.
  const userPolicyFile = {
    id: "user-real-policy",
    kind: "doc",
    name: "Board Approved Governance Policy",
    parentId: applied.resources.policiesDriveId!,
  };
  h.files.set(userPolicyFile.id, userPolicyFile);

  // Assign a real member to the FPA sub-department and give them one org role.
  const depts = await h.repository.departments("default");
  const fpa = depts.find((d) => d.code === "FPA")!;
  await h.repository.setMemberDepartments("default", "u-member", fpa.id, [], 500);
  const heldRoleId = applied.resources.orgRoleIds[0];
  await h.repository.putOrgRoleHolder({
    id: "holder-1",
    workspaceId: "default",
    roleId: heldRoleId,
    departmentId: fpa.id,
    userId: "u-member",
    scope: "department_and_below",
    createdAt: 500,
    createdBy: "u-owner",
    updatedAt: 500,
  });

  const removed = await h.registry.execute(
    starterPackCapabilities.remove.id,
    { packId: "finance" },
    owner,
  ) as AppliedStarterPack;

  assert.equal(removed.status, "removed");
  assert.ok(removed.removedAt !== undefined);
  assert.ok(h.publishedEvents.some((e) => e.type === starterPackEvents.removed.type));

  // Pack-owned samples, starter policies, skills, and approval templates were cleaned up.
  for (const id of applied.resources.sampleFileIds) assert.ok(h.files.get(id)?.trashedAt !== undefined);
  for (const id of applied.resources.policyFileIds) assert.ok(h.files.get(id)?.trashedAt !== undefined);
  assert.equal(h.orgSkills.size, 0);
  for (const id of applied.resources.approvalTemplateIds) assert.equal(h.approvalTemplates.get(id)?.status, "archived");

  // User-created policy file AND Policies Drive containing it were preserved!
  assert.equal(h.files.get(userPolicyFile.id)?.trashedAt, undefined);
  assert.equal(h.drives.get(applied.resources.policiesDriveId!)?.trashedAt, undefined);

  // Non-empty FPA department (and its parent FIN) stay active, while empty sibling departments were archived!
  const afterDepts = await h.repository.departments("default", { includeArchived: true });
  const byCode = new Map(afterDepts.map((d) => [d.code, d.state]));
  assert.equal(byCode.get("FPA"), "active");
  assert.equal(byCode.get("FIN"), "active");
  assert.equal(byCode.get("ACCT"), "archived");
  assert.equal(byCode.get("TRES"), "archived");
  assert.equal(byCode.get("IAUD"), "archived");

  // Role with a real holder was preserved; unused roles were deleted.
  const remainingRoles = await h.repository.orgRoles("default");
  assert.deepEqual(remainingRoles.map((r) => r.id), [heldRoleId]);

  // Repeating remove is idempotent.
  const repeat = await h.registry.execute(starterPackCapabilities.remove.id, { packId: "finance" }, owner) as AppliedStarterPack;
  assert.equal(repeat.status, "removed");
});

test("parseStarterSheetRows parses headers and numeric cells cleanly", () => {
  const rows = parseStarterSheetRows("Account,Seats,Price\n\"Acme, Inc\",250,55.5\nGlobex,100,40");
  assert.deepEqual(rows, [
    ["Account", "Seats", "Price"],
    ["Acme, Inc", 250, 55.5],
    ["Globex", 100, 40],
  ]);
});

test("all 6 new enterprise industry packs preview, apply deterministically without a model (BP70), and remove cleanly", async () => {
  const newIndustryIds = [
    "consulting-agency",
    "marketing-brand",
    "logistics-supply",
    "construction-engineering",
    "healthcare-clinic",
    "education-training",
  ] as const;

  for (let index = 0; index < newIndustryIds.length; index++) {
    const packId = newIndustryIds[index];
    const locale = index % 2 === 0 ? "en-US" : "zh-CN";
    const h = await createHarness({ noModel: true });
    const owner = ctx("u-owner", "owner", locale);

    const preview = await h.registry.execute(
      starterPackCapabilities.preview.id,
      { packId, locale },
      owner,
    ) as StarterPackPreview;
    assert.equal(preview.packId, packId);
    assert.ok(preview.counts.departments >= 4, `${packId}: expected >= 4 departments`);
    assert.ok(preview.counts.orgRoles >= 2, `${packId}: expected >= 2 roles`);
    assert.equal(preview.counts.policiesDrive, 1);
    assert.equal(preview.counts.policyDocs, 3);
    assert.ok(preview.counts.skills >= 2);
    assert.ok(preview.counts.approvals >= 3);
    assert.equal(preview.counts.samples, 3);

    // Preview does not mutate state.
    assert.equal((await h.repository.departments("default")).length, 0);
    assert.equal(h.drives.size, 0);
    assert.equal(h.files.size, 0);

    // Apply with zero AI models configured.
    const applied = await h.registry.execute(
      starterPackCapabilities.apply.id,
      { packId, locale },
      owner,
    ) as AppliedStarterPack;
    assert.equal(applied.packId, packId);
    assert.equal(applied.status, "applied");
    assert.equal(applied.resources.departmentIds.length, preview.counts.departments);
    assert.equal(applied.resources.orgRoleIds.length, preview.counts.orgRoles);
    assert.ok(applied.resources.policiesDriveId, `${packId}: expected governed Policies Drive`);
    assert.equal(applied.resources.policyFileIds.length, preview.counts.policyDocs);
    assert.equal(applied.resources.skillIds.length, preview.counts.skills);
    assert.equal(applied.resources.approvalTemplateIds.length, preview.counts.approvals);
    assert.equal(applied.resources.sampleFileIds.length, preview.counts.samples);

    // Verify structured sample sheet has real parsed rows and sample doc has non-empty text.
    const createdSamples = applied.resources.sampleFileIds.map((id) => h.files.get(id)!);
    const sheetSample = createdSamples.find((entry) => entry.kind === "sheet");
    const docSample = createdSamples.find((entry) => entry.kind === "doc");
    assert.ok(sheetSample && Array.isArray(sheetSample.rows) && sheetSample.rows.length >= 5, `${packId}: sheet sample should have header + 4 rows`);
    assert.ok(docSample && typeof docSample.text === "string" && docSample.text.length > 60, `${packId}: doc sample should have template content`);

    // Re-applying is strictly idempotent.
    const reapplied = await h.registry.execute(
      starterPackCapabilities.apply.id,
      { packId, locale },
      owner,
    ) as AppliedStarterPack;
    assert.deepEqual(reapplied.resources, applied.resources);

    // 1-click removal cleans up every tracked resource cleanly.
    const removed = await h.registry.execute(
      starterPackCapabilities.remove.id,
      { packId },
      owner,
    ) as AppliedStarterPack;
    assert.equal(removed.status, "removed");
    assert.ok(h.drives.get(applied.resources.policiesDriveId!)?.trashedAt !== undefined);
    for (const fileId of [...applied.resources.policyFileIds, ...applied.resources.sampleFileIds]) {
      assert.ok(h.files.get(fileId)?.trashedAt !== undefined);
    }
    assert.equal(h.orgSkills.size, 0);
    for (const tmplId of applied.resources.approvalTemplateIds) {
      assert.equal(h.approvalTemplates.get(tmplId)?.status, "archived");
    }
    assert.equal((await h.repository.departments("default", { includeArchived: false })).length, 0);
    assert.equal((await h.repository.orgRoles("default")).length, 0);
  }
});

test("memberIntroduction filters welcome skills by department targeting while keeping unmapped skills global", async () => {
  const h = await createHarness();
  const owner = ctx("u-owner", "owner");

  // Create Finance -> FP&A and Engineering departments.
  const fin = await h.registry.execute("organization.department.create", { name: "Finance", code: "FIN" }, owner) as { id: string };
  const fpa = await h.registry.execute("organization.department.create", { name: "FP&A", parentId: fin.id, code: "FPA" }, owner) as { id: string };
  const eng = await h.registry.execute("organization.department.create", { name: "Engineering", code: "ENG" }, owner) as { id: string };

  // Assign u-member to FP&A (child of Finance) and u-eng to Engineering.
  await h.repository.setMemberDepartments("default", "u-member", fpa.id, [], 200);
  await h.repository.setMemberDepartments("default", "u-eng", eng.id, [], 200);

  // Seed 3 published org skills: general, finance-only, engineering-only.
  h.orgSkills.set("sk-general", { id: "sk-general", name: "Company Digest", description: "For everyone", instructions: "Summarize.", updatedAt: 1 });
  h.orgSkills.set("sk-finance", { id: "sk-finance", name: "Expense Pre-Review", description: "For Finance", instructions: "Check T&E.", updatedAt: 1 });
  h.orgSkills.set("sk-eng", { id: "sk-eng", name: "RFC Reviewer", description: "For Engineering", instructions: "Review RFC.", updatedAt: 1 });

  await h.configuration.change(
    memberWelcomeSettings.line,
    "organization",
    { organization: "default" },
    { value: "Welcome aboard!", expectedVersion: 0, actor: "u-owner" },
  );
  await h.configuration.change(
    memberWelcomeSettings.skills,
    "organization",
    { organization: "default" },
    { value: ["sk-general", "sk-finance", "sk-eng"], expectedVersion: 0, actor: "u-owner" },
  );
  await h.configuration.change(
    skillWelcomeDepartmentSetting,
    "organization",
    { organization: "default" },
    {
      value: JSON.stringify({ "sk-finance": [fin.id], "sk-eng": [eng.id] }),
      expectedVersion: 0,
      actor: "u-owner",
    },
  );

  const introduce = memberIntroduction(h.configuration, h.registry, () => h.skillsPort, h.repository);

  // Member in FP&A (descendant of Finance) sees General + Finance, NOT Engineering.
  const financeView = await introduce(ctx("u-member", "member"));
  assert.equal(financeView.line, "Welcome aboard!");
  assert.deepEqual(financeView.skills.map((s) => s.id), ["sk-general", "sk-finance"]);

  // Member in Engineering sees General + Engineering, NOT Finance.
  const engView = await introduce(ctx("u-eng", "member"));
  assert.deepEqual(engView.skills.map((s) => s.id), ["sk-general", "sk-eng"]);

  // Org admin sees all welcome skills regardless of department.
  const adminView = await introduce(ctx("u-owner", "owner"));
  assert.deepEqual(adminView.skills.map((s) => s.id), ["sk-general", "sk-finance", "sk-eng"]);
});

test("an English organization previews and creates English content for a Chinese-speaking administrator", async () => {
  const h = await createHarness({ organizationLanguage: "en-US" });
  const owner = ctx("u-owner", "owner", "zh-CN");
  const input = { packId: "simulated-company" };
  const preview = await h.registry.execute(starterPackCapabilities.preview.id, input, owner) as StarterPackPreview;
  assert.ok(preview.items.samples.includes("Q4 renewal forecast"));
  assert.ok(preview.items.departments.includes("Sales"));
  const applied = await h.registry.execute(starterPackCapabilities.apply.id, input, owner) as AppliedStarterPack;
  assert.ok(applied.resources.sampleFileIds.some(id => h.files.get(id)?.name === "Q4 renewal forecast"));
  assert.ok((await h.repository.departments(owner.workspace)).some(d => d.name === "Sales"));
});

test("Chinese starter packs publish translated forms with the original branch values", async () => {
  const h = await createHarness();
  const owner = ctx("u-owner", "owner", "zh-CN");
  const input = { packId: "healthcare-clinic", components: ["approvals"], locale: "zh-CN" };
  const preview = await h.registry.execute(starterPackCapabilities.preview.id, input, owner) as StarterPackPreview;
  assert.ok(preview.items.approvals.includes("请假申请"));
  await h.registry.execute(starterPackCapabilities.apply.id, input, owner);
  const templates = [...h.approvalTemplates.values()];
  const leave = templates.find(item => item.slug === "leave-request")!;
  assert.equal(leave.formSchema.fields[0].label, "请假类型");
  assert.equal(leave.chainSpec.nodes[0].label, "直属主管审批");
  const supplies = templates.find(item => item.slug === "medical-supply-requisition")!;
  const urgency = supplies.formSchema.fields.find(field => field.id === "urgency")!;
  assert.equal(urgency.label, "紧急程度");
  assert.ok(urgency.options?.includes("Emergency"));
});

test("unavailable team provisioning refuses the entire request before any starter data is written", async () => {
  const { registry, repository, drives, files, setupDoneSteps } = await createHarness();
  const context = ctx("u-owner", "owner");
  const before = await repository.members(context.workspace);
  const result = await registry.execute(starterPackCapabilities.list.id, {}, context) as { canStartTeam: boolean };
  assert.equal(result.canStartTeam, false);
  await assert.rejects(
    () => registry.execute(starterPackCapabilities.apply.id, { packId: "manufacturing", withTeam: true }, context),
    (error: unknown) => error instanceof WorkspaceError && error.code === "forbidden",
  );
  assert.deepEqual(await repository.members(context.workspace), before);
  assert.equal((await repository.departments(context.workspace)).length, 0);
  assert.equal((await repository.starterPacks(context.workspace)).length, 0);
  assert.equal(drives.size, 0);
  assert.equal(files.size, 0);
  assert.equal(setupDoneSteps.length, 0);
});
