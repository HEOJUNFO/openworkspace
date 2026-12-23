import { registerMessages } from "@open-workspace/client-core/i18n";

// Studio reads the English source from the capability registry. Only its lazy entry points need these labels.
registerMessages("flows.actionDescription", { "zh-CN": () => import("./actions/messages.zh-CN.ts") },
  locale => import(`./actions/locales/${locale}.ts`));
registerMessages("flows.actionInput", { "zh-CN": () => import("./inputs/messages.zh-CN.ts") },
  locale => import(`./inputs/locales/${locale}.ts`));
