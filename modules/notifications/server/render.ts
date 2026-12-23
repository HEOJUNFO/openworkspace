import { FALLBACK_LANGUAGE, interfaceLanguages, type LocaleTag, type LocalizationContext } from "@open-workspace/core/localization";
import type { NotificationParam, NotificationText } from "@open-workspace/core/notification";
import { formatters } from "@open-workspace/intl/format";
import { formatMessage, loadMessageRuntime, type MessageParams } from "@open-workspace/intl/messages";
import { fallbackChain } from "@open-workspace/intl/negotiate";
import { lazyCatalog } from "@open-workspace/server-core/localization";
import type { NotificationLabels, Notifications } from "@open-workspace/server-core/notifications";

/*
 * Turning what happened into a sentence for one reader (GLB-025). The words come from the sending module's catalog in
 * the reader's interface language, falling back message by message to English and never across scripts (GLB-021).
 * A person is named as the directory names them now. An instant is shown in the reader's time zone and format region,
 * and names the time in the zone it was planned in when that reads differently (GLB-028).
 */

export interface Renderer {
  /** Adds a module's messages. Ids are the module's own, so a second module cannot replace another's. */
  catalog: Notifications["catalog"];
  /** Resolve the packs needed by a batch before formatting its stored parameters. */
  prepare(language: LocaleTag, ids: string[]): Promise<void>;
  /** Whether a catalog holds the message at all. */
  knows(id: string): boolean;
  /** The text for a reader. `names` holds the people it mentions, by id. */
  text(text: NotificationText, reader: LocalizationContext, names: ReadonlyMap<string, string>): string;
  /** The ids of the people a text names, to look them up before rendering. */
  people(text: NotificationText | undefined): string[];
}

const styles: Record<"time" | "date" | "dateTime", Intl.DateTimeFormatOptions> = {
  time: { hour: "numeric", minute: "2-digit" },
  date: { weekday: "short", month: "short", day: "numeric" },
  dateTime: { weekday: "short", month: "short", day: "numeric", hour: "numeric", minute: "2-digit" },
};

/** Loads the message formatter. Awaited once, while the module starts. */
export const loadRenderer = () => loadMessageRuntime();

export function createRenderer(): Renderer {
  const loaders = new Map<string, ReturnType<typeof lazyCatalog>>();
  const labels = new Map<string, NotificationLabels[string]>();
  const ready = new Set<string>();
  const catalogs = new Map<LocaleTag, Map<string, string>>();
  const source = (id: string, language: LocaleTag): { text: string; language: LocaleTag } | undefined => {
    for (const tag of fallbackChain(language, [...catalogs.keys()], FALLBACK_LANGUAGE)) {
      const text = catalogs.get(tag)?.get(id);
      if (text !== undefined) return { text, language: tag };
    }
    return undefined;
  };

  function instant(param: Extract<NotificationParam, { instant: string }>, reader: LocalizationContext): string {
    const options = styles[param.style ?? "dateTime"];
    const own = formatters(reader).dateTime(param.instant, options);
    if (!param.timeZone || param.timeZone === reader.timeZone) return own;
    // The same wall clock in both zones needs no second reading.
    const there = formatters({ ...reader, timeZone: param.timeZone });
    if (there.dateTime(param.instant, options) === own) return own;
    const origin = there.dateTime(param.instant, { ...(param.style === "date" ? styles.date : styles.time), timeZoneName: "short" });
    const pattern = source("notifications.time.origin", reader.uiLocale);
    return pattern ? formatMessage(pattern.language, pattern.text, { time: own, origin }) : `${own} (${origin})`;
  }

  return {
    catalog(module, messages, load, parameters) {
      for (const [id, mappings] of Object.entries(parameters ?? {})) {
        if (!id.startsWith(`${module}.`) || !Object.hasOwn(messages[FALLBACK_LANGUAGE], id)) throw new Error(`Unknown notification: ${id}`);
        for (const values of Object.values(mappings)) {
          for (const label of values.values()) {
            if (!Object.hasOwn(messages[FALLBACK_LANGUAGE], label)) throw new Error(`Unknown label for ${id}: ${label}`);
          }
        }
        labels.set(id, mappings);
      }
      if (load) loaders.set(module, lazyCatalog(load));
      for (const [language, entries] of Object.entries(messages)) {
        const kept = catalogs.get(language) ?? catalogs.set(language, new Map()).get(language)!;
        for (const [id, text] of Object.entries(entries)) {
          if (!id.startsWith(`${module}.`)) throw new Error(`${id} is not a message of ${module}: a module's notification texts are in its own namespace.`);
          kept.set(id, text);
        }
      }
    },
    async prepare(language, ids) {
      const chain = fallbackChain(language, interfaceLanguages.map(({ tag }) => tag), FALLBACK_LANGUAGE);
      const modules = new Set(["notifications", ...ids.map(id => id.split(".", 1)[0])]);
      for (const tag of chain) {
        if (tag === FALLBACK_LANGUAGE || tag === "zh-CN") continue;
        for (const module of modules) {
          const load = loaders.get(module);
          const key = module + ":" + tag;
          if (!load || ready.has(key)) continue;
          const entries = await load(tag);
          if (!entries) continue;
          const kept = catalogs.get(tag) ?? catalogs.set(tag, new Map()).get(tag)!;
          // A package's general catalog can also hold unrelated messages. Keep only registered notification ids.
          for (const [id, text] of Object.entries(entries)) {
            if (id.startsWith(`${module}.`) && catalogs.get(FALLBACK_LANGUAGE)?.has(id)) kept.set(id, text);
          }
          ready.add(key);
        }
      }
    },
    knows: (id) => [...catalogs.values()].some((entries) => entries.has(id)),
    people: (text) => Object.values(text?.params ?? {}).flatMap((param) => typeof param === "object" && "person" in param ? [param.person] : []),
    text(text, reader, names) {
      const found = source(text.id, reader.uiLocale);
      // A stored notice can outlive the module or version that supplied its message.
      const unavailable = () => source("notifications.unavailable", reader.uiLocale)?.text ?? "Notification details are unavailable.";
      if (!found) return unavailable();
      const someone = () => source("notifications.someone", reader.uiLocale)?.text ?? "Someone";
      const params: MessageParams = {};
      const mappings = labels.get(text.id);
      const display = formatters(reader);
      try {
        for (const [name, param] of Object.entries(text.params ?? {})) {
          const keys = mappings && Object.hasOwn(mappings, name) ? mappings[name] : undefined;
          const label = (value: string) => {
            const id = keys?.get(value);
            return id ? source(id, found.language)?.text ?? value : value;
          };
          if (typeof param === "string") params[name] = label(param);
          else if (typeof param === "number") params[name] = param;
          else if ("person" in param) params[name] = names.get(param.person) ?? someone();
          else if ("fraction" in param) params[name] = display.number(param.fraction, { style: "percent" });
          else if ("counts" in param) {
            const pattern = source("notifications.labelCount", found.language);
            if (!pattern) return unavailable();
            const items = Object.entries(param.counts).map(([code, count]) =>
              formatMessage(pattern.language, pattern.text, { label: label(code), count }, display.messages));
            params[name] = items.length ? formatters({ ...reader, formatLocale: found.language }).list(items) : "—";
          } else params[name] = instant(param, reader);
        }
        return formatMessage(found.language, found.text, params, display.messages);
      } catch {
        return unavailable();
      }
    },
  };
}
