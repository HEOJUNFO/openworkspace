import { createHash, randomUUID } from "node:crypto";
import { WorkspaceError } from "@open-workspace/core/errors";
import { SYSTEM_ACTOR } from "@open-workspace/core/context";
import type { LocalizationContext } from "@open-workspace/core/localization";
import { administers } from "@open-workspace/core/organization";
import { setupStepChanged } from "@open-workspace/core/setup";
import type { Events } from "@open-workspace/server-core/events";
import { productLocalization, type LocalizationResolver } from "@open-workspace/server-core/localization";
import type { Memberships } from "@open-workspace/server-core/memberships";
import type { OutboundMail } from "@open-workspace/server-core/outbound-mail";
import type { Tasks } from "@open-workspace/server-core/tasks";
import type { MailRepository } from "./repository.ts";
import type { MailSettings } from "./settings.ts";
import { texts } from "./texts.ts";

export async function welcomeMessage(page: string, workspace: string, admin: boolean, localization: LocalizationContext = productLocalization) {
  const t = await texts({ localization });
  const base = page + "/#/first-day/" + encodeURIComponent(workspace) + "/";
  const text = [
    t("mail.welcome.hello"),
    t("mail.welcome.work"),
    t("mail.welcome.guide") + "\n" + base + "guide",
    t(admin ? "mail.welcome.invite" : "mail.welcome.people") + "\n" + base + "people",
    t("mail.welcome.phone") + "\n" + base + "home",
  ].join("\n\n");
  return { subject: t("mail.welcome.subject"), text, language: localization.uiLocale };
}

/** A local-only installation can place the same message in its own native mail server without enabling outside mail. */
export function welcomeNewMailboxes(events: Events, options: {
  page: string; memberships: Memberships; repository: MailRepository; settings: MailSettings; tasks: Tasks; sender?: OutboundMail; localize?: LocalizationResolver;
  deliverLocal(workspace: string, address: string, id: string, message: { subject: string; text: string; language: string }, retry: boolean): Promise<void>;
}) {
  const kind = "mail.first-day.welcome";
  async function recipient(workspace: string, user: string) {
    if (await options.settings.mode(workspace) === "off") return;
    const [member, bindings] = await Promise.all([
      options.memberships.of(user).then(entries => entries.find(entry => entry.id === workspace)),
      options.repository.bindings(workspace, user),
    ]);
    const own = bindings.find(binding => binding.provider === "native" && binding.state === "active" && (!binding.kind || binding.kind === "personal"));
    if (member && own && !await options.repository.sharedMailbox(workspace, own.address)) return { member, address: own.address };
  }
  options.tasks.defineQueue({ name: kind, concurrency: 2, timeoutMs: 60_000, maxWaiting: 100_000, maxWaitingPerOrganization: 10_000, organizationShare: 1 });
  options.tasks.define({ kind, queue: kind, maxAttempts: 5, description: "Delivers the first-day welcome to an active member's own local mailbox.", async run(input: { user: string; address: string; externalRoute: boolean; source: string }, run) {
    const { workspace } = run.context;
    const current = await recipient(workspace, input.user);
    if (!current || current.address !== input.address) return { skipped: input.source };
    const ui = await options.localize?.({ workspace, user: input.user });
    const message = await welcomeMessage(options.page, workspace, administers(current.member.role), ui);
    const id = createHash("sha256").update(JSON.stringify([workspace, input.user])).digest("hex");
    if (input.externalRoute) {
      if (!options.sender) throw new WorkspaceError("not_configured", "The organization's original mail sender is unavailable.");
      await options.sender.send({ workspace, to: current.address, ...message }, { idempotencyKey: "mail.first-day:" + id });
    } else await options.deliverLocal(workspace, current.address, id, message, run.task.attempts > 1);
    return { welcomed: true };
  } });
  events.subscribe({
    name: "mail.first-day-welcome", types: ["organization.member.joined", "mail.binding.changed", setupStepChanged.type],
    async handle(event) {
      const data = event.data as { userId?: string; user?: string; bound?: boolean };
      const user = event.type === "organization.member.joined" ? data.userId
        : event.type === "mail.binding.changed" ? (data.bound ? data.user : undefined)
        : event.actorkind === "person" ? event.actorid : undefined;
      if (!user) return;
      const current = await recipient(event.workspace, user);
      if (!current) return;
      // Select delivery once. A retry after the sender configuration changes still has the original route and receipt.
      const externalRoute = await options.sender?.ready?.(event.workspace) ?? false;
      const context = {
        workspace: event.workspace, actor: SYSTEM_ACTOR, scopes: [], channel: "automation" as const, requestId: randomUUID(),
        correlationId: event.correlationid ?? event.requestid, causationId: event.requestid,
      };
      let idempotencyKey = "member:" + user;
      for (;;) {
        const task = await options.tasks.enqueue(kind, { user, address: current.address, externalRoute, source: event.id }, context, { priority: "interactive", idempotencyKey });
        const outcome = task.output as { skipped?: string } | undefined;
        if (task.state !== "done" || !outcome?.skipped || outcome.skipped === event.id) break;
        // Only a proven pre-delivery skip may be followed by another binding. A successful or pending send retains its receipt.
        idempotencyKey = "after:" + task.id;
      }
    },
  });
}
