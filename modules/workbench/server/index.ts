import { AUDIT_LOG } from "@open-workspace/server-core/audit";
import { AUTHORIZATION } from "@open-workspace/server-core/authorization";
import { CAPABILITIES } from "@open-workspace/server-core/capabilities";
import { eventStorageDays } from "@open-workspace/server-core/config/platform";
import { CONFIGURATION } from "@open-workspace/server-core/config/service";
import { DOCUMENTS } from "@open-workspace/server-core/documents";
import { EVENTS } from "@open-workspace/server-core/events";
import { PLATFORM_API, type ServerModule } from "@open-workspace/server-core/module";
import { DESK, deskCapabilities, deskChanged, deskSetting } from "./desk.ts";
import { personalHistory } from "./history.ts";

export const workbench: ServerModule = {
  manifest: {
    id: "workbench", version: "0.1.0", platform: PLATFORM_API, requires: [CAPABILITIES, AUDIT_LOG, EVENTS, CONFIGURATION], optional: [AUTHORIZATION, DOCUMENTS],
    configuration: [deskSetting],
    events: [deskChanged],
    resourceRoles: [{ resourceKind: DESK, label: "Workbench desk", roles: [{ role: "manager", coreRole: "manager", description: "Arranges their own desk. Nobody else has access to it." }] }],
    widgets: [{
      id: "workbench.rhythm", label: "Work rhythm", general: true, sizes: ["small", "medium"], first: "medium",
      description: "Twelve weeks of your recorded work as a heat map, one square a day.",
    }],
  },
  start({ now, modules = [] }, services) {
    const configuration = services.get(CONFIGURATION);
    const events = services.get(EVENTS);
    const history = personalHistory({
      retention: workspace => eventStorageDays(configuration, workspace),
      registry: services.get(CAPABILITIES), audit: services.get(AUDIT_LOG), events, now: now ?? Date.now,
    });
    services.find(AUTHORIZATION)?.register({
      type: DESK,
      async resolve(_workspace, ids, { actor }) {
        return new Map(actor.kind === "person" && ids.includes(actor.id) ? [[actor.id, { owner: actor.id, parents: [] }]] : []);
      },
    });
    const desk = deskCapabilities({
      configuration, events, documents: services.find(DOCUMENTS), widgets: modules.flatMap(({ id, widgets = [] }) => widgets.map(widget => ({ module: id, widget }))),
    });
    return { capabilities: [...history, ...desk], status: () => ({ ready: true }) };
  },
};
