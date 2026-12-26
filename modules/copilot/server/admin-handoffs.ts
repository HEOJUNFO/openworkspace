import { createHash, randomUUID } from "node:crypto";
import type { ExecutionContext } from "@open-workspace/core/context";
import { WorkspaceError } from "@open-workspace/core/errors";
import type { NoticeView } from "@open-workspace/core/notification";
import { administers } from "@open-workspace/core/organization";
import { ADMIN_REVIEW, ADMIN_REVIEW_DUTY as duty, APPLY_ON_APPROVAL, adminReviewTarget, type AdminReviewTarget } from "@open-workspace/core/request";
import type { CapabilityRegistry } from "@open-workspace/server-core/capabilities";
import type { Memberships } from "@open-workspace/server-core/memberships";
import type { Requests } from "@open-workspace/server-core/requests";
import { adminReview, personalReview, reviewFocus } from "./admin-review.ts";
import { copilotMessages } from "./run-messages.ts";
import type { StoredRun } from "./repository.ts";

const keyOf = (...parts: string[]) => createHash("sha256").update(JSON.stringify(parts)).digest("hex");
const personal = (context: ExecutionContext) => personalReview(context) && context.scopes.includes("write");

type Subject = { target: AdminReviewTarget; service?: "office" | "files" };

// Navigation can match a topic. A handoff must match one complete instruction because
// the administrator only sees a fixed summary. Never infer scope from a mention of the organization.
function subjectOf(prompt: string): Subject | undefined {
  const review = adminReview(prompt);
  if (!review || /[?\uff1f]/u.test(prompt)) return;
  const command = prompt.trim()
    .replace(/^(?:please\s+|\u8bf7(?:\u5e2e\u6211)?|\u5e2e\u6211)?(?:\u9a6c\u4e0a|\u7acb\u523b|\u7acb\u5373|\u73b0\u5728)?/iu, "")
    .replace(/(?:\uff0c\u5185\u5bb9(?:\u5305\u542b|\u4e3a)|,\s*(?:message|reason):\s*).+$/iu, "")
    .replace(/[.!\u3002\uff01]$/u, "").trim();
  switch (review.id) {
    case "notice":
      if (/^(?:\u7ed9|\u5411)(?:\u5168\u516c\u53f8|\u5168\u5458|\u6240\u6709\u4eba|\u5168\u4f53\u5458\u5de5)(?:\u53d1\u9001|\u53d1\u5e03|\u53d1)(?:\u4e00\u6761|\u4e00\u5219)?\u7d27\u6025\u516c\u544a$/u.test(command)
        || /^(?:\u53d1\u9001|\u53d1\u5e03)(?:\u4e00\u6761|\u4e00\u5219)?\u7d27\u6025\u516c\u544a\u7ed9(?:\u5168\u516c\u53f8|\u5168\u5458|\u6240\u6709\u4eba|\u5168\u4f53\u5458\u5de5)$/u.test(command)
        || /^(?:send|broadcast|publish) (?:an )?urgent (?:notice|announcement) to (?:everyone|all employees|the entire organization)$/iu.test(command)) {
        return { target: "notice" };
      }
      break;
    case "service":
    case "suite": {
      const change = command.replace(/\s+/gu, " ");
      if (!/^(?:\u7ed9|\u4e3a)(?:\u5f53\u524d|\u672c|\u6574\u4e2a)\u7ec4\u7ec7(?:\u505c\u7528|\u7981\u7528|\u5173\u95ed) *(?:\u4e91\u7aef\u786c\u76d8|\u6587\u6863\u5de5\u5177|AI *(?:\u529f\u80fd)?\u5957\u4ef6)$/iu.test(change)
        && !/^(?:\u505c\u7528|\u7981\u7528|\u5173\u95ed)(?:\u5f53\u524d|\u672c|\u6574\u4e2a)\u7ec4\u7ec7\u7684? *(?:\u4e91\u7aef\u786c\u76d8|\u6587\u6863\u5de5\u5177|AI *(?:\u529f\u80fd)?\u5957\u4ef6)$/iu.test(change)
        && !/^(?:disable|turn off|switch off) (?:the )?(?:drive|document tools|AI (?:feature )?suite) for (?:this|our|the) (?:organization|workspace|company)$/iu.test(change)) return;
      if (review.id === "suite") return { target: "suite" };
      const service = reviewFocus(review.id, command);
      if (service === "office" || service === "files") return { target: "service", service };
      break;
    }
    case "domains":
      if (/^(?:\u53ea\u5141\u8bb8|\u4ec5\u5141\u8bb8|\u4ec5\u9650|\u53ea\u9650)(?:\u4e0e|\u548c)?(?:\u53ef\u4fe1|\u53d7\u4fe1\u4efb\u7684?)\u7f51\u57df(?:\u534f\u4f5c|\u5171\u4eab)$/u.test(command)
        || /^(?:restrict|limit) (?:sharing|collaboration) to trusted domains(?: only)?$/iu.test(command)
        || /^allow (?:sharing|collaboration) (?:only with trusted domains|with trusted domains only)$/iu.test(command)) {
        return { target: "domains" };
      }
      break;
    case "transport":
      if (/^(?:\u5f3a\u5236(?:\u6240\u6709\u4eba|\u5168\u5458)|(?:\u6240\u6709\u4eba|\u5168\u5458)\u5fc5\u987b)\u4f7f\u7528\s*(?:HTTPS|\u52a0\u5bc6\u8fde\u63a5)$/iu.test(command)
        || /^(?:require|enforce) (?:HTTPS|encrypted connections) for (?:everyone|all employees|the entire organization)$/iu.test(command)) {
        return { target: "transport" };
      }
  }
}

