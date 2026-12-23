import type { ExecutionContext } from "@open-workspace/core/context";
import type { LocalizationContext } from "@open-workspace/core/localization";
import { deriveContext } from "@open-workspace/intl/context";
import { messageLocalization, moduleMessages } from "@open-workspace/server-core/localization";
import english from "./messages.ts";
import chinese from "./messages.zh-CN.ts";

export const chatMessages = moduleMessages(english, { "zh-CN": chinese },
  locale => import(`./locales/${locale}.ts`));

export type ChatText = Awaited<ReturnType<typeof chatMessages>>;

/** A room's posted messages use the workspace's region and zone, independent of who triggered them. */
export function roomLocalization(reader: LocalizationContext | Pick<LocalizationContext, "uiLocale" | "timeZone">) {
  return "formatLocale" in reader ? reader : deriveContext({ ...reader, formatLocale: reader.uiLocale }).context;
}

export const chatTextsFor = (language?: string) => chatMessages({ localization: messageLocalization(language) });

export async function summaryReason(context: ExecutionContext, id: keyof typeof english) {
  const t = await chatMessages(context);
  return t(id);
}
