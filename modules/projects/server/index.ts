import { workspacePage } from "@open-workspace/server-core/address";
import { LOCALIZATION, moduleMessages } from "@open-workspace/server-core/localization";
import { type PinnedAnchor } from "@open-workspace/core/anchors";
import type { Availability } from "@open-workspace/core/capability";
import { translateSettings, type ConfigScope } from "@open-workspace/core/configuration";
import type { ExecutionContext } from "@open-workspace/core/context";
import { PROJECT_EVENTS, PROJECT_RESOURCE_TYPE } from "@open-workspace/core/projects";
import { ADMIN_PRIVILEGES } from "@open-workspace/server-core/admin-roles";
import { AUTHORIZATION } from "@open-workspace/server-core/authorization";
import { CAPABILITIES } from "@open-workspace/server-core/capabilities";
import { CONFIGURATION, placesOf } from "@open-workspace/server-core/config/service";
import type { ServerConfigDefinition } from "@open-workspace/server-core/config/values";
import { PROJECT_IDENTITY_PORT, PROJECT_INITIATION_POLICY_PORT } from "@open-workspace/server-core/projects";
import { FILE_LABELS } from "@open-workspace/server-core/data-sync";
import { DOCUMENTS } from "@open-workspace/server-core/documents";
import { BLOB_STORAGE } from "@open-workspace/server-core/storage";
import { PROJECT_MATERIALS } from "./material-repository.ts";
import { projectCommunication } from "./communication.ts";
import { projectMaterials } from "./materials.ts";
import { EVENTS } from "@open-workspace/server-core/events";
import { BITEMPORAL_KNOWLEDGE_PORT, PASSAGE_SOURCES } from "@open-workspace/server-core/knowledge";
import { MEMBERSHIPS } from "@open-workspace/server-core/memberships";
import { MODELS, translateFeatures } from "@open-workspace/server-core/models";
import { PLATFORM_API, type ServerModule } from "@open-workspace/server-core/module";
import { TASKS } from "@open-workspace/server-core/tasks";
import { NOTIFICATIONS } from "@open-workspace/server-core/notifications";
import { RETENTION_PORT } from "@open-workspace/server-core/retention";
import { SERVER_SKILLS } from "@open-workspace/server-core/server-skills";
import { PROJECT_AI_FEATURE, PROJECT_BRIEF_USE } from "./project-model.ts";
import { PROJECT_RECORDS_REPOSITORY } from "./repository.ts";
import { PROJECT_GOVERNANCE_REPOSITORY, memoryProjectGovernanceRepository } from "./governance-repository.ts";
import { adminPrivilegeIds } from "@open-workspace/core/admin-privileges";
import {
  PROJECT_POLICIES_REPOSITORY,
  memoryProjectPoliciesRepository,
  POLICY_RESOURCE,
  POLICY_UPDATED_ATTENTION_KIND,
} from "./policy-repository.ts";
import { createPoliciesService, POLICY_DRAFT_PRIVILEGE, POLICY_EVENTS } from "./policy-service.ts";
import { createPolicyCapabilities, policyEvents } from "./policy-capabilities.ts";
import { registerPolicyRoutes } from "./policy-routes.ts";
import { PROJECTS_REPOSITORY, memoryProjectsRepository } from "./project-repository.ts";
import { createProjectsService } from "./project-service.ts";
import english from "./messages.ts";
import chinese from "./messages.zh-CN.ts";
import settingsTranslations from "./settings.translations.ts";
import featuresTranslations from "./features.translations.ts";
import { createGoalAdvisorService } from "./project-advisor-service.ts";
import { createGoalWatchService } from "./project-watch-service.ts";
import { createGoalReportService } from "./report-service.ts";
import { createGoalPassageSource } from "./project-knowledge.ts";
import { createProjectCapabilities, projectEvents } from "./project-capabilities.ts";
import { registerGoalRoutes } from "./project-routes.ts";

