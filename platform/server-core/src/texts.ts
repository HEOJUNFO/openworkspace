import { moduleMessages } from "./localization.ts";
import english from "./messages.ts";
import chinese from "./messages.zh-CN.ts";

export const texts = moduleMessages(english, { "zh-CN": chinese },
  locale => import(`./locales/${locale}.ts`));