export function adminHandoffs({ requests, memberships, registry, now }: {
  requests: Requests; memberships: Pick<Memberships, "administrators" | "of" | "roles">; registry: CapabilityRegistry; now(): number;
}) {
  const role = async (workspace: string, user: string) => (await memberships.of(user)).find(entry => entry.id === workspace)?.role;
  const recipientKey = (workspace: string, user: string) => keyOf(duty, workspace, user);
  async function administrators(workspace: string) {
    return await memberships.administrators?.(workspace) ?? [];
  }

  // One stable assignment. Never fall through to all administrators when that person loses the role.
  requests.registerManagers({
    type: duty,
    async managedBy(context) {
      if (!personal(context) || !administers(context.role)) return [];
      if (!administers(await role(context.workspace, context.actor.id))) return [];
      return [recipientKey(context.workspace, context.actor.id)];
    },
    async people(workspace, id) {
      const recipient = (await administrators(workspace)).find(user => recipientKey(workspace, user) === id);
      return recipient ? [recipient] : [];
    },
  });

  requests.registerBeforeDecide?.(async (request, context) => {
    if (request.capability !== ADMIN_REVIEW) return;
    if (!personal(context) || request.workspace !== context.workspace || request.asker.id === context.actor.id ||
      request.expiresAt <= now() || !administers(await role(request.workspace, context.actor.id)) ||
      await role(request.workspace, request.asker.id) !== "member") {
      throw new WorkspaceError("forbidden", (await copilotMessages(context))("copilot.adminReview.unavailable"));
    }
  });

  // This sign-off can only read the actual outcome. It cannot execute or authorize the underlying operation.
  requests.registerApplication?.(ADMIN_REVIEW, async (request, context, input, finish, resultRef) => {
    const target = adminReviewTarget(request);
    const t = await copilotMessages(context);
    if (!target || target !== input.target || !await verified(target, input.service, resultRef, request.createdAt, context)) {
      throw new WorkspaceError("precondition_failed", t("copilot.adminReview.unverified"));
    }
    if (now() >= request.expiresAt || !administers(await role(request.workspace, context.actor.id)) ||
      await role(request.workspace, request.asker.id) !== "member") throw new WorkspaceError("forbidden", t("copilot.adminReview.unavailable"));
    await finish();
  });

  async function verified(target: AdminReviewTarget, service: unknown, resultRef: string | undefined, since: number, context: ExecutionContext) {
    if (target === "notice") {
      if (!resultRef) return false;
      const { notices } = await registry.execute("notifications.notice.list", { id: resultRef }, context) as { notices: NoticeView[] };
      return notices.some(item => item.id === resultRef && item.createdAt >= since && item.author.id === context.actor.id &&
        item.audience.kind === "organization" && item.urgency === "high" && item.state === "sent" && (item.recipients ?? 0) > 0);
    }
    if (target === "service") {
      const modules = await registry.execute("workspace.module.list", {}, context) as { id: string; on: boolean; essential?: boolean }[];
      return service === "office" && modules.some(item => item.id === service && !item.essential && item.on === false);
    }
    if (target === "suite") {
      const state = await registry.execute("admin.featureSuites.list", {}, context) as { workspace: string; suites: { id: string; enabled: boolean }[] };
      return state.workspace === context.workspace && state.suites.some(item => item.id === "ai.assistant" && item.enabled === false);
    }
    const key = target === "domains" ? "organization.trustedDomainsOnly" : "identity.requireEncryptedConnections";
    const entries = await registry.execute("admin.setting.list", { scope: "organization" }, context) as { key: string; effective: { value?: unknown } }[];
    return entries.some(entry => entry.key === key && entry.effective.value === true);
  }

  async function mayAsk(context: ExecutionContext) {
    return personal(context) && context.role === "member" && !context.scopes.includes("admin") &&
      await role(context.workspace, context.actor.id) === "member";
  }

  async function available(context: ExecutionContext, subject: Subject) {
    const needed = subject.target === "domains" ? "organization" : subject.target === "transport" ? "identity"
      : subject.target === "service" ? subject.service : "admin";
    const services = await registry.execute("workspace.module.list", {}, context) as { id: string; state: string; on?: boolean }[];
    return ["notifications", needed].every(id => services.some(item => item.id === id && item.state === "running" && item.on !== false));
  }

  return {
    async offer(prompt: string, context: ExecutionContext) {
      const subject = subjectOf(prompt);
      if (!subject || !await mayAsk(context) || !await available(context, subject)) return;
      const { workspace } = context;
      const ids = (await administrators(workspace)).filter(id => id !== context.actor.id).sort();
      const roles = await memberships.roles?.(workspace, ids);
      const user = ids.find(id => roles?.get(id) === "owner") ?? ids[0];
      if (!user || !administers(await role(workspace, user))) return;
      const t = await copilotMessages(context);
      const summary = t(`copilot.adminReview.task.${subject.target === "service" ? subject.service ?? "files" : subject.target}`);
      return { ref: randomUUID(), recipient: recipientKey(workspace, user), summary,
        preview: t("copilot.adminReview.preview", { summary }) };
    },
    async send(record: StoredRun, ref: string, context: ExecutionContext) {
      const card = record.context?.adminReview;
      const invitation = card?.forward;
      const subject = subjectOf(record.prompt);
      const t = await copilotMessages(context);
      if (!subject || !invitation || invitation.ref !== ref || !card || card.destination !== subject.target ||
        record.workspace !== context.workspace || record.user !== context.actor.id || record.state !== "done" ||
        card.expiresAt <= now() || !await mayAsk(context)) throw new WorkspaceError("forbidden", t("copilot.adminReview.unavailable"));
      // A retry can read the original receipt after the administrator has switched the requested service off.
      if (invitation.request) {
        const request = await requests.get(context, invitation.request);
        if (request.asker.id === record.user && adminReviewTarget(request) === subject.target) return request.id;
        throw new WorkspaceError("forbidden", t("copilot.adminReview.unavailable"));
      }
      if (!await available(context, subject)) throw new WorkspaceError("forbidden", t("copilot.adminReview.unavailable"));
      const recipients = await administrators(context.workspace);
      if (!recipients.some(id => recipientKey(context.workspace, id) === invitation.recipient)) {
        throw new WorkspaceError("precondition_failed", t("copilot.adminReview.unavailable"));
      }
      const request = await requests.ask(context, {
        kind: "confirmation", action: APPLY_ON_APPROVAL, capability: ADMIN_REVIEW, reuseSince: record.startedAt,
        key: ADMIN_REVIEW + ":" + keyOf(context.actor.id, subject.target, subject.service ?? ""),
        route: [[{ kind: "managers", type: duty, id: invitation.recipient }]], escalateToAdministrators: false,
        resource: { type: duty, id: subject.target, name: invitation.summary }, description: invitation.summary,
        requiresReviewInput: true, reviewInput: { ...subject }, payload: { skipPendingBridge: true },
      });
      return request.id;
    },
  };
}
