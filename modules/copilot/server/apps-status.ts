import type { CapabilityDefinition } from "@open-workspace/core/capability";
import type { WorkspaceAppConnectionStatus, WorkspaceAppsStatusView } from "@open-workspace/core/outside-connections";
import type { Capability, CapabilityRegistry } from "@open-workspace/server-core/capabilities";
import { placesOf, type ConfigurationService } from "@open-workspace/server-core/config/service";
import type { ModelService } from "@open-workspace/server-core/models";
import type { OutsideConnectionsService } from "@open-workspace/server-core/outside-connections";
import { copilotMessages } from "./run-messages.ts";
import { CHAT_USE } from "./runs.ts";

/*
 * Connected workspace apps and private organizational AI posture (BP29; COP-BP-008).
 *
 * Lets people and programs inspect which workspace apps (Drive, Office, Calendar, Mail, Chat, Contacts, Tasks, Sites)
 * and workspace connectors (CRM, Code) Copilot can act across under the caller's live permissions, alongside the
 * organization's private-data model routing and isolation guarantees.
 */

const base = { version: 1, module: "copilot", execution: "inline", openWorld: false } as const;
const all = ["http", "mcp", "cli", "automation"] as const;

const WORKSPACE_APPS = {
  drive: "copilot.lookup.drive",
  office: "copilot.briefing.office",
  calendar: "copilot.briefing.calendar",
  mail: "copilot.lookup.mail",
  chat: "copilot.lookup.chat",
  contacts: "copilot.briefing.contacts",
  todos: "copilot.briefing.todos",
  sites: "copilot.briefing.sites",
} as const;

export function createAppsStatus(options: {
  registry: CapabilityRegistry;
  models: ModelService;
  configuration: ConfigurationService;
  connectors?: () => OutsideConnectionsService | undefined;
}): Capability[] {
  const { registry, models, configuration, connectors } = options;

  const define = <Input>(definition: CapabilityDefinition, run: Capability<Input>["run"]) => ({ definition, run }) as Capability;

  return [
    define<Record<string, never>>({
      ...base,
      id: "copilot.apps.status",
      acts: [{ act: "read", resource: "copilot.context" }],
      kind: "query",
      effect: "none",
      idempotent: true,
      channels: all,
      requires: { scopes: ["read"] },
      description: "Inspects which installed workspace applications and CRM or code connectors are connected to Copilot for the caller, together with the organization's private AI data-protection and model-routing posture.",
      input: {
        type: "object",
        additionalProperties: false,
        properties: {},
      },
      output: {
        type: "object",
        required: ["workspace", "apps", "connectors", "privateAi"],
        properties: {
          workspace: { type: "string" },
          apps: {
            type: "array",
            items: {
              type: "object",
              required: ["id", "name", "connected", "capabilitiesCount"],
              properties: {
                id: { type: "string" },
                name: { type: "string" },
                connected: { type: "boolean" },
                capabilitiesCount: { type: "integer" },
              },
            },
          },
          connectors: {
            type: "object",
            required: ["crm", "code"],
            properties: {
              crm: { type: "integer" },
              code: { type: "integer" },
              search: { type: "integer" },
              total: { type: "integer" },
            },
          },
          privateAi: {
            type: "object",
            required: ["chatState", "privateDataKinds", "privateConnections", "allowedModelsRestricted", "orgIsolationEnforced"],
            properties: {
              chatState: { type: "string" },
              chatReason: { type: "string" },
              privateDataKinds: { type: "array", items: { type: "string" } },
              privateConnections: { type: "integer" },
              allowedModelsRestricted: { type: "boolean" },
              orgIsolationEnforced: { type: "boolean" },
            },
          },
        },
      },
    }, async (_input, context): Promise<WorkspaceAppsStatusView> => {
        const catalog = await registry.catalog(context);
        const counts = new Map<string, number>();
        for (const entry of catalog) {
          if (entry.availability.state === "ready") {
            counts.set(entry.module, (counts.get(entry.module) ?? 0) + 1);
          }
        }
        const t = await copilotMessages(context);
        const apps: WorkspaceAppConnectionStatus[] = Object.entries(WORKSPACE_APPS).map(([id, label]) => {
          const capabilitiesCount = counts.get(id) ?? 0;
          return { id, name: t(label), connected: capabilitiesCount > 0, capabilitiesCount };
        });

        const port = connectors?.();
        const visibleConnectors = port ? await port.list(context).catch(() => []) : [];
        const crm = visibleConnectors.filter((c) => c.category === "crm").length;
        const code = visibleConnectors.filter((c) => c.category === "code").length;
        const search = visibleConnectors.filter((c) => c.category === "search").length;
        const total = visibleConnectors.length;

        const chatAvail = await models.available(CHAT_USE, context);
        const at = placesOf(context.workspace, context.actor.id);
        const privateDataKinds = (await configuration.value<string[]>("models.policy.privateData", at).catch(() => undefined)) ?? [];
        const allowedModels = (await configuration.value<string[]>("models.policy.allowedModels", at).catch(() => undefined)) ?? [];

        let privateConnections = 0;
        if (context.scopes.includes("admin")) {
          const conns = await registry.execute("models.connection.list", {}, context).catch(() => undefined) as
            { private?: boolean }[] | { connections?: { private?: boolean }[] } | undefined;
          const list = Array.isArray(conns) ? conns : (conns?.connections ?? []);
          privateConnections = list.filter((c) => c.private).length;
        }

        return {
          workspace: context.workspace,
          apps,
          connectors: { crm, code, search, total },
          privateAi: {
            chatState: chatAvail.state,
            ...(chatAvail.reason ? { chatReason: chatAvail.reason } : {}),
            privateDataKinds,
            privateConnections,
            allowedModelsRestricted: allowedModels.length > 0,
            orgIsolationEnforced: true,
          },
        };
    }),
  ];
}
