import { lazy } from "react";
import { AgentEntryMark } from "@open-workspace/client-core/AgentEntryMark";
import type { AppManifest } from "@open-workspace/client-core/apps";
import { registerMessages } from "@open-workspace/client-core/i18n";
import { Assistant, History, ShieldCheck, Users } from "@open-workspace/client-core/ui/icons";

registerMessages("identity", { "en-US": () => import("./messages"), "zh-CN": () => import("./messages.zh-CN") },
  locale => import(`./locales/${locale}.ts`));

/** Agent access and history remain available without a configured assistant. */
export const myAgents: AppManifest = {
  id: "agents", service: "identity", name: "Permissions & approvals", messages: "identity", color: "#1a73e8", icon: Assistant, Mark: AgentEntryMark, account: () => true,
  accountPages: [
    { path: "/agents", label: "identity.agents.title", group: "agents", order: 50, icon: ShieldCheck },
    { path: "/agents/activity", label: "identity.agents.tab.activity", group: "agents", order: 60, icon: History },
    { path: "/agents/shared", label: "identity.shared.title", group: "connections", order: 10, icon: Users, requiresAccounts: true },
  ],
  Page: lazy(() => import("./AgentsPage")),
};