const messages = moduleMessages(english, { "zh-CN": chinese }, locale => import(`./locales/${locale}.ts`));

const memberAvailability = async (context: ExecutionContext): Promise<Availability> => {
  if (context.role === "guest") {
    return { state: "unsupported", reason: (await messages(context))("projects.availability.guest") };
  }
  if (context.actor.kind === "service") {
    return { state: "unsupported", reason: (await messages(context))("projects.availability.service") };
  }
  return { state: "ready" };
};

const projectSettings: ServerConfigDefinition[] = [
  {
    key: "projects.managerVisibility",
    scopes: ["organization"] as ConfigScope[],
    version: 1,
    effect: "live",
    type: "boolean",
    default: true,
    narrows: true,
    label: "Managers view team projects (read-only)",
    description: "Whether org-chart managers (direct and indirect via managerId) may inspect their team's projects in read-only mode. Underlying Drive files, snapshots, and approvals always enforce live caller permissions.",
  },
];

export const projects: ServerModule = {
  manifest: {
    id: "projects",
    version: "0.1.0",
    platform: PLATFORM_API,
    widgets: [{
      id: "projects.progress", label: "Projects", sizes: ["icon", "small", "medium", "xlarge"], first: "small",
      description: "How far your projects are, where each stands, and the next three months of their milestones.",
    }],
    requires: [PROJECT_RECORDS_REPOSITORY, EVENTS, PROJECT_MATERIALS, BLOB_STORAGE],
    provides: [
      PROJECT_IDENTITY_PORT,
    ],
    optional: [
      LOCALIZATION,
      CONFIGURATION,
      PROJECT_GOVERNANCE_REPOSITORY,
      PROJECT_POLICIES_REPOSITORY,
      PROJECTS_REPOSITORY,
      AUTHORIZATION,
      NOTIFICATIONS,
      TASKS,
      MEMBERSHIPS,
      PASSAGE_SOURCES,
      CAPABILITIES,
      SERVER_SKILLS,
      { ...MODELS, lookup: "on-use" },
      { ...BITEMPORAL_KNOWLEDGE_PORT, lookup: "on-use" },
      { ...RETENTION_PORT, lookup: "on-use" },
      { ...PROJECT_INITIATION_POLICY_PORT, lookup: "on-use" },
      { ...ADMIN_PRIVILEGES, lookup: "on-use" },
      { ...DOCUMENTS, lookup: "on-use" },
      { ...FILE_LABELS, lookup: "on-use" },
    ],
    models: [
      {
        id: PROJECT_BRIEF_USE,
        label: "Project summaries and reports",
        kind: "chat",
        description: "Summarize progress and draft project reports using only sources the reader can access.",
        sends: ["documents", "messages", "files"],
        priority: "interactive",
      },
    ],
    aiFeatures: translateFeatures(
      [
        {
          id: PROJECT_AI_FEATURE,
          name: "Project summaries and reports",
          description: "Summarize progress and draft project reports using only sources the reader can access.",
          uses: [PROJECT_BRIEF_USE],
          runs: "asked",
          proposed: true,
        },
      ],
      featuresTranslations,
    ),
    configuration: translateSettings(projectSettings, settingsTranslations),
    privileges: [
      {
        id: POLICY_DRAFT_PRIVILEGE,
        name: "Department policy drafts",
        description: "Prepares the assignee's own drafts for selected departments without publishing them or reading private drafts.",
        acts: ["create", "edit"],
        resourceKinds: [POLICY_RESOURCE],
        departmentScopable: true,
      },
      {
        id: adminPrivilegeIds.adminProjectsManage,
        name: "Projects configuration",
        description: "Manages project settings and workspace policies.",
        acts: ["read", "create", "edit", "delete", "set_policy", "revoke"],
        resourceKinds: [PROJECT_RESOURCE_TYPE, POLICY_RESOURCE],
        settingPrefixes: ["projects."],
        departmentScopable: false,
      },
    ],
    events: [
      ...policyEvents,
      ...projectEvents,
    ],
    knowledge: {
      types: [
        {
          id: "projects.Project",
          description: "A first-class Project grouping OA/file approvals, bound workspace artifacts, advisor findings, watches, and executive reports.",
          kindOf: "Project",
        },
        {
          id: "projects.Approval",
          description: "An OA workflow approval request or Drive file approval linked to a Project.",
        },
      ],
      relations: [
        {
          id: "projects.discussedIn",
          description: "A task was explicitly associated with a Calendar event or an immediate meeting.",
          from: ["Todo"],
          to: ["Event", "Meeting"],
        },
        {
          id: "projects.governs",
          description: "A Project governs a linked task, event, document, meeting, conversation or approval.",
          from: ["projects.Project"],
        },
        {
          id: "projects.producedReport",
          description: "A Project produced an executive Briefing Site, Smart Doc, Document, or Slide deck.",
          from: ["projects.Project"],
          to: ["Site", "Document"],
        },
      ],
      facts: [
        {
          event: POLICY_EVENTS.policyApproved,
          source: { resource: POLICY_RESOURCE, id: "policyId" },
          relations: [
            { type: "supersedes", from: { type: "Policy", resource: POLICY_RESOURCE, id: "policyId" }, to: { type: "Policy", resource: POLICY_RESOURCE, id: "supersedesPolicyId" } },
          ],
        },
        {
          event: PROJECT_EVENTS.goalCreated,
          source: { resource: PROJECT_RESOURCE_TYPE, id: "id" },
          relations: [
            { type: "owns", from: { actor: true }, to: { type: "projects.Project", resource: PROJECT_RESOURCE_TYPE, id: "id" } },
          ],
        },
        {
          event: PROJECT_EVENTS.taskDiscussed,
          source: { resource: PROJECT_RESOURCE_TYPE, id: "projectId" },
          when: { field: "resourceType", in: ["calendar.event"] },
          relations: [
            { type: "projects.discussedIn", from: { type: "Todo", resource: "todos.item", id: "taskId" }, to: { type: "Event", resource: "calendar.event", id: "resourceId" } },
          ],
        },
        {
          event: PROJECT_EVENTS.taskDiscussed,
          source: { resource: PROJECT_RESOURCE_TYPE, id: "projectId" },
          when: { field: "resourceType", in: ["meet.meeting"] },
          relations: [
            { type: "projects.discussedIn", from: { type: "Todo", resource: "todos.item", id: "taskId" }, to: { type: "Meeting", resource: "meet.meeting", id: "resourceId" } },
          ],
        },
        {
          event: PROJECT_EVENTS.resourceBound,
          source: { resource: PROJECT_RESOURCE_TYPE, id: "projectId" },
          when: { field: "resourceType", in: ["drive.file"] },
          relations: [
            { type: "projects.governs", from: { type: "projects.Project", resource: PROJECT_RESOURCE_TYPE, id: "projectId" }, to: { type: "Document", resource: "drive.file", id: "resourceId" } },
          ],
        },
        {
          event: PROJECT_EVENTS.resourceBound,
          source: { resource: PROJECT_RESOURCE_TYPE, id: "projectId" },
          when: { field: "resourceType", in: ["meet.meeting"] },
          relations: [
            { type: "projects.governs", from: { type: "projects.Project", resource: PROJECT_RESOURCE_TYPE, id: "projectId" }, to: { type: "Meeting", resource: "meet.meeting", id: "resourceId" } },
          ],
        },
        {
          event: PROJECT_EVENTS.resourceBound,
          source: { resource: PROJECT_RESOURCE_TYPE, id: "projectId" },
          when: { field: "resourceType", in: ["chat.conversation"] },
          relations: [
            { type: "projects.governs", from: { type: "projects.Project", resource: PROJECT_RESOURCE_TYPE, id: "projectId" }, to: { type: "Conversation", resource: "chat.conversation", id: "resourceId" } },
          ],
        },
        {
          event: PROJECT_EVENTS.resourceBound,
          source: { resource: PROJECT_RESOURCE_TYPE, id: "projectId" },
          when: { field: "resourceType", in: ["todos.item"] },
          relations: [
            { type: "projects.governs", from: { type: "projects.Project", resource: PROJECT_RESOURCE_TYPE, id: "projectId" }, to: { type: "Todo", resource: "todos.item", id: "resourceId" } },
          ],
        },
        {
          event: PROJECT_EVENTS.resourceBound,
          source: { resource: PROJECT_RESOURCE_TYPE, id: "projectId" },
          when: { field: "resourceType", in: ["calendar.event"] },
          relations: [
            { type: "projects.governs", from: { type: "projects.Project", resource: PROJECT_RESOURCE_TYPE, id: "projectId" }, to: { type: "Event", resource: "calendar.event", id: "resourceId" } },
          ],
        },
        {
          event: PROJECT_EVENTS.resourceBound,
          source: { resource: PROJECT_RESOURCE_TYPE, id: "projectId" },
          when: { field: "resourceType", in: ["approvals.request"] },
          relations: [
            { type: "projects.governs", from: { type: "projects.Project", resource: PROJECT_RESOURCE_TYPE, id: "projectId" }, to: { type: "projects.Approval", resource: "approvals.request", id: "resourceId" } },
          ],
        },
        {
          event: PROJECT_EVENTS.reportGenerated,
          source: { resource: PROJECT_RESOURCE_TYPE, id: "projectId" },
          when: { field: "resourceType", in: ["sites.site"] },
          relations: [
            { type: "projects.producedReport", from: { type: "projects.Project", resource: PROJECT_RESOURCE_TYPE, id: "projectId" }, to: { type: "Site", resource: "sites.site", id: "resourceId" } },
          ],
        },
        {
          event: PROJECT_EVENTS.reportGenerated,
          source: { resource: PROJECT_RESOURCE_TYPE, id: "projectId" },
          when: { field: "resourceType", in: ["drive.file"] },
          relations: [
            { type: "projects.producedReport", from: { type: "projects.Project", resource: PROJECT_RESOURCE_TYPE, id: "projectId" }, to: { type: "Document", resource: "drive.file", id: "resourceId" } },
          ],
        },
      ],
    },
    resourceRoles: [
      {
        resourceKind: POLICY_RESOURCE,
        label: "Workspace policy in force",
        roles: [
          { role: "viewer", coreRole: "viewer", description: "Read applicable in-force organization and department policies." },
          { role: "owner", coreRole: "editor", description: "Draft and maintain policy versions." },
          { role: "manager", coreRole: "manager", description: "Approve, lock, and supersede immutable policy versions." },
        ],
      },
      {
        resourceKind: PROJECT_RESOURCE_TYPE,
        label: "Project",
        roles: [
          { role: "observer", coreRole: "viewer", description: "Observe a Project, its dashboard, and reports under live resource rights." },
          { role: "contributor", coreRole: "commenter", description: "Collect evidence, bind resources, and run advisor checks for a Project." },
          { role: "decider", coreRole: "editor", description: "Decide and archive a Project and approve bound artifacts." },
          { role: "owner", coreRole: "manager", description: "Manage a Project, its participants, bindings, watches, and lifecycle." },
        ],
      },
    ],
    attentionKinds: [
      {
        id: POLICY_UPDATED_ATTENTION_KIND,
        defaultLevel: "P2",
        decision: false,
        defaultActions: ["projects.policy.mine"],
        p0Criteria: "Policy update notices are lightweight informational P2 alerts and never escalate to P0.",
        description: "A light P2 update notice informing applicable members when a new version of an in-force policy takes effect.",
      },
    ],
  },

  start(server, services) {
    const notifications = services.find(NOTIFICATIONS);
    notifications?.catalog("projects", { "en-US": english, "zh-CN": chinese }, locale => import(`./locales/${locale}.ts`));
    services.find(SERVER_SKILLS)?.add("projects", new URL("../skills/", import.meta.url));

    const projectRecordsRepository = services.get(PROJECT_RECORDS_REPOSITORY);
    const governanceRepository = services.find(PROJECT_GOVERNANCE_REPOSITORY) ?? memoryProjectGovernanceRepository();
    const policiesRepository = services.find(PROJECT_POLICIES_REPOSITORY) ?? memoryProjectPoliciesRepository();
    const authorization = services.find(AUTHORIZATION);
    const configuration = services.find(CONFIGURATION);
    const isManagerVisibilityEnabled = async (workspace: string): Promise<boolean> => {
      if (!configuration) return true;
      return (await configuration.value<boolean>("projects.managerVisibility", placesOf(workspace))) ?? true;
    };
    const events = services.get(EVENTS);
    const getCapabilities = () => services.find(CAPABILITIES);
    const isOn = (workspace: string) => server.isOn(workspace, { fresh: true });

    const policyService = createPoliciesService({
      policiesRepository,
      events,
      memberships: services.find(MEMBERSHIPS),
      notifications,
      documents: () => services.find(DOCUMENTS),
      fileLabels: () => services.find(FILE_LABELS),
      bitemporalKnowledge: () => services.find(BITEMPORAL_KNOWLEDGE_PORT),
      adminPrivileges: () => services.find(ADMIN_PRIVILEGES),
      now: server.now,
    });

    if (server.app) {
      registerPolicyRoutes({
        app: server.app,
        allow: server.allow,
        capabilities: getCapabilities,
      });
    }
    services.find(PASSAGE_SOURCES)?.register(POLICY_RESOURCE, policyService.createPolicyPassageSource());
    authorization?.registerSearchTokens?.(POLICY_RESOURCE, async ({ workspace, id }) => {
      const policy = await policiesRepository.getPolicy(workspace, id);
      if (!policy) return;
      if (policy.driveFileId) return authorization.indexTokensFor?.({ workspace, type: "drive.file", id: policy.driveFileId });
      // The policy service checks department membership, administrative privileges and effective dates live.
      return { allow: ["org:" + workspace], labels: [], dynamic: Boolean(policy.departmentIds.length) };
    });

    const goalsRepository = services.find(PROJECTS_REPOSITORY) ?? memoryProjectsRepository();
    const materials = projectMaterials({
      repository: services.get(PROJECT_MATERIALS),
      documents: () => services.find(DOCUMENTS),
      blobs: () => services.get(BLOB_STORAGE).area("blobs"),
      registry: getCapabilities,
    });
    const goalsService = createProjectsService({
      communication: projectCommunication({
        repository: services.get(PROJECT_MATERIALS),
        documents: () => services.find(DOCUMENTS),
        registry: getCapabilities,
      }),
      preserve: materials.preserve,
      retentionTarget: materials.retentionTarget,
      release: materials.release,
      savedIds: materials.savedIds,
      goalsRepository,
      governanceRepository,
      retention: () => services.find(RETENTION_PORT),
      documents: () => services.find(DOCUMENTS),
      projectRecordsRepository,
      events,
      authorization,
      capabilities: getCapabilities,
      memberships: services.find(MEMBERSHIPS),
      isManagerVisibilityEnabled,
      goalPolicy: () => services.find(PROJECT_INITIATION_POLICY_PORT),
      adminPrivileges: () => services.find(ADMIN_PRIVILEGES),
      now: server.now,
    });
    const goalAdvisorService = createGoalAdvisorService({
      goalsRepository,
      goalsService,
      policyService,
      models: () => services.find(MODELS),
      capabilities: getCapabilities,
      events,
      now: server.now,
    });
    const goalWatchService = createGoalWatchService({
      localization: services.find(LOCALIZATION),
      tasks: services.find(TASKS),
      notifications,
      enabled: isOn,
      goalsRepository,
      goalsService,
      advisorService: goalAdvisorService,
      events,
      now: server.now,
    });
    const goalReportService = createGoalReportService({
      workspaceUrl: workspacePage(server.config),
      goalsRepository,
      goalsService,
      advisorService: goalAdvisorService,
      watchService: goalWatchService,
      capabilities: getCapabilities,
      models: () => services.find(MODELS),
      memberships: services.find(MEMBERSHIPS),
      events,
      now: server.now,
    });
    goalsService.attachAdvisorHook(goalAdvisorService.recordAdvisorFinding);
    goalsService.attachWatchHook(goalWatchService.onResourceChanged);
    services.provide(PROJECT_IDENTITY_PORT, goalsService.identityPort);
    services.find(PASSAGE_SOURCES)?.register(
      PROJECT_RESOURCE_TYPE,
      createGoalPassageSource({ goalsRepository, goalsService }),
    );

    // Subscribe to OA Approval workflow lifecycle events so bound approvals flow back into Projects automatically.
    events.subscribe({
      name: "projects.approvals-sync",
      types: ["approvals.request.completed", "approvals.request.returned", "approvals.request.withdrawn"],
      async handle(event) {
        const data = (event.data ?? {}) as Record<string, unknown>;
        const requestId = typeof data.requestId === "string" ? data.requestId : undefined;
        if (!requestId) return;
        const bindings = await goalsRepository.findBindingsByResource(event.workspace, "approvals.request", requestId);
        if (bindings.length === 0) return;

        const outcome =
          event.type === "approvals.request.completed"
            ? String(data.outcome ?? "approved")
            : event.type === "approvals.request.returned"
              ? "returned"
              : "withdrawn";
        const isRisk = outcome !== "approved";
        const systemCtx: ExecutionContext = {
          workspace: event.workspace,
          actor: { kind: "system", id: "projects.approvals-sync", name: "Project Approval Sync" },
          role: "owner",
          scopes: ["read", "write"],
          channel: "automation",
          requestId: event.id,
        };
        const anchor: PinnedAnchor = {
          resource: { workspace: event.workspace, type: "approvals.request", id: requestId },
          anchor: { kind: "source", href: `#/approvals/${encodeURIComponent(requestId)}` },
        };

        for (const binding of bindings) {
          if (isRisk) {
            await goalAdvisorService
              .recordAdvisorFinding(systemCtx, {
                projectId: binding.projectId,
                kind: "policy_breach",
                severity: "high",
                title: english["projects.approval.alert"],
                summary: english["projects.approval.next"],
                anchors: [anchor],
                sourcePath: "rule",
              })
              .catch(() => undefined);
            await goalWatchService
              .onResourceChanged(
                event.workspace,
                { workspace: event.workspace, type: "approvals.request", id: requestId },
                {
                  eventType: event.type,
                  actorId: event.actorid,
                  summary: "A linked approval needs attention.",
                },
              )
              .catch(() => undefined);
          } else {
            await goalAdvisorService
              .recordAdvisorFinding(systemCtx, {
                projectId: binding.projectId,
                kind: "attending_agent_recap",
                severity: "info",
                title: english["projects.approval.approved"],
                summary: english["projects.approval.details"],
                anchors: [anchor],
                sourcePath: "rule",
              })
              .catch(() => undefined);
          }
        }
      },
    });
    if (server.app) {
      registerGoalRoutes({
        app: server.app,
        allow: server.allow,
        capabilities: getCapabilities,
      });
    }

    return {
      capabilities: [
        ...createPolicyCapabilities({
          policyService,
          memberAvailability,
        }),
        ...createProjectCapabilities({
          materials,
          goalsService,
          advisorService: goalAdvisorService,
          watchService: goalWatchService,
          reportService: goalReportService,
          memberAvailability,
        }),
      ],
    };
  },
};
