import type { ExecutionContext } from "@open-workspace/core/context";
import { desktopCapabilities, desktopEvents, type DesktopSystem } from "@open-workspace/core/desktop";
import { WorkspaceError } from "@open-workspace/core/errors";
import type { Capability } from "@open-workspace/server-core/capabilities";
import type { Events } from "@open-workspace/server-core/events";
import { BoundedRateLimiter } from "@open-workspace/server-core/transport";

/*
 * The report of a desktop client that ended unexpectedly (DT9; decision 0138, item 10). It stays on the computer until
 * the person has read it and sends it. It goes to whoever runs the workspace, in the server's log and as an event, and
 * to nobody outside. The audit names that it was sent, and not what it says.
 */
const REPORTS_AN_HOUR = 20;

export function desktopReports(options: { events?: Events; log?: (message: string, details: Record<string, unknown>) => void }): Capability[] {
  const limiter = new BoundedRateLimiter({ windowMs: 60 * 60_000, maxBuckets: 10_000 });
  async function run(input: unknown, context: ExecutionContext) {
    const { system, version, report } = input as { system: DesktopSystem; version: string; report: string };
    if (!limiter.check(context.actor.id, REPORTS_AN_HOUR).allowed) throw new WorkspaceError("rate_limited", "Too many reports. Try again later.");
    options.log?.("A desktop client ended unexpectedly", { event: desktopEvents.ended.type, workspace: context.workspace, system, version, report });
    await options.events?.publish(context, desktopEvents.ended.type, { user: context.actor.id, system, version, report }, { subject: context.actor.id });
    return { sent: true };
  }
  return [{ definition: desktopCapabilities.report, run }];
}
