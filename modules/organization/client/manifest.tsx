import { lazy } from "react";
import type { AppManifest } from "@open-workspace/client-core/apps";
import { registerMessages } from "@open-workspace/client-core/i18n";
import { Users } from "@open-workspace/client-core/ui/icons";

registerMessages("organization", { "en-US": () => import("./messages"), "zh-CN": () => import("./messages.zh-CN") },
  locale => import(`./locales/${locale}.ts`));

export const groups: AppManifest = {
  id: "groups",
  messages: "organization",
  name: "Groups",
  color: "#1a73e8",
  icon: Users,
  description: "Browse organization groups, discussions, collaborative inboxes, and manage owned groups.",
  header: lazy(() => import("./DemoHeader")),
  Page: lazy(() => import("./GroupsApp")),
};
