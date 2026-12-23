import type { ExecutionContext } from "@open-workspace/core/context";
import { regionMessages } from "./localization.ts";
import type { SettingTranslation } from "@open-workspace/core/configuration";
import { interfaceLanguages } from "@open-workspace/core/localization";
import type { ConfigurationService } from "@open-workspace/server-core/config/service";
import type { Residency } from "./policy.ts";
import { policyKeys } from "./policy.ts";
import type { RegionRepository } from "./repository.ts";

/*
 * The operations view (GLB-059, GLB-060): what this server runs on and what it cannot do, in one answer. It says
 * which shortcomings only change how something looks, such as a language shown in its fallback or a font that is
 * not managed, and which stop work, such as a residency check that cannot be made or time zones that cannot be
 * trusted. Nothing here reads content, and no secret is part of it.
 *
 * Which message catalogs are loaded and which messages a language lacks is the page's to say: the catalogs are the
 * client's (platform/client-core/src/i18n), and Admin's operations page counts them there.
 */

/** What the time service says of the runtime's zones, when the server has one (platform/intl). */
export interface ZoneReport { tzdb: string; zones: number; failed: string[]; ok: boolean; authoritative: boolean }

export interface OperationsCheck {
  id: string;
  state: "ok" | "degraded" | "failed";
  /** What the shortcoming touches: how something is shown, or whether work may go on. */
  affects: "display" | "business";
  message: string;
}

export interface OperationsReport {
  region: { id: string; registered: boolean; moves: boolean };
  runtime: { node: string; icu?: string; unicode?: string; cldr?: string; tzdb: string; fullIcu: boolean };
  timeZones: ZoneReport;
  languages: { tag: string; name: string; texts: string; formats: boolean }[];
  fonts: { managed: boolean; families: string[] };
  providers: { module: string; id: string; name: string; kind: string; region?: string; stores: boolean; processes: boolean; private: boolean; allowed: boolean }[];
  pending: { key: string; label: string; translations?: Record<string, SettingTranslation> }[];
  checks: OperationsCheck[];
}

/** Whether the runtime formats a language itself, instead of falling back to another: what full ICU gives. */
const formats = (tag: string) => {
  try { return Intl.DateTimeFormat.supportedLocalesOf([tag]).length === 1 && Intl.NumberFormat.supportedLocalesOf([tag]).length === 1; } catch { return false; }
};

export function createOperations(options: {
  repository: RegionRepository;
  configuration: ConfigurationService;
  residency: Residency;
  home: string;
  /** Whether something carries data to another region here. */
  moves: boolean;
  zones?(): ZoneReport;
}) {
  const { repository, configuration, residency, home } = options;
  return async function report(workspace: string, context: ExecutionContext): Promise<OperationsReport> {
    const t = await regionMessages(context);
    const checks: OperationsCheck[] = [];
    const versions = process.versions as Record<string, string | undefined>;
    const languages = interfaceLanguages.map(({ tag, name, state }) => ({ tag, name, texts: state, formats: formats(tag) }));
    const fullIcu = languages.every((language) => language.formats);
    checks.push(fullIcu
      ? { id: "icu", state: "ok", affects: "display", message: t("region.operations.icu", { count: languages.length, version: versions.icu ?? t("region.operations.unknown") }) }
      : { id: "icu", state: "degraded", affects: "display", message: t("region.operations.fallback", { tags: languages.filter((language) => !language.formats).map((language) => language.tag).join(", ") }) });

    let timeZones: ZoneReport;
    try {
      timeZones = options.zones?.() ?? { tzdb: versions.tz ?? "unknown", zones: Intl.supportedValuesOf("timeZone").length, failed: [], ok: true, authoritative: Boolean(versions.tz) };
    } catch (error) {
      timeZones = { tzdb: "unknown", zones: 0, failed: [error instanceof Error ? error.message : String(error)], ok: false, authoritative: false };
    }
    checks.push(timeZones.authoritative
      ? { id: "timeZones", state: "ok", affects: "business", message: t("region.operations.timeZones", { version: timeZones.tzdb, count: timeZones.zones }) }
      : { id: "timeZones", state: "failed", affects: "business", message: timeZones.ok ? t("region.operations.unknownZone") : t("region.operations.zoneFailure", { reason: timeZones.failed.join(", ") }) });

    const incomplete = languages.filter((language) => language.texts !== "complete");
    checks.push(incomplete.length
      ? { id: "languages", state: "degraded", affects: "display", message: t("region.operations.languages", { missing: incomplete.length, count: languages.length }) }
      : { id: "languages", state: "ok", affects: "display", message: t("region.operations.complete") });
    checks.push({ id: "fonts", state: "degraded", affects: "display", message: t("region.operations.fonts") });

    // The residency check is asked the way an operation would ask it. Failing, it stops work; it never passes it.
    let registered = false;
    let providers: OperationsReport["providers"] = [];
    try {
      registered = Boolean(await repository.region(home));
      const policy = await residency.policyOf(workspace);
      const organizationRegion = await residency.regionOf(workspace);
      const declared = await residency.providers(workspace);
      providers = declared.flatMap(({ module, providers: list }) => list.map((provider) => {
        const within = (line: { limited: boolean; permitted: string[] }) => !line.limited || (provider.region !== undefined && (provider.region === organizationRegion || line.permitted.includes(provider.region)));
        return {
          module, id: provider.id, name: provider.name, kind: provider.kind, ...(provider.region ? { region: provider.region } : {}), stores: provider.stores, processes: provider.processes,
          private: provider.private ?? false, allowed: (!provider.stores || within(policy.store)) && (!provider.processes || within(policy.process)),
        };
      }));
      const silent = declared.filter((entry) => entry.failed);
      checks.push(silent.length
        ? { id: "providers", state: "failed", affects: "business", message: t("region.operations.providerFailure", { modules: silent.map((entry) => entry.module).join(", "), reason: silent[0].failed ?? t("region.operations.unknown") }) }
        : { id: "providers", state: "ok", affects: "business", message: declared.length ? t("region.operations.providers", { count: providers.length }) : t("region.operations.none") });
      checks.push({ id: "residency", state: "ok", affects: "business", message: t("region.operations.residency", { keys: Object.values(policyKeys).join(", ") }) });
    } catch (error) {
      checks.push({ id: "residency", state: "failed", affects: "business", message: t("region.operations.residencyFailure", { reason: error instanceof Error ? error.message : String(error) }) });
    }
    checks.push({ id: "moves", state: "ok", affects: "business", message: options.moves ? t("region.operations.moves") : t("region.operations.noMoves") });

    // What was changed and waits for the server to start again.
    const pending: OperationsReport["pending"] = [];
    for (const definition of configuration.definitions().filter((entry) => entry.effect === "restart")) {
      const setting = await configuration.resolve(definition.key).catch(() => undefined);
      if (setting?.pending) pending.push({ key: definition.key, label: definition.label, ...(definition.translations ? { translations: definition.translations } : {}) });
    }
    return {
      region: { id: home, registered, moves: options.moves },
      runtime: {
        node: process.version, ...(versions.icu ? { icu: versions.icu } : {}), ...(versions.unicode ? { unicode: versions.unicode } : {}), ...(versions.cldr ? { cldr: versions.cldr } : {}),
        tzdb: versions.tz ?? timeZones.tzdb, fullIcu,
      },
      timeZones, languages, fonts: { managed: false, families: [] }, providers, pending, checks,
    };
  };
}
